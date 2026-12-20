//! Exhaustive edge-case tests for the BSP system.

#[cfg(test)]
mod tests {
    use crate::bsp::GBSPNode;
    use crate::primitives::{GVect, GCoord};
    use crate::polygon::GPolygon;
    use crate::world::{GRoom, GRoomBoundingBox};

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
    fn test_bsp_deep_tree_traversal() {
        let mut root = GBSPNode::new(Some(0));
        root.bound_x_min = -10.0; root.bound_x_max = 10.0;
        root.bound_y_min = -10.0; root.bound_y_max = 10.0;
        root.bound_z_min = -10.0; root.bound_z_max = 10.0;

        let mut l1 = GBSPNode::new(Some(1));
        l1.bound_x_min = -10.0; l1.bound_x_max = 0.0;
        l1.bound_y_min = -10.0; l1.bound_y_max = 10.0;
        l1.bound_z_min = -10.0; l1.bound_z_max = 10.0;

        let mut l2 = GBSPNode::new(Some(2));
        l2.bound_x_min = -10.0; l2.bound_x_max = 0.0;
        l2.bound_y_min = -10.0; l2.bound_y_max = 10.0;
        l2.bound_z_min = -10.0; l2.bound_z_max = 0.0;
        l2.dont_care.push(2);

        l1.left = Some(Box::new(l2));
        root.left = Some(Box::new(l1));

        let polygons = vec![
            create_poly(0, GVect::new(0.0, 1.0, 0.0), 0.0, false),
            create_poly(1, GVect::new(1.0, 0.0, 0.0), 0.0, false),
            create_poly(2, GVect::new(0.0, 0.0, 1.0), 0.0, false),
        ];

        let viewer = crate::world::Viewer {
            pos: GVect::new(-1.0, -1.0, -1.0),
            orientation: [GVect::new(0.0, 0.0, 1.0), GVect::new(0.0, 1.0, 0.0), GVect::new(1.0, 0.0, 0.0)],
        };
        let settings = crate::world::RenderSettings::default();
        let mut buffer = Vec::new();

        root.paint(&polygons, &viewer, &settings, &mut buffer);
        assert!(!buffer.is_empty());
    }

    #[test]
    fn test_bsp_insert_on_plane() {
        let mut node = GBSPNode::new(Some(0));
        node.bound_x_min = -10.0; node.bound_x_max = 10.0;
        node.bound_y_min = -10.0; node.bound_y_max = 10.0;
        node.bound_z_min = -10.0; node.bound_z_max = 10.0;

        let poly = create_poly(0, GVect::new(0.0, 1.0, 0.0), 0.0, false);
        let polygons = vec![poly];

        let mut objects = vec![
            crate::world::GDynObject::new("OnPlane", GVect::new(0.0, 0.0, 0.0)),
        ];

        node.insert_object(&polygons, &mut objects, 0, 0);
        assert_eq!(node.right_dyn, Some(0));
        assert_eq!(objects[0].bsp_node, Some(0));
    }

    #[test]
    fn test_bsp_contact_exact_surface() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = -10.0; node.bound_x_max = 10.0;
        node.bound_y_min = -10.0; node.bound_y_max = 10.0;
        node.bound_z_min = -10.0; node.bound_z_max = 10.0;

        let mut poly = create_poly(0, GVect::new(0.0, 1.0, 0.0), 0.0, false);
        poly.obj_nn = GVect::new(0.0, 16.0, 0.0);
        poly.obj_d = 0.0;
        
        let polygons = vec![poly];
        node.dont_care.push(0);

        let mut viewer_pos = GVect::new(0.0, 0.0, 0.0);
        let min_dist = 0.1;

