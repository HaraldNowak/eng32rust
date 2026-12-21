//! Tests for the BSP system.

#[cfg(test)]
mod tests {
    use crate::bsp::GBSPNode;
    use crate::primitives::{GVect, GCoord};
    use crate::polygon::GPolygon;
    use crate::room::GRoom;
    use crate::room::GRoomBoundingBox;
    use crate::r#dyn::GDynObject;

    fn create_dummy_polygon(id: i32, nn: GVect, d: GCoord) -> GPolygon {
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
        poly.obj_nn = nn.norm(16.0);
        poly.obj_d = d;
        poly
    }

    #[test]
    fn test_bsp_classify_room() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = 1.0; node.bound_x_max = 2.0;
        node.bound_y_min = 1.0; node.bound_y_max = 2.0;
        node.bound_z_min = 1.0; node.bound_z_max = 2.0;

        let mut room = GRoom::new("TestRoom");
        room.bounding_boxes.push(GRoomBoundingBox {
            x_min: 0.0, x_max: 5.0,
            y_min: 0.0, y_max: 5.0,
            z_min: 0.0, z_max: 5.0,
        });

        let rooms = vec![room];
        node.classify_room(&rooms);

        assert_eq!(node.room, Some(0));

        // Test outside room
        let mut node_outside = GBSPNode::new(None);
        node_outside.bound_x_min = 10.0; node_outside.bound_x_max = 11.0;
        node_outside.bound_y_min = 1.0; node_outside.bound_y_max = 2.0;
        node_outside.bound_z_min = 1.0; node_outside.bound_z_max = 2.0;
        
