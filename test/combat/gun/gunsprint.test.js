// A gun carried at a run (src/combat/gun/gunSprint.js): the carry comes up while the body runs on the ground with the
// gun idle and goes down else; it draws past halfway up, a frame a sixth of the stride on the bob's clock; the gun dips
// below the view at the swap and nowhere else; the sprint strip is the forge's record 1 or the shipped file, its canvas
// the anchor, flush in the corner at its own size - and no strip, no carry.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGunSprint, sprintArt, sprintFrameAt, loadGunSprint, SPRINT_STRIPS, SPRINT_DIP, SPRINT_RAISE } from '../../../src/combat/gun/gunSprint.js';

const ART = { records: [{ frames: ['rest'] }, { frames: ['a', 'b'] }], anchor: { x: 1, y: 2, w: 3, h: 4 }, pose: { widthPct: 0.5 },
  sprint: { record: { width: 320, height: 170, frames: [0, 1, 2, 3, 4, 5] }, anchor: { x: 0, y: 0, w: 320, h: 170 },
    unionBox: { x: 0, y: 0, w: 320, h: 170 }, native: { w: 320, h: 170 }, pose: { widthPct: 1, raise: SPRINT_RAISE, offset: 0 } } };

test('GUNSPRINT1 the stride\'s frame: a sixth of the stride each, round and round (mutants: the phase unwrapped; the last frame past the end)', () => {
  assert.deepEqual([0, 1, 2, 3, 4, 5].map((k) => sprintFrameAt((2 * Math.PI * (k + 0.5)) / 6, 6)), [0, 1, 2, 3, 4, 5]);
  assert.equal(sprintFrameAt(2 * Math.PI * 7.25, 6), 1, 'a stride on, the same frame');
  assert.equal(sprintFrameAt(-0.1, 6), 5, 'behind the start, the end');
  assert.equal(sprintFrameAt(NaN, 6), 0);
});

test('GUNSPRINT2 the carry: up at a run on the ground with the gun idle, down else; drawn past halfway, dipped at the swap (mutants: the carry in the air; a shot carried; the dip at the ends)', () => {
  const run = createGunSprint();
  assert.deepEqual(run.shot(ART), { carry: null, frame: 0, dip: 0 }, 'at rest: the gun\'s own hold, undipped');
  for (let i = 0; i < 4; i++) run.step(0.02, { running: true, grounded: true, idle: true, phase: 0 });
  assert.ok(run.weight > 0 && run.weight < 0.5);
  assert.equal(run.shot(ART).carry, null, 'not yet halfway: still the gun\'s own');
  assert.ok(run.shot(ART).dip > 0, 'going down to the swap');
  for (let i = 0; i < 20; i++) run.step(0.02, { running: true, grounded: true, idle: true, phase: (2 * Math.PI * 2.5) / 6 });
  const up = run.shot(ART);
  assert.equal(run.weight, 1);
  assert.equal(up.dip, 0, 'all the way up: undipped');
  assert.equal(up.frame, 2);
  assert.deepEqual(up.carry.anchor, ART.sprint.anchor);
  assert.equal(up.carry.records[0], ART.sprint.record);
  assert.equal(up.carry.muzzle, null, 'a carried gun has no muzzle to fire from');
  run.step(0.05, { running: true, grounded: false, idle: true });
  assert.ok(run.weight < 1, 'in the air it goes down');
  for (let i = 0; i < 20; i++) run.step(0.05, { running: true, grounded: true, idle: false });
  assert.equal(run.weight, 0, 'a shot takes it down');
  const peak = createGunSprint();
  for (let i = 0; i < 10; i++) peak.step(0.01, { running: true, grounded: true, idle: true });
  assert.ok(Math.abs(peak.shot(ART).dip - SPRINT_DIP) < 1e-9, 'deepest at the swap');
  assert.equal(sprintArt({ records: [] }), null, 'no sprint: nothing to carry');
  assert.equal(createGunSprint().shot({ records: [] }).dip, 0, 'and no dip for it');
});

test('GUNSPRINT3 the strip: the forge\'s record 1, else the shipped file; its canvas the anchor, flush at its own size; none when neither is in or the size is wrong (mutants: the firing record asked; any size cut)', async () => {
  const S = SPRINT_STRIPS.thunderlock;
  const asked = [];
  const layer = (r, g, b) => ({ width: S.cellW, height: S.cellH, data: new Uint8ClampedArray(S.cellW * S.cellH * 4).fill(255).map((v, i) => [r, g, b, 255][i % 4]) });
  const ask = (archive, record, frame, name) => { asked.push(`${archive}_${record}-${frame}_${name}`); return layer(frame, 0, 0); };
  const ups = [];
  const renderer = { uploadTexture: (k, key, img) => { ups.push(key); return key; } };
  const got = await loadGunSprint(renderer, 'thunderlock', { ask });
  assert.ok(asked.length && asked.every((a) => a.startsWith('THUNDERLOCK_1-')), `the sprint's record (${asked[0]})`);
  assert.equal(got.record.frames.length, 6);
  assert.deepEqual(got.anchor, { x: 0, y: 0, w: S.cellW, h: S.cellH });
  assert.deepEqual(got.pose, { widthPct: S.cellW / 320, raise: SPRINT_RAISE, offset: 0, designScale: true }, 'laid on the 320 x 200 screen as the forge\'s art is');
  assert.deepEqual(ups.slice(0, 2), ['thunderlock:sprint:0', 'thunderlock:sprint:1']);
  const none = () => null;
  const missing = async () => { throw new Error('no file'); };
  assert.equal(await loadGunSprint(renderer, 'pistolet', { ask: none, fetch: missing }), null, 'no sprint drawn yet');
  const P = SPRINT_STRIPS.pistolet;
  const wrong = await loadGunSprint(renderer, 'pistolet', { ask: none, fetch: async () => new Uint8Array([1]),
    decode: async () => ({ width: P.cellW * 6, height: P.cellH + 1, data: new Uint8ClampedArray(P.cellW * 6 * (P.cellH + 1) * 4) }) });
  assert.equal(wrong, null, 'a strip of another size is refused');
  const shipped = await loadGunSprint(renderer, 'pistolet', { ask: none, fetch: async () => new Uint8Array([1]),
    decode: async () => ({ width: P.cellW * 6, height: P.cellH, data: new Uint8ClampedArray(P.cellW * 6 * P.cellH * 4) }) });
  assert.equal(shipped.record.frames.length, 6, 'the shipped strip, cut');
});
