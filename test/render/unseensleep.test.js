// A lantern whose light reaches nothing the frame's camera sees is left as it stands: no pixel of the frame reads its
// maps. These hold that it is left only once its slot holds its own cache, that the caster table still names it, that
// it is brought up to date the frame its light is seen again (its movers drawn, its cache drawn again where its still
// casters changed meanwhile), and that the switch off, a camera that is no perspective, and a lantern in view are as
// they always were.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SHADOW_TUNING, SHADOW_UNSEEN_MARGIN } from '../../src/render/shadowPass.js';
import { EL_LANE } from '../../src/render/enhancedLighting.js';
import { Renderer, WORLD_FRAME } from '../../src/render/renderer.js';

const I = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
/** A perspective camera at the origin (near 0.1), looking down -z (`AHEAD`) or down +z (`BEHIND`: a half turn). */
const P = new Float32Array([2, 0, 0, 0, 0, 2, 0, 0, 0, 0, -1.0002, -1, 0, 0, -0.2, 0]);
const AHEAD = I, BEHIND = new Float32Array([-1, 0, 0, 0, 0, 1, 0, 0, 0, 0, -1, 0, 0, 0, 0, 1]);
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
const mesh = (id) => ({ vao: { id }, buffers: [], bounds: new Float32Array([0, 0, 0, 1]), subMeshes: [{ textureArchive: 1, textureRecord: 1, startIndex: 0, primitiveCount: 1 }] });
const at = (x, y, z) => new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, x, y, z, 1]);
/** Two lanterns of reach 10: one 15 ahead of the camera, one 40 behind it. */
const LIGHTS = () => new Float32Array([0, 1, -15, 10, 0, 1, 40, 10]);

/** A night stage: a still crate and a walker by each lantern. `frame(view, o)` draws one frame and answers the pass's
 *  counts for it; `o.extra` stands a second still crate by the lantern behind, `o.proj` another projection. */
function stage() {
  const r = new Renderer(fakeGl());
  r.setLightingLane(EL_LANE);
  r.textures.set('1_1', { id: 't' });
  r.setLighting(new Float32Array([0.2, 0.2, 0.3]), 0, new Float32Array([1, 1, 1]));
  const sp = r.shadows;
  const crateA = mesh('crate-a'), crateB = mesh('crate-b'), crateB2 = mesh('crate-b2'), walkA = mesh('walk-a'), walkB = mesh('walk-b');
  let step = 0;
  const frame = (view = AHEAD, { extra = false, proj = P, walk = true } = {}) => {
    if (walk) step++;
    r.setPointLights(LIGHTS(), new Float32Array([1, 1, 1]));
    r.beginFrame(proj, view, new Float32Array([0, 1, 0]), WORLD_FRAME);
    r.drawMesh(crateA, at(2, 0, -15), null); r.drawMesh(crateB, at(2, 0, 40), null);
    if (extra) r.drawMesh(crateB2, at(-3, 0, 41), null);
    r.drawMesh(walkA, at(-2 + 0.05 * step, 0, -14), null); r.drawMesh(walkB, at(-2 + 0.05 * step, 0, 39), null);
    r.drawScreenQuad({ id: 'ui' }, { x: 0, y: 0, w: 10, h: 10 });
    const s = sp.stats;
    return { asleep: s.asleep, statics: s.staticFaces, dyn: s.dynFaces, faces: s.facesDrawn };
  };
  return { r, sp, frame };
}
const steady = (run) => {
  const was = { override: SHADOW_TUNING.override, sleep: SHADOW_TUNING.unseenSleep };
  SHADOW_TUNING.override = true;
  try { run(); } finally { SHADOW_TUNING.override = was.override; SHADOW_TUNING.unseenSleep = was.sleep; }
};

test('a lantern out of the camera\'s sight is drawn until its cache stands, then left - its place in the table kept - while the one in sight is drawn every frame', () => steady(() => {
  const { sp, frame } = stage();
  frame();   // records; nothing replayed yet
  const first = frame();
  assert.equal(first.asleep, 0, 'a slot with no cache yet is never left: both are drawn');
  assert.equal(first.statics, 12, 'both caches drawn, the one behind the camera too');
  const runs = [];
  for (let n = 0; n < 6; n++) runs.push(frame());
  assert.ok(runs.slice(1).every((x) => x.asleep === 1), 'the lantern behind is left once its cache stands');
  assert.ok(runs.slice(1).every((x) => x.dyn === 6), 'the walker by the lantern in sight drawn every frame, the other\'s not');
  assert.ok(runs.slice(1).every((x) => x.statics === 0), 'no cache drawn again');
  assert.deepEqual([...sp.casterOf.slice(0, 2)].sort(), [0, 1], 'the table names both lanterns\' slots');
  const behind = sp.casterOf[1] * 4;
  assert.deepEqual([...sp.pointParams.slice(behind, behind + 3)], [0, 1, 40], 'the lantern behind keeps its place in the uniforms');
  assert.ok(SHADOW_UNSEEN_MARGIN > 0);
}));

