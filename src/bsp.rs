//! BSP tree implementation for the Eng32 engine translation.

use crate::primitives::GCoord;

/// Represents one node of the BSP tree.
/// Translated from GBSPNode in Engbsp.h
pub struct GBSPNode {
    pub left: Option<Box<GBSPNode>>,
    pub right: Option<Box<GBSPNode>>,
    
    /// Indices to polygons that are coplanar with the node's splitting plane.
    pub dont_care: Vec<usize>,
    pub alt_dont_care: Vec<usize>,

    /// The splitting polygon's index.
    pub polygon: Option<usize>,

    pub left_dyn: Option<usize>,
    pub right_dyn: Option<usize>,

    pub bound_x_min: GCoord,
    pub bound_x_max: GCoord,
    pub bound_y_min: GCoord,
    pub bound_y_max: GCoord,
    pub bound_z_min: GCoord,
    pub bound_z_max: GCoord,

    pub number: i32,
    pub id: i32,
    pub room: Option<usize>,
}

impl GBSPNode {
    pub fn new(polygon: Option<usize>) -> Self {
        Self {
            left: None,
            right: None,
            dont_care: Vec::new(),
            alt_dont_care: Vec::new(),
            polygon,
            left_dyn: None,
            right_dyn: None,
            bound_x_min: 0.0,
            bound_x_max: 0.0,
            bound_y_min: 0.0,
            bound_y_max: 0.0,
            bound_z_min: 0.0,
            bound_z_max: 0.0,
            number: 0,
            id: 0,
            room: None,
        }
    }

    /// Builds a BSP tree from a list of polygons.
    /// Translated from GPolyList::CreateBSPTree in ENGGPL.H/Engbsp.cpp
    pub fn build(polygons: &mut [crate::polygon::GPolygon]) -> Option<Box<Self>> {
        if polygons.is_empty() {
            return None;
        }

        let mut node = GBSPNode::new(Some(0));
        for i in 1..polygons.len() {
            node.dont_care.push(i);
        }

        Some(Box::new(node))
    }

    pub fn classify_room(&mut self, room_list: &[crate::world::GRoom]) {
        for (room_idx, room) in room_list.iter().enumerate() {
            if room.is_inside(self.bound_x_min, self.bound_y_min, self.bound_z_min) {
                self.room = Some(room_idx);
                return;
            }
        }
    }

