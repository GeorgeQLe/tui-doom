/// Procedural texture generation — 64×64 pixel textures for walls, floor, ceiling, sprites.

pub const TEX_SIZE: usize = 64;

pub struct Texture {
    pub pixels: Vec<(u8, u8, u8)>,
}

impl Texture {
    pub fn new() -> Self {
        Texture {
            pixels: vec![(0, 0, 0); TEX_SIZE * TEX_SIZE],
        }
    }

    pub fn sample(&self, x: usize, y: usize) -> (u8, u8, u8) {
        let x = x & (TEX_SIZE - 1);
        let y = y & (TEX_SIZE - 1);
        self.pixels[y * TEX_SIZE + x]
    }
}

pub struct TextureSet {
    pub walls: Vec<Texture>, // index 0=brick, 1=stone, 2=wood, 3=metal, 4=door
    pub floor: Texture,
    pub ceiling: Texture,
}

impl TextureSet {
    pub fn generate() -> Self {
        TextureSet {
            walls: vec![
                gen_brick(),          // 0 → WallType::Brick (1)
                gen_stone(),          // 1 → WallType::Stone (2)
                gen_wood(),           // 2 → WallType::Wood (3)
                gen_metal(),          // 3 → WallType::Metal (4)
                gen_door(),           // 4 → WallType::Door (5)
                gen_door_red(),       // 5 → WallType::LockedDoorRed (6)
                gen_door_blue(),      // 6 → WallType::LockedDoorBlue (7)
                gen_door_yellow(),    // 7 → WallType::LockedDoorYellow (8)
                gen_secret_wall(),    // 8 → WallType::SecretWall (9)
                gen_switch(),         // 9 → WallType::Switch (13)
                gen_toggle_wall(),    // 10 → WallType::ToggleWall (14)
            ],
            floor: gen_floor(),
            ceiling: gen_ceiling(),
        }
    }

    pub fn wall(&self, wall_type: crate::map::WallType) -> &Texture {
        use crate::map::WallType;
        let idx = match wall_type {
            WallType::Brick => 0,
            WallType::Stone => 1,
            WallType::Wood => 2,
            WallType::Metal => 3,
            WallType::Door => 4,
            WallType::LockedDoorRed => 5,
            WallType::LockedDoorBlue => 6,
            WallType::LockedDoorYellow => 7,
            WallType::SecretWall => 8,
            WallType::Switch => 9,
            WallType::ToggleWall => 10,
            _ => 0,
        };
        &self.walls[idx]
    }
}

/// Sprite sheet: enemy, item, and other sprite textures.
pub struct SpriteSheet {
    pub sprites: Vec<Texture>,
    // Indices: 0=imp, 1=demon, 2=sergeant, 3=health_pack, 4=ammo_box, 5=shells, 6=barrel
    // Dead sprites: 7=imp_dead, 8=demon_dead, 9=sergeant_dead
}

impl SpriteSheet {
    pub fn generate() -> Self {
        SpriteSheet {
            sprites: vec![
                gen_imp(),              // 0
                gen_demon(),            // 1
                gen_sergeant(),         // 2
                gen_health_pack(),      // 3
                gen_ammo_box(),         // 4
                gen_shells(),           // 5
                gen_barrel(),           // 6
                gen_imp_dead(),         // 7
                gen_demon_dead(),       // 8
                gen_sergeant_dead(),    // 9
                gen_explosion(),        // 10
                gen_armor_pickup(),     // 11
                gen_berserk_pack(),     // 12
                gen_key_red(),          // 13
                gen_key_blue(),         // 14
                gen_key_yellow(),       // 15
                gen_fireball(),         // 16
                gen_cacodemon(),        // 17
                gen_cacodemon_fireball(), // 18
                gen_cacodemon_dead(),   // 19
                gen_rocket_projectile(), // 20
                gen_plasma_bolt(),       // 21
                gen_rocket_explosion(),  // 22
                gen_cells_pickup(),      // 23
                gen_rocket_ammo_pickup(), // 24
                gen_baron(),             // 25
                gen_baron_dead(),        // 26
                gen_baron_fireball(),    // 27
                gen_lost_soul(),         // 28
                gen_lost_soul_dead(),    // 29
                gen_cyberdemon(),        // 30
                gen_cyberdemon_dead(),   // 31
                gen_cyberdemon_rocket(), // 32
                gen_bfg_projectile(),    // 33
                gen_bfg_ammo(),          // 34
            ],
        }
    }
}

fn hash(mut x: u32) -> u32 {
    x = x.wrapping_mul(0x45d9f3b).wrapping_add(0x12345);
    x = ((x >> 16) ^ x).wrapping_mul(0x45d9f3b);
    x = (x >> 16) ^ x;
    x
}

pub fn hash_pub(x: u32) -> u32 {
    hash(x)
}

fn noise(x: usize, y: usize) -> u8 {
    (hash((y * 65537 + x) as u32) & 0xFF) as u8
}

const MAGENTA: (u8, u8, u8) = (255, 0, 255);

fn gen_brick() -> Texture {
    let mut tex = Texture::new();
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let mortar_h = (y % 16) < 2;
            let offset = if (y / 16) % 2 == 0 { 0 } else { 8 };
            let mortar_v = ((x + offset) % 16) < 2;

            let (r, g, b) = if mortar_h || mortar_v {
                (100, 95, 85)
            } else {
                let n = (noise(x, y) as i16 - 128) / 8;
                let r = (140 + n).clamp(0, 255) as u8;
                let g = (50 + n / 2).clamp(0, 255) as u8;
                let b = (40 + n / 3).clamp(0, 255) as u8;
                (r, g, b)
            };
            tex.pixels[y * TEX_SIZE + x] = (r, g, b);
        }
    }
    tex
}

