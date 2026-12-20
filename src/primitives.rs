//! Primitives for the Eng32 engine translation.

use std::ops::{Add, Sub, Mul};

pub type GCoord = f32;
pub type GTCoord = f32;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GVect {
    pub x: GCoord,
    pub y: GCoord,
    pub z: GCoord,
}

impl Add for GVect {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for GVect {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Mul<f32> for GVect {
    type Output = Self;
    fn mul(self, scalar: f32) -> Self {
        Self::new(self.x * scalar, self.y * scalar, self.z * scalar)
    }
}

impl GVect {
    pub fn new(x: GCoord, y: GCoord, z: GCoord) -> Self {
        Self { x, y, z }
    }

    pub fn zero() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }

    pub fn is_equal(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y && self.z == other.z
    }

    pub fn as_f32_len(&self) -> GCoord {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn inner(&self, other: &Self) -> GCoord {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(&self, other: &Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            -self.x * other.z + self.z * other.x,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn norm(&self, length: f32) -> Self {
        let len = self.as_f32_len();
        if len == 0.0 {
            return Self::zero();
        }
        *self * (length / len)
    }

    pub fn central_project(&mut self, settings: &crate::world::RenderSettings) {
        if self.z > (-settings.flucht_punkt1 + 10.0) {
            let t6 = settings.flucht_punkt1 + self.z;
            self.x /= t6;
            self.y /= t6;
        }
        self.x *= settings.x_displ_fact;
        self.y *= settings.y_displ_fact;
        self.x += settings.x_displ_width2;
        self.y += settings.y_displ_height2;
    }
}

#[derive(Debug, Clone, Copy)]
pub struct GVect5 {
    pub x: GCoord,
    pub y: GCoord,
    pub z: GCoord,
    pub u: GTCoord,
    pub v: GTCoord,
    pub l: f32,
}

impl GVect5 {
    pub fn new(x: GCoord, y: GCoord, z: GCoord, u: GTCoord, v: GTCoord, l: f32) -> Self {
        Self { x, y, z, u, v, l }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_v_new() {
        let v = GVect::new(1.0, 2.0, 3.0);
        assert_eq!(v.x, 1.0);
        assert_eq!(v.y, 2.0);
        assert_eq!(v.z, 3.0);
    }

    #[test]
    fn test_v_zero() {
        let v = GVect::zero();
        assert_eq!(v, GVect::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn test_v_inner() {
        let v1 = GVect::new(1.0, 0.0, 0.0);
        let v2 = GVect::new(0.0, 1.0, 0.0);
        let v3 = GVect::new(1.0, 1.0, 0.0);
        assert_eq!(v1.inner(&v2), 0.0);
        assert_eq!(v1.inner(&v3), 1.0);
    }

    #[test]
    fn test_v_len() {
        let v = GVect::new(3.0, 4.0, 0.0);
        assert_eq!(v.as_f32_len(), 5.0);
    }

    #[test]
    fn test_v_len_zero() {
        let v = GVect::zero();
        assert_eq!(v.as_f32_len(), 0.0);
    }

    #[test]
    fn test_v_add() {
        let v1 = GVect::new(1.0, 2.0, 3.0);
        let v2 = GVect::new(4.0, 5.0, 6.0);
        let res = v1 + v2;
        assert_eq!(res, GVect::new(5.0, 7.0, 9.0));
    }

    #[test]
    fn test_v_sub() {
        let v1 = GVect::new(5.0, 7.0, 9.0);
        let v2 = GVect::new(1.0, 2.0, 3.0);
        let res = v1 - v2;
        assert_eq!(res, GVect::new(4.0, 5.0, 6.0));
    }

    #[test]
    fn test_v_mul() {
        let v = GVect::new(1.0, 2.0, 3.0);
        let res = v * 2.0;
        assert_eq!(res, GVect::new(2.0, 4.0, 6.0));
    }

    #[test]
    fn test_v_mul_zero() {
        let v = GVect::new(1.0, 2.0, 3.0);
        let res = v * 0.0;
        assert_eq!(res, GVect::zero());
    }

    #[test]
    fn test_central_project() {
        let mut v = GVect::new(100.0, 0.0, 100.0);
        let settings = crate::world::RenderSettings {
            flucht_punkt1: 100.0,
            x_displ_fact: 1.0,
            y_displ_fact: 1.0,
            x_displ_width2: 320.0,
            y_displ_height2: 240.0,
            ..crate::world::RenderSettings::default()
        };
        v.central_project(&settings);
        assert!((v.x - 320.5).abs() < 1e-6);
        assert!((v.y - 240.0).abs() < 1e-6);
    }

    #[test]
    fn test_central_project_near_zero() {
        let mut v = GVect::new(10.0, 10.0, -110.0);
        let settings = crate::world::RenderSettings::default();
        let original_x = v.x;
        let original_y = v.y;
        v.central_project(&settings);
        assert!((v.x - (original_x * settings.x_displ_fact + settings.x_displ_width2)).abs() < 1e-6);
        assert!((v.y - (original_y * settings.y_displ_fact + settings.y_displ_height2)).abs() < 1e-6);
    }

    #[test]
    fn test_v_inner_perpendicular() {
        let v1 = GVect::new(1.0, 0.0, 0.0);
        let v2 = GVect::new(0.0, 1.0, 0.0);
        assert_eq!(v1.inner(&v2), 0.0);
    }

    #[test]
    fn test_v_inner_parallel() {
        let v1 = GVect::new(1.0, 0.0, 0.0);
        let v2 = GVect::new(2.0, 0.0, 0.0);
        assert_eq!(v1.inner(&v2), 2.0);
    }

    #[test]
    fn test_v_inner_opposite() {
        let v1 = GVect::new(1.0, 0.0, 0.0);
        let v2 = GVect::new(-1.0, 0.0, 0.0);
        assert_eq!(v1.inner(&v2), -1.0);
    }

    #[test]
    fn test_v_cross() {
        let v1 = GVect::new(1.0, 0.0, 0.0);
        let v2 = GVect::new(0.0, 1.0, 0.0);
        let res = v1.cross(&v2);
        assert_eq!(res, GVect::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn test_v_cross_parallel() {
        let v1 = GVect::new(1.0, 0.0, 0.0);
        let v2 = GVect::new(2.0, 0.0, 0.0);
        let res = v1.cross(&v2);
        assert_eq!(res, GVect::zero());
    }

    #[test]
    fn test_v_norm() {
        let v = GVect::new(5.0, 0.0, 0.0);
        let res = v.norm(1.0);
        assert_eq!(res, GVect::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn test_v_norm_zero() {
        let v = GVect::zero();
        let res = v.norm(1.0);
        assert_eq!(res, GVect::zero());
    }

    #[test]
    fn test_v_is_equal() {
        let v1 = GVect::new(1.0, 2.0, 3.0);
        let v2 = GVect::new(1.0, 2.0, 3.0);
        let v3 = GVect::new(1.0, 2.0, 4.0);
        assert!(v1.is_equal(&v2));
        assert!(!v1.is_equal(&v3));
    }

    #[test]
    fn test_v_mul_negative() {
        let v = GVect::new(1.0, 2.0, 3.0);
        let res = v * -1.0;
        assert_eq!(res, GVect::new(-1.0, -2.0, -3.0));
    }

    #[test]
    fn test_v_add_zero() {
        let v = GVect::new(1.0, 2.0, 3.0);
        let res = v + GVect::zero();
        assert_eq!(res, v);
    }

    #[test]
    fn test_v_sub_self() {
        let v = GVect::new(1.0, 2.0, 3.0);
        let res = v - v;
        assert_eq!(res, GVect::zero());
    }

    #[test]
    fn test_v_norm_custom_len() {
        let v = GVect::new(1.0, 0.0, 0.0);
        let res = v.norm(5.0);
        assert_eq!(res, GVect::new(5.0, 0.0, 0.0));
    }

    #[test]
    fn test_v_cross_z_x() {
        let v1 = GVect::new(0.0, 0.0, 1.0);
        let v2 = GVect::new(1.0, 0.0, 0.0);
        let res = v1.cross(&v2);
        assert_eq!(res, GVect::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn test_v_cross_x_z() {
        let v1 = GVect::new(1.0, 0.0, 0.0);
        let v2 = GVect::new(0.0, 0.0, 1.0);
        let res = v1.cross(&v2);
        assert_eq!(res, GVect::new(0.0, -1.0, 0.0));
    }

    #[test]
    fn test_v_inner_self() {
        let v = GVect::new(1.0, 2.0, 3.0);
        assert_eq!(v.inner(&v), 1.0*1.0 + 2.0*2.0 + 3.0*3.0);
    }

    #[test]
    fn test_v_mul_one() {
        let v = GVect::new(1.0, 2.0, 3.0);
        let res = v * 1.0;
        assert_eq!(res, v);
    }
}
