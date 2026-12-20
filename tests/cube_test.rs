use eng32rust::render::HeadlessRenderer;
use eng32rust::render_pipeline::RenderPipeline;
use eng32rust::polygon::GProjectedPolygon;
use eng32rust::primitives::GVect;
use eng32rust::world::{Viewer, RenderSettings};
use pollster::block_on;

fn create_cube_poly(p1: GVect, p2: GVect, p3: GVect, p4: GVect, id: i32) -> eng32rust::polygon::GPolygon {
    let mut poly = eng32rust::polygon::GPolygon {
        i_triangle: false,
        obj_p1: p1,
        obj_p2: p2,
        obj_p3: p3,
        obj_p4: Some(p4),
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
        i_fill_color: 0,
        i_transparency: 0,
        i_type: 0,
        i_priority: 0,
        x_org: [0.0; 4],
        y_org: [0.0; 4],
    };
    poly.init().expect("Poly init failed");
    poly
}

#[test]
fn test_cube_final_visual() {
    block_on(async {
        let width = 640;
        let height = 480;
        let renderer = HeadlessRenderer::new(width, height).await;
        let pipeline = RenderPipeline::new(&renderer.device, renderer.texture.format());

        let mut settings = RenderSettings::default();
        settings.flucht_punkt1 = 100.0; 
        settings.x_left = 0;
        settings.x_right = width as i32;
        settings.y_upper = 0;
        settings.y_lower = height as i32;
        settings.x_displ_width2 = (width / 2) as f32;
        settings.y_displ_height2 = (height / 2) as f32;
        // These must match the intended screen aspect ratio
        settings.x_displ_fact = 640.0;
        settings.y_displ_fact = 480.0;

        // Cube centered at (0,0,0) with size 200
        let s = 100.0;
        let polygons = vec![
            create_cube_poly(GVect::new(-s, -s, s), GVect::new(s, -s, s), GVect::new(s, s, s), GVect::new(-s, s, s), 0), // Front
            create_cube_poly(GVect::new(-s, -s, -s), GVect::new(-s, s, -s), GVect::new(s, s, -s), GVect::new(s, -s, -s), 1), // Back
            create_cube_poly(GVect::new(-s, -s, -s), GVect::new(-s, -s, s), GVect::new(-s, s, s), GVect::new(-s, s, -s), 2), // Left
            create_cube_poly(GVect::new(s, -s, -s), GVect::new(s, s, -s), GVect::new(s, s, s), GVect::new(s, -s, s), 3), // Right
            create_cube_poly(GVect::new(-s, s, -s), GVect::new(-s, s, s), GVect::new(s, s, s), GVect::new(s, s, -s), 4), // Top
            create_cube_poly(GVect::new(-s, -s, -s), GVect::new(s, -s, -s), GVect::new(s, -s, s), GVect::new(-s, -s, s), 5), // Bottom
        ];

        let mut viewer = Viewer::new();
        // Positioned at an angle to see 3 faces
        viewer.pos = GVect::new(200.0, 200.0, 500.0);
        // Look at origin
        viewer.set_orientation(GVect::new(-200.0, -200.0, -500.0), GVect::new(0.0, 1.0, 0.0));

        let colors = [
            [1.0, 0.0, 0.0], // Red
            [0.0, 1.0, 0.0], // Green
            [0.0, 0.0, 1.0], // Blue
            [1.0, 1.0, 0.0], // Yellow
            [0.0, 1.0, 1.0], // Cyan
            [1.0, 0.0, 1.0], // Magenta
        ];

        let mut projected_polys = Vec::new();
        for (i, poly) in polygons.iter().enumerate() {
            let mut projected = GProjectedPolygon {
                i_number: 0,
                scr_p: [GVect::zero(); 5],
                ai_u_mapping: [0.0; 5],
                ai_v_mapping: [0.0; 5],
                ai_r: [colors[i][0]; 5],
                ai_g: [colors[i][1]; 5],
                ai_b: [colors[i][2]; 5],
                a: 1.0,
                scr_n: GVect::zero(),
                i_is_visible: true, 
                i_bias: 0,
                p_gp: None,
            };
            
            poly.project(&mut projected, &viewer, &settings);
            projected.central_project(&settings);
            
            let dist = (poly.obj_p1 - viewer.pos).as_f32_len();
            projected_polys.push((dist, projected));
        }

        projected_polys.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        let sorted_polys: Vec<GProjectedPolygon> = projected_polys.into_iter().map(|(_, p)| p).collect();

        pipeline.render(
            &renderer.device,
            &renderer.queue,
            &renderer.view,
            &renderer.depth_view,
            width,
            height,
            &settings,
            &sorted_polys,
        );

        renderer.save_png("cube_test.png");
        assert!(std::path::Path::new("cube_test.png").exists());
    });
}
