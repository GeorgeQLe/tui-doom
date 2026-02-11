/// Weapon system: state, firing, hitscan.

use crate::entity::{Enemy, Projectile};
use crate::player::Player;

#[derive(Clone, Copy, PartialEq)]
pub enum WeaponType {
    Pistol,
    Shotgun,
    Chainsaw,
    RocketLauncher,
    PlasmaRifle,
    BFG,
}

#[derive(Clone, Copy, PartialEq)]
pub enum WeaponAnim {
    Idle,
    Firing1,
    Firing2,
    Lowering,
    Raising,
}

pub struct WeaponState {
    pub current: WeaponType,
    pub anim: WeaponAnim,
    pub anim_timer: f64,
    pub cooldown: f64,
    pub ammo_bullets: i32,
    pub ammo_shells: i32,
    pub ammo_cells: i32,
    pub ammo_rockets: i32,
    pub ammo_bfg: i32,
    pub bob_timer: f64,
    pub pending_weapon: Option<WeaponType>,
}

impl WeaponState {
    pub fn new() -> Self {
        WeaponState {
            current: WeaponType::Pistol,
            anim: WeaponAnim::Idle,
            anim_timer: 0.0,
            cooldown: 0.0,
            ammo_bullets: 50,
            ammo_shells: 10,
            ammo_cells: 0,
            ammo_rockets: 0,
            ammo_bfg: 0,
            bob_timer: 0.0,
            pending_weapon: None,
        }
    }

    /// Request a weapon switch. Initiates lowering animation.
    pub fn request_switch(&mut self, new_weapon: WeaponType) {
        if new_weapon == self.current {
            return;
        }
        if self.anim == WeaponAnim::Lowering || self.anim == WeaponAnim::Raising {
            return;
        }
        self.pending_weapon = Some(new_weapon);
        self.anim = WeaponAnim::Lowering;
        self.anim_timer = 0.0;
    }

    pub fn update(&mut self, dt: f64, player_moving: bool) {
        if self.cooldown > 0.0 {
            self.cooldown -= dt;
        }

        // Animation state machine
        match self.anim {
            WeaponAnim::Firing1 => {
                self.anim_timer += dt;
                if self.anim_timer >= 0.1 {
                    self.anim = WeaponAnim::Firing2;
                    self.anim_timer = 0.0;
                }
            }
            WeaponAnim::Firing2 => {
                self.anim_timer += dt;
                if self.anim_timer >= 0.1 {
                    self.anim = WeaponAnim::Idle;
                    self.anim_timer = 0.0;
                }
            }
            WeaponAnim::Lowering => {
                self.anim_timer += dt;
                if self.anim_timer >= 0.15 {
                    // Swap weapon
                    if let Some(new_wep) = self.pending_weapon.take() {
                        self.current = new_wep;
                    }
                    self.anim = WeaponAnim::Raising;
                    self.anim_timer = 0.0;
                }
            }
            WeaponAnim::Raising => {
                self.anim_timer += dt;
                if self.anim_timer >= 0.15 {
                    self.anim = WeaponAnim::Idle;
                    self.anim_timer = 0.0;
                }
            }
            WeaponAnim::Idle => {}
        }

        // Weapon bob
        if player_moving {
            self.bob_timer += dt * 8.0;
        } else {
            // Settle back to 0
            self.bob_timer *= 0.9;
        }
    }

    pub fn weapon_name(&self) -> &str {
        match self.current {
            WeaponType::Pistol => "PISTOL",
            WeaponType::Shotgun => "SHOTGUN",
            WeaponType::Chainsaw => "CHAINSAW",
            WeaponType::RocketLauncher => "ROCKET",
            WeaponType::PlasmaRifle => "PLASMA",
            WeaponType::BFG => "BFG",
        }
    }

