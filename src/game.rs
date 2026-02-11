/// Central game state: ties together all subsystems.

use crate::door::DoorManager;
use crate::entity::{self, Enemy, Item};
use crate::hud;
use crate::input::Action;
use crate::map::{Map, WallType};
use crate::player::Player;
use crate::renderer::ScreenBuffer;
use crate::sprite::{self, SpriteInstance};
use crate::stats::{GameStats, LevelStats};
use crate::textures::SpriteSheet;
use crate::weapon::WeaponState;
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq)]
pub enum GameMode {
    Playing,
    Paused,
    Dead,
    LevelComplete,
}

pub struct HudMessage {
    pub text: String,
    pub timer: f64,
    pub color: (u8, u8, u8),
}

pub struct GameState {
    pub player: Player,
    pub enemies: Vec<Enemy>,
    pub items: Vec<Item>,
    pub doors: DoorManager,
    pub weapons: WeaponState,
    pub show_map: bool,
    pub mode: GameMode,
    pub death_timer: f64,
    pub level_complete_timer: f64,
    pub messages: Vec<HudMessage>,
    pub game_time: f64,
    pub current_level: usize,
    pub fire_pending: bool,
    pub stats: LevelStats,
    pub muzzle_flash_timer: f64,
    // Difficulty multipliers
    pub hp_mult: f64,
    pub damage_mult: f64,
    pub ammo_mult: f64,
    // Hazard timers
    pub lava_tick: f64,
    pub slime_tick: f64,
    // Screen shake
    pub screen_shake: f64,
    pub screen_shake_intensity: f64,
    // Boss phase spawns
    pub phase_spawns_done: [bool; 3],
}

impl GameState {
    pub fn new(player: Player, map: &Map, hp_mult: f64, damage_mult: f64, ammo_mult: f64) -> Self {
        let enemies = entity::spawn_enemies(&map.enemy_spawns, hp_mult);
        let items = entity::spawn_items(&map.item_spawns);
        let total_items = items.len();
        let total_enemies = enemies.len();
        let total_secrets = map.count_secrets();
        let doors = DoorManager::init(map);
        GameState {
            player,
            enemies,
            items,
            doors,
            weapons: WeaponState::new(),
            show_map: false,
            mode: GameMode::Playing,
            death_timer: 0.0,
            level_complete_timer: 0.0,
            messages: Vec::new(),
            game_time: 0.0,
            current_level: 0,
            fire_pending: false,
            stats: LevelStats::new(total_enemies, total_items, total_secrets, Map::par_time(0)),
            muzzle_flash_timer: 0.0,
            hp_mult,
            damage_mult,
            ammo_mult,
            lava_tick: 0.0,
            slime_tick: 0.0,
            screen_shake: 0.0,
            screen_shake_intensity: 0.0,
            phase_spawns_done: [false; 3],
        }
    }

    pub fn restart(&mut self, map: &Map) {
        let (sx, sy) = map.spawn_pos();
        let (dx, dy) = map.spawn_dir();
        self.player = Player::new(sx, sy, dx, dy);
        self.enemies = entity::spawn_enemies(&map.enemy_spawns, self.hp_mult);
        self.items = entity::spawn_items(&map.item_spawns);
        let total_items = self.items.len();
        let total_enemies = self.enemies.len();
        let total_secrets = map.count_secrets();
        self.doors = DoorManager::init(map);
        self.weapons = WeaponState::new();
        self.show_map = false;
        self.mode = GameMode::Playing;
        self.death_timer = 0.0;
        self.level_complete_timer = 0.0;
        self.messages.clear();
        self.game_time = 0.0;
        self.fire_pending = false;
        self.stats = LevelStats::new(
            total_enemies,
            total_items,
            total_secrets,
            Map::par_time(self.current_level),
        );
        self.muzzle_flash_timer = 0.0;
        self.lava_tick = 0.0;
        self.slime_tick = 0.0;
        self.screen_shake = 0.0;
        self.screen_shake_intensity = 0.0;
        self.phase_spawns_done = [false; 3];
    }

    pub fn trigger_screen_shake(&mut self, duration: f64, intensity: f64) {
        self.screen_shake = duration;
        self.screen_shake_intensity = intensity;
    }

    pub fn shake_offset(&self) -> (f64, f64) {
        if self.screen_shake <= 0.0 {
            return (0.0, 0.0);
        }
        let t = self.game_time * 50.0;
        let decay = self.screen_shake.min(0.3) / 0.3;
        let dx = (t * 7.3).sin() * self.screen_shake_intensity * decay;
        let dy = (t * 11.7).cos() * self.screen_shake_intensity * decay;
        (dx, dy)
    }

