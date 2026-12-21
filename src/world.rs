//! World and environment management for the Eng32 engine translation.

use crate::primitives::{GCoord, GVect};
use crate::polygon::GPolyGroup;
use crate::bsp::GBSPNode;

pub use crate::light::{GLight, GLightList};
pub use crate::room::{GRoom, GRoomBoundingBox};
pub use crate::door::{GDoor, DoorState};
pub use crate::r#dyn::GDynObject;

/// Render settings for the engine.
pub struct RenderSettings {
    pub flucht_punkt1: f32,
    pub x_displ_fact: f32,
    pub y_displ_fact: f32,
    pub x_displ_width2: f32,
    pub y_displ_height2: f32,
    pub x_left: i32,
    pub x_right: i32,
    pub y_upper: i32,
    pub y_lower: i32,
    pub render_range_lin: f32,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self {
            flucht_punkt1: 100.0,
            x_displ_fact: 320.0,
            y_displ_fact: 240.0,
            x_displ_width2: 320.0,
            y_displ_height2: 240.0,
            x_left: 0,
            x_right: 640,
            y_upper: 0,
            y_lower: 480,
            render_range_lin: 1000000.0,
        }
    }
}

/// Represents the viewer (camera) in the world.
pub struct Viewer {
    pub pos: GVect,
    pub orientation: [GVect; 3], // Forward, Up, Right vectors
}

impl Viewer {
    pub fn new() -> Self {
        Self {
            pos: GVect::zero(),
            orientation: [
                GVect::new(0.0, 0.0, 1.0), // Forward
                GVect::new(0.0, 1.0, 0.0), // Up
                GVect::new(1.0, 0.0, 0.0), // Right
            ],
        }
    }

    /// Sets the viewer orientation to be orthonormal based on a forward vector and an up hint.
    pub fn set_orientation(&mut self, forward: GVect, up_hint: GVect) {
        let f = forward.norm(1.0);
        let r = f.cross(&up_hint).norm(1.0);
        let u = r.cross(&f).norm(1.0);
        self.orientation = [f, u, r];
    }
}

pub struct GSwitch {
    pub name: String,
    // other switch properties
}

pub struct GTexture {
    pub name: String,
    // other texture properties
}

/// Represents a game world.
/// Translated from GWorld in ENGWRLD.H
pub struct GWorld {
    pub name: String,
    pub path: String,
    pub bsp_root: Option<Box<GBSPNode>>,
    pub polygons: Vec<crate::polygon::GPolygon>,
    pub doors: Vec<GDoor>,
    pub objects: Vec<GDynObject>,
    pub me: Option<usize>,
    pub startup: Option<usize>,
    pub switches: Vec<GSwitch>,
    pub lights: Vec<GLight>,
    pub rooms: Vec<GRoom>,
    pub polygon_groups: Vec<GPolyGroup>,
    pub shadow_map_list: Vec<GTexture>,
    pub loaded: bool,
}

impl GWorld {
    pub fn new(name: &str, path: &str) -> Self {
        Self {
            name: name.to_string(),
            path: path.to_string(),
            bsp_root: None,
            polygons: Vec::new(),
            doors: Vec::new(),
            objects: Vec::new(),
            me: None,
            startup: None,
            switches: Vec::new(),
            lights: Vec::new(),
            rooms: Vec::new(),
            polygon_groups: Vec::new(),
            shadow_map_list: Vec::new(),
            loaded: false,
        }
    }

    /// Loads a world from a GPL file.
    pub fn load(&mut self, path: &str) -> Result<(), std::io::Error> {
        use std::io::{BufRead, BufReader};
        use std::fs::File;

        let file = File::open(path)?;
        let mut reader = BufReader::new(file);

        let mut first_line = String::new();
        reader.read_line(&mut first_line)?;
        let parts: Vec<&str> = first_line.trim().split_whitespace().collect();
        let mut num_polys = 0;
        if let Some(p) = parts.first() {
            let n: i32 = p.parse().unwrap_or(0);
            num_polys = n.abs();
        }

        let mut polygons_read = 0;
        while polygons_read < num_polys {
            match crate::polygon::GPolygon::read(&mut reader) {
                Ok(Some((poly, _))) => {
                    self.polygons.push(poly);
                    polygons_read += 1;
                },
                Ok(None) => break,
                Err(_) => {
                    continue;
                }
            }
        }

        self.loaded = true;
        Ok(())
    }
}

