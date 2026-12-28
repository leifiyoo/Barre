// Draws the bars. Every bar is a box with a picture on its front and another on its back.
import { COUNT } from './shapes.js'

const VERTEX = `#version 300 es
layout(location=0) in vec3 corner; layout(location=1) in vec3 normal;
layout(location=2) in vec3 place; layout(location=3) in vec4 turn; layout(location=4) in vec3 size;
layout(location=5) in vec4 cut; layout(location=6) in vec2 tone;
uniform vec4 view; uniform vec2 screen; uniform float eye;
out vec3 n; out vec3 face; out vec2 uv; out vec2 shade; out float along;
vec3 spin(vec4 q, vec3 v){ return v + 2.*cross(q.xyz, cross(q.xyz, v) + q.w*v); }
void main(){
  vec3 at = spin(view, spin(turn, corner*size) + place);
  n = spin(view, spin(turn, normal)); face = normal; shade = tone; along = corner.z + .5;
  // Seen from behind, left and right change places.
  uv = cut.xy + cut.zw*vec2((normal.z < 0. ? -corner.x : corner.x) + .5, .5 - corner.y);
  gl_Position = vec4(at.xy*2./screen*eye, -(at.z)*eye*.0002, eye - at.z);
}`

const FRAGMENT = `#version 300 es
precision highp float;
in vec3 n; in vec3 face; in vec2 uv; in vec2 shade; in float along;
uniform sampler2D front, back; uniform vec3 inks[5]; uniform vec2 pane;
out vec4 color;
vec3 ramp(float t){ t = clamp(t,0.,1.)*3.; int i = int(min(floor(t),2.)); return mix(inks[i], inks[i+1], smoothstep(0.,1.,t-float(i))); }
void main(){
  vec3 m = normalize(n);
  float lit = .5 + .5*dot(m, normalize(vec3(-.45,.75,.6)));
  vec3 base = ramp(shade.x);
  if (abs(face.x) > .5) base = mix(base, inks[4], .92);
  if (abs(face.y) > .5) base = mix(base, ramp(shade.x + .3), along);
  vec3 c = base*mix(.62, 1.08, lit);
  float alpha = 1.;
  float picture = shade.y;
  if (picture > 0. && abs(face.z) > .5) {
    vec3 shot = face.z > 0. ? texture(front, uv).rgb : texture(back, uv).rgb;
    c = mix(c, shot, picture);
    vec2 q = abs(uv - .5)*pane - pane*.5 + 14.;
    float edge = length(max(q, 0.)) - 14.;
    alpha = mix(1., 1. - smoothstep(-.5, .5, edge), picture);
  }
  if (alpha < .01) discard;
  color = vec4(c*alpha, alpha);
}`

const FACES = [[0, 0, 1], [0, 0, -1], [1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0]]
const box = new Float32Array(FACES.flatMap((n) => {
  const u = n[0] ? [0, 1, 0] : [1, 0, 0]
  const v = [n[1] * u[2] - n[2] * u[1], n[2] * u[0] - n[0] * u[2], n[0] * u[1] - n[1] * u[0]]
  return [[-1, -1], [1, -1], [1, 1], [-1, -1], [1, 1], [-1, 1]].flatMap(([a, b]) => [...n.map((k, i) => (k + a * u[i] + b * v[i]) / 2), ...n])
}))
export const STRIDE = 16

export function stage(canvas) {
  const gl = canvas.getContext('webgl2', { antialias: true, alpha: true, premultipliedAlpha: true })
  if (!gl) return null
  const program = gl.createProgram()
  for (const [type, source] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, FRAGMENT]]) {
    const shader = gl.createShader(type)
    gl.shaderSource(shader, source)
    gl.compileShader(shader)
    gl.attachShader(program, shader)
  }
  gl.linkProgram(program)
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) { console.error(gl.getProgramInfoLog(program)); return null }
  gl.useProgram(program)
  const at = (id) => gl.getUniformLocation(program, id)
  const attribute = (n, size, stride, offset, step) => {
    gl.enableVertexAttribArray(n)
    gl.vertexAttribPointer(n, size, gl.FLOAT, false, stride * 4, offset * 4)
    gl.vertexAttribDivisor(n, step)
  }
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
  gl.bufferData(gl.ARRAY_BUFFER, box, gl.STATIC_DRAW)
  attribute(0, 3, 6, 0, 0)
  attribute(1, 3, 6, 3, 0)
  const bars = new Float32Array(COUNT * STRIDE)
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
  gl.bufferData(gl.ARRAY_BUFFER, bars, gl.DYNAMIC_DRAW)
  ;[[2, 3, 0], [3, 4, 3], [4, 3, 7], [5, 4, 10], [6, 2, 14]].forEach(([n, size, offset]) => attribute(n, size, STRIDE, offset, 1))
  gl.enable(gl.DEPTH_TEST)
  gl.enable(gl.CULL_FACE)
  gl.enable(gl.BLEND)
  gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA)
  gl.uniform1i(at('front'), 0)
  gl.uniform1i(at('back'), 1)
  for (const unit of [0, 1]) {
    gl.activeTexture(gl.TEXTURE0 + unit)
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture())
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([240, 240, 240, 255]))
  }
  const u = Object.fromEntries(['view', 'screen', 'eye', 'pane', 'inks'].map((id) => [id, at(id)]))
  return {
    bars,
    picture(unit, image) {
      gl.activeTexture(gl.TEXTURE0 + unit)
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image)
      gl.generateMipmap(gl.TEXTURE_2D)
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR)
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE)
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE)
    },
    draw({ width, height, scale, view, pane, inks }) {
            const [w, h] = [Math.round(width * scale), Math.round(height * scale)]
      if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h]
      gl.viewport(0, 0, w, h)
      gl.clearColor(0, 0, 0, 0)
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT)
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, bars)
      gl.uniform4fv(u.view, view)
      gl.uniform2f(u.screen, width, height)
      gl.uniform1f(u.eye, Math.max(width, height) * 1.7)
      gl.uniform2fv(u.pane, pane)
      gl.uniform3fv(u.inks, inks)
      gl.drawArraysInstanced(gl.TRIANGLES, 0, 36, COUNT)
    },
  }
}
