use eng32rust::render::HeadlessRenderer;
use eng32rust::render_pipeline::RenderPipeline;
use eng32rust::polygon::{GPolygon, GProjectedPolygon};
use eng32rust::primitives::GVect;
use eng32rust::world::{GPolyList, GLightList, GLight, Viewer, RenderSettings};
use pollster::block_on;

#[test]
fn test_gpl_render_and_light_animation() {
    block_on(async {
        let width = 512;
        let height = 512;
        let renderer = HeadlessRenderer::new(width, height).await;
        let pipeline = RenderPipeline::new(&renderer.device, renderer.texture.format());

        // 1. Setup GPolyList and add polygons
        let mut gpl = GPolyList::new();
        let mut l_list = GLightList::new();
        l_list.lights.push(GLight::new());

        // Animate lights using newly ported GLightList::animate
        l_list.animate();
        assert_eq!(l_list.lights[0].counter, 1);

        let mut p1 = GPolygon {
            i_triangle: false,
            obj_p1: GVect::new(-50.0, -50.0, 100.0),
            obj_p2: GVect::new(50.0, -50.0, 100.0),
            obj_p3: GVect::new(50.0, 50.0, 100.0),
            obj_p4: Some(GVect::new(-50.0, 50.0, 100.0)),
            ov12: GVect::zero(),
            ov23: GVect::zero(),
            ov34: GVect::zero(),
            ov41: GVect::zero(),
            nov12: GVect::zero(),
            nov23: GVect::zero(),
            nov34: GVect::zero(),
            nov41: GVect::zero(),
            obj_nn: GVect::new(0.0, 0.0, 1.0),
            obj_d: 100.0,
            id: 1,
            i_fill_color: 255,
            i_transparency: 255,
            i_type: 0,
            i_priority: 0,
            x_org: [0.0; 4],
            y_org: [0.0; 4],
        };
        let _ = p1.init();

        let mut p2 = GPolygon {
            i_triangle: false,
            obj_p1: GVect::new(-30.0, -30.0, 50.0),
            obj_p2: GVect::new(30.0, -30.0, 50.0),
            obj_p3: GVect::new(30.0, 30.0, 50.0),
            obj_p4: Some(GVect::new(-30.0, 30.0, 50.0)),
            ov12: GVect::zero(),
            ov23: GVect::zero(),
            ov34: GVect::zero(),
            ov41: GVect::zero(),
            nov12: GVect::zero(),
            nov23: GVect::zero(),
            nov34: GVect::zero(),
            nov41: GVect::zero(),
            obj_nn: GVect::new(0.0, 0.0, 1.0),
            obj_d: 50.0,
            id: 2,
            i_fill_color: 255,
            i_transparency: 255,
            i_type: 0,
            i_priority: 0,
            x_org: [0.0; 4],
            y_org: [0.0; 4],
        };
        let _ = p2.init();

        gpl.polygons.push(p1);
        gpl.polygons.push(p2);

        // 2. Record bounding box using newly ported GPolyList::record_min_max_values
        gpl.record_min_max_values();
        assert!(gpl.l_bound_x_max > 0.0);

        // 3. Check visibility using newly ported GPolyList::shall_render
        let viewer = Viewer::new();
        let settings = RenderSettings::default();
        let visible = gpl.shall_render(&viewer, &settings, 10);
        assert!(visible);

        // 4. Project polygons and render to GPU
        let mut projected_polys = Vec::new();
        for _ in &gpl.polygons {
            let proj = GProjectedPolygon {
                i_number: 4,
                scr_p: [
                    GVect::new(200.0, 200.0, 0.5),
                    GVect::new(312.0, 200.0, 0.5),
                    GVect::new(312.0, 312.0, 0.5),
                    GVect::new(200.0, 312.0, 0.5),
                    GVect::new(200.0, 200.0, 0.5),
                ],
                ai_u_mapping: [0.0; 5],
                ai_v_mapping: [0.0; 5],
                ai_r: [0.2; 5],
                ai_g: [0.8; 5],
                ai_b: [0.4; 5],
                a: 1.0,
                scr_n: GVect::zero(),
                i_is_visible: true,
                i_bias: 0,
                p_gp: None,
            };
            projected_polys.push(proj);
        }

        pipeline.render(
            &renderer.device,
            &renderer.queue,
            &renderer.view,
            &renderer.depth_view,
            width,
            height,
            &settings,
            &projected_polys,
        );

        let output_path = "gpl_render_test_output.png";
        renderer.save_png(output_path);
        assert!(std::path::Path::new(output_path).exists());
    });
}
