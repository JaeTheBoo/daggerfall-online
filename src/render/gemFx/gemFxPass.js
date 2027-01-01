// @ts-check
// Draws what the gem effects' painter holds: pictures out of one atlas of palette indices, each through a table of
// colours, then the clear ones and the faces of the crystal shields. A picture's edge is hard and it writes its depth, as
// a flat of the game does, so nothing needs sorting. Fogged by the renderer's one fog block.
import { FOG_GLSL } from '../fogGlsl.js';
import { buildProgram } from '../glProgram.js';
import { FACE_FLOATS, PICTURE_FLOATS } from './gemPainter.js';

const HEAD = `#version 300 es
precision highp float;
precision highp int;
`;
const FOG_UNIFORMS = `uniform int uFogMode;
uniform float uFogDensity;
uniform vec2 uFogRange;
uniform vec3 uCamPos;
${FOG_GLSL}`;

const PICTURE_VS = `${HEAD}layout(location = 0) in vec2 aCorner;   // 0..1, from the picture's top left
layout(location = 1) in vec4 iMiddle;    // its middle, and the metres in front of it that it hides
layout(location = 2) in vec4 iShape;     // width, height, turn, stance
layout(location = 3) in vec4 iBox;       // its box in the atlas, in pixels
layout(location = 4) in vec4 iDress;     // colour row, broken up, clear, lit
layout(location = 5) in vec4 iHalf;      // half the length of a stretched one
uniform mat4 uViewProj;
uniform vec3 uEye;
uniform vec3 uRight;
uniform vec3 uUp;
out vec2 vTexel;
out vec3 vWorld;
flat out vec4 vBox;
flat out vec4 vDress;
void main() {
  vec3 middle = iMiddle.xyz;
  vec3 toEye = uEye - middle;
  vec2 corner = vec2(aCorner.x - 0.5, 0.5 - aCorner.y);
  vec3 place;
  if (iShape.w > 1.5) {
    vec3 side = cross(normalize(iHalf.xyz), normalize(toEye));
    float len = length(side);
    place = middle + iHalf.xyz * (corner.x * 2.0) + (len > 1e-3 ? side / len : uUp) * (corner.y * iShape.y);
  } else {
    float c = cos(iShape.z), s = sin(iShape.z);
    vec2 flat_ = corner * iShape.xy;
    vec2 turned = vec2(flat_.x * c + flat_.y * s, flat_.y * c - flat_.x * s);
    place = middle + uRight * turned.x + (iShape.w > 0.5 ? vec3(0.0, 1.0, 0.0) : uUp) * turned.y;
  }
  vTexel = iBox.xy + aCorner * iBox.zw;
  vBox = iBox;
  vDress = iDress;
  vWorld = place;
  gl_Position = uViewProj * vec4(place, 1.0);
  // it hides what stands up to so many metres in front of it, where it is and as big as it is
  vec4 nearer = uViewProj * vec4(place + normalize(toEye) * min(iMiddle.w, length(toEye) * 0.5), 1.0);
  gl_Position.z = nearer.z / nearer.w * gl_Position.w;
}`;

const PICTURE_FS = `${HEAD}in vec2 vTexel;
in vec3 vWorld;
flat in vec4 vBox;
flat in vec4 vDress;
uniform sampler2D uAtlas;
uniform sampler2D uColours;
uniform vec3 uLight;
${FOG_UNIFORMS}
out vec4 outColour;
float grain(vec2 at) { at = fract(at * vec2(123.34, 456.21)); at += dot(at, at + 45.32); return fract(at.x * at.y); }
void main() {
  vec2 low = vec2(min(vBox.x, vBox.x + vBox.z), vBox.y);
  vec2 texel = clamp(floor(vTexel), low, low + vec2(abs(vBox.z), vBox.w) - 1.0);
  int index = int(texelFetch(uAtlas, ivec2(texel), 0).r * 255.0 + 0.5);
  if (index == 0) discard;
  vec4 colour = texelFetch(uColours, ivec2(index, int(vDress.x + 0.5)), 0);
  if (colour.a < 0.5 || grain(texel - low + 0.5) < vDress.y) discard;
  vec3 seen = colour.rgb * (vDress.w > 0.5 ? uLight : vec3(1.0));
  float share = (1.0 - vDress.z) * fogFactorAt(vWorld);
  outColour = vec4(seen * share, share);
}`;

const FACE_VS = `${HEAD}layout(location = 0) in vec3 aPlace;
layout(location = 1) in vec3 aFar;       // how far it is from each of the face's edges, 0..1
layout(location = 2) in vec4 aFill;
layout(location = 3) in vec4 aEdge;
uniform mat4 uViewProj;
out vec3 vFar;
out vec3 vWorld;
out vec4 vFill;
out vec4 vEdge;
void main() {
  vFar = aFar;
  vFill = aFill;
  vEdge = aEdge;
  vWorld = aPlace;
  gl_Position = uViewProj * vec4(aPlace, 1.0);
}`;

