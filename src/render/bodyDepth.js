// @ts-check
// WHAT THE PAINTED BODY HIDES. A forge picture is a flat card at its feet, square to the camera, but the forge kept how
// deep its body stands at each pixel (systems/studioArt/forgeDepth.js). What hangs on a body or is worn on it (an
// aura's cape, cloak and wings, the Aura Armory's pieces) stands in the world where the body's bones put it
// (forgeBody.js), so each of its fragments is laid on the card along the eye's line and drawn only where the painted
// body there stands no nearer the eye than it. A cape on the back hides behind the chest, a piece on the far arm
// behind the torso, as the picture shows them.
import { FORGE_PX_PER_M, FORGE_ELEVATION, cardForward } from './forgeBody.js';
import { FORGE_DEPTH_STEP_M, FORGE_DEPTH_ZERO, forgeDepthOf } from '../systems/studioArt/forgeDepth.js';

/** How far behind the painted surface a fragment may stand and still be drawn (m): the forge's own law for a point
 *  behind the body (tools/sprite-forge/forgepoints.py HIDE_M). Cloth and pieces are made round a bare body, and armour
 *  stands proud of it by up to a hand: what is worn lies over the armour, and what is behind the torso is hidden. */
export const BODY_DEPTH_SLACK_M = 0.09;
/** How many pictures' depths stay on the GPU: the nearest wearers' frames, a few frames each. */
export const BODY_DEPTH_TEXTURES = 32;

const g = (/** @type {number} */ v) => v.toFixed(8);

/** The test, for a pass that declares `uCamPos`: `bodyHides(p)` whether the wearer's painted body stands nearer the eye
 *  than world point `p`, where the eye sees p over it. False for a wearer whose picture says nothing (uBodyCard.w 0). */
export const BODY_DEPTH_GLSL = `
uniform sampler2D uBodyDepth;   // the wearer's picture's body depth, a byte a texel (forgeDepth.js), top row first
uniform vec4 uBodyCard;         // xyz the card's feet (the picture's bottom middle); w 1 when its depth is read
uniform vec4 uBodyRight;        // xyz the card's right, level; w the picture's metres a pixel
uniform vec3 uBodyFwd;          // the card's normal, level, away from the eye
uniform vec4 uBodyPic;          // xy the picture's size (px); z 1, or -1 drawn mirrored; w its painted feet's row (px)
bool bodyHides(vec3 p) {
  if (uBodyCard.w < 0.5) return false;
  vec3 ray = p - uCamPos;
  float along = dot(ray, uBodyFwd);
  if (along < 1e-4) return false;   // beside or behind the eye
  vec3 q = uCamPos + ray * (dot(uBodyCard.xyz - uCamPos, uBodyFwd) / along);   // where the eye sees p on the card
  float mpp = uBodyRight.w;
  vec2 px = vec2(uBodyPic.x * 0.5 + dot(q - uBodyCard.xyz, uBodyRight.xyz) / mpp * uBodyPic.z, uBodyPic.y - (q.y - uBodyCard.y) / mpp);
  if (px.x < 0.0 || px.y < 0.0 || px.x >= uBodyPic.x || px.y >= uBodyPic.y) return false;
  float b = floor(texelFetch(uBodyDepth, ivec2(px), 0).r * 255.0 + 0.5);
  if (b < 0.5) return false;   // no body painted there
  float lie = (b - ${g(FORGE_DEPTH_ZERO)}) * ${g(FORGE_DEPTH_STEP_M)};   // along the forge eye's line (its metres)
  float rise = (uBodyPic.w - floor(px.y) - 0.5) / ${g(FORGE_PX_PER_M)};   // up its picture
  float level = (lie * ${g(Math.cos(FORGE_ELEVATION))} + rise * ${g(Math.sin(FORGE_ELEVATION))}) * mpp * ${g(FORGE_PX_PER_M)};   // past the card, level (m)
  return level + ${g(BODY_DEPTH_SLACK_M)} < dot(p - uBodyCard.xyz, uBodyFwd);
}
`;

