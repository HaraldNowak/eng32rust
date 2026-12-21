//! Dynamic objects management.
//! Translated from engdyn.h / engdyn.cpp

use crate::primitives::GVect;
use crate::polygon::GPolygon;

pub struct GDynObject {
    pub name: String,
    pub position: GVect,
    pub velocity: GVect,
    pub speed: f32,
    pub bsp_node: Option<usize>,
    pub companion: Option<usize>,
}

impl GDynObject {
    pub fn new(name: &str, position: GVect) -> Self {
        Self {
            name: name.to_string(),
            position,
            velocity: GVect::zero(),
            speed: 1.0,
            bsp_node: None,
            companion: None,
        }
    }

    pub fn update(&mut self) {
        self.position = self.position + self.velocity * self.speed;
    }

    /// Determines if the object is to the left (-1), right (1), or on the plane (0) of the polygon.
    pub fn compare_orientation(&self, polygon: &GPolygon) -> i32 {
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
