/// Particle system for visual effects: blood, sparks, smoke.

use crate::player::Player;
use crate::renderer::{self, ScreenBuffer};

pub struct Particle {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub vx: f64,
    pub vy: f64,
    pub vz: f64,
    pub lifetime: f64,
    pub max_lifetime: f64,
    pub color: (u8, u8, u8),
}

pub struct DamageNumber {
    pub world_x: f64,
    pub world_y: f64,
    pub damage: i32,
    pub lifetime: f64,
    pub max_lifetime: f64,
    pub is_critical: bool,
}

pub struct ParticleSystem {
    pub particles: Vec<Particle>,
    pub damage_numbers: Vec<DamageNumber>,
}

impl ParticleSystem {
    pub fn new() -> Self {
        ParticleSystem {
            particles: Vec::new(),
            damage_numbers: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        self.particles.clear();
        self.damage_numbers.clear();
    }

    pub fn update(&mut self, dt: f64) {
        for p in &mut self.particles {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.z += p.vz * dt;
            p.vz -= 4.0 * dt; // gravity
            p.lifetime -= dt;
        }
        self.particles.retain(|p| p.lifetime > 0.0 && p.z > -0.5);

        for dn in &mut self.damage_numbers {
            dn.lifetime -= dt;
        }
        self.damage_numbers.retain(|dn| dn.lifetime > 0.0);
    }

    pub fn spawn_damage_number(&mut self, x: f64, y: f64, damage: i32) {
        self.damage_numbers.push(DamageNumber {
            world_x: x,
            world_y: y,
            damage,
            lifetime: 0.8,
            max_lifetime: 0.8,
            is_critical: damage >= 40,
        });
    }

    pub fn render_damage_numbers(
        &self,
        screen: &mut ScreenBuffer,
        player: &Player,
        viewport_h: usize,
    ) {
        let w = screen.width;
        if w == 0 || viewport_h == 0 {
            return;
        }

        let inv_det = 1.0 / (player.plane_x * player.dir_y - player.dir_x * player.plane_y);

        for dn in &self.damage_numbers {
            let dx = dn.world_x - player.x;
            let dy = dn.world_y - player.y;

            let tx = inv_det * (player.dir_y * dx - player.dir_x * dy);
            let ty = inv_det * (-player.plane_y * dx + player.plane_x * dy);

            if ty <= 0.1 {
                continue;
            }

            let screen_x = ((w as f64 / 2.0) * (1.0 + tx / ty)) as i32;
            // Float upward over lifetime
            let float_offset = (1.0 - dn.lifetime / dn.max_lifetime) * 20.0;
            let base_screen_y = (viewport_h as f64 / 2.0 + viewport_h as f64 * 0.3 / ty) as i32;
            let screen_y = base_screen_y - float_offset as i32;

            if screen_x < 0 || screen_x >= w as i32 || screen_y < 0 || screen_y >= viewport_h as i32 {
                continue;
            }

            let alpha = (dn.lifetime / dn.max_lifetime).clamp(0.0, 1.0);
            let color = if dn.is_critical {
                ((255.0 * alpha) as u8, (50.0 * alpha) as u8, (50.0 * alpha) as u8)
            } else {
                ((255.0 * alpha) as u8, (255.0 * alpha) as u8, (255.0 * alpha) as u8)
            };

            let text = format!("{}", dn.damage);
            let text_w = text.len() * 4;
            let tx_start = (screen_x as usize).saturating_sub(text_w / 2);
            crate::hud::draw_text(screen, tx_start, screen_y as usize, &text, color);
        }
    }

    pub fn spawn_blood(&mut self, x: f64, y: f64, count: usize) {
        let mut seed = (x * 1000.0) as u32 ^ (y * 1000.0) as u32;
        for _ in 0..count {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            let angle = (seed & 0xFFFF) as f64 / 65535.0 * std::f64::consts::TAU;
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            let speed = (seed & 0xFF) as f64 / 255.0 * 2.0 + 0.5;
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            let r = 150 + (seed & 0x3F) as u8;
            self.particles.push(Particle {
                x,
                y,
                z: 0.0,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
                vz: (seed & 0xFF) as f64 / 255.0 * 2.0,
                lifetime: 0.3 + (seed & 0xFF) as f64 / 255.0 * 0.3,
                max_lifetime: 0.6,
                color: (r, 20, 20),
            });
        }
    }

    pub fn spawn_sparks(&mut self, x: f64, y: f64, count: usize) {
        let mut seed = (x * 1000.0) as u32 ^ (y * 1000.0) as u32 ^ 0xBEEF;
        for _ in 0..count {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            let angle = (seed & 0xFFFF) as f64 / 65535.0 * std::f64::consts::TAU;
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            let speed = (seed & 0xFF) as f64 / 255.0 * 3.0 + 1.0;
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            let g = 180 + (seed & 0x3F) as u8;
            self.particles.push(Particle {
                x,
                y,
                z: 0.0,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
                vz: (seed & 0xFF) as f64 / 255.0 * 3.0 + 1.0,
                lifetime: 0.2 + (seed & 0xFF) as f64 / 255.0 * 0.2,
                max_lifetime: 0.4,
                color: (255, g, 50),
            });
        }
    }

    pub fn spawn_smoke(&mut self, x: f64, y: f64, count: usize) {
        let mut seed = (x * 1000.0) as u32 ^ (y * 1000.0) as u32 ^ 0xDEAD;
        for _ in 0..count {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            let angle = (seed & 0xFFFF) as f64 / 65535.0 * std::f64::consts::TAU;
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            let speed = (seed & 0xFF) as f64 / 255.0 * 0.8 + 0.2;
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            let v = 100 + (seed & 0x3F) as u8;
            self.particles.push(Particle {
                x,
                y,
                z: 0.0,
                vx: angle.cos() * speed,
                vy: angle.sin() * speed,
                vz: (seed & 0xFF) as f64 / 255.0 * 1.5 + 0.5,
                lifetime: 0.5 + (seed & 0xFF) as f64 / 255.0 * 0.5,
                max_lifetime: 1.0,
                color: (v, v, v),
            });
        }
    }

    pub fn render(&self, screen: &mut ScreenBuffer, player: &Player, viewport_h: usize, z_buffer: &[f64]) {
        let w = screen.width;
        if w == 0 || viewport_h == 0 {
            return;
        }

        let inv_det = 1.0 / (player.plane_x * player.dir_y - player.dir_x * player.plane_y);

        for p in &self.particles {
            let dx = p.x - player.x;
            let dy = p.y - player.y;

            let tx = inv_det * (player.dir_y * dx - player.dir_x * dy);
            let ty = inv_det * (-player.plane_y * dx + player.plane_x * dy);

            if ty <= 0.1 {
                continue;
            }

            let screen_x = ((w as f64 / 2.0) * (1.0 + tx / ty)) as i32;
            let base_screen_y = (viewport_h as f64 / 2.0 + viewport_h as f64 * 0.5 / ty) as i32;
            let z_offset = (p.z * viewport_h as f64 / ty) as i32;
            let screen_y = base_screen_y - z_offset;

            if screen_x < 0 || screen_x >= w as i32 || screen_y < 0 || screen_y >= viewport_h as i32 {
                continue;
            }

            let sx = screen_x as usize;
            let sy = screen_y as usize;

            if ty >= z_buffer[sx] {
                continue;
            }

            let alpha = (p.lifetime / p.max_lifetime).clamp(0.0, 1.0);
            let fog = renderer::fog_factor(ty);
            let color = (
                (p.color.0 as f64 * alpha * fog) as u8,
                (p.color.1 as f64 * alpha * fog) as u8,
                (p.color.2 as f64 * alpha * fog) as u8,
            );

            screen.set_pixel(sx, sy, color);
            // Render slightly larger for closer particles
            if ty < 3.0 {
                if sx + 1 < w { screen.set_pixel(sx + 1, sy, color); }
                if sy + 1 < viewport_h { screen.set_pixel(sx, sy + 1, color); }
            }
        }
    }
}