        node_outside.classify_room(&rooms);
        assert_eq!(node_outside.room, None);
    }

    #[test]
    fn test_bsp_check_intersection_basic() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = -100.0; node.bound_x_max = 100.0;
        node.bound_y_min = -100.0; node.bound_y_max = 100.0;
        node.bound_z_min = -100.0; node.bound_z_max = 100.0;

        let poly = create_dummy_polygon(1, GVect::new(0.0, 1.0, 0.0), 0.0);
        let polygons = vec![poly];
        node.dont_care.push(0);

        let ray_begin = GVect::new(0.5, 1.0, 0.5);
        let ray_dir = GVect::new(0.0, -1.0, 0.0);
        let mut pt = 1.0;

        let result = node.check_intersection(
            &polygons,
            &ray_dir,
            &ray_begin,
            &mut pt,
            true,
            &|_| 1,
        );

        assert_eq!(result, 1);
        assert!((pt - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_bsp_culling_by_bbox() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = 10.0; node.bound_x_max = 20.0;
        node.bound_y_min = 10.0; node.bound_y_max = 20.0;
        node.bound_z_min = 10.0; node.bound_z_max = 20.0;

        let poly = create_dummy_polygon(1, GVect::new(0.0, 1.0, 0.0), 0.0);
        let polygons = vec![poly];
        node.dont_care.push(0);

        let ray_begin = GVect::new(0.0, 0.0, 0.0);
        let ray_dir = GVect::new(0.0, -1.0, 0.0);
        let mut pt = 1.0;

        let result = node.check_intersection(
            &polygons,
            &ray_dir,
            &ray_begin,
            &mut pt,
            true,
            &|_| 1,
        );

        assert_eq!(result, 0);
    }

    #[test]
    fn test_bsp_dynamic_insert() {
        let mut node = GBSPNode::new(Some(0));
        node.bound_x_min = -10.0; node.bound_x_max = 10.0;
        node.bound_y_min = -10.0; node.bound_y_max = 10.0;
        node.bound_z_min = -10.0; node.bound_z_max = 10.0;

        let poly = create_dummy_polygon(0, GVect::new(0.0, 1.0, 0.0), 0.0);
        let polygons = vec![poly];

        let mut objects = vec![
            crate::r#dyn::GDynObject::new("Obj1", GVect::new(0.0, -1.0, 0.0)),
            crate::r#dyn::GDynObject::new("Obj2", GVect::new(0.0, 1.0, 0.0)),
        ];

        node.insert_object(&polygons, &mut objects, 0, 0);
        node.insert_object(&polygons, &mut objects, 1, 0);

        assert_eq!(node.left_dyn, Some(0));
        assert_eq!(node.right_dyn, Some(1));
        assert_eq!(objects[0].bsp_node, Some(0));
        assert_eq!(objects[1].bsp_node, Some(0));
    }

    #[test]
    fn test_bsp_contact_basic() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = -10.0; node.bound_x_max = 10.0;
        node.bound_y_min = -10.0; node.bound_y_max = 10.0;
        node.bound_z_min = -10.0; node.bound_z_max = 10.0;

        let poly = create_dummy_polygon(0, GVect::new(0.0, 1.0, 0.0), 0.0);
        let polygons = vec![poly];
        node.dont_care.push(0);

        let mut viewer_pos = GVect::new(0.0, -0.05, 0.0); // Below plane (front side)
        let min_dist = 0.1;

        let result = node.test_contact(&polygons, &mut viewer_pos, min_dist);
        
        assert_eq!(result, -1);
        assert!(viewer_pos.y < -0.05); // Should have been pushed further away (downwards)
    }

    #[test]
    fn test_bsp_paint_traversal() {
        let mut root = GBSPNode::new(Some(0));
        root.bound_x_min = -10.0; root.bound_x_max = 10.0;
        root.bound_y_min = -10.0; root.bound_y_max = 10.0;
        root.bound_z_min = -10.0; root.bound_z_max = 10.0;

        let poly = create_dummy_polygon(0, GVect::new(0.0, 1.0, 0.0), 0.0);
        let polygons = vec![poly];

        let viewer = crate::world::Viewer {
            pos: GVect::new(0.0, 1.0, 0.0), // Above the plane
            orientation: [
                GVect::new(0.0, 0.0, 1.0), // Forward
                GVect::new(0.0, 1.0, 0.0), // Up
                GVect::new(1.0, 0.0, 0.0), // Right
            ],
        };
        let settings = crate::world::RenderSettings::default();
        let mut render_buffer = Vec::new();

        root.paint(&polygons, &viewer, &settings, &mut render_buffer);
        
        let mut root_with_dc = GBSPNode::new(Some(0));
        root_with_dc.bound_x_min = -10.0; root_with_dc.bound_x_max = 10.0;
        root_with_dc.bound_y_min = -10.0; root_with_dc.bound_y_max = 10.0;
        root_with_dc.bound_z_min = -10.0; root_with_dc.bound_z_max = 10.0;
        root_with_dc.dont_care.push(0);

        let mut buffer = Vec::new();
        root_with_dc.paint(&polygons, &viewer, &settings, &mut buffer);
        
        assert!(!buffer.is_empty());
    }

    #[test]
    fn test_bsp_recursive_contact() {
        // Create a small tree: Root (Y=0) -> Left (X=0)
        let mut root = GBSPNode::new(Some(0));
        root.bound_x_min = -10.0; root.bound_x_max = 10.0;
        root.bound_y_min = -10.0; root.bound_y_max = 10.0;
        root.bound_z_min = -10.0; root.bound_z_max = 10.0;

        let mut left_node = GBSPNode::new(Some(1));
        left_node.bound_x_min = -10.0; left_node.bound_x_max = 0.0;
        left_node.bound_y_min = -10.0; left_node.bound_y_max = 10.0;
        left_node.bound_z_min = -10.0; left_node.bound_z_max = 10.0;
        left_node.dont_care.push(1);

        root.left = Some(Box::new(left_node));

        let poly0 = create_dummy_polygon(0, GVect::new(0.0, 1.0, 0.0), 0.0);
        let poly1 = create_dummy_polygon(1, GVect::new(1.0, 0.0, 0.0), 0.0);
        let polygons = vec![poly0, poly1];

        let mut viewer_pos = GVect::new(-0.05, -0.05, 0.0); // Near both planes
        let min_dist = 0.1;

        let result = root.test_contact(&polygons, &mut viewer_pos, min_dist);
        assert_eq!(result, -1);
    }

    #[test]
    fn test_bsp_dynamic_insert_nesting() {
        let mut root = GBSPNode::new(Some(0));
        root.bound_x_min = -10.0; root.bound_x_max = 10.0;
        root.bound_y_min = -10.0; root.bound_y_max = 10.0;
        root.bound_z_min = -10.0; root.bound_z_max = 10.0;

        let mut left_node = GBSPNode::new(Some(1));
        left_node.bound_x_min = -10.0; left_node.bound_x_max = 0.0;
        left_node.bound_y_min = -10.0; left_node.bound_y_max = 10.0;
        left_node.bound_z_min = -10.0; left_node.bound_z_max = 10.0;
        
        root.left = Some(Box::new(left_node));

        let poly0 = create_dummy_polygon(0, GVect::new(0.0, 1.0, 0.0), 0.0);
        let poly1 = create_dummy_polygon(1, GVect::new(1.0, 0.0, 0.0), 0.0);
        let polygons = vec![poly0, poly1];

        let mut objects = vec![
            crate::r#dyn::GDynObject::new("Obj1", GVect::new(-1.0, -1.0, 0.0)), // Left of poly0
        ];

        // Root should send it to left_node
        root.insert_object(&polygons, &mut objects, 0, 0);
        assert_eq!(objects[0].bsp_node, Some(1)); // Should be in the left leaf (index 1)
    }

    #[test]
    fn test_bsp_new_node_defaults() {
        let node = GBSPNode::new(Some(5));
        assert_eq!(node.polygon, Some(5));
        assert!(node.left.is_none());
        assert!(node.right.is_none());
        assert!(node.left_dyn.is_none());
        assert!(node.right_dyn.is_none());
        assert_eq!(node.room, None);
        assert!(node.dont_care.is_empty());
    }

    #[test]
    fn test_bsp_new_node_none() {
        let node = GBSPNode::new(None);
        assert_eq!(node.polygon, None);
    }

    #[test]
    fn test_bsp_bounding_box_empty() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = 0.0; node.bound_x_max = 0.0;
        node.bound_y_min = 0.0; node.bound_y_max = 0.0;
        node.bound_z_min = 0.0; node.bound_z_max = 0.0;

        let poly = create_dummy_polygon(1, GVect::new(0.0, 1.0, 0.0), 0.0);
        let polygons = vec![poly];
        node.dont_care.push(0);

        let ray_begin = GVect::new(1.0, 1.0, 1.0);
        let ray_dir = GVect::new(0.0, -1.0, 0.0);
        let mut pt = 1.0;

        let result = node.check_intersection(
            &polygons,
            &ray_dir,
            &ray_begin,
            &mut pt,
            true,
            &|_| 1,
        );

        assert_eq!(result, 0);
    }

    #[test]
    fn test_bsp_contact_no_dont_care() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = -10.0; node.bound_x_max = 10.0;
        node.bound_y_min = -10.0; node.bound_y_max = 10.0;
        node.bound_z_min = -10.0; node.bound_z_max = 10.0;

        let poly = create_dummy_polygon(0, GVect::new(0.0, 1.0, 0.0), 0.0);
        let polygons = vec![poly];
        // No dont_care

        let mut viewer_pos = GVect::new(0.0, -0.05, 0.0);
        let min_dist = 0.1;

        let result = node.test_contact(&polygons, &mut viewer_pos, min_dist);
        assert_eq!(result, 0); // Should not contact without dont_care
    }

    #[test]
    fn test_bsp_contact_with_large_min_dist() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = -10.0; node.bound_x_max = 10.0;
        node.bound_y_min = -10.0; node.bound_y_max = 10.0;
        node.bound_z_min = -10.0; node.bound_z_max = 10.0;

        let poly = create_dummy_polygon(0, GVect::new(0.0, 1.0, 0.0), 0.0);
        let polygons = vec![poly];
        node.dont_care.push(0);

        let mut viewer_pos = GVect::new(0.0, -0.5, 0.0);
        let min_dist = 1.0; // Large min_dist

        let result = node.test_contact(&polygons, &mut viewer_pos, min_dist);
        assert_eq!(result, -1);
        assert!(viewer_pos.y < -0.5);
    }

    #[test]
    fn test_bsp_paint_empty_polygons() {
        let root = GBSPNode::new(None);
        let polygons = vec![];
        let viewer = crate::world::Viewer {
            pos: GVect::zero(),
            orientation: [GVect::new(1.0, 0.0, 0.0), GVect::new(0.0, 1.0, 0.0), GVect::new(0.0, 0.0, 1.0)],
        };
        let settings = crate::world::RenderSettings::default();
        let mut buffer = Vec::new();

        root.paint(&polygons, &viewer, &settings, &mut buffer);
        assert!(buffer.is_empty());
    }

    #[test]
    fn test_bsp_insert_object_out_of_bounds() {
        let mut node = GBSPNode::new(Some(0));
        node.bound_x_min = -1.0; node.bound_x_max = 1.0;
        node.bound_y_min = -1.0; node.bound_y_max = 1.0;
        node.bound_z_min = -1.0; node.bound_z_max = 1.0;

        let poly = create_dummy_polygon(0, GVect::new(0.0, 1.0, 0.0), 0.0);
        let polygons = vec![poly];

        let mut objects = vec![
            crate::r#dyn::GDynObject::new("Out", GVect::new(10.0, 10.0, 10.0)),
        ];

        node.insert_object(&polygons, &mut objects, 0, 0);
        // It should still be inserted somewhere based on plane, 
        // bounding box is used in check_intersection, not usually in insert_object.
        assert!(node.left_dyn.is_some() || node.right_dyn.is_some());
    }

    #[test]
    fn test_bsp_classify_room_multiple_rooms() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = 1.0; node.bound_x_max = 2.0;
        node.bound_y_min = 1.0; node.bound_y_max = 2.0;
        node.bound_z_min = 1.0; node.bound_z_max = 2.0;

        let mut room0 = GRoom::new("Room0");
        room0.bounding_boxes.push(GRoomBoundingBox { x_min: 0.0, x_max: 0.5, y_min: 0.0, y_max: 0.5, z_min: 0.0, z_max: 0.5 });

        let mut room1 = GRoom::new("Room1");
        room1.bounding_boxes.push(GRoomBoundingBox { x_min: 0.0, x_max: 5.0, y_min: 0.0, y_max: 5.0, z_min: 0.0, z_max: 5.0 });

        let rooms = vec![room0, room1];
        node.classify_room(&rooms);

        assert_eq!(node.room, Some(1));
    }

    #[test]
    fn test_bsp_check_intersection_no_dont_care() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = -100.0; node.bound_x_max = 100.0;
        node.bound_y_min = -100.0; node.bound_y_max = 100.0;
        node.bound_z_min = -100.0; node.bound_z_max = 100.0;

        let polygons = vec![];
        let ray_begin = GVect::new(0.5, 1.0, 0.5);
        let ray_dir = GVect::new(0.0, -1.0, 0.0);
        let mut pt = 1.0;

        let result = node.check_intersection(
            &polygons,
            &ray_dir,
            &ray_begin,
            &mut pt,
            true,
            &|_| 1,
        );

        assert_eq!(result, 0);
    }

    #[test]
    fn test_bsp_room_outside() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = -1.0; node.bound_x_max = 1.0;
        node.bound_y_min = -1.0; node.bound_y_max = 1.0;
        node.bound_z_min = -1.0; node.bound_z_max = 1.0;

        let mut room = GRoom::new("FarRoom");
        room.bounding_boxes.push(GRoomBoundingBox {
            x_min: 10.0, x_max: 20.0,
            y_min: 10.0, y_max: 20.0,
            z_min: 10.0, z_max: 20.0,
        });

        let rooms = vec![room];
        node.classify_room(&rooms);
        assert_eq!(node.room, None);
    }

    #[test]
    fn test_bsp_ray_parallel_bbox() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = -1.0; node.bound_x_max = 1.0;
        node.bound_y_min = -1.0; node.bound_y_max = 1.0;
        node.bound_z_min = -1.0; node.bound_z_max = 1.0;

        let polygons = vec![];
        // Ray perpendicular to z axis, ray_dir.z = 0 (parallel to z bounds)
        let ray_begin = GVect::new(0.0, 0.0, 5.0);
        let ray_dir = GVect::new(1.0, 0.0, 0.0);
        let mut pt = 10.0;

        let result = node.check_intersection(
            &polygons,
            &ray_dir,
            &ray_begin,
            &mut pt,
            true,
            &|_| 1,
        );
        assert_eq!(result, 0);
    }

    #[test]
    fn test_bsp_empty_tree_build() {
        let mut empty_polys: Vec<GPolygon> = Vec::new();
        let tree = GBSPNode::build(&mut empty_polys);
        assert!(tree.is_none());
    }

    #[test]
    fn test_world_dyn_object_orientation_coplanar() {
        let poly = create_dummy_polygon(0, GVect::new(0.0, 1.0, 0.0), 0.0);
        let obj = crate::r#dyn::GDynObject::new("Obj", GVect::new(1.0, 0.0, 1.0));
        let orientation = obj.compare_orientation(&poly);
        assert_eq!(orientation, 0); // Coplanar or within tolerance
    }

    #[test]
    fn test_bsp_alt_dont_care_handling() {
        let mut node = GBSPNode::new(Some(0));
        node.alt_dont_care.push(1);
        assert_eq!(node.alt_dont_care.len(), 1);
        assert_eq!(node.alt_dont_care[0], 1);
    }

    #[test]
    fn test_bsp_node_default_properties() {
        let node = GBSPNode::new(None);
        assert_eq!(node.number, 0);
        assert_eq!(node.id, 0);
        assert!(node.left.is_none());
        assert!(node.right.is_none());
        assert!(node.left_dyn.is_none());
        assert!(node.right_dyn.is_none());
    }

    #[test]
    fn test_bsp_ray_intersects_box_edge() {
        let ray_begin = GVect::new(-5.0, 0.0, 0.0);
        let ray_dir = GVect::new(1.0, 0.0, 0.0);
        // Box exactly starting at x = 0
        let intersects = GBSPNode::ray_intersects_box(
            &ray_begin, &ray_dir,
            0.0, 5.0,
            -1.0, 1.0,
            -1.0, 1.0,
        );
        assert!(intersects);
    }

    #[test]
    fn test_bsp_check_intersection_multiple_hits() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = -10.0; node.bound_x_max = 10.0;
        node.bound_y_min = -10.0; node.bound_y_max = 10.0;
        node.bound_z_min = -10.0; node.bound_z_max = 10.0;

        let poly = create_dummy_polygon(0, GVect::new(0.0, 1.0, 0.0), 0.0);
        node.dont_care.push(0);

        let polygons = vec![poly];
        let ray_begin = GVect::new(0.5, 0.5, 0.5);
        let ray_dir = GVect::new(0.0, -1.0, 0.0);
        let mut pt = 1.0;

        let result = node.check_intersection(
            &polygons,
            &ray_dir,
            &ray_begin,
            &mut pt,
            true,
            &|p| p.id + 1,
        );
        assert!(result > 0);
    }

    #[test]
    fn test_bsp_node_empty_properties() {
        let node = GBSPNode::new(None);
        assert!(node.polygon.is_none());
        assert!(node.left.is_none());
        assert!(node.right.is_none());
        assert_eq!(node.dont_care.len(), 0);
        assert_eq!(node.id, 0);
    }

    #[test]
    fn test_bsp_build_empty_list() {
        let mut polygons: Vec<GPolygon> = Vec::new();
        let tree = GBSPNode::build(&mut polygons);
        assert!(tree.is_none());
    }

    #[test]
    fn test_bsp_classify_room_multiple_overlapping() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = 2.0; node.bound_x_max = 3.0;
        node.bound_y_min = 2.0; node.bound_y_max = 3.0;
        node.bound_z_min = 2.0; node.bound_z_max = 3.0;

        let mut r1 = GRoom::new("Room1");
        r1.bounding_boxes.push(GRoomBoundingBox { x_min: 0.0, x_max: 10.0, y_min: 0.0, y_max: 10.0, z_min: 0.0, z_max: 10.0 });
        let mut r2 = GRoom::new("Room2");
        r2.bounding_boxes.push(GRoomBoundingBox { x_min: 2.0, x_max: 4.0, y_min: 2.0, y_max: 4.0, z_min: 2.0, z_max: 4.0 });

        let rooms = vec![r1, r2];
        node.classify_room(&rooms);
        assert_eq!(node.room, Some(0)); // Matches first room that satisfies
    }

    #[test]
    fn test_bsp_contact_with_multiple_planes() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = -10.0; node.bound_x_max = 10.0;
        node.bound_y_min = -10.0; node.bound_y_max = 10.0;
        node.bound_z_min = -10.0; node.bound_z_max = 10.0;
        let poly = create_dummy_polygon(0, GVect::new(0.0, 1.0, 0.0), 0.0);
        let polygons = vec![poly];
        node.dont_care.push(0);

        let mut viewer_pos = GVect::new(0.0, -0.05, 0.0);
        let result = node.test_contact(&polygons, &mut viewer_pos, 0.1);
        assert_eq!(result, -1);
    }

    #[test]
    fn test_bsp_ray_box_intersection_edge_cases() {
        // Ray starting outside, parallel to box
        let intersects = GBSPNode::ray_intersects_box(
            &GVect::new(-10.0, 5.0, 5.0),
            &GVect::new(1.0, 0.0, 0.0),
            0.0, 10.0,
            0.0, 10.0,
            0.0, 10.0,
        );
        assert!(intersects);
    }

    #[test]
    fn test_bsp_insert_object_edge() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = -10.0; node.bound_x_max = 10.0;
        node.bound_y_min = -10.0; node.bound_y_max = 10.0;
        node.bound_z_min = -10.0; node.bound_z_max = 10.0;
        let polygons = Vec::new();
        let mut objects = vec![crate::r#dyn::GDynObject::new("Obj", GVect::new(0.0, 0.0, 0.0))];

        node.insert_object(&polygons, &mut objects, 0, 0);
        assert_eq!(node.left_dyn, Some(0));
    }

    #[test]
    fn test_bsp_paint_traversal_empty() {
        let root = GBSPNode::new(None);
        let polygons = Vec::new();
        let mut render_buf = Vec::new();
        let viewer = crate::world::Viewer::new();
        let settings = crate::world::RenderSettings::default();

        root.paint(&polygons, &viewer, &settings, &mut render_buf);
        assert_eq!(render_buf.len(), 0);
    }

    #[test]
    fn test_bsp_check_intersection_no_hit() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = -10.0; node.bound_x_max = 10.0;
        node.bound_y_min = -10.0; node.bound_y_max = 10.0;
        node.bound_z_min = -10.0; node.bound_z_max = 10.0;

        let poly = create_dummy_polygon(0, GVect::new(0.0, 1.0, 0.0), 0.0);
        node.dont_care.push(0);

        let polygons = vec![poly];
        let ray_begin = GVect::new(0.5, 50.0, 0.5);
        let ray_dir = GVect::new(0.0, 1.0, 0.0); // pointing away
        let mut pt = 10.0;

        let result = node.check_intersection(
            &polygons,
            &ray_dir,
            &ray_begin,
            &mut pt,
            true,
            &|p| p.id + 1,
        );
        assert_eq!(result, 0);
    }

    #[test]
    fn test_bsp_alt_dont_care_handling_edge() {
        let mut node = GBSPNode::new(None);
        node.alt_dont_care.push(0);
        assert_eq!(node.alt_dont_care.len(), 1);
        assert_eq!(node.alt_dont_care[0], 0);
    }
}

