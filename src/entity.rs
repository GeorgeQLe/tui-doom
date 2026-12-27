/// Enemy and Item entities, AI state machine, pickups.

use crate::door::DoorManager;
use crate::map::{Map, WallType};
use crate::player::Player;
use crate::weapon::WeaponState;

#[derive(Clone, Copy, PartialEq)]
pub enum EnemyType {
    Imp,
    Demon,
    Sergeant,
    Cacodemon,
    Baron,
    LostSoul,
    Cyberdemon,
}

#[derive(Clone, Copy, PartialEq)]
pub enum EnemyState {
    Idle,
    Alert,
    Chase,
    Attack,
    Pain,
    Dead,
}

pub struct Enemy {
    pub x: f64,
    pub y: f64,
    pub enemy_type: EnemyType,
    pub state: EnemyState,
    pub health: i32,
    pub max_health: i32,
    pub speed: f64,
    pub timer: f64,
    pub sprite_id: usize,
    pub dead_sprite_id: usize,
    pub attack_range: f64,
    pub alert_range: f64,
    pub damage: i32,
    pub los_lost_timer: f64,
    pub hit_flash: f64,
    pub kill_counted: bool,
    pub phase: u8,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ItemType {
    HealthPack,
    AmmoBox,
    Shells,
    Armor,
    BerserkPack,
    RedKey,
    BlueKey,
    YellowKey,
    Cells,
    RocketAmmo,
    BFGAmmo,
}

pub struct Item {
    pub x: f64,
    pub y: f64,
    pub item_type: ItemType,
    pub collected: bool,
    pub sprite_id: usize,
}

/// Projectile entity for fireballs etc.
pub struct Projectile {
    pub x: f64,
    pub y: f64,
    pub dx: f64,
    pub dy: f64,
    pub speed: f64,
    pub damage: i32,
    pub sprite_id: usize,
    pub friendly: bool,
    pub alive: bool,
    pub splash_radius: f64,
}

impl Enemy {
    pub fn new(x: f64, y: f64, enemy_type: EnemyType, hp_mult: f64) -> Self {
        let (health, speed, attack_range, alert_range, damage, sprite_id, dead_sprite_id) =
            match enemy_type {
                EnemyType::Imp => (60, 1.5, 8.0, 12.0, 12, 0, 7),
                EnemyType::Demon => (100, 3.0, 1.5, 10.0, 20, 1, 8),
                EnemyType::Sergeant => (50, 1.0, 16.0, 14.0, 8, 2, 9),
                EnemyType::Cacodemon => (200, 1.2, 12.0, 16.0, 18, 17, 19),
                EnemyType::Baron => (500, 1.0, 12.0, 18.0, 30, 25, 26),
                EnemyType::LostSoul => (60, 4.0, 8.0, 14.0, 15, 28, 29),
                EnemyType::Cyberdemon => (1000, 0.8, 16.0, 20.0, 50, 30, 31),
            };
        let health = (health as f64 * hp_mult) as i32;
        Enemy {
            x,
            y,
            enemy_type,
            state: EnemyState::Idle,
            health,
            max_health: health,
            speed,
            timer: 0.0,
            sprite_id,
            dead_sprite_id,
            attack_range,
            alert_range,
            damage,
            los_lost_timer: 0.0,
            hit_flash: 0.0,
            kill_counted: false,
            phase: 0,
        }
    }

    fn cooldown(&self) -> f64 {
        match self.enemy_type {
            EnemyType::Imp => 1.2,
            EnemyType::Demon => 0.6,
            EnemyType::Sergeant => 1.5,
            EnemyType::Cacodemon => 2.0,
            EnemyType::Baron => 1.8,
            EnemyType::LostSoul => 1.0,
            EnemyType::Cyberdemon => match self.phase {
                0 => 2.0,
                1 => 1.2,
                _ => 0.8,
            },
        }
    }

    fn attack_midpoint(&self) -> f64 {
        self.cooldown() / 2.0
    }

