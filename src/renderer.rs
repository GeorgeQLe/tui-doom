/// Screen buffer with half-block rendering and ANSI output.
/// Uses ▀ (U+2580) with fg=top pixel, bg=bottom pixel to get 2 vertical pixels per cell.

use crate::map::{Map, WallType};
use crate::player::Player;
use crate::raycaster::{self, WallHit};
use crate::textures::{TextureSet, TEX_SIZE};
use std::fmt::Write;
use std::io::{self, Write as IoWrite};

const TEX_MASK: usize = TEX_SIZE - 1;
const FOG_START: f64 = 4.0;
const FOG_END: f64 = 22.0;

pub struct ScreenBuffer {
    pub width: usize,
    pub height: usize, // full pixel height including HUD (2x terminal rows)
    pixels: Vec<(u8, u8, u8)>,
    output: String,
    z_buffer: Vec<f64>,
    /// Cells on the terminal now, as (top, bottom). Empty means unknown.
    shown: Vec<((u8, u8, u8), (u8, u8, u8))>,
}

impl ScreenBuffer {
    pub fn new(term_cols: usize, term_rows: usize) -> Self {
        let width = term_cols;
        let height = (term_rows.max(3) - 1) * 2;
        ScreenBuffer {
            width,
            height,
            pixels: vec![(0, 0, 0); width * height],
            output: String::with_capacity(width * height * 20),
            z_buffer: vec![f64::MAX; width],
            shown: Vec::new(),
        }
    }

    pub fn resize(&mut self, term_cols: usize, term_rows: usize) {
        self.width = term_cols;
        self.height = (term_rows.max(3) - 1) * 2;
        self.pixels.resize(self.width * self.height, (0, 0, 0));
        self.z_buffer.resize(self.width, f64::MAX);
        self.shown.clear();
    }

    pub fn z_buffer(&self) -> &[f64] {
        &self.z_buffer
    }