const FACE_FS = `${HEAD}in vec3 vFar;
in vec3 vWorld;
in vec4 vFill;
in vec4 vEdge;
uniform float uLinePixels;
${FOG_UNIFORMS}
out vec4 outColour;
void main() {
  vec3 pixels = vFar / max(fwidth(vFar), vec3(1e-6));
  vec4 colour = min(min(pixels.x, pixels.y), pixels.z) < uLinePixels ? vEdge : vFill;
  float share = colour.a * fogFactorAt(vWorld);
  outColour = vec4(colour.rgb * share, share);
}`;

/** The programs, for the warm-up at idle (render/glProgram.js startPrograms). */
export const GEM_FX_PROGRAMS = /** @type {ReadonlyArray<readonly [string, string]>} */ (
  Object.freeze([
    [PICTURE_VS, PICTURE_FS],
    [FACE_VS, FACE_FS],
  ])
);

const UNIFORMS = Object.freeze([
  ...['uViewProj', 'uEye', 'uRight', 'uUp', 'uAtlas', 'uColours', 'uLight', 'uLinePixels'],
  ...['uFogMode', 'uFogDensity', 'uFogRange', 'uCamPos', 'uFocus', 'uJungleHaze'],
]);
/** A shield's edge is one line of the game's own 270-line picture. */
const LINES_OF_THE_PICTURE = 270;
const NO_HAZE = new Float32Array(8);
const FLOAT_BYTES = 4;

/** @param {Float32Array} proj @param {Float32Array} view @param {Float32Array} out */
function multiply(proj, view, out) {
  for (let column = 0; column < 4; column++)
    for (let row = 0; row < 4; row++) {
      let sum = 0;
      for (let part = 0; part < 4; part++) sum += proj[part * 4 + row] * view[column * 4 + part];
      out[column * 4 + row] = sum;
    }
}

