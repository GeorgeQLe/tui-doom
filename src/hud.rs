/// HUD: status bar, minimap, crosshair, weapon sprite rendering, overlays.

use crate::door::DoorManager;
use crate::entity::Enemy;
use crate::game::HudMessage;
use crate::map::{Map, WallType};
use crate::player::Player;
use crate::renderer::ScreenBuffer;
use crate::stats::{LevelStats, GameStats};
use crate::weapon::{WeaponAnim, WeaponState, WeaponType};

/// Number of pixel rows reserved for the HUD at the bottom.
pub const HUD_PIXEL_ROWS: usize = 6;

pub fn render_crosshair(screen: &mut ScreenBuffer, viewport_h: usize) {
    let cx = screen.width / 2;
    let cy = viewport_h / 2;
    let green = (0, 255, 0);

    screen.set_pixel(cx, cy, green);
    if cx > 0 {
        screen.set_pixel(cx - 1, cy, green);
    }
    screen.set_pixel(cx + 1, cy, green);
    if cy > 0 {
        screen.set_pixel(cx, cy - 1, green);
    }
    screen.set_pixel(cx, cy + 1, green);
}

pub fn render_hud(
    screen: &mut ScreenBuffer,
    player: &Player,
    weapons: &WeaponState,
    fps: f64,
    viewport_h: usize,
    score: u32,
) {
    let w = screen.width;
    let hud_y = viewport_h;
    let hud_h = HUD_PIXEL_ROWS;

    // Dark gray background
    for y in hud_y..hud_y + hud_h {
        for x in 0..w {
            screen.set_pixel(x, y, (30, 30, 30));
        }
    }

    // Draw separator line
    for x in 0..w {
        screen.set_pixel(x, hud_y, (60, 60, 60));
    }

    // Health - left side
    let health_color = if player.health < 25 {
        (255, 50, 50)
    } else if player.health < 50 {
        (255, 255, 50)
    } else {
        (255, 255, 255)
    };

    // Draw "HP" label
    draw_text(screen, 2, hud_y + 2, "HP", (150, 150, 150));

    // Health number
    let hp_str = format!("{}", player.health.max(0));
    draw_text(screen, 14, hud_y + 2, &hp_str, health_color);

    // Health bar (small)
    let bar_x = 30;
    let bar_w = 30.min(w.saturating_sub(bar_x + 5));
    let filled = (player.health.max(0) as usize * bar_w) / 100;
    for x in bar_x..bar_x + bar_w {
        let color = if x - bar_x < filled {
            health_color
        } else {
            (60, 60, 60)
        };
        screen.set_pixel(x, hud_y + 2, color);
        screen.set_pixel(x, hud_y + 3, color);
    }

    // Armor bar (blue, after health)
    if player.armor > 0 {
        let armor_x = bar_x + bar_w + 4;
        draw_text(screen, armor_x, hud_y + 2, "AR", (100, 100, 255));
        let armor_bar_x = armor_x + 12;
        let armor_bar_w = 20.min(w.saturating_sub(armor_bar_x + 5));
        let armor_filled = (player.armor.max(0) as usize * armor_bar_w) / 100;
        for x in armor_bar_x..armor_bar_x + armor_bar_w {
            let color = if x - armor_bar_x < armor_filled {
                (50, 100, 255)
            } else {
                (60, 60, 60)
            };
            screen.set_pixel(x, hud_y + 2, color);
            screen.set_pixel(x, hud_y + 3, color);
        }
    }

    // Key indicators
    let key_x = w.saturating_sub(50);
    let key_colors = [(255, 0, 0), (0, 100, 255), (255, 255, 0)];
    for (i, &has_key) in player.keys.iter().enumerate() {
        if has_key {
            let kx = key_x + i * 6;
            for dy in 0..3 {
                for dx in 0..4 {
                    screen.set_pixel(kx + dx, hud_y + 2 + dy, key_colors[i]);
                }
            }
        }
    }

    // Berserk indicator
    if player.berserk_timer > 0.0 {
        draw_text(screen, key_x.saturating_sub(24), hud_y + 2, "BSRK", (255, 50, 50));
    }

    // Score display
    let score_str = format!("{}", score);
    let score_label_x = bar_x;
    if player.armor == 0 {
        draw_text(screen, score_label_x + 34, hud_y + 2, "SC", (200, 200, 100));
        draw_text(screen, score_label_x + 46, hud_y + 2, &score_str, (255, 255, 150));
    }

    // Weapon + ammo - center
    let center = w / 2;
    let name = weapons.weapon_name();
    let ammo_val = weapons.current_ammo();
    let ammo = if ammo_val < 0 { "INF".to_string() } else { format!("{}", ammo_val) };
    let text = format!("{} {}", name, ammo);
    let text_start = center.saturating_sub(text.len() * 4 / 2);
    draw_text(screen, text_start, hud_y + 2, &text, (200, 200, 255));

    // FPS - right side
    let fps_str = format!("{:.0}FPS", fps);
    let fps_start = w.saturating_sub(fps_str.len() * 4 + 4);
    draw_text(screen, fps_start, hud_y + 2, &fps_str, (255, 255, 0));
}