    pub fn set_pixel(&mut self, x: usize, y: usize, color: (u8, u8, u8)) {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x] = color;
        }
    }

    pub fn get_pixel(&self, x: usize, y: usize) -> (u8, u8, u8) {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x]
        } else {
            (0, 0, 0)
        }
    }

    pub fn clear(&mut self) {
        self.pixels.fill((0, 0, 0));
        self.z_buffer.fill(f64::MAX);
    }

    /// Capture a snapshot of the current pixel buffer for screen wipe.
    pub fn capture_snapshot(&self) -> Vec<(u8, u8, u8)> {
        self.pixels.clone()
    }

    /// Render DOOM-style melt wipe between old and current frame.
    pub fn render_wipe(&mut self, old_pixels: &[(u8, u8, u8)], progress: f64, column_seeds: &[u32]) {
        let w = self.width;
        let h = self.height;
        for x in 0..w {
            let seed = column_seeds.get(x).copied().unwrap_or(0);
            let delay = (seed % 40) as f64 / 40.0 * 0.3;
            let col_progress = ((progress - delay) / 0.7).clamp(0.0, 1.0);
            let drop = (col_progress * h as f64) as usize;
            for y in 0..h {
                let idx = y * w + x;
                if idx >= self.pixels.len() {
                    break;
                }
                if y < drop {
                    // Show old pixels shifted down
                    let src_y = y + h - drop;
                    let src_idx = src_y * w + x;
                    if src_idx < old_pixels.len() {
                        self.pixels[idx] = old_pixels[src_idx];
                    }
                }
                // else: keep new frame pixels
            }
        }
    }

    pub fn render_frame(
        &mut self,
        player: &Player,
        hits: &[WallHit],
        textures: &TextureSet,
        viewport_h: usize,
        game_time: f64,
        map: &Map,
    ) {
        let w = self.width;
        let h = viewport_h;

        // Draw floor and ceiling using scanline approach
        let mut floor_row = Vec::new();
        for y in (h / 2)..h {
            raycaster::cast_floor_row(player, y as i32, w, h, &mut floor_row);
            let ceil_y = h - 1 - y;

            for x in 0..w {
                let (tex_x, tex_y, dist) = floor_row[x];
                let fog = fog_factor(dist);

                // Get world-space floor coords for tile lookup
                let (world_fx, world_fy) = raycaster::floor_world_coords(player, x, y as i32, w, h);
                let tile_x = world_fx.floor() as i32;
                let tile_y = world_fy.floor() as i32;
                let floor_tile = map.get(tile_x, tile_y);

                let fc = textures.floor.sample(tex_x, tex_y);
                let fc = apply_fog(fc, fog);

                // Apply floor tinting for hazardous tiles
                let fc = match floor_tile {
                    WallType::Lava => {
                        let flicker = ((game_time * 8.0 + x as f64 * 0.1).sin() * 0.15 + 0.85) as f64;
                        let blend = 0.5 * flicker;
                        (
                            (fc.0 as f64 * (1.0 - blend) + 200.0 * blend).min(255.0) as u8,
                            (fc.1 as f64 * (1.0 - blend) + 80.0 * blend).min(255.0) as u8,
                            (fc.2 as f64 * (1.0 - blend) + 20.0 * blend).min(255.0) as u8,
                        )
                    }
                    WallType::Slime => {
                        let blend = 0.4;
                        (
                            (fc.0 as f64 * (1.0 - blend) + 30.0 * blend).min(255.0) as u8,
                            (fc.1 as f64 * (1.0 - blend) + 150.0 * blend).min(255.0) as u8,
                            (fc.2 as f64 * (1.0 - blend) + 50.0 * blend).min(255.0) as u8,
                        )
                    }
                    _ => fc,
                };

                self.set_pixel(x, y, fc);

                let cc = textures.ceiling.sample(tex_x, tex_y);
                self.set_pixel(x, ceil_y, apply_fog(cc, fog));
            }
        }

        // Draw walls
        for (x, hit) in hits.iter().enumerate() {
            // Write z-buffer
            if x < self.z_buffer.len() {
                self.z_buffer[x] = hit.perp_dist;
            }

            let tex = textures.wall(hit.wall_type);
            let tex_x = (hit.wall_x * TEX_SIZE as f64) as usize & TEX_MASK;
            let fog = fog_factor(hit.perp_dist);

            let side_shade: f64 = if hit.side == 1 { 0.8 } else { 1.0 };

            // Key door pulse effect
            let door_pulse = match hit.wall_type {
                WallType::LockedDoorRed | WallType::LockedDoorBlue | WallType::LockedDoorYellow => {
                    0.8 + 0.2 * (game_time * 3.0).sin()
                }
                _ => 1.0,
            };

            // Door sliding: shift draw region
            let (actual_start, tex_v_offset) = if hit.wall_type.is_door_like() {
                let shift = (hit.door_open_pct * hit.line_height as f64) as i32;
                let new_start = (hit.draw_start - shift).max(0);
                (new_start, shift)
            } else {
                (hit.draw_start, 0)
            };

            let actual_end = hit.draw_end.min(viewport_h as i32 - 1);

            for y in actual_start..=actual_end {
                let d = y as i32 - (h as i32 / 2 - hit.line_height / 2) + tex_v_offset;
                if d < 0 {
                    continue;
                }
                let tex_y =
                    ((d as f64 * TEX_SIZE as f64) / hit.line_height as f64) as i32 & TEX_MASK as i32;
                let tex_y = tex_y as usize;

                let c = tex.sample(tex_x, tex_y);
                let c = (
                    (c.0 as f64 * side_shade * door_pulse) as u8,
                    (c.1 as f64 * side_shade * door_pulse) as u8,
                    (c.2 as f64 * side_shade * door_pulse) as u8,
                );
                self.set_pixel(x, y as usize, apply_fog(c, fog));
            }
        }
    }

    /// Apply red damage flash tint to the entire viewport.
    pub fn apply_damage_flash(&mut self, intensity: f64, viewport_h: usize) {
        if intensity <= 0.0 {
            return;
        }
        let blend = (intensity / 0.3).min(1.0) * 0.3; // Max 30% red overlay
        for y in 0..viewport_h {
            for x in 0..self.width {
                let idx = y * self.width + x;
                if idx < self.pixels.len() {
                    let (r, g, b) = self.pixels[idx];
                    let nr = ((r as f64 * (1.0 - blend)) + (255.0 * blend)) as u8;
                    let ng = (g as f64 * (1.0 - blend)) as u8;
                    let nb = (b as f64 * (1.0 - blend)) as u8;
                    self.pixels[idx] = (nr, ng, nb);
                }
            }
        }
    }

    /// Apply a vignette tint at viewport edges (for low-health pulse).
    pub fn apply_vignette_tint(&mut self, viewport_h: usize, color: (u8, u8, u8), intensity: f64) {
        if intensity <= 0.0 {
            return;
        }
        let w = self.width;
        let h = viewport_h;
        let edge = 8.max(w / 10); // vignette band width
        for y in 0..h {
            for x in 0..w {
                let dx = x.min(w - 1 - x);
                let dy = y.min(h - 1 - y);
                let d = dx.min(dy);
                if d < edge {
                    let t = (1.0 - d as f64 / edge as f64) * intensity;
                    let idx = y * w + x;
                    if idx < self.pixels.len() {
                        let (r, g, b) = self.pixels[idx];
                        let nr = (r as f64 * (1.0 - t) + color.0 as f64 * t) as u8;
                        let ng = (g as f64 * (1.0 - t) + color.1 as f64 * t) as u8;
                        let nb = (b as f64 * (1.0 - t) + color.2 as f64 * t) as u8;
                        self.pixels[idx] = (nr, ng, nb);
                    }
                }
            }
        }
    }

    /// Apply muzzle flash: radial brightness boost from screen center.
    pub fn apply_muzzle_flash(&mut self, viewport_h: usize, intensity: f64, flash_color: (u8, u8, u8)) {
        if intensity <= 0.0 {
            return;
        }
        let w = self.width;
        let h = viewport_h;
        let cx = w as f64 / 2.0;
        let cy = h as f64 / 2.0;
        let max_dist = ((cx * cx + cy * cy) as f64).sqrt();
        let blend = intensity.min(1.0) * 0.15;

        for y in 0..h {
            for x in 0..w {
                let dx = x as f64 - cx;
                let dy = y as f64 - cy;
                let dist = (dx * dx + dy * dy).sqrt();
                let falloff = (1.0 - dist / max_dist).max(0.0);
                let t = blend * falloff;

                let idx = y * w + x;
                if idx < self.pixels.len() {
                    let (r, g, b) = self.pixels[idx];
                    let nr = (r as f64 * (1.0 - t) + flash_color.0 as f64 * t + r as f64 * t * 0.5).min(255.0) as u8;
                    let ng = (g as f64 * (1.0 - t) + flash_color.1 as f64 * t + g as f64 * t * 0.5).min(255.0) as u8;
                    let nb = (b as f64 * (1.0 - t) + flash_color.2 as f64 * t + b as f64 * t * 0.5).min(255.0) as u8;
                    self.pixels[idx] = (nr, ng, nb);
                }
            }
        }
    }

    /// Dim entire viewport by blending towards black.
    pub fn dim_viewport(&mut self, viewport_h: usize, amount: f64) {
        let factor = 1.0 - amount;
        for y in 0..viewport_h {
            for x in 0..self.width {
                let idx = y * self.width + x;
                if idx < self.pixels.len() {
                    let (r, g, b) = self.pixels[idx];
                    self.pixels[idx] = (
                        (r as f64 * factor) as u8,
                        (g as f64 * factor) as u8,
                        (b as f64 * factor) as u8,
                    );
                }
            }
        }
    }

    pub fn flush(&mut self) {
        self.encode_changes();
        if self.output.is_empty() {
            return;
        }
        let stdout = io::stdout();
        let mut lock = stdout.lock();
        let _ = lock.write_all(self.output.as_bytes());
        let _ = lock.flush();
    }

    /// Write into `output` only the cells that differ from what is on screen.
    fn encode_changes(&mut self) {
        self.output.clear();
        let rows = self.height / 2;
        let cells = rows * self.width;
        let full = self.shown.len() != cells;
        if full {
            self.shown.clear();
            self.shown.resize(cells, ((0, 0, 0), (0, 0, 0)));
        }

        let mut colors = None;
        for row in 0..rows {
            // Column the cursor is at in this row, if it is in this row.
            let mut cursor = None;
            for col in 0..self.width {
                let top = self.pixels[(row * 2) * self.width + col];
                let bot = self.pixels[(row * 2 + 1) * self.width + col];
                let cell = &mut self.shown[row * self.width + col];
                if !full && *cell == (top, bot) {
                    continue;
                }
                *cell = (top, bot);

                if cursor != Some(col) {
                    let _ = write!(self.output, "\x1b[{};{}H", row + 1, col + 1);
                }
                if colors != Some((top, bot)) {
                    let _ = write!(
                        self.output,
                        "\x1b[38;2;{};{};{};48;2;{};{};{}m",
                        top.0, top.1, top.2, bot.0, bot.1, bot.2
                    );
                    colors = Some((top, bot));
                }
                self.output.push('\u{2580}');
                cursor = Some(col + 1);
            }
        }

        if !self.output.is_empty() {
            self.output.push_str("\x1b[0m");
        }
    }
}