    /// Returns current ammo. -1 means infinite (chainsaw).
    pub fn current_ammo(&self) -> i32 {
        match self.current {
            WeaponType::Pistol => self.ammo_bullets,
            WeaponType::Shotgun => self.ammo_shells,
            WeaponType::Chainsaw => -1,
            WeaponType::RocketLauncher => self.ammo_rockets,
            WeaponType::PlasmaRifle => self.ammo_cells,
            WeaponType::BFG => self.ammo_bfg,
        }
    }

    pub fn can_fire(&self) -> bool {
        self.anim != WeaponAnim::Lowering && self.anim != WeaponAnim::Raising
    }
}

/// Info about barrels hit by hitscan (index, damage).
pub struct BarrelHit {
    pub index: usize,
    pub damage: i32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum HitType {
    Enemy,
    Wall,
    Barrel,
}

pub struct HitEvent {
    pub x: f64,
    pub y: f64,
    pub hit_type: HitType,
    pub damage: i32,
}

/// Result of firing a weapon.
pub struct FireResult {
    pub fired: bool,
    pub barrel_hits: Vec<BarrelHit>,
    pub player_projectile: Option<Projectile>,
    pub hit_events: Vec<HitEvent>,
}

/// Fire the current weapon. Returns FireResult with all hit info.
pub fn fire(
    ws: &mut WeaponState,
    player: &Player,
    enemies: &mut Vec<Enemy>,
    barrel_positions: &[(f64, f64, bool)], // (x, y, is_intact)
    z_buffer: &[f64],
    screen_w: usize,
) -> FireResult {
    let empty = FireResult {
        fired: false,
        barrel_hits: Vec::new(),
        player_projectile: None,
        hit_events: Vec::new(),
    };

    if ws.cooldown > 0.0 || !ws.can_fire() {
        return empty;
    }

    let berserk_mult = if player.berserk_timer > 0.0 { 3 } else { 1 };

    // Rocket launcher spawns a projectile instead of hitscan
    if ws.current == WeaponType::RocketLauncher {
        if ws.ammo_rockets <= 0 {
            return empty;
        }
        ws.ammo_rockets -= 1;
        ws.cooldown = 0.8;
        ws.anim = WeaponAnim::Firing1;
        ws.anim_timer = 0.0;

        let proj = Projectile {
            x: player.x + player.dir_x * 0.5,
            y: player.y + player.dir_y * 0.5,
            dx: player.dir_x,
            dy: player.dir_y,
            speed: 8.0,
            damage: 80 * berserk_mult,
            sprite_id: 20,
            friendly: true,
            alive: true,
            splash_radius: 3.0,
        };
        return FireResult {
            fired: true,
            barrel_hits: Vec::new(),
            player_projectile: Some(proj),
            hit_events: Vec::new(),
        };
    }

    // BFG spawns a slow projectile with huge splash
    if ws.current == WeaponType::BFG {
        if ws.ammo_bfg <= 0 {
            return empty;
        }
        ws.ammo_bfg -= 1;
        ws.cooldown = 3.0;
        ws.anim = WeaponAnim::Firing1;
        ws.anim_timer = 0.0;

        let proj = Projectile {
            x: player.x + player.dir_x * 0.5,
            y: player.y + player.dir_y * 0.5,
            dx: player.dir_x,
            dy: player.dir_y,
            speed: 4.0,
            damage: 200 * berserk_mult,
            sprite_id: 33,
            friendly: true,
            alive: true,
            splash_radius: 5.0,
        };
        return FireResult {
            fired: true,
            barrel_hits: Vec::new(),
            player_projectile: Some(proj),
            hit_events: Vec::new(),
        };
    }

    let (damage, pellets, spread, cooldown, max_range) = match ws.current {
        WeaponType::Pistol => {
            if ws.ammo_bullets <= 0 {
                return empty;
            }
            ws.ammo_bullets -= 1;
            (15 * berserk_mult, 1, 0.0_f64, 0.4, f64::MAX)
        }
        WeaponType::Shotgun => {
            if ws.ammo_shells <= 0 {
                return empty;
            }
            ws.ammo_shells -= 1;
            (10 * berserk_mult, 5, 4.0_f64, 0.8, f64::MAX)
        }
        WeaponType::Chainsaw => {
            // No ammo needed
            (20 * berserk_mult, 1, 0.0_f64, 0.15, 1.5)
        }
        WeaponType::PlasmaRifle => {
            if ws.ammo_cells <= 0 {
                return empty;
            }
            ws.ammo_cells -= 1;
            (25 * berserk_mult, 1, 1.0_f64, 0.1, f64::MAX)
        }
        WeaponType::RocketLauncher | WeaponType::BFG => unreachable!(),
    };

    ws.cooldown = cooldown;
    ws.anim = WeaponAnim::Firing1;
    ws.anim_timer = 0.0;

    // Hitscan for each pellet
    let inv_det =
        1.0 / (player.plane_x * player.dir_y - player.dir_x * player.plane_y);

    // Sort enemies by distance (closest first)
    let mut enemy_dists: Vec<(usize, f64)> = enemies
        .iter()
        .enumerate()
        .filter(|(_, e)| e.health > 0)
        .map(|(i, e)| {
            let dx = e.x - player.x;
            let dy = e.y - player.y;
            (i, dx * dx + dy * dy)
        })
        .collect();
    enemy_dists.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

    // Simple hash for spread randomness
    let mut rng_state = (player.x * 1000.0) as u32 ^ (player.y * 1000.0) as u32;

    // Sort barrels by distance (closest first)
    let mut barrel_dists: Vec<(usize, f64)> = barrel_positions
        .iter()
        .enumerate()
        .filter(|(_, b)| b.2) // is_intact
        .map(|(i, b)| {
            let dx = b.0 - player.x;
            let dy = b.1 - player.y;
            (i, dx * dx + dy * dy)
        })
        .collect();
    barrel_dists.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut barrel_hits: Vec<BarrelHit> = Vec::new();
    let mut hit_events: Vec<HitEvent> = Vec::new();

    for pellet in 0..pellets {
        // Calculate spread angle
        let spread_angle = if spread > 0.0 {
            rng_state = rng_state.wrapping_mul(1103515245).wrapping_add(12345 + pellet);
            let r = ((rng_state >> 16) & 0xFFFF) as f64 / 65535.0;
            (r - 0.5) * spread * 2.0 * std::f64::consts::PI / 180.0
        } else {
            0.0
        };

        let cos_s = spread_angle.cos();
        let sin_s = spread_angle.sin();
        let ray_dir_x = player.dir_x * cos_s - player.dir_y * sin_s;
        let ray_dir_y = player.dir_x * sin_s + player.dir_y * cos_s;

        // Track closest hit for this pellet
        let mut best_hit_dist: f64 = max_range;
        let mut hit_enemy: Option<usize> = None;
        let mut hit_barrel: Option<usize> = None;

        // Check each enemy (closest first)
        for &(ei, _dist_sq) in &enemy_dists {
            let enemy = &enemies[ei];
            if enemy.health <= 0 {
                continue;
            }

            let dx = enemy.x - player.x;
            let dy = enemy.y - player.y;

            // Project to screen space
            let tx = inv_det * (player.dir_y * dx - player.dir_x * dy);
            let ty = inv_det * (-player.plane_y * dx + player.plane_x * dy);

            if ty <= 0.1 || ty >= best_hit_dist {
                continue;
            }

            let screen_x = ((screen_w as f64 / 2.0) * (1.0 + tx / ty)) as i32;
            let sprite_w = (screen_w as f64 / ty * 0.5) as i32;
            let half_w = sprite_w / 2;

            let pellet_tx = inv_det * (ray_dir_y * dx - ray_dir_x * dy);
            let pellet_ty = inv_det * (-player.plane_y * dx + player.plane_x * dy);
            if pellet_ty <= 0.1 {
                continue;
            }
            let pellet_screen_x =
                ((screen_w as f64 / 2.0) * (1.0 + pellet_tx / pellet_ty)) as i32;

            if pellet_screen_x >= screen_x - half_w && pellet_screen_x <= screen_x + half_w {
                let col = pellet_screen_x.clamp(0, screen_w as i32 - 1) as usize;
                if ty < z_buffer[col] && ty < best_hit_dist {
                    best_hit_dist = ty;
                    hit_enemy = Some(ei);
                    hit_barrel = None;
                }
            }
        }

        // Check each barrel (closest first)
        for &(bi, _dist_sq) in &barrel_dists {
            let (bx, by, intact) = barrel_positions[bi];
            if !intact {
                continue;
            }

            let dx = bx - player.x;
            let dy = by - player.y;

            let tx = inv_det * (player.dir_y * dx - player.dir_x * dy);
            let ty = inv_det * (-player.plane_y * dx + player.plane_x * dy);

            if ty <= 0.1 || ty >= best_hit_dist {
                continue;
            }

            let screen_x = ((screen_w as f64 / 2.0) * (1.0 + tx / ty)) as i32;
            let sprite_w = (screen_w as f64 / ty * 0.5) as i32;
            let half_w = sprite_w / 2;

            let pellet_tx = inv_det * (ray_dir_y * dx - ray_dir_x * dy);
            let pellet_ty = inv_det * (-player.plane_y * dx + player.plane_x * dy);
            if pellet_ty <= 0.1 {
                continue;
            }
            let pellet_screen_x =
                ((screen_w as f64 / 2.0) * (1.0 + pellet_tx / pellet_ty)) as i32;

            if pellet_screen_x >= screen_x - half_w && pellet_screen_x <= screen_x + half_w {
                let col = pellet_screen_x.clamp(0, screen_w as i32 - 1) as usize;
                if ty < z_buffer[col] && ty < best_hit_dist {
                    best_hit_dist = ty;
                    hit_barrel = Some(bi);
                    hit_enemy = None;
                }
            }
        }

        // Apply hit
        if let Some(ei) = hit_enemy {
            enemies[ei].health -= damage;
            enemies[ei].hit_flash = 0.1;
            hit_events.push(HitEvent {
                x: enemies[ei].x,
                y: enemies[ei].y,
                hit_type: HitType::Enemy,
                damage,
            });
            rng_state = rng_state.wrapping_mul(1103515245).wrapping_add(12345);
            if (rng_state % 5) == 0 && enemies[ei].health > 0 {
                enemies[ei].state = crate::entity::EnemyState::Pain;
                enemies[ei].timer = 0.0;
            }
            if enemies[ei].health <= 0 {
                enemies[ei].state = crate::entity::EnemyState::Dead;
            } else if enemies[ei].state == crate::entity::EnemyState::Idle {
                enemies[ei].state = crate::entity::EnemyState::Alert;
                enemies[ei].timer = 0.0;
            }
        } else if let Some(bi) = hit_barrel {
            barrel_hits.push(BarrelHit { index: bi, damage });
            hit_events.push(HitEvent {
                x: barrel_positions[bi].0,
                y: barrel_positions[bi].1,
                hit_type: HitType::Barrel,
                damage,
            });
        } else if best_hit_dist < f64::MAX {
            // Wall hit - calculate position from ray
            let wall_x = player.x + ray_dir_x * best_hit_dist;
            let wall_y = player.y + ray_dir_y * best_hit_dist;
            hit_events.push(HitEvent {
                x: wall_x,
                y: wall_y,
                hit_type: HitType::Wall,
                damage: 0,
            });
        } else {
            // Ray went to max distance (wall from z_buffer)
            let center_col = screen_w / 2;
            if center_col < z_buffer.len() {
                let wall_dist = z_buffer[center_col];
                if wall_dist < 50.0 {
                    let wall_x = player.x + ray_dir_x * wall_dist;
                    let wall_y = player.y + ray_dir_y * wall_dist;
                    hit_events.push(HitEvent {
                        x: wall_x,
                        y: wall_y,
                        hit_type: HitType::Wall,
                        damage: 0,
                    });
                }
            }
        }
    }

    FireResult {
        fired: true,
        barrel_hits,
        player_projectile: None,
        hit_events,
    }
}
