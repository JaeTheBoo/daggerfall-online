// Under Steady shadows the far sun cascade is drawn once in a few frames and its map kept between, with the matrix it
// was drawn with. These hold when it is kept, when it is drawn at once (the eye gone far, the sun turned, the origin
// shifted, never drawn), that the two near cascades are drawn every frame, and that the map's box always covers what
// a frame can read from it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SHADOW_TUNING, SHADOW_CASCADES, SHADOW_FAR_HOLD_FRAMES, SHADOW_FAR_HOLD_MOVE, SHADOW_FAR_HOLD_TURN, sunTexelWorld } from '../../src/render/shadowPass.js';
import { EL_LANE } from '../../src/render/enhancedLighting.js';
import { Renderer, WORLD_FRAME } from '../../src/render/renderer.js';

const I = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
function fakeGl() {
  let ids = 0;
  const consts = { TEXTURE0: 1000, DEPTH_BUFFER_BIT: 256, COLOR_BUFFER_BIT: 16384, DEPTH_ATTACHMENT: 36096, TRIANGLES: 4 };
  const gl = new Proxy({}, {
    get(_, k) {
      if (k in consts) return consts[k];
      if (k === 'getProgramParameter' || k === 'getShaderParameter') return () => true;
      if (k === 'getUniformLocation') return (_p, n) => n;
      if (k === 'getAttribLocation') return () => 0;
      if (k === 'getExtension') return () => null;
      if (typeof k === 'string' && k.startsWith('create')) return () => ({ id: ++ids });
      if (k === 'getParameter') return () => new Float32Array(4);
      if (typeof k === 'string' && k.toUpperCase() === k) return 1;
      return () => {};
    },
  });
  return { getContext: () => gl, clientWidth: 320, clientHeight: 200, width: 320, height: 200 };
}
const mesh = () => ({ vao: { id: 'vao-m' }, buffers: [], subMeshes: [{ textureArchive: 1, textureRecord: 1, startIndex: 0, primitiveCount: 1 }] });
const eyeAt = (x) => new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, -x, 0, 0, 1]);
const SUN = new Float32Array([0.3, 0.8, 0.2]);
const FAR = SHADOW_CASCADES.length - 1;

/** A renderer on the lane under a sun, and `frame(x, sun, second)`: one frame with the eye at x (a second caster drawn
 *  in it, asked), answering how many cascades that frame's shadow pass drew. */
function stage() {
  const r = new Renderer(fakeGl());
  r.setLightingLane(EL_LANE);
  r.textures.set('1_1', { id: 't' });
  r.setLighting(new Float32Array([0.5, 0.5, 0.5]), 0.55, new Float32Array([1, 1, 1]));
  const M = mesh();
  const M2 = mesh();
  const frame = (x = 0, sun = SUN, second = false) => {
    r.beginFrame(I, eyeAt(x), sun, WORLD_FRAME);
    r.drawMesh(M, I, null);
    if (second) r.drawMesh(M2, new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 5, 0, 0, 1]), null);
    r.drawScreenQuad({ id: 'ui' }, { x: 0, y: 0, w: 10, h: 10 });
    return r.shadows.stats.cascadesDrawn;
  };
  return { r, sp: r.shadows, frame };
}
const steady = (run) => {
  const was = { override: SHADOW_TUNING.override, farHold: SHADOW_TUNING.farHold };
  SHADOW_TUNING.override = true;
  try { run(); } finally { SHADOW_TUNING.override = was.override; SHADOW_TUNING.farHold = was.farHold; }
};

test('the hold\'s numbers: a few frames, and a move the far map\'s box always covers', () => {
  assert.ok(SHADOW_FAR_HOLD_FRAMES >= 2 && SHADOW_FAR_HOLD_FRAMES <= 6, 'a few frames: a mover\'s far shadow lags it by a texel or two');
  // the last point read from the far map is 0.9 of its radius from this frame's eye, a kernel's two texels and a snap's one more
  const radius = SHADOW_CASCADES[FAR];
  for (const scale of [1, 4]) assert.ok(0.9 * radius * scale + SHADOW_FAR_HOLD_MOVE * scale + 4 * sunTexelWorld(FAR, scale) < radius * scale, `the box covers the read at scale ${scale}`);
  assert.ok(SHADOW_FAR_HOLD_TURN > 0 && SHADOW_FAR_HOLD_TURN < 0.01, 'a sun turned by a fraction of a degree is drawn afresh');
});