    fn is_ranged(&self) -> bool {
        matches!(
            self.enemy_type,
            EnemyType::Imp | EnemyType::Sergeant | EnemyType::Cacodemon | EnemyType::Baron | EnemyType::Cyberdemon
        )
    }
}

pub fn has_line_of_sight(
    ax: f64,
    ay: f64,
    bx: f64,
    by: f64,
    map: &Map,
    doors: &DoorManager,
) -> bool {
    let dx = bx - ax;
    let dy = by - ay;
    let dist = (dx * dx + dy * dy).sqrt();
    if dist < 0.01 {
        return true;
    }

    let steps = (dist * 4.0) as i32; // Check ~4 points per unit
    for i in 1..steps {
        let t = i as f64 / steps as f64;
        let cx = (ax + dx * t).floor() as i32;
        let cy = (ay + dy * t).floor() as i32;
        let wt = map.get(cx, cy);
        if wt.is_passable_floor() {
            continue;
        }
        if wt.is_door_like() {
            if !doors.is_passable(cx, cy) {
                return false;
            }
            continue;
        }
        // Solid wall
        return false;
    }
    true
}

const COLLISION_MARGIN: f64 = 0.2;

fn is_passable_for_enemy(x: i32, y: i32, map: &Map, doors: &DoorManager) -> bool {
    let wt = map.get(x, y);
    if wt.is_passable_floor() {
        return true;
    }
    if wt.is_door_like() {
        return doors.is_passable(x, y);
    }
    false
}

pub fn update_enemies(
    enemies: &mut Vec<Enemy>,
    player: &mut Player,
    map: &Map,
    doors: &DoorManager,
    dt: f64,
    damage_mult: f64,
) -> Vec<Projectile> {
    let mut new_projectiles = Vec::new();

    for enemy in enemies.iter_mut() {
        if enemy.state == EnemyState::Dead {
            continue;
        }

        // Tick hit flash
        if enemy.hit_flash > 0.0 {
            enemy.hit_flash -= dt;
        }

        let dx = player.x - enemy.x;
        let dy = player.y - enemy.y;
        let dist = (dx * dx + dy * dy).sqrt();
        let has_los = has_line_of_sight(enemy.x, enemy.y, player.x, player.y, map, doors);

        // Cyberdemon phase transitions based on the share of its starting health,
        // which depends on the difficulty
        if enemy.enemy_type == EnemyType::Cyberdemon {
            // >66% = phase 0, 33-66% = phase 1, <33% = phase 2
            let health = enemy.health as f64 / enemy.max_health as f64;
            if health > 0.66 {
                enemy.phase = 0;
            } else if health > 0.33 {
                enemy.phase = 1;
                enemy.speed = 1.5;
            } else {
                enemy.phase = 2;
                enemy.speed = 2.5;
            }
        }

        match enemy.state {
            EnemyState::Idle => {
                enemy.timer += dt;
                if enemy.timer >= 0.5 {
                    enemy.timer = 0.0;
                    if has_los && dist < enemy.alert_range {
                        enemy.state = EnemyState::Alert;
                        enemy.timer = 0.0;
                    }
                }
            }
            EnemyState::Alert => {
                enemy.timer += dt;
                if enemy.timer >= 0.5 {
                    enemy.state = EnemyState::Chase;
                    enemy.timer = 0.0;
                    enemy.los_lost_timer = 0.0;
                }
            }
            EnemyState::Chase => {
                // Move toward player
                if dist > 0.5 {
                    let move_x = dx / dist * enemy.speed * dt;
                    let move_y = dy / dist * enemy.speed * dt;

                    let new_x = enemy.x + move_x;
                    let nx = (new_x + COLLISION_MARGIN * move_x.signum()).floor() as i32;
                    if is_passable_for_enemy(nx, enemy.y.floor() as i32, map, doors) {
                        enemy.x = new_x;
                    }

                    let new_y = enemy.y + move_y;
                    let ny = (new_y + COLLISION_MARGIN * move_y.signum()).floor() as i32;
                    if is_passable_for_enemy(enemy.x.floor() as i32, ny, map, doors) {
                        enemy.y = new_y;
                    }
                }

                // Check attack
                if dist < enemy.attack_range && has_los {
                    enemy.state = EnemyState::Attack;
                    enemy.timer = 0.0;
                }

                // Track LOS loss
                if !has_los {
                    enemy.los_lost_timer += dt;
                    if enemy.los_lost_timer >= 5.0 {
                        enemy.state = EnemyState::Idle;
                        enemy.timer = 0.0;
                    }
                } else {
                    enemy.los_lost_timer = 0.0;
                }
            }
            EnemyState::Attack => {
                let prev_timer = enemy.timer;
                enemy.timer += dt;

                // Lost Soul: charge attack - move fast toward player during attack
                if enemy.enemy_type == EnemyType::LostSoul {
                    let charge_speed = 6.0;
                    if dist > 0.5 {
                        let move_x = dx / dist * charge_speed * dt;
                        let move_y = dy / dist * charge_speed * dt;
                        let new_x = enemy.x + move_x;
                        let nx = (new_x + COLLISION_MARGIN * move_x.signum()).floor() as i32;
                        if is_passable_for_enemy(nx, enemy.y.floor() as i32, map, doors) {
                            enemy.x = new_x;
                        }
                        let new_y = enemy.y + move_y;
                        let ny = (new_y + COLLISION_MARGIN * move_y.signum()).floor() as i32;
                        if is_passable_for_enemy(enemy.x.floor() as i32, ny, map, doors) {
                            enemy.y = new_y;
                        }
                    }
                    // Contact damage
                    if dist < 0.5 {
                        player.take_damage((enemy.damage as f64 * damage_mult) as i32);
                        // Self-stun
                        enemy.state = EnemyState::Pain;
                        enemy.timer = 0.0;
                        continue;
                    }
                    if enemy.timer >= enemy.cooldown() {
                        enemy.state = EnemyState::Chase;
                        enemy.timer = 0.0;
                        enemy.los_lost_timer = 0.0;
                    }
                    continue;
                }

                // Cyberdemon attack logic
                if enemy.enemy_type == EnemyType::Cyberdemon {
                    let midpoint = enemy.attack_midpoint();

                    if prev_timer < midpoint && enemy.timer >= midpoint {
                        if has_los && dist < enemy.attack_range {
                            // In phases 1-2, if close, do melee damage instead
                            if enemy.phase >= 1 && dist < 4.0 {
                                player.take_damage((enemy.damage as f64 * damage_mult) as i32);
                            } else if enemy.phase == 2 {
                                // Phase 2: double rockets with angular spread
                                let pdx_n = dx / dist;
                                let pdy_n = dy / dist;
                                let spread = 0.1_f64; // small angular spread
                                // Rocket 1 (spread left)
                                let cos_s = spread.cos();
                                let sin_s = spread.sin();
                                let dx1 = pdx_n * cos_s - pdy_n * sin_s;
                                let dy1 = pdx_n * sin_s + pdy_n * cos_s;
                                new_projectiles.push(Projectile {
                                    x: enemy.x + dx1 * 0.5,
                                    y: enemy.y + dy1 * 0.5,
                                    dx: dx1,
                                    dy: dy1,
                                    speed: 6.0,
                                    damage: (enemy.damage as f64 * damage_mult) as i32,
                                    sprite_id: 32,
                                    friendly: false,
                                    alive: true,
                                    splash_radius: 3.0,
                                });
                                // Rocket 2 (spread right)
                                let dx2 = pdx_n * cos_s + pdy_n * sin_s;
                                let dy2 = -pdx_n * sin_s + pdy_n * cos_s;
                                new_projectiles.push(Projectile {
                                    x: enemy.x + dx2 * 0.5,
                                    y: enemy.y + dy2 * 0.5,
                                    dx: dx2,
                                    dy: dy2,
                                    speed: 6.0,
                                    damage: (enemy.damage as f64 * damage_mult) as i32,
                                    sprite_id: 32,
                                    friendly: false,
                                    alive: true,
                                    splash_radius: 3.0,
                                });
                            } else {
                                // Phase 0 or phase 1 (ranged): single rocket
                                let pdx_n = dx / dist;
                                let pdy_n = dy / dist;
                                new_projectiles.push(Projectile {
                                    x: enemy.x + pdx_n * 0.5,
                                    y: enemy.y + pdy_n * 0.5,
                                    dx: pdx_n,
                                    dy: pdy_n,
                                    speed: 6.0,
                                    damage: (enemy.damage as f64 * damage_mult) as i32,
                                    sprite_id: 32,
                                    friendly: false,
                                    alive: true,
                                    splash_radius: 3.0,
                                });
                            }
                        }
                    }

                    if enemy.timer >= enemy.cooldown() {
                        enemy.state = EnemyState::Chase;
                        enemy.timer = 0.0;
                        enemy.los_lost_timer = 0.0;
                    }
                    continue;
                }

                let midpoint = enemy.attack_midpoint();

                // Deal damage at midpoint
                if prev_timer < midpoint && enemy.timer >= midpoint {
                    if has_los && dist < enemy.attack_range {
                        // Baron: melee when close, ranged otherwise
                        if enemy.enemy_type == EnemyType::Baron && dist <= 2.0 {
                            player.take_damage((enemy.damage as f64 * damage_mult) as i32);
                        } else if enemy.is_ranged() {
                            // Spawn projectile
                            let pdx = dx / dist;
                            let pdy = dy / dist;
                            let sprite_id = match enemy.enemy_type {
                                EnemyType::Imp => 16,
                                EnemyType::Cacodemon => 18,
                                EnemyType::Baron => 27,
                                _ => 16,
                            };
                            new_projectiles.push(Projectile {
                                x: enemy.x + pdx * 0.5,
                                y: enemy.y + pdy * 0.5,
                                dx: pdx,
                                dy: pdy,
                                speed: 5.0,
                                damage: (enemy.damage as f64 * damage_mult) as i32,
                                sprite_id,
                                friendly: false,
                                alive: true,
                                splash_radius: 0.0,
                            });
                        } else {
                            player.take_damage((enemy.damage as f64 * damage_mult) as i32);
                        }
                    }
                }

                if enemy.timer >= enemy.cooldown() {
                    enemy.state = EnemyState::Chase;
                    enemy.timer = 0.0;
                    enemy.los_lost_timer = 0.0;
                }
            }
            EnemyState::Pain => {
                enemy.timer += dt;
                if enemy.timer >= 0.3 {
                    enemy.state = EnemyState::Chase;
                    enemy.timer = 0.0;
                    enemy.los_lost_timer = 0.0;
                }
            }
            EnemyState::Dead => {}
        }
    }

    new_projectiles
}

pub fn update_projectiles(
    projectiles: &mut Vec<Projectile>,
    player: &mut Player,
    enemies: &mut Vec<Enemy>,
    map: &Map,
    doors: &DoorManager,
    dt: f64,
) {
    for proj in projectiles.iter_mut() {
        if !proj.alive {
            continue;
        }

        proj.x += proj.dx * proj.speed * dt;
        proj.y += proj.dy * proj.speed * dt;

        // Wall collision
        let gx = proj.x.floor() as i32;
        let gy = proj.y.floor() as i32;
        let wt = map.get(gx, gy);
        if wt != WallType::Empty && wt != WallType::ExitTile {
            // Door-like tiles: pass through if open
            if wt.is_door_like() && doors.is_passable(gx, gy) {
                // Door is open, projectile passes through
            } else {
                // Apply splash damage on wall hit
                if proj.splash_radius > 0.0 {
                    apply_splash_damage(proj.x, proj.y, proj.splash_radius, proj.damage, enemies, player);
                }
                proj.alive = false;
                continue;
            }
        }

        // Player collision (enemy projectiles only)
        if !proj.friendly {
            let pdx = player.x - proj.x;
            let pdy = player.y - proj.y;
            let pdist = (pdx * pdx + pdy * pdy).sqrt();
            if pdist < 0.4 {
                player.take_damage(proj.damage);
                proj.alive = false;
                continue;
            }
        }

        // Enemy collision (friendly projectiles only)
        if proj.friendly {
            for enemy in enemies.iter_mut() {
                if enemy.state == EnemyState::Dead {
                    continue;
                }
                let edx = enemy.x - proj.x;
                let edy = enemy.y - proj.y;
                let edist = (edx * edx + edy * edy).sqrt();
                if edist < 0.5 {
                    // Apply splash damage if applicable
                    if proj.splash_radius > 0.0 {
                        apply_splash_damage(proj.x, proj.y, proj.splash_radius, proj.damage, enemies, player);
                    } else {
                        enemy.health -= proj.damage;
                        enemy.hit_flash = 0.1;
                        if enemy.health <= 0 {
                            enemy.state = EnemyState::Dead;
                        } else {
                            enemy.state = EnemyState::Pain;
                            enemy.timer = 0.0;
                        }
                    }
                    proj.alive = false;
                    break;
                }
            }
        }
    }

    projectiles.retain(|p| p.alive);
}

/// Apply splash damage to enemies and player within radius, with distance falloff.
pub fn apply_splash_damage(
    x: f64,
    y: f64,
    radius: f64,
    damage: i32,
    enemies: &mut Vec<Enemy>,
    player: &mut Player,
) {
    // Damage enemies
    for enemy in enemies.iter_mut() {
        if enemy.state == EnemyState::Dead {
            continue;
        }
        let edx = enemy.x - x;
        let edy = enemy.y - y;
        let edist = (edx * edx + edy * edy).sqrt();
        if edist < radius {
            let falloff = 1.0 - edist / radius;
            let splash_dmg = (damage as f64 * falloff) as i32;
            enemy.health -= splash_dmg;
            enemy.hit_flash = 0.1;
            if enemy.health <= 0 {
                enemy.state = EnemyState::Dead;
            } else {
                enemy.state = EnemyState::Pain;
                enemy.timer = 0.0;
            }
        }
    }

    // Damage player
    let pdx = player.x - x;
    let pdy = player.y - y;
    let pdist = (pdx * pdx + pdy * pdy).sqrt();
    if pdist < radius {
        let falloff = 1.0 - pdist / radius;
        let splash_dmg = (damage as f64 * falloff * 0.5) as i32; // Player takes half splash
        player.take_damage(splash_dmg);
    }
}

/// Returns pickup event strings (text, color) for HUD messages.
pub fn update_items(
    items: &mut Vec<Item>,
    player: &mut Player,
    weapons: &mut WeaponState,
    ammo_mult: f64,
) -> Vec<(String, (u8, u8, u8))> {
    let mut events = Vec::new();

    for item in items.iter_mut() {
        if item.collected {
            continue;
        }
        let dx = player.x - item.x;
        let dy = player.y - item.y;
        let dist = (dx * dx + dy * dy).sqrt();
        if dist < 0.5 {
            match item.item_type {
                ItemType::HealthPack => {
                    if player.health < 100 {
                        player.health = (player.health + 25).min(100);
                        item.collected = true;
                        events.push(("HEALTH PACK".to_string(), (0, 200, 0)));
                    }
                }
                ItemType::AmmoBox => {
                    let amount = ((15.0 * ammo_mult) as i32).max(1);
                    weapons.ammo_bullets = (weapons.ammo_bullets + amount).min(200);
                    item.collected = true;
                    events.push(("AMMO".to_string(), (255, 255, 0)));
                }
                ItemType::Shells => {
                    let amount = ((5.0 * ammo_mult) as i32).max(1);
                    weapons.ammo_shells = (weapons.ammo_shells + amount).min(200);
                    item.collected = true;
                    events.push(("SHELLS".to_string(), (255, 255, 0)));
                }
                ItemType::Armor => {
                    if player.armor < 100 {
                        player.armor = (player.armor + 50).min(100);
                        item.collected = true;
                        events.push(("ARMOR".to_string(), (0, 100, 255)));
                    }
                }
                ItemType::BerserkPack => {
                    player.berserk_timer = 15.0;
                    player.health = (player.health + 50).min(200);
                    item.collected = true;
                    events.push(("BERSERK".to_string(), (255, 0, 0)));
                }
                ItemType::RedKey => {
                    player.keys[0] = true;
                    item.collected = true;
                    events.push(("RED KEY".to_string(), (255, 0, 0)));
                }
                ItemType::BlueKey => {
                    player.keys[1] = true;
                    item.collected = true;
                    events.push(("BLUE KEY".to_string(), (0, 100, 255)));
                }
                ItemType::YellowKey => {
                    player.keys[2] = true;
                    item.collected = true;
                    events.push(("YELLOW KEY".to_string(), (255, 255, 0)));
                }
                ItemType::Cells => {
                    let amount = ((20.0 * ammo_mult) as i32).max(1);
                    weapons.ammo_cells = (weapons.ammo_cells + amount).min(200);
                    item.collected = true;
                    events.push(("CELLS".to_string(), (100, 150, 255)));
                }
                ItemType::RocketAmmo => {
                    let amount = ((5.0 * ammo_mult) as i32).max(1);
                    weapons.ammo_rockets = (weapons.ammo_rockets + amount).min(50);
                    item.collected = true;
                    events.push(("ROCKETS".to_string(), (200, 100, 50)));
                }
                ItemType::BFGAmmo => {
                    let amount = ((2.0 * ammo_mult) as i32).max(1);
                    weapons.ammo_bfg = (weapons.ammo_bfg + amount).min(50);
                    item.collected = true;
                    events.push(("BFG AMMO".to_string(), (0, 255, 128)));
                }
            }
        }
    }

    events
}

pub fn spawn_enemies(spawns: &[(f64, f64, u8)], hp_mult: f64) -> Vec<Enemy> {
    spawns
        .iter()
        .map(|&(x, y, t)| {
            let etype = match t {
                0 => EnemyType::Imp,
                1 => EnemyType::Demon,
                2 => EnemyType::Sergeant,
                3 => EnemyType::Cacodemon,
                4 => EnemyType::Baron,
                5 => EnemyType::LostSoul,
                6 => EnemyType::Cyberdemon,
                _ => EnemyType::Imp,
            };
            Enemy::new(x, y, etype, hp_mult)
        })
        .collect()
}

pub fn spawn_items(spawns: &[(f64, f64, u8)]) -> Vec<Item> {
    spawns
        .iter()
        .map(|&(x, y, t)| {
            let (item_type, sprite_id) = match t {
                0 => (ItemType::HealthPack, 3),
                1 => (ItemType::AmmoBox, 4),
                2 => (ItemType::Shells, 5),
                3 => (ItemType::Armor, 11),
                4 => (ItemType::BerserkPack, 12),
                5 => (ItemType::RedKey, 13),
                6 => (ItemType::BlueKey, 14),
                7 => (ItemType::YellowKey, 15),
                8 => (ItemType::Cells, 23),
                9 => (ItemType::RocketAmmo, 24),
                10 => (ItemType::BFGAmmo, 34),
                _ => (ItemType::HealthPack, 3),
            };
            Item {
                x,
                y,
                item_type,
                collected: false,
                sprite_id,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cyberdemon_phase_follows_share_of_health() {
        let map = Map::level_1();
        let doors = DoorManager::init(&map);
        let (px, py) = map.spawn_pos();
        let mut player = Player::new(px, py, 1.0, 0.0);
        for hp_mult in [0.5, 1.0, 1.5] {
            for (percent, phase) in [(100, 0), (70, 0), (60, 1), (40, 1), (30, 2)] {
                let mut boss = Enemy::new(px, py, EnemyType::Cyberdemon, hp_mult);
                boss.health = boss.health * percent / 100;
                let mut enemies = vec![boss];
                update_enemies(&mut enemies, &mut player, &map, &doors, 0.0, 1.0);
                assert_eq!(
                    enemies[0].phase, phase,
                    "{percent}% health at {hp_mult}x difficulty"
                );
            }
        }
    }
}