/// List of polygons with bounding box and visibility/utility methods.
/// Translated from GPolyList in ENGGPL.H and enggpl.cpp
pub struct GPolyList {
    pub polygons: Vec<crate::polygon::GPolygon>,
    pub l_bound_x_min: GCoord,
    pub l_bound_x_max: GCoord,
    pub l_bound_y_min: GCoord,
    pub l_bound_y_max: GCoord,
    pub l_bound_z_min: GCoord,
    pub l_bound_z_max: GCoord,
}

impl GPolyList {
    pub fn new() -> Self {
        Self {
            polygons: Vec::new(),
            l_bound_x_min: 0.0,
            l_bound_x_max: 0.0,
            l_bound_y_min: 0.0,
            l_bound_y_max: 0.0,
            l_bound_z_min: 0.0,
            l_bound_z_max: 0.0,
        }
    }

    /// Translated from GPolyList::RecordMinMaxValues in enggpl.cpp
    pub fn record_min_max_values(&mut self) {
        if self.polygons.is_empty() {
            self.l_bound_x_min = 0.0;
            self.l_bound_x_max = 0.0;
            self.l_bound_y_min = 0.0;
            self.l_bound_y_max = 0.0;
            self.l_bound_z_min = 0.0;
            self.l_bound_z_max = 0.0;
            return;
        }

        self.l_bound_x_min = f32::MAX;
        self.l_bound_y_min = f32::MAX;
        self.l_bound_z_min = f32::MAX;
        self.l_bound_x_max = f32::MIN;
        self.l_bound_y_max = f32::MIN;
        self.l_bound_z_max = f32::MIN;

        for poly in &self.polygons {
            for pt in &[poly.obj_p1, poly.obj_p2, poly.obj_p3, poly.obj_p4.unwrap_or(poly.obj_p3)] {
                if pt.x > self.l_bound_x_max { self.l_bound_x_max = pt.x; }
                if pt.x < self.l_bound_x_min { self.l_bound_x_min = pt.x; }
                if pt.y > self.l_bound_y_max { self.l_bound_y_max = pt.y; }
                if pt.y < self.l_bound_y_min { self.l_bound_y_min = pt.y; }
                if pt.z > self.l_bound_z_max { self.l_bound_z_max = pt.z; }
                if pt.z < self.l_bound_z_min { self.l_bound_z_min = pt.z; }
            }
        }
    }

    /// Translated from GPolyList::ShallRender in enggpl.cpp
    pub fn shall_render(&self, viewer: &Viewer, settings: &RenderSettings, tree_chunk_skip_size: usize) -> bool {
        let xmin = self.l_bound_x_min - viewer.pos.x;
        let ymin = self.l_bound_y_min - viewer.pos.y;
        let zmin = self.l_bound_z_min - viewer.pos.z;
        let xmax = self.l_bound_x_max - viewer.pos.x;
        let ymax = self.l_bound_y_max - viewer.pos.y;
        let zmax = self.l_bound_z_max - viewer.pos.z;

        if xmin >= settings.render_range_lin || xmax < -settings.render_range_lin ||
           ymin >= settings.render_range_lin || ymax < -settings.render_range_lin ||
           zmin >= settings.render_range_lin || zmax < -settings.render_range_lin {
            return false;
        }

        if self.polygons.len() <= tree_chunk_skip_size {
            return true;
        }

        true
    }

    /// Translated from GPolyList::FindPolyByID in enggpl.cpp
    pub fn find_poly_by_id(&self, id: i32) -> Option<&crate::polygon::GPolygon> {
        self.polygons.iter().find(|p| p.id == id)
    }
}



#[cfg(test)]
mod gpl_tests {
    use super::*;
    use crate::polygon::GPolygon;
    use crate::primitives::GVect;