    pub fn add_message(&mut self, text: &str, color: (u8, u8, u8)) {
        self.messages.push(HudMessage {
            text: text.to_string(),
            timer: 2.5,
            color,
        });
        if self.messages.len() > 5 {
            self.messages.remove(0);
        }
    }

    pub fn update(
        &mut self,
        held: &HashSet<Action>,
        one_shot: &HashSet<Action>,
        dt: f64,
        map: &mut Map,
    ) {
        self.game_time += dt;

        // Update message timers regardless of mode
        self.messages.retain_mut(|m| {
            m.timer -= dt;
            m.timer > 0.0
        });

        // Update screen shake
        if self.screen_shake > 0.0 {
            self.screen_shake -= dt;
        }

        match self.mode {
            GameMode::Paused => {
                // Pause handling is done by main.rs/menu system
                return;
            }
            GameMode::Dead => {
                self.death_timer += dt;
                if self.death_timer >= 1.5 && one_shot.contains(&Action::AnyKey) {
                    self.restart(map);
                }
                return;
            }
            GameMode::LevelComplete => {
                self.level_complete_timer += dt;
                return;
            }
            GameMode::Playing => {
                self.stats.time += dt;
            }
        }

        // Handle pause toggle
        if one_shot.contains(&Action::Pause) {
            self.mode = GameMode::Paused;
            return;
        }

        // Handle one-shot actions
        for &action in one_shot {
            match action {
                Action::Fire => {
                    self.fire_pending = true;
                }
                Action::Use => {
                    // Check for switch activation first
                    let look_x = (self.player.x + self.player.dir_x * 1.5).floor() as i32;
                    let look_y = (self.player.y + self.player.dir_y * 1.5).floor() as i32;
                    let look_tile = map.get(look_x, look_y);

                    if look_tile == WallType::Switch {
                        // Find and toggle associated walls
                        let targets: Vec<(i32, i32)> = map
                            .switch_targets
                            .iter()
                            .filter(|((sx, sy), _)| *sx == look_x && *sy == look_y)
                            .flat_map(|(_, targets)| targets.iter().copied())
                            .collect();

                        for (tx, ty) in targets {
                            let current = map.get(tx, ty);
                            if current == WallType::ToggleWall {
                                map.set(tx, ty, WallType::Empty);
                            } else if current == WallType::Empty {
                                map.set(tx, ty, WallType::ToggleWall);
                            }
                        }

                        if !map.switch_targets.is_empty() {
                            self.add_message("SWITCH ACTIVATED", (255, 255, 100));
                        }
                    } else {
                        // Normal door/secret use
                        let (msg, unlock_pos, secret_found) = self.doors.try_use(
                            self.player.x,
                            self.player.y,
                            self.player.dir_x,
                            self.player.dir_y,
                            &self.player.keys,
                        );
                        if let Some((ux, uy)) = unlock_pos {
                            map.set(ux, uy, WallType::Door);
                        }
                        if secret_found {
                            self.stats.secrets += 1;
                        }
                        if let Some(text) = msg {
                            let color = if text.contains("NEED") {
                                (255, 100, 100)
                            } else if text.contains("SECRET") {
                                (255, 200, 50)
                            } else {
                                (100, 255, 100)
                            };
                            self.add_message(text, color);
                        }
                    }
                }
                Action::ToggleMap => {
                    self.show_map = !self.show_map;
                }
                Action::Weapon1
                | Action::Weapon2
                | Action::Weapon3
                | Action::Weapon4
                | Action::Weapon5
                | Action::Weapon6 => {
                    // Weapon switching handled in main.rs
                }
                _ => {}
            }
        }

        // Player movement with door collision
        let doors_ref = &self.doors;
        let door_check = |x: i32, y: i32| -> bool { doors_ref.is_passable(x, y) };
        for &action in held {
            self.player
                .apply_action_with_doors(action, dt, map, &door_check);
        }

        // Hazardous floor checks
        let px = self.player.x.floor() as i32;
        let py = self.player.y.floor() as i32;
        let floor_tile = map.get(px, py);

        match floor_tile {
            WallType::Lava => {
                self.lava_tick += dt;
                if self.lava_tick >= 0.5 {
                    self.lava_tick -= 0.5;
                    self.player.take_damage(5);
                }
                self.player.speed_multiplier = 1.0;
            }
            WallType::Slime => {
                self.slime_tick += dt;
                if self.slime_tick >= 1.0 {
                    self.slime_tick -= 1.0;
                    self.player.take_damage(2);
                }
                self.player.speed_multiplier = 0.5;
            }
            _ => {
                self.lava_tick = 0.0;
                self.slime_tick = 0.0;
                self.player.speed_multiplier = 1.0;
            }
        }

        // Update subsystems
        self.doors.update(dt);
        let player_moving = held.contains(&Action::MoveForward)
            || held.contains(&Action::MoveBackward)
            || held.contains(&Action::StrafeLeft)
            || held.contains(&Action::StrafeRight);
        self.weapons.update(dt, player_moving);

        let pickup_events =
            entity::update_items(&mut self.items, &mut self.player, &mut self.weapons, self.ammo_mult);
        for (text, color) in &pickup_events {
            self.add_message(text, *color);
        }
        self.stats.items += pickup_events.len();

        // Berserk timer
        if self.player.berserk_timer > 0.0 {
            self.player.berserk_timer -= dt;
        }

        // Damage flash countdown
        if self.player.damage_flash > 0.0 {
            self.player.damage_flash -= dt;
        }

        // Check death
        if self.player.health <= 0 {
            self.mode = GameMode::Dead;
            self.death_timer = 0.0;
        }

        // Check exit tile
        let px = self.player.x.floor() as i32;
        let py = self.player.y.floor() as i32;
        if map.get(px, py) == WallType::ExitTile {
            self.mode = GameMode::LevelComplete;
            self.level_complete_timer = 0.0;
        }
    }

