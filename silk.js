// The light behind the window: slow threads of color, drawn by the graphics card.
const COLORS = ['#03050f', '#0b1c5c', '#2f6bff', '#ffb08a', '#fff1e2']
const MOST_PIXELS = 1.6e6
const FRAME = 30

const VERTEX = 'attribute vec2 at; void main() { gl_Position = vec4(at, 0, 1); }'
const FRAGMENT = `precision highp float;
uniform vec2 size;
uniform float time;
uniform vec3 colors[5];
float hash(vec2 p) { p = fract(p*vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x*p.y); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f*f*f*(f*(f*6. - 15.) + 10.);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
vec3 ramp(float v) {
  v = clamp(v, 0., 1.)*4.;
  vec3 c = mix(colors[0], colors[1], smoothstep(0., 1., v));
  c = mix(c, colors[2], smoothstep(1., 2., v));
  c = mix(c, colors[3], smoothstep(2., 3., v));
  return mix(c, colors[4], smoothstep(3., 4., v));
}
void main() {
  vec2 u = gl_FragCoord.xy/size;
  vec2 p = mat2(.8, .6, -.6, .8)*(gl_FragCoord.xy - .5*size)/min(size.x, size.y*1.6);
  float t = time*.045;
  p.x += .34*sin(p.y*1.7 + t) + .16*sin(p.y*3.1 - t*1.4 + 1.);
  p.x += .18*noise(p*1.4 + t*.5);
  // Four sets of threads, each finer and fainter than the one before.
  float v = noise(vec2(p.x*2.2, p.y*.35) + 3.)*.5 + noise(vec2(p.x*7., p.y*.5 + time*.03) + 9.)*.27
    + noise(vec2(p.x*24., p.y*.7) + 21.)*.17 + noise(vec2(p.x*70., p.y*1.1) + 40.)*.09;
  v = smoothstep(.22, .8, v)*mix(1.12, .1, smoothstep(.12, .95, u.y + .2*abs(u.x - .5)));
  gl_FragColor = vec4(ramp(v) + (hash(gl_FragCoord.xy*.731) - .5)*.055, 1);
}`

/** Draws into `canvas`. Without WebGL the picture behind the canvas stays. */
function silk(canvas) {
  const gl = canvas.getContext('webgl', { antialias: false, depth: false })
  if (!gl) return canvas.remove()
  const program = gl.createProgram()
  for (const [kind, text] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, FRAGMENT]]) {
    const shader = gl.createShader(kind)
    gl.shaderSource(shader, text)
    gl.compileShader(shader)
    gl.attachShader(program, shader)
  }
  gl.linkProgram(program)
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return canvas.remove()
  gl.useProgram(program)
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  const at = gl.getAttribLocation(program, 'at')
  gl.enableVertexAttribArray(at)
  gl.vertexAttribPointer(at, 2, gl.FLOAT, false, 0, 0)
  const [size, time, colors] = ['size', 'time', 'colors'].map((name) => gl.getUniformLocation(program, name))
  gl.uniform3fv(colors, COLORS.flatMap((hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)))

  const still = matchMedia('(prefers-reduced-motion: reduce)')
  let last = -FRAME
  let waiting = 0
  function draw(now) {
    waiting = 0
    if (!still.matches) wake()
    if (now - last < FRAME && !still.matches) return
    last = now
    const { clientWidth, clientHeight } = canvas
    const scale = Math.min(1, Math.sqrt(MOST_PIXELS / (clientWidth * clientHeight)))
    const [width, height] = [clientWidth, clientHeight].map((side) => Math.round(side * scale))
    if (canvas.width !== width || canvas.height !== height) Object.assign(canvas, { width, height })
    gl.viewport(0, 0, width, height)
    gl.uniform2f(size, width, height)
    gl.uniform1f(time, still.matches ? 0 : now / 1000)
    gl.drawArrays(gl.TRIANGLES, 0, 3)
  }
  function wake() { waiting ||= requestAnimationFrame(draw) }
  addEventListener('resize', wake)
  still.addEventListener('change', wake)
  canvas.addEventListener('webglcontextlost', () => canvas.remove())
  wake()
}

silk(document.querySelector('canvas'))