fn gen_stone() -> Texture {
    let mut tex = Texture::new();
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let n = noise(x / 2, y / 2) as i16;
            let n2 = noise(x, y) as i16;
            let base = 120 + (n - 128) / 4 + (n2 - 128) / 8;
            let v = base.clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (v, v, (v as u16 * 9 / 10) as u8);
        }
    }
    for i in 0..TEX_SIZE {
        let cx = ((hash(i as u32) % 60) + 2) as usize;
        let cy = i;
        if cx < TEX_SIZE && cy < TEX_SIZE {
            let p = &mut tex.pixels[cy * TEX_SIZE + cx];
            *p = (p.0 / 2, p.1 / 2, p.2 / 2);
        }
    }
    tex
}

fn gen_wood() -> Texture {
    let mut tex = Texture::new();
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let ring = ((x as f64 - 32.0).hypot(y as f64 * 0.3 - 10.0) * 3.0) as usize;
            let ring_val = (ring % 12) as i16;
            let n = (noise(x, y) as i16 - 128) / 10;
            let base_r = 120 + ring_val * 3 + n;
            let base_g = 80 + ring_val * 2 + n;
            let base_b = 40 + ring_val + n / 2;
            let r = base_r.clamp(0, 255) as u8;
            let g = base_g.clamp(0, 255) as u8;
            let b = base_b.clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, g, b);
        }
    }
    tex
}

fn gen_metal() -> Texture {
    let mut tex = Texture::new();
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let panel_border = (x % 32) < 1 || (y % 32) < 1;
            let rivet = ((x % 32) == 4 || (x % 32) == 27)
                && ((y % 32) == 4 || (y % 32) == 27);

            let (r, g, b) = if rivet {
                (200, 200, 210)
            } else if panel_border {
                (60, 65, 75)
            } else {
                let n = (noise(x, y) as i16 - 128) / 12;
                let v = (140 + n).clamp(0, 255) as u8;
                (v, (v as u16 * 105 / 100).min(255) as u8, (v as u16 * 110 / 100).min(255) as u8)
            };
            tex.pixels[y * TEX_SIZE + x] = (r, g, b);
        }
    }
    tex
}

fn gen_door() -> Texture {
    let mut tex = Texture::new();
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let border = x < 2 || x >= 62 || y < 2 || y >= 62;
            let panel_h = (y >= 8 && y < 30) || (y >= 34 && y < 56);
            let panel_v = x >= 8 && x < 56;
            let panel = panel_h && panel_v;
            let handle = x >= 48 && x < 54 && y >= 28 && y < 36;

            let (r, g, b) = if handle {
                (180, 160, 50) // Gold handle
            } else if border {
                (50, 50, 60)
            } else if panel {
                let n = (noise(x, y) as i16 - 128) / 16;
                let v = (90 + n).clamp(0, 255) as u8;
                (v, (v as u16 * 95 / 100) as u8, (v as u16 * 110 / 100).min(255) as u8)
            } else {
                let n = (noise(x, y) as i16 - 128) / 14;
                let v = (70 + n).clamp(0, 255) as u8;
                (v, v, (v as u16 * 105 / 100).min(255) as u8)
            };
            tex.pixels[y * TEX_SIZE + x] = (r, g, b);
        }
    }
    tex
}

fn gen_floor() -> Texture {
    let mut tex = Texture::new();
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let tile = ((x / 16) + (y / 16)) % 2 == 0;
            let n = (noise(x, y) as i16 - 128) / 10;
            let base = if tile { 70 } else { 50 };
            let v = (base + n).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (v, v / 2 + 15, v / 3 + 10);
        }
    }
    tex
}

fn gen_ceiling() -> Texture {
    let mut tex = Texture::new();
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let grid = (x % 16 == 0) || (y % 16 == 0);
            let n = (noise(x, y) as i16 - 128) / 14;
            let (r, g, b) = if grid {
                (50 + n.max(0) as u8, 50 + n.max(0) as u8, 55 + n.max(0) as u8)
            } else {
                let v = (80 + n).clamp(0, 255) as u8;
                (v, v, (v as u16 * 110 / 100).min(255) as u8)
            };
            tex.pixels[y * TEX_SIZE + x] = (r, g, b);
        }
    }
    tex
}

// --- Sprite texture generators ---

fn gen_imp() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    // Red/brown humanoid shape
    let cx = 32;
    // Head (circle)
    for y in 10..22 {
        for x in 24..40 {
            let dx = x as f64 - cx as f64;
            let dy = y as f64 - 16.0;
            if dx * dx + dy * dy < 50.0 {
                let n = noise(x, y) as i16;
                let r = (160 + (n - 128) / 8).clamp(0, 255) as u8;
                let g = (60 + (n - 128) / 12).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, 30);
            }
        }
    }
    // Eyes
    tex.pixels[14 * TEX_SIZE + 28] = (255, 200, 0);
    tex.pixels[14 * TEX_SIZE + 29] = (255, 200, 0);
    tex.pixels[14 * TEX_SIZE + 35] = (255, 200, 0);
    tex.pixels[14 * TEX_SIZE + 36] = (255, 200, 0);
    // Body
    for y in 22..48 {
        let width = if y < 30 { 10 } else if y < 40 { 12 } else { 8 };
        for x in (cx - width)..(cx + width) {
            let n = noise(x, y) as i16;
            let r = (140 + (n - 128) / 8).clamp(0, 255) as u8;
            let g = (50 + (n - 128) / 12).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, g, 25);
        }
    }
    // Arms
    for y in 24..38 {
        for x in 16..22 {
            let n = noise(x, y) as i16;
            tex.pixels[y * TEX_SIZE + x] = ((130 + (n - 128) / 10).clamp(0, 255) as u8, 45, 20);
        }
        for x in 42..48 {
            let n = noise(x, y) as i16;
            tex.pixels[y * TEX_SIZE + x] = ((130 + (n - 128) / 10).clamp(0, 255) as u8, 45, 20);
        }
    }
    // Legs
    for y in 48..58 {
        for x in 25..31 {
            tex.pixels[y * TEX_SIZE + x] = (120, 40, 20);
        }
        for x in 33..39 {
            tex.pixels[y * TEX_SIZE + x] = (120, 40, 20);
        }
    }
    tex
}

