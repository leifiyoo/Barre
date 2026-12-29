// Liquid Glass for wgpu. The same as `glass.hlsl` of the Direct3D renderer, line by
// line, so that a change there is easy to repeat here. See it for where the optics
// come from. Distances are logical pixels, negative inside.

struct Recipe {
    inner_amount: f32,
    inner_height: f32,
    outer_amount: f32,
    outer_height: f32,
    outer_opacity: f32,
    blur: f32,
    blur_depth: f32,
    blur_at0: f32,
    blur_at1: f32,
    blur_at2: f32,
    blur_at3: f32,
    fill_blur: f32,
    fill_darken: f32,
    fill_lighten: f32,
    fill_normal: f32,
    max_luma: f32,
    bleed: f32,
    bleed_blur: f32,
    bleed_opacity: f32,
    bleed_darkens: f32,
    ovalization: f32,
    ring_width: f32,
    ring_blur: f32,
    ring_offset: f32,
    ring_opacity: f32,
    ring_mask: f32,
    shadow_opacity: f32,
    shadow_radius: f32,
    shadow_offset: f32,
    shadow_alpha: f32,
    rim_amount: f32,
    rim_height: f32,
    rim_spread: f32,
    rim_offset: f32,
    rim_bias: f32,
    highlight: f32,
    highlight_spread: f32,
    highlight_saturation: f32,
    highlight_gain: f32,
    highlight_lift: f32,
    fringe: f32,
    fringe_angle: f32,
    fringe_band: f32,
    warp_amount: f32,
    warp_height: f32,
    label_amount: f32,
    label_height: f32,
    content_amount: f32,
    content_height: f32,
    tint_amount: f32,
    glow_gain: f32,
    glow: f32,
    glow_fill: f32,
    glow_radius: f32,
    opacity: f32,
    face_white: f32,
    face_black: f32,
    face_saturation: f32,
    face_veil: f32,
    bleed_white: f32,
    bleed_black: f32,
    bleed_saturation: f32,
};

struct Glass {
    // What to cover, in pixels of the target: left, top, right, bottom.
    drawn: vec4<f32>,
    // Center and half size of the shape.
    shape: vec4<f32>,
    // Pixels of the target to places in the backdrop: scale and offset.
    map: vec4<f32>,
    // The part of the backdrop that is filled, and the size of a texel.
    filled: vec4<f32>,
    face_rows: array<vec4<f32>, 3>,
    bleed_rows: array<vec4<f32>, 3>,
    tint_rows: array<vec4<f32>, 3>,
    target_size: vec2<f32>,
    // Pixels of the target to a logical one.
    density: f32,
    radius: f32,
    // On light glass the tint reaches as far out as the hairline does.
    tint_out: u32,
    // The level that a blur pass reads.
    source_level: f32,
    pad: vec2<u32>,
    recipe: Recipe,
};

@group(0) @binding(0) var<uniform> u: Glass;
@group(0) @binding(1) var backdrop: texture_2d<f32>;
@group(0) @binding(2) var smooth_sampler: sampler;

const LUMA = vec3<f32>(0.2126, 0.7152, 0.0722);
const EXPANSION: f32 = 1.6;

// ---- One level of the blur: a 13 tap diamond over the level above ----

struct BlurFragment {
    @builtin(position) position: vec4<f32>,
    @location(0) place: vec2<f32>,
};

@vertex
fn glass_blur_vertex(@builtin(vertex_index) id: u32) -> BlurFragment {
    let corner = vec2<f32>(f32(id & 1u), 0.5 * f32(id & 2u));
    var output: BlurFragment;
    output.position = vec4<f32>(corner * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0), 0.0, 1.0);
    output.place = corner * u.map.xy;
    return output;
}

fn tap(place: vec2<f32>, x: f32, y: f32) -> vec4<f32> {
    let at = clamp(place + vec2<f32>(x, y) * u.filled.zw, 0.5 * u.filled.zw, u.filled.xy);
    return textureSampleLevel(backdrop, smooth_sampler, at, u.source_level);
}