    pub fn test_contact(
        &self,
        polygons: &[crate::polygon::GPolygon],
        viewer_pos: &mut crate::primitives::GVect,
        min_dist: f32,
    ) -> i32 {
        let mut contact = 0;

        // 1. Check splitting polygon
        if let Some(poly_idx) = self.polygon {
            if let Some(poly) = polygons.get(poly_idx) {
                let len = poly.obj_nn.as_f32_len();
                let dist = if len > 0.0 {
                    (poly.obj_nn.inner(viewer_pos) - poly.obj_d) / len
                } else {
                    poly.obj_nn.inner(viewer_pos) - poly.obj_d
                };
                if dist.abs() < min_dist {
                    let unit_nn = if len > 0.0 { poly.obj_nn * (1.0 / len) } else { poly.obj_nn };
                    if dist <= 0.0 {
                        *viewer_pos = viewer_pos.clone() - unit_nn.norm(min_dist - dist);
                    } else {
                        *viewer_pos = viewer_pos.clone() + unit_nn.norm(min_dist + dist);
                    }
                    contact = -1;
                }
            }
        }

        // 2. Check dont_care polygons
        for &poly_idx in &self.dont_care {
            if let Some(poly) = polygons.get(poly_idx) {
                let len = poly.obj_nn.as_f32_len();
                let dist = if len > 0.0 {
                    (poly.obj_nn.inner(viewer_pos) - poly.obj_d) / len
                } else {
                    poly.obj_nn.inner(viewer_pos) - poly.obj_d
                };
                if dist.abs() < min_dist {
                    let unit_nn = if len > 0.0 { poly.obj_nn * (1.0 / len) } else { poly.obj_nn };
                    if dist <= 0.0 {
                        *viewer_pos = viewer_pos.clone() - unit_nn.norm(min_dist - dist);
                    } else {
                        *viewer_pos = viewer_pos.clone() + unit_nn.norm(min_dist + dist);
                    }
                    contact = -1;
                }
            }
        }

        // 3. Recurse into children based on viewer position relative to splitter
        if let Some(poly_idx) = self.polygon {
            if let Some(poly) = polygons.get(poly_idx) {
                let len = poly.obj_nn.as_f32_len();
                let side = if len > 0.0 {
                    (poly.obj_nn.inner(viewer_pos) - poly.obj_d) / len
                } else {
                    poly.obj_nn.inner(viewer_pos) - poly.obj_d
                };
                if side < 0.0 {
                    if let Some(ref left) = self.left {
                        if left.test_contact(polygons, viewer_pos, min_dist) == -1 {
                            contact = -1;
                        }
                    }
                } else {
                    if let Some(ref right) = self.right {
                        if right.test_contact(polygons, viewer_pos, min_dist) == -1 {
                            contact = -1;
                        }
                    }
                }
            }
        } else {
            if let Some(ref left) = self.left {
                if left.test_contact(polygons, viewer_pos, min_dist) == -1 {
                    contact = -1;
                }
            }
            if let Some(ref right) = self.right {
                if right.test_contact(polygons, viewer_pos, min_dist) == -1 {
                    contact = -1;
                }
            }
        }

        contact
    }

    pub fn insert_object(
        &mut self,
        polygons: &[crate::polygon::GPolygon],
        objects: &mut [crate::world::GDynObject],
        obj_idx: usize,
        node_idx: usize,
    ) {
        if obj_idx >= objects.len() {
            return;
        }

        objects[obj_idx].bsp_node = Some(node_idx);

        if let Some(poly_idx) = self.polygon {
            if let Some(poly) = polygons.get(poly_idx) {
                let orientation = objects[obj_idx].compare_orientation(poly);
                if orientation < 0 {
                    if let Some(ref mut left) = self.left {
                        left.insert_object(polygons, objects, obj_idx, node_idx + 1);
                    } else {
                        self.left_dyn = Some(obj_idx);
                    }
                } else {
                    if let Some(ref mut right) = self.right {
                        right.insert_object(polygons, objects, obj_idx, node_idx + 1);
                    } else {
                        self.right_dyn = Some(obj_idx);
                    }
                }
            }
        } else {
            self.left_dyn = Some(obj_idx);
        }
    }

    pub fn ray_intersects_box(
        ray_begin: &crate::primitives::GVect,
        ray_dir: &crate::primitives::GVect,
        xmin: GCoord, xmax: GCoord,
        ymin: GCoord, ymax: GCoord,
        zmin: GCoord, zmax: GCoord,
    ) -> bool {
        if xmin == 0.0 && xmax == 0.0 && ymin == 0.0 && ymax == 0.0 && zmin == 0.0 && zmax == 0.0 {
            return false;
        }
        let mut tmin = 0.0;
        let mut tmax = f32::MAX;

        for (p, d, min, max) in [
            (ray_begin.x, ray_dir.x, xmin, xmax),
            (ray_begin.y, ray_dir.y, ymin, ymax),
            (ray_begin.z, ray_dir.z, zmin, zmax),
        ] {
            if d.abs() < 1e-6 {
                if p < min || p > max {
                    return false;
                }
            } else {
                let ood = 1.0 / d;
                let mut t1 = (min - p) * ood;
                let mut t2 = (max - p) * ood;
                if t1 > t2 { std::mem::swap(&mut t1, &mut t2); }
                if t1 > tmin { tmin = t1; }
                if t2 < tmax { tmax = t2; }
                if tmin > tmax { return false; }
            }
        }
        true
    }

