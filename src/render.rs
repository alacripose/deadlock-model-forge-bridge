//! Draws family triangles and bitmap text with one vertex-colour pipeline.
use crate::font;
use crate::palette;
use std::sync::Arc;
use wgpu::util::DeviceExt;

/// Every colour is a named token from the family palette register.
pub fn ground() -> [f32; 4] {
    palette::color("desktop")
}
pub fn surface() -> [f32; 4] {
    palette::color("window")
}
pub fn surface_lift() -> [f32; 4] {
    palette::color("title_active")
}
pub fn line() -> [f32; 4] {
    let mut color = palette::color("window_border");
    color[3] = 0.36;
    color
}
pub fn ink() -> [f32; 4] {
    palette::color("text")
}
pub fn muted() -> [f32; 4] {
    palette::color("secondary_text")
}
pub fn gold() -> [f32; 4] {
    palette::color("accent")
}
pub fn ok() -> [f32; 4] {
    palette::color("accent")
}
pub fn refused() -> [f32; 4] {
    palette::color("hazard_light")
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Vertex {
    position: [f32; 2],
    color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Screen {
    size: [f32; 2],
    _pad: [f32; 2],
}

/// A list of triangles in pixels, built once per frame.
#[derive(Default)]
pub struct Painter {
    pub vertices: Vec<Vertex>,
}

impl Painter {
    fn push(&mut self, x: f32, y: f32, color: [f32; 4]) {
        self.vertices.push(Vertex {
            position: [x, y],
            color,
        });
    }

    fn tri(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 2], color: [f32; 4]) {
        if color[3] <= 0.0 {
            return;
        }
        self.push(a[0], a[1], color);
        self.push(b[0], b[1], color);
        self.push(c[0], c[1], color);
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        if w <= 0.0 || h <= 0.0 || color[3] <= 0.0 {
            return;
        }
        let a = [x, y];
        let b = [x + w, y];
        let c = [x + w, y + h];
        let d = [x, y + h];
        self.tri(a, b, c, color);
        self.tri(a, c, d, color);
    }

    pub fn border(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        self.rect(x, y, w, 1.0, color);
        self.rect(x, y + h - 1.0, w, 1.0, color);
        self.rect(x, y, 1.0, h, color);
        self.rect(x + w - 1.0, y, 1.0, h, color);
    }

    pub fn text(&mut self, x: f32, y: f32, scale: f32, color: [f32; 4], text: &str) -> f32 {
        let size = font::size_for(scale);
        let metrics = font::metrics(size);
        let baseline = y + metrics.ascent;
        let mut cursor = x;
        for character in text.chars() {
            if let Some(image) = font::rasterize(character, size) {
                let left = cursor + image.placement.left as f32;
                let top = baseline - image.placement.top as f32;
                let width = image.placement.width as usize;
                let height = image.placement.height as usize;
                for row in 0..height {
                    for column in 0..width {
                        let alpha = image.data[row * width + column] as f32 / 255.0;
                        if alpha > 0.0 {
                            self.rect(
                                left + column as f32,
                                top + row as f32,
                                1.0,
                                1.0,
                                [color[0], color[1], color[2], color[3] * alpha],
                            );
                        }
                    }
                }
            }
            cursor += font::advance(character, size);
        }
        cursor - x
    }

    pub fn polygon(&mut self, points: &[[f32; 2]], color: [f32; 4]) {
        if points.len() < 3 || color[3] <= 0.0 {
            return;
        }
        let mut cx = 0.0;
        let mut cy = 0.0;
        for point in points {
            cx += point[0];
            cy += point[1];
        }
        cx /= points.len() as f32;
        cy /= points.len() as f32;
        let center = [cx, cy];
        for index in 0..points.len() {
            let a = points[index];
            let b = points[(index + 1) % points.len()];
            self.tri(center, a, b, color);
        }
    }

    pub fn stroke(&mut self, points: &[[f32; 2]], width: f32, color: [f32; 4], closed: bool) {
        if points.len() < 2 || width <= 0.0 || color[3] <= 0.0 {
            return;
        }
        let half = width * 0.5;
        let last = if closed {
            points.len()
        } else {
            points.len() - 1
        };
        for index in 0..last {
            let a = points[index];
            let b = points[(index + 1) % points.len()];
            let dx = b[0] - a[0];
            let dy = b[1] - a[1];
            let length = (dx * dx + dy * dy).sqrt();
            if length <= 0.001 {
                continue;
            }
            let nx = -dy / length * half;
            let ny = dx / length * half;
            let p0 = [a[0] + nx, a[1] + ny];
            let p1 = [b[0] + nx, b[1] + ny];
            let p2 = [b[0] - nx, b[1] - ny];
            let p3 = [a[0] - nx, a[1] - ny];
            self.tri(p0, p1, p2, color);
            self.tri(p0, p2, p3, color);
        }
        if !closed {
            for point in points {
                self.rect(point[0] - half, point[1] - half, width, width, color);
            }
        }
    }
}

pub struct Renderer {
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    screen_buffer: wgpu::Buffer,
}

impl Renderer {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("bridge triangles"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let screen_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("screen"),
            size: std::mem::size_of::<Screen>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("screen layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("screen"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: screen_buffer.as_entire_binding(),
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("triangles"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("triangles"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 8,
                            shader_location: 1,
                        },
                    ],
                })],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Self {
            pipeline,
            bind_group,
            screen_buffer,
        }
    }

    pub fn draw(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &wgpu::TextureView,
        painter: &Painter,
        width: f32,
        height: f32,
    ) {
        queue.write_buffer(
            &self.screen_buffer,
            0,
            bytemuck::bytes_of(&Screen {
                size: [width, height],
                _pad: [0.0, 0.0],
            }),
        );
        let vertices = if painter.vertices.is_empty() {
            None
        } else {
            Some(
                device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("triangle vertices"),
                    contents: bytemuck::cast_slice(&painter.vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                }),
            )
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("frame"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("triangles"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: ground()[0] as f64,
                            g: ground()[1] as f64,
                            b: ground()[2] as f64,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let Some(vertices) = vertices.as_ref() {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.bind_group, &[]);
                pass.set_vertex_buffer(0, vertices.slice(..));
                pass.draw(0..painter.vertices.len() as u32, 0..1);
            }
        }
        queue.submit(Some(encoder.finish()));
    }
}