@fragment
fn glass_blur_fragment(input: BlurFragment) -> @location(0) vec4<f32> {
    let at = input.place;
    return tap(at, 0.0, 0.0) * 0.105004
        + (tap(at, -1.0, 0.0) + tap(at, 1.0, 0.0) + tap(at, 0.0, -1.0) + tap(at, 0.0, 1.0)) * 0.089989
        + (tap(at, -1.0, -1.0) + tap(at, 1.0, -1.0) + tap(at, -1.0, 1.0) + tap(at, 1.0, 1.0)) * 0.077120
        + (tap(at, -2.0, 0.0) + tap(at, 2.0, 0.0) + tap(at, 0.0, -2.0) + tap(at, 0.0, 2.0)) * 0.056640;
}

// ---- The shape: distance to the edge and the direction away from it ----

fn rows(matrix_rows: array<vec4<f32>, 3>, c: vec3<f32>) -> vec3<f32> {
    let v = vec4<f32>(c, 1.0);
    return vec3<f32>(dot(matrix_rows[0], v), dot(matrix_rows[1], v), dot(matrix_rows[2], v));
}

// A corner whose curvature eases into the straight sides, the same curve as the quads
// of `shaders` draw. Where a side is too short for the ease, it turns into that of a circle.
fn corner_field(p: vec2<f32>, half_size: vec2<f32>) -> vec3<f32> {
    let r = max(u.radius, 0.001);
    let extent = r * EXPANSION;
    let circle = vec2<f32>(saturate((EXPANSION - min(half_size.x, half_size.y) / r) / (EXPANSION - 1.0)));
    let inset = mix(extent, u.radius, max(circle.x, circle.y));
    let q = p - half_size + inset;
    let v = max(vec2<f32>(0.0), (p - half_size + extent) / extent);
    let along = length(v);
    let high = max(v.x, v.y);
    var t = 0.0;
    if (high > 0.0) {
        t = min(v.x, v.y) / high;
    }
    let ease = (((-0.8768672 * t + 3.0313808) * t - 3.4910781) * t + 1.1273430) * t + 0.3432912;
    let eased = along + 1.0 - 1.0 / (1.0 - t * t * saturate(along) * ease);
    let round_one = length(max(EXPANSION * v - (EXPANSION - 1.0), vec2<f32>(0.0))) / EXPANSION
        + 1.0 - 1.0 / EXPANSION;
    let mixed = mix(vec2<f32>(eased), vec2<f32>(round_one), circle);
    var turn = -1.0;
    if (v.y > v.x) {
        turn = 1.0;
    }
    let contour = mix(mixed.x, mixed.y, saturate(0.5 - turn + turn * t)) - 1.0;
    let outside = max(vec2<f32>(0.0), q);
    let away = length(outside);
    var normal = vec2<f32>(0.0, 1.0);
    if (away > 0.0) {
        normal = outside / max(away, 1e-6);
    } else if (q.x > q.y) {
        normal = vec2<f32>(1.0, 0.0);
    }
    return vec3<f32>(min(max(q.x, q.y), 0.0) + extent * contour, normal);
}

fn field(p: vec2<f32>) -> vec3<f32> {
    let local = p - u.shape.xy;
    var side = vec2<f32>(1.0, 1.0);
    if (local.x < 0.0) {
        side.x = -1.0;
    }
    if (local.y < 0.0) {
        side.y = -1.0;
    }
    let result = corner_field(abs(local), u.shape.zw);
    var normal = result.yz * side;
    let ellipse = vec2<f32>(local.x, u.shape.z * local.y / u.shape.w);
    let size = length(ellipse);
    if (u.recipe.ovalization > 0.0 && size > 0.0) {
        normal = normalize(mix(normal, ellipse / max(size, 1e-6), u.recipe.ovalization));
    }
    return vec3<f32>(result.x, normal);
}

// ---- What is behind ----

fn page(p: vec2<f32>, blur: f32) -> vec3<f32> {
    let texels = blur * u.density * 1.6;
    var near = texels * 0.5 + 1.0;
    if (texels >= 2.0) {
        near = texels;
    }
    let level = max(0.0, log2(near));
    // A texel of a soft level is large. Nothing from beyond the filled part may get in.
    let inset = 0.5 * exp2(ceil(level)) * u.filled.zw;
    let at = clamp(p * u.density * u.map.xy + u.map.zw, inset, max(u.filled.xy - inset, inset));
    let c = textureSampleLevel(backdrop, smooth_sampler, at, level);
    return c.rgb / max(c.a, 1e-4);
}

