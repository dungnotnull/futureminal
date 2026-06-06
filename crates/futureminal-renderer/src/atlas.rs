//! Glyph atlas for caching rasterized text glyphs in GPU memory.
//!
//! Uses `cosmic-text` for shaping and rasterization, then uploads glyphs
//! into a wgpu texture atlas for efficient batch rendering.

use std::collections::HashMap;
use tracing::{debug, trace, warn};

/// Unique identifier for a cached glyph entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlyphKey {
    pub font_id: u64,
    pub glyph_id: u16,
    pub font_size: u16,
}

/// Position and UV coordinates of a glyph within the atlas texture.
#[derive(Debug, Clone, Copy)]
pub struct GlyphAtlasEntry {
    pub uv_min: [f32; 2],
    pub uv_max: [f32; 2],
    pub width: u32,
    pub height: u32,
    pub bearing_x: i32,
    pub bearing_y: i32,
    pub advance: f32,
}

/// A GPU-backed atlas that caches shaped glyphs.
pub struct GlyphAtlas {
    pub entries: HashMap<GlyphKey, GlyphAtlasEntry>,
    pub texture: wgpu::Texture,
    pub texture_view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
    pub width: u32,
    pub height: u32,
    pub packer: ShelfPacker,
    pub device: std::sync::Arc<wgpu::Device>,
    pub queue: std::sync::Arc<wgpu::Queue>,
    // Cosmic-text state for rasterization
    font_system: cosmic_text::FontSystem,
    swash_cache: cosmic_text::SwashCache,
}

/// Simple shelf-packing algorithm for the glyph atlas.
struct ShelfPacker {
    width: u32,
    height: u32,
    current_x: u32,
    current_y: u32,
    shelf_height: u32,
}

impl ShelfPacker {
    fn new(width: u32, height: u32) -> Self {
        Self { width, height, current_x: 1, current_y: 1, shelf_height: 0 }
    }

    fn allocate(&mut self, glyph_width: u32, glyph_height: u32,
    ) -> Option<(u32, u32)> {
        if glyph_width + 1 >= self.width || glyph_height + 1 >= self.height {
            return None;
        }
        if self.current_x + glyph_width + 1 >= self.width {
            self.current_x = 1;
            self.current_y += self.shelf_height + 1;
            self.shelf_height = 0;
        }
        if self.current_y + glyph_height + 1 >= self.height {
            return None;
        }
        let x = self.current_x;
        let y = self.current_y;
        self.current_x += glyph_width + 1;
        self.shelf_height = self.shelf_height.max(glyph_height);
        Some((x, y))
    }
}