fn gen_demon() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    let cx = 32;
    // Big pink/brown beast - wider body
    // Head
    for y in 8..22 {
        for x in 22..42 {
            let dx = x as f64 - cx as f64;
            let dy = y as f64 - 15.0;
            if dx * dx + dy * dy < 80.0 {
                let n = noise(x, y) as i16;
                let r = (180 + (n - 128) / 8).clamp(0, 255) as u8;
                let g = (100 + (n - 128) / 10).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, (g as u16 * 9 / 10) as u8);
            }
        }
    }
    // Horns
    for y in 5..12 {
        tex.pixels[y * TEX_SIZE + 24] = (200, 180, 150);
        tex.pixels[y * TEX_SIZE + 25] = (200, 180, 150);
        tex.pixels[y * TEX_SIZE + 39] = (200, 180, 150);
        tex.pixels[y * TEX_SIZE + 40] = (200, 180, 150);
    }
    // Eyes
    tex.pixels[14 * TEX_SIZE + 27] = (255, 0, 0);
    tex.pixels[14 * TEX_SIZE + 28] = (255, 0, 0);
    tex.pixels[14 * TEX_SIZE + 36] = (255, 0, 0);
    tex.pixels[14 * TEX_SIZE + 37] = (255, 0, 0);
    // Body - wider
    for y in 22..52 {
        let width = if y < 35 { 16 } else if y < 45 { 14 } else { 10 };
        for x in (cx - width)..(cx + width) {
            let n = noise(x, y) as i16;
            let r = (170 + (n - 128) / 8).clamp(0, 255) as u8;
            let g = (90 + (n - 128) / 10).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, g, (g as u16 * 8 / 10) as u8);
        }
    }
    // Legs
    for y in 52..60 {
        for x in 22..30 {
            tex.pixels[y * TEX_SIZE + x] = (150, 80, 70);
        }
        for x in 34..42 {
            tex.pixels[y * TEX_SIZE + x] = (150, 80, 70);
        }
    }
    tex
}

fn gen_sergeant() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    let cx = 32;
    // Tan uniformed humanoid
    // Helmet
    for y in 8..16 {
        for x in 25..39 {
            let n = noise(x, y) as i16;
            let v = (80 + (n - 128) / 10).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (v, (v as u16 * 9 / 10) as u8, v / 2);
        }
    }
    // Face
    for y in 16..24 {
        for x in 26..38 {
            let n = noise(x, y) as i16;
            let r = (200 + (n - 128) / 10).clamp(0, 255) as u8;
            let g = (160 + (n - 128) / 10).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, g, (g as u16 * 8 / 10) as u8);
        }
    }
    // Eyes
    tex.pixels[18 * TEX_SIZE + 29] = (40, 40, 40);
    tex.pixels[18 * TEX_SIZE + 35] = (40, 40, 40);
    // Body (tan uniform)
    for y in 24..48 {
        let width = if y < 35 { 10 } else { 8 };
        for x in (cx - width)..(cx + width) {
            let n = noise(x, y) as i16;
            let r = (140 + (n - 128) / 8).clamp(0, 255) as u8;
            let g = (130 + (n - 128) / 8).clamp(0, 255) as u8;
            let b = (90 + (n - 128) / 10).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, g, b);
        }
    }
    // Gun (held to side)
    for y in 28..40 {
        for x in 42..50 {
            tex.pixels[y * TEX_SIZE + x] = (60, 60, 70);
        }
    }
    // Legs
    for y in 48..58 {
        for x in 26..31 {
            tex.pixels[y * TEX_SIZE + x] = (100, 90, 60);
        }
        for x in 33..38 {
            tex.pixels[y * TEX_SIZE + x] = (100, 90, 60);
        }
    }
    tex
}

fn gen_health_pack() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    // White box with green cross
    for y in 20..50 {
        for x in 17..47 {
            tex.pixels[y * TEX_SIZE + x] = (220, 220, 220);
        }
    }
    // Green cross
    for y in 26..44 {
        for x in 28..36 {
            tex.pixels[y * TEX_SIZE + x] = (0, 200, 0);
        }
    }
    for y in 31..39 {
        for x in 22..42 {
            tex.pixels[y * TEX_SIZE + x] = (0, 200, 0);
        }
    }
    tex
}

fn gen_ammo_box() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    // Yellow box
    for y in 24..50 {
        for x in 18..46 {
            let n = noise(x, y) as i16;
            let r = (200 + (n - 128) / 12).clamp(0, 255) as u8;
            let g = (180 + (n - 128) / 12).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, g, 30);
        }
    }
    // "AMMO" text area (dark stripe)
    for y in 32..42 {
        for x in 20..44 {
            tex.pixels[y * TEX_SIZE + x] = (60, 50, 10);
        }
    }
    tex
}

