//! Futureminal Renderer — GPU-accelerated terminal rendering via wgpu.
//!
//! Architecture:
//! - **Surface**: Manages the wgpu surface and swapchain.
//! - **GlyphAtlas**: Caches rasterized glyphs in a wgpu texture using cosmic-text.
//! - **TextPipeline**: Renders cells/quads from the atlas.
//! - **BlockRenderer**: Warp-inspired block-based output model.
//! - **Viewport**: Scrolling and visible-region management.

use crate::atlas::GlyphAtlas;
use crate::block::BlockList;
use crate::text::TextPipeline;
use crate::viewport::{RenderFrameData, Viewport};
use std::sync::Arc;
use tracing::{error, info, warn};

pub mod atlas;
pub mod block;
pub mod pipeline;
pub mod text;
pub mod viewport;

/// GPU rendering backend types supported by wgpu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuBackend {
    Metal,
    Vulkan,
    Dx12,
    Dx11,
    Gl,
    BrowserWebGpu,
}

/// Core renderer state holding the GPU context and pipelines.
pub struct Renderer {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: Arc<wgpu::Device>,
    pub queue: Arc<wgpu::Queue>,
    pub surface: Option<wgpu::Surface>,
    pub surface_config: Option<wgpu::SurfaceConfiguration>,
    pub backend: GpuBackend,
    pub text_pipeline: TextPipeline,
    pub atlas: GlyphAtlas,
    pub viewport: Viewport,
}

/// Configuration for the renderer.
#[derive(Debug, Clone)]
pub struct RendererConfig {
    pub preferred_backend: Option<GpuBackend>,
    pub vsync: bool,
    pub power_preference: wgpu::PowerPreference,
    pub cell_width: f32,
    pub cell_height: f32,
}

impl Default for RendererConfig {
    fn default() -> Self {
        Self {
            preferred_backend: None,
            vsync: true,
            power_preference: wgpu::PowerPreference::HighPerformance,
            cell_width: 10.0,
            cell_height: 20.0,
        }
    }
}

impl Renderer {
    /// Initialize the GPU renderer.
    pub async fn new(config: RendererConfig) -> anyhow::Result<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: config.power_preference,
                compatible_surface: None,
                force_fallback_adapter: false,
            },
        )
        .await
        .ok_or_else(|| anyhow::anyhow!("No compatible GPU adapter found"))?;

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("futureminal-renderer-device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                    memory_hints: wgpu::MemoryHints::Performance,
                },
                None,
            )
            .await?;

        let backend = detect_backend(&adapter);
        info!(
            "Renderer initialized: backend={:?}, device={:?}",
            backend,
            adapter.get_info()
        );

        let atlas = GlyphAtlas::new(&device, &queue, 2048, 2048)?;
        let text_pipeline = TextPipeline::new(
            &device, &queue, &atlas.texture_view, &atlas.sampler,
            config.cell_width, config.cell_height,
        )?;
        let viewport = Viewport::new(800, 600, config.cell_width, config.cell_height);

        Ok(Self {
            instance,
            adapter,
            device: Arc::new(device),
            queue: Arc::new(queue),
            surface: None,
            surface_config: None,
            backend,
            text_pipeline,
            atlas,
            viewport,
        })
    }

    /// Configure the surface for a given window handle and size.
    pub fn configure_surface(
        &mut self,
        width: u32,
        height: u32,
    ) {
        if let Some(ref surface) = self.surface {
            let present_mode = if self.surface_config.as_ref().map(|c| c.present_mode).unwrap_or(wgpu::PresentMode::Fifo) == wgpu::PresentMode::AutoVsync {
                wgpu::PresentMode::AutoVsync
            } else {
                wgpu::PresentMode::Fifo
            };
            let config = wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: wgpu::TextureFormat::Bgra8UnormSrgb,
                width,
                height,
                present_mode,
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
                view_formats: vec![],
                desired_maximum_frame_latency: 2,
            };
            surface.configure(&self.device, &config);
            self.surface_config = Some(config);
            self.viewport.resize(width, height, self.text_pipeline.cell_width, self.text_pipeline.cell_height);
        }
    }

    /// Render a single frame.
    pub fn render_frame(
        &mut self,
        _frame_data: &RenderFrameData,
    ) -> anyhow::Result<()> {
        let surface = self
            .surface
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Surface not configured"))?;

        let output = surface.get_current_texture()?;
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("render-encoder"),
            });

        // Background clear
        {
            let _render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.102,
                            g: 0.102,
                            b: 0.180,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            // When rendering a full frame, generate vertices from the grid and call:\n            // self.text_pipeline.draw(&mut render_pass, &self.device, &self.queue, &vertices);
        }

        self.queue.submit(Some(encoder.finish()));
        output.present();
        Ok(())
    }

    pub fn backend(&self) -> GpuBackend {
        self.backend
    }
}

fn detect_backend(adapter: &wgpu::Adapter) -> GpuBackend {
    let info = adapter.get_info();
    match info.backend {
        wgpu::Backend::Metal => GpuBackend::Metal,
        wgpu::Backend::Vulkan => GpuBackend::Vulkan,
        wgpu::Backend::Dx12 => GpuBackend::Dx12,
        wgpu::Backend::Dx11 => GpuBackend::Dx11,
        wgpu::Backend::Gl => GpuBackend::Gl,
        wgpu::Backend::BrowserWebGpu => GpuBackend::BrowserWebGpu,
        _ => GpuBackend::Vulkan,
    }
}

pub fn init() {
    info!("futureminal-renderer v{} initialized", env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_renderer_config_default() {
        let cfg = RendererConfig::default();
        assert!(cfg.vsync);
    }

    #[test]
    fn test_gpu_backend_equality() {
        assert_eq!(GpuBackend::Metal, GpuBackend::Metal);
        assert_ne!(GpuBackend::Metal, GpuBackend::Vulkan);
    }
}


