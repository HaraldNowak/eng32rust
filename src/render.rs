//! Rendering layer for the Eng32 engine translation.
//! This implements the `engine-render` boundary using `wgpu`.

use wgpu::*;
use image::RgbaImage;
use std::path::Path;

/// A headless renderer that renders frames to an offscreen texture and can save them as PNGs.
/// This is used for automated visual verification on the Jetson Orin Nano.
pub struct HeadlessRenderer {
    pub device: Device,
    pub queue: Queue,
    pub texture: Texture,
    pub view: TextureView,
    pub depth_texture: Texture,
    pub depth_view: TextureView,
    pub width: u32,
    pub height: u32,
}

impl HeadlessRenderer {
    /// Initializes the headless renderer using Vulkan (preferred on Jetson).
    pub async fn new(width: u32, height: u32) -> Self {
        let instance = Instance::new(InstanceDescriptor {
            backends: Backends::VULKAN,
            ..InstanceDescriptor::new_without_display_handle()
        });

        let adapter = instance.request_adapter(&RequestAdapterOptions {
            power_preference: PowerPreference::HighPerformance,
            compatible_surface: None, // Headless: no window required
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }).await.expect("Failed to find Vulkan adapter on Jetson");

        let (device, queue) = adapter.request_device(
            &DeviceDescriptor::default(),
        ).await.expect("Failed to create wgpu device");

        let texture = device.create_texture(&TextureDescriptor {
            label: Some("Headless Render Target"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: Some(TextureViewDimension::D2),
        });

        let view = texture.create_view(&TextureViewDescriptor::default());

        let depth_texture = device.create_texture(&TextureDescriptor {
            label: Some("Depth Texture"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Depth32Float,
            usage: TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });

        let depth_view = depth_texture.create_view(&TextureViewDescriptor::default());

        Self { device, queue, texture, view, depth_texture, depth_view, width, height }
    }

    /// Saves the current contents of the render texture to a PNG file.
    pub fn save_png<P: AsRef<Path>>(&self, path: P) {
        let bytes_per_pixel = 4;
        let unpadded_bytes_per_row = self.width * bytes_per_pixel;
        let align = COPY_BYTES_PER_ROW_ALIGNMENT;
        let padded_bytes_per_row = (unpadded_bytes_per_row + align - 1) & !(align - 1);

        let buffer_size = (padded_bytes_per_row * self.height) as BufferAddress;
        let output_buffer = self.device.create_buffer(&BufferDescriptor {
            label: Some("Readback Buffer"),
            size: buffer_size,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self.device.create_command_encoder(&CommandEncoderDescriptor::default());
        encoder.copy_texture_to_buffer(
            TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            TexelCopyBufferInfo {
                buffer: &output_buffer,
                layout: TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_bytes_per_row),
                    rows_per_image: Some(self.height),
                },
            },
            Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(Some(encoder.finish()));

        let buffer_slice = output_buffer.slice(..);
        buffer_slice.map_async(MapMode::Read, |_| {});
        
        self.device.poll(PollType::Wait {
            submission_index: None,
            timeout: None,
        });

        let mapped_data = buffer_slice.get_mapped_range();
        let mut raw_pixels = Vec::with_capacity((unpadded_bytes_per_row * self.height) as usize);
        for chunk in mapped_data.expect("Failed to map range").chunks(padded_bytes_per_row as usize) {
            raw_pixels.extend_from_slice(&chunk[..unpadded_bytes_per_row as usize]);
        }
        output_buffer.unmap();

        image::save_buffer(
            path,
            &raw_pixels,
            self.width,
            self.height,
            image::ColorType::Rgba8,
        )
        .expect("Failed to write PNG output");
    }
}
