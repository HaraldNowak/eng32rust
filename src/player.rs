//! Player movement, input translation, and control loop.
//! Translated from eng32/Eng32/Engint.cpp (PosTimer, PosUpdateArray) and eng32/gmain/gmain.cpp.

use crate::primitives::GVect;
use crate::world::GWorld;

pub const TRIGRES: i32 = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameAction {
    Forward,
    Backward,
    TurnLeft,
    TurnRight,
    StrafeLeft,
    StrafeRight,
    Jump,
    Run,
    None,
}

pub struct PlayerController {
    pub pos: GVect,
    pub iphi: i32, // Heading (yaw)
    pub irho: i32, // Pitch
    pub itheta: i32, // Roll / tilt
    pub x_speed: f32,
    pub y_speed: f32,
    pub z_speed: f32,
    pub phi_speed: f32,
    pub rho_speed: f32,
    pub is_running: bool,
    pub contact_test: bool,
}

impl PlayerController {
    pub fn new(pos: GVect) -> Self {
        Self {
            pos,
            iphi: 0,
            irho: 0,
            itheta: 0,
            x_speed: 0.0,
            y_speed: 0.0,
            z_speed: 0.0,
            phi_speed: 0.0,
            rho_speed: 0.0,
            is_running: false,
            contact_test: true,
        }
    }

    /// Update orientation angles and apply movement translation with contact collision check.
    pub fn update(&mut self, action: GameAction, world: &mut GWorld) {
        // Handle input actions (acceleration / speed changes)
        let accel_step = if self.is_running { 2.0 } else { 1.0 };
        match action {
            GameAction::Forward => {
                self.z_speed = 2.0 * accel_step;
            }
            GameAction::Backward => {
                self.z_speed = -2.0 * accel_step;
            }
            GameAction::TurnLeft => {
                self.iphi -= 16;
            }
            GameAction::TurnRight => {
                self.iphi += 16;
            }
            GameAction::StrafeLeft => {
                self.x_speed = -2.0;
            }
            GameAction::StrafeRight => {
                self.x_speed = 2.0;
            }
            GameAction::Jump => {
                self.y_speed = 4.0;
            }
            GameAction::Run => {
                self.is_running = true;
            }
            GameAction::None => {
                // Brake / damp speeds
                self.z_speed *= 0.8;
                self.x_speed *= 0.8;
                self.phi_speed *= 0.8;
            }
        }

        // Normalize angles within TRIGRES
        while self.iphi < 0 {
            self.iphi += TRIGRES;
        }
        while self.iphi >= TRIGRES {
            self.iphi -= TRIGRES;
        }

        // Compute angle in radians for movement projection
        let angle = (self.iphi as f32 / TRIGRES as f32) * 2.0 * std::f32::consts::PI;
        let sin_a = angle.sin();
        let cos_a = angle.cos();

        // Z-coordinate (Forward/Backward) transformation
        let tz = self.z_speed;
        let dx = tz * sin_a;
        let dz = tz * cos_a;

        // X-coordinate (Strafe) transformation
        let tx = self.x_speed;
        let dx_strafe = tx * cos_a;
        let dz_strafe = -tx * sin_a;

        self.pos.x += dx + dx_strafe;
        self.pos.y += self.y_speed;
        self.pos.z += dz + dz_strafe;

        // Apply gravity if no upward jump / speed
        if self.y_speed > 0.0 {
            self.y_speed -= 0.5;
        }

        // Contact test collision correction against world BSP tree if enabled
        if self.contact_test {
            if let Some(ref bsp) = world.bsp_root {
                bsp.test_contact(&world.polygons, &mut self.pos, 0.1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_player_movement_forward() {
        let mut world = GWorld {
            name: "test".to_string(),
            path: "".to_string(),
            bsp_root: None,
            polygons: vec![],
            doors: vec![],
            objects: vec![],
            me: None,
            startup: None,
            switches: vec![],
            lights: vec![],
            rooms: vec![],
            polygon_groups: vec![],
            shadow_map_list: vec![],
            loaded: true,
        };

        let mut player = PlayerController::new(GVect::new(0.0, 0.0, 0.0));
        let initial_z = player.pos.z;

        player.update(GameAction::Forward, &mut world);
        assert!(player.pos.z > initial_z);
    }

    #[test]
    fn test_player_turning() {
        let mut world = GWorld {
            name: "test".to_string(),
            path: "".to_string(),
            bsp_root: None,
            polygons: vec![],
            doors: vec![],
            objects: vec![],
            me: None,
            startup: None,
            switches: vec![],
            lights: vec![],
            rooms: vec![],
            polygon_groups: vec![],
            shadow_map_list: vec![],
            loaded: true,
        };

        let mut player = PlayerController::new(GVect::new(0.0, 0.0, 0.0));
        let initial_iphi = player.iphi;

        player.update(GameAction::TurnRight, &mut world);
        assert_eq!(player.iphi, initial_iphi + 16);
    }
}
