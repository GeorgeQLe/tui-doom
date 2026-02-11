/// DDA raycasting engine: wall casting and floor/ceiling scanline casting.

use crate::door::DoorManager;
use crate::map::{Map, WallType};
use crate::player::Player;
use crate::textures::TEX_SIZE;

const TEX_MASK: usize = TEX_SIZE - 1;

pub struct WallHit {
    pub wall_type: WallType,
    pub perp_dist: f64,
    pub wall_x: f64,
    pub side: u8,
    pub draw_start: i32,
    pub draw_end: i32,
    pub line_height: i32,
    pub door_open_pct: f64,
}

pub fn cast_walls(
    player: &Player,
    map: &Map,
    doors: &DoorManager,
    screen_w: usize,
    screen_h: usize,
    hits: &mut Vec<WallHit>,
) {
    hits.clear();

    for x in 0..screen_w {
        let camera_x = 2.0 * x as f64 / screen_w as f64 - 1.0;
        let ray_dir_x = player.dir_x + player.plane_x * camera_x;
        let ray_dir_y = player.dir_y + player.plane_y * camera_x;

        let mut map_x = player.x.floor() as i32;
        let mut map_y = player.y.floor() as i32;

        let delta_dist_x = if ray_dir_x.abs() < 1e-30 {
            1e30
        } else {
            (1.0 / ray_dir_x).abs()
        };
        let delta_dist_y = if ray_dir_y.abs() < 1e-30 {
            1e30
        } else {
            (1.0 / ray_dir_y).abs()
        };

        let (step_x, mut side_dist_x) = if ray_dir_x < 0.0 {
            (-1, (player.x - map_x as f64) * delta_dist_x)
        } else {
            (1, (map_x as f64 + 1.0 - player.x) * delta_dist_x)
        };
        let (step_y, mut side_dist_y) = if ray_dir_y < 0.0 {
            (-1, (player.y - map_y as f64) * delta_dist_y)
        } else {
            (1, (map_y as f64 + 1.0 - player.y) * delta_dist_y)
        };

        let mut side: u8 = 0;
        let mut wall_type = WallType::Brick;
        let mut door_open_pct = 0.0;

        for _ in 0..128 {
            if side_dist_x < side_dist_y {
                side_dist_x += delta_dist_x;
                map_x += step_x;
                side = 0;
            } else {
                side_dist_y += delta_dist_y;
                map_y += step_y;
                side = 1;
            }
            wall_type = map.get(map_x, map_y);
            if wall_type.is_door_like() {
                let pct = doors.get_open_pct(map_x, map_y);
                if pct >= 0.8 {
                    // Door open enough — ray passes through
                    continue;
                }
                door_open_pct = pct;
                break;
            }
            // Use is_passable_floor: if passable, ray passes through
            if !wall_type.is_passable_floor() {
                break;
            }
        }

        let perp_dist = if side == 0 {
            side_dist_x - delta_dist_x
        } else {
            side_dist_y - delta_dist_y
        };
        let perp_dist = perp_dist.max(0.001);

        let line_height = (screen_h as f64 / perp_dist) as i32;
        let draw_start = (-line_height / 2 + screen_h as i32 / 2).max(0);
        let draw_end = (line_height / 2 + screen_h as i32 / 2).min(screen_h as i32 - 1);

        let wall_x = if side == 0 {
            player.y + perp_dist * ray_dir_y
        } else {
            player.x + perp_dist * ray_dir_x
        };
        let wall_x = wall_x - wall_x.floor();

        let wall_x = if (side == 0 && ray_dir_x > 0.0) || (side == 1 && ray_dir_y < 0.0) {
            1.0 - wall_x
        } else {
            wall_x
        };

        hits.push(WallHit {
            wall_type,
            perp_dist,
            wall_x,
            side,
            draw_start,
            draw_end,
            line_height,
            door_open_pct,
        });
    }
}

/// Cast all floor/ceiling for a single scanline row across all columns.
/// Also returns world floor coordinates for floor tile lookups.
pub fn cast_floor_row(
    player: &Player,
    screen_y: i32,
    screen_w: usize,
    screen_h: usize,
    result: &mut Vec<(usize, usize, f64)>,
) {
    result.clear();
    let p = screen_y as f64 - screen_h as f64 * 0.5;
    if p.abs() < 0.5 {
        result.resize(screen_w, (0, 0, 1e30));
        return;
    }
    let row_distance = (screen_h as f64 * 0.5) / p;

    for x in 0..screen_w {
        let camera_x = 2.0 * x as f64 / screen_w as f64 - 1.0;
        let ray_dir_x = player.dir_x + player.plane_x * camera_x;
        let ray_dir_y = player.dir_y + player.plane_y * camera_x;

        let floor_x = player.x + row_distance * ray_dir_x;
        let floor_y = player.y + row_distance * ray_dir_y;

        let tex_x = ((floor_x * TEX_SIZE as f64) as i64 & TEX_MASK as i64) as usize;
        let tex_y = ((floor_y * TEX_SIZE as f64) as i64 & TEX_MASK as i64) as usize;

        result.push((tex_x, tex_y, row_distance));
    }
}

/// Get world-space floor coordinates for a screen position.
pub fn floor_world_coords(
    player: &Player,
    screen_x: usize,
    screen_y: i32,
    screen_w: usize,
    screen_h: usize,
) -> (f64, f64) {
    let p = screen_y as f64 - screen_h as f64 * 0.5;
    if p.abs() < 0.5 {
        return (player.x, player.y);
    }
    let row_distance = (screen_h as f64 * 0.5) / p;
    let camera_x = 2.0 * screen_x as f64 / screen_w as f64 - 1.0;
    let ray_dir_x = player.dir_x + player.plane_x * camera_x;
    let ray_dir_y = player.dir_y + player.plane_y * camera_x;
    (
        player.x + row_distance * ray_dir_x,
        player.y + row_distance * ray_dir_y,
    )
}