// A quarter circle's worth of bend, strongest at the edge and gone at `height`.
fn bend(depth: f32, amount: f32, height: f32) -> f32 {
    let s = saturate(depth / height);
    return amount * (1.0 - sqrt((2.0 - s) * s));
}

// The blur at a distance from the edge.
fn blur_at(d: f32) -> f32 {
    let inner = saturate((d - u.recipe.blur_depth) / (-1.0 - u.recipe.blur_depth));
    let edge = saturate(d + 1.0);
    var share = mix(u.recipe.blur_at0, u.recipe.blur_at1, inner);
    share -= (u.recipe.blur_at1 - u.recipe.blur_at2) * edge;
    if (d >= 0.0) {
        share -= u.recipe.blur_at2 - u.recipe.blur_at3;
    }
    return u.recipe.blur * share;
}

// What a lens shows at `p`. Its labels are part of what is behind it here, so they bend
// with the rest. A knob has none and draws in what is around it.
fn lens(p: vec2<f32>, at: vec3<f32>) -> vec3<f32> {
    let normal = at.yz;
    let depth = -at.x;
    if (depth < 0.0) {
        return page(p, 0.0);
    }
    let local = p - u.shape.xy;
    let ellipse = vec2<f32>(local.x, u.shape.z * local.y / u.shape.w);
    var lean = mix(normal, ellipse / max(length(ellipse), 1e-4), 0.5);
    lean /= max(length(lean), 1e-4);
    if (u.recipe.content_amount < 0.0) {
        let outer = bend(depth, u.recipe.content_amount, u.recipe.content_height);
        let label = bend(depth - outer, u.recipe.label_amount, u.recipe.label_height);
        return page(p + outer * normal + label * lean, u.recipe.blur);
    }
    let inner = bend(depth, u.recipe.inner_amount, u.recipe.inner_height);
    let warp = bend(depth - inner, u.recipe.warp_amount, u.recipe.warp_height);
    // It looks no further than its own box: past that, the box's edge goes on.
    let half_size = u.shape.zw - 0.5 / u.density;
    let from_ = clamp(local + inner * normal + warp * lean, -half_size, half_size);
    return page(u.shape.xy + from_, u.recipe.blur);
}

// Over its outer band, a lens splits white into its colors along the edge.
fn fringed(p: vec2<f32>, at: vec3<f32>) -> vec3<f32> {
    let c = lens(p, at);
    var band = 0.0;
    if (u.recipe.fringe != 0.0) {
        band = saturate(1.0 + at.x / u.recipe.fringe_band);
    }
    if (band <= 0.0) {
        return c;
    }
    let s = sin(u.recipe.fringe_angle);
    let k = cos(u.recipe.fringe_angle);
    let spread = u.recipe.fringe * vec2<f32>(s * at.y + k * at.z, k * at.y - s * at.z);
    var sum = vec3<f32>(0.0, c.g, 0.0);
    for (var i = 1; i <= 3; i++) {
        let part = f32(i) / 3.0;
        let one = p + part * spread;
        let other = p - part * spread;
        sum += lens(one, field(one)) * vec3<f32>(part, 1.0 - part, 0.0);
        sum += lens(other, field(other)) * vec3<f32>(0.0, 1.0 - part, part);
    }
    return mix(c, sum * vec3<f32>(0.5, 1.0 / 3.0, 0.5), band);
}

fn tone(color: vec3<f32>) -> vec3<f32> {
    var c = color;
    let complement = 1.0 - saturate(u.recipe.max_luma);
    if (complement > 0.0) {
        let luma = dot(LUMA, c);
        let scale = saturate(1.0 - luma * complement);
        c = mix(vec3<f32>(scale * luma), scale * c, 1.0 + 0.3 * (1.0 - scale));
    }
    return rows(u.face_rows, c);
}

