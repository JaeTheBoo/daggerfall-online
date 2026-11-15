// My sprite on a bench wagon's bench (eotbBench.js, eotbBody.js, eotbSprite.js spriteFor, eotbDressed.js personRecord,
// eotbDressState.js playerDressPerson): in the forge's dress it sits in its seated look - the bench's stopped move while
// the wagon stands, its rolling move while it rolls - faced down the wagon's heading, at the seat's feet, and says its
// fists hold the world's reins. In no dress (the art off, a class skin, the mod's own sets) nothing changes: the sprite
// stands on the footboard as it did. The pictures here are the tests' own.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  BENCH_CYCLE_S, BENCH_TABLES, benchOf, benchTable, stepBenchClock, benchShare, benchForward, benchDressFields, benchFrames, seatedLook,
} from '../../../src/player/eyeOfTheBeholder/eotbBench.js';
import { personRecord, dressedSprite } from '../../../src/player/eyeOfTheBeholder/eotbDressed.js';
import { playerDressPerson } from '../../../src/player/eyeOfTheBeholder/eotbDressState.js';
import { bodyState, createEotbBody } from '../../../src/player/eyeOfTheBeholder/eotbBody.js';
import { spriteFor } from '../../../src/player/eyeOfTheBeholder/eotbSprite.js';
import { FRAME_TIME_ON_FOOT, ORIENTATIONS } from '../../../src/player/eyeOfTheBeholder/eotbBillboard.js';
import { dressedLookArchive } from '../../../src/systems/studioArt/forgeMoves.js';
import { noteBenchTeam } from '../../../src/systems/horse/benchView.js';
import { forgeDriver, noteForgeDriver } from '../../../src/systems/horse/benchDriver.js';
import { dressedLookOf, _resetDressed } from '../../../src/systems/studioArt/forgeDressed.js';
import { personMove } from '../../../src/systems/studioArt/forgePersonLook.js';
import { mirrorTwinOf } from '../../../src/systems/studioArt/forgeMirror.js';
import { createDressing } from '../../../src/systems/studioArt/forgePeople.js';
import { MOBILE_TYPES } from '../../../src/characters/mobile/mobileTypes.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { _resetModSettings, setModSetting } from '../../../src/systems/modSettings.js';
import { benchArchives } from '../../benchLanded.mjs';

const kit = Object.assign([], { [EQUIP_SLOTS.RightHand]: { templateIndex: 120, material: 0 } });
const close = (a, b, eps, msg) => assert.ok(Math.abs(a - b) < eps, `${msg}: ${a} vs ${b}`);
/** The forge move a dressed sprite draws: its look's own record's. */
const animOf = (/** @type {any} */ s) => dressedLookOf(s.archive - 1)?.own?.[s.record]?.anim ?? null;

test('BENCHSPRITE1: the bench a body sits - seated with a team told, its heading and whether it rolls; its table, its rolling clock round a turn at the walk\'s pace, reset while it stands; its facing the seat\'s', () => {
  const team = { kind: 'caravan', yaw: 1.2, steer: 0, moving: true };
  assert.deepEqual(benchOf(true, team), { yaw: 1.2, moving: true });
  assert.equal(benchOf(false, team), null, 'not seated');
  assert.equal(benchOf(true, null), null, 'no team: driving none');
  try {
    noteBenchTeam(team);
    assert.deepEqual(benchOf(true), { yaw: 1.2, moving: true }, 'the cart pool\'s word by default');
    assert.deepEqual(bodyState({ seated: true }).bench, { yaw: 1.2, moving: true }, 'the body\'s state carries it');
    assert.equal(bodyState({ seated: true, riding: true }).bench, null, 'never in the saddle');
    assert.equal(bodyState({}).bench, null, 'off the seat');
  } finally {
    noteBenchTeam(null);
  }
  assert.equal(bodyState({ seated: true }).bench, null, 'no team told');
  assert.deepEqual([benchTable({ moving: false }), benchTable({ moving: true }), benchTable(null)], [BENCH_TABLES.stopped, BENCH_TABLES.rolling, BENCH_TABLES.stopped]);
  assert.equal(BENCH_CYCLE_S, 4 * FRAME_TIME_ON_FOOT, 'four frames at the walk\'s pace');
  let t = 0;
  const frames = [];
  for (let i = 0; i < 8; i++) { frames.push(Math.floor(benchShare(t) * 4)); t = stepBenchClock(t, BENCH_CYCLE_S / 4, true); }
  assert.deepEqual(frames, [0, 1, 2, 3, 0, 1, 2, 3], 'round the turn');
  assert.equal(stepBenchClock(0.7, 0.1, false), 0, 'stopped: back at its start');
  assert.ok(benchShare(BENCH_CYCLE_S) < 1, 'a share under one');
  const f = benchForward({ yaw: Math.PI / 2, moving: false });
  close(f[0], 1, 1e-12, 'its forward (sin, cos)');
  close(f[2], 0, 1e-12, 'its forward (sin, cos)');
});