    fn make_test_polygon(id: i32, p1: GVect, p2: GVect, p3: GVect, p4: Option<GVect>) -> GPolygon {
        let mut poly = GPolygon {
            i_triangle: p4.is_none(),
            obj_p1: p1,
            obj_p2: p2,
            obj_p3: p3,
            obj_p4: p4,
            ov12: GVect::zero(),
            ov23: GVect::zero(),
            ov34: GVect::zero(),
            ov41: GVect::zero(),
            nov12: GVect::zero(),
            nov23: GVect::zero(),
            nov34: GVect::zero(),
            nov41: GVect::zero(),
            obj_nn: GVect::new(0.0, 1.0, 0.0),
            obj_d: 0.0,
            id,
            i_fill_color: 255,
            i_transparency: 255,
            i_type: 0,
            i_priority: 0,
            x_org: [0.0; 4],
            y_org: [0.0; 4],
        };
        let _ = poly.init();
        poly
    }

    #[test]
    fn test_polylist_empty_creation() {
        let gpl = GPolyList::new();
        assert_eq!(gpl.polygons.len(), 0);
        assert_eq!(gpl.l_bound_x_min, 0.0);
    }

    #[test]
    fn test_polylist_record_min_max_single() {
        let mut gpl = GPolyList::new();
        let poly = make_test_polygon(1, GVect::new(-1.0, -2.0, -3.0), GVect::new(1.0, 2.0, 3.0), GVect::new(0.0, 0.0, 0.0), None);
        gpl.polygons.push(poly);
        gpl.record_min_max_values();
        assert_eq!(gpl.l_bound_x_min, -1.0);
        assert_eq!(gpl.l_bound_x_max, 1.0);
        assert_eq!(gpl.l_bound_y_min, -2.0);
        assert_eq!(gpl.l_bound_y_max, 2.0);
        assert_eq!(gpl.l_bound_z_min, -3.0);
        assert_eq!(gpl.l_bound_z_max, 3.0);
    }

    #[test]
    fn test_polylist_record_min_max_multiple() {
        let mut gpl = GPolyList::new();
        let p1 = make_test_polygon(1, GVect::new(-10.0, 0.0, 0.0), GVect::new(5.0, 0.0, 0.0), GVect::new(0.0, 0.0, 0.0), None);
        let p2 = make_test_polygon(2, GVect::new(0.0, -20.0, 0.0), GVect::new(0.0, 15.0, 0.0), GVect::new(0.0, 0.0, 0.0), Some(GVect::new(0.0, 0.0, 25.0)));
        gpl.polygons.push(p1);
        gpl.polygons.push(p2);
        gpl.record_min_max_values();
        assert_eq!(gpl.l_bound_x_min, -10.0);
        assert_eq!(gpl.l_bound_x_max, 5.0);
        assert_eq!(gpl.l_bound_y_min, -20.0);
        assert_eq!(gpl.l_bound_y_max, 15.0);
        assert_eq!(gpl.l_bound_z_min, 0.0);
        assert_eq!(gpl.l_bound_z_max, 25.0);
    }

    #[test]
    fn test_polylist_shall_render_inside() {
        let mut gpl = GPolyList::new();
        gpl.l_bound_x_min = -10.0; gpl.l_bound_x_max = 10.0;
        gpl.l_bound_y_min = -10.0; gpl.l_bound_y_max = 10.0;
        gpl.l_bound_z_min = -10.0; gpl.l_bound_z_max = 10.0;

        let viewer = Viewer::new();
        let settings = RenderSettings::default();
        assert!(gpl.shall_render(&viewer, &settings, 10));
    }

    #[test]
    fn test_polylist_shall_render_outside_range() {
        let mut gpl = GPolyList::new();
        gpl.l_bound_x_min = 2000000.0; gpl.l_bound_x_max = 2000010.0;
        gpl.l_bound_y_min = 0.0; gpl.l_bound_y_max = 10.0;
        gpl.l_bound_z_min = 0.0; gpl.l_bound_z_max = 10.0;

        let viewer = Viewer::new();
        let settings = RenderSettings::default();
        assert!(!gpl.shall_render(&viewer, &settings, 10));
    }

