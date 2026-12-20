use eng32rust::render::HeadlessRenderer;
use eng32rust::render_pipeline::RenderPipeline;
use eng32rust::polygon::GProjectedPolygon;
use eng32rust::primitives::GVect;
use eng32rust::world::RenderSettings;
use pollster::block_on;

#[test]
fn test_basic_render_to_png() {
    block_on(async {
        let width = 512;
        let height = 512;
        let renderer = HeadlessRenderer::new(width, height).await;
        let pipeline = RenderPipeline::new(&renderer.device, renderer.texture.format());

        // Create a simple red square in the center
        let mut poly = GProjectedPolygon {
            i_number: 4,
            scr_p: [
                GVect::new(156.0, 156.0, 0.5),
                GVect::new(356.0, 156.0, 0.5),
                GVect::new(356.0, 356.0, 0.5),
                GVect::new(156.0, 356.0, 0.5),
                GVect::new(156.0, 156.0, 0.5),
            ],
            ai_u_mapping: [0.0; 5],
            ai_v_mapping: [0.0; 5],
            ai_r: [1.0; 5],
            ai_g: [0.0; 5],
            ai_b: [0.0; 5],
            a: 1.0,
            scr_n: GVect::zero(),
            i_is_visible: true,
            i_bias: 0,
            p_gp: None,
        };

        let polygons = vec![poly];
        pipeline.render(
            &renderer.device,
            &renderer.queue,
            &renderer.view,
            &renderer.depth_view,
            width,
            height,
            &RenderSettings::default(),
            &polygons,
        );

        renderer.save_png("rendering_test_output.png");
        
        // Check if file exists
        assert!(std::path::Path::new("rendering_test_output.png").exists());
    });
}
