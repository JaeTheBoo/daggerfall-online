// The carved sea's floors are drawn a pixel at a time, each with its climate's look: four colours, a texture's
// strength, an ambient lift. A frame's floors wear a few climates between them, so a floor sends its look only where
// it differs from the floor before. These hold that every floor is still drawn with its own look in the program, that
// a look equal to the last is not sent again, and that each pass starts from nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { DeepWatersRenderer, samePalette } from '../../src/render/deepWatersRender.js';
import { seafloorPalette } from '../../src/world/deepWater/deepWaterLook.js';

const LOOK = ['uSandColor', 'uMidColor', 'uDeepColor', 'uSwampColor', 'uTextureStrength', 'uAmbientBoost'];
/** A GL that answers everything; a uniform's location is its name. `draws` is what the program held at each draw. */
function recordingGl() {
  const held = new Map(), draws = [], sent = [];
  const gl = new Proxy({}, { get: (t, k) => (k in t ? t[k] : (typeof k === 'string' && /^[A-Z_0-9]+$/.test(k) ? k : (...a) => {
    if (typeof k === 'string' && k.startsWith('uniform')) { held.set(a[0], a.at(-1)); sent.push(a[0]); }
    if (k === 'drawElements') draws.push(Object.fromEntries(LOOK.map((n) => [n, held.get(n)])));
    return ['createVertexArray', 'createProgram', 'createShader', 'createBuffer', 'createTexture'].includes(k) ? {} : k === 'getUniformLocation' ? a[1] : k === 'getProgramParameter' || k === 'getShaderParameter' ? true : null;
  })) });
  return { gl, draws, sent };
}
const stage = () => {
  const rig = recordingGl();
  const renderer = { gl: rig.gl, _proj: new Float32Array(16), _view: new Float32Array(16), _camPos: new Float32Array(3), _dwFog: new Float32Array(20),
    _fogColor: new Float32Array(3), _fogMode: 0, _fogDensity: 0, _fogRange: new Float32Array([0, 1]), markForeignPass() {} };
  return { ...rig, r: new DeepWatersRenderer(renderer) };
};
const FRAME = { sceneTint: [1, 1, 1, 0], columnOn: true, seaY: 34, topColor: [0, 0.3, 0.5, 1], topVision: 18, surfaceScroll: [0, 0], surfaceTexture: {} };
const floor = (climate, { texture = null, strength = 0.4, boost = 1 } = {}) =>
  ({ h: { floor: { vao: {}, count: 6 } }, model: new Float32Array(16), origin: [0, 0, 0], material: { texture, strength, palette: seafloorPalette(climate), ambientBoost: boost } });
const want = (it) => ({ uSandColor: it.material.palette.sand, uMidColor: it.material.palette.mid, uDeepColor: it.material.palette.deep, uSwampColor: it.material.palette.swamp,
  uTextureStrength: it.material.texture ? it.material.strength : 0, uAmbientBoost: it.material.ambientBoost });

test('every floor is drawn with its own look in the program, and a look equal to the last floor\'s is not sent again', () => {
  const { r, draws, sent } = stage();
  const tex = { id: 'sand' };
  // two swamps, a rainforest, a swamp again, a swamp with its texture loaded, a swamp lifted, and two oceans
  const list = [floor(228), floor(228), floor(227), floor(228), floor(228, { texture: tex }), floor(228, { texture: tex, boost: 1.3 }), floor(223), floor(223)];
  assert.notEqual(list[0].material.palette, list[1].material.palette, 'a palette is made anew for each pixel');
  r.drawFloors(list, FRAME);
  assert.equal(draws.length, list.length);
  for (let n = 0; n < list.length; n++) assert.deepEqual(draws[n], want(list[n]), `floor ${n}: its own colours, strength and lift`);
  const count = (name) => sent.filter((s) => s === name).length;
  assert.deepEqual(LOOK.map(count), [4, 4, 4, 4, 3, 3], 'the colours go up where the climate changes; the strength and the lift where they do (on, and off again)');
  assert.equal(count('uModel'), list.length, 'a floor\'s place is its own, every draw');
  assert.equal(count('uPixelOrigin'), list.length);
});

test('each pass starts from nothing: its first floor sends its whole look, whatever the pass before left', () => {
  const { r, draws, sent } = stage();
  r.drawFloors([floor(228)], FRAME);
  const before = sent.length;
  r.drawFloors([floor(228), floor(228)], FRAME);
  const again = sent.slice(before);
  for (const name of LOOK) assert.equal(again.filter((s) => s === name).length, 1, `${name}: once in the second pass`);
  assert.deepEqual(draws.at(-1), want(floor(228)));
});

test('two palettes are the same by their colours, not by the object', () => {
  assert.equal(samePalette(seafloorPalette(228), seafloorPalette(228)), true);
  assert.equal(samePalette(seafloorPalette(228), seafloorPalette(227)), false);
  assert.equal(samePalette(seafloorPalette(228), null), false);
  for (const name of ['sand', 'mid', 'deep', 'swamp']) for (let c = 0; c < 3; c++) {
    const a = seafloorPalette(224), b = seafloorPalette(224);
    b[name] = b[name].map((v, i) => (i === c ? v + 0.01 : v));
    assert.equal(samePalette(a, b), false, `one channel of one colour is enough (${name} ${c})`);
  }
});
