// Liquid Glass for Metal. The same as `glass.hlsl` of the Direct3D renderer, line by
// line, so that a change there is easy to repeat here. See it for where the optics
// come from. Distances are logical pixels, negative inside.

#include <metal_stdlib>
using namespace metal;

static inline float lerp(float a, float b, float t) { return a + (b - a) * t; }
static inline float2 lerp(float2 a, float2 b, float t) { return a + (b - a) * t; }
static inline float2 lerp(float2 a, float2 b, float2 t) { return a + (b - a) * t; }
static inline float3 lerp(float3 a, float3 b, float t) { return a + (b - a) * t; }
static inline float4 lerp(float4 a, float4 b, float t) { return a + (b - a) * t; }

struct Recipe {
    float inner_amount;
    float inner_height;
    float outer_amount;
    float outer_height;
    float outer_opacity;
    float blur;
    float blur_depth;
    float blur_at0;
    float blur_at1;
    float blur_at2;
    float blur_at3;
    float fill_blur;
    float fill_darken;
    float fill_lighten;
    float fill_normal;
    float max_luma;
    float bleed;
    float bleed_blur;
    float bleed_opacity;
    float bleed_darkens;
    float ovalization;
    float ring_width;
    float ring_blur;
    float ring_offset;
    float ring_opacity;
    float ring_mask;
    float shadow_opacity;
    float shadow_radius;
    float shadow_offset;
    float shadow_alpha;
    float rim_amount;
    float rim_height;
    float rim_spread;
    float rim_offset;
    float rim_bias;
    float highlight;
    float highlight_spread;
    float highlight_saturation;
    float highlight_gain;
    float highlight_lift;
    float fringe;
    float fringe_angle;
    float fringe_band;
    float warp_amount;
    float warp_height;
    float label_amount;
    float label_height;
    float content_amount;
    float content_height;
    float tint_amount;
    float glow_gain;
    float glow;
    float glow_fill;
    float glow_radius;
    float opacity;
    float face_white;
    float face_black;
    float face_saturation;
    float face_veil;
    float bleed_white;
    float bleed_black;
    float bleed_saturation;
};

struct Glass {
    // What to cover, in pixels of the target: left, top, right, bottom.
    float4 drawn;
    // Center and half size of the shape.
    float4 shape;
    // Pixels of the target to places in the backdrop: scale and offset.
    float4 map;
    // The part of the backdrop that is filled, and the size of a texel.
    float4 filled;
    float4 face_rows[3];
    float4 bleed_rows[3];
    float4 tint_rows[3];
    float2 target_size;
    // Pixels of the target to a logical one.
    float density;
    float radius;
    // On light glass the tint reaches as far out as the hairline does.
    uint tint_out;
    // The level that a blur pass reads.
    float source_level;
    uint2 pad;
    Recipe recipe;
};

constexpr sampler smooth_sampler(filter::linear, mip_filter::linear, address::clamp_to_edge);
constant float3 LUMA = float3(0.2126, 0.7152, 0.0722);
constant float EXPANSION = 1.516390;

static inline float4 corner_of(uint id) {
    float2 corner = float2(float(id & 1u), 0.5 * float(id & 2u));
    return float4(corner * float2(2.0, -2.0) + float2(-1.0, 1.0), 0.0, 1.0);
}

// ---- One level of the blur: a 13 tap diamond over the level above ----

struct BlurFragment {
    float4 position [[position]];
    float2 place;
};

vertex BlurFragment glass_blur_vertex(uint id [[vertex_id]], constant Glass& g [[buffer(0)]]) {
    float2 corner = float2(float(id & 1u), 0.5 * float(id & 2u));
    BlurFragment output;
    output.position = corner_of(id);
    output.place = corner * g.map.xy;
    return output;
}

static float4 tap(constant Glass& g, texture2d<float> backdrop, float2 place, float x, float y) {
    float2 at = clamp(place + float2(x, y) * g.filled.zw, 0.5 * g.filled.zw, g.filled.xy);
    return backdrop.sample(smooth_sampler, at, level(g.source_level));
}

