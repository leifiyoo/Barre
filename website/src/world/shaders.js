// The look of a steel engraving: light becomes lines of ink, thick in the shade and gone in the sun.

/** Lines that keep their distance on the screen, however far away the surface is. */
const LINES = `
float lines(float v, float tone, float gap){
  float w = max(length(vec2(dFdx(v), dFdy(v))), 1e-6);
  float l = log2(w*gap), fine = exp2(floor(l)), between = fract(l);
  float n = v/fine, id = floor(n + .5), px = fine/w;
  float odd = mod(id, 2.);
  float thick = tone*px*.5*(odd > .5 ? 1. - between : 1. + between*.35);
  return clamp(thick - abs(n - id)*px + .5, 0., 1.)*smoothstep(0., .25, thick);
}`

const SWELL = `
float swell(vec2 p, float t){
  float k = 6.2831853/2048.;
  return 2.6*sin(k*(9.*p.x + 21.*p.y) + t*.5) + 1.5*sin(k*(-31.*p.x + 38.*p.y) + t*.8)
    + .8*sin(k*(77.*p.x + 61.*p.y) - t*1.1) + .35*sin(k*(-151.*p.x + 173.*p.y) + t*1.7);
}`

export const VERTEX = `#version 300 es
layout(location=0) in vec3 place; layout(location=1) in vec3 normal; layout(location=2) in vec2 hatch;
layout(location=3) in float spot; layout(location=4) in float wing;
uniform mat3 turn; uniform vec3 at; uniform float scale, flap, kind, time, far;
uniform mat3 eye; uniform vec3 from; uniform vec2 lens;
out vec3 n; out vec2 h; out float s; out vec3 w; out vec2 uv; out float crest;
${SWELL}
void main(){
  vec3 p = place; vec3 m = normal; h = hatch; s = spot; crest = 0.; uv = vec2(place.x + .5, .5 - place.y/.65);
  if (wing > 0.) { float a = sin(flap - wing*.9)*wing; p.y += a*2.3; p.x *= 1. - abs(a)*.22; m = normalize(m + vec3(-sign(place.x)*a*.6, 0., 0.)); }
  p = turn*(p*scale) + at; m = turn*m;
  if (kind == 1.) {
    vec2 q = vec2(p.x, p.z - far); float y = swell(q, time);
    m = normalize(vec3(y - swell(q + vec2(1.5, 0.), time), 1.5, y - swell(q + vec2(0., 1.5), time)));
    p.y += y; h = vec2(q.y, q.x); crest = y;
  }
  if (kind == 3.) { p.x += sin(p.y*.5 + time*1.6)*.5*smoothstep(0., -8., place.y); }
  n = m; w = p;
  vec3 v = (p - from)*eye;
  gl_Position = vec4(v.xy*lens, -v.z*1.0002 - .4, -v.z);
}`

export const FRAGMENT = `#version 300 es
precision highp float;
in vec3 n; in vec2 h; in float s; in vec3 w; in vec2 uv; in float crest;
uniform vec3 from; uniform float kind, gap; uniform sampler2D shot;
layout(location=0) out vec4 ink; layout(location=1) out vec4 shape; layout(location=2) out vec4 color;
${LINES}
void main(){
  vec3 view = w - from; float d = length(view);
  vec3 m = normalize(n); if (dot(m, view) > 0.) m = -m;
  float light = dot(m, normalize(vec3(-.55, .62, .5)));
  float tone = pow(clamp(.62 - light*.62, 0., 1.), 1.15);
  float clear = exp(-d/520.);
  if (s > 1.5) tone = max(tone, .78 - max(light, 0.)*.2);
  float a, b = 0.;
  if (kind == 1.) {
    tone = clamp(.34 - crest*.075 + (1. - m.y)*2.2*step(0., m.z) - m.z*.5, .05, .82);
    a = lines(h.x, tone*mix(.35, 1., clear), gap*1.15);
    b = lines(h.x + h.y*.7, clamp(tone - .45, 0., .5), gap*1.3);
  } else {
    a = lines(h.x, clamp(tone*1.15 + .05, 0., .85)*mix(.4, 1., clear), gap);
    if (tone > .5) b = lines(h.y, clamp((tone - .5)*1.7, 0., .7), gap*1.1);
  }
  ink = vec4(max(a, b), step(.5, s)*step(s, 1.5)*mix(.55, 1., clear), 0., 1.);
  color = vec4(0., 0., 0., 1.);
  if (kind == 2.) {
    vec2 q = abs(uv - .5)*vec2(1200., 780.) - vec2(586., 376.);
    if (length(max(q, 0.)) > 14.) discard;
    color = vec4(texture(shot, uv).rgb, 1.); ink = vec4(0., 0., 1., 1.);
  }
  float z = clamp(d/900., 0., .999)*255.;
  shape = vec4(m.xy*.5 + .5, floor(z)/255., fract(z));
}`