fn gen_shells() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    // Small red box
    for y in 28..48 {
        for x in 20..44 {
            let n = noise(x, y) as i16;
            let r = (180 + (n - 128) / 10).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, 40, 30);
        }
    }
    // Shell tips visible
    for i in 0..4 {
        let sx = 24 + i * 5;
        for y in 28..34 {
            tex.pixels[y * TEX_SIZE + sx] = (220, 180, 50);
            tex.pixels[y * TEX_SIZE + sx + 1] = (220, 180, 50);
        }
    }
    tex
}

fn gen_barrel() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    // Brown/green barrel
    for y in 12..56 {
        for x in 18..46 {
            let dx = x as f64 - 32.0;
            let radius = 14.0;
            if dx.abs() < radius {
                let n = noise(x, y) as i16;
                let shade = 1.0 - (dx / radius).abs() * 0.3;
                let r = ((60.0 + (n - 128) as f64 / 10.0) * shade).clamp(0.0, 255.0) as u8;
                let g = ((100.0 + (n - 128) as f64 / 10.0) * shade).clamp(0.0, 255.0) as u8;
                let b = ((40.0 + (n - 128) as f64 / 12.0) * shade).clamp(0.0, 255.0) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    // Metal bands
    for &band_y in &[16, 32, 48] {
        for x in 20..44 {
            tex.pixels[band_y * TEX_SIZE + x] = (120, 120, 130);
            if band_y + 1 < TEX_SIZE {
                tex.pixels[(band_y + 1) * TEX_SIZE + x] = (120, 120, 130);
            }
        }
    }
    tex
}

// Dead sprite variants (flattened/collapsed)
fn gen_imp_dead() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    // Flat splat on ground
    for y in 44..58 {
        for x in 16..48 {
            let dx = (x as f64 - 32.0).abs();
            let dy = (y as f64 - 51.0).abs();
            if dx + dy < 20.0 {
                let n = noise(x, y) as i16;
                let r = (120 + (n - 128) / 6).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, 30, 20);
            }
        }
    }
    tex
}

fn gen_demon_dead() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    for y in 42..58 {
        for x in 14..50 {
            let dx = (x as f64 - 32.0).abs();
            let dy = (y as f64 - 50.0).abs();
            if dx + dy < 22.0 {
                let n = noise(x, y) as i16;
                let r = (140 + (n - 128) / 6).clamp(0, 255) as u8;
                let g = (70 + (n - 128) / 8).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, (g as u16 * 7 / 10) as u8);
            }
        }
    }
    tex
}

fn gen_sergeant_dead() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    for y in 44..58 {
        for x in 18..46 {
            let dx = (x as f64 - 32.0).abs();
            let dy = (y as f64 - 51.0).abs();
            if dx + dy < 18.0 {
                let n = noise(x, y) as i16;
                let r = (110 + (n - 128) / 8).clamp(0, 255) as u8;
                let g = (100 + (n - 128) / 8).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, (g as u16 * 7 / 10) as u8);
            }
        }
    }
    tex
}

// --- New sprites (Phase 2-4) ---

fn gen_explosion() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    let cx = 32.0_f64;
    let cy = 32.0_f64;
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 28.0 {
                let n = noise(x, y) as i16;
                let t = dist / 28.0;
                let r = (255.0 - t * 60.0 + (n - 128) as f64 / 8.0).clamp(0.0, 255.0) as u8;
                let g = (200.0 - t * 150.0 + (n - 128) as f64 / 10.0).clamp(0.0, 255.0) as u8;
                let b = (100.0 - t * 100.0).clamp(0.0, 255.0) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    tex
}

