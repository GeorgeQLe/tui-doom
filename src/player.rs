/// Player state: position, direction, camera plane, movement + collision.

use crate::input::Action;
use crate::map::Map;

const MOVE_SPEED: f64 = 3.0;
const ROT_SPEED: f64 = 3.2;
const COLLISION_MARGIN: f64 = 0.2;

pub struct Player {
    pub x: f64,
    pub y: f64,
    pub dir_x: f64,
    pub dir_y: f64,
    pub plane_x: f64,
    pub plane_y: f64,
    pub health: i32,
    pub armor: i32,
    pub damage_flash: f64,
    pub keys: [bool; 3], // red, blue, yellow
    pub berserk_timer: f64,
    pub speed_multiplier: f64,
}

impl Player {
    pub fn new(x: f64, y: f64, dir_x: f64, dir_y: f64) -> Self {
        // Camera plane perpendicular to direction, scaled for ~66 FOV
        let plane_x = -dir_y * 0.66;
        let plane_y = dir_x * 0.66;
        Player {
            x,
            y,
            dir_x,
            dir_y,
            plane_x,
            plane_y,
            health: 100,
            armor: 0,
            damage_flash: 0.0,
            keys: [false; 3],
            berserk_timer: 0.0,
            speed_multiplier: 1.0,
        }
    }

    /// Take damage with armor absorption (armor absorbs 50%, capped at current armor).
    pub fn take_damage(&mut self, amount: i32) {
        let armor_absorb = (amount / 2).min(self.armor);
        self.armor -= armor_absorb;
        self.health -= amount - armor_absorb;
        self.health = self.health.max(0);
        self.damage_flash = 0.3;
    }

    /// Movement with collision, also checking door passability.
    pub fn apply_action_with_doors(
        &mut self,
        action: Action,
        dt: f64,
        map: &Map,
        door_check: &dyn Fn(i32, i32) -> bool,
    ) {
        match action {
            Action::MoveForward => self.move_with_doors(1.0, dt, map, door_check),
            Action::MoveBackward => self.move_with_doors(-1.0, dt, map, door_check),
            Action::StrafeLeft => self.strafe_with_doors(-1.0, dt, map, door_check),
            Action::StrafeRight => self.strafe_with_doors(1.0, dt, map, door_check),
            Action::TurnLeft => self.rotate(-ROT_SPEED * dt),
            Action::TurnRight => self.rotate(ROT_SPEED * dt),
            _ => {}
        }
    }

    fn is_passable(x: i32, y: i32, map: &Map, door_check: &dyn Fn(i32, i32) -> bool) -> bool {
        let wt = map.get(x, y);
        if wt.is_passable_floor() {
            return true;
        }
        if wt.is_door_like() {
            return door_check(x, y);
        }
        false
    }

    fn move_with_doors(
        &mut self,
        sign: f64,
        dt: f64,
        map: &Map,
        door_check: &dyn Fn(i32, i32) -> bool,
    ) {
        let speed = MOVE_SPEED * self.speed_multiplier * dt * sign;
        let new_x = self.x + self.dir_x * speed;
        let new_y = self.y + self.dir_y * speed;

        let cx = (new_x + COLLISION_MARGIN * self.dir_x.signum() * sign).floor() as i32;
        if Self::is_passable(cx, self.y.floor() as i32, map, door_check) {
            self.x = new_x;
        }
        let cy = (new_y + COLLISION_MARGIN * self.dir_y.signum() * sign).floor() as i32;
        if Self::is_passable(self.x.floor() as i32, cy, map, door_check) {
            self.y = new_y;
        }
    }

    fn strafe_with_doors(
        &mut self,
        sign: f64,
        dt: f64,
        map: &Map,
        door_check: &dyn Fn(i32, i32) -> bool,
    ) {
        let speed = MOVE_SPEED * self.speed_multiplier * dt * sign;
        let new_x = self.x + self.plane_x * speed;
        let new_y = self.y + self.plane_y * speed;

        let cx = (new_x + COLLISION_MARGIN * self.plane_x.signum() * sign).floor() as i32;
        if Self::is_passable(cx, self.y.floor() as i32, map, door_check) {
            self.x = new_x;
        }
        let cy = (new_y + COLLISION_MARGIN * self.plane_y.signum() * sign).floor() as i32;
        if Self::is_passable(self.x.floor() as i32, cy, map, door_check) {
            self.y = new_y;
        }
    }

    fn rotate(&mut self, angle: f64) {
        let cos = angle.cos();
        let sin = angle.sin();
        let old_dir_x = self.dir_x;
        self.dir_x = self.dir_x * cos - self.dir_y * sin;
        self.dir_y = old_dir_x * sin + self.dir_y * cos;
        let old_plane_x = self.plane_x;
        self.plane_x = self.plane_x * cos - self.plane_y * sin;
        self.plane_y = old_plane_x * sin + self.plane_y * cos;
    }
}