/// Render weapon sprite at bottom-center of viewport.
pub fn render_weapon(
    screen: &mut ScreenBuffer,
    weapons: &WeaponState,
    viewport_h: usize,
) {
    let w = screen.width;
    let center_x = w / 2;

    // Bob offset
    let bob_y = (weapons.bob_timer.sin() * 2.0) as i32;

    // Weapon switch offset
    let switch_offset = match weapons.anim {
        WeaponAnim::Lowering => {
            let t = (weapons.anim_timer / 0.15).min(1.0);
            (t * 20.0) as i32
        }
        WeaponAnim::Raising => {
            let t = (weapons.anim_timer / 0.15).min(1.0);
            ((1.0 - t) * 20.0) as i32
        }
        _ => 0,
    };

    // Weapon size
    let wep_w = 24_i32;
    let wep_h = 20_i32;
    let base_y = viewport_h as i32 - wep_h - 2 + bob_y + switch_offset;
    let base_x = center_x as i32 - wep_w / 2;

    // Don't render weapon during lowering/raising if fully off-screen
    if base_y > viewport_h as i32 {
        return;
    }

    match weapons.anim {
        WeaponAnim::Idle | WeaponAnim::Lowering | WeaponAnim::Raising => {
            draw_weapon_idle(screen, base_x, base_y, weapons.current);
        }
        WeaponAnim::Firing1 => {
            draw_weapon_idle(screen, base_x, base_y - 3, weapons.current);
            // Muzzle flash
            draw_muzzle_flash(screen, center_x as i32, base_y - 5);
        }
        WeaponAnim::Firing2 => {
            draw_weapon_idle(screen, base_x, base_y + 2, weapons.current);
        }
    }
}