    /// Collect sprite instances for rendering.
    pub fn collect_sprites(&self) -> Vec<SpriteInstance> {
        let mut sprites = Vec::new();

        for enemy in &self.enemies {
            let (sprite_id, mut scale) = if enemy.state == entity::EnemyState::Dead {
                (enemy.dead_sprite_id, 0.5)
            } else {
                (enemy.sprite_id, 1.0)
            };
            let tint = if enemy.hit_flash > 0.0 {
                let t = (enemy.hit_flash / 0.1).min(1.0);
                let g = (255.0 * t) as u8;
                let b = (255.0 * t) as u8;
                if enemy.hit_flash > 0.05 && enemy.state != entity::EnemyState::Dead {
                    scale *= 1.08;
                }
                Some((255, g, b))
            } else {
                None
            };
            sprites.push(SpriteInstance {
                x: enemy.x,
                y: enemy.y,
                texture_id: sprite_id,
                scale,
                tint,
            });
        }

        for item in &self.items {
            if !item.collected {
                sprites.push(SpriteInstance {
                    x: item.x,
                    y: item.y,
                    texture_id: item.sprite_id,
                    scale: 0.6,
                    tint: None,
                });
            }
        }

        sprites
    }

    pub fn render_overlays(
        &self,
        screen: &mut ScreenBuffer,
        sprite_sheet: &SpriteSheet,
        fps: f64,
        viewport_h: usize,
        map: &Map,
        extra_sprites: &[SpriteInstance],
        z_buffer: &[f64],
        game_stats: &GameStats,
    ) {
        // Sprites
        let mut sprite_instances = self.collect_sprites();
        sprite_instances.extend_from_slice(extra_sprites);
        sprite::render_sprites(
            screen,
            &self.player,
            &sprite_instances,
            sprite_sheet,
            viewport_h,
            z_buffer,
        );

        // Damage flash
        screen.apply_damage_flash(self.player.damage_flash, viewport_h);

        // Muzzle flash lighting
        if self.muzzle_flash_timer > 0.0 {
            let intensity = self.muzzle_flash_timer / 0.1;
            let flash_color = if self.weapons.weapon_name() == "PLASMA" {
                (100, 150, 255)
            } else if self.weapons.weapon_name() == "BFG" {
                (100, 255, 128)
            } else {
                (255, 220, 150)
            };
            screen.apply_muzzle_flash(viewport_h, intensity, flash_color);
        }

        // Low-health vignette
        if self.player.health > 0 && self.player.health < 25 {
            let intensity = (self.game_time * 4.0).sin() * 0.5 + 0.5;
            screen.apply_vignette_tint(viewport_h, (255, 0, 0), intensity * 0.3);
        }

        // Crosshair
        hud::render_crosshair(screen, viewport_h);

        // Weapon
        hud::render_weapon(screen, &self.weapons, viewport_h);

        // Minimap
        if self.show_map {
            hud::render_minimap(screen, &self.player, map, &self.doors, &self.enemies, viewport_h);
        }

        // HUD bar
        let score = game_stats.total_score + self.stats.score();
        hud::render_hud(screen, &self.player, &self.weapons, fps, viewport_h, score);

        // HUD messages
        hud::render_messages(screen, &self.messages, viewport_h);

        // Mode overlays (Paused handled by main.rs menu system)
        match self.mode {
            GameMode::Paused => {
                // Pause menu rendered by main.rs
            }
            GameMode::Dead => hud::render_death_overlay(screen, viewport_h, self.death_timer),
            GameMode::LevelComplete => {
                hud::render_level_complete_overlay(
                    screen,
                    viewport_h,
                    self.level_complete_timer,
                    &self.stats,
                );
            }
            GameMode::Playing => {}
        }
    }
}
