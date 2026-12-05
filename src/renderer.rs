use std::path::Path;
use std::sync::Arc;
use anyhow::{Result, Context};
use bytemuck::{Pod, Zeroable};
use pollster::block_on;
use winit::{
    event::{Event, WindowEvent, KeyEvent},
    event_loop::EventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::WindowBuilder,
};
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct Vertex {
    position: [f32; 3],
    color: [f32; 3],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct BiosUniform {
    bios_data: [f32; 4],
    time: f32,
    _padding: [f32; 3],
}

impl Vertex {
    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x3,
                },
            ],
        }
    }
}

pub struct WgpuRenderer {
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl WgpuRenderer {
    pub fn new() -> Result<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: None,
            force_fallback_adapter: false,
        })).context("Failed to find GPU adapter")?;

        println!("🎮 GPU Adapter: {}", adapter.get_info().name);
        println!("   Backend: {:?}", adapter.get_info().backend);
        println!("   Device Type: {:?}", adapter.get_info().device_type);

        let (device, queue) = block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("PS2 Emulator Kit Device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
            },
            None,
        ))?;

        Ok(Self { instance, adapter, device, queue })
    }

    pub fn run_demo(&mut self, demo: super::RenderDemo, custom_shader: Option<std::path::PathBuf>) -> Result<()> {
        let event_loop = EventLoop::new()?;
        let window = Arc::new(WindowBuilder::new()
            .with_title("PS2 Emulator Kit - wgpu Demo")
            .with_inner_size(winit::dpi::PhysicalSize::new(800, 600))
            .build(&event_loop)?);

        let size = window.inner_size();
        let surface = Arc::new(self.instance.create_surface(&window)?);
        let surface_caps = surface.get_capabilities(&self.adapter);
        let surface_format = surface_caps.formats.iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let config = Arc::new(std::sync::Mutex::new(wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        }));
        surface.configure(&self.device, &config.lock().unwrap());

        let shader_module = if let Some(path) = custom_shader {
            self.load_custom_shader(&path)?
        } else {
            self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Built-in Shader"),
                source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/builtin.wgsl").into()),
            })
        };

        let (pipeline, vertex_buffer, index_buffer, num_indices, uniform_buffer, bind_group) = 
            self.create_pipeline(&shader_module, &demo, &config.lock().unwrap())?;

        let pipeline = Arc::new(pipeline);
        let vertex_buffer = Arc::new(vertex_buffer);
        let index_buffer = Arc::new(index_buffer);
        let uniform_buffer = Arc::new(uniform_buffer);
        let bind_group = Arc::new(bind_group);
        let surface = Arc::clone(&surface);
        let config = Arc::clone(&config);
        let window = Arc::clone(&window);
        let device = &self.device;
        let queue = &self.queue;

        let mut last_time = std::time::Instant::now();

        event_loop.run(move |event, target| {
            match event {
                Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                    target.exit();
                }
                Event::WindowEvent { event: WindowEvent::Resized(new_size), .. } => {
                    if new_size.width > 0 && new_size.height > 0 {
                        let mut cfg = config.lock().unwrap();
                        cfg.width = new_size.width;
                        cfg.height = new_size.height;
                        surface.configure(&device, &cfg);
                    }
                }
                Event::WindowEvent { event: WindowEvent::KeyboardInput { event: KeyEvent { physical_key: PhysicalKey::Code(KeyCode::Escape), .. }, .. }, .. } => {
                    target.exit();
                }
                Event::WindowEvent { event: WindowEvent::RedrawRequested, .. } => {
                    let now = std::time::Instant::now();
                    let dt = now.duration_since(last_time).as_secs_f32();
                    last_time = now;

                    if matches!(demo, super::RenderDemo::BiosVisualization) {
                        let uniform = BiosUniform {
                            bios_data: [dt.sin(), dt.cos(), (dt * 2.0).sin(), 0.0],
                            time: dt,
                            _padding: [0.0, 0.0, 0.0],
                        };
                        queue.write_buffer(&uniform_buffer, 0, bytemuck::cast_slice(&[uniform]));
                    }

                    let output = match surface.get_current_texture() {
                        Ok(frame) => frame,
                        Err(_) => {
                            surface.configure(&device, &config.lock().unwrap());
                            return;
                        }
                    };

                    let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());
                    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                        label: Some("Render Encoder"),
                    });

                    {
                        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: Some("Render Pass"),
                            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                view: &view,
                                resolve_target: None,
                                ops: wgpu::Operations {
                                    load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.1, g: 0.1, b: 0.2, a: 1.0 }),
                                    store: wgpu::StoreOp::Store,
                                },
                            })],
                            depth_stencil_attachment: None,
                            timestamp_writes: None,
                            occlusion_query_set: None,
                        });

                        render_pass.set_pipeline(&pipeline);
                        render_pass.set_vertex_buffer(0, vertex_buffer.slice(..));
                        if let Some(ref idx_buf) = *index_buffer {
                            render_pass.set_index_buffer(idx_buf.slice(..), wgpu::IndexFormat::Uint16);
                        }
                        render_pass.set_bind_group(0, &bind_group, &[]);
                        
                        if index_buffer.is_some() {
                            render_pass.draw_indexed(0..num_indices, 0, 0..1);
                        } else {
                            render_pass.draw(0..num_indices, 0..1);
                        }
                    }

                    queue.submit(std::iter::once(encoder.finish()));
                    output.present();
                }
                Event::AboutToWait => {
                    window.request_redraw();
                }
                _ => {}
            }
        })?;

        Ok(())
    }

    fn load_custom_shader(&self, path: &Path) -> Result<wgpu::ShaderModule> {
        let source = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read shader: {:?}", path))?;
        
        Ok(self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Custom Shader"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        }))
    }

    fn create_pipeline(
        &self,
        shader: &wgpu::ShaderModule,
        demo: &super::RenderDemo,
        config: &wgpu::SurfaceConfiguration,
    ) -> Result<(wgpu::RenderPipeline, wgpu::Buffer, Option<wgpu::Buffer>, u32, wgpu::Buffer, wgpu::BindGroup)> {
        
        const TRIANGLE_VERTICES: &[Vertex] = &[
            Vertex { position: [0.0, 0.5, 0.0], color: [1.0, 0.0, 0.0] },
            Vertex { position: [-0.5, -0.5, 0.0], color: [0.0, 1.0, 0.0] },
            Vertex { position: [0.5, -0.5, 0.0], color: [0.0, 0.0, 1.0] },
        ];

        const QUAD_VERTICES: &[Vertex] = &[
            Vertex { position: [-0.5, 0.5, 0.0], color: [1.0, 0.0, 0.0] },
            Vertex { position: [-0.5, -0.5, 0.0], color: [0.0, 1.0, 0.0] },
            Vertex { position: [0.5, 0.5, 0.0], color: [0.0, 0.0, 1.0] },
            Vertex { position: [0.5, -0.5, 0.0], color: [1.0, 1.0, 0.0] },
        ];

        const QUAD_INDICES: &[u16] = &[0, 1, 2, 2, 1, 3];

        let (vertices, indices, _num_vertices, num_indices) = match demo {
            super::RenderDemo::Triangle => (TRIANGLE_VERTICES, None, 3, 3),
            super::RenderDemo::Quad => (QUAD_VERTICES, Some(QUAD_INDICES), 4, 6),
            super::RenderDemo::Compute => (TRIANGLE_VERTICES, None, 3, 3),
            super::RenderDemo::BiosVisualization => (QUAD_VERTICES, Some(QUAD_INDICES), 4, 6),
        };

        let vertex_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Vertex Buffer"),
            contents: bytemuck::cast_slice(vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = indices.map(|idx| {
            self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Index Buffer"),
                contents: bytemuck::cast_slice(idx),
                usage: wgpu::BufferUsages::INDEX,
            })
        });

        let uniform_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Uniform Buffer"),
            size: std::mem::size_of::<BiosUniform>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bind_group_layout = self.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Uniform Bind Group Layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Uniform Bind Group"),
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let pipeline_layout = self.device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Render Pipeline Layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let vs_entry = match demo {
            super::RenderDemo::Compute => "cs_main",
            _ => "vs_main",
        };
        
        let pipeline = self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: vs_entry,
                buffers: &[Vertex::desc()],
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });

        Ok((pipeline, vertex_buffer, index_buffer, num_indices, uniform_buffer, bind_group))
    }
}