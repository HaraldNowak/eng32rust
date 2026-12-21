//! Lighting management.
//! Translated from englight.h / englight.cpp

use crate::primitives::GVect;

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

    pub fn calculate_intensity(&self, point: GVect) -> f32 {
        if !self.is_on {
            return 0.0;
        }
        let diff = self.position - point;
        let dist_sq = diff.inner(&diff);
        if dist_sq <= 0.0001 {
            return self.intensity as f32;
        }
        let attenuation = self.intensity as f32 / (1.0 + 0.01 * dist_sq);
        attenuation.max(0.0)
    }
}

pub struct GLightList {
    pub lights: Vec<GLight>,
}

impl GLightList {
    pub fn new() -> Self {
        Self { lights: Vec::new() }
    }

    pub fn animate(&mut self) {
        for light in &mut self.lights {
            light.counter += 1;
        }
    }
}