fn draw_weapon_idle(screen: &mut ScreenBuffer, bx: i32, by: i32, wtype: WeaponType) {
    match wtype {
        WeaponType::Pistol => {
            let barrel_color = (160, 160, 170);
            let grip_color = (100, 80, 60);
            for x in 0..18 {
                for y in 0..4 {
                    let px = bx + x + 3;
                    let py = by + y + 4;
                    if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, barrel_color); }
                }
            }
            for x in 0..6 {
                for y in 0..12 {
                    let px = bx + x + 9;
                    let py = by + y + 8;
                    if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, grip_color); }
                }
            }
        }
        WeaponType::Shotgun => {
            let barrel_color = (140, 140, 150);
            let grip_color = (120, 80, 40);
            for x in 0..20 {
                for y in 0..6 {
                    let px = bx + x + 2;
                    let py = by + y + 3;
                    if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, barrel_color); }
                }
            }
            for x in 0..6 {
                for y in 0..12 {
                    let px = bx + x + 9;
                    let py = by + y + 8;
                    if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, grip_color); }
                }
            }
        }
        WeaponType::Chainsaw => {
            let blade_color = (180, 180, 190);
            let body_color = (200, 160, 50);
            let grip_color = (80, 60, 40);
            // Blade (long horizontal)
            for x in 0..22 {
                for y in 0..3 {
                    let px = bx + x + 1;
                    let py = by + y + 5;
                    if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, blade_color); }
                }
            }
            // Teeth on blade
            for i in (0..22).step_by(3) {
                let px = bx + i + 1;
                let py = by + 4;
                if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, (200, 200, 210)); }
            }
            // Body
            for x in 0..10 {
                for y in 0..8 {
                    let px = bx + x + 7;
                    let py = by + y + 8;
                    if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, body_color); }
                }
            }
            // Grip
            for x in 0..6 {
                for y in 0..6 {
                    let px = bx + x + 9;
                    let py = by + y + 14;
                    if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, grip_color); }
                }
            }
        }
        WeaponType::RocketLauncher => {
            let tube_color = (80, 100, 80);
            let grip_color = (100, 80, 60);
            // Tube (wide barrel)
            for x in 0..20 {
                for y in 0..8 {
                    let px = bx + x + 2;
                    let py = by + y + 2;
                    if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, tube_color); }
                }
            }
            // Opening
            for y in 0..6 {
                let px = bx + 1;
                let py = by + y + 3;
                if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, (40, 40, 40)); }
            }
            // Grip
            for x in 0..6 {
                for y in 0..10 {
                    let px = bx + x + 9;
                    let py = by + y + 10;
                    if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, grip_color); }
                }
            }
        }
        WeaponType::PlasmaRifle => {
            let body_color = (60, 80, 160);
            let accent_color = (100, 200, 255);
            let grip_color = (80, 80, 100);
            // Body
            for x in 0..18 {
                for y in 0..5 {
                    let px = bx + x + 3;
                    let py = by + y + 4;
                    if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, body_color); }
                }
            }
            // Glowing front
            for y in 0..3 {
                let px = bx + 2;
                let py = by + y + 5;
                if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, accent_color); }
                let px2 = bx + 3;
                if px2 >= 0 { screen.set_pixel(px2 as usize, py as usize, accent_color); }
            }
            // Grip
            for x in 0..6 {
                for y in 0..10 {
                    let px = bx + x + 9;
                    let py = by + y + 9;
                    if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, grip_color); }
                }
            }
        }
        WeaponType::BFG => {
            let body_color = (40, 120, 60);
            let accent_color = (100, 255, 128);
            let grip_color = (60, 80, 50);
            // Wide body
            for x in 0..22 {
                for y in 0..8 {
                    let px = bx + x + 1;
                    let py = by + y + 2;
                    if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, body_color); }
                }
            }
            // Glowing muzzle
            for y in 0..6 {
                for x in 0..4 {
                    let px = bx + x;
                    let py = by + y + 3;
                    if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, accent_color); }
                }
            }
            // Energy coils on top
            for x in (4..20).step_by(4) {
                let px = bx + x;
                let py = by + 1;
                if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, accent_color); }
            }
            // Grip
            for x in 0..8 {
                for y in 0..10 {
                    let px = bx + x + 8;
                    let py = by + y + 10;
                    if px >= 0 && py >= 0 { screen.set_pixel(px as usize, py as usize, grip_color); }
                }
            }
        }
    }
}

fn draw_muzzle_flash(screen: &mut ScreenBuffer, cx: i32, cy: i32) {
    let colors = [(255, 255, 200), (255, 255, 100), (255, 200, 50)];
    for r in 0..3 {
        let color = colors[r];
        let radius = (3 - r) as i32;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                if dx * dx + dy * dy <= radius * radius {
                    let px = cx + dx;
                    let py = cy + dy;
                    if px >= 0 && py >= 0 {
                        screen.set_pixel(px as usize, py as usize, color);
                    }
                }
            }
        }
    }
}