fn face(p: vec2<f32>, d: f32, normal: vec2<f32>) -> vec3<f32> {
    if (u.recipe.label_height > 0.0) {
        return tone(fringed(p, vec3<f32>(d, normal)));
    }
    let depth = -d;
    let inner = bend(depth, u.recipe.inner_amount, u.recipe.inner_height);
    var c = page(p + inner * normal, blur_at(inner + d));

    if (u.recipe.fill_normal > 0.0) {
        let fill = page(p, u.recipe.fill_blur);
        let light = u.recipe.fill_lighten;
        let dark = u.recipe.fill_darken;
        c = light * max(c, fill) + dark * min(c, fill) + (1.0 - light - dark) * c;
        c = mix(c, fill, u.recipe.fill_normal);
    }

    let edge = saturate(d + 1.0);
    if (u.recipe.outer_opacity * edge > 0.0) {
        let outer = bend(depth, u.recipe.outer_amount, u.recipe.outer_height);
        c = mix(c, page(p + outer * normal, blur_at(outer + d)), u.recipe.outer_opacity * edge);
    }

    c = tone(c);

    if (u.recipe.bleed_opacity > 0.0) {
        let shift = bend(depth, u.recipe.bleed, u.recipe.bleed);
        let beyond = rows(u.bleed_rows, page(p + shift * normal, u.recipe.bleed_blur * 0.5));
        let luma = saturate(dot(c, LUMA));
        var amount = mix(1.0 - luma, luma, u.recipe.bleed_darkens);
        amount *= amount;
        c = mix(c, beyond, amount * amount * u.recipe.bleed_opacity * saturate(1.0 - d));
    }
    return c;
}

// ---- Light and shadow ----

fn falloff(value: f32) -> f32 {
    let z = clamp(value, -2.0, 2.0);
    let s = z * z;
    return saturate(0.5 + z * ((((-0.0005269 * s + 0.0076296) * s - 0.0482727) * s + 0.1836938) * s - 0.565899));
}

// A lit band along the edge, for the light and its opposite.
fn lobe(depth: f32, height: f32, cosine: f32, facing: f32, hard: bool) -> f32 {
    let t = saturate(depth / height);
    var band = 1.0 - t;
    if (hard) {
        var step_ = 0.0;
        if (t < 1.0) {
            step_ = 1.0;
        }
        band = mix(step_, 1.0 - t, 0.75);
    }
    band *= saturate(depth * u.density + 0.5) * saturate((height - depth) * u.density + 0.5);
    return band * saturate((facing - cosine) / max(1.0 - cosine, 1e-4));
}

fn shine(value: f32, amount: f32) -> f32 {
    return value / ((1.0 - value) * (1.0 / amount - 2.0) + 1.0);
}

fn rim(d: f32, normal: vec2<f32>) -> f32 {
    let height = u.recipe.rim_height;
    if (height <= 0.0) {
        return 0.0;
    }
    let shifted = d + u.recipe.rim_offset;
    let depth = -shifted;
    let stroke = u.recipe.rim_offset < 0.0 && abs(height + u.recipe.rim_offset) < 0.001;
    let covered = saturate(0.5 - d * u.density);
    var radial = 1.0;
    var inner = 1.0 - covered;
    if (!stroke) {
        let t = 1.0 - saturate(depth / height);
        var step_ = 0.0;
        if (t != 0.0) {
            step_ = 1.0;
        }
        radial = mix(step_, t, 0.75);
        inner = saturate((shifted + height) * u.density + 0.5);
    }
    let envelope = radial * inner * saturate(depth * u.density + 0.5);
    let cosine = cos(u.recipe.rim_spread);
    let lobes = saturate((vec2<f32>(normal.x, -normal.x) - cosine) / max(1.0 - cosine, 1e-4)) * envelope;
    return shine(lobes.x, u.recipe.rim_amount) + shine(lobes.y, u.recipe.rim_amount);
}

fn tinted(c: vec3<f32>) -> vec3<f32> {
    let amount = u.recipe.tint_amount;
    if (amount > 0.0) {
        return mix(c, saturate(rows(u.tint_rows, c)), amount);
    }
    return c;
}

fn deepen(c: vec3<f32>, hairline: f32) -> vec3<f32> {
    return c * (1.0 + u.recipe.rim_bias * hairline * (3.0 - 2.0 * c));
}

@vertex
fn glass_vertex(@builtin(vertex_index) id: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32(id & 1u), 0.5 * f32(id & 2u));
    let at = mix(u.drawn.xy, u.drawn.zw, corner);
    return vec4<f32>(at / u.target_size * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0), 0.0, 1.0);
}

