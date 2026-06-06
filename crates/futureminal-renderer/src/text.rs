//! Text rendering pipeline for Futureminal.
//!
//! Bridges `cosmic-text` layout with wgpu quads using the glyph atlas.

use crate::atlas::{GlyphAtlas, GlyphAtlasEntry};
use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

/// Vertex for a text cell quad.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct TextVertex {
    pub position: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
    pub bg_color: [f32; 4],
}

/// A single cell in the terminal grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: Color,
    pub bg: Color,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
}

/// RGBA color.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Pod, Zeroable)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub fn to_f32_array(self) -> [f32; 4] {
        [
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
            self.a as f32 / 255.0,
        ]
    }
}

/// Predefined terminal colors (dark theme defaults).
pub mod colors {
    use super::Color;

    pub const BLACK: Color = Color::new(44, 62, 80, 255);
    pub const RED: Color = Color::new(231, 76, 60, 255);
    pub const GREEN: Color = Color::new(46, 204, 113, 255);
    pub const YELLOW: Color = Color::new(241, 196, 15, 255);
    pub const BLUE: Color = Color::new(52, 152, 219, 255);
    pub const MAGENTA: Color = Color::new(155, 89, 182, 255);
    pub const CYAN: Color = Color::new(26, 188, 156, 255);
    pub const WHITE: Color = Color::new(236, 240, 241, 255);
    pub const BG: Color = Color::new(26, 26, 46, 255);
    pub const FG: Color = Color::new(224, 224, 224, 255);
}

/// Text pipeline state with wgpu bindings.
pub struct TextPipeline {
    pub cell_width: f32,
    pub cell_height: f32,
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub pipeline: wgpu::RenderPipeline,
    pub bind_group: wgpu::BindGroup,
    pub max_quads: usize,
}

impl TextPipeline {
    /// Create a new text pipeline with the given cell dimensions.
    pub fn new(
        device: &wgpu::Device,
        _queue: &wgpu::Queue,
        atlas_view: &wgpu::TextureView,
        atlas_sampler: &wgpu::Sampler,
        cell_width: f32,
        cell_height: f32,
    ) -> anyhow::Result<Self> {
        let max_quads = 65536;
        let vertex_buffer = device.create_buffer(
            &wgpu::BufferDescriptor {
                label: Some("text-vertex-buffer"),
                size: (max_quads * 4 * std::mem::size_of::<TextVertex>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );

        let indices: Vec<u16> = (0..max_quads as u16)
            .flat_map(|i| {
                let base = i * 4;
                [base, base + 1, base + 2, base + 2, base + 1, base + 3]
            })
            .collect();

        let index_buffer = device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: Some("text-index-buffer"),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            },
        );

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("text-shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let bind_group_layout = device.create_bind_group_layout(
            &wgpu::BindGroupLayoutDescriptor {
                label: Some("text-bind-group-layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            },
        );

        let bind_group = device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some("text-bind-group"),
                layout: &bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(atlas_view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(atlas_sampler),
                    },
                ],
            },
        );

        let pipeline_layout = device.create_pipeline_layout(
            &wgpu::PipelineLayoutDescriptor {
                label: Some("text-pipeline-layout"),
                bind_group_layouts: &[&bind_group_layout],
                push_constant_ranges: &[],
            },
        );

        let pipeline = device.create_render_pipeline(
            &wgpu::RenderPipelineDescriptor {
                label: Some("text-pipeline"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<TextVertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[
                            wgpu::VertexAttribute {
                                offset: 0,
                                shader_location: 0,
                                format: wgpu::VertexFormat::Float32x2,
                            },
                            wgpu::VertexAttribute {
                                offset: 8,
                                shader_location: 1,
                                format: wgpu::VertexFormat::Float32x2,
                            },
                            wgpu::VertexAttribute {
                                offset: 16,
                                shader_location: 2,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: 32,
                                shader_location: 3,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                        ],
                    }],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    strip_index_format: None,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: None,
                    unclipped_depth: false,
                    polygon_mode: wgpu::PolygonMode::Fill,
                    conservative: false,
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: wgpu::TextureFormat::Bgra8UnormSrgb,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview: None,
                cache: None,
            },
        );