test('BENCHSPRITE2: the player dressed on the bench - the seated look, both fists on the reins, so the weapons worn as a rider\'s, never a pair nor a torch; off it, the standing look as before', () => {
  const dagger = { templateIndex: 113, material: 0 };
  const slots = Object.assign([], { [EQUIP_SLOTS.RightHand]: { templateIndex: 120, material: 0 }, [EQUIP_SLOTS.LeftHand]: dagger });
  const entity = { gender: 'male', race: 'Breton', faceIndex: 2 };
  const last = { pairRight: slots[EQUIP_SLOTS.RightHand], pairLeft: dagger, pairLast: 'L', leadHand: 'L' };
  const seated = playerDressPerson(entity, slots, { ...last, bench: { yaw: 0, moving: false } }, 0);
  assert.deepEqual([seated.seated, seated.lead, seated.paired, seated.mounted, seated.torch], [true, 'R', false, undefined, undefined]);
  const standing = playerDressPerson(entity, slots, last, 0);
  assert.deepEqual([standing.seated, standing.lead, standing.paired], [undefined, 'L', true], 'off the bench: as it was');
  assert.equal(playerDressPerson(entity, slots, { riding: true, bench: { yaw: 0, moving: false } }, 0).seated, undefined, 'the saddle first');
});

test('BENCHSPRITE3: the seated look draws the bench\'s tables alone, the rolling move at the clock\'s share, over whatever table the body plays; a sprite in no seated look, or in no dress at all, draws as it did', () => {
  _resetDressed();
  try {
    const { standing, seated } = benchArchives(kit);
    assert.equal(seatedLook(seated), true);
    assert.equal(seatedLook(standing), false);
    const look = dressedLookOf(seated);
    assert.equal(look.own[personRecord(look, 'IdleBench', 2)?.record]?.anim, 'benchidle');
    const rolling = personRecord(look, 'MoveBench', 3, { benchAt: 0.6 });
    assert.deepEqual([look.own[rolling.record].anim, look.own[rolling.record].view, rolling.at], ['benchdrive', 3, 0.6]);
    assert.equal(dressedSprite('MoveBench', 3, 0, 1, seated, 488, false, { benchAt: 0.6 }).frame, 2, 'its share\'s frame');
    assert.equal(dressedSprite('Idle', 3, 0, 1, seated, 488, false, { sheathed: true }), null, 'a driver\'s look plays the bench alone');
    assert.deepEqual(benchFrames(seated), [{ dressBench: 'IdleBench', dressBenchAt: 0.5 }, ...[0, 1, 2, 3].map((f) => ({ dressBench: 'MoveBench', dressBenchAt: (f + 0.5) / 4 }))]);
    const worn = { dressed: standing, dressedBase: 488, dressSheathed: true };
    const fields = benchDressFields({ archive: seated, base: 488 }, { moving: true }, BENCH_CYCLE_S * 0.3);
    for (const table of ['Idle', 'IdleMelee', 'IdleSpell', 'AttackMelee']) {
      const s = spriteFor(table, 1, 0, { ...worn, ...fields });
      assert.deepEqual([s.archive, animOf(s), s.frame], [seated + 1, 'benchdrive', 1], `${table}: the bench's rolling move`);
    }
    const stopped = spriteFor('Idle', 1, 0, { ...worn, ...benchDressFields({ archive: seated, base: 488 }, { moving: false }, 0) });
    assert.equal(animOf(stopped), 'benchidle');
    assert.equal(stopped.record, mirrorTwinOf(look, personMove(look, 'benchidle', stopped.view, true)), 'its view, a mirrored one from its twin');
    // off the bench, the seated look composed beside: the standing look's own idle, as before
    assert.deepEqual(spriteFor('Idle', 1, 0, { ...worn, dressedBench: seated, dressedBenchBase: 488 }), spriteFor('Idle', 1, 0, worn));
    assert.equal(animOf(spriteFor('Idle', 1, 0, worn)), 'idle');
    // on the bench with no seated look composed (its strips not landed, the art off): as before
    assert.deepEqual(spriteFor('Idle', 1, 0, { ...worn, dressBench: 'IdleBench', dressBenchAt: 0 }), spriteFor('Idle', 1, 0, worn));
    for (let o = 0; o < ORIENTATIONS; o++) {
      assert.deepEqual(spriteFor('Idle', o, 0, { dressBench: 'MoveBench', dressBenchAt: 0.5 }), spriteFor('Idle', o, 0, {}), `no dress, view ${o}: the set's own`);
      assert.deepEqual(spriteFor('IdleHorse', o, 0, { dressedRide: standing, ...fields }), spriteFor('IdleHorse', o, 0, { dressedRide: standing }), 'the saddle\'s tables never the bench\'s');
    }
  } finally {
    _resetDressed();
  }
});

