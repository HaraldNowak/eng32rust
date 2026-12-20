//! Polygon logic for the Eng32 engine translation.

use crate::primitives::{GCoord, GTCoord, GVect, GVect5};

/// Represents a projected polygon on the screen.
/// Translated from GProjectedPolygon in enggp.h
pub struct GProjectedPolygon {
    pub i_number: usize,
    pub scr_p: [GVect; 5],
    pub ai_u_mapping: [GTCoord; 5],
    pub ai_v_mapping: [GTCoord; 5],
    pub ai_r: [GTCoord; 5],
    pub ai_g: [GTCoord; 5],
    pub ai_b: [GTCoord; 5],
    pub a: f32, // transparency
    pub scr_n: GVect, // Normal vector in screen space
    pub i_is_visible: bool,
    pub i_bias: i32,
    pub p_gp: Option<GPolygon>,
}

impl GProjectedPolygon {
    pub fn central_project(&mut self, settings: &crate::world::RenderSettings) {
        for i in 0..self.i_number {
            self.scr_p[i].central_project(settings);
        }
    }

    pub fn check_vis(&mut self, settings: &crate::world::RenderSettings) -> bool {
        self.i_is_visible = true;

        let count = self.i_number;
        if count == 0 {
            self.i_is_visible = false;
            return false;
        }

        let mut all_left = true;
        let mut all_right = true;
        let mut all_upper = true;
        let mut all_lower = true;

        for i in 0..count {
            if self.scr_p[i].x >= settings.x_left as f32 { all_left = false; }
            if self.scr_p[i].x <= settings.x_right as f32 { all_right = false; }
            if self.scr_p[i].y >= settings.y_upper as f32 { all_upper = false; }
            if self.scr_p[i].y <= settings.y_lower as f32 { all_lower = false; }
        }

        if all_left || all_right || all_upper || all_lower {
            self.i_is_visible = false;
            return false;
        }
        true
    }
}

use crate::collections::GList;
/// Translated from GPolyGroup in enggp.h
pub struct GPolyGroup {
    pub name: String,
    pub attributes: String,
    pub polygons: GList<GPolygon>,
}

impl GPolyGroup {
    pub fn new(name: &str, attributes: &str) -> Self {
        Self {
            name: name.to_string(),
            attributes: attributes.to_string(),
            polygons: GList::new(),
        }
    }
}

/// Represents a polygon in 3D space.
/// Translated from GPolygon in enggp.h
#[derive(Debug, Clone)]
pub struct GPolygon {
    pub i_triangle: bool,
    pub obj_p1: GVect,
    pub obj_p2: GVect,
    pub obj_p3: GVect,
    pub obj_p4: Option<GVect>,
    pub ov12: GVect,
    pub ov23: GVect,
    pub ov34: GVect,
    pub ov41: GVect,
    pub nov12: GVect,
    pub nov23: GVect,
    pub nov34: GVect,
    pub nov41: GVect,
    pub obj_nn: GVect,
    pub obj_d: GCoord,
    pub id: i32,
    pub i_fill_color: i32,
    pub i_transparency: i32,
    pub i_type: i32,
    pub i_priority: i32,
    pub x_org: [GTCoord; 4],
    pub y_org: [GTCoord; 4],
    // Other members like lighting, texture, etc. would be here
}

