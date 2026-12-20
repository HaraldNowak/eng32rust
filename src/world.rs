//! World and environment management for the Eng32 engine translation.

use crate::primitives::{GCoord, GVect};
use crate::polygon::GPolyGroup;
use crate::bsp::GBSPNode;

/// Represents a light source in the world.
/// Translated from GLight in englight.h
pub struct GLight {
    pub red: i32,
    pub green: i32,
    pub blue: i32,
    pub position: GVect,
    pub is_dynamic: bool,
    pub counter: i32,
    pub square_dist: f32,
    pub intensity: i32,
    pub light_type: i32,
    pub is_on: bool,
    pub name: String,
}

impl GLight {
    pub fn new() -> Self {
        Self {
            red: 255,
            green: 255,
            blue: 255,
            position: GVect::new(0.0, 0.0, 0.0),
            is_dynamic: false,
            counter: 0,
            square_dist: 0.0,
            intensity: 100,
            light_type: 0,
            is_on: true,
            name: String::new(),
        }
    }
}

/// Bounding box for a room.
/// Translated from GRoomBoundingBox in engroom.h
pub struct GRoomBoundingBox {
    pub x_min: GCoord,
    pub x_max: GCoord,
    pub y_min: GCoord,
    pub y_max: GCoord,
    pub z_min: GCoord,
    pub z_max: GCoord,
}

impl GRoomBoundingBox {
    pub fn is_inside(&self, x: GCoord, y: GCoord, z: GCoord) -> bool {
        x >= self.x_min && x <= self.x_max &&
        y >= self.y_min && y <= self.y_max &&
        z >= self.z_min && z <= self.z_max
    }
}

/// Represents a room in the world.
/// Translated from GRoom in engroom.h
pub struct GRoom {
    pub id: i32,
    pub name: String,
    pub is_visible: bool,
    pub bounding_boxes: Vec<GRoomBoundingBox>,
    pub bsp_root_node: Option<usize>, // Index into world's BSP root or related
}

impl GRoom {
    pub fn new(name: &str) -> Self {
        Self {
            id: 0,
            name: name.to_string(),
            is_visible: true,
            bounding_boxes: Vec::new(),
            bsp_root_node: None,
        }
    }

    pub fn is_inside(&self, x: GCoord, y: GCoord, z: GCoord) -> bool {
        self.bounding_boxes.iter().any(|bbox| bbox.is_inside(x, y, z))
    }
}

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

pub struct GDoor {
    pub name: String,
    // other door properties
}

pub struct GDynObject {
    pub name: String,
    pub position: GVect,
    pub bsp_node: Option<usize>,
    pub companion: Option<usize>,
}

impl GDynObject {
    pub fn new(name: &str, position: GVect) -> Self {
        Self {
            name: name.to_string(),
            position,
            bsp_node: None,
            companion: None,
        }
    }

    /// Determines if the object is to the left (-1), right (1), or on the plane (0) of the polygon.
    pub fn compare_orientation(&self, polygon: &crate::polygon::GPolygon) -> i32 {
        let dist = polygon.obj_nn.inner(&self.position) - polygon.obj_d;
        if dist < -0.001 {
            -1
        } else if dist > 0.001 {
            1
        } else {
            0
        }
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