        Ok(Self {
            cell_width,
            cell_height,
            vertex_buffer,
            index_buffer,
            pipeline,
            bind_group,
            max_quads,
        })
    }

    /// Generate vertex data for a line of cells using atlas UVs.
    pub fn generate_vertices(
        &mut self,
        cells: &[Cell],
        row: u16,
        col_start: u16,
        atlas: &GlyphAtlas,
    ) -> Vec<TextVertex> {
        let mut vertices = Vec::with_capacity(cells.len() * 4);
        let y = row as f32 * self.cell_height;

        for (i, cell) in cells.iter().enumerate() {
            let x = (col_start as usize + i) as f32 * self.cell_width;
            let fg = cell.fg.to_f32_array();
            let bg = cell.bg.to_f32_array();

            // Background quad
            let x1 = x;
            let y1 = y;
            let x2 = x + self.cell_width;
            let y2 = y + self.cell_height;

            // Look up glyph in atlas
            let key = crate::atlas::GlyphKey {
                font_id: 0,
                glyph_id: cell.ch as u16,
                font_size: (self.cell_height * 10.0) as u16,
            };

            let entry = atlas.entries.get(&key).copied();
            let (uv_min, uv_max) = match entry {
                Some(e) => (e.uv_min, e.uv_max),
                None => ([0.0, 0.0], [0.0, 0.0]),
            };

            // Background vertices (no UV needed, use 0,0)
            let bg_verts = [
                TextVertex { position: [x1, y1], uv: [0.0, 0.0], color: [0.0; 4], bg_color: bg },
                TextVertex { position: [x2, y1], uv: [0.0, 0.0], color: [0.0; 4], bg_color: bg },
                TextVertex { position: [x1, y2], uv: [0.0, 0.0], color: [0.0; 4], bg_color: bg },
                TextVertex { position: [x2, y2], uv: [0.0, 0.0], color: [0.0; 4], bg_color: bg },
            ];
            vertices.extend_from_slice(&bg_verts);

            // Glyph vertices with atlas UVs
            let gw = self.cell_width * 0.9;
            let gh = self.cell_height * 0.9;
            let gx1 = x + (self.cell_width - gw) / 2.0;
            let gy1 = y + (self.cell_height - gh) / 2.0;
            let gx2 = gx1 + gw;
            let gy2 = gy1 + gh;

            let glyph_verts = [
                TextVertex { position: [gx1, gy1], uv: [uv_min[0], uv_min[1]], color: fg, bg_color: [0.0; 4] },
                TextVertex { position: [gx2, gy1], uv: [uv_max[0], uv_min[1]], color: fg, bg_color: [0.0; 4] },
                TextVertex { position: [gx1, gy2], uv: [uv_min[0], uv_max[1]], color: fg, bg_color: [0.0; 4] },
                TextVertex { position: [gx2, gy2], uv: [uv_max[0], uv_max[1]], color: fg, bg_color: [0.0; 4] },
            ];
            vertices.extend_from_slice(&glyph_verts);
        }

        vertices
    }

    /// Upload vertices to the GPU and draw.
    pub fn draw(
        &self,
        render_pass: &mut wgpu::RenderPass,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        vertices: &[TextVertex],
    ) {
        if vertices.is_empty() {
            return;
        }
        let vertex_bytes = bytemuck::cast_slice(vertices);
        queue.write_buffer(&self.vertex_buffer, 0, vertex_bytes);
        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_bind_group(0, &self.bind_group, &[]);
        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        let index_count = (vertices.len() / 4) * 6;
        render_pass.draw_indexed(0..index_count as u32, 0, 0..1);
    }

    pub fn set_cell_dimensions(
        &mut self, width: f32, height: f32) {
        self.cell_width = width;
        self.cell_height = height;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_conversion() {
        let c = Color::new(255, 128, 0, 255);
        let arr = c.to_f32_array();
        assert!((arr[0] - 1.0).abs() < 0.01);
        assert!((arr[1] - 0.5).abs() < 0.01);
    }
}