impl GlyphAtlas {
    /// Create a new glyph atlas with the given texture dimensions.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
    ) -> anyhow::Result<Self> {
        let texture = device.create_texture(
            &wgpu::TextureDescriptor {
                label: Some("glyph-atlas"),
                size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            },
        );

        let texture_view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let sampler = device.create_sampler(
            &wgpu::SamplerDescriptor {
                label: Some("glyph-sampler"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::FilterMode::Nearest,
                ..Default::default()
            },
        );

        // Clear to transparent
        queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            vec![0u8; (width * height) as usize].as_slice(),
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(width),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );

        Ok(Self {
            font_system: cosmic_text::FontSystem::new(),
            swash_cache: cosmic_text::SwashCache::new(),
            entries: HashMap::new(),
            texture,
            texture_view,
            sampler,
            width,
            height,
            packer: ShelfPacker::new(width, height),
            device: std::sync::Arc::new(device.clone()),
            queue: std::sync::Arc::new(queue.clone()),
        })
    }

    /// Shape and cache text, returning positioned glyphs with atlas entries.
    pub fn shape_text(
        &mut self,
        text: &str,
        font_size: f32,
        line_height: f32,
    ) -> Vec<ShapedGlyph> {
        use cosmic_text::{Attrs, Buffer, Metrics, Shaping};
        let metrics = Metrics::new(font_size, line_height);
        let mut buffer = Buffer::new(&mut self.font_system, metrics);
        buffer.set_size(&mut self.font_system, None, None);
        buffer.set_text(&mut self.font_system, text, Attrs::new(), Shaping::Advanced);

        let mut glyphs = Vec::new();
        for run in buffer.layout_runs() {
            for glyph in run.glyphs {
                let key = GlyphKey {
                    font_id: glyph.font_id,
                    glyph_id: glyph.glyph_id as u16,
                    font_size: (font_size * 10.0) as u16,
                };

                let entry = self.entries.get(&key).copied().unwrap_or_else(|| {
                    self.rasterize_and_cache(key, glyph.font_id, glyph.glyph_id, font_size)
                });

                glyphs.push(ShapedGlyph { x: glyph.x, y: glyph.y, entry });
            }
        }
        glyphs
    }

    /// Rasterize a single glyph and place it into the atlas.
    fn rasterize_and_cache(
        &mut self,
        key: GlyphKey,
        font_id: cosmic_text::fontdb::ID,
        glyph_id: u16,
        font_size: f32,
    ) -> GlyphAtlasEntry {
        // Use cosmic-text SwashCache to rasterize the glyph.
        // The exact API may vary slightly by version; this handles the common case.
        let (width, height, data_opt, placement) = match self.swash_cache
            .get_image(&mut self.font_system,
                cosmic_text::CacheKey {
                    font_id,
                    glyph_id: glyph_id as u16,
                    font_size_bits: (font_size * 64.0) as u32,
                }
            )
        {
            Some(image) => {
                let data = image.data.clone();
                let placement = image.placement;
                (image.width, image.height, data, placement)
            }
            None => (1, 1, None, cosmic_text::Placement { x: 0, y: 0, width: 1, height: 1, left: 0, top: 0 }),
        };

        let (uv_min, uv_max) = if let Some(ref data) = data_opt {
            if let Some((x, y)) = self.packer.allocate(width, height) {
                self.queue.write_texture(
                    wgpu::ImageCopyTexture {
                        texture: &self.texture,
                        mip_level: 0,
                        origin: wgpu::Origin3d { x, y, z: 0 },
                        aspect: wgpu::TextureAspect::All,
                    },
                    data.as_slice(),
                    wgpu::ImageDataLayout {
                        offset: 0,
                        bytes_per_row: Some(width),
                        rows_per_image: Some(height),
                    },
                    wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                );
                let u_min = x as f32 / self.width as f32;
                let v_min = y as f32 / self.height as f32;
                let u_max = (x + width) as f32 / self.width as f32;
                let v_max = (y + height) as f32 / self.height as f32;
                ([u_min, v_min], [u_max, v_max])
            } else {
                warn!("Glyph atlas overflow for key {:?}", key);
                ([0.0, 0.0], [0.0, 0.0])
            }
        } else {
            ([0.0, 0.0], [0.0, 0.0])
        };

        let entry = GlyphAtlasEntry {
            uv_min,
            uv_max,
            width,
            height,
            bearing_x: placement.left,
            bearing_y: placement.top,
            advance: font_size * 0.6,
        };
        self.entries.insert(key, entry);
        entry
    }

    pub fn len(&self) -> usize { self.entries.len() }

    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
}

/// A glyph that has been shaped and positioned.
#[derive(Debug, Clone, Copy)]
pub struct ShapedGlyph {
    pub x: f32,
    pub y: f32,
    pub entry: GlyphAtlasEntry,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shelf_packer() {
        let mut packer = ShelfPacker::new(512, 512);
        let (x1, y1) = packer.allocate(32, 32).unwrap();
        assert_eq!((x1, y1), (1, 1));
        let (x2, y2) = packer.allocate(32, 32).unwrap();
        assert_eq!(x2, 34);
        assert_eq!(y2, 1);
    }

    #[test]
    fn test_atlas_packer_overflow() {
        let mut packer = ShelfPacker::new(10, 10);
        assert!(packer.allocate(100, 100).is_none());
    }
}

