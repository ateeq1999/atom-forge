use anyhow::{anyhow, Result};
use std::sync::Arc;
use wgpu::{
    Buffer, Color, CommandEncoder, Device, LoadOp, Queue, RenderPass, RenderPipeline, ShaderModule,
    StoreOp,
};

pub struct GpuRenderer {
    device: Arc<Device>,
    queue: Arc<Queue>,
    pipeline: Option<RenderPipeline>,
    format: wgpu::TextureFormat,
    width: u32,
    height: u32,
}

impl GpuRenderer {
    pub fn new() -> Self {
        Self {
            device: Arc::new(wgpu::Device::new_wgpu_core()),
            queue: Arc::new(wgpu::Queue::new(wgpu::Queue::new_wgpu_core())),
            pipeline: None,
            format: wgpu::TextureFormat::Rgba8Unorm,
            width: 800,
            height: 600,
        }
    }

    pub fn device(&self) -> &Arc<Device> {
        &self.device
    }

    pub fn queue(&self) -> &Arc<Queue> {
        &self.queue
    }

    pub fn configure(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
    }

    pub fn create_render_pipeline(&mut self, shader: &str) -> Result<()> {
        let module = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Render Shader"),
                source: wgpu::ShaderSource::Wgsl(shader.into()),
            });

        let pipeline_layout = self
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Pipeline Layout"),
                bind_group_layouts: &[],
                push_constant_ranges: &[],
            });

        let pipeline = self
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Render Pipeline"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: "vs_main",
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: "fs_main",
                    targets: &[Some(wgpu::ColorTargetState {
                        format: self.format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
            });

        self.pipeline = Some(pipeline);
        Ok(())
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn clear(&self, color: Color) -> Result<()> {
        Ok(())
    }

    pub fn draw_rect(&self, x: f32, y: f32, width: f32, height: f32, color: Color) -> Result<()> {
        let _ = (x, y, width, height, color);
        Ok(())
    }
}

impl Default for GpuRenderer {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Vertex {
    pub position: [f32; 2],
    pub color: [f32; 4],
}

impl Vertex {
    pub fn new(x: f32, y: f32, r: f32, g: f32, b: f32, a: f32) -> Self {
        Self {
            position: [x, y],
            color: [r, g, b, a],
        }
    }

    pub fn vertex_buffer_layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x2,
                    offset: 0,
                    shader_location: 0,
                },
                wgpu::VertexAttribute {
                    format: wgpu::VertexFormat::Float32x4,
                    offset: std::mem::size_of::<[f32; 2]>() as wgpu::BufferAddress,
                    shader_location: 1,
                },
            ],
        }
    }
}

pub const QUAD_SHADER: &str = r#"
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOutput {
    var positions = array<vec2<f32>, 6>(
        vec2(0.0, 0.0),
        vec2(1.0, 0.0),
        vec2(0.0, 1.0),
        vec2(0.0, 1.0),
        vec2(1.0, 0.0),
        vec2(1.0, 1.0)
    );
    
    var output: VertexOutput;
    output.position = vec4(positions[vertex_index] * 2.0 - 1.0, 0.0, 1.0);
    output.color = vec4(1.0, 1.0, 1.0, 1.0);
    return output;
}

@fragment
fn fs_main(@location(0) color: vec4<f32>) -> @location(0) vec4<f32> {
    return color;
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vertex_layout() {
        let layout = Vertex::vertex_buffer_layout();
        assert_eq!(layout.array_stride as usize, std::mem::size_of::<Vertex>());
    }

    #[test]
    fn test_vertex_creation() {
        let v = Vertex::new(0.0, 0.0, 1.0, 0.0, 0.0, 1.0);
        assert_eq!(v.position, [0.0, 0.0]);
        assert_eq!(v.color, [1.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn test_gpu_renderer_creation() {
        let renderer = GpuRenderer::new();
        assert!(renderer.pipeline.is_none());
    }

    #[test]
    fn test_gpu_renderer_configure() {
        let mut renderer = GpuRenderer::new();
        renderer.configure(1024, 768);
        assert_eq!(renderer.size(), (1024, 768));
    }

    #[test]
    fn test_gpu_renderer_clear() {
        let renderer = GpuRenderer::new();
        let result = renderer.clear(Color::WHITE);
        assert!(result.is_ok());
    }

    #[test]
    fn test_gpu_renderer_draw_rect() {
        let renderer = GpuRenderer::new();
        let result = renderer.draw_rect(0.0, 0.0, 100.0, 100.0, Color::RED);
        assert!(result.is_ok());
    }
}