pub fn render_minimap(
    screen: &mut ScreenBuffer,
    player: &Player,
    map: &Map,
    doors: &DoorManager,
    enemies: &[Enemy],
    viewport_h: usize,
) {
    let map_pixels = 40_usize; // 40×40 pixel minimap
    let cells = 20_usize; // Show 20×20 area centered on player
    let cell_size = map_pixels / cells; // 2 pixels per cell

    // Position: top-right corner
    let map_x = screen.width.saturating_sub(map_pixels + 4);
    let map_y = 4_usize;

    // Player's grid position (center of minimap)
    let pcx = player.x.floor() as i32;
    let pcy = player.y.floor() as i32;
    let half = cells as i32 / 2;

    // Draw map cells
    for cy in 0..cells {
        for cx in 0..cells {
            let world_x = pcx - half + cx as i32;
            let world_y = pcy - half + cy as i32;
            let wt = map.get(world_x, world_y);

            let color = match wt {
                WallType::Empty | WallType::ExitTile => (10, 10, 10),
                WallType::Brick => (100, 30, 30),
                WallType::Stone => (100, 100, 100),
                WallType::Wood => (100, 70, 30),
                WallType::Metal => (80, 85, 100),
                WallType::Door => {
                    if doors.is_passable(world_x, world_y) {
                        (80, 80, 20)
                    } else {
                        (200, 200, 50)
                    }
                }
                WallType::LockedDoorRed => (200, 50, 50),
                WallType::LockedDoorBlue => (50, 50, 200),
                WallType::LockedDoorYellow => (200, 200, 50),
                WallType::SecretWall => (100, 100, 100), // looks like normal wall
                WallType::Lava => (200, 80, 20),
                WallType::Slime => (30, 150, 50),
                WallType::Switch => (255, 255, 100),
                WallType::ToggleWall => (150, 150, 150),
            };

            for py in 0..cell_size {
                for px in 0..cell_size {
                    let sx = map_x + cx * cell_size + px;
                    let sy = map_y + cy * cell_size + py;
                    if sy < viewport_h {
                        // Blend 50% with existing
                        let existing = screen.get_pixel(sx, sy);
                        let blended = (
                            ((existing.0 as u16 + color.0 as u16) / 2) as u8,
                            ((existing.1 as u16 + color.1 as u16) / 2) as u8,
                            ((existing.2 as u16 + color.2 as u16) / 2) as u8,
                        );
                        screen.set_pixel(sx, sy, blended);
                    }
                }
            }
        }
    }

    // Draw enemies as red dots
    for enemy in enemies {
        if enemy.state == crate::entity::EnemyState::Dead {
            continue;
        }
        let ex = enemy.x.floor() as i32 - pcx + half;
        let ey = enemy.y.floor() as i32 - pcy + half;
        if ex >= 0 && ex < cells as i32 && ey >= 0 && ey < cells as i32 {
            let sx = map_x + ex as usize * cell_size;
            let sy = map_y + ey as usize * cell_size;
            if sy < viewport_h {
                screen.set_pixel(sx, sy, (255, 50, 50));
                screen.set_pixel(sx + 1, sy, (255, 50, 50));
                screen.set_pixel(sx, sy + 1, (255, 50, 50));
                screen.set_pixel(sx + 1, sy + 1, (255, 50, 50));
            }
        }
    }

    // Draw player as green dot with direction line
    let player_sx = map_x + half as usize * cell_size;
    let player_sy = map_y + half as usize * cell_size;
    if player_sy < viewport_h {
        screen.set_pixel(player_sx, player_sy, (0, 255, 0));
        screen.set_pixel(player_sx + 1, player_sy, (0, 255, 0));
        screen.set_pixel(player_sx, player_sy + 1, (0, 255, 0));
        screen.set_pixel(player_sx + 1, player_sy + 1, (0, 255, 0));

        // Direction line
        for i in 1..=4 {
            let lx = (player_sx as f64 + player.dir_x * i as f64 * cell_size as f64) as usize;
            let ly = (player_sy as f64 + player.dir_y * i as f64 * cell_size as f64) as usize;
            if ly < viewport_h && lx < screen.width {
                screen.set_pixel(lx, ly, (255, 255, 255));
            }
        }
    }

    // Draw border
    for i in 0..map_pixels + 2 {
        let bx = map_x.saturating_sub(1) + i;
        let by_top = map_y.saturating_sub(1);
        let by_bot = map_y + map_pixels;
        if by_top < viewport_h {
            screen.set_pixel(bx, by_top, (80, 80, 80));
        }
        if by_bot < viewport_h {
            screen.set_pixel(bx, by_bot, (80, 80, 80));
        }
    }
    for i in 0..map_pixels {
        let bx_left = map_x.saturating_sub(1);
        let bx_right = map_x + map_pixels;
        let by = map_y + i;
        if by < viewport_h {
            screen.set_pixel(bx_left, by, (80, 80, 80));
            screen.set_pixel(bx_right, by, (80, 80, 80));
        }
    }
}

/// Render HUD messages stacked near top-center.
pub fn render_messages(screen: &mut ScreenBuffer, messages: &[HudMessage], viewport_h: usize) {
    let w = screen.width;
    for (i, msg) in messages.iter().enumerate().take(3) {
        let alpha = if msg.timer < 0.5 {
            msg.timer / 0.5
        } else {
            1.0
        };
        let color = (
            (msg.color.0 as f64 * alpha) as u8,
            (msg.color.1 as f64 * alpha) as u8,
            (msg.color.2 as f64 * alpha) as u8,
        );
        let text_w = msg.text.len() * 4;
        let x = w.saturating_sub(text_w) / 2;
        let y = 4 + i * 7;
        if y + 5 < viewport_h {
            draw_text(screen, x, y, &msg.text, color);
        }
    }
}