test('the frame its light is seen again it is brought up to date: its walker drawn, its cache as it was - and drawn again where a still caster came by it meanwhile', () => steady(() => {
  const { frame } = stage();
  for (let n = 0; n < 6; n++) frame();
  assert.equal(frame().asleep, 1);
  // the camera turns: the lantern behind is seen for the first time since its walker took its first step - a still
  // caster of its cache then, a mover now - so its cache is drawn again without it, and its walker over it
  const turned = frame(BEHIND);
  assert.equal(turned.asleep, 1, 'the other one is left now');
  assert.equal(turned.dyn, 6, 'the walker of the seen lantern is drawn the frame it is seen');
  assert.equal(turned.statics, 6, 'its cache drawn again: the walker left it while it was unseen');
  for (let n = 0; n < 3; n++) assert.equal(frame(BEHIND).statics, 0, 'and it stands');
  // turned back and round again with nothing changed by either: each is brought up to date by its walker alone
  for (const view of [AHEAD, BEHIND, AHEAD, BEHIND]) {
    const seen = frame(view);
    assert.deepEqual([seen.asleep, seen.dyn, seen.statics], [1, 6, 0], 'seen again: its walker drawn, its cache as it was');
  }
  // back, and a crate comes to stand by the lantern behind while nobody sees it
  for (let n = 0; n < 4; n++) assert.equal(frame(AHEAD, { extra: true }).statics, 0, 'unseen: its cache is not asked');
  const again = frame(BEHIND, { extra: true });   // (the frame before recorded the crate: the pass replays it now)
  assert.equal(again.statics, 6, 'seen again: its cache drawn with the crate that came');
  assert.equal(frame(BEHIND, { extra: true }).statics, 0, 'and it stands');
}));

test('the switch off, a camera that is no perspective, and a room drawn whole leave no lantern', () => steady(() => {
  SHADOW_TUNING.unseenSleep = false;
  const off = stage();
  for (let n = 0; n < 5; n++) off.frame();
  const run = off.frame();
  assert.equal(run.asleep, 0); assert.equal(run.dyn, 12, 'both walkers every frame');
  SHADOW_TUNING.unseenSleep = true;
  const flat = stage();
  for (let n = 0; n < 5; n++) flat.frame(I, { proj: I });
  assert.equal(flat.frame(I, { proj: I }).asleep, 0, 'a frame handed no perspective reads every lantern');
  const room = stage();
  for (let n = 0; n < 5; n++) { room.r.everyLightCasts?.(); room.frame(); }
  room.r.everyLightCasts?.();
  assert.equal(room.frame().asleep, 0, 'a room drawn whole reads every lamp');
}));

test('a lantern in sight is as it always was: with the switch on and off the same faces are drawn, frame for frame', () => steady(() => {
  const run = (sleep) => {
    SHADOW_TUNING.unseenSleep = sleep;
    const { frame } = stage();
    const out = [];
    for (let n = 0; n < 10; n++) { const x = frame(AHEAD, { walk: n % 3 !== 0 }); out.push([x.dyn, x.statics]); }
    return out;
  };
  const on = run(true), off = run(false);
  // the lantern behind adds its own six faces with the switch off; the one in sight draws the same either way
  assert.deepEqual(on.slice(0, 2), off.slice(0, 2), 'until the caches stand the two are one');
  for (let n = 2; n < 10; n++) {
    assert.ok(off[n][0] === on[n][0] || off[n][0] === on[n][0] + 6, `frame ${n}: the faces of the lantern in sight are the same (${on[n][0]} on, ${off[n][0]} off)`);
    assert.ok(off[n][1] === on[n][1] || off[n][1] === on[n][1] + 6, `frame ${n}: and its cache's (${on[n][1]} on, ${off[n][1]} off)`);
  }
}));
