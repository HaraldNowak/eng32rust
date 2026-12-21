//! Room and bounding box management.
//! Translated from engroom.h / engroom.cpp

use crate::primitives::GCoord;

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

pub struct GRoom {
    pub id: i32,
    pub name: String,
    pub is_visible: bool,
    pub bounding_boxes: Vec<GRoomBoundingBox>,
    pub bsp_root_node: Option<usize>,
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
