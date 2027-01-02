// @ts-check
// A sky out of one picture of all 360 degrees around, twice as wide as it is high: drawn where nothing nearer has
// drawn, as Unity's Skybox/Panoramic maps it, so a dungeon made in the editor has the sky its maker saw. Fog and light
// never touch it: it is infinitely far away.
import { buildProgram } from './glProgram.js';
import { SD_SKY_VS, sdSkyBasisInto } from './superDungeon/sdSky.js';

export const PANORAMA_FS = `#version 300 es
precision highp float;
in vec3 vRay;
uniform sampler2D uPanorama;
out vec4 outColor;
const float PI = 3.14159265358979;
void main() {
  vec3 ray = normalize(vRay);
  // the picture's middle column lies toward +x and its top row straight up, as in Unity
  vec2 at = vec2(0.5 - atan(ray.z, ray.x) / (2.0 * PI), acos(clamp(ray.y, -1.0, 1.0)) / PI);
  outColor = vec4(textureLod(uPanorama, at, 0.0).rgb, 1.0);
}`;

/** The pass and the one picture it holds. */
export class PanoramaSky {
  /** @param {WebGL2RenderingContext} gl */
  constructor(gl) {
    this.gl = gl;
    this.program = buildProgram(gl, SD_SKY_VS, PANORAMA_FS, 'panorama sky');
    /** @type {Record<string, WebGLUniformLocation | null>} */
    this.uniforms = {};
    for (const name of ['uRight', 'uUp', 'uFwd', 'uProj', 'uPanorama']) this.uniforms[name] = gl.getUniformLocation(this.program, name);
    this.vao = gl.createVertexArray();
    gl.bindVertexArray(this.vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 8, 0);
    gl.bindVertexArray(null);
    /** @type {WebGLTexture | null} */
    this.picture = null;
    this.basis = { right: new Float32Array(3), up: new Float32Array(3), fwd: new Float32Array(3), lens: new Float32Array(4) };
  }

  /** Takes a decoded picture in place of the one it holds, or lets that one go. @param {TexImageSource | null} image */
  hold(image) {
    const { gl } = this;
    gl.deleteTexture(this.picture);
    this.picture = image && gl.createTexture();
    if (!image) return;
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.picture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, image);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.REPEAT);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.bindTexture(gl.TEXTURE_2D, null);
  }

  /** Draws the sky behind what stands. False with no picture yet. The caller marks a foreign pass where it answers true.
   *  @param {Float32Array} proj @param {Float32Array} view */
  draw(proj, view) {
    if (!this.picture) return false;
    const { gl, uniforms } = this;
    const { right, up, fwd, lens } = sdSkyBasisInto(view, proj, this.basis);
    gl.disable(gl.BLEND);
    gl.disable(gl.CULL_FACE);
    gl.useProgram(this.program);
    gl.uniform3fv(uniforms.uRight, right);
    gl.uniform3fv(uniforms.uUp, up);
    gl.uniform3fv(uniforms.uFwd, fwd);
    gl.uniform4fv(uniforms.uProj, lens);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.picture);
    gl.uniform1i(uniforms.uPanorama, 0);
    gl.depthMask(false);
    gl.enable(gl.DEPTH_TEST);
    gl.depthFunc(gl.LEQUAL); // it lies at the far plane
    gl.bindVertexArray(this.vao);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.bindVertexArray(null);
    gl.depthFunc(gl.LESS);
    gl.depthMask(true);
    gl.enable(gl.CULL_FACE);
    return true;
  }
}
