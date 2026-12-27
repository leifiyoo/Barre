//! Draws the panes of glass in a scene. Not part of the original crate.
//!
//! A pane bends and blurs what is behind it. The frame is drawn into a texture of our
//! own, because that of the window cannot be read. At the place of a pane the part
//! behind it is copied, blurred in a chain of ever smaller levels and drawn back
//! through the shader. At the end the frame goes onto the window. A scene without
//! glass is drawn onto the window at once, as before.

use std::{mem, ptr};

use anyhow::{Context as _, Result};
use barre_glass_scene::{Area, Glass, MOST_LEVELS, Params, room};
use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_foundation::{NSRange, NSString};
use objc2_metal::{
    MTLBlendFactor, MTLBlitCommandEncoder, MTLCommandBuffer, MTLCommandEncoder, MTLDevice,
    MTLLibrary, MTLLoadAction, MTLOrigin, MTLPixelFormat, MTLPrimitiveType,
    MTLRenderCommandEncoder, MTLRenderPassDescriptor, MTLRenderPipelineDescriptor,
    MTLRenderPipelineState, MTLSize, MTLStorageMode, MTLStoreAction, MTLTexture,
    MTLTextureDescriptor, MTLTextureType, MTLTextureUsage, MTLViewport,
};

const SOURCE: &str = include_str!("glass.metal");
const FORMAT: MTLPixelFormat = MTLPixelFormat::BGRA8Unorm;

type Texture = Retained<ProtocolObject<dyn MTLTexture>>;
type Pipeline = Retained<ProtocolObject<dyn MTLRenderPipelineState>>;
type Buffer = ProtocolObject<dyn MTLCommandBuffer>;

pub(crate) struct GlassPipeline {
    blur: Pipeline,
    pane: Pipeline,
    whole: Pipeline,
    backdrop: Option<Backdrop>,
    frame: Option<Texture>,
}

/// What is behind a pane, and softer and softer copies of it.
struct Backdrop {
    texture: Texture,
    size: [u32; 2],
    levels: Vec<Texture>,
}

impl GlassPipeline {
    pub(crate) fn new(device: &ProtocolObject<dyn MTLDevice>) -> Result<Self> {
        let library = device
            .newLibraryWithSource_options_error(&NSString::from_str(SOURCE), None)
            .context("building the glass shaders")?;
        let pipeline = |vertex: &str, fragment: &str, blending: bool| {
            build(device, &library, vertex, fragment, blending)
        };
        Ok(Self {
            blur: pipeline("glass_blur_vertex", "glass_blur_fragment", false)?,
            pane: pipeline("glass_vertex", "glass_fragment", true)?,
            whole: pipeline("whole_vertex", "whole_fragment", false)?,
            backdrop: None,
            frame: None,
        })
    }

    /// The texture for a frame as large as `window`.
    pub(crate) fn frame(
        &mut self,
        device: &ProtocolObject<dyn MTLDevice>,
        window: &ProtocolObject<dyn MTLTexture>,
    ) -> Result<Texture> {
        let size = [window.width() as u32, window.height() as u32];
        match &self.frame {
            Some(frame) if [frame.width() as u32, frame.height() as u32] == size => {
                Ok(frame.clone())
            }
            _ => {
                let frame = texture(device, size, 1)?;
                Ok(self.frame.insert(frame).clone())
            }
        }
    }

    /// Draws one pane onto the frame.
    pub(crate) fn draw(
        &mut self,
        device: &ProtocolObject<dyn MTLDevice>,
        commands: &Buffer,
        frame: &ProtocolObject<dyn MTLTexture>,
        glass: &Glass,
    ) -> Result<()> {
        let target = [frame.width() as u32, frame.height() as u32];
        let Some(area) = Area::of(&glass.pane, target) else {
            return Ok(());
        };
        let has = self.backdrop.as_ref().map_or([0; 2], |it| it.size);
        if let Some(size) = room(has, &area, target) {
            // The old one goes first, so that both are never there.
            self.backdrop = None;
            self.backdrop = Some(Backdrop::new(device, size)?);
        }
        let backdrop = self.backdrop.as_ref().context("backdrop missing")?;

        let blit = commands.blitCommandEncoder().context("no encoder to copy")?;
        // SAFETY: `Area::of` keeps the part within the frame, and the backdrop is at
        // least as large.
        unsafe {
            blit.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
                frame,
                0,
                0,
                MTLOrigin {
                    x: area.left as usize,
                    y: area.top as usize,
                    z: 0,
                },
                MTLSize {
                    width: area.size[0] as usize,
                    height: area.size[1] as usize,
                    depth: 1,
                },
                &backdrop.texture,
                0,
                0,
                MTLOrigin { x: 0, y: 0, z: 0 },
            );
        }
        blit.endEncoding();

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
            // The level is a texture of its own, so the shader reads its only one.
            params.source_level = 0.0;
            let encoder = encoder(commands, to, MTLLoadAction::Load)?;
            encoder.setViewport(MTLViewport {
                originX: 0.0,
                originY: 0.0,
                width: size[0] as f64,
                height: size[1] as f64,
                znear: 0.0,
                zfar: 1.0,
            });
            draw(&encoder, &self.blur, &params, from);
            encoder.endEncoding();
        }

        let params = Params::new(glass, &area, backdrop.size, target);
        let encoder = encoder(commands, frame, MTLLoadAction::Load)?;
        draw(&encoder, &self.pane, &params, &backdrop.texture);
        encoder.endEncoding();
        Ok(())
    }

    /// Puts the finished frame onto the window.
    pub(crate) fn show(
        &self,
        commands: &Buffer,
        frame: &ProtocolObject<dyn MTLTexture>,
        window: &ProtocolObject<dyn MTLTexture>,
    ) -> Result<()> {
        let encoder = encoder(commands, window, MTLLoadAction::DontCare)?;
        encoder.setRenderPipelineState(&self.whole);
        // SAFETY: The shader reads one texture at this place and draws four corners.
        unsafe {
            encoder.setFragmentTexture_atIndex(Some(frame), 0);
            encoder.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::TriangleStrip, 0, 4);
        }
        encoder.endEncoding();
        Ok(())
    }
}

