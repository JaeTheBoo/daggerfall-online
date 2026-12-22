// @ts-check
// The title screen's landscape: the continent and its sea from high over Tamriel (introCue.js titleCamera), drawn once
// the continent's field is built and again on a resize, never every frame. Data-free: the field is the authored
// Tamriel (introTamriel.js), built off the page's thread (introBuild.js). One multisampled scene, then a last pass for
// the bloom, the grade and the grain.
import { multiply, perspective, lookAt } from '../../world/mat4.js';
import { titleCamera, TITLE_ATMOSPHERE } from './introCue.js';
import { loseGlContext, onPageGone } from '../../render/glRelease.js';
import { startPrograms, buildProgram, releasePrograms } from '../../render/glProgram.js';
import { startFieldBuild } from './introBuild.js';
import { UNIT_M, BYTE_M, SHORE, IMPERIAL_CITY_AT, RIVER_SEGMENTS, CITY_POINTS } from './introTamriel.js';
import { PICTURE_W, PICTURE_H } from '../../world/tamriel/tamrielFrame.js';
import * as S from './introShaders.js';

/** The most pixels the scene is drawn at: a large screen is drawn smaller and scaled up. */
const MAX_PIXELS = 900000;
/** The largest the scene is drawn over the screen's own pixels. */
const MAX_SCALE = 1.25;
/** How far the land's heights are drawn over their true scale at the view's height: a continent seen whole is flat. */
const HEIGHT_EXAGGERATION = 8;
/** The sea's plane reaches this many times the view's height each way, past every edge of the frame. */
const SEA_REACH = 12;
/** The sea's level under the shore (metres, before the exaggeration). */
const SEA_LEVEL = -25;
/** The continent's grid: columns and rows of the field it samples. */
const CONTINENT_COLUMNS = 640,
  CONTINENT_ROWS = 400;
/** The shaders' arrays: at most this many river segments and cities. */
const MAX_RIVERS = 32,
  MAX_CITIES = 80;

/**
 * One reusable grid of unit squares, its vertices 0..1 a side; Uint32 indices are native in the game's WebGL2 target.
 * @param {number} [columns]
 * @param {number} [rows]
 * @returns {{ vertices: Float32Array, indices: Uint32Array }}
 */
export function introTerrainGrid(columns = 256, rows = 160) {
  const vertices = new Float32Array((columns + 1) * (rows + 1) * 2);
  for (let y = 0; y <= rows; y++)
    for (let x = 0; x <= columns; x++) {
      const i = (y * (columns + 1) + x) * 2;
      vertices[i] = x / columns;
      vertices[i + 1] = y / rows;
    }
  const indices = new Uint32Array(columns * rows * 6);
  let n = 0;
  for (let y = 0; y < rows; y++)
    for (let x = 0; x < columns; x++) {
      const a = y * (columns + 1) + x,
        b = a + columns + 1;
      indices.set([a, b, a + 1, a + 1, b, b + 1], n);
      n += 6;
    }
  return { vertices, indices };
}

/** The rivers, as the continent's shader takes them. */
const RIVERS = new Float32Array(MAX_RIVERS * 4);
RIVER_SEGMENTS.slice(0, MAX_RIVERS).forEach((segment, i) => RIVERS.set(segment, i * 4));
/** The cities, as the continent's shader takes them. */
const CITIES = new Float32Array(MAX_CITIES * 2);
CITY_POINTS.slice(0, MAX_CITIES).forEach((point, i) => CITIES.set(point, i * 2));

/**
 * The landscape on `canvas`, or null where WebGL2 is missing or fails. `mapReady` answers whether the continent came in;
 * `render` draws the view at a CSS size; `project` places a point of the land on the last drawing.
 * @param {HTMLCanvasElement} canvas
 * @param {{ build?: typeof startFieldBuild }} [options] the tests' stand-in for the field's build
 */