export const SHEET = `#version 300 es
in vec2 corner; out vec2 uv; void main(){ uv = corner*.5 + .5; gl_Position = vec4(corner, 0., 1.); }`

/** Prints the sheet: paper, then the spot color a little off its place, then the ink. */
export const PRINT = `#version 300 es
precision highp float;
in vec2 uv; out vec4 result;
uniform sampler2D ink, shape, color; uniform vec3 paper, main_, spot; uniform vec2 slip, lens; uniform mat3 eye;
uniform float gap, time, px; uniform vec3 thump;
${LINES}
float depth(vec2 p){ vec4 s = texelFetch(shape, ivec2(p), 0); return s.a == 0. && s.b == 0. ? 900. : (s.b*255. + s.a)/255.*900.; }
void main(){
  vec2 size = vec2(textureSize(ink, 0)), p = uv*size;
  vec4 i = texture(ink, uv); float d = depth(p);
  float line = i.r, tint = texture(ink, uv + slip/size).g, picture = i.b;
  vec3 ray = normalize(eye*vec3((uv*2. - 1.)/lens, -1.));
  // The sky is one drawing: rings around the sun that become waves above the sea.
  vec2 sky = vec2(ray.x/-ray.z, ray.y/-ray.z) - vec2(.2, .3);
  float r = length(sky), a = atan(sky.y, sky.x);
  float wave = r + .018*sin(a*5. + r*9. + time*.12) + .03*sin(sky.x*3. - time*.07)*smoothstep(.2, 1., r);
  float rose = max(lines(r*(1. + .16*sin(a*16. + time*.2)), .32, gap*1.1), lines(r*(1. - .16*sin(a*16. + time*.2)), .32, gap*1.1));
  float night = lines(wave, clamp(.1 + r*.36 + .16*sin(a*24.)*smoothstep(.17, .3, r)*smoothstep(.75, .3, r), .04, .62), gap*1.25);
  float sun = smoothstep(.17, .168, r);
  float open = step(899., d);
  line = mix(line, mix(night, rose, sun), open);
  float da = 0.; for (int k = 0; k < 4; k++) { vec2 o = k == 0 ? vec2(1, 0) : k == 1 ? vec2(0, 1) : k == 2 ? vec2(-1, 0) : vec2(0, -1);
    float e = depth(p + o*px), near = min(d, e);
    vec2 turned = texelFetch(shape, ivec2(p + o*px), 0).rg - texelFetch(shape, ivec2(p), 0).rg;
    float edge = max(smoothstep(.03, .07, abs(e - d)/near), step(max(d, e), 890.)*smoothstep(.16, .34, length(turned))*smoothstep(260., 90., near));
    da = max(da, edge*exp(-near/480.)); }
  line = max(line, da*(1. - picture));
  tint = max(tint, sun*open);
  vec3 c = paper;
  c = mix(c, c*spot*1.02, tint*(1. - picture));
  c = mix(c, main_, line*.96);
  c = mix(c, texture(color, uv).rgb, picture);
  // Ink wells up around the place that was just stamped.
  if (thump.z > 0.) { float q = length((gl_FragCoord.xy - thump.xy)); float ring = abs(q - (1. - thump.z)*size.x*1.2); c = mix(c, main_, smoothstep(60.*px, 0., ring)*thump.z*.5); }
  result = vec4(c, 1.);
}`