fn gen_armor_pickup() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    // Blue/green helmet shape
    for y in 16..48 {
        for x in 18..46 {
            let dx = x as f64 - 32.0;
            let dy = y as f64 - 30.0;
            if dx * dx / 196.0 + dy * dy / 256.0 < 1.0 {
                let n = noise(x, y) as i16;
                let r = (20 + (n - 128) / 16).clamp(0, 255) as u8;
                let g = (80 + (n - 128) / 10).clamp(0, 255) as u8;
                let b = (180 + (n - 128) / 8).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    // Visor
    for y in 24..34 {
        for x in 22..42 {
            tex.pixels[y * TEX_SIZE + x] = (100, 200, 255);
        }
    }
    tex
}

fn gen_berserk_pack() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    // Red sphere
    let cx = 32.0_f64;
    let cy = 32.0_f64;
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 18.0 {
                let n = noise(x, y) as i16;
                let shade = 1.0 - dist / 18.0 * 0.3;
                let r = ((220.0 + (n - 128) as f64 / 8.0) * shade).clamp(0.0, 255.0) as u8;
                let g = ((30.0 + (n - 128) as f64 / 16.0) * shade).clamp(0.0, 255.0) as u8;
                let b = ((30.0 + (n - 128) as f64 / 16.0) * shade).clamp(0.0, 255.0) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    // Fist icon (simple)
    for y in 28..36 {
        for x in 28..36 {
            tex.pixels[y * TEX_SIZE + x] = (255, 255, 200);
        }
    }
    tex
}

fn gen_key(base_color: (u8, u8, u8)) -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    // Key head (circle)
    for y in 16..32 {
        for x in 24..40 {
            let dx = x as f64 - 32.0;
            let dy = y as f64 - 24.0;
            if dx * dx + dy * dy < 64.0 {
                let inner = dx * dx + dy * dy < 25.0;
                if !inner {
                    tex.pixels[y * TEX_SIZE + x] = base_color;
                }
            }
        }
    }
    // Key shaft
    for y in 32..52 {
        for x in 30..34 {
            tex.pixels[y * TEX_SIZE + x] = base_color;
        }
    }
    // Key teeth
    for &ty in &[40, 46] {
        for x in 34..40 {
            tex.pixels[ty * TEX_SIZE + x] = base_color;
            tex.pixels[(ty + 1) * TEX_SIZE + x] = base_color;
        }
    }
    tex
}

fn gen_key_red() -> Texture { gen_key((255, 50, 50)) }
fn gen_key_blue() -> Texture { gen_key((50, 100, 255)) }
fn gen_key_yellow() -> Texture { gen_key((255, 255, 50)) }

fn gen_fireball() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    let cx = 32.0_f64;
    let cy = 32.0_f64;
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 16.0 {
                let t = dist / 16.0;
                let r = (255.0 - t * 50.0).clamp(0.0, 255.0) as u8;
                let g = (180.0 - t * 150.0).clamp(0.0, 255.0) as u8;
                let b = (50.0 - t * 50.0).clamp(0.0, 255.0) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    tex
}

fn gen_cacodemon() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    let cx = 32.0_f64;
    let cy = 28.0_f64;
    // Red sphere body
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 26.0 {
                let n = noise(x, y) as i16;
                let shade = 1.0 - dist / 26.0 * 0.2;
                let r = ((200.0 + (n - 128) as f64 / 8.0) * shade).clamp(0.0, 255.0) as u8;
                let g = ((40.0 + (n - 128) as f64 / 12.0) * shade).clamp(0.0, 255.0) as u8;
                let b = ((40.0 + (n - 128) as f64 / 12.0) * shade).clamp(0.0, 255.0) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    // Green eye
    for y in 20..30 {
        for x in 26..38 {
            let dx = x as f64 - 32.0;
            let dy = y as f64 - 25.0;
            if dx * dx + dy * dy < 30.0 {
                tex.pixels[y * TEX_SIZE + x] = (0, 255, 0);
            }
        }
    }
    // Pupil
    for y in 23..27 {
        for x in 30..34 {
            tex.pixels[y * TEX_SIZE + x] = (0, 0, 0);
        }
    }
    // Mouth
    for y in 34..40 {
        for x in 24..40 {
            tex.pixels[y * TEX_SIZE + x] = (150, 20, 20);
        }
    }
    tex
}

fn gen_cacodemon_fireball() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    let cx = 32.0_f64;
    let cy = 32.0_f64;
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 16.0 {
                let t = dist / 16.0;
                let r = (50.0 - t * 50.0).clamp(0.0, 255.0) as u8;
                let g = (255.0 - t * 80.0).clamp(0.0, 255.0) as u8;
                let b = (50.0 - t * 50.0).clamp(0.0, 255.0) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    tex
}

fn gen_cacodemon_dead() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() {
        *p = MAGENTA;
    }
    for y in 42..58 {
        for x in 14..50 {
            let dx = (x as f64 - 32.0).abs();
            let dy = (y as f64 - 50.0).abs();
            if dx + dy < 24.0 {
                let n = noise(x, y) as i16;
                let r = (160 + (n - 128) / 6).clamp(0, 255) as u8;
                let g = (30 + (n - 128) / 10).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, 25);
            }
        }
    }
    tex
}

// --- New wall textures (Phase 3) ---

fn gen_door_colored(color: (u8, u8, u8)) -> Texture {
    let mut tex = Texture::new();
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let border = x < 2 || x >= 62 || y < 2 || y >= 62;
            let panel_h = (y >= 8 && y < 30) || (y >= 34 && y < 56);
            let panel_v = x >= 8 && x < 56;
            let panel = panel_h && panel_v;
            let handle = x >= 48 && x < 54 && y >= 28 && y < 36;

            let (r, g, b) = if handle {
                (180, 160, 50)
            } else if border {
                color
            } else if panel {
                let n = (noise(x, y) as i16 - 128) / 16;
                let base = 80;
                let r = (base + n + color.0 as i16 / 4).clamp(0, 255) as u8;
                let g = (base + n + color.1 as i16 / 4).clamp(0, 255) as u8;
                let b = (base + n + color.2 as i16 / 4).clamp(0, 255) as u8;
                (r, g, b)
            } else {
                let n = (noise(x, y) as i16 - 128) / 14;
                let v = (60 + n).clamp(0, 255) as u8;
                (v, v, v)
            };
            tex.pixels[y * TEX_SIZE + x] = (r, g, b);
        }
    }
    tex
}

fn gen_door_red() -> Texture { gen_door_colored((200, 40, 40)) }
fn gen_door_blue() -> Texture { gen_door_colored((40, 40, 200)) }
fn gen_door_yellow() -> Texture { gen_door_colored((200, 200, 40)) }

fn gen_secret_wall() -> Texture {
    // Looks like stone wall but slightly different
    let mut tex = Texture::new();
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let n = noise(x / 2, y / 2) as i16;
            let n2 = noise(x, y) as i16;
            let base = 115 + (n - 128) / 4 + (n2 - 128) / 8;
            let v = base.clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (v, v, (v as u16 * 9 / 10) as u8);
        }
    }
    tex
}

// --- Phase 2 sprites (indices 20-24) ---