const SHADER: &str = r#"
struct Screen { size: vec2<f32>, pad: vec2<f32> };
@group(0) @binding(0) var<uniform> screen: Screen;
struct In { @location(0) position: vec2<f32>, @location(1) color: vec4<f32> };
struct Out { @builtin(position) clip: vec4<f32>, @location(0) color: vec4<f32> };
@vertex
fn vs(item: In) -> Out {
  let ndc = vec2<f32>(
    item.position.x / screen.size.x * 2.0 - 1.0,
    1.0 - item.position.y / screen.size.y * 2.0,
  );
  var out: Out;
  out.clip = vec4<f32>(ndc, 0.0, 1.0);
  out.color = item.color;
  return out;
}
@fragment
fn fs(in: Out) -> @location(0) vec4<f32> { return in.color; }
"#;

/// The surface and its GPU state, created once and reused.
pub struct Gpu {
    pub window: Arc<winit::window::Window>,
    pub surface: wgpu::Surface<'static>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
    pub renderer: Renderer,
}

impl Gpu {
    pub fn new(
        instance: &wgpu::Instance,
        window: Arc<winit::window::Window>,
    ) -> Result<Self, String> {
        let surface = instance
            .create_surface(window.clone())
            .map_err(|error| format!("surface-absent: {error}"))?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .map_err(|error| format!("adapter-absent: {error}"))?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .map_err(|error| format!("device-absent: {error}"))?;
        let size = window.inner_size();
        let format = wgpu::TextureFormat::Bgra8UnormSrgb;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::default(),
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);
        let renderer = Renderer::new(&device, format);
        Ok(Self {
            window,
            surface,
            device,
            queue,
            config,
            renderer,
        })
    }
}
