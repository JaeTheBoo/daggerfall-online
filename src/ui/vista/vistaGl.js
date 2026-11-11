// @ts-check
// The vista's renderer: one WebGL2 context, one program, one noise texture, one triangle. It runs wherever it is handed
// a canvas - in the vista's worker on an OffscreenCanvas, or on the page's thread - and owns everything it makes.
import { VISTA_VS, VISTA_FS } from './vistaShader.js';
import { vistaLayout, vistaClock, vistaNoise, NOISE_TILE } from './vistaLayout.js';
import { compiledPass, buildProgram, releasePrograms } from '../../render/glProgram.js';

/** The uniforms the scene reads, every one set by `frame` or on a new size. */
export const VISTA_UNIFORMS = Object.freeze([
  'uRes',
  'uTime',
  'uPar',
  'uDrift',
  'uDrift2',
  'uShip',
  'uNoise',
  'uHz',
  'uIsle',
  'uMasser',
  'uSecunda',
  'uHead',
  'uShipRow',
  'uFg',
]);

/** A real WebGL2 context, or null - a stand-in that only looks like one (a test's canvas) is not one. */
function webgl2(canvas) {
  const Ctx = globalThis.WebGL2RenderingContext;
  if (typeof Ctx !== 'function') return null;
  let gl = null;
  try {
    gl = canvas.getContext('webgl2', {
      alpha: false,
      antialias: false,
      depth: false,
      stencil: false,
      premultipliedAlpha: false,
      preserveDrawingBuffer: false,
      powerPreference: 'low-power',
    });
  } catch {
    gl = null;
  }
  return gl instanceof Ctx ? gl : null;
}

/**
 * The renderer for `canvas`, or null where the browser gives no WebGL2. `frame` draws the vista at a wall-clock instant
 * and answers whether it drew (false while the driver still compiles, or with the context lost). `failed` holds why
 * the program would not build; a renderer that failed never draws.
 * @param {any} canvas an HTMLCanvasElement or an OffscreenCanvas
 */
export function createVistaRenderer(canvas) {
  const gl = webgl2(canvas);
  if (!gl) return null;
  let res = null; // the GPU objects of the live context
  let failed = /** @type {string|null} */ (null);
  let lost = false;
  let size = [canvas.width, canvas.height];

  const build = () => {
    const vao = gl.createVertexArray();
    const tex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, NOISE_TILE, NOISE_TILE, 0, gl.RGBA, gl.UNSIGNED_BYTE, vistaNoise());
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.REPEAT);
    const pass = compiledPass(
      gl,
      [[VISTA_VS, VISTA_FS]],
      () => {
        const prog = buildProgram(gl, VISTA_VS, VISTA_FS, 'vista');
        const loc = Object.fromEntries(VISTA_UNIFORMS.map((u) => [u, gl.getUniformLocation(prog, u)]));
        return { prog, loc };
      },
      (e) => {
        failed = String(e?.message ?? e);
      },
    );
    return { vao, tex, pass, laidFor: '' };
  };
  const free = () => {
    if (!res) return;
    const p = res.pass.settled ? res.pass() : null;
    if (p) gl.deleteProgram(p.prog);
    else releasePrograms(gl, [[VISTA_VS, VISTA_FS]]); // a compile still under way
    gl.deleteTexture(res.tex);
    gl.deleteVertexArray(res.vao);
    res = null;
  };
  const onLost = (e) => {
    e.preventDefault();
    lost = true;
    res = null; // the context took its objects with it
  };
  const onRestored = () => {
    lost = false;
    res = build();
    api.onRestored?.();
  };
  canvas.addEventListener?.('webglcontextlost', onLost);
  canvas.addEventListener?.('webglcontextrestored', onRestored);
  res = build();

  const api = {
    gl,
    /** Told when a lost context comes back, so a loop resting on its last frame asks for another. */
    onRestored: /** @type {(() => void) | null} */ (null),
    get failed() {
      return failed;
    },
    /** The context is gone until the browser gives it back: no frame can be drawn. */
    get lost() {
      return lost;
    },
    /** The art grid's size in pixels. */
    size(w, h) {
      size = [Math.max(1, w | 0), Math.max(1, h | 0)];
      if (canvas.width !== size[0]) canvas.width = size[0];
      if (canvas.height !== size[1]) canvas.height = size[1];
    },
    /** @param {number} ms the wall clock @param {readonly number[]} [par] the parallax, -1..1 each way */
    frame(ms, par = [0, 0]) {
      if (lost || failed || !res || gl.isContextLost()) return false;
      const p = res.pass();
      if (!p) return false;
      const [w, h] = size;
      const { prog, loc } = p;
      gl.useProgram(prog);
      const key = `${w}x${h}`;
      if (res.laidFor !== key) {
        const L = vistaLayout(w, h);
        gl.uniform2f(loc.uRes, w, h);
        gl.uniform1f(loc.uHz, L.hz);
        const v3 = (u, v) => gl.uniform3f(u, v[0], v[1], v[2]);
        v3(loc.uIsle, L.isle);
        v3(loc.uMasser, L.masser);
        v3(loc.uSecunda, L.secunda);
        v3(loc.uHead, L.head);
        gl.uniform1f(loc.uShipRow, L.shipRow);
        gl.uniform4f(loc.uFg, L.fg[0], L.fg[1], L.fg[2], L.fg[3]);
        gl.uniform1i(loc.uNoise, 0);
        res.laidFor = key;
      }
      const k = vistaClock(ms);
      gl.uniform1f(loc.uTime, k.time);
      const v4 = (u, v) => gl.uniform4f(u, v[0], v[1], v[2], v[3]);
      v4(loc.uDrift, k.drift);
      v4(loc.uDrift2, k.drift2);
      gl.uniform1f(loc.uShip, k.ship);
      gl.uniform2f(loc.uPar, par[0] || 0, par[1] || 0);
      gl.viewport(0, 0, w, h);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, res.tex);
      gl.bindVertexArray(res.vao);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.bindVertexArray(null);
      return true;
    },
    dispose() {
      canvas.removeEventListener?.('webglcontextlost', onLost);
      canvas.removeEventListener?.('webglcontextrestored', onRestored);
      if (!lost && !gl.isContextLost()) free();
      res = null;
      gl.getExtension('WEBGL_lose_context')?.loseContext();
    },
  };
  return api;
}