fn gen_rocket_projectile() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    let cx = 32.0_f64;
    let cy = 32.0_f64;
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 12.0 {
                let t = dist / 12.0;
                let r = (200.0 + 55.0 * (1.0 - t)).min(255.0) as u8;
                let g = (100.0 - t * 80.0).max(0.0) as u8;
                let b = (30.0 - t * 30.0).max(0.0) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    // Exhaust trail
    for y in 30..34 {
        for x in 40..54 {
            let n = noise(x, y) as i16;
            let r = (200 + (n - 128) / 8).clamp(0, 255) as u8;
            let g = (150 + (n - 128) / 10).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, g, 50);
        }
    }
    tex
}

fn gen_plasma_bolt() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    let cx = 32.0_f64;
    let cy = 32.0_f64;
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 14.0 {
                let t = dist / 14.0;
                let r = (80.0 - t * 60.0).max(0.0) as u8;
                let g = (180.0 - t * 80.0).max(0.0) as u8;
                let b = (255.0 - t * 50.0).min(255.0) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    tex
}

fn gen_rocket_explosion() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    let cx = 32.0_f64;
    let cy = 32.0_f64;
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 30.0 {
                let n = noise(x, y) as i16;
                let t = dist / 30.0;
                let r = (255.0 - t * 40.0 + (n - 128) as f64 / 10.0).clamp(0.0, 255.0) as u8;
                let g = (220.0 - t * 180.0 + (n - 128) as f64 / 12.0).clamp(0.0, 255.0) as u8;
                let b = (80.0 - t * 80.0).clamp(0.0, 255.0) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    tex
}

fn gen_cells_pickup() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    // Blue/white battery-like box
    for y in 22..48 {
        for x in 20..44 {
            let n = noise(x, y) as i16;
            let r = (40 + (n - 128) / 16).clamp(0, 255) as u8;
            let g = (80 + (n - 128) / 12).clamp(0, 255) as u8;
            let b = (200 + (n - 128) / 8).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, g, b);
        }
    }
    // Lightning bolt symbol
    for y in 28..42 {
        let x = 32 - (y as i32 - 35);
        if x >= 24 && x < 40 {
            tex.pixels[y * TEX_SIZE + x as usize] = (255, 255, 255);
            if (x + 1) < 40 { tex.pixels[y * TEX_SIZE + (x + 1) as usize] = (255, 255, 255); }
        }
    }
    tex
}

fn gen_rocket_ammo_pickup() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    // Olive green box with rocket icon
    for y in 22..48 {
        for x in 20..44 {
            let n = noise(x, y) as i16;
            let r = (80 + (n - 128) / 10).clamp(0, 255) as u8;
            let g = (100 + (n - 128) / 10).clamp(0, 255) as u8;
            let b = (40 + (n - 128) / 16).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, g, b);
        }
    }
    // Rocket icon (simple triangle + rect)
    for y in 30..40 {
        for x in 26..38 {
            tex.pixels[y * TEX_SIZE + x] = (200, 100, 50);
        }
    }
    // Nose cone
    for y in 28..32 {
        let w = (y - 28) + 1;
        for x in (32 - w)..(32 + w) {
            if (x as usize) < TEX_SIZE {
                tex.pixels[y * TEX_SIZE + x as usize] = (220, 120, 60);
            }
        }
    }
    tex
}

// --- Phase 3 sprites (indices 25-29) ---