export function createIntroLandscape(canvas, { build = startFieldBuild } = {}) {
  const gl = canvas.getContext('webgl2', { alpha: false, antialias: false, powerPreference: 'high-performance' });
  if (!gl) return null;
  const allocations = [];
  let disposed = false,
    job = null,
    programs = null;
  const own = (value, release) => {
    allocations.push(() => release.call(gl, value));
    return value;
  };
  // compiled beside the page's first frames (KHR_parallel_shader_compile, render/glProgram.js), taken when done
  /** @type {Record<string, [string, string]>} */
  const SOURCES = {
    continent: [S.CONTINENT_VERTEX, S.CONTINENT_FRAGMENT],
    ocean: [S.PLANE_VERTEX, S.OCEAN_FRAGMENT],
    post: [S.FULLSCREEN, S.POST_FRAGMENT],
  };
  const pairs = Object.values(SOURCES);
  const dispose = () => {
    if (disposed) return;
    disposed = true;
    job?.dispose();
    if (!programs) releasePrograms(gl, pairs);
    for (const release of allocations.reverse()) release();
    allocations.length = 0;
    unseat();
    loseGlContext(gl); // its multisampled buffer goes now, not when the collector reaches the canvas
  };
  const unseat = onPageGone(dispose);
  try {
    const compiled = startPrograms(gl, pairs);
    const takePrograms = () => {
      const out = {};
      for (const [name, [vertex, fragment]] of Object.entries(SOURCES)) {
        const program = own(buildProgram(gl, vertex, fragment, `title ${name}`), gl.deleteProgram);
        const locations = new Map();
        const uniform = (key) => {
          if (!locations.has(key)) locations.set(key, gl.getUniformLocation(program, key));
          return locations.get(key);
        };
        out[name] = { program, u: uniform };
      }
      return out;
    };
    const nextFrame = (callback) =>
      globalThis.requestAnimationFrame && !globalThis.document?.hidden
        ? globalThis.requestAnimationFrame(callback)
        : setTimeout(callback, 32);
    const programsReady = new Promise((resolve) => {
      const poll = () => {
        if (disposed) return resolve(false);
        if (!compiled()) return void nextFrame(poll);
        try {
          programs = takePrograms();
          resolve(true);
        } catch (error) {
          console.warn('[title] landscape unavailable:', error.message);
          dispose();
          resolve(false);
        }
      };
      poll();
    });

    const empty = own(gl.createVertexArray(), gl.deleteVertexArray);
    const continentGrid = (() => {
      const grid = introTerrainGrid(CONTINENT_COLUMNS, CONTINENT_ROWS);
      const vao = own(gl.createVertexArray(), gl.deleteVertexArray);
      gl.bindVertexArray(vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, own(gl.createBuffer(), gl.deleteBuffer));
      gl.bufferData(gl.ARRAY_BUFFER, grid.vertices, gl.STATIC_DRAW);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, own(gl.createBuffer(), gl.deleteBuffer));
      gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, grid.indices, gl.STATIC_DRAW);
      gl.bindVertexArray(null);
      return { vao, count: grid.indices.length };
    })();

    // the frame's targets: a multisampled scene and its resolve, mipmapped for the bloom
    const samples = Math.min(4, gl.getParameter(gl.MAX_SAMPLES) || 0);
    const msFbo = own(gl.createFramebuffer(), gl.deleteFramebuffer),
      msColour = own(gl.createRenderbuffer(), gl.deleteRenderbuffer),
      msDepth = own(gl.createRenderbuffer(), gl.deleteRenderbuffer);
    const resolveFbo = own(gl.createFramebuffer(), gl.deleteFramebuffer),
      sceneTex = own(gl.createTexture(), gl.deleteTexture);
    let targetWidth = 0,
      targetHeight = 0;
    const sizeTargets = (width, height) => {
      if (width === targetWidth && height === targetHeight) return;
      targetWidth = width;
      targetHeight = height;
      gl.bindRenderbuffer(gl.RENDERBUFFER, msColour);
      gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, gl.RGBA8, width, height);
      gl.bindRenderbuffer(gl.RENDERBUFFER, msDepth);
      gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, gl.DEPTH_COMPONENT24, width, height);
      gl.bindFramebuffer(gl.FRAMEBUFFER, msFbo);
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.RENDERBUFFER, msColour);
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, msDepth);
      gl.bindTexture(gl.TEXTURE_2D, sceneTex);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, width, height, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.bindFramebuffer(gl.FRAMEBUFFER, resolveFbo);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, sceneTex, 0);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    };

    const texture = (width, height, internal, format, data) => {
      const tex = own(gl.createTexture(), gl.deleteTexture);
      gl.bindTexture(gl.TEXTURE_2D, tex);
      gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1);
      gl.texImage2D(gl.TEXTURE_2D, 0, internal, width, height, 0, format, gl.UNSIGNED_BYTE, data);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.generateMipmap(gl.TEXTURE_2D);
      return tex;
    };

    /** @type {{ rgba: WebGLTexture, border: WebGLTexture } | null} */
    let field = null;
    job = build();
    const fieldReady = job.field
      .then((built) => {
        if (disposed) return false;
        field = {
          rgba: texture(built.w, built.h, gl.RGBA8, gl.RGBA, built.rgba),
          border: texture(built.w, built.h, gl.R8, gl.RED, built.border),
        };
        return true;
      })
      .catch((error) => {
        console.warn('[title] the continent did not build:', error.message);
        return false;
      });
    const mapReady = Promise.all([programsReady, fieldReady]).then(
      ([compiledOk, builtOk]) => compiledOk && builtOk && !disposed,
    );

    const viewProjection = new Float32Array(16);
    const frame = { viewProjection: new Float32Array(16), eye: [0, 0, 0], width: 1, height: 1 };
    const atmosphere = TITLE_ATMOSPHERE;
    const common = (program, eye, time) => {
      gl.uniform3fv(program.u('uEye'), eye);
      gl.uniform3fv(program.u('uSun'), atmosphere.sun);
      gl.uniform3fv(program.u('uSunCol'), atmosphere.sunCol);
      gl.uniform3fv(program.u('uSkyAmb'), atmosphere.skyAmb);
      gl.uniform3fv(program.u('uGroundAmb'), atmosphere.groundAmb);
      gl.uniform1f(program.u('uMist'), atmosphere.mist);
      gl.uniform1f(program.u('uTime'), time);
      gl.uniform1f(program.u('uFogA'), atmosphere.fogA);
      gl.uniform1f(program.u('uFogH'), atmosphere.fogH);
    };

    return {
      mapReady,
      /**
       * The last drawing's projection of a point of the land into the canvas's CSS pixels: [x, y, in front].
       * @param {number[]} point
       * @returns {[number, number, boolean]}
       */
      project(point) {
        const p = [point[0] - frame.eye[0], point[1] - frame.eye[1], point[2] - frame.eye[2]],
          m = frame.viewProjection;
        const x = m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12],
          y = m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13],
          w = m[3] * p[0] + m[7] * p[1] + m[11] * p[2] + m[15];
        if (w <= 0) return [0, 0, false];
        return [((x / w) * 0.5 + 0.5) * frame.width, (0.5 - (y / w) * 0.5) * frame.height, true];
      },
      /**
       * Draw the view at a CSS size. Reduced motion stills the shaders' clock as well.
       * @param {number} width
       * @param {number} height
       * @param {boolean} [reducedMotion]
       */
      render(width, height, reducedMotion = false) {
        if (disposed || !programs || !field || gl.isContextLost()) return;
        const P = programs;
        const scale = Math.min(MAX_SCALE, Math.sqrt(MAX_PIXELS / Math.max(1, width * height)));
        const w = Math.max(1, Math.round(width * scale)),
          h = Math.max(1, Math.round(height * scale));
        if (canvas.width !== w || canvas.height !== h) {
          canvas.width = w;
          canvas.height = h;
        }
        sizeTargets(w, h);
        const aspect = width / height;
        const camera = titleCamera(aspect);
        const eye = camera.eye,
          altitude = Math.max(1, eye[1]);
        const time = reducedMotion ? 0 : atmosphere.time;
        // the view's rotation alone: every pass is drawn camera-relative, so the land's millions of metres keep their precision
        const view = lookAt(
          [0, 0, 0],
          camera.aim.map((v, k) => v - eye[k]),
          [0, 1, 0],
        );
        frame.eye = eye;
        frame.width = width;
        frame.height = height;
        multiply(perspective(camera.fov, aspect, altitude * 0.25, 4e7), view, viewProjection);
        frame.viewProjection.set(viewProjection);

        gl.bindFramebuffer(gl.FRAMEBUFFER, msFbo);
        gl.viewport(0, 0, w, h);
        gl.disable(gl.CULL_FACE);
        gl.disable(gl.BLEND);
        gl.depthMask(true);
        gl.clearColor(0, 0, 0, 1);
        gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
        gl.enable(gl.DEPTH_TEST);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, field.rgba);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D, field.border);
        const fieldUniforms = (program) => {
          gl.uniformMatrix4fv(program.u('uVP'), false, viewProjection);
          common(program, eye, time);
          gl.uniform1i(program.u('uField'), 0);
          gl.uniform1i(program.u('uBorder'), 1);
          gl.uniform2f(program.u('uUnits'), PICTURE_W, PICTURE_H);
          gl.uniform2f(program.u('uIC'), IMPERIAL_CITY_AT[0], IMPERIAL_CITY_AT[1]);
          gl.uniform1f(program.u('uUnitM'), UNIT_M);
          gl.uniform1f(program.u('uByteM'), BYTE_M);
          gl.uniform1f(program.u('uExag'), HEIGHT_EXAGGERATION);
          gl.uniform1f(program.u('uShore'), SHORE);
          gl.uniform1f(program.u('uClouds'), atmosphere.clouds);
        };
        // the sea first, a plane past every edge of the frame
        gl.useProgram(P.ocean.program);
        fieldUniforms(P.ocean);
        gl.uniform1f(P.ocean.u('uAltitude'), SEA_LEVEL * HEIGHT_EXAGGERATION);
        gl.uniform1f(P.ocean.u('uHalfSize'), altitude * SEA_REACH);
        gl.bindVertexArray(empty);
        gl.drawArrays(gl.TRIANGLES, 0, 6);
        // the land over it
        gl.useProgram(P.continent.program);
        fieldUniforms(P.continent);
        gl.uniform4fv(P.continent.u('uRivers'), RIVERS);
        gl.uniform1i(P.continent.u('uRiverCount'), Math.min(MAX_RIVERS, RIVER_SEGMENTS.length));
        gl.uniform2fv(P.continent.u('uCities'), CITIES);
        gl.uniform1i(P.continent.u('uCityCount'), Math.min(MAX_CITIES, CITY_POINTS.length));
        gl.uniform1f(P.continent.u('uBorders'), atmosphere.borders);
        gl.uniform1f(P.continent.u('uMarker'), atmosphere.marker);
        gl.bindVertexArray(continentGrid.vao);
        gl.drawElements(gl.TRIANGLES, continentGrid.count, gl.UNSIGNED_INT, 0);

        // resolve, the bloom's mips, and the last pass to the screen
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER, msFbo);
        gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, resolveFbo);
        gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
        gl.bindFramebuffer(gl.FRAMEBUFFER, null);
        gl.bindTexture(gl.TEXTURE_2D, sceneTex);
        gl.generateMipmap(gl.TEXTURE_2D);
        gl.viewport(0, 0, w, h);
        gl.disable(gl.DEPTH_TEST);
        gl.useProgram(P.post.program);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D, sceneTex);
        gl.uniform1i(P.post.u('uScene'), 0);
        gl.uniform2f(P.post.u('uRes'), w, h);
        gl.uniform1f(P.post.u('uTime'), time);
        gl.uniform1f(P.post.u('uWarm'), atmosphere.warm);
        gl.bindVertexArray(empty);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
        gl.bindVertexArray(null);
      },
      dispose,
    };
  } catch (error) {
    dispose();
    console.warn('[title] landscape unavailable:', error.message);
    return null;
  }
}