test('standing under Steady shadows: the far cascade once in the hold\'s frames, the near two every frame, the kept matrix its own', () => steady(() => {
  const { sp, frame } = stage();
  frame(); // records; nothing replayed yet
  assert.equal(frame(), 3, 'the first replay draws all three: the far one was never drawn');
  const drawnWith = [...sp.sunVP[FAR]];
  const runs = [];
  for (let n = 0; n < 3 * SHADOW_FAR_HOLD_FRAMES; n++) runs.push(frame());
  assert.ok(runs.every((c) => c === 2 || c === 3), 'the near two are drawn every frame');
  assert.equal(runs.filter((c) => c === 3).length, 3, 'the far one once in the hold');
  for (let n = 0; n < runs.length; n++) assert.equal(runs[n], (n + 1) % SHADOW_FAR_HOLD_FRAMES === 0 ? 3 : 2, `frame ${n}`);
  assert.deepEqual([...sp.sunVP[FAR]], drawnWith, 'standing, every draw is from the same matrix');
}));

test('the far map is drawn at once when the eye has gone past the hold\'s move, and keeps its matrix short of it', () => steady(() => {
  const { sp, frame } = stage();
  frame(); frame();
  // a walk inside the move: kept, on the matrix it was drawn with, while the near cascade follows the eye
  assert.equal(frame(SHADOW_FAR_HOLD_MOVE * 0.5), 2, 'kept');
  assert.notDeepEqual([...sp.sunVP[FAR]], [...sp._sunVPNew[FAR]], 'kept: the far matrix is the drawn frame\'s');
  assert.deepEqual([...sp.sunVP[0]], [...sp._sunVPNew[0]], 'the near matrix is this frame\'s');
  // past the move: drawn now, about this eye
  assert.equal(frame(SHADOW_FAR_HOLD_MOVE * 1.5), 3, 'drawn at once');
  assert.deepEqual([...sp.sunVP[FAR]], [...sp._sunVPNew[FAR]], 'drawn: the far matrix is this frame\'s');
  // and the hold is measured from that draw: a flight of more than the move a frame draws it every frame
  for (let n = 1; n <= 4; n++) assert.equal(frame(SHADOW_FAR_HOLD_MOVE * (1.5 + 1.25 * n)), 3, `flight frame ${n}`);
}));

test('the far map is drawn at once when the sun has turned, the origin has shifted, or a value is not a number', () => steady(() => {
  const { r, sp, frame } = stage();
  frame(); frame();
  assert.equal(frame(), 2, 'kept');
  const turned = new Float32Array([0.3 + 0.01, 0.8, 0.2]);
  assert.equal(frame(0, turned), 3, 'a turned sun: drawn at once');
  assert.equal(frame(0, turned), 2, 'and kept from there');
  r.shadowOriginShift([100, 0, 0]);
  assert.equal(frame(), 3, 'a shifted origin: drawn at once');
  assert.equal(frame(), 2, 'kept');
  sp._farAt[0] = NaN;
  assert.equal(frame(), 3, 'a NaN is never a hold');
}));

test('a caster come or gone draws the far map at once, and the hold is the same with the sun\'s candidate lists off', () => steady(() => {
  const { frame } = stage();
  frame(); frame();
  assert.equal(frame(0, SUN, true), 2, 'kept: the pass replays the frame before, which drew one caster');
  assert.equal(frame(0, SUN, true), 3, 'the second caster is in the records now: drawn at once');
  assert.equal(frame(0, SUN, true), 2, 'and kept, of two');
  assert.equal(frame(), 2, 'kept: the frame before still drew two');
  assert.equal(frame(), 3, 'one gone: drawn at once');
  assert.equal(frame(), 2, 'kept, of one');
  const was = SHADOW_TUNING.sunPrepass;
  SHADOW_TUNING.sunPrepass = false;
  try {
    assert.equal(frame(), 2, 'kept: counted by the walk, the same count');
    assert.equal(frame(0, SUN, true), 2, 'kept still (the far map is three frames old)');
    assert.equal(frame(0, SUN, true), 3, 'the second caster, counted by the walk: drawn at once');
    const runs = [];
    for (let n = 0; n < 2 * SHADOW_FAR_HOLD_FRAMES; n++) runs.push(frame(0, SUN, true));
    assert.equal(runs.filter((c) => c === 3).length, 2, 'and once in the hold from there');
  } finally { SHADOW_TUNING.sunPrepass = was; }
}));

test('the hold\'s off arm draws every cascade every frame, and off Steady shadows the far cascade keeps its own schedule', () => {
  steady(() => {
    SHADOW_TUNING.farHold = 1;
    const { frame } = stage();
    frame(); frame();
    for (let n = 0; n < 6; n++) assert.equal(frame(), 3, `frame ${n}`);
  });
  const was = SHADOW_TUNING.override;
  SHADOW_TUNING.override = false;
  try {
    const { sp, frame } = stage();
    frame(); frame();
    for (let n = 0; n < 6; n++) { const drew = frame(); assert.equal(drew, sp.frameNo % 2 === 0 ? 3 : 2, `frame ${sp.frameNo}`); }
  } finally { SHADOW_TUNING.override = was; }
});