/** The uniforms BODY_DEPTH_GLSL declares. */
export const BODY_DEPTH_UNIFORMS = Object.freeze(['uBodyDepth', 'uBodyCard', 'uBodyRight', 'uBodyFwd', 'uBodyPic']);

/**
 * A wearer's picture as the test reads it - `src` its forge points (forgePoints.js forgeFramePoints': `depth` kept,
 * `w` by `h`, `mpp`, `flip`, `rootY`), `feet` the card's feet, `right` the card's right (level, unit) and `eye` the
 * camera - written into `out`, or null where its depth is not kept yet. Pure but for `out`.
 * @param {any} src @param {ArrayLike<number>} feet @param {ArrayLike<number>} right @param {ArrayLike<number>} eye
 */
export function bodyDepthOf(src, feet, right, eye, out = /** @type {any} */ ({})) {
  const kept = src?.depth;
  if (!kept || !(src.mpp > 0) || kept.width !== src.w || kept.height !== src.h || !feet || !right || !eye) return null;
  out.kept = kept;
  const f = (out.feet ??= [0, 0, 0]),
    r = (out.right ??= [0, 0, 0]),
    n = (out.fwd ??= [0, 0, 0]);
  f[0] = feet[0];
  f[1] = feet[1];
  f[2] = feet[2];
  r[0] = right[0];
  r[2] = right[2];
  cardForward(right, feet, eye, n);
  out.mpp = src.mpp;
  out.w = src.w;
  out.h = src.h;
  out.way = src.flip ? -1 : 1;
  out.rootY = Number.isFinite(src.rootY) ? src.rootY : src.h;
  return out;
}

/** Where the eye sees world point `p` over the picture of `info` (bodyDepthOf's): `[x, y, level]`, its pixel (the
 *  source frame's own) and how far past the card p stands, level (m) - or null where it is seen off the picture or
 *  beside the eye. bodyHides' own laying. Pure but for `out`. */
export function bodySeenAt(/** @type {any} */ info, /** @type {ArrayLike<number>} */ p, /** @type {ArrayLike<number>} */ eye, out = [0, 0, 0]) {
  if (!info) return null;
  const f = info.fwd,
    r = info.right,
    feet = info.feet;
  const rx = p[0] - eye[0],
    ry = p[1] - eye[1],
    rz = p[2] - eye[2],
    along = rx * f[0] + rz * f[2];
  if (along < 1e-4) return null;
  const t = ((feet[0] - eye[0]) * f[0] + (feet[2] - eye[2]) * f[2]) / along;
  const qx = eye[0] + rx * t,
    qy = eye[1] + ry * t,
    qz = eye[2] + rz * t;
  const x = info.w * 0.5 + (((qx - feet[0]) * r[0] + (qz - feet[2]) * r[2]) / info.mpp) * info.way,
    y = info.h - (qy - feet[1]) / info.mpp;
  if (x < 0 || y < 0 || x >= info.w || y >= info.h) return null;
  out[0] = x;
  out[1] = y;
  out[2] = (p[0] - feet[0]) * f[0] + (p[2] - feet[2]) * f[2];
  return out;
}

/** bodyHides' law in JS, for the tests: whether the painted body of `info` (bodyDepthOf's) stands more than
 *  BODY_DEPTH_SLACK_M nearer `eye` than world point `p`, where the eye sees p over it. Pure. */
export function bodyHidesAt(/** @type {any} */ info, /** @type {ArrayLike<number>} */ p, /** @type {ArrayLike<number>} */ eye) {
  const seen = bodySeenAt(info, p, eye);
  if (!seen) return false;
  const level = bodyLevelAt({ depth: info.kept, mpp: info.mpp, rootY: info.rootY, h: info.h }, seen[0], seen[1]);
  return level !== null && level + BODY_DEPTH_SLACK_M < seen[2];
}

/** How far past its card, level, the painted body stands at pixel `x`, `y` of picture `src` (the source frame's own
 *  pixels, as forgeBodyPoint reads them) at its drawn size (m), or null where none is painted. bodyHides' law. Pure. */
