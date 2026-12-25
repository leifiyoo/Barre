//! Draws the panes of glass in a scene. Not part of the original crate.
//!
//! A pane bends and blurs what is behind it, so it is drawn at its place in the order:
//! the part of the target behind it is copied, blurred in a chain of ever smaller
//! levels, and drawn back through the shader. The cost depends on the size of the pane
//! and there is none for a scene without glass.

use std::slice;

use anyhow::{Context, Result};
use barre_glass::{FIELDS, Fill, Matrix, Pane, tint_matrix, tone_matrix};
use windows::Win32::Graphics::{
    Direct3D::{D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP, D3D11_SRV_DIMENSION_TEXTURE2D},
    Direct3D11::*,
    Dxgi::Common::DXGI_SAMPLE_DESC,
};

use super::{
    DirectXResources, RENDER_TARGET_FORMAT, create_constant_buffer, create_fragment_shader,
    create_vertex_shader,
    panes::Glass,
    shader_resources::{ShaderModule, ShaderStage, shader_bytes},
    update_buffer,
};

/// Enough for the softest blur of the largest pane.
const MOST_LEVELS: u32 = 8;
/// The texture grows in these steps, so that a pane that changes size rarely needs a
/// new one. All levels of it have whole sizes.
const STEP: u32 = 256;
const BACKDROP_SLOT: u32 = 8;
const PARAMS_SLOT: u32 = 2;
/// The fields of the recipe, filled up to a whole register.
const RECIPE_FLOATS: usize = FIELDS.len().next_multiple_of(4);

pub(super) struct GlassPipeline {
    blur_vertex: ID3D11VertexShader,
    blur_fragment: ID3D11PixelShader,
    vertex: ID3D11VertexShader,
    fragment: ID3D11PixelShader,
    /// The shader gives colors that are multiplied by their opacity.
    blend: ID3D11BlendState,
    no_depth: ID3D11DepthStencilState,
    params: Option<ID3D11Buffer>,
    backdrop: Option<Backdrop>,
}

/// What is behind a pane, and softer and softer copies of it.
struct Backdrop {
    texture: ID3D11Texture2D,
    size: [u32; 2],
    view: Option<ID3D11ShaderResourceView>,
    levels: Vec<Level>,
}

/// One level by itself, because a texture cannot be read where it is written.
struct Level {
    source: Option<ID3D11ShaderResourceView>,
    target: Option<ID3D11RenderTargetView>,
}

/// `cbuffer Glass` of the shader.
#[repr(C)]
#[derive(Clone, Copy)]
struct Params {
    drawn: [f32; 4],
    shape: [f32; 4],
    map: [f32; 4],
    filled: [f32; 4],
    face: Matrix,
    bleed: Matrix,
    tint: Matrix,
    target_size: [f32; 2],
    density: f32,
    radius: f32,
    tint_out: u32,
    source_level: f32,
    pad: [u32; 2],
    recipe: [f32; RECIPE_FLOATS],
}

impl GlassPipeline {
    pub(super) fn new(device: &ID3D11Device) -> Result<Self> {
        let vertex =
            |module| create_vertex_shader(device, shader_bytes(module, ShaderStage::Vertex)?);
        let fragment =
            |module| create_fragment_shader(device, shader_bytes(module, ShaderStage::Fragment)?);
        Ok(Self {
            blur_vertex: vertex(ShaderModule::GlassBlur)?,
            blur_fragment: fragment(ShaderModule::GlassBlur)?,
            vertex: vertex(ShaderModule::Glass)?,
            fragment: fragment(ShaderModule::Glass)?,
            blend: premultiplied(device)?,
            no_depth: without_depth(device)?,
            params: create_constant_buffer::<Params>(device)?,
            backdrop: None,
        })
    }