fn draw(
    encoder: &ProtocolObject<dyn MTLRenderCommandEncoder>,
    pipeline: &ProtocolObject<dyn MTLRenderPipelineState>,
    params: &Params,
    read: &ProtocolObject<dyn MTLTexture>,
) {
    encoder.setRenderPipelineState(pipeline);
    // SAFETY: `Params` is `repr(C)`, laid out as `Glass` of the shader, and Metal copies
    // it. The shaders take it and one texture at these places and draw four corners.
    unsafe {
        let bytes = ptr::NonNull::from(params).cast();
        encoder.setVertexBytes_length_atIndex(bytes, mem::size_of::<Params>(), 0);
        encoder.setFragmentBytes_length_atIndex(bytes, mem::size_of::<Params>(), 0);
        encoder.setFragmentTexture_atIndex(Some(read), 0);
        encoder.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::TriangleStrip, 0, 4);
    }
}

fn encoder(
    commands: &Buffer,
    target: &ProtocolObject<dyn MTLTexture>,
    load: MTLLoadAction,
) -> Result<Retained<ProtocolObject<dyn MTLRenderCommandEncoder>>> {
    let pass = MTLRenderPassDescriptor::new();
    // SAFETY: Index zero is within the array of color attachments.
    let color = unsafe { pass.colorAttachments().objectAtIndexedSubscript(0) };
    color.setTexture(Some(target));
    color.setLoadAction(load);
    color.setStoreAction(MTLStoreAction::Store);
    commands
        .renderCommandEncoderWithDescriptor(&pass)
        .context("no encoder for glass")
}

fn texture(
    device: &ProtocolObject<dyn MTLDevice>,
    [width, height]: [u32; 2],
    levels: u32,
) -> Result<Texture> {
    let descriptor = MTLTextureDescriptor::new();
    // SAFETY: A window is never larger than a texture may be.
    unsafe {
        descriptor.setWidth(width as usize);
        descriptor.setHeight(height as usize);
        descriptor.setMipmapLevelCount(levels as usize);
    }
    descriptor.setPixelFormat(FORMAT);
    descriptor.setUsage(MTLTextureUsage::RenderTarget | MTLTextureUsage::ShaderRead);
    descriptor.setStorageMode(MTLStorageMode::Private);
    device
        .newTextureWithDescriptor(&descriptor)
        .context("allocating a texture for glass")
}

impl Backdrop {
    fn new(device: &ProtocolObject<dyn MTLDevice>, size: [u32; 2]) -> Result<Self> {
        let whole = texture(device, size, MOST_LEVELS)?;
        let levels = (0..MOST_LEVELS as usize)
            .map(|level| {
                // SAFETY: The texture has this level and one slice.
                unsafe {
                    whole.newTextureViewWithPixelFormat_textureType_levels_slices(
                        FORMAT,
                        MTLTextureType::Type2D,
                        NSRange::new(level, 1),
                        NSRange::new(0, 1),
                    )
                }
                .context("no view of a level")
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            texture: whole,
            size,
            levels,
        })
    }
}

fn build(
    device: &ProtocolObject<dyn MTLDevice>,
    library: &ProtocolObject<dyn MTLLibrary>,
    vertex: &str,
    fragment: &str,
    blending: bool,
) -> Result<Pipeline> {
    let function = |name: &str| {
        library
            .newFunctionWithName(&NSString::from_str(name))
            .with_context(|| format!("no shader {name}"))
    };
    let (vertex, fragment) = (function(vertex)?, function(fragment)?);
    let descriptor = MTLRenderPipelineDescriptor::new();
    descriptor.setVertexFunction(Some(vertex.as_ref()));
    descriptor.setFragmentFunction(Some(fragment.as_ref()));
    // SAFETY: Index zero is within the array of color attachments.
    let color = unsafe { descriptor.colorAttachments().objectAtIndexedSubscript(0) };
    color.setPixelFormat(FORMAT);
    color.setBlendingEnabled(blending);
    // The shader gives colors that are multiplied by their opacity.
    color.setSourceRGBBlendFactor(MTLBlendFactor::One);
    color.setSourceAlphaBlendFactor(MTLBlendFactor::One);
    color.setDestinationRGBBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
    color.setDestinationAlphaBlendFactor(MTLBlendFactor::OneMinusSourceAlpha);
    device
        .newRenderPipelineStateWithDescriptor_error(&descriptor)
        .context("creating a pipeline for glass")
}
