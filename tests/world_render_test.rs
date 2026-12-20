use eng32rust::render::HeadlessRenderer;
use eng32rust::render_pipeline::RenderPipeline;
use eng32rust::polygon::GProjectedPolygon;
use eng32rust::primitives::GVect;
use eng32rust::world::{Viewer, RenderSettings, GWorld};
use pollster::block_on;

#[test]
fn test_render_real_world() {
    block_on(async {
        let width = 640;
        let height = 480;
        let renderer = HeadlessRenderer::new(width, height).await;
        let pipeline = RenderPipeline::new(&renderer.device, renderer.texture.format());

        let mut world = GWorld::new("Union", "/home/harry/agent/eng32/SPACE/WORLDS/Union.gpt");
        if let Err(e) = world.load("/home/harry/agent/eng32/SPACE/WORLDS/Union.gpt") {
            panic!("Failed to load world: {}", e);
        }

        // Build a simple BSP tree from the polygons
        let mut polygons = world.polygons.clone();
        let bsp_root = eng32rust::bsp::GBSPNode::build(&mut polygons).expect("Failed to build BSP tree");

        let mut settings = RenderSettings::default();
        settings.x_left = 0;
        settings.x_right = width as i32;
        settings.y_upper = 0;
        settings.y_lower = height as i32;
        settings.x_displ_width2 = (width / 2) as f32;
        settings.y_displ_height2 = (height / 2) as f32;
        settings.render_range_lin = 100000.0;

        let mut viewer = Viewer::new();
        if let Some(first_poly) = world.polygons.first() {
            viewer.pos = first_poly.obj_p1;
        } else {
            viewer.pos = GVect::new(0.0, 0.0, 100.0);
        }
        // Look at origin (0,0,0) -> Forward is (0,0,-1)
        viewer.set_orientation(GVect::new(0.0, 0.0, -1.0), GVect::new(0.0, 1.0, 0.0));

        let mut render_buffer = Vec::new();
        bsp_root.paint(&world.polygons, &viewer, &settings, &mut render_buffer);

        // Sort for the GPU (although BSP paint already does a reasonable order)
        // but the pipeline uses a simple sort for Z-buffer testing
        let mut dist_polys = Vec::new();
        for poly in render_buffer {
            let dist = (poly.scr_p[0] - viewer.pos).as_f32_len();
            dist_polys.push((dist, poly));
        }
        dist_polys.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        let sorted_polys: Vec<eng32rust::polygon::GProjectedPolygon> = dist_polys.into_iter().map(|(_, p)| p).collect();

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

        renderer.save_png("world_render_test.png");
        assert!(std::path::Path::new("world_render_test.png").exists());
    });
}