// The color comes out multiplied by its opacity.
@fragment
fn glass_fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let p = position.xy / u.density;
    let at = field(p);
    let d = at.x;
    let normal = at.yz;
    let covered = saturate(0.5 - d * u.density);

    var result = vec4<f32>(0.0);
    if (covered < 1.0 && u.recipe.shadow_opacity > 0.0) {
        let below = field(p - vec2<f32>(0.0, u.recipe.shadow_offset)).x;
        result.a = u.recipe.shadow_alpha * falloff(below / u.recipe.shadow_radius) * u.recipe.shadow_opacity;
    }

    if (covered > 0.0) {
        result = mix(result, vec4<f32>(tinted(face(p, d, normal)), 1.0), covered);
    }

    if (u.recipe.ring_opacity > 0.0 && (covered > 0.0 || u.recipe.ring_mask < 1.0)) {
        let away = field(p - vec2<f32>(0.0, u.recipe.ring_offset)).x / u.recipe.ring_blur;
        let band = saturate(
            falloff(away * 0.70710678)
                - falloff((away + u.recipe.ring_width / u.recipe.ring_blur) * 0.70710678)
        );
        let ring = u.recipe.ring_opacity * band * mix(1.0, covered, u.recipe.ring_mask);
        result = result * (1.0 - ring) + vec4<f32>(0.0, 0.0, 0.0, ring);
    }

    let hairline = rim(d, normal);
    if (hairline > 1e-5) {
        // Partly outside the glass, where it deepens the page itself.
        var behind = vec3<f32>(0.0);
        var c = deepen(result.rgb, hairline);
        var over = hairline;
        if (result.a < 1.0) {
            behind = page(p, 0.0);
            var toned = tone(behind);
            if (u.recipe.rim_bias < 0.0) {
                toned = min(toned, behind);
            } else {
                toned = max(toned, behind);
            }
            toned = deepen(mix(behind, toned, hairline), hairline);
            if (u.tint_out != 0u && u.recipe.tint_amount > 0.0) {
                let reached = saturate(0.5 - (d + u.recipe.rim_offset) * u.density);
                toned = mix(toned, tinted(toned), reached);
                over = max(over, reached * u.recipe.tint_amount);
            }
            c += toned * (1.0 - result.a);
        }
        let a = result.a + (1.0 - result.a) * over;
        result = vec4<f32>(c - (1.0 - a) * behind, a);
    }

    if (u.recipe.highlight > 0.0 && d * u.density < 1.0) {
        let cosine = cos(u.recipe.highlight_spread);
        let gentle = cos(u.recipe.highlight_spread * 0.65);
        var light = shine(lobe(-d, 1.0, cosine, normal.y, true), 0.5)
            + shine(lobe(-d, 1.0, cosine, -normal.y, true), 0.5)
            + shine(lobe(-d, 8.0, gentle, normal.y, false), 0.075)
            + shine(lobe(-d, 8.0, gentle, -normal.y, false), 0.075);
        light = saturate(light * u.recipe.highlight);
        // Brightens what is there and deepens its color rather than laying white over it.
        let luma = dot(result.rgb, LUMA);
        let vivid = u.recipe.highlight_saturation * (result.rgb - luma)
            + u.recipe.highlight_gain * luma + u.recipe.highlight_lift * result.a;
        result = vec4<f32>(mix(result.rgb, clamp(vivid, vec3<f32>(0.0), vec3<f32>(result.a)), light), result.a);
    }

    if (u.recipe.glow > 0.0 && covered > 0.0) {
        // Light under a finger: some all over, more around it.
        let luma = dot(result.rgb, LUMA);
        var rgb = mix(result.rgb, luma + 1.2 * (result.rgb - luma) + 0.05, u.recipe.glow_fill * covered);
        let away = length(p - u.shape.xy) / u.recipe.glow_radius;
        let lit = (luma + 1.5 * (rgb - luma)) * u.recipe.glow_gain;
        rgb = mix(rgb, saturate(lit), u.recipe.glow * covered * 0.393 * exp(-1.2 * away * away));
        result = vec4<f32>(rgb, result.a);
    }

    return saturate(result) * u.recipe.opacity;
}

// ---- The frame onto the window ----

@vertex
fn whole_vertex(@builtin(vertex_index) id: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32(id & 1u), 0.5 * f32(id & 2u));
    return vec4<f32>(corner * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0), 0.0, 1.0);
}

@fragment
fn whole_fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return textureLoad(backdrop, vec2<i32>(position.xy), 0);
}
