//! GPU Render Pipeline for the Eng32 engine.
//! This handles the conversion of `GProjectedPolygon` data into GPU commands.

use wgpu::*;
use bytemuck::{Pod, Zeroable};
use crate::polygon::GProjectedPolygon;

/// Vertex structure for the GPU.
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [f32; 4],
    pub uv: [f32; 2],
}

pub struct RenderPipeline {
    pub pipeline: wgpu::RenderPipeline,
    pub wireframe_pipeline: wgpu::RenderPipeline,
    pub bind_group_layout: BindGroupLayout,
    pub default_bind_group: BindGroup,
}

impl RenderPipeline {
    pub fn new(device: &Device, format: TextureFormat) -> Self {
        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Basic Polygon Shader"),
            source: ShaderSource::Wgsl(include_str!("shaders/polygon.wgsl").into()),
        });

        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("Texture Bind Group Layout"),
            entries: &[
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        // Create a default 1x1 white texture
        let texture_size = Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        };
        let white_texture = device.create_texture(&TextureDescriptor {
            label: Some("Default White Texture"),
            size: texture_size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: Some(TextureViewDimension::D2),
        });
        device.create_command_encoder(&CommandEncoderDescriptor::default()); // queue write
        let white_view = white_texture.create_view(&TextureViewDescriptor::default());
        let sampler = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            address_mode_w: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });

        let default_bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Default White Bind Group"),
            layout: &bind_group_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&white_view),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&sampler),
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Polygon Pipeline Layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Polygon Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4, 2 => Float32x2],
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(ColorTargetState {
                    format,
                    blend: Some(BlendState::REPLACE),
                    write_mask: ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Less),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let wireframe_pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Wireframe Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4, 2 => Float32x2],
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(ColorTargetState {
                    format,
                    blend: Some(BlendState::REPLACE),
                    write_mask: ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: PrimitiveState {
                topology: PrimitiveTopology::LineList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::LessEqual),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        Self { pipeline, wireframe_pipeline, bind_group_layout, default_bind_group }
    }

    pub fn render<'a>(
        &'a self,
        device: &Device,
        queue: &Queue,
        view: &TextureView,
        depth_view: &TextureView,
        _width: u32,
        _height: u32,
        settings: &crate::world::RenderSettings,
        polygons: &[GProjectedPolygon],
    ) {
        let mut vertices = Vec::new();

        for poly in polygons {
            if !poly.i_is_visible { continue; }
            
            let p0 = poly.scr_p[0];
            for i in 1..poly.i_number - 1 {
                let p1 = poly.scr_p[i];
                let p2 = poly.scr_p[i+1];
                
                let to_ndc = |v: crate::primitives::GVect| -> [f32; 3] {
                    [
                        ((v.x - settings.x_left as f32) / (settings.x_right - settings.x_left) as f32) * 2.0 - 1.0,
                        1.0 - ((v.y - settings.y_upper as f32) / (settings.y_lower - settings.y_upper) as f32) * 2.0,
                        (v.z / settings.render_range_lin).clamp(0.0, 1.0),
                    ]
                };

                let ndc = to_ndc(p0);
                // println!("color: [{}, {}, {}]", poly.ai_r[0], poly.ai_g[0], poly.ai_b[0]);
                vertices.push(Vertex { position: ndc, color: [poly.ai_r[0], poly.ai_g[0], poly.ai_b[0], 1.0], uv: [0.0, 0.0] });
                vertices.push(Vertex { position: to_ndc(p1), color: [poly.ai_r[0], poly.ai_g[0], poly.ai_b[0], 1.0], uv: [0.0, 0.0] });
                vertices.push(Vertex { position: to_ndc(p2), color: [poly.ai_r[0], poly.ai_g[0], poly.ai_b[0], 1.0], uv: [0.0, 0.0] });
            }
        }

        if vertices.is_empty() {
            return;
        }

        let vertex_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("Vertex Buffer"),
            size: (vertices.len() * std::mem::size_of::<Vertex>()) as BufferAddress,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        queue.write_buffer(&vertex_buffer, 0, bytemuck::cast_slice(&vertices));

        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
        {
            let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Polygon Render Pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }),
                        store: StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.0),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            render_pass.set_pipeline(&self.pipeline);
            render_pass.set_bind_group(0, &self.default_bind_group, &[]);
            render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
            render_pass.draw(0..vertices.len() as u32, 0..1);
        }
        queue.submit(Some(encoder.finish()));
    }

    pub fn render_textured<'a>(
        &'a self,
        device: &Device,
        queue: &Queue,
        view: &TextureView,
        depth_view: &TextureView,
        _width: u32,
        _height: u32,
        settings: &crate::world::RenderSettings,
        polygons: &[GProjectedPolygon],
        texture_bind_groups: &std::collections::HashMap<i32, BindGroup>,
    ) {
        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
        {
            let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Textured Polygon Render Pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }),
                        store: StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.0),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            render_pass.set_pipeline(&self.pipeline);

            let to_ndc = |v: crate::primitives::GVect| -> [f32; 3] {
                [
                    ((v.x - settings.x_left as f32) / (settings.x_right - settings.x_left) as f32) * 2.0 - 1.0,
                    1.0 - ((v.y - settings.y_upper as f32) / (settings.y_lower - settings.y_upper) as f32) * 2.0,
                    (v.z / settings.render_range_lin).clamp(0.0, 1.0),
                ]
            };

            for poly in polygons {
                if !poly.i_is_visible { continue; }

                let gp = poly.p_gp.as_ref();
                let tex_id = gp.map(|g| g.i_fill_color).unwrap_or(250);
                let bind_group = texture_bind_groups.get(&tex_id).unwrap_or(&self.default_bind_group);
                render_pass.set_bind_group(0, bind_group, &[]);

                let mut poly_verts = Vec::new();
                let p0 = poly.scr_p[0];
                for i in 1..poly.i_number - 1 {
                    let p1 = poly.scr_p[i];
                    let p2 = poly.scr_p[i+1];

                    let get_uv = |idx: usize, _pt: crate::primitives::GVect| -> [f32; 2] {
                        let u = poly.ai_u_mapping[idx];
                        let v = poly.ai_v_mapping[idx];
                        [u / 256.0, v / 256.0]
                    };

                    let get_color = |idx: usize| -> [f32; 4] {
                        [poly.ai_r[idx], poly.ai_g[idx], poly.ai_b[idx], 1.0]
                    };

                    poly_verts.push(Vertex {
                        position: to_ndc(p0),
                        color: get_color(0),
                        uv: get_uv(0, p0),
                    });
                    poly_verts.push(Vertex {
                        position: to_ndc(p1),
                        color: get_color(i),
                        uv: get_uv(i, p1),
                    });
                    poly_verts.push(Vertex {
                        position: to_ndc(p2),
                        color: get_color(i+1),
                        uv: get_uv(i+1, p2),
                    });
                }

                if !poly_verts.is_empty() {
                    let vb = device.create_buffer(&BufferDescriptor {
                        label: Some("Poly Vertex Buffer"),
                        size: (poly_verts.len() * std::mem::size_of::<Vertex>()) as BufferAddress,
                        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    });
                    queue.write_buffer(&vb, 0, bytemuck::cast_slice(&poly_verts));
                    render_pass.set_vertex_buffer(0, vb.slice(..));
                    render_pass.draw(0..poly_verts.len() as u32, 0..1);
                }
            }
        }
        queue.submit(Some(encoder.finish()));
    }

    pub fn render_wireframe<'a>(
        &'a self,
        device: &Device,
        queue: &Queue,
        view: &TextureView,
        depth_view: &TextureView,
        _width: u32,
        _height: u32,
        settings: &crate::world::RenderSettings,
        polygons: &[GProjectedPolygon],
    ) {
        let mut vertices = Vec::new();

        for poly in polygons {
            if !poly.i_is_visible { continue; }
            let count = poly.i_number as usize;
            if count < 3 { continue; }

            let to_ndc = |v: crate::primitives::GVect| -> [f32; 3] {
                [
                    ((v.x - settings.x_left as f32) / (settings.x_right - settings.x_left) as f32) * 2.0 - 1.0,
                    1.0 - ((v.y - settings.y_upper as f32) / (settings.y_lower - settings.y_upper) as f32) * 2.0,
                    (v.z / settings.render_range_lin).clamp(0.0, 1.0),
                ]
            };

            let wire_color = [1.0, 1.0, 0.0, 1.0]; // Yellow wireframe

            for i in 0..count {
                let p1 = poly.scr_p[i];
                let p2 = poly.scr_p[(i + 1) % count];
                vertices.push(Vertex { position: to_ndc(p1), color: wire_color, uv: [0.0, 0.0] });
                vertices.push(Vertex { position: to_ndc(p2), color: wire_color, uv: [0.0, 0.0] });
            }
        }

        if vertices.is_empty() {
            return;
        }

        let vertex_buffer = device.create_buffer(&BufferDescriptor {
            label: Some("Wireframe Vertex Buffer"),
            size: (vertices.len() * std::mem::size_of::<Vertex>()) as BufferAddress,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        queue.write_buffer(&vertex_buffer, 0, bytemuck::cast_slice(&vertices));

        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
        {
            let mut render_pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Wireframe Render Pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color { r: 0.1, g: 0.1, b: 0.1, a: 1.0 }),
                        store: StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.0),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            render_pass.set_pipeline(&self.wireframe_pipeline);
            render_pass.set_bind_group(0, &self.default_bind_group, &[]);
            render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
            render_pass.draw(0..vertices.len() as u32, 0..1);
        }
        queue.submit(Some(encoder.finish()));
    }
}