fn gen_baron() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    let cx = 32;
    // Large dark green/brown demon lord
    // Head
    for y in 6..20 {
        for x in 22..42 {
            let dx = x as f64 - cx as f64;
            let dy = y as f64 - 13.0;
            if dx * dx + dy * dy < 80.0 {
                let n = noise(x, y) as i16;
                let r = (100 + (n - 128) / 8).clamp(0, 255) as u8;
                let g = (140 + (n - 128) / 8).clamp(0, 255) as u8;
                let b = (60 + (n - 128) / 10).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    // Horns (large)
    for y in 2..12 {
        for &hx in &[22, 23, 41, 42] {
            tex.pixels[y * TEX_SIZE + hx] = (180, 160, 100);
        }
    }
    // Red eyes
    tex.pixels[12 * TEX_SIZE + 27] = (255, 0, 0);
    tex.pixels[12 * TEX_SIZE + 28] = (255, 0, 0);
    tex.pixels[12 * TEX_SIZE + 36] = (255, 0, 0);
    tex.pixels[12 * TEX_SIZE + 37] = (255, 0, 0);
    // Body (massive)
    for y in 20..52 {
        let width = if y < 30 { 18 } else if y < 42 { 16 } else { 12 };
        for x in (cx - width)..(cx + width) {
            let n = noise(x, y) as i16;
            let r = (90 + (n - 128) / 8).clamp(0, 255) as u8;
            let g = (130 + (n - 128) / 8).clamp(0, 255) as u8;
            let b = (50 + (n - 128) / 10).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, g, b);
        }
    }
    // Arms (thick)
    for y in 22..40 {
        for x in 12..20 { tex.pixels[y * TEX_SIZE + x] = (80, 120, 45); }
        for x in 44..52 { tex.pixels[y * TEX_SIZE + x] = (80, 120, 45); }
    }
    // Legs
    for y in 52..60 {
        for x in 22..30 { tex.pixels[y * TEX_SIZE + x] = (70, 110, 40); }
        for x in 34..42 { tex.pixels[y * TEX_SIZE + x] = (70, 110, 40); }
    }
    tex
}

fn gen_baron_dead() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    for y in 42..58 {
        for x in 12..52 {
            let dx = (x as f64 - 32.0).abs();
            let dy = (y as f64 - 50.0).abs();
            if dx + dy < 26.0 {
                let n = noise(x, y) as i16;
                let r = (80 + (n - 128) / 6).clamp(0, 255) as u8;
                let g = (110 + (n - 128) / 6).clamp(0, 255) as u8;
                let b = (40 + (n - 128) / 10).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    tex
}

fn gen_baron_fireball() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    let cx = 32.0_f64;
    let cy = 32.0_f64;
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 16.0 {
                let t = dist / 16.0;
                let r = (100.0 - t * 80.0).clamp(0.0, 255.0) as u8;
                let g = (255.0 - t * 60.0).clamp(0.0, 255.0) as u8;
                let b = (100.0 - t * 80.0).clamp(0.0, 255.0) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    tex
}

fn gen_lost_soul() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    let cx = 32.0_f64;
    let cy = 28.0_f64;
    // Flaming skull
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 18.0 {
                let n = noise(x, y) as i16;
                let t = dist / 18.0;
                let r = (255.0 - t * 40.0 + (n - 128) as f64 / 10.0).clamp(0.0, 255.0) as u8;
                let g = (200.0 - t * 120.0 + (n - 128) as f64 / 12.0).clamp(0.0, 255.0) as u8;
                let b = (50.0 - t * 40.0).clamp(0.0, 255.0) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    // Skull features - dark eye sockets
    for y in 22..28 {
        for x in 26..30 { tex.pixels[y * TEX_SIZE + x] = (20, 20, 20); }
        for x in 34..38 { tex.pixels[y * TEX_SIZE + x] = (20, 20, 20); }
    }
    // Flame trail above
    for y in 4..16 {
        let flicker = (noise(32, y) as i16 - 128) / 20;
        let width = (16 - y) / 2;
        for x in (32 - width as usize)..(32 + width as usize) {
            let r = (255.0 + flicker as f64).clamp(0.0, 255.0) as u8;
            let g = (180 + flicker - (16 - y as i16) * 8).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, g, 30);
        }
    }
    tex
}

fn gen_lost_soul_dead() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    for y in 46..58 {
        for x in 22..42 {
            let dx = (x as f64 - 32.0).abs();
            let dy = (y as f64 - 52.0).abs();
            if dx + dy < 14.0 {
                let n = noise(x, y) as i16;
                let v = (80 + (n - 128) / 8).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (v, v / 2, 20);
            }
        }
    }
    tex
}

// --- Phase 3 wall textures (indices 9-10) ---

fn gen_switch() -> Texture {
    let mut tex = Texture::new();
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let border = x < 2 || x >= 62 || y < 2 || y >= 62;
            let n = (noise(x, y) as i16 - 128) / 12;
            let (r, g, b) = if border {
                (60, 65, 75)
            } else {
                let v = (130 + n).clamp(0, 255) as u8;
                (v, (v as u16 * 105 / 100).min(255) as u8, (v as u16 * 110 / 100).min(255) as u8)
            };
            tex.pixels[y * TEX_SIZE + x] = (r, g, b);
        }
    }
    // Switch lever/button
    for y in 24..40 {
        for x in 26..38 {
            let n = (noise(x, y) as i16 - 128) / 16;
            tex.pixels[y * TEX_SIZE + x] = (
                (200 + n).clamp(0, 255) as u8,
                (200 + n).clamp(0, 255) as u8,
                (100 + n).clamp(0, 255) as u8,
            );
        }
    }
    // Lever handle
    for y in 20..26 {
        for x in 30..34 {
            tex.pixels[y * TEX_SIZE + x] = (255, 255, 100);
        }
    }
    // Red indicator light
    for y in 42..46 {
        for x in 30..34 {
            tex.pixels[y * TEX_SIZE + x] = (255, 50, 50);
        }
    }
    tex
}

fn gen_toggle_wall() -> Texture {
    let mut tex = Texture::new();
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let panel_border = (x % 32) < 2 || (y % 32) < 2;
            let n = (noise(x, y) as i16 - 128) / 12;
            let (r, g, b) = if panel_border {
                (50, 55, 70)
            } else {
                let v = (120 + n).clamp(0, 255) as u8;
                (v, v, (v as u16 * 115 / 100).min(255) as u8)
            };
            tex.pixels[y * TEX_SIZE + x] = (r, g, b);
        }
    }
    // Diagonal warning stripes
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            if (x + y) % 16 < 4 {
                let idx = y * TEX_SIZE + x;
                let (r, g, b) = tex.pixels[idx];
                tex.pixels[idx] = (
                    (r as u16 * 8 / 10) as u8,
                    (g as u16 * 7 / 10) as u8,
                    b,
                );
            }
        }
    }
    tex
}

// --- Phase 4 sprites (indices 30-34) ---

