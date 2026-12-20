//! Tests for Polygon intersection logic.

#[cfg(test)]
mod tests {
    use crate::polygon::GPolygon;
    use crate::primitives::{GVect, GCoord};

    fn create_test_polygon() -> GPolygon {
        let mut poly = GPolygon {
            i_triangle: false,
            obj_p1: GVect::new(0.0, 0.0, 0.0),
            obj_p2: GVect::new(1.0, 0.0, 0.0),
            obj_p3: GVect::new(1.0, 0.0, 1.0),
            obj_p4: Some(GVect::new(0.0, 0.0, 1.0)),
            ov12: GVect::zero(),
            ov23: GVect::zero(),
            ov34: GVect::zero(),
            ov41: GVect::zero(),
            nov12: GVect::zero(),
            nov23: GVect::zero(),
            nov34: GVect::zero(),
            nov41: GVect::zero(),
            obj_nn: GVect::zero(),
            obj_d: 0.0,
            id: 1,
            i_fill_color: 0,
            i_transparency: 0,
            i_type: 0,
            i_priority: 0,
            x_org: [0.0; 4],
            y_org: [0.0; 4],
        };
        poly.init().expect("Failed to init polygon");
        poly
    }

    #[test]
    fn test_poly_intersection_hit() {
        let poly = create_test_polygon();
        let ray_begin = GVect::new(0.5, 1.0, 0.5);
        let ray_dir = GVect::new(0.0, -1.0, 0.0); // Pointing down

        let result = poly.check_intersection(&ray_dir, &ray_begin, 10.0);
        assert!(result.is_some());
        let (t, point) = result.unwrap();
        assert!((t - 1.0).abs() < 1e-6);
        assert!((point.y - 0.0).abs() < 1e-6);
    }

    #[test]
    fn test_poly_intersection_miss_parallel() {
        let poly = create_test_polygon();
        let ray_begin = GVect::new(0.5, 1.0, 0.5);
        let ray_dir = GVect::new(1.0, 0.0, 0.0); // Parallel to plane

        let result = poly.check_intersection(&ray_dir, &ray_begin, 10.0);
        assert!(result.is_none());
    }

    #[test]
    fn test_poly_intersection_miss_wrong_side() {
        let poly = create_test_polygon();
        let ray_begin = GVect::new(0.5, -1.0, 0.5);
        let ray_dir = GVect::new(0.0, -1.0, 0.0); // Pointing away

        let result = poly.check_intersection(&ray_dir, &ray_begin, 10.0);
        assert!(result.is_none());
    }

    #[test]
    fn test_poly_intersection_too_far() {
        let poly = create_test_polygon();
        let ray_begin = GVect::new(0.5, 10.0, 0.5);
        let ray_dir = GVect::new(0.0, -1.0, 0.0); // t = (0 - 10)/-1 = 10.0

        let result = poly.check_intersection(&ray_dir, &ray_begin, 10.0);
        assert!(result.is_none());
    }

    #[test]
    fn test_poly_intersection_edge_hit() {
        let poly = create_test_polygon();
        let ray_begin = GVect::new(0.0, 1.0, 0.0); // exactly on edge
        let ray_dir = GVect::new(0.0, -1.0, 0.0);

        let result = poly.check_intersection(&ray_dir, &ray_begin, 10.0);
        assert!(result.is_some());
    }

    #[test]
    fn test_poly_intersection_just_outside() {
        let poly = create_test_polygon();
        let ray_begin = GVect::new(20.0, 1.0, 0.5); // Far outside X range
        let ray_dir = GVect::new(0.0, -1.0, 0.0);

        let result = poly.check_intersection(&ray_dir, &ray_begin, 10.0);
        assert!(result.is_none());
    }

    #[test]
    fn test_poly_intersection_triangle() {
        let mut poly = create_test_polygon();
        poly.i_triangle = true;
        let ray_begin = GVect::new(0.5, 1.0, 0.5);
        let ray_dir = GVect::new(0.0, -1.0, 0.0);

        let result = poly.check_intersection(&ray_dir, &ray_begin, 10.0);
        assert!(result.is_some());
    }