/// Death overlay: increasing red tint, after 1.5s show "YOU DIED".
pub fn render_death_overlay(screen: &mut ScreenBuffer, viewport_h: usize, death_timer: f64) {
    let tint = (death_timer / 1.5).min(1.0) * 0.6;
    let w = screen.width;
    for y in 0..viewport_h {
        for x in 0..w {
            let idx = y * w + x;
            if idx < screen.width * screen.height {
                let (r, g, b) = screen.get_pixel(x, y);
                let nr = (r as f64 * (1.0 - tint) + 180.0 * tint) as u8;
                let ng = (g as f64 * (1.0 - tint)) as u8;
                let nb = (b as f64 * (1.0 - tint)) as u8;
                screen.set_pixel(x, y, (nr, ng, nb));
            }
        }
    }

    if death_timer >= 1.5 && viewport_h >= 12 {
        let text = "YOU DIED";
        let text_w = text.len() * 4;
        let x = w.saturating_sub(text_w) / 2;
        let y = viewport_h.saturating_sub(10) / 2;
        draw_text(screen, x, y, text, (255, 50, 50));
        let sub = "PRESS ANY KEY";
        let sub_w = sub.len() * 4;
        let sx = w.saturating_sub(sub_w) / 2;
        draw_text(screen, sx, y + 8, sub, (200, 200, 200));
    }
}

/// Level complete overlay with animated stats.
pub fn render_level_complete_overlay(
    screen: &mut ScreenBuffer,
    viewport_h: usize,
    timer: f64,
    stats: &LevelStats,
) {
    let w = screen.width;
    let fade = (timer / 0.5).min(1.0) * 0.4;
    screen.dim_viewport(viewport_h, fade);

    if timer >= 0.3 && viewport_h >= 40 {
        let text = "LEVEL COMPLETE";
        let text_w = text.len() * 4;
        let x = w.saturating_sub(text_w) / 2;
        let base_y = viewport_h / 2 - 20;
        draw_text(screen, x, base_y, text, (255, 255, 100));

        // Animated stat lines - each appears 0.3s after previous
        let line_h = 8;
        let stat_x = w / 2 - 40;

        // Kills
        if timer >= 0.6 {
            let anim_t = ((timer - 0.6) / 0.5).min(1.0);
            let shown_pct = (stats.kill_pct() as f64 * anim_t) as usize;
            let kills_text = format!("KILLS  {}  {}PCT", stats.kills, shown_pct);
            draw_text(screen, stat_x, base_y + line_h, &kills_text, (255, 200, 200));
        }

        // Items
        if timer >= 0.9 {
            let anim_t = ((timer - 0.9) / 0.5).min(1.0);
            let shown_pct = (stats.item_pct() as f64 * anim_t) as usize;
            let items_text = format!("ITEMS  {}  {}PCT", stats.items, shown_pct);
            draw_text(screen, stat_x, base_y + line_h * 2, &items_text, (200, 255, 200));
        }

        // Secrets
        if timer >= 1.2 {
            let anim_t = ((timer - 1.2) / 0.5).min(1.0);
            let shown_pct = (stats.secret_pct() as f64 * anim_t) as usize;
            let secrets_text = format!("SECRETS  {}  {}PCT", stats.secrets, shown_pct);
            draw_text(screen, stat_x, base_y + line_h * 3, &secrets_text, (200, 200, 255));
        }

        // Time
        if timer >= 1.5 {
            let mins = stats.time as u32 / 60;
            let secs = stats.time as u32 % 60;
            let par_mins = stats.par_time as u32 / 60;
            let par_secs = stats.par_time as u32 % 60;
            let time_text = format!("TIME {}..{} PAR {}..{}", mins, secs, par_mins, par_secs);
            draw_text(screen, stat_x, base_y + line_h * 4, &time_text, (255, 255, 200));
        }

        // Score
        if timer >= 1.8 {
            let score_text = format!("SCORE {}", stats.score());
            let score_w = score_text.len() * 4;
            let sx = w.saturating_sub(score_w) / 2;
            draw_text(screen, sx, base_y + line_h * 5 + 2, &score_text, (255, 255, 0));
        }
    } else if timer >= 0.3 {
        let text = "LEVEL COMPLETE";
        let text_w = text.len() * 4;
        let x = w.saturating_sub(text_w) / 2;
        let y = viewport_h.saturating_sub(10) / 2;
        draw_text(screen, x, y, text, (255, 255, 100));
    }
}

