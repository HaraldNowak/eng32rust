use eng32rust::render::HeadlessRenderer;
use eng32rust::render_pipeline::RenderPipeline;
use eng32rust::polygon::GProjectedPolygon;
use eng32rust::primitives::GVect;
use eng32rust::world::{Viewer, RenderSettings, GWorld};
use pollster::block_on;

#[test]
fn test_render_real_world_multi_angle() {
    block_on(async {
        let width = 640;
        let height = 480;
        let renderer = HeadlessRenderer::new(width, height).await;
        let pipeline = RenderPipeline::new(&renderer.device, renderer.texture.format());

        let mut world = GWorld::new("Union", "/home/harry/agent/eng32/SPACE/WORLDS/Union.gpt");
        if let Err(e) = world.load("/home/harry/agent/eng32/SPACE/WORLDS/Union.gpt") {
            panic!("Failed to load world: {}", e);
        }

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

        // Compute world bounding box center
        let mut min_x = f32::MAX; let mut max_x = f32::MIN;
        let mut min_y = f32::MAX; let mut max_y = f32::MIN;
        let mut min_z = f32::MAX; let mut max_z = f32::MIN;

        for p in &world.polygons {
            for pt in &[p.obj_p1, p.obj_p2, p.obj_p3, p.obj_p4.unwrap_or(p.obj_p3)] {
                min_x = min_x.min(pt.x); max_x = max_x.max(pt.x);
                min_y = min_y.min(pt.y); max_y = max_y.max(pt.y);
                min_z = min_z.min(pt.z); max_z = max_z.max(pt.z);
            }
        }
        let center = GVect::new((min_x + max_x) / 2.0, (min_y + max_y) / 2.0, (min_z + max_z) / 2.0);
        println!("World Center: {:?}, Bounds X:{}..{}, Y:{}..{}, Z:{}..{}", center, min_x, max_x, min_y, max_y, min_z, max_z);

        // Build BSP tree
        let mut bsp_polys = world.polygons.clone();
        let bsp_root = eng32rust::bsp::GBSPNode::build(&mut bsp_polys).expect("Failed to build BSP tree");

        // 4 camera positions & orientations: (pos, forward, up, name)
        let viewpoints = vec![
            (
                center + GVect::new(0.0, -14000.0, 0.0), // Top-down overhead like ALL.JPG
                GVect::new(0.0, 1.0, 0.0),
                GVect::new(0.0, 0.0, -1.0),
                "topdown"
            ),
            (
                center + GVect::new(7000.0, -7000.0, -7000.0), // Isometric view
                GVect::new(-0.577, 0.577, 0.577).norm(1.0),
                GVect::new(0.0, -1.0, 0.0),
                "isometric"
            ),
            (
                center + GVect::new(14000.0, 0.0, 0.0), // Side view
                GVect::new(-1.0, 0.0, 0.0),
                GVect::new(0.0, 1.0, 0.0),
                "side"
            ),
            (
                center + GVect::new(0.0, 0.0, -14000.0), // Front view
                GVect::new(0.0, 0.0, 1.0),
                GVect::new(0.0, 1.0, 0.0),
                "front"
            ),
            (
                center + GVect::new(0.0, -200.0, -1000.0), // Interior room view
                GVect::new(0.0, 0.0, 1.0),
                GVect::new(0.0, 1.0, 0.0),
                "interior"
            ),
            (
                center, // Center of world
                GVect::new(0.0, 0.0, 1.0),
                GVect::new(0.0, 1.0, 0.0),
                "interior_center"
            ),
            (
                GVect::new(0.0, 0.0, 5000.0), // Room 1
                GVect::new(0.0, 0.0, 1.0),
                GVect::new(0.0, 1.0, 0.0),
                "interior_room1"
            ),
            (
                GVect::new(5000.0, 0.0, 10000.0), // Room 2
                GVect::new(1.0, 0.0, 0.0),
                GVect::new(0.0, 1.0, 0.0),
                "interior_room2"
            ),
        ];

        for (_i, (pos, forward, up, vname)) in viewpoints.iter().enumerate() {
            let mut viewer = Viewer::new();
            viewer.pos = *pos;
            viewer.set_orientation(*forward, *up);

            // 1. No-BSP Direct Solid Render
            let mut nobsp_buffer = Vec::new();
            for (idx, poly) in world.polygons.iter().enumerate() {
                let r = 0.3 + 0.7 * (((poly.i_fill_color as f32 + idx as f32 * 7.0) % 7.0) / 7.0);
                let g = 0.3 + 0.7 * (((poly.i_fill_color as f32 + idx as f32 * 13.0) % 11.0) / 11.0);
                let b = 0.3 + 0.7 * (((poly.i_fill_color as f32 + idx as f32 * 17.0) % 13.0) / 13.0);

                let mut proj_poly = GProjectedPolygon {
                    i_number: 0,
                    scr_p: [GVect::zero(); 5],
                    ai_u_mapping: [0.0; 5],
                    ai_v_mapping: [0.0; 5],
                    ai_r: [r; 5],
                    ai_g: [g; 5],
                    ai_b: [b; 5],
                    a: 1.0,
                    scr_n: GVect::zero(),
                    i_is_visible: true,
                    i_bias: 0,
                    p_gp: None,
                };
                if poly.project(&mut proj_poly, &viewer, &settings) {
                    proj_poly.central_project(&settings);
                    nobsp_buffer.push(proj_poly);
                }
            }

            let mut dist_polys = Vec::new();
            for poly in nobsp_buffer {
                let dist = (poly.scr_p[0] - viewer.pos).as_f32_len();
                dist_polys.push((dist, poly));
            }
            dist_polys.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
            let nobsp_sorted: Vec<GProjectedPolygon> = dist_polys.into_iter().map(|(_, p)| p).collect();

            println!("Viewpoint {}: No-BSP visible polygons = {}", vname, nobsp_sorted.len());

            pipeline.render_textured(
                &renderer.device,
                &renderer.queue,
                &renderer.view,
                &renderer.depth_view,
                width,
                height,
                &settings,
                &nobsp_sorted,
                &texture_bind_groups,
            );
            let nobsp_filename = format!("union_nobsp_{}.png", vname);
            renderer.save_png(&nobsp_filename);

            // 2. BSP Tree Solid Render
            let mut bsp_buffer = Vec::new();
            bsp_root.paint(&world.polygons, &viewer, &settings, &mut bsp_buffer);
            
            println!("Viewpoint {}: BSP visible polygons = {}", vname, bsp_buffer.len());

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
            let bsp_filename = format!("union_bsp_{}.png", vname);
            renderer.save_png(&bsp_filename);

            // 3. Wireframe Render (No-BSP all projected polygons)
            pipeline.render_wireframe(
                &renderer.device,
                &renderer.queue,
                &renderer.view,
                &renderer.depth_view,
                width,
                height,
                &settings,
                &nobsp_sorted,
            );
            let wire_filename = format!("union_wire_{}.png", vname);
            renderer.save_png(&wire_filename);
        }

        assert!(std::path::Path::new("union_wire_topdown.png").exists());
    });
}