    pub(super) fn draw(
        &mut self,
        device: &ID3D11Device,
        context: &ID3D11DeviceContext,
        resources: &DirectXResources,
        sampler: &Option<ID3D11SamplerState>,
        glass: &Glass,
    ) -> Result<()> {
        let target = resources
            .render_target
            .as_ref()
            .context("render target missing")?;
        let target_size = [
            resources.viewport.Width as u32,
            resources.viewport.Height as u32,
        ];
        let Some(area) = Area::of(&glass.pane, target_size) else {
            return Ok(());
        };
        self.make_room(device, &area, target_size)?;
        let backdrop = self.backdrop.as_ref().context("backdrop missing")?;
        let buffer = self.params.as_ref().context("glass params missing")?;
        let mut params = Params::new(glass, &area, backdrop.size, target_size);

        // SAFETY: Direct3D checks its arguments. Everything here belongs to one device,
        // and the levels that are read and written at the same time are not the same.
        unsafe {
            let part = D3D11_BOX {
                left: area.left,
                top: area.top,
                front: 0,
                right: area.left + area.size[0],
                bottom: area.top + area.size[1],
                back: 1,
            };
            context.CopySubresourceRegion(&backdrop.texture, 0, 0, 0, 0, target, 0, Some(&part));

            context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            context.PSSetSamplers(0, Some(slice::from_ref(sampler)));
            context.VSSetConstantBuffers(PARAMS_SLOT, Some(slice::from_ref(&self.params)));
            context.PSSetConstantBuffers(PARAMS_SLOT, Some(slice::from_ref(&self.params)));
            context.OMSetDepthStencilState(&self.no_depth, 0);

            context.OMSetBlendState(None, None, u32::MAX);
            context.VSSetShader(&self.blur_vertex, None);
            context.PSSetShader(&self.blur_fragment, None);
            let mut size = area.size;
            for (index, pair) in backdrop
                .levels
                .windows(2)
                .take(area.levels as usize - 1)
                .enumerate()
            {
                let [from, to] = pair else { continue };
                params.blur(index as u32, size, backdrop.size);
                size = size.map(|side| side.div_ceil(2));
                update_buffer(context, buffer, &[params])?;
                // The target first: what is still one cannot become a source.
                context.OMSetRenderTargets(Some(slice::from_ref(&to.target)), None);
                context.PSSetShaderResources(BACKDROP_SLOT, Some(slice::from_ref(&from.source)));
                context.RSSetViewports(Some(&[viewport(size)]));
                context.Draw(4, 0);
            }

            context.OMSetRenderTargets(
                Some(slice::from_ref(&resources.render_target_view)),
                resources.depth_stencil_view.as_ref(),
            );
            context.RSSetViewports(Some(slice::from_ref(&resources.viewport)));
            params = Params::new(glass, &area, backdrop.size, target_size);
            update_buffer(context, buffer, &[params])?;
            context.PSSetShaderResources(BACKDROP_SLOT, Some(slice::from_ref(&backdrop.view)));
            context.VSSetShader(&self.vertex, None);
            context.PSSetShader(&self.fragment, None);
            context.OMSetBlendState(&self.blend, None, u32::MAX);
            context.Draw(4, 0);
            context.PSSetShaderResources(BACKDROP_SLOT, Some(&[None]));
        }
        Ok(())
    }

    /// The memory for it, which is never larger than the window rounded up.
    fn make_room(&mut self, device: &ID3D11Device, area: &Area, target: [u32; 2]) -> Result<()> {
        let most = target.map(|side| side.next_multiple_of(STEP));
        let has = self.backdrop.as_ref().map_or([0; 2], |it| it.size);
        let fits = |axis: usize| has[axis] >= area.size[axis] && has[axis] <= most[axis];
        if fits(0) && fits(1) {
            return Ok(());
        }
        let size = [0, 1].map(|axis| {
            area.size[axis]
                .next_multiple_of(STEP)
                .max(has[axis].min(most[axis]))
        });
        // The old one goes first, so that both are never there.
        self.backdrop = None;
        self.backdrop = Some(Backdrop::new(device, size)?);
        Ok(())
    }
}

