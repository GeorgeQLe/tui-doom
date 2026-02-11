/// Door system: state machine for opening/closing doors, locked doors, secret walls.

use crate::map::{Map, WallType};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq)]
pub enum DoorState {
    Closed,
    Opening,
    Open,
    Closing,
}

struct Door {
    state: DoorState,
    open_pct: f64,
    timer: f64,
    locked: Option<usize>, // key index (0=red, 1=blue, 2=yellow) or None
    is_secret: bool,
    discovered: bool,
}

pub struct DoorManager {
    doors: HashMap<(i32, i32), Door>,
}

impl DoorManager {
    pub fn init(map: &Map) -> Self {
        let mut doors = HashMap::new();
        for y in 0..map.height as i32 {
            for x in 0..map.width as i32 {
                let wt = map.get(x, y);
                let (is_door, locked, is_secret) = match wt {
                    WallType::Door => (true, None, false),
                    WallType::LockedDoorRed => (true, Some(0), false),
                    WallType::LockedDoorBlue => (true, Some(1), false),
                    WallType::LockedDoorYellow => (true, Some(2), false),
                    WallType::SecretWall => (true, None, true),
                    _ => (false, None, false),
                };
                if is_door {
                    doors.insert(
                        (x, y),
                        Door {
                            state: DoorState::Closed,
                            open_pct: 0.0,
                            timer: 0.0,
                            locked,
                            is_secret,
                            discovered: false,
                        },
                    );
                }
            }
        }
        DoorManager { doors }
    }

    pub fn update(&mut self, dt: f64) {
        for door in self.doors.values_mut() {
            match door.state {
                DoorState::Opening => {
                    door.open_pct += dt * 2.0;
                    if door.open_pct >= 1.0 {
                        door.open_pct = 1.0;
                        door.state = DoorState::Open;
                        door.timer = 0.0;
                    }
                }
                DoorState::Open => {
                    // Secret walls stay open permanently
                    if door.is_secret {
                        continue;
                    }
                    door.timer += dt;
                    if door.timer >= 4.0 {
                        door.state = DoorState::Closing;
                    }
                }
                DoorState::Closing => {
                    door.open_pct -= dt * 2.0;
                    if door.open_pct <= 0.0 {
                        door.open_pct = 0.0;
                        door.state = DoorState::Closed;
                    }
                }
                DoorState::Closed => {}
            }
        }
    }

    /// Try to use a door the player is facing within 1.5 units.
    /// Returns (message, optional unlock grid coords, secret_found).
    pub fn try_use(
        &mut self,
        px: f64,
        py: f64,
        dir_x: f64,
        dir_y: f64,
        player_keys: &[bool; 3],
    ) -> (Option<&'static str>, Option<(i32, i32)>, bool) {
        // Check the tile the player is facing
        for dist in [1.0, 1.5] {
            let check_x = (px + dir_x * dist).floor() as i32;
            let check_y = (py + dir_y * dist).floor() as i32;
            if let Some(door) = self.doors.get_mut(&(check_x, check_y)) {
                if door.state == DoorState::Closed {
                    // Check locked status
                    if let Some(key_idx) = door.locked {
                        if !player_keys[key_idx] {
                            return match key_idx {
                                0 => (Some("NEED RED KEY"), None, false),
                                1 => (Some("NEED BLUE KEY"), None, false),
                                2 => (Some("NEED YELLOW KEY"), None, false),
                                _ => (None, None, false),
                            };
                        }
                        // Unlock the door
                        door.locked = None;
                        door.state = DoorState::Opening;
                        return (Some("DOOR UNLOCKED"), Some((check_x, check_y)), false);
                    }
                    // Check if this is a secret wall being discovered
                    let secret_found = door.is_secret && !door.discovered;
                    if secret_found {
                        door.discovered = true;
                    }
                    door.state = DoorState::Opening;
                    if secret_found {
                        return (Some("SECRET FOUND"), None, true);
                    }
                    return (None, None, false);
                }
            }
        }
        (None, None, false)
    }

    pub fn get_open_pct(&self, x: i32, y: i32) -> f64 {
        self.doors
            .get(&(x, y))
            .map_or(0.0, |d| d.open_pct)
    }

    pub fn is_passable(&self, x: i32, y: i32) -> bool {
        self.doors
            .get(&(x, y))
            .map_or(false, |d| d.open_pct > 0.8)
    }
}