        let result = node.test_contact(&polygons, &mut viewer_pos, min_dist);
        assert_eq!(result, -1);
        assert!(viewer_pos.y < 0.0);
    }

    #[test]
    fn test_bsp_classify_room_no_bboxes() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = 0.0; node.bound_x_max = 1.0;
        node.bound_y_min = 0.0; node.bound_y_max = 1.0;
        node.bound_z_min = 0.0; node.bound_z_max = 1.0;

        let room = GRoom::new("EmptyRoom");
        let rooms = vec![room];
        node.classify_room(&rooms);
        assert_eq!(node.room, None);
    }

    #[test]
    fn test_bsp_classify_room_zero_bbox() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = 0.0; node.bound_x_max = 0.0;
        node.bound_y_min = 0.0; node.bound_y_max = 0.0;
        node.bound_z_min = 0.0; node.bound_z_max = 0.0;

        let mut room = GRoom::new("ZeroRoom");
        room.bounding_boxes.push(GRoomBoundingBox {
            x_min: 0.0, x_max: 0.0,
            y_min: 0.0, y_max: 0.0,
            z_min: 0.0, z_max: 0.0,
        });

        let rooms = vec![room];
        node.classify_room(&rooms);
        assert_eq!(node.room, Some(0));
    }

    #[test]
    fn test_bsp_contact_leaf_recursion() {
        let mut root = GBSPNode::new(Some(0));
        root.bound_x_min = -10.0; root.bound_x_max = 10.0;
        root.bound_y_min = -10.0; root.bound_y_max = 10.0;
        root.bound_z_min = -10.0; root.bound_z_max = 10.0;

        let mut left = GBSPNode::new(Some(1));
        left.bound_x_min = -10.0; left.bound_x_max = 0.0;
        left.bound_y_min = -10.0; left.bound_y_max = 10.0;
        left.bound_z_min = -10.0; left.bound_z_max = 10.0;
        left.dont_care.push(1);

        root.left = Some(Box::new(left));

        let polygons = vec![
            create_poly(0, GVect::new(0.0, 1.0, 0.0), 0.0, false),
            create_poly(1, GVect::new(1.0, 0.0, 0.0), 0.0, false),
        ];

        let mut viewer_pos = GVect::new(-0.05, 0.0, 0.0);
        let min_dist = 0.1;

        let result = root.test_contact(&polygons, &mut viewer_pos, min_dist);
        assert_eq!(result, -1);
    }

    #[test]
    fn test_bsp_contact_far_away() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = -10.0; node.bound_x_max = 10.0;
        node.bound_y_min = -10.0; node.bound_y_max = 10.0;
        node.bound_z_min = -10.0; node.bound_z_max = 10.0;

        let poly = create_poly(0, GVect::new(0.0, 1.0, 0.0), 0.0, false);
        let polygons = vec![poly];
        node.dont_care.push(0);

        let mut viewer_pos = GVect::new(0.0, 10.0, 0.0);
        let min_dist = 0.1;

        let result = node.test_contact(&polygons, &mut viewer_pos, min_dist);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_bsp_contact_empty_node() {
        let mut node = GBSPNode::new(None);
        node.bound_x_min = -10.0; node.bound_x_max = 10.0;
        node.bound_y_min = -10.0; node.bound_y_max = 10.0;
        node.bound_z_min = -10.0; node.bound_z_max = 10.0;

        let polygons = vec![];
        let mut viewer_pos = GVect::new(0.0, 0.0, 0.0);
        let result = node.test_contact(&polygons, &mut viewer_pos, 0.1);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_bsp_contact_deep_nesting() {
        let mut root = GBSPNode::new(Some(0));
        root.bound_x_min = -10.0; root.bound_x_max = 10.0;
        root.bound_y_min = -10.0; root.bound_y_max = 10.0;
        root.bound_z_min = -10.0; root.bound_z_max = 10.0;

        let mut l1 = GBSPNode::new(Some(1));
        l1.bound_x_min = -10.0; l1.bound_x_max = 0.0;
        l1.bound_y_min = -10.0; l1.bound_y_max = 10.0;
        l1.bound_z_min = -10.0; l1.bound_z_max = 10.0;

        let mut l2 = GBSPNode::new(Some(2));
        l2.bound_x_min = -10.0; l2.bound_x_max = -5.0;
        l2.bound_y_min = -10.0; l2.bound_y_max = 10.0;
        l2.bound_z_min = -10.0; l2.bound_z_max = 10.0;

        let mut l3 = GBSPNode::new(Some(3));
        l3.bound_x_min = -10.0; l3.bound_x_max = -7.0;
        l3.bound_y_min = -10.0; l3.bound_y_max = 10.0;
        l3.bound_z_min = -10.0; l3.bound_z_max = 10.0;
        l3.dont_care.push(3);

        l2.left = Some(Box::new(l3));
        l1.left = Some(Box::new(l2));
        root.left = Some(Box::new(l1));

        let polygons = vec![
            create_poly(0, GVect::new(0.0, 1.0, 0.0), 0.0, false),
            create_poly(1, GVect::new(1.0, 0.0, 0.0), 0.0, false),
            create_poly(2, GVect::new(1.0, 0.0, 0.0), 0.0, false),
            create_poly(3, GVect::new(1.0, 0.0, 0.0), 0.0, false),
        ];

        let mut viewer_pos = GVect::new(-8.0, 0.0, 0.0);
        let result = root.test_contact(&polygons, &mut viewer_pos, 0.1);
        assert_eq!(result, -1);
    }

    #[test]
    fn test_bsp_contact_wrong_subtree() {
        let mut root = GBSPNode::new(Some(0));
        root.bound_x_min = -10.0; root.bound_x_max = 10.0;
        root.bound_y_min = -10.0; root.bound_y_max = 10.0;
        root.bound_z_min = -10.0; root.bound_z_max = 10.0;

        let mut left = GBSPNode::new(Some(1));
        left.bound_x_min = -10.0; left.bound_x_max = 0.0;
        left.bound_y_min = -10.0; left.bound_y_max = 10.0;
        left.bound_z_min = -10.0; left.bound_z_max = 10.0;
        left.dont_care.push(1);

        root.left = Some(Box::new(left));

        let polygons = vec![
            create_poly(0, GVect::new(0.0, 1.0, 0.0), 0.0, false),
            create_poly(1, GVect::new(1.0, 0.0, 0.0), 0.0, false),
        ];

        let mut viewer_pos = GVect::new(5.0, 1.0, 0.0); // Clearly Right of Y=0
        let min_dist = 0.1;

        let result = root.test_contact(&polygons, &mut viewer_pos, min_dist);
        assert_eq!(result, 0); // Should not enter left subtree
    }
}