    #[test]
    fn test_poly_intersection_ray_starts_on_plane() {
        let poly = create_test_polygon();
        let ray_begin = GVect::new(0.5, 0.0, 0.5);
        let ray_dir = GVect::new(0.0, -1.0, 0.0);

        let result = poly.check_intersection(&ray_dir, &ray_begin, 10.0);
        assert!(result.is_some());
        let (t, _) = result.unwrap();
        assert!(t.abs() < 1e-6);
    }

    #[test]
    fn test_poly_intersection_ray_starts_behind_plane() {
        let poly = create_test_polygon();
        let ray_begin = GVect::new(0.5, -0.1, 0.5);
        let ray_dir = GVect::new(0.0, -1.0, 0.0);

        let result = poly.check_intersection(&ray_dir, &ray_begin, 10.0);
        assert!(result.is_none());
    }

    #[test]
    fn test_poly_intersection_degenerate_ray_dir() {
        let poly = create_test_polygon();
        let ray_begin = GVect::new(0.5, 1.0, 0.5);
        let ray_dir = GVect::zero();

        let result = poly.check_intersection(&ray_dir, &ray_begin, 10.0);
        assert!(result.is_none());
    }

    #[test]
    fn test_poly_intersection_almost_parallel_hit_basic() {
        let poly = create_test_polygon();
        let ray_begin = GVect::new(-1.0, 1.0, 0.5);
        let ray_dir = GVect::new(1.0, -1.0, 0.0); // 45 degrees

        let result = poly.check_intersection(&ray_dir, &ray_begin, 10.0);
        assert!(result.is_some());
    }

    #[test]
    fn test_poly_intersection_just_miss_diagonal() {
        let poly = create_test_polygon();
        let ray_begin = GVect::new(-2.1, 1.0, 0.5);
        let ray_dir = GVect::new(1.0, -1.0, 0.0); 
        
        let result = poly.check_intersection(&ray_dir, &ray_begin, 10.0);
        assert!(result.is_none());
    }

    #[test]
    fn test_poly_intersection_just_inside_max_t() {
        let poly = create_test_polygon();
        let ray_begin = GVect::new(0.5, 9.9, 0.5);
        let ray_dir = GVect::new(0.0, -10.0, 0.0); // Ray length is 10

        let result = poly.check_intersection(&ray_dir, &ray_begin, 0.001);
        assert!(result.is_some());
    }

    #[test]
    fn test_poly_init_success() {
        let mut poly = GPolygon {
            i_triangle: false,
            obj_p1: GVect::new(0.0, 0.0, 0.0),
            obj_p2: GVect::new(1.0, 0.0, 0.0),
            obj_p3: GVect::new(1.0, 0.0, 1.0),
            obj_p4: Some(GVect::new(0.0, 0.0, 1.0)),
            ov12: GVect::zero(),
            ov23: GVect::zero(),
            ov34: GVect::zero(),
            ov41: GVect::zero(),
            nov12: GVect::zero(),
            nov23: GVect::zero(),
            nov34: GVect::zero(),
            nov41: GVect::zero(),
            obj_nn: GVect::zero(),
            obj_d: 0.0,
            id: 1,
            i_fill_color: 0,
            i_transparency: 0,
            i_type: 0,
            i_priority: 0,
            x_org: [0.0; 4],
            y_org: [0.0; 4],
        };
        assert!(poly.init().is_ok());
    }

    #[test]
    fn test_poly_init_triangle_success() {
        let mut poly = GPolygon {
            i_triangle: true,
            obj_p1: GVect::new(0.0, 0.0, 0.0),
            obj_p2: GVect::new(1.0, 0.0, 0.0),
            obj_p3: GVect::new(0.0, 0.0, 1.0),
            obj_p4: None,
            ov12: GVect::zero(),
            ov23: GVect::zero(),
            ov34: GVect::zero(),
            ov41: GVect::zero(),
            nov12: GVect::zero(),
            nov23: GVect::zero(),
            nov34: GVect::zero(),
            nov41: GVect::zero(),
            obj_nn: GVect::zero(),
            obj_d: 0.0,
            id: 1,
            i_fill_color: 0,
            i_transparency: 0,
            i_type: 0,
            i_priority: 0,
            x_org: [0.0; 4],
            y_org: [0.0; 4],
        };
        assert!(poly.init().is_ok());
    }
}