const settle = () => new Promise((done) => setTimeout(done, 5));
/** My own body over a fake renderer, its art landing at once: standing in `standing`'s dress, seated in `seated`'s
 *  (null: no seated look, as the art off answers). */
async function myBody(standing, seated) {
  const renderer = { uploadTexture() {}, batch: /** @type {any} */ (null), destroyBillboardBatch() {}, drawBillboards() {},
    createBillboardBatch(/** @type {number} */ a, /** @type {string} */ rec, /** @type {any} */ size) { this.batch = { archive: a, rec, size, origin: [0, 0, 0] }; return this.batch; } };
  const dressingOf = (/** @type {number | null} */ archive) => createDressing({ compose: async () => 1,
    archiveOf: () => (archive == null ? null : { archive, base: 488, mobileType: MOBILE_TYPES.Warrior, gender: 'male' }) });
  const dressing = dressingOf(standing), benchDressing = dressingOf(seated);
  const body = createEotbBody({ count: () => 3035, urlFor: (key) => `/art/${key}.png`, decode: async () => ({ width: 4, height: 100, colors: new Uint32Array(400) }), dressing, benchDressing });
  body.attach(renderer, () => ({}));
  await settle();
  body.toggle(true, false);
  const motion = { standing: true, grounded: true, height: 1.8, speed: 0 };
  /** `rounds` of five ticks and a draw, each `dt`; the frames drawn on the way. */
  const frame = async (state, rounds = 3, dt = 1 / 60) => {
    const drawn = [];
    for (let round = 0; round < rounds; round++) {
      for (let tick = 0; tick < 5; tick++) body.tick(dt, { motion, feet: [0, 0.4, 0], yaw: 0, cameraPos: [0, 1.5, -2], ...state });
      body.draw(null, { eye: [0, 1.5, -2], feet: [0, 0.4, 0], yaw: 0 });
      await settle();
      const b = renderer.batch;
      if (b) drawn.push({ archive: b.archive, record: Number(b.rec.split('-')[0]), frame: Number(b.rec.split('-')[1].replace(/\D.*$/, '')) });
    }
    body.tick(0, { motion, feet: [0, 0.4, 0], yaw: 0, cameraPos: [0, 1.5, -2], ...state });
    return { drawn, last: drawn.at(-1), state: body.state() };
  };
  return { frame, firstPerson: (/** @type {boolean} */ fp) => body.toggle(true, fp), drop: () => { dressing.drop(); benchDressing.drop(); } };
}

