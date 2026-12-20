//! Exhaustive edge-case tests for Polygon intersection and metrics.

#[cfg(test)]
mod tests {
    use crate::polygon::GPolygon;
    use crate::primitives::{GVect, GCoord};

    fn create_poly(id: i32, nn: GVect, d: GCoord, is_tri: bool) -> GPolygon {
        let mut poly = GPolygon {
            i_triangle: is_tri,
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
            obj_nn: nn,
            obj_d: d,
            id,
            i_fill_color: 0,
            i_transparency: 0,
            i_type: 0,
            i_priority: 0,
            x_org: [0.0; 4],
            y_org: [0.0; 4],
        };
        poly.init().expect("Init failed");
        poly
    }

    #[test]
    fn test_poly_init_degenerate_points() {
        // Points are all the same -> should fail init (len=0)
        let mut poly = GPolygon {
            i_triangle: false,
            obj_p1: GVect::zero(),
            obj_p2: GVect::zero(),
            obj_p3: GVect::zero(),
            obj_p4: Some(GVect::zero()),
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
        assert!(poly.init().is_err());
    }

    #[test]
    fn test_poly_init_collinear_points() {
        // Points are collinear -> normal vector will be zero
        let mut poly = GPolygon {
            i_triangle: false,
            obj_p1: GVect::new(0.0, 0.0, 0.0),
            obj_p2: GVect::new(1.0, 0.0, 0.0),
            obj_p3: GVect::new(2.0, 0.0, 0.0),
            obj_p4: Some(GVect::new(3.0, 0.0, 0.0)),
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
        assert!(poly.init().is_err());
    }

    #[test]
    fn test_poly_intersection_vertex_hit() {
        let poly = create_poly(1, GVect::new(0.0, 1.0, 0.0), 0.0, false);
        let ray_begin = GVect::new(0.0, 1.0, 0.0); // exactly on vertex P1
        let ray_dir = GVect::new(0.0, -1.0, 0.0);

        let result = poly.check_intersection(&ray_dir, &ray_begin, 0.001);
        assert!(result.is_some());
    }

    #[test]
    fn test_poly_intersection_edge_hit() {
        let poly = create_poly(1, GVect::new(0.0, 1.0, 0.0), 0.0, false);
        let ray_begin = GVect::new(0.5, 1.0, 0.0); // exactly on edge P1-P2
        let ray_dir = GVect::new(0.0, -1.0, 0.0);

        let result = poly.check_intersection(&ray_dir, &ray_begin, 0.001);
        assert!(result.is_some());
    }

    #[test]
    fn test_poly_intersection_ray_inside_polygon() {
        let poly = create_poly(1, GVect::new(0.0, 1.0, 0.0), 0.0, false);
        let ray_begin = GVect::new(0.5, 1.0, 0.5); // inside polygon
        let ray_dir = GVect::new(0.0, -1.0, 0.0);

        let result = poly.check_intersection(&ray_dir, &ray_begin, 0.001);
        assert!(result.is_some());
    }

    #[test]
    fn test_poly_intersection_parallel_offset() {
        let poly = create_poly(1, GVect::new(0.0, 1.0, 0.0), 0.0, false);
        let ray_begin = GVect::new(0.5, 1.0, 0.5);
        let ray_dir = GVect::new(1.0, 0.0, 0.0); // Parallel and offset

        let result = poly.check_intersection(&ray_dir, &ray_begin, 0.001);
        assert!(result.is_none());
    }

    #[test]
    fn test_poly_intersection_too_short_ray() {
        let poly = create_poly(1, GVect::new(0.0, 1.0, 0.0), 0.0, false);
        let ray_begin = GVect::new(0.5, 0.5, 0.5); // t = (0 - 0.5)/-1 = 0.5
        let ray_dir = GVect::new(0.0, -1.0, 0.0);
        
        let result = poly.check_intersection(&ray_dir, &ray_begin, 0.001);
        assert!(result.is_some());
    }

    #[test]
    fn test_poly_intersection_triangle_vertex() {
        let poly = create_poly(1, GVect::new(0.0, 1.0, 0.0), 0.0, true);
        let ray_begin = GVect::new(1.0, 1.0, 0.0); // Vertex P2/P3
        let ray_dir = GVect::new(0.0, -1.0, 0.0);

        let result = poly.check_intersection(&ray_dir, &ray_begin, 0.001);
        assert!(result.is_some());
    }

    #[test]
    fn test_poly_intersection_triangle_outside() {
        let poly = create_poly(1, GVect::new(0.0, 1.0, 0.0), 0.0, true);
        let ray_begin = GVect::new(1.1, 1.0, 0.0); // outside triangle edge
        let ray_dir = GVect::new(0.0, -1.0, 0.0);

        let result = poly.check_intersection(&ray_dir, &ray_begin, 0.001);
        assert!(result.is_none());
    }

    #[test]
    fn test_poly_intersection_back_facing() {
        let poly = create_poly(1, GVect::new(0.0, 1.0, 0.0), 0.0, false);
        let ray_begin = GVect::new(0.5, -1.0, 0.5); // Below polygon
        let ray_dir = GVect::new(0.0, -1.0, 0.0); // Moving away

        let result = poly.check_intersection(&ray_dir, &ray_begin, 0.001);
        assert!(result.is_none());
    }

    #[test]
    fn test_poly_intersection_back_facing_hit() {
        let poly = create_poly(1, GVect::new(0.0, 1.0, 0.0), 0.0, false);
        let ray_begin = GVect::new(0.5, -1.0, 0.5); // Below polygon
        let ray_dir = GVect::new(0.0, 1.0, 0.0); // Moving towards

        let result = poly.check_intersection(&ray_dir, &ray_begin, 0.001);
        assert!(result.is_some());
    }
}