fn gen_cyberdemon() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    let cx = 32;
    // Large dark gray/brown biped with metal leg and rocket arm
    // Head
    for y in 4..18 {
        for x in 22..42 {
            let dx = x as f64 - cx as f64;
            let dy = y as f64 - 11.0;
            if dx * dx + dy * dy < 90.0 {
                let n = noise(x, y) as i16;
                let r = (120 + (n - 128) / 8).clamp(0, 255) as u8;
                let g = (80 + (n - 128) / 10).clamp(0, 255) as u8;
                let b = (60 + (n - 128) / 12).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    // Large horns
    for y in 0..10 {
        for &hx in &[20, 21, 43, 44] {
            if hx < TEX_SIZE {
                tex.pixels[y * TEX_SIZE + hx] = (200, 180, 140);
            }
        }
    }
    // Red eyes
    tex.pixels[10 * TEX_SIZE + 27] = (255, 0, 0);
    tex.pixels[10 * TEX_SIZE + 28] = (255, 0, 0);
    tex.pixels[10 * TEX_SIZE + 36] = (255, 0, 0);
    tex.pixels[10 * TEX_SIZE + 37] = (255, 0, 0);
    // Massive body
    for y in 18..50 {
        let width = if y < 28 { 18 } else if y < 40 { 20 } else { 14 };
        for x in (cx - width)..(cx + width) {
            if x < TEX_SIZE {
                let n = noise(x, y) as i16;
                let r = (110 + (n - 128) / 8).clamp(0, 255) as u8;
                let g = (75 + (n - 128) / 10).clamp(0, 255) as u8;
                let b = (55 + (n - 128) / 12).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    // Metal arm (right - rocket launcher)
    for y in 20..38 {
        for x in 46..56 {
            if x < TEX_SIZE {
                let n = noise(x, y) as i16;
                let v = (150 + (n - 128) / 10).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (v, v, (v as u16 * 110 / 100).min(255) as u8);
            }
        }
    }
    // Barrel opening
    for y in 20..24 {
        for x in 54..58 {
            if x < TEX_SIZE {
                tex.pixels[y * TEX_SIZE + x] = (40, 40, 40);
            }
        }
    }
    // Left arm
    for y in 22..38 {
        for x in 8..18 {
            let n = noise(x, y) as i16;
            let r = (100 + (n - 128) / 10).clamp(0, 255) as u8;
            let g = (70 + (n - 128) / 12).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, g, 50);
        }
    }
    // Metal leg (left)
    for y in 50..62 {
        for x in 20..30 {
            let n = noise(x, y) as i16;
            let v = (140 + (n - 128) / 10).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (v, v, (v as u16 * 105 / 100).min(255) as u8);
        }
    }
    // Regular leg (right)
    for y in 50..62 {
        for x in 34..44 {
            let n = noise(x, y) as i16;
            let r = (100 + (n - 128) / 10).clamp(0, 255) as u8;
            let g = (70 + (n - 128) / 12).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, g, 50);
        }
    }
    tex
}

fn gen_cyberdemon_dead() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    for y in 40..60 {
        for x in 10..54 {
            let dx = (x as f64 - 32.0).abs();
            let dy = (y as f64 - 50.0).abs();
            if dx + dy < 28.0 {
                let n = noise(x, y) as i16;
                let r = (100 + (n - 128) / 6).clamp(0, 255) as u8;
                let g = (60 + (n - 128) / 8).clamp(0, 255) as u8;
                let b = (40 + (n - 128) / 10).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    // Metal debris
    for y in 46..52 {
        for x in 14..20 {
            let v = (140 + (noise(x, y) as i16 - 128) / 10).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (v, v, v);
        }
    }
    tex
}

fn gen_cyberdemon_rocket() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    let cx = 32.0_f64;
    let cy = 32.0_f64;
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 14.0 {
                let t = dist / 14.0;
                let r = (255.0 - t * 30.0).min(255.0) as u8;
                let g = (140.0 - t * 100.0).max(0.0) as u8;
                let b = (40.0 - t * 40.0).max(0.0) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    // Bright exhaust
    for y in 30..34 {
        for x in 42..58 {
            if x < TEX_SIZE {
                let n = noise(x, y) as i16;
                let r = (255 + (n - 128) / 16).clamp(0, 255) as u8;
                let g = (200 + (n - 128) / 10).clamp(0, 255) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, 80);
            }
        }
    }
    tex
}

fn gen_bfg_projectile() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    let cx = 32.0_f64;
    let cy = 32.0_f64;
    for y in 0..TEX_SIZE {
        for x in 0..TEX_SIZE {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 20.0 {
                let t = dist / 20.0;
                let n = noise(x, y) as i16;
                let r = (50.0 - t * 40.0 + (n - 128) as f64 / 16.0).clamp(0.0, 255.0) as u8;
                let g = (255.0 - t * 60.0 + (n - 128) as f64 / 10.0).clamp(0.0, 255.0) as u8;
                let b = (100.0 - t * 60.0 + (n - 128) as f64 / 16.0).clamp(0.0, 255.0) as u8;
                tex.pixels[y * TEX_SIZE + x] = (r, g, b);
            }
        }
    }
    // Bright core
    for y in 28..36 {
        for x in 28..36 {
            let dx = x as f64 - cx;
            let dy = y as f64 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < 6.0 {
                tex.pixels[y * TEX_SIZE + x] = (200, 255, 200);
            }
        }
    }
    tex
}

fn gen_bfg_ammo() -> Texture {
    let mut tex = Texture::new();
    for p in tex.pixels.iter_mut() { *p = MAGENTA; }
    // Green energy cell
    for y in 20..48 {
        for x in 20..44 {
            let n = noise(x, y) as i16;
            let r = (20 + (n - 128) / 16).clamp(0, 255) as u8;
            let g = (180 + (n - 128) / 8).clamp(0, 255) as u8;
            let b = (80 + (n - 128) / 12).clamp(0, 255) as u8;
            tex.pixels[y * TEX_SIZE + x] = (r, g, b);
        }
    }
    // BFG symbol (bright green circle)
    for y in 28..40 {
        for x in 26..38 {
            let dx = x as f64 - 32.0;
            let dy = y as f64 - 34.0;
            if dx * dx + dy * dy < 30.0 {
                tex.pixels[y * TEX_SIZE + x] = (100, 255, 128);
            }
        }
    }
    tex
}