pub fn fog_factor(dist: f64) -> f64 {
    if dist <= FOG_START {
        1.0
    } else if dist >= FOG_END {
        0.08
    } else {
        let t = (dist - FOG_START) / (FOG_END - FOG_START);
        (1.0 - t * t).max(0.08)
    }
}

pub fn apply_fog(color: (u8, u8, u8), fog: f64) -> (u8, u8, u8) {
    (
        (color.0 as f64 * fog) as u8,
        (color.1 as f64 * fog) as u8,
        (color.2 as f64 * fog) as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draw `output` onto a cell grid the way a terminal does, without
    /// resetting the column on a line feed.
    fn draw(output: &str, grid: &mut [((u8, u8, u8), (u8, u8, u8))], width: usize) {
        let (mut row, mut col) = (0, 0);
        let mut colors = ((0, 0, 0), (0, 0, 0));
        let mut chars = output.chars();
        while let Some(c) = chars.next() {
            match c {
                '\u{2580}' => {
                    grid[row * width + col] = colors;
                    col += 1;
                }
                '\x1b' => {
                    assert_eq!(chars.next(), Some('['));
                    let mut args = String::new();
                    let end = loop {
                        match chars.next().unwrap() {
                            c @ ('H' | 'm') => break c,
                            c => args.push(c),
                        }
                    };
                    let n: Vec<usize> = args.split(';').map(|a| a.parse().unwrap()).collect();
                    if end == 'H' {
                        (row, col) = (n[0] - 1, n[1] - 1);
                    } else if n.len() > 1 {
                        let rgb = |i: usize| (n[i] as u8, n[i + 1] as u8, n[i + 2] as u8);
                        colors = (rgb(2), rgb(7));
                    }
                }
                other => panic!("unexpected {other:?} in output"),
            }
        }
    }

    fn cells(screen: &ScreenBuffer) -> Vec<((u8, u8, u8), (u8, u8, u8))> {
        (0..screen.pixels.len())
            .filter(|i| (i / screen.width) % 2 == 0)
            .map(|i| (screen.pixels[i], screen.pixels[i + screen.width]))
            .collect()
    }

    #[test]
    fn terminal_shows_every_frame() {
        let mut screen = ScreenBuffer::new(20, 9);
        let mut grid = vec![((1, 1, 1), (1, 1, 1)); 20 * 8];
        let mut seed = 1u32;
        for _ in 0..200 {
            for pixel in screen.pixels.iter_mut() {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                if seed >> 29 == 0 {
                    *pixel = ((seed >> 8) as u8 & 3, 0, 9);
                }
            }
            screen.encode_changes();
            draw(&screen.output, &mut grid, 20);
            assert!(grid == cells(&screen));
        }
    }

    #[test]
    fn unchanged_frame_writes_nothing() {
        let mut screen = ScreenBuffer::new(20, 9);
        screen.encode_changes();
        assert!(!screen.output.is_empty(), "the first frame draws every cell");
        screen.encode_changes();
        assert!(screen.output.is_empty());
    }

    #[test]
    fn resize_redraws_everything() {
        let mut screen = ScreenBuffer::new(20, 9);
        screen.encode_changes();
        screen.resize(20, 9);
        screen.encode_changes();
        assert_eq!(screen.output.matches('\u{2580}').count(), 20 * 8);
    }
}