export class GemFxPass {
  /** @param {WebGL2RenderingContext} gl @param {import('./gemSprites.js').Sheet} atlas
   *  @param {import('./gemSprites.js').Sheet} colours four bytes a pixel (gemColours.js) */
  constructor(gl, atlas, colours) {
    this.gl = gl;
    const [picture, face] = GEM_FX_PROGRAMS;
    this.picture = this.#program(buildProgram(gl, picture[0], picture[1], 'gem effects'));
    this.face = this.#program(buildProgram(gl, face[0], face[1], 'gem shields'));
    this.atlas = this.#texture(gl.R8, gl.RED, atlas);
    this.atlasShown = atlas;
    this.colours = this.#texture(gl.RGBA8, gl.RGBA, colours);
    this.corners = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, this.corners);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([0, 0, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1]), gl.STATIC_DRAW);
    this.pictures = this.#pictureStream();
    this.clear = this.#pictureStream();
    this.faces = this.#faceStream();
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
    this.viewProj = new Float32Array(16);
  }

  /** @param {WebGLProgram} program */
  #program(program) {
    const at = Object.fromEntries(UNIFORMS.map((name) => [name, this.gl.getUniformLocation(program, name)]));
    return { program, at };
  }

  /** @param {number} inside @param {number} format @param {import('./gemSprites.js').Sheet} picture */
  #texture(inside, format, { width, height, pixels }) {
    const { gl } = this;
    const texture = gl.createTexture();
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
    gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
    gl.texImage2D(gl.TEXTURE_2D, 0, inside, width, height, 0, format, gl.UNSIGNED_BYTE, pixels);
    gl.pixelStorei(gl.UNPACK_ALIGNMENT, 4);
    for (const side of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER])
      gl.texParameteri(gl.TEXTURE_2D, side, gl.NEAREST);
    for (const side of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, side, gl.CLAMP_TO_EDGE);
    gl.bindTexture(gl.TEXTURE_2D, null);
    return texture;
  }

  /** Has the pictures come out of another atlas from now on. @param {import('./gemSprites.js').Sheet} atlas */
  useAtlas(atlas) {
    if (this.atlasShown === atlas) return;
    this.gl.deleteTexture(this.atlas);
    this.atlas = this.#texture(this.gl.R8, this.gl.RED, atlas);
    this.atlasShown = atlas;
  }

  /** A stream of pictures, drawn from one quad. */
  #pictureStream() {
    const { gl } = this;
    const array = gl.createVertexArray();
    const buffer = gl.createBuffer();
    gl.bindVertexArray(array);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.corners);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    for (let slot = 1; slot <= PICTURE_FLOATS / 4; slot++) {
      gl.enableVertexAttribArray(slot);
      const from = (slot - 1) * 4 * FLOAT_BYTES;
      gl.vertexAttribPointer(slot, 4, gl.FLOAT, false, PICTURE_FLOATS * FLOAT_BYTES, from);
      gl.vertexAttribDivisor(slot, 1);
    }
    return { array, buffer };
  }

  /** The stream of the shields' faces. */
  #faceStream() {
    const { gl } = this;
    const array = gl.createVertexArray();
    const buffer = gl.createBuffer();
    gl.bindVertexArray(array);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    let from = 0;
    [3, 3, 4, 4].forEach((size, slot) => {
      gl.enableVertexAttribArray(slot);
      gl.vertexAttribPointer(slot, size, gl.FLOAT, false, FACE_FLOATS * FLOAT_BYTES, from * FLOAT_BYTES);
      from += size;
    });
    return { array, buffer };
  }

  /** Puts a program in use under the frame's camera and fog. @param {{ program: WebGLProgram, at: Record<string, any> }} which
   *  @param {any} frame */
  #use({ program, at }, { proj, view, eye, fog }) {
    const { gl } = this;
    // the hosts mirror their projection, so the screen's right may be the camera's left
    const right = Math.sign(proj[0]);
    gl.useProgram(program);
    gl.uniformMatrix4fv(at.uViewProj, false, this.viewProj);
    gl.uniform3f(at.uEye, eye[0], eye[1], eye[2]);
    gl.uniform3f(at.uRight, view[0] * right, view[4] * right, view[8] * right);
    gl.uniform3f(at.uUp, view[1], view[5], view[9]);
    gl.uniform1i(at.uFogMode, fog?.mode ?? 0);
    gl.uniform1f(at.uFogDensity, fog?.density ?? 0);
    gl.uniform2fv(at.uFogRange, fog?.range ?? [0, 1]);
    gl.uniform3fv(at.uCamPos, fog?.camPos ?? eye);
    gl.uniform4fv(at.uFocus, fog?.focus ?? [0, 0, 0, 0]);
    gl.uniform4fv(at.uJungleHaze, fog?.haze ?? NO_HAZE);
  }

  /** @param {{ array: WebGLVertexArrayObject | null, buffer: WebGLBuffer | null }} stream @param {Float32Array} floats */
  #fill({ array, buffer }, floats) {
    const { gl } = this;
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, floats, gl.STREAM_DRAW);
    gl.bindVertexArray(array);
  }

  /**
   * Draws one frame of the painter's over the finished world, and leaves the renderer's own state behind it.
   * @param {import('./gemPainter.js').GemPainter} painter
   * @param {{ proj: Float32Array, view: Float32Array, eye: ArrayLike<number>, light: ArrayLike<number>, fog: any }} frame
   *   `light` is what the scene lets fall on a flat, red, green and blue
   */
  draw(painter, frame) {
    if (painter.isEmpty) return;
    const { gl } = this;
    const { pictureCount, clearCount, faceCount } = painter;
    multiply(frame.proj, frame.view, this.viewProj);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.disable(gl.CULL_FACE);
    if (pictureCount || clearCount) {
      this.#use(this.picture, frame);
      gl.uniform3f(this.picture.at.uLight, frame.light[0], frame.light[1], frame.light[2]);
      gl.uniform1i(this.picture.at.uAtlas, 0);
      gl.uniform1i(this.picture.at.uColours, 1);
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, this.colours);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, this.atlas);
      this.#drawPictures(this.pictures, painter.pictures, pictureCount);
      gl.depthMask(false);
      this.#drawPictures(this.clear, painter.clear, clearCount);
    }
    gl.depthMask(false);
    if (faceCount) {
      this.#use(this.face, frame);
      gl.uniform1f(this.face.at.uLinePixels, Math.max(1, gl.drawingBufferHeight / LINES_OF_THE_PICTURE));
      this.#fill(this.faces, painter.faces.subarray(0, faceCount * 3 * FACE_FLOATS));
      gl.drawArrays(gl.TRIANGLES, 0, faceCount * 3);
    }
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
    gl.enable(gl.CULL_FACE);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }

  /** @param {{ array: any, buffer: any }} stream @param {Float32Array} floats @param {number} count */
  #drawPictures(stream, floats, count) {
    if (!count) return;
    this.#fill(stream, floats.subarray(0, count * PICTURE_FLOATS));
    this.gl.drawArraysInstanced(this.gl.TRIANGLES, 0, 6, count);
  }

  /** Lets go of everything it made. */
  destroy() {
    const { gl } = this;
    for (const { array, buffer } of [this.pictures, this.clear, this.faces]) {
      gl.deleteVertexArray(array);
      gl.deleteBuffer(buffer);
    }
    gl.deleteBuffer(this.corners);
    for (const texture of [this.atlas, this.colours]) gl.deleteTexture(texture);
    for (const { program } of [this.picture, this.face]) gl.deleteProgram(program);
  }
}