fragment float4 glass_blur_fragment(BlurFragment input [[stage_in]],
                                    constant Glass& g [[buffer(0)]],
                                    texture2d<float> backdrop [[texture(0)]]) {
    float2 at = input.place;
#define one(x, y) tap(g, backdrop, at, x, y)
    return one(0.0, 0.0) * 0.105004
        + (one(-1.0, 0.0) + one(1.0, 0.0) + one(0.0, -1.0) + one(0.0, 1.0)) * 0.089989
        + (one(-1.0, -1.0) + one(1.0, -1.0) + one(-1.0, 1.0) + one(1.0, 1.0)) * 0.077120
        + (one(-2.0, 0.0) + one(2.0, 0.0) + one(0.0, -2.0) + one(0.0, 2.0)) * 0.056640;
#undef one
}

// ---- One pane. Its functions see the numbers as the globals of the HLSL do. ----

struct Pane {
    constant Glass& g;
    texture2d<float> backdrop;

#define drawn g.drawn
#define shape g.shape
#define map g.map
#define filled g.filled
#define face_rows g.face_rows
#define bleed_rows g.bleed_rows
#define tint_rows g.tint_rows
#define target_size g.target_size
#define density g.density
#define radius g.radius
#define tint_out g.tint_out
#define recipe g.recipe

// ---- The shape: distance to the edge and the direction away from it ----

float3 rows(constant float4* matrix_rows, float3 c) const {
    float4 v = float4(c, 1.0);
    return float3(dot(matrix_rows[0], v), dot(matrix_rows[1], v), dot(matrix_rows[2], v));
}

// A corner whose curvature eases into the straight sides, as Apple draws them. On an axis
// too short for the ease, the corner turns into that of a circle.
float3 corner_field(float2 p, float2 half_size) const {
    float r = max(radius, 0.001);
    float extent = r * EXPANSION;
    float2 circle = saturate((EXPANSION - half_size / r) / (EXPANSION - 1.0));
    float inset = lerp(extent, radius, max(circle.x, circle.y));
    float2 q = p - half_size + inset;
    float2 u = max(float2(0.0), (p - half_size + extent) / extent);
    float along = length(u);
    float high = max(u.x, u.y);
    float t = high > 0.0 ? min(u.x, u.y) / high : 0.0;
    float ease = (((-0.5398552 * t + 1.8142069) * t - 1.9336953) * t + 0.3369532) * t + 0.4460091;
    float eased = along + 1.0 - 1.0 / (1.0 - t * t * saturate(along) * ease);
    float round_one = length(max(EXPANSION * u - (EXPANSION - 1.0), float2(0.0))) / EXPANSION
        + 1.0 - 1.0 / EXPANSION;
    float2 mixed = lerp(float2(eased), float2(round_one), circle);
    float turn = u.y > u.x ? 1.0 : -1.0;
    float contour = lerp(mixed.x, mixed.y, saturate(0.5 - turn + turn * t)) - 1.0;
    float2 outside = max(float2(0.0), q);
    float away = length(outside);
    float2 normal = away > 0.0
        ? outside / max(away, 1e-6)
        : (q.x > q.y ? float2(1.0, 0.0) : float2(0.0, 1.0));
    return float3(min(max(q.x, q.y), 0.0) + extent * contour, normal);
}

float3 field(float2 p) const {
    float2 local = p - shape.xy;
    float2 side = float2(local.x < 0.0 ? -1.0 : 1.0, local.y < 0.0 ? -1.0 : 1.0);
    float3 result = corner_field(abs(local), shape.zw);
    float2 normal = result.yz * side;
    float2 ellipse = float2(local.x, shape.z * local.y / shape.w);
    float size = length(ellipse);
    if (recipe.ovalization > 0.0 && size > 0.0)
        normal = normalize(lerp(normal, ellipse / max(size, 1e-6), recipe.ovalization));
    return float3(result.x, normal);
}

// ---- What is behind ----

float3 page(float2 p, float blur) const {
    float texels = blur * density * 1.6;
    float lod = max(0.0, log2(texels < 2.0 ? texels * 0.5 + 1.0 : texels));
    // A texel of a soft level is large. Nothing from beyond the filled part may get in.
    float2 inset = 0.5 * exp2(ceil(lod)) * filled.zw;
    float2 at = clamp(p * density * map.xy + map.zw, inset, max(filled.xy - inset, inset));
    float4 c = backdrop.sample(smooth_sampler, at, level(lod));
    return c.rgb / max(c.a, 1e-4);
}

// A quarter circle's worth of bend, strongest at the edge and gone at `height`.
float bend(float depth, float amount, float height) const {
    float s = saturate(depth / height);
    return amount * (1.0 - sqrt((2.0 - s) * s));
}

// The blur at a distance from the edge.
float blur_at(float d) const {
    float inner = saturate((d - recipe.blur_depth) / (-1.0 - recipe.blur_depth));
    float edge = saturate(d + 1.0);
    float share = lerp(recipe.blur_at0, recipe.blur_at1, inner);
    share -= (recipe.blur_at1 - recipe.blur_at2) * edge;
    share -= d >= 0.0 ? recipe.blur_at2 - recipe.blur_at3 : 0.0;
    return recipe.blur * share;
}

// What a lens shows at `p`. Its labels are part of what is behind it here, so they bend
// with the rest. A knob has none and draws in what is around it.
float3 lens(float2 p, float3 at) const {
    float2 normal = at.yz;
    float depth = -at.x;
    if (depth < 0.0) return page(p, 0.0);
    float2 local = p - shape.xy;
    float2 ellipse = float2(local.x, shape.z * local.y / shape.w);
    float2 lean = lerp(normal, ellipse / max(length(ellipse), 1e-4), 0.5);
    lean /= max(length(lean), 1e-4);
    if (recipe.content_amount < 0.0) {
        float outer = bend(depth, recipe.content_amount, recipe.content_height);
        float label = bend(depth - outer, recipe.label_amount, recipe.label_height);
        return page(p + outer * normal + label * lean, recipe.blur);
    }
    float inner = bend(depth, recipe.inner_amount, recipe.inner_height);
    float warp = bend(depth - inner, recipe.warp_amount, recipe.warp_height);
    // It looks no further than its own box: past that, the box's edge goes on.
    float2 half_size = shape.zw - 0.5 / density;
    float2 from = clamp(local + inner * normal + warp * lean, -half_size, half_size);
    return page(shape.xy + from, recipe.blur);
}

// Over its outer band, a lens splits white into its colors along the edge.
float3 fringed(float2 p, float3 at) const {
    float3 c = lens(p, at);
    float band = recipe.fringe != 0.0 ? saturate(1.0 + at.x / recipe.fringe_band) : 0.0;
    if (band <= 0.0) return c;
    float s = sin(recipe.fringe_angle);
    float k = cos(recipe.fringe_angle);
    float2 spread = recipe.fringe * float2(s * at.y + k * at.z, k * at.y - s * at.z);
    float3 sum = float3(0.0, c.g, 0.0);
    for (int i = 1; i <= 3; i++) {
        float part = float(i) / 3.0;
        float2 one = p + part * spread;
        float2 other = p - part * spread;
        sum += lens(one, field(one)) * float3(part, 1.0 - part, 0.0);
        sum += lens(other, field(other)) * float3(0.0, 1.0 - part, part);
    }
    return lerp(c, sum * float3(0.5, 1.0 / 3.0, 0.5), band);
}

float3 tone(float3 c) const {
    float complement = 1.0 - saturate(recipe.max_luma);
    if (complement > 0.0) {
        float luma = dot(LUMA, c);
        float scale = saturate(1.0 - luma * complement);
        c = lerp(float3(scale * luma), scale * c, 1.0 + 0.3 * (1.0 - scale));
    }
    return rows(face_rows, c);
}

float3 face(float2 p, float d, float2 normal) const {
    if (recipe.label_height > 0.0) return tone(fringed(p, float3(d, normal)));
    float depth = -d;
    float inner = bend(depth, recipe.inner_amount, recipe.inner_height);
    float3 c = page(p + inner * normal, blur_at(inner + d));

    if (recipe.fill_normal > 0.0) {
        float3 fill = page(p, recipe.fill_blur);
        float light = recipe.fill_lighten;
        float dark = recipe.fill_darken;
        c = light * max(c, fill) + dark * min(c, fill) + (1.0 - light - dark) * c;
        c = lerp(c, fill, recipe.fill_normal);
    }

    float edge = saturate(d + 1.0);
    if (recipe.outer_opacity * edge > 0.0) {
        float outer = bend(depth, recipe.outer_amount, recipe.outer_height);
        c = lerp(c, page(p + outer * normal, blur_at(outer + d)), recipe.outer_opacity * edge);
    }

    c = tone(c);

    if (recipe.bleed_opacity > 0.0) {
        float shift = bend(depth, recipe.bleed, recipe.bleed);
        float3 beyond = rows(bleed_rows, page(p + shift * normal, recipe.bleed_blur * 0.5));
        float luma = saturate(dot(c, LUMA));
        float amount = lerp(1.0 - luma, luma, recipe.bleed_darkens);
        amount *= amount;
        c = lerp(c, beyond, amount * amount * recipe.bleed_opacity * saturate(1.0 - d));
    }
    return c;
}

// ---- Light and shadow ----

float falloff(float z) const {
    z = clamp(z, -2.0, 2.0);
    float s = z * z;
    return saturate(0.5 + z * ((((-0.0005269 * s + 0.0076296) * s - 0.0482727) * s + 0.1836938) * s - 0.565899));
}

// A lit band along the edge, for the light and its opposite.
float lobe(float depth, float height, float cosine, float facing, bool hard) const {
    float t = saturate(depth / height);
    float band = hard ? lerp(t < 1.0 ? 1.0 : 0.0, 1.0 - t, 0.75) : 1.0 - t;
    band *= saturate(depth * density + 0.5) * saturate((height - depth) * density + 0.5);
    return band * saturate((facing - cosine) / max(1.0 - cosine, 1e-4));
}

float shine(float value, float amount) const {
    return value / ((1.0 - value) * (1.0 / amount - 2.0) + 1.0);
}

float rim(float d, float2 normal) const {
    float height = recipe.rim_height;
    if (height <= 0.0) return 0.0;
    float shifted = d + recipe.rim_offset;
    float depth = -shifted;
    bool stroke = recipe.rim_offset < 0.0 && abs(height + recipe.rim_offset) < 0.001;
    float covered = saturate(0.5 - d * density);
    float radial = 1.0;
    float inner = 1.0 - covered;
    if (!stroke) {
        float t = 1.0 - saturate(depth / height);
        radial = lerp(t != 0.0 ? 1.0 : 0.0, t, 0.75);
        inner = saturate((shifted + height) * density + 0.5);
    }
    float envelope = radial * inner * saturate(depth * density + 0.5);
    float cosine = cos(recipe.rim_spread);
    float2 lobes = saturate((float2(normal.x, -normal.x) - cosine) / max(1.0 - cosine, 1e-4)) * envelope;
    return shine(lobes.x, recipe.rim_amount) + shine(lobes.y, recipe.rim_amount);
}

float3 tinted(float3 c) const {
    float amount = recipe.tint_amount;
    return amount > 0.0 ? lerp(c, saturate(rows(tint_rows, c)), amount) : c;
}

float3 deepen(float3 c, float hairline) const {
    return c * (1.0 + recipe.rim_bias * hairline * (3.0 - 2.0 * c));
}

// The color comes out multiplied by its opacity.
float4 color(float2 position) const {
    float2 p = position / density;
    float3 at = field(p);
    float d = at.x;
    float2 normal = at.yz;
    float covered = saturate(0.5 - d * density);

    float4 result = float4(0.0);
    if (covered < 1.0 && recipe.shadow_opacity > 0.0) {
        float below = field(p - float2(0.0, recipe.shadow_offset)).x;
        result.a = recipe.shadow_alpha * falloff(below / recipe.shadow_radius) * recipe.shadow_opacity;
    }

    if (covered > 0.0)
        result = lerp(result, float4(tinted(face(p, d, normal)), 1.0), covered);

    if (recipe.ring_opacity > 0.0 && (covered > 0.0 || recipe.ring_mask < 1.0)) {
        float away = field(p - float2(0.0, recipe.ring_offset)).x / recipe.ring_blur;
        float band = saturate(
            falloff(away * 0.70710678)
                - falloff((away + recipe.ring_width / recipe.ring_blur) * 0.70710678)
        );
        float ring = recipe.ring_opacity * band * lerp(1.0, covered, recipe.ring_mask);
        result = result * (1.0 - ring) + float4(0.0, 0.0, 0.0, ring);
    }

    float hairline = rim(d, normal);
    if (hairline > 1e-5) {
        // Partly outside the glass, where it deepens the page itself.
        float3 behind = float3(0.0);
        float3 c = deepen(result.rgb, hairline);
        float over = hairline;
        if (result.a < 1.0) {
            behind = page(p, 0.0);
            float3 toned = tone(behind);
            toned = recipe.rim_bias < 0.0 ? min(toned, behind) : max(toned, behind);
            toned = deepen(lerp(behind, toned, hairline), hairline);
            if (tint_out != 0u && recipe.tint_amount > 0.0) {
                float reached = saturate(0.5 - (d + recipe.rim_offset) * density);
                toned = lerp(toned, tinted(toned), reached);
                over = max(over, reached * recipe.tint_amount);
            }
            c += toned * (1.0 - result.a);
        }
        float a = result.a + (1.0 - result.a) * over;
        result = float4(c - (1.0 - a) * behind, a);
    }

    if (recipe.highlight > 0.0 && d * density < 1.0) {
        float cosine = cos(recipe.highlight_spread);
        float gentle = cos(recipe.highlight_spread * 0.65);
        float light = shine(lobe(-d, 1.0, cosine, normal.y, true), 0.5)
            + shine(lobe(-d, 1.0, cosine, -normal.y, true), 0.5)
            + shine(lobe(-d, 8.0, gentle, normal.y, false), 0.075)
            + shine(lobe(-d, 8.0, gentle, -normal.y, false), 0.075);
        light = saturate(light * recipe.highlight);
        // Brightens what is there and deepens its color rather than laying white over it.
        float luma = dot(result.rgb, LUMA);
        float3 vivid = recipe.highlight_saturation * (result.rgb - luma)
            + recipe.highlight_gain * luma + recipe.highlight_lift * result.a;
        result.rgb = lerp(result.rgb, clamp(vivid, float3(0.0), float3(result.a)), light);
    }

    if (recipe.glow > 0.0 && covered > 0.0) {
        // Light under a finger: some all over, more around it.
        float luma = dot(result.rgb, LUMA);
        result.rgb = lerp(result.rgb, luma + 1.2 * (result.rgb - luma) + 0.05, recipe.glow_fill * covered);
        float away = length(p - shape.xy) / recipe.glow_radius;
        float3 lit = (luma + 1.5 * (result.rgb - luma)) * recipe.glow_gain;
        result.rgb = lerp(result.rgb, saturate(lit), recipe.glow * covered * 0.393 * exp(-1.2 * away * away));
    }

    return saturate(result) * recipe.opacity;
}
#undef drawn
#undef shape
#undef map
#undef filled
#undef face_rows
#undef bleed_rows
#undef tint_rows
#undef target_size
#undef density
#undef radius
#undef tint_out
#undef recipe
};

// ---- Entry points ----

vertex float4 glass_vertex(uint id [[vertex_id]], constant Glass& g [[buffer(0)]]) {
    float2 corner = float2(float(id & 1u), 0.5 * float(id & 2u));
    float2 at = lerp(g.drawn.xy, g.drawn.zw, corner);
    return float4(at / g.target_size * float2(2.0, -2.0) + float2(-1.0, 1.0), 0.0, 1.0);
}

fragment float4 glass_fragment(float4 position [[position]],
                               constant Glass& g [[buffer(0)]],
                               texture2d<float> backdrop [[texture(0)]]) {
    Pane pane{g, backdrop};
    return pane.color(position.xy);
}

// ---- The frame onto the window ----

vertex float4 whole_vertex(uint id [[vertex_id]]) {
    return corner_of(id);
}

fragment float4 whole_fragment(float4 position [[position]],
                               texture2d<float> frame [[texture(0)]]) {
    return frame.read(uint2(position.xy));
}
