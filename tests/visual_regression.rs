use eng32rust::render::HeadlessRenderer;
use eng32rust::render_pipeline::RenderPipeline;
use eng32rust::polygon::GProjectedPolygon;
use eng32rust::primitives::GVect;
use eng32rust::world::RenderSettings;
use pollster::block_on;

async fn render_scene(name: &str, polygons: Vec<GProjectedPolygon>) {
    let width = 512;
    let height = 512;
    let renderer = HeadlessRenderer::new(width, height).await;
    let pipeline = RenderPipeline::new(&renderer.device, renderer.texture.format());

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

    renderer.save_png(&format!("{}.png", name));
}

#[test]
fn test_complex_scene() {
    block_on(async {
        // Scenario 1: Perspective Trapezoid (The "Floor") - Green
        let floor = GProjectedPolygon {
            i_number: 4,
            scr_p: [
                GVect::new(100.0, 300.0, 0.0),
                GVect::new(412.0, 300.0, 0.0),
                GVect::new(512.0, 512.0, 0.0),
                GVect::new(0.0, 512.0, 0.0),
                GVect::new(0.0, 0.0, 0.0),
            ],
            ai_u_mapping: [0.0; 5], ai_v_mapping: [0.0; 5],
            ai_r: [0.0; 5], ai_g: [1.0; 5], ai_b: [0.0; 5],
            a: 1.0, scr_n: GVect::zero(), i_is_visible: true, i_bias: 0, p_gp: None,
        };

        // Scenario 2: Overlapping Polygon (The "Wall") - Red
        let wall = GProjectedPolygon {
            i_number: 4,
            scr_p: [
                GVect::new(200.0, 100.0, 0.0),
                GVect::new(312.0, 100.0, 0.0),
                GVect::new(312.0, 300.0, 0.0),
                GVect::new(200.0, 300.0, 0.0),
                GVect::new(0.0, 0.0, 0.0),
            ],
            ai_u_mapping: [0.0; 5], ai_v_mapping: [0.0; 5],
            ai_r: [1.0; 5], ai_g: [0.0; 5], ai_b: [0.0; 5],
            a: 1.0, scr_n: GVect::zero(), i_is_visible: true, i_bias: 0, p_gp: None,
        };

        render_scene("complex_scene", vec![floor, wall]).await;
    });
}
