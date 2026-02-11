/// Sprite rendering: billboard projection for enemies, items, etc.

use crate::player::Player;
use crate::renderer::{self, ScreenBuffer};
use crate::textures::SpriteSheet;

#[derive(Clone)]
pub struct SpriteInstance {
    pub x: f64,
    pub y: f64,
    pub texture_id: usize,
    pub scale: f64,
    pub tint: Option<(u8, u8, u8)>,
}

pub fn render_sprites(
    screen: &mut ScreenBuffer,
    player: &Player,
    sprites: &[SpriteInstance],
    textures: &SpriteSheet,
    viewport_h: usize,
    z_buffer: &[f64],
) {
    let w = screen.width;
    let h = viewport_h;
    if w == 0 || h == 0 || sprites.is_empty() {
        return;
    }

    // Calculate distances and sort back-to-front
    let mut order: Vec<(usize, f64)> = sprites
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let dx = s.x - player.x;
            let dy = s.y - player.y;
            (i, dx * dx + dy * dy)
        })
        .collect();
    order.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let inv_det =
        1.0 / (player.plane_x * player.dir_y - player.dir_x * player.plane_y);

    for &(idx, _dist_sq) in &order {
        let sprite = &sprites[idx];
        let dx = sprite.x - player.x;
        let dy = sprite.y - player.y;

        // Transform sprite to camera space
        let tx = inv_det * (player.dir_y * dx - player.dir_x * dy);
        let ty = inv_det * (-player.plane_y * dx + player.plane_x * dy);

        if ty <= 0.1 {
            continue; // Behind camera
        }

        let screen_x = ((w as f64 / 2.0) * (1.0 + tx / ty)) as i32;
        let sprite_h = ((h as f64 / ty) * sprite.scale) as i32;
        let sprite_w = sprite_h; // Square sprites

        if sprite_h <= 0 {
            continue;
        }

        let draw_start_y = (h as i32 / 2 - sprite_h / 2).max(0);
        let draw_end_y = (h as i32 / 2 + sprite_h / 2).min(h as i32);
        let draw_start_x = (screen_x - sprite_w / 2).max(0);
        let draw_end_x = (screen_x + sprite_w / 2).min(w as i32);

        // Get texture
        let tex = match textures.sprites.get(sprite.texture_id) {
            Some(t) => t,
            None => continue,
        };
        let tex_size = 64;

        // Fog calculation
        let fog = renderer::fog_factor(ty);

        for x in draw_start_x..draw_end_x {
            let x = x as usize;
            if x >= w {
                break;
            }
            // Check z-buffer
            if ty >= z_buffer[x] {
                continue;
            }

            let tex_x =
                ((x as i32 - (screen_x - sprite_w / 2)) * tex_size / sprite_w) as usize;
            if tex_x >= tex_size as usize {
                continue;
            }

            for y in draw_start_y..draw_end_y {
                let y = y as usize;
                if y >= h {
                    break;
                }

                let d = y as i32 - (h as i32 / 2 - sprite_h / 2);
                let tex_y = (d * tex_size / sprite_h) as usize;
                if tex_y >= tex_size as usize {
                    continue;
                }

                let c = tex.sample(tex_x, tex_y);
                // Magenta = transparent
                if c.0 == 255 && c.1 == 0 && c.2 == 255 {
                    continue;
                }

                let fogged = renderer::apply_fog(c, fog);

                // Apply tint (40% blend toward tint color)
                let final_color = if let Some(tint) = sprite.tint {
                    let blend = 0.4;
                    (
                        (fogged.0 as f64 * (1.0 - blend) + tint.0 as f64 * blend) as u8,
                        (fogged.1 as f64 * (1.0 - blend) + tint.1 as f64 * blend) as u8,
                        (fogged.2 as f64 * (1.0 - blend) + tint.2 as f64 * blend) as u8,
                    )
                } else {
                    fogged
                };

                screen.set_pixel(x, y, final_color);
            }
        }
    }
}

