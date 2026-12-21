use eng32rust::render::HeadlessRenderer;
use eng32rust::render_pipeline::RenderPipeline;
use eng32rust::primitives::GVect;
use eng32rust::world::{Viewer, RenderSettings, GWorld, GPolyList, GLightList, GLight};
use pollster::block_on;

#[test]
fn test_gpl_and_bsp_world_render() {
    block_on(async {
        let width = 640;
        let height = 480;
        let renderer = HeadlessRenderer::new(width, height).await;
        let pipeline = RenderPipeline::new(&renderer.device, renderer.texture.format());

        // 1. Load world from Union.gpt
        let mut world = GWorld::new("Union", "/home/harry/agent/eng32/SPACE/WORLDS/Union.gpt");
        if let Err(e) = world.load("/home/harry/agent/eng32/SPACE/WORLDS/Union.gpt") {
            panic!("Failed to load world: {}", e);
        }

        // 2. Utilize newly ported GPolyList and GLightList
        let mut gpl = GPolyList {
            polygons: world.polygons.clone(),
            l_bound_x_min: 0.0,
            l_bound_x_max: 0.0,
            l_bound_y_min: 0.0,
            l_bound_y_max: 0.0,
            l_bound_z_min: 0.0,
            l_bound_z_max: 0.0,
        };

        // Record bounding box min/max values
        gpl.record_min_max_values();
        println!("GPolyList Bounding Box: X[{}..{}], Y[{}..{}], Z[{}..{}]",
            gpl.l_bound_x_min, gpl.l_bound_x_max,
            gpl.l_bound_y_min, gpl.l_bound_y_max,
            gpl.l_bound_z_min, gpl.l_bound_z_max
        );

        // Animate light list
        let mut gll = GLightList::new();
        gll.lights.push(GLight::new());
        gll.animate();
        assert_eq!(gll.lights[0].counter, 1);

        // Load textures
        let mut tlist = eng32rust::texture::GTextureList::new();
        tlist.load_from_index("../eng32/SPACE/TEXD3D/TEXTURE.IND").expect("Failed to load TEXTURE.IND");

        let sampler = renderer.device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let mut texture_bind_groups = std::collections::HashMap::new();
        for tex in &tlist.textures {
            let bg = tex.create_gpu_resources(&renderer.device, &renderer.queue, &pipeline.bind_group_layout, &sampler);
            texture_bind_groups.insert(tex.id, bg);
        }

        let mut settings = RenderSettings::default();
        settings.x_left = 0;
        settings.x_right = width as i32;
        settings.y_upper = 0;
        settings.y_lower = height as i32;
        settings.x_displ_width2 = (width / 2) as f32;
        settings.y_displ_height2 = (height / 2) as f32;
        settings.render_range_lin = 1000000.0;

        // Check visibility using GPolyList::shall_render from Room2 viewpoint
        let viewer_pos = GVect::new(6376.0, 15535.0, 1688.0); // Inside Room2
        let forward = GVect::new(-0.38, -0.91, -0.10).norm(1.0);
        let up = GVect::new(0.0, 0.0, 1.0);

        let mut viewer = Viewer::new();
        viewer.pos = viewer_pos;
        viewer.set_orientation(forward, up);

        let should_render = gpl.shall_render(&viewer, &settings, 10);
        assert!(should_render);
        println!("GPolyList shall_render returned true for Room2 viewpoint.");

        // Build BSP tree
        let mut bsp_polys = gpl.polygons.clone();
        let bsp_root = eng32rust::bsp::GBSPNode::build(&mut bsp_polys).expect("Failed to build BSP tree");

        // Paint via BSP tree
        let mut bsp_buffer = Vec::new();
        bsp_root.paint(&gpl.polygons, &viewer, &settings, &mut bsp_buffer);
        println!("BSP painted {} visible polygons from Room2.", bsp_buffer.len());

        // Render to texture
        pipeline.render_textured(
            &renderer.device,
            &renderer.queue,
            &renderer.view,
            &renderer.depth_view,
            width,
            height,
            &settings,
            &bsp_buffer,
            &texture_bind_groups,
        );

        let output_path = "gpl_world_render_output.png";
        renderer.save_png(output_path);
        assert!(std::path::Path::new(output_path).exists());
        println!("Saved rendering output to {}", output_path);
    });
}