export function bodyLevelAt(/** @type {any} */ src, /** @type {number} */ x, /** @type {number} */ y) {
  const kept = src?.depth,
    ix = Math.floor(x),
    iy = Math.floor(y);
  if (!kept || ix < 0 || iy < 0 || ix >= kept.width || iy >= kept.height || !(src.mpp > 0)) return null;
  const lie = forgeDepthOf(kept.depth[iy * kept.width + ix]);
  if (lie === null) return null;
  const rootY = Number.isFinite(src.rootY) ? src.rootY : src.h;
  const rise = (rootY - iy - 0.5) / FORGE_PX_PER_M;
  return (lie * Math.cos(FORGE_ELEVATION) + rise * Math.sin(FORGE_ELEVATION)) * src.mpp * FORGE_PX_PER_M;
}

/** The texture unit a picture's depth is bound on, its own: it holds a depth or nothing, never a texture of another
 *  kind a sampler2D would refuse (WebGL2 has 32 at least; the renderer's own stop at 25). */
export const BODY_DEPTH_UNIT = 26;

/** The pictures' depths on the GPU, a texture a kept frame, the oldest let go past BODY_DEPTH_TEXTURES - one store a
 *  context, shared by the passes. */
class BodyDepthTextures {
  constructor(/** @type {WebGL2RenderingContext} */ gl) {
    this.gl = gl;
    /** @type {Map<any, WebGLTexture>} */
    this.tex = new Map();
    this.bound = false;
  }
  /** A kept frame's texture, made the first time it is asked. */
  of(/** @type {any} */ kept) {
    let t = this.tex.get(kept);
    if (t) {
      this.tex.delete(kept);
      this.tex.set(kept, t);
      return t;
    }
    const gl = this.gl;
    t = /** @type {WebGLTexture} */ (gl.createTexture());
    gl.bindTexture(gl.TEXTURE_2D, t);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.R8, kept.width, kept.height, 0, gl.RED, gl.UNSIGNED_BYTE, kept.depth);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 4);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    this.tex.set(kept, t);
    if (this.tex.size > BODY_DEPTH_TEXTURES) {
      const [oldest, gone] = this.tex.entries().next().value;
      gl.deleteTexture(gone);
      this.tex.delete(oldest);
    }
    return t;
  }
}

/** @type {WeakMap<object, BodyDepthTextures>} */
const stores = new WeakMap();
const storeOf = (/** @type {WebGL2RenderingContext} */ gl) => {
  let s = stores.get(gl);
  if (!s) stores.set(gl, (s = new BodyDepthTextures(gl)));
  return s;
};

/** Hand a bound program the wearer's picture (bodyDepthOf's `info`, or null for none - nothing bound for it). */
export function bindBodyDepth(/** @type {WebGL2RenderingContext} */ gl, /** @type {any} */ U, /** @type {any} */ info) {
  if (!U.uBodyDepth) return;
  gl.uniform1i(U.uBodyDepth, BODY_DEPTH_UNIT);
  if (!info) {
    gl.uniform4f(U.uBodyCard, 0, 0, 0, 0);
    return;
  }
  const s = storeOf(gl),
    t = s.of(info.kept);
  gl.activeTexture(gl.TEXTURE0 + BODY_DEPTH_UNIT);
  gl.bindTexture(gl.TEXTURE_2D, t);
  gl.activeTexture(gl.TEXTURE0);
  s.bound = true;
  gl.uniform4f(U.uBodyCard, info.feet[0], info.feet[1], info.feet[2], 1);
  gl.uniform4f(U.uBodyRight, info.right[0], 0, info.right[2], info.mpp);
  gl.uniform3f(U.uBodyFwd, info.fwd[0], 0, info.fwd[2]);
  gl.uniform4f(U.uBodyPic, info.w, info.h, info.way, info.rootY);
}

/** Let the depth's unit go after a pass that bound one. */
export function releaseBodyDepth(/** @type {WebGL2RenderingContext} */ gl) {
  const s = stores.get(gl);
  if (!s?.bound) return;
  gl.activeTexture(gl.TEXTURE0 + BODY_DEPTH_UNIT);
  gl.bindTexture(gl.TEXTURE_2D, null);
  gl.activeTexture(gl.TEXTURE0);
  s.bound = false;
}