    #[test]
    fn test_polylist_shall_render_chunk_skip() {
        let mut gpl = GPolyList::new();
        gpl.polygons.push(make_test_polygon(1, GVect::zero(), GVect::zero(), GVect::zero(), None));
        gpl.l_bound_x_min = -1.0; gpl.l_bound_x_max = 1.0;
        gpl.l_bound_y_min = -1.0; gpl.l_bound_y_max = 1.0;
        gpl.l_bound_z_min = -1.0; gpl.l_bound_z_max = 1.0;
        let viewer = Viewer::new();
        let settings = RenderSettings::default();
        assert!(gpl.shall_render(&viewer, &settings, 10));
    }

    #[test]
    fn test_polylist_find_poly_by_id_found() {
        let mut gpl = GPolyList::new();
        gpl.polygons.push(make_test_polygon(100, GVect::zero(), GVect::zero(), GVect::zero(), None));
        gpl.polygons.push(make_test_polygon(200, GVect::zero(), GVect::zero(), GVect::zero(), None));
        let p = gpl.find_poly_by_id(200);
        assert!(p.is_some());
        assert_eq!(p.unwrap().id, 200);
    }

    #[test]
    fn test_polylist_find_poly_by_id_not_found() {
        let mut gpl = GPolyList::new();
        gpl.polygons.push(make_test_polygon(100, GVect::zero(), GVect::zero(), GVect::zero(), None));
        let p = gpl.find_poly_by_id(999);
        assert!(p.is_none());
    }

    #[test]
    fn test_lightlist_empty_and_animate() {
        let mut gll = GLightList { lights: Vec::new() };
        assert_eq!(gll.lights.len(), 0);
        gll.animate();
        assert_eq!(gll.lights.len(), 0);
    }

    #[test]
    fn test_lightlist_multiple_animation() {
        let mut gll = GLightList { lights: Vec::new() };
        let mut l1 = GLight::new();
        l1.counter = 10;
        let mut l2 = GLight::new();
        l2.counter = 20;
        gll.lights.push(l1);
        gll.lights.push(l2);

        gll.animate();
        assert_eq!(gll.lights[0].counter, 11);
        assert_eq!(gll.lights[1].counter, 21);
    }

    #[test]
    fn test_light_intensity_calculation() {
        let mut light = GLight::new();
        light.position = GVect::new(0.0, 0.0, 0.0);
        light.intensity = 100;
        light.is_on = true;

        let intensity_at_pos = light.calculate_intensity(GVect::new(0.0, 0.0, 0.0));
        assert_eq!(intensity_at_pos, 100.0);

        let intensity_further = light.calculate_intensity(GVect::new(3.0, 4.0, 0.0)); // dist = 5, dist_sq = 25
        assert!(intensity_further < 100.0);
        assert!(intensity_further > 0.0);

        light.is_on = false;
        assert_eq!(light.calculate_intensity(GVect::zero()), 0.0);
    }

    #[test]
    fn test_door_lifecycle() {
        use crate::door::{GDoor, DoorState};
        let mut door = GDoor::new("TestDoor");
        assert_eq!(door.state, DoorState::Closed);
        assert_eq!(door.open_percent, 0);

        door.open();
        assert_eq!(door.state, DoorState::Opening);

        // Animate until fully open
        for _ in 0..20 {
            door.animate();
        }
        assert_eq!(door.state, DoorState::Open);
        assert_eq!(door.open_percent, 100);

        door.close();
        assert_eq!(door.state, DoorState::Closing);

        // Animate until fully closed
        for _ in 0..20 {
            door.animate();
        }
        assert_eq!(door.state, DoorState::Closed);
        assert_eq!(door.open_percent, 0);
    }

    #[test]
    fn test_dyn_object_movement() {
        let mut obj = GDynObject::new("Hero", GVect::zero());
        obj.velocity = GVect::new(1.0, 2.0, 3.0);
        obj.speed = 2.0;

        obj.update();
        assert_eq!(obj.position, GVect::new(2.0, 4.0, 6.0));
    }
}