/// Victory screen with cumulative stats.
pub fn render_victory_screen(screen: &mut ScreenBuffer, game_stats: &GameStats) {
    let w = screen.width;
    let h = screen.height;
    // Black background
    for y in 0..h {
        for x in 0..w {
            screen.set_pixel(x, y, (0, 0, 0));
        }
    }
    let text1 = "CONGRATULATIONS";
    let t1_w = text1.len() * 4;
    let x1 = w.saturating_sub(t1_w) / 2;
    draw_text(screen, x1, h / 2 - 20, text1, (255, 255, 0));

    let level_count = game_stats.levels.len();
    let text2 = format!("YOU SURVIVED ALL {} LEVELS", level_count);
    let t2_w = text2.len() * 4;
    let x2 = w.saturating_sub(t2_w) / 2;
    draw_text(screen, x2, h / 2 - 10, &text2, (200, 200, 200));

    // Total stats
    let total_kills: usize = game_stats.levels.iter().map(|l| l.kills).sum();
    let total_items: usize = game_stats.levels.iter().map(|l| l.items).sum();
    let total_secrets: usize = game_stats.levels.iter().map(|l| l.secrets).sum();
    let stat_text = format!("KILLS {}  ITEMS {}  SECRETS {}", total_kills, total_items, total_secrets);
    let st_w = stat_text.len() * 4;
    let st_x = w.saturating_sub(st_w) / 2;
    draw_text(screen, st_x, h / 2, &stat_text, (200, 200, 255));

    let score_text = format!("TOTAL SCORE {}", game_stats.total_score);
    let sc_w = score_text.len() * 4;
    let sc_x = w.saturating_sub(sc_w) / 2;
    draw_text(screen, sc_x, h / 2 + 10, &score_text, (255, 255, 100));

    let text3 = "PRESS Q TO EXIT";
    let t3_w = text3.len() * 4;
    let x3 = w.saturating_sub(t3_w) / 2;
    draw_text(screen, x3, h / 2 + 22, text3, (150, 150, 150));
}

/// Tiny 3×5 pixel font for HUD text.
pub fn draw_text(screen: &mut ScreenBuffer, x: usize, y: usize, text: &str, color: (u8, u8, u8)) {
    let mut cx = x;
    for ch in text.chars() {
        let glyph = char_glyph(ch);
        for row in 0..5 {
            for col in 0..3 {
                if (glyph[row] >> (2 - col)) & 1 != 0 {
                    screen.set_pixel(cx + col, y + row, color);
                }
            }
        }
        cx += 4; // 3px char + 1px spacing
    }
}

/// Returns 5 rows of 3-bit wide glyph data for a character.
fn char_glyph(ch: char) -> [u8; 5] {
    match ch {
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        'A' => [0b111, 0b101, 0b111, 0b101, 0b101],
        'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        'C' => [0b111, 0b100, 0b100, 0b100, 0b111],
        'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        'E' => [0b111, 0b100, 0b111, 0b100, 0b111],
        'F' => [0b111, 0b100, 0b111, 0b100, 0b100],
        'G' => [0b111, 0b100, 0b101, 0b101, 0b111],
        'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'J' => [0b001, 0b001, 0b001, 0b101, 0b111],
        'K' => [0b101, 0b101, 0b110, 0b101, 0b101],
        'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'N' => [0b101, 0b111, 0b111, 0b111, 0b101],
        'O' => [0b111, 0b101, 0b101, 0b101, 0b111],
        'P' => [0b111, 0b101, 0b111, 0b100, 0b100],
        'Q' => [0b111, 0b101, 0b101, 0b111, 0b011],
        'R' => [0b111, 0b101, 0b111, 0b110, 0b101],
        'S' => [0b111, 0b100, 0b111, 0b001, 0b111],
        'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
        'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        'Y' => [0b101, 0b101, 0b111, 0b010, 0b010],
        'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        ' ' => [0b000, 0b000, 0b000, 0b000, 0b000],
        '-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        '.' => [0b000, 0b000, 0b000, 0b000, 0b010],
        '%' => [0b101, 0b001, 0b010, 0b100, 0b101],
        ':' => [0b000, 0b010, 0b000, 0b010, 0b000],
        '/' => [0b001, 0b001, 0b010, 0b100, 0b100],
        _ => [0b111, 0b111, 0b111, 0b111, 0b111], // Unknown = filled block
    }
}
