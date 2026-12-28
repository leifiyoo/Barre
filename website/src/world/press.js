// The printing press: draws the world into plates, then prints them on paper.
import { FRAGMENT, PRINT, SHEET, VERTEX } from './shaders.js'
import { SIZE } from './forms.js'

function build(gl, vertex, fragment) {
  const program = gl.createProgram()
  for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) {
    const shader = gl.createShader(type)
    gl.shaderSource(shader, source)
    gl.compileShader(shader)
    gl.attachShader(program, shader)
  }
  gl.linkProgram(program)
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program))
  const at = {}
  for (let i = gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS) - 1; i >= 0; i--) {
    const { name } = gl.getActiveUniform(program, i)
    at[name] = gl.getUniformLocation(program, name)
  }
  return { program, at }
}

export function press(canvas, more = {}) {
  const gl = canvas.getContext('webgl2', { ...more, antialias: false, alpha: false, powerPreference: 'high-performance' })
  if (!gl) return null
  const world = build(gl, VERTEX, FRAGMENT)
  const print = build(gl, SHEET, PRINT)
  const forms = {}
  const frame = gl.createFramebuffer()
  const plates = [0, 1, 2].map(() => gl.createTexture())
  const depth = gl.createRenderbuffer()
  const shot = gl.createTexture()
  gl.activeTexture(gl.TEXTURE3)
  gl.bindTexture(gl.TEXTURE_2D, shot)
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([255, 255, 255, 255]))
  const sheet = gl.createVertexArray()
  gl.bindVertexArray(sheet)
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW)
  gl.enableVertexAttribArray(0)
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0)

  return {
    /** Keeps a form under a name. */
    keep(name, mesh) {
      const vao = gl.createVertexArray()
      gl.bindVertexArray(vao)
      gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer())
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(mesh), gl.STATIC_DRAW)
      ;[[3, 0], [3, 3], [2, 6], [1, 8], [1, 9]].forEach(([size, offset], n) => {
        gl.enableVertexAttribArray(n)
        gl.vertexAttribPointer(n, size, gl.FLOAT, false, SIZE * 4, offset * 4)
      })
      forms[name] = { vao, count: mesh.length / SIZE }
    },
    picture(image) {
      gl.activeTexture(gl.TEXTURE3)
      gl.bindTexture(gl.TEXTURE_2D, shot)
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image)
      gl.generateMipmap(gl.TEXTURE_2D)
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR)
      const sharp = gl.getExtension('EXT_texture_filter_anisotropic')
      if (sharp) gl.texParameterf(gl.TEXTURE_2D, sharp.TEXTURE_MAX_ANISOTROPY_EXT, 8)
    },
    size(width, height) {
      if (canvas.width === width && canvas.height === height) return
      ;[canvas.width, canvas.height] = [width, height]
      gl.bindFramebuffer(gl.FRAMEBUFFER, frame)
      plates.forEach((plate, n) => {
        gl.activeTexture(gl.TEXTURE0 + n)
        gl.bindTexture(gl.TEXTURE_2D, plate)
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, null)
        for (const side of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, side, gl.CLAMP_TO_EDGE)
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR)
        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + n, gl.TEXTURE_2D, plate, 0)
      })
      gl.bindRenderbuffer(gl.RENDERBUFFER, depth)
      gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, width, height)
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depth)
      gl.drawBuffers([0, 1, 2].map((n) => gl.COLOR_ATTACHMENT0 + n))
    },
    /** `cast` lists what to draw, `eye` is the camera and `plate` the inks. */
    pull({ cast, eye, from, lens, time, far, plate, gap, px, slip, thump }) {
      gl.viewport(0, 0, canvas.width, canvas.height)
      gl.bindFramebuffer(gl.FRAMEBUFFER, frame)
      gl.enable(gl.DEPTH_TEST)
      gl.clearColor(0, 0, 0, 0)
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT)
      gl.useProgram(world.program)
      const u = world.at
      gl.uniformMatrix3fv(u.eye, false, eye)
      gl.uniform3fv(u.from, from)
      gl.uniform2fv(u.lens, lens)
      gl.uniform1f(u.time, time)
      gl.uniform1f(u.far, far)
      gl.uniform1f(u.gap, gap)
      gl.uniform1i(u.shot, 3)
      for (const { form, at, turn, scale = 1, flap = 0, kind = 0 } of cast) {
        gl.uniformMatrix3fv(u.turn, false, turn)
        gl.uniform3fv(u.at, at)
        gl.uniform1f(u.scale, scale)
        gl.uniform1f(u.flap, flap)
        gl.uniform1f(u.kind, kind)
        gl.bindVertexArray(forms[form].vao)
        gl.drawArrays(gl.TRIANGLES, 0, forms[form].count)
      }
      gl.bindFramebuffer(gl.FRAMEBUFFER, null)
      gl.disable(gl.DEPTH_TEST)
      gl.useProgram(print.program)
      const q = print.at
      gl.uniform1i(q.ink, 0)
      gl.uniform1i(q.shape, 1)
      gl.uniform1i(q.color, 2)
      gl.uniform3fv(q.paper, plate[0])
      gl.uniform3fv(q.main_, plate[1])
      gl.uniform3fv(q.spot, plate[2])
      gl.uniform2fv(q.slip, slip)
      gl.uniform2fv(q.lens, lens)
      gl.uniformMatrix3fv(q.eye, false, eye)
      gl.uniform1f(q.gap, gap)
      gl.uniform1f(q.px, px)
      gl.uniform1f(q.time, time)
      gl.uniform3fv(q.thump, thump)
      gl.bindVertexArray(sheet)
      gl.drawArrays(gl.TRIANGLES, 0, 3)
    },
  }
}