impl GPolygon {
    /// Reads a polygon from a file.
    /// Translated from GPolygon::Read in Enggp.cpp
    pub fn read<R: std::io::BufRead>(reader: &mut R) -> Result<Option<(Self, usize)>, std::io::Error> {
        let mut line = String::new();
        
        // 1. Read Header
        let bytes_read = reader.read_line(&mut line)?;
        if bytes_read == 0 {
            return Ok(None);
        }
        let header = line.trim();
        println!("Reading header: '{}'", header);
        if header.is_empty() {
            return Self::read(reader);
        }
        let parts: Vec<&str> = header.split_whitespace().collect();
        if parts.is_empty() {
            return Ok(None);
        }

        let first_token = parts[0];
        if first_token.parse::<i32>().is_err() {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Not a polygon header: {}", header)));
        }
        
        // Handle different versions (Version 1 vs Version 2)
        // Version 2: "id color type prio"
        // Version 1: "color type prio"
        let (id, fill_color, poly_type, priority) = if parts.len() >= 4 {
            (
                parts[0].parse().unwrap_or(0),
                parts[1].parse().unwrap_or(0),
                parts[2].parse().unwrap_or(0),
                parts[3].parse().unwrap_or(0),
            )
        } else if parts.len() >= 3 {
            (
                0,
                parts[0].parse().unwrap_or(0),
                parts[1].parse().unwrap_or(0),
                parts[2].parse().unwrap_or(0),
            )
        } else if parts.len() >= 2 {
            (
                parts[0].parse().unwrap_or(0),
                parts[1].parse().unwrap_or(0),
                0,
                0,
            )
        } else if parts.len() == 1 {
            (
                0,
                parts[0].parse().unwrap_or(0),
                0,
                0,
            )
        } else {
            return Ok(None);
        };

        let mut vertices = Vec::new();
        for _ in 0..4 {
            line.clear();
            reader.read_line(&mut line)?;
            let v_parts: Vec<&str> = line.trim().split_whitespace().collect();
            if v_parts.len() < 5 {
                return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "Malformed vertex line"));
            }
            vertices.push((
                v_parts[0].parse::<f32>().unwrap_or(0.0),
                v_parts[1].parse::<f32>().unwrap_or(0.0),
                v_parts[2].parse::<f32>().unwrap_or(0.0),
                v_parts[3].parse::<f32>().unwrap_or(0.0),
                v_parts[4].parse::<f32>().unwrap_or(0.0),
            ));
        }

        let mut poly = GPolygon {
            i_triangle: false,
            obj_p1: GVect::new(vertices[0].0, vertices[0].1, vertices[0].2),
            obj_p2: GVect::new(vertices[1].0, vertices[1].1, vertices[1].2),
            obj_p3: GVect::new(vertices[2].0, vertices[2].1, vertices[2].2),
            obj_p4: Some(GVect::new(vertices[3].0, vertices[3].1, vertices[3].2)),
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
            id,
            i_fill_color: fill_color,
            i_transparency: 255,
            i_type: poly_type,
            i_priority: priority,
            x_org: [
                vertices[0].3, vertices[1].3, vertices[2].3, vertices[3].3,
            ],
            y_org: [
                vertices[0].4, vertices[1].4, vertices[2].4, vertices[3].4,
            ],
        };

        poly.init().map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("Init failed: {}", e)))?;

        Ok(Some((poly, 0))) // Return polygon and bytes read (simplified)
    }

    /// Initializes the polygon's metric data (normals, edge vectors).
    /// Translated from GPolygon::Init in Enggp.cpp
    pub fn init(&mut self) -> Result<(), i32> {
        if self.obj_p2.is_equal(&self.obj_p3) {
            self.i_triangle = true;
        } else {
            self.i_triangle = false;
        }

        self.ov12 = self.obj_p2 - self.obj_p1;
        self.ov23 = self.obj_p3 - self.obj_p2;
        self.ov34 = self.obj_p4.unwrap_or(self.obj_p3) - self.obj_p3;
        self.ov41 = self.obj_p1 - self.obj_p4.unwrap_or(self.obj_p3);

        let v12 = self.obj_p2 - self.obj_p1;
        let v14 = self.obj_p4.unwrap_or(self.obj_p3) - self.obj_p1;

        let nx = v12.y * v14.z - v12.z * v14.y;
        let ny = -v12.x * v14.z + v12.z * v14.x;
        let nz = v12.x * v14.y - v12.y * v14.x;

        let len = (nx*nx + ny*ny + nz*nz).sqrt();
        if len == 0.0 {
            return Err(2);
        }

        self.obj_nn = GVect::new(
            (nx * 16.0) / len,
            (ny * 16.0) / len,
            (nz * 16.0) / len,
        );

        self.obj_d = self.obj_nn.inner(&self.obj_p1);

        self.nov12 = self.ov12.cross(&self.obj_nn).norm(16.0);
        self.nov23 = self.ov23.cross(&self.obj_nn).norm(16.0);
        self.nov34 = self.ov34.cross(&self.obj_nn).norm(16.0);
        self.nov41 = self.ov41.cross(&self.obj_nn).norm(16.0);

        Ok(())
    }

    /// Projects the polygon into screen space (before central projection).
    /// Translated from GPolygon::Project in Enggp.cpp
    pub fn project(&self, projected: &mut GProjectedPolygon, viewer: &crate::world::Viewer, settings: &crate::world::RenderSettings) -> bool {
        let mut points = [self.obj_p1, self.obj_p2, self.obj_p3, self.obj_p4.unwrap_or(self.obj_p3)];
        if self.i_triangle {
            points[3] = points[2];
        }

        let mut visible = true;
        for i in 0..4 {
            // 1. Translate relative to viewer
            let rel_pos = points[i] - viewer.pos;

            // 2. Rotate to viewer's local space
            let screen_pos = GVect::new(
                rel_pos.inner(&viewer.orientation[2]), // Right
                rel_pos.inner(&viewer.orientation[1]), // Up
                rel_pos.inner(&viewer.orientation[0]), // Forward
            );

            projected.scr_p[i] = screen_pos;
            projected.ai_u_mapping[i] = self.x_org[i];
            projected.ai_v_mapping[i] = self.y_org[i];

            // Check render range
            if screen_pos.x.abs() >= settings.render_range_lin ||
               screen_pos.y.abs() >= settings.render_range_lin ||
               screen_pos.z.abs() >= settings.render_range_lin {
                println!("Culled by render range: screen_pos = {:?}, limit = {}", screen_pos, settings.render_range_lin);
                visible = false;
            }
        }

        // Calculate screen space normal
        let v12 = projected.scr_p[1] - projected.scr_p[0];
        let v14 = projected.scr_p[3] - projected.scr_p[0];
        projected.scr_n = GVect::new(
            v12.y * v14.z - v12.z * v14.y,
            -v12.x * v14.z + v12.z * v14.x,
            v12.x * v14.y - v12.y * v14.x,
        );

        projected.i_is_visible = visible;
        projected.i_number = if self.i_triangle { 3 } else { 4 };
        if self.i_triangle {
            projected.ai_u_mapping[3] = self.x_org[2];
            projected.ai_v_mapping[3] = self.y_org[2];
        }
        projected.p_gp = Some(self.clone()); // In a real system, this would be a reference

        visible
    }

    /// Compare relative orientation of 2 polygons.
    /// Translated from GPolygon::CompareOrientation in Enggp.cpp
    pub fn compare_orientation(&self, other: &GPolygon) -> i32 {
        let mut i_anti_par = 0;
        if self.obj_nn.inner(&other.obj_nn) < 0.0 {
            i_anti_par = 1;
        }

        let mut distances = [0.0f32; 4];
        distances[0] = self.obj_nn.inner(&other.obj_p1) - self.obj_d;
        distances[1] = self.obj_nn.inner(&other.obj_p2) - self.obj_d;
        distances[2] = self.obj_nn.inner(&other.obj_p3) - self.obj_d;
        distances[3] = self.obj_nn.inner(&other.obj_p4.unwrap_or(other.obj_p3)) - self.obj_d;

        let mut all_pos = true;
        let mut all_neg = true;
        let mut any_nonzero = false;

        for &d in &distances {
            if d > 0.001 { all_neg = false; any_nonzero = true; }
            else if d < -0.001 { all_pos = false; any_nonzero = true; }
            else {
                // close to zero, doesn't affect all_pos/all_neg
            }
        }

        if !any_nonzero {
            return i_anti_par;
        }
        if all_pos {
            return 1;
        }
        if all_neg {
            return -1;
        }
        0
    }

    /// Checks intersection between a ray and the polygon.
    /// Translated from GPolygon::CheckIntersection in enggp.cpp
    pub fn check_intersection(
        &self,
        p_ray: &GVect,
        p_ray_begin: &GVect,
        thresh: GCoord,
    ) -> Option<(GCoord, GVect)> {
        let rn = self.obj_nn.inner(p_ray);
        if rn == 0.0 {
            return None;
        }

        let t = (self.obj_d - self.obj_nn.inner(p_ray_begin)) / rn;

        if t < 0.0 || t > 1.0 {
            return None;
        }

        let intersection_point = GVect::new(
            p_ray_begin.x + t * p_ray.x,
            p_ray_begin.y + t * p_ray.y,
            p_ray_begin.z + t * p_ray.z,
        );

        // Check if intersection_point is inside polygon boundaries
        let p = intersection_point;
        let mut inner = [0.0f32; 4];
        
        // Use the edge normals (nov) and the vectors from vertex to point
        inner[0] = (p - self.obj_p1).inner(&self.nov12);
        inner[1] = (p - self.obj_p2).inner(&self.nov23);
        inner[2] = (p - self.obj_p3).inner(&self.nov34);
        inner[3] = (p - self.obj_p4.unwrap_or(self.obj_p3)).inner(&self.nov41);

        if (inner[0] >= -thresh && inner[1] >= -thresh && inner[2] >= -thresh && inner[3] >= -thresh) ||
           (inner[0] <= thresh && inner[1] <= thresh && inner[2] <= thresh && inner[3] <= thresh) {
            Some((t, intersection_point))
        } else {
            None
        }
    }
}