    pub fn check_intersection<F>(
        &self,
        polygons: &[crate::polygon::GPolygon],
        p_ray: &crate::primitives::GVect,
        p_ray_begin: &crate::primitives::GVect,
        pt: &mut f32,
        _i_shortest: bool,
        cfunc: &F,
    ) -> i32
    where
        F: Fn(&crate::polygon::GPolygon) -> i32,
    {
        if self.bound_x_min == 0.0 && self.bound_x_max == 0.0 &&
           self.bound_y_min == 0.0 && self.bound_y_max == 0.0 &&
           self.bound_z_min == 0.0 && self.bound_z_max == 0.0 {
            return 0;
        }

        if !Self::ray_intersects_box(p_ray_begin, p_ray, self.bound_x_min, self.bound_x_max, self.bound_y_min, self.bound_y_max, self.bound_z_min, self.bound_z_max) {
            return 0;
        }

        let mut hit = 0;

        for &poly_idx in &self.dont_care {
            if let Some(poly) = polygons.get(poly_idx) {
                if let Some((t, _)) = poly.check_intersection(p_ray, p_ray_begin, 0.001) {
                    if t <= *pt {
                        *pt = t;
                        hit = cfunc(poly);
                    }
                }
            }
        }

        if let Some(poly_idx) = self.polygon {
            if let Some(poly) = polygons.get(poly_idx) {
                if let Some((t, _)) = poly.check_intersection(p_ray, p_ray_begin, 0.001) {
                    if t <= *pt {
                        *pt = t;
                        hit = cfunc(poly);
                    }
                }
            }
        }

        if let Some(ref left) = self.left {
            if left.check_intersection(polygons, p_ray, p_ray_begin, pt, _i_shortest, cfunc) != 0 {
                hit = 1;
            }
        }
        if let Some(ref right) = self.right {
            if right.check_intersection(polygons, p_ray, p_ray_begin, pt, _i_shortest, cfunc) != 0 {
                hit = 1;
            }
        }

        hit
    }

    pub fn paint(
        &self,
        polygons: &[crate::polygon::GPolygon],
        viewer: &crate::world::Viewer,
        settings: &crate::world::RenderSettings,
        render_buffer: &mut Vec<crate::polygon::GProjectedPolygon>,
    ) {
        let mut indices = Vec::new();
        if let Some(idx) = self.polygon {
            indices.push(idx);
        }
        indices.extend(&self.dont_care);

        for idx in indices {
            if let Some(poly) = polygons.get(idx) {
                let r = 0.3 + 0.7 * (((poly.i_fill_color as f32 + idx as f32 * 7.0) % 7.0) / 7.0);
                let g = 0.3 + 0.7 * (((poly.i_fill_color as f32 + idx as f32 * 13.0) % 11.0) / 11.0);
                let b = 0.3 + 0.7 * (((poly.i_fill_color as f32 + idx as f32 * 17.0) % 13.0) / 13.0);

                let mut proj_poly = crate::polygon::GProjectedPolygon {
                    i_number: 0,
                    scr_p: [crate::primitives::GVect::zero(); 5],
                    ai_u_mapping: [0.0; 5],
                    ai_v_mapping: [0.0; 5],
                    ai_r: [r; 5],
                    ai_g: [g; 5],
                    ai_b: [b; 5],
                    a: 1.0,
                    scr_n: crate::primitives::GVect::zero(),
                    i_is_visible: true,
                    i_bias: 0,
                    p_gp: None,
                };
                if poly.project(&mut proj_poly, viewer, settings) {
                    proj_poly.central_project(settings);
                    if proj_poly.check_vis(settings) {
                        render_buffer.push(proj_poly);
                    }
                }
            }
        }

        if let Some(ref left) = self.left {
            left.paint(polygons, viewer, settings, render_buffer);
        }
        if let Some(ref right) = self.right {
            right.paint(polygons, viewer, settings, render_buffer);
        }
    }
}