/// The part of the target that a pane looks at.
struct Area {
    left: u32,
    top: u32,
    size: [u32; 2],
    levels: u32,
}

impl Area {
    fn of(pane: &Pane, target: [u32; 2]) -> Option<Self> {
        let recipe = pane.recipe();
        let softest = recipe.softest() * pane.fill.scale * 1.6;
        let levels = match softest > 0.0 {
            true => (softest.log2().ceil() as i32 + 1).clamp(2, MOST_LEVELS as i32) as u32,
            false => 1,
        };
        // On the grid of the softest level, what is behind moving glass keeps still.
        let grid = 1 << (levels - 1);
        let reach = recipe.reach() * pane.fill.scale;
        let side = |axis: usize| {
            let (center, half) = (pane.center[axis], pane.half[axis] + reach);
            // Casting ends at 0 and at the largest number.
            let from = ((center - half).floor() as u32) / grid * grid;
            let to = ((center + half).ceil() as u32)
                .min(target[axis])
                .next_multiple_of(grid)
                .min(target[axis]);
            (to > from).then(|| (from, to - from))
        };
        let ((left, wide), (top, high)) = (side(0)?, side(1)?);
        Some(Self {
            left,
            top,
            size: [wide, high],
            levels,
        })
    }
}

impl Params {
    fn new(glass: &Glass, area: &Area, texture: [u32; 2], target: [u32; 2]) -> Self {
        let Glass { pane, clip, .. } = glass;
        let Fill {
            scale, dark, tint, ..
        } = pane.fill;
        let recipe = pane.recipe();
        let [wide, high] = texture.map(|side| side as f32);
        let ([x, y], [half_wide, half_high]) = (pane.center, pane.half);
        // The shadow falls outside of the shape, but only where it falls on nothing
        // that is cut off.
        let out = recipe.outset() * scale;
        let [red, green, blue, _] = tint;
        let mut fields = [0.0; RECIPE_FLOATS];
        fields[..FIELDS.len()].copy_from_slice(&recipe.to_array());
        Self {
            drawn: [
                (x - half_wide - out).max(clip[0]),
                (y - half_high - out).max(clip[1]),
                (x + half_wide + out).min(clip[2]),
                (y + half_high + out).min(clip[3]),
            ],
            shape: [x, y, half_wide, half_high].map(|length| length / scale),
            map: [
                1.0 / wide,
                1.0 / high,
                -(area.left as f32) / wide,
                -(area.top as f32) / high,
            ],
            filled: [
                area.size[0] as f32 / wide,
                area.size[1] as f32 / high,
                1.0 / wide,
                1.0 / high,
            ],
            face: tone_matrix(
                recipe.face_white,
                recipe.face_black,
                recipe.face_saturation,
                recipe.face_veil,
            ),
            bleed: tone_matrix(
                recipe.bleed_white,
                recipe.bleed_black,
                recipe.bleed_saturation,
                0.0,
            ),
            tint: tint_matrix([red, green, blue], dark),
            target_size: target.map(|side| side as f32),
            density: scale,
            radius: pane.radius / scale,
            tint_out: u32::from(!dark),
            source_level: 0.0,
            pad: [0; 2],
            recipe: fields,
        }
    }

    /// For the pass that reads `level`, of which `size` is filled.
    fn blur(&mut self, level: u32, size: [u32; 2], texture: [u32; 2]) {
        let [wide, high] = texture.map(|side| (side >> level) as f32);
        let next = size.map(|side| side.div_ceil(2) as f32);
        self.map = [2.0 * next[0] / wide, 2.0 * next[1] / high, 0.0, 0.0];
        self.filled = [
            (size[0] as f32 - 0.5) / wide,
            (size[1] as f32 - 0.5) / high,
            1.0 / wide,
            1.0 / high,
        ];
    }
}

