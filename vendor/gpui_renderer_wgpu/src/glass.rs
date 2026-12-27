//! Draws the panes of glass in a scene. Not part of the original crate.
//!
//! A pane bends and blurs what is behind it. The frame is drawn into a texture of our
//! own, because that of the window cannot be read. At the place of a pane the part
//! behind it is copied, blurred in a chain of ever smaller levels and drawn back
//! through the shader. At the end the frame goes onto the window. A scene without
//! glass is drawn onto the window at once, as before.

use barre_glass_scene::{Area, Glass, MOST_LEVELS, Params, room};

pub(crate) struct GlassPipeline {
    layout: wgpu::BindGroupLayout,
    blur: wgpu::RenderPipeline,
    pane: wgpu::RenderPipeline,
    whole: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    format: wgpu::TextureFormat,
    /// One for each pass of a frame: what is written to a buffer arrives before all of
    /// them run, so two passes cannot share one.
    buffers: Vec<wgpu::Buffer>,
    used: usize,
    backdrop: Option<Backdrop>,
    frame: Option<Frame>,
}

/// Where a frame with glass is drawn.
#[derive(Clone)]
pub(crate) struct Frame {
    pub(crate) texture: wgpu::Texture,
    pub(crate) view: wgpu::TextureView,
}

/// What is behind a pane, and softer and softer copies of it.
struct Backdrop {
    texture: wgpu::Texture,
    size: [u32; 2],
    view: wgpu::TextureView,
    levels: Vec<wgpu::TextureView>,
}

impl GlassPipeline {
    pub(crate) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("glass"),
            source: wgpu::ShaderSource::Wgsl(include_str!("glass.wgsl").into()),
        });
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty,
            count: None,
        };
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("glass"),
            entries: &[
                entry(
                    0,
                    both,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                entry(
                    1,
                    both,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(
                    2,
                    both,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("glass"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = |vertex: &str, fragment: &str, blend| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(vertex),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some(vertex),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fragment),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        Self {
            blur: pipeline("glass_blur_vertex", "glass_blur_fragment", None),
            // The shader gives colors that are multiplied by their opacity.
            pane: pipeline(
                "glass_vertex",
                "glass_fragment",
                Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            ),
            whole: pipeline("whole_vertex", "whole_fragment", None),
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("glass"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            }),
            layout,
            format,
            buffers: Vec::new(),
            used: 0,
            backdrop: None,
            frame: None,
        }
    }

    /// The texture for a frame of this size.
    pub(crate) fn frame(&mut self, device: &wgpu::Device, size: [u32; 2]) -> Frame {
        self.used = 0;
        let fits = |frame: &Frame| [frame.texture.width(), frame.texture.height()] == size;
        match &self.frame {
            Some(frame) if fits(frame) => frame.clone(),
            _ => {
                let usage = wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::COPY_SRC
                    | wgpu::TextureUsages::TEXTURE_BINDING;
                let texture = texture(device, size, 1, self.format, usage);
                let view = texture.create_view(&Default::default());
                self.frame.insert(Frame { texture, view }).clone()
            }
        }
    }

    /// Draws one pane onto the frame.
    pub(crate) fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        frame: &Frame,
        glass: &Glass,
    ) {
        let target = [frame.texture.width(), frame.texture.height()];
        let Some(area) = Area::of(&glass.pane, target) else {
            return;
        };
        let has = self.backdrop.as_ref().map_or([0; 2], |it| it.size);
        if let Some(size) = room(has, &area, target) {
            // The old one goes first, so that both are never there.
            self.backdrop = None;
            self.backdrop = Some(Backdrop::new(device, size, self.format));
        }
        let Some(backdrop) = self.backdrop.take() else {
            return;
        };
        encoder.copy_texture_to_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &frame.texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: area.left,
                    y: area.top,
                    z: 0,
                },
                aspect: wgpu::TextureAspect::All,
            },
            backdrop.texture.as_image_copy(),
            wgpu::Extent3d {
                width: area.size[0],
                height: area.size[1],
                depth_or_array_layers: 1,
            },
        );

        let mut params = Params::new(glass, &area, backdrop.size, target);
        let mut size = area.size;
        for (level, pair) in backdrop
            .levels
            .windows(2)
            .take(area.levels as usize - 1)
            .enumerate()
        {
            let [from, to] = pair else { continue };
            params.blur(level as u32, size, backdrop.size);
            size = size.map(|side| side.div_ceil(2));
            // The level is in the view, so the shader reads the only one that it sees.
            params.source_level = 0.0;
            let group = self.group(device, queue, &params, from);
            let mut pass = pass(encoder, to, wgpu::LoadOp::Load);
            pass.set_viewport(0.0, 0.0, size[0] as f32, size[1] as f32, 0.0, 1.0);
            pass.set_pipeline(&self.blur);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..4, 0..1);
        }

        let params = Params::new(glass, &area, backdrop.size, target);
        let group = self.group(device, queue, &params, &backdrop.view);
        let mut pass = pass(encoder, &frame.view, wgpu::LoadOp::Load);
        pass.set_pipeline(&self.pane);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..4, 0..1);
        drop(pass);
        self.backdrop = Some(backdrop);
    }

    /// Puts the finished frame onto the window.
    pub(crate) fn show(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        frame: &Frame,
        window: &wgpu::TextureView,
    ) {
        // Only the texture is read, but the group has a place for the numbers too.
        let group = self.group_of(device, queue, &[0; size_of::<Params>()], &frame.view);
        let mut pass = pass(encoder, window, wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT));
        pass.set_pipeline(&self.whole);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..4, 0..1);
    }

    fn group(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        params: &Params,
        read: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        // SAFETY: `Params` is `repr(C)` and all numbers of four bytes, without gaps.
        let bytes = unsafe {
            std::slice::from_raw_parts((params as *const Params).cast::<u8>(), size_of::<Params>())
        };
        self.group_of(device, queue, bytes, read)
    }

    fn group_of(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bytes: &[u8],
        read: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        if self.used == self.buffers.len() {
            self.buffers.push(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("glass"),
                size: bytes.len().next_multiple_of(16) as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        let buffer = &self.buffers[self.used];
        self.used += 1;
        queue.write_buffer(buffer, 0, bytes);
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("glass"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(read),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        })
    }
}

impl Backdrop {
    fn new(device: &wgpu::Device, size: [u32; 2], format: wgpu::TextureFormat) -> Self {
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::TEXTURE_BINDING;
        let texture = texture(device, size, MOST_LEVELS, format, usage);
        let levels = (0..MOST_LEVELS)
            .map(|level| {
                texture.create_view(&wgpu::TextureViewDescriptor {
                    base_mip_level: level,
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        let view = texture.create_view(&Default::default());
        Self {
            texture,
            size,
            view,
            levels,
        }
    }
}

fn texture(
    device: &wgpu::Device,
    [width, height]: [u32; 2],
    levels: u32,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("glass"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

fn pass<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPass<'a> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("glass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            ops: wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            },
            depth_slice: None,
        })],
        ..Default::default()
    })
}
