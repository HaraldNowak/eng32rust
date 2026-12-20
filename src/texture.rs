//! Texture loading and management for the Eng32 engine translation.
//! Translated from Engtext.cpp / engtext.h

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct GTexture {
    pub id: i32,
    pub size: i32,
    pub filename: String,
    pub data: Vec<u8>, // RGBA pixels
    pub width: u32,
    pub height: u32,
}

impl GTexture {
    pub fn create_gpu_resources(&self, device: &wgpu::Device, queue: &wgpu::Queue, layout: &wgpu::BindGroupLayout, sampler: &wgpu::Sampler) -> wgpu::BindGroup {
        let size = wgpu::Extent3d {
            width: self.width,
            height: self.height,
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(&self.filename),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: Some(wgpu::TextureViewDimension::D2),
        });

        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &self.data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * self.width),
                rows_per_image: Some(self.height),
            },
            size,
        );

        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(&format!("BindGroup for {}", self.filename)),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }
}

pub struct GTextureList {
    pub textures: Vec<GTexture>,
}

impl GTextureList {
    pub fn new() -> Self {
        Self {
            textures: Vec::new(),
        }
    }

    /// Reads textures from a TEXTURE.IND file and loads the associated .bmp images.
    pub fn load_from_index(&mut self, ind_path: &str) -> Result<(), std::io::Error> {
        let path = Path::new(ind_path);
        let parent_dir = path.parent().unwrap_or(Path::new("."));

        let file = File::open(ind_path)?;
        let reader = BufReader::new(file);

        for line_res in reader.lines() {
            let line = line_res?;
            let trimmed = line.trim();
            if trimmed.starts_with("<TXT>") {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 3 {
                    let id = parts[1].parse::<i32>().unwrap_or(0);
                    let size = parts[2].parse::<i32>().unwrap_or(128);
                    let filename = parts[3].to_string();

                    // Load .bmp image
                    let mut bmp_path = parent_dir.join(&filename);
                    if !bmp_path.exists() {
                        let lower = parent_dir.join(filename.to_lowercase());
                        if lower.exists() {
                            bmp_path = lower;
                        } else {
                            let upper = parent_dir.join(filename.to_uppercase());
                            if upper.exists() {
                                bmp_path = upper;
                            }
                        }
                    }

                    let (rgba_data, width, height) = match image::open(&bmp_path) {
                        Ok(img) => {
                            let rgba = img.to_rgba8();
                            let (w, h) = rgba.dimensions();
                            (rgba.into_raw(), w, h)
                        }
                        Err(e) => {
                            println!("Warning: Could not load texture {}: {}", bmp_path.display(), e);
                            // Fallback 1x1 white texture
                            (vec![255, 255, 255, 255], 1, 1)
                        }
                    };

                    self.textures.push(GTexture {
                        id,
                        size,
                        filename,
                        data: rgba_data,
                        width,
                        height,
                    });
                }
            }
        }

        println!("Loaded {} textures from {}", self.textures.len(), ind_path);
        Ok(())
    }

    pub fn find(&self, id: i32) -> Option<&GTexture> {
        self.textures.iter().find(|t| t.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_textures() {
        let mut tlist = GTextureList::new();
        let res = tlist.load_from_index("../eng32/SPACE/TEXD3D/TEXTURE.IND");
        assert!(res.is_ok());
        assert!(!tlist.textures.is_empty());
        
        // Check for space.bmp (id 250)
        let space_tex = tlist.find(250);
        assert!(space_tex.is_some());
        assert_eq!(space_tex.unwrap().filename, "space.bmp");
    }
}