impl Backdrop {
    fn new(device: &ID3D11Device, size: [u32; 2]) -> Result<Self> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: size[0],
            Height: size[1],
            MipLevels: MOST_LEVELS,
            ArraySize: 1,
            Format: RENDER_TARGET_FORMAT,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let mut texture = None;
        // SAFETY: Direct3D checks the description and fills the pointer.
        unsafe { device.CreateTexture2D(&desc, None, Some(&mut texture)) }
            .context("Creating the texture behind glass")?;
        let texture = texture.context("no texture behind glass")?;
        let view = source(device, &texture, 0, MOST_LEVELS)?;
        let levels = (0..MOST_LEVELS)
            .map(|level| {
                Ok(Level {
                    source: source(device, &texture, level, 1)?,
                    target: target(device, &texture, level)?,
                })
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            texture,
            size,
            view,
            levels,
        })
    }
}

fn source(
    device: &ID3D11Device,
    texture: &ID3D11Texture2D,
    first: u32,
    count: u32,
) -> Result<Option<ID3D11ShaderResourceView>> {
    let desc = D3D11_SHADER_RESOURCE_VIEW_DESC {
        Format: RENDER_TARGET_FORMAT,
        ViewDimension: D3D11_SRV_DIMENSION_TEXTURE2D,
        Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0 {
            Texture2D: D3D11_TEX2D_SRV {
                MostDetailedMip: first,
                MipLevels: count,
            },
        },
    };
    let mut view = None;
    // SAFETY: Direct3D checks the description and fills the pointer.
    unsafe { device.CreateShaderResourceView(texture, Some(&desc), Some(&mut view)) }?;
    Ok(view)
}

fn target(
    device: &ID3D11Device,
    texture: &ID3D11Texture2D,
    level: u32,
) -> Result<Option<ID3D11RenderTargetView>> {
    let desc = D3D11_RENDER_TARGET_VIEW_DESC {
        Format: RENDER_TARGET_FORMAT,
        ViewDimension: D3D11_RTV_DIMENSION_TEXTURE2D,
        Anonymous: D3D11_RENDER_TARGET_VIEW_DESC_0 {
            Texture2D: D3D11_TEX2D_RTV { MipSlice: level },
        },
    };
    let mut view = None;
    // SAFETY: Direct3D checks the description and fills the pointer.
    unsafe { device.CreateRenderTargetView(texture, Some(&desc), Some(&mut view)) }?;
    Ok(view)
}

fn viewport(size: [u32; 2]) -> D3D11_VIEWPORT {
    D3D11_VIEWPORT {
        TopLeftX: 0.0,
        TopLeftY: 0.0,
        Width: size[0] as f32,
        Height: size[1] as f32,
        MinDepth: 0.0,
        MaxDepth: 1.0,
    }
}

fn premultiplied(device: &ID3D11Device) -> Result<ID3D11BlendState> {
    let mut desc = D3D11_BLEND_DESC::default();
    desc.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
        BlendEnable: true.into(),
        SrcBlend: D3D11_BLEND_ONE,
        DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
        BlendOp: D3D11_BLEND_OP_ADD,
        SrcBlendAlpha: D3D11_BLEND_ONE,
        DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
        BlendOpAlpha: D3D11_BLEND_OP_ADD,
        RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
    };
    let mut state = None;
    // SAFETY: Direct3D checks the description and fills the pointer.
    unsafe { device.CreateBlendState(&desc, Some(&mut state)) }?;
    state.context("no blend state for glass")
}

fn without_depth(device: &ID3D11Device) -> Result<ID3D11DepthStencilState> {
    let desc = D3D11_DEPTH_STENCIL_DESC {
        DepthEnable: false.into(),
        ..Default::default()
    };
    let mut state = None;
    // SAFETY: Direct3D checks the description and fills the pointer.
    unsafe { device.CreateDepthStencilState(&desc, Some(&mut state)) }?;
    state.context("no depth state for glass")
}
