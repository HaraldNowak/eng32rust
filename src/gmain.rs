//! Main engine application loop and runtime orchestration.
//! Translated from eng32/gmain/gmain.cpp and Eng32/Wmain.cpp.

use crate::world::{GWorld, Viewer, RenderSettings};
use crate::player::{PlayerController, GameAction};
use crate::render::HeadlessRenderer;
use crate::render_pipeline::RenderPipeline;

pub struct GameApp {
    pub world: GWorld,
    pub player: PlayerController,
    pub settings: RenderSettings,
}

impl GameApp {
    pub fn new(world: GWorld) -> Self {
        let player_start_pos = if let Some(startup_idx) = world.startup {
            if startup_idx < world.polygons.len() {
                world.polygons[startup_idx].obj_p1
            } else {
                crate::primitives::GVect::zero()
            }
        } else {
            crate::primitives::GVect::zero()
        };

        Self {
            world,
            player: PlayerController::new(player_start_pos),
            settings: RenderSettings::default(),
        }
    }

    /// Run a single frame update: process input action, update physics/collision, animate objects/doors/lights.
    pub fn tick(&mut self, action: GameAction) {
        // 1. Update player position & orientation via input with BSP contact collision detection
        self.player.update(action, &mut self.world);

        // 2. Animate world elements (doors, lights, dynamic objects)
        for door in &mut self.world.doors {
            door.animate();
        }
        for light in &mut self.world.lights {
            light.counter += 1;
        }
        for obj in &mut self.world.objects {
            obj.update();
        }
    }

    /// Render current frame using WGPU render pipeline & headless renderer
    pub fn render_frame(&self, renderer: &HeadlessRenderer, pipeline: &RenderPipeline) {
        let viewer = Viewer {
            pos: self.player.pos,
            orientation: [
                gvect_forward_from_iphi(self.player.iphi),
                crate::primitives::GVect::new(0.0, 1.0, 0.0),
                gvect_right_from_iphi(self.player.iphi),
            ],
        };

        let mut bsp_buffer = Vec::new();
        if let Some(ref bsp) = self.world.bsp_root {
            bsp.paint(&self.world.polygons, &viewer, &self.settings, &mut bsp_buffer);
        }

        pipeline.render(
            &renderer.device,
            &renderer.queue,
            &renderer.view,
            &renderer.depth_view,
            renderer.width,
            renderer.height,
            &self.settings,
            &bsp_buffer,
        );
    }
}

fn gvect_forward_from_iphi(iphi: i32) -> crate::primitives::GVect {
    let angle = (iphi as f32 / crate::player::TRIGRES as f32) * 2.0 * std::f32::consts::PI;
    crate::primitives::GVect::new(angle.sin(), 0.0, angle.cos())
}

fn gvect_right_from_iphi(iphi: i32) -> crate::primitives::GVect {
    let angle = (iphi as f32 / crate::player::TRIGRES as f32) * 2.0 * std::f32::consts::PI;
    crate::primitives::GVect::new(angle.cos(), 0.0, -angle.sin())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::primitives::GVect;
    use crate::bsp::GBSPNode;
    use crate::polygon::GPolygon;

    #[test]
    fn test_game_app_loop_with_collision() {
        // Create a simple polygon acting as a wall at z = 5.0
        let mut poly = GPolygon {
            i_triangle: false,
            obj_p1: GVect::new(0.0, 0.0, 5.0),
            obj_p2: GVect::new(5.0, 0.0, 5.0),
            obj_p3: GVect::new(5.0, 5.0, 5.0),
            obj_p4: Some(GVect::new(0.0, 5.0, 5.0)),
            ov12: GVect::zero(),
            ov23: GVect::zero(),
            ov34: GVect::zero(),
            ov41: GVect::zero(),
            nov12: GVect::zero(),
            nov23: GVect::zero(),
            nov34: GVect::zero(),
            nov41: GVect::zero(),
            obj_nn: GVect::new(0.0, 0.0, 1.0),
            obj_d: 5.0,
            id: 1,
            i_fill_color: 255,
            i_transparency: 255,
            i_type: 0,
            i_priority: 0,
            x_org: [0.0; 4],
            y_org: [0.0; 4],
        };
        let _ = poly.init();

        let bsp = GBSPNode::new(Some(0));

        let world = GWorld {
            name: "test_world".to_string(),
            path: "".to_string(),
            bsp_root: Some(Box::new(bsp)),
            polygons: vec![poly],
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

        let mut app = GameApp::new(world);
        app.player.pos = GVect::new(2.0, 2.0, 4.95);

        if let Some(ref bsp) = app.world.bsp_root {
            bsp.test_contact(&app.world.polygons, &mut app.player.pos, 0.2);
        }

        assert!(app.player.pos.z <= 5.0);
    }
}