test('BENCHSPRITE4: my dressed sprite on the bench in third person sits in its seated look at the seat\'s feet, faced down the wagon\'s heading - still while the wagon stands, its rolling move round while it rolls - and says its fists hold the reins; in first person, and stood up, its standing look', async () => {
  _resetModSettings();
  setModSetting('eye-of-the-beholder', 'Enabled', true);
  _resetDressed();
  const bodies = [];
  try {
    const { standing, seated } = benchArchives(kit);
    const me = await myBody(standing, seated);
    bodies.push(me);
    noteBenchTeam({ kind: 'openWagon', yaw: Math.PI / 2, steer: 0, moving: false });
    const still = await me.frame({ seated: true, stopped: true });
    assert.equal(still.last.archive, seated + 1, 'the seated look\'s own moves');
    assert.equal(dressedLookOf(seated).own[still.last.record].anim, 'benchidle', 'stopped: still');
    close(still.state.placed[1], 0.4, 1e-9, 'on the seat\'s feet');
    const face = still.state.lastMoveDirection;
    close(face[0], 1, 1e-9, 'faced down the wagon\'s heading');
    close(face[2], 0, 1e-9, 'faced down the wagon\'s heading');
    assert.equal(forgeDriver(''), true, 'its fists hold the world\'s reins');
    noteBenchTeam({ kind: 'openWagon', yaw: Math.PI / 2, steer: 0, moving: true });
    const rolling = await me.frame({ seated: true, stopped: true }, 8, 0.05);
    const moves = rolling.drawn.slice(1).map((d) => dressedLookOf(seated).own[d.record].anim);
    assert.ok(moves.every((anim) => anim === 'benchdrive'), `rolling: ${moves}`);
    assert.ok(new Set(rolling.drawn.slice(1).map((d) => d.frame)).size >= 3, `round its frames: ${rolling.drawn.map((d) => d.frame)}`);
    me.firstPerson(true);
    const inHead = await me.frame({ seated: true, stopped: true });
    assert.equal(inHead.last.archive, standing + 1, 'in first person the bench\'s own view: the billboard as before');
    assert.equal(forgeDriver(''), false);
    me.firstPerson(false);
    noteBenchTeam(null);
    const afoot = await me.frame({});
    assert.equal(afoot.last.archive, standing + 1, 'stood up: the standing look');
    assert.equal(dressedLookOf(standing).own[afoot.last.record].anim, 'idle');
    assert.equal(forgeDriver(''), false, 'and no driver\'s fists');
  } finally {
    noteBenchTeam(null);
    noteForgeDriver(false);
    for (const b of bodies) b.drop();
    _resetDressed();
    _resetModSettings();
  }
});

test('BENCHSPRITE5: in no seated look nothing changes on the bench - the standing look\'s idle on the footboard, or the set\'s own sprite with no dress at all, faced as before, the Morrowind body\'s reins', async () => {
  _resetModSettings();
  setModSetting('eye-of-the-beholder', 'Enabled', true);
  _resetDressed();
  const bodies = [];
  try {
    const { standing } = benchArchives(kit);
    noteBenchTeam({ kind: 'caravan', yaw: Math.PI / 2, steer: 0, moving: true });
    const unseated = await myBody(standing, null);
    bodies.push(unseated);
    const a = await unseated.frame({ seated: true, stopped: true });
    assert.equal(a.last.archive, standing + 1, 'the standing look');
    assert.equal(dressedLookOf(standing).own[a.last.record].anim, 'idle', 'its idle, still');
    close(a.state.placed[1], 0.4, 1e-9, 'on the footboard');
    assert.notEqual(Math.round(a.state.lastMoveDirection[0]), 1, 'not turned to the wagon\'s heading');
    assert.equal(forgeDriver(''), false);
    const bare = await myBody(null, null);
    bodies.push(bare);
    const b = await bare.frame({ seated: true, stopped: true });
    assert.equal(dressedLookArchive(b.last.archive), null, 'the skin\'s own picture, no dress');
    assert.equal(b.state.table, 'Idle', 'its idle');
    assert.equal(forgeDriver(''), false);
    // the same frames as the same body standing still with no bench at all
    noteBenchTeam(null);
    for (const [body, was] of [[unseated, a], [bare, b]]) {
      const off = await body.frame({ stopped: true });
      assert.deepEqual([off.last, off.state.placed, off.state.table], [was.last, was.state.placed, was.state.table], 'as it is off the bench');
    }
  } finally {
    noteBenchTeam(null);
    noteForgeDriver(false);
    for (const b of bodies) b.drop();
    _resetDressed();
    _resetModSettings();
  }
});
