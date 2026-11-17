// The body's moves on a dressed sprite: which move the body's state shows (eotbMoves.js spriteMoveOf), the motion bag
// and the body's state that carry it, the order the dress lays it over the tables (eotbDressed.js personRecord), where
// its picture stands (a crouch drawn crouched is never sunk, a hang's hands at the lip), the pose's crouch and air on
// the wire, and another player's walker reading the same law off their pose. The pictures here are the tests' own.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { spriteMoveOf, jumpFrameOf, crouchAirPoseOf, bodyMoveLift, JUMP_TOP_SPEED, MOVE_LOOP_S } from '../../../src/player/eyeOfTheBeholder/eotbMoves.js';
import { personRecord, dressedSprite, dressedSpriteLook } from '../../../src/player/eyeOfTheBeholder/eotbDressed.js';
import { createDressState } from '../../../src/player/eyeOfTheBeholder/eotbDressState.js';
import { bodyState, createEotbBody } from '../../../src/player/eyeOfTheBeholder/eotbBody.js';
import { spriteFor } from '../../../src/player/eyeOfTheBeholder/eotbSprite.js';
import { FRAME_TIME_ON_FOOT, STATE_TABLES } from '../../../src/player/eyeOfTheBeholder/eotbBillboard.js';
import { motionBagOf, JUMP_SPEED, GRAVITY, FIXED_DT } from '../../../src/player/motor.js';
import { PARKOUR_HANG_DROP } from '../../../src/player/parkour.js';
import { POSE } from '../../../src/player/climb/climbPose.js';
import { BODY_MOVES } from '../../../src/systems/studioArt/forgeBodyMoves.js';
import { forgeLayerPaths } from '../../../src/systems/studioArt/forgeLayers.js';
import { dressedArchive, _resetDressed } from '../../../src/systems/studioArt/forgeDressed.js';
import { personDressLook } from '../../../src/systems/studioArt/forgePersonLook.js';
import { createDressing } from '../../../src/systems/studioArt/forgePeople.js';
import { MOBILE_TYPES } from '../../../src/characters/mobile/mobileTypes.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { _resetModSettings, setModSetting } from '../../../src/systems/modSettings.js';
import { validPose, poseChanged, slimPose, POSE_CROUCH_AIR_MAX, CLIMB_MOVE_KINDS } from '../../../src/net/wire.js';
import { lerpPose } from '../../../src/net/online.js';
import { peerSpriteMove } from '../../../src/net/peer/peerMoves.js';
import { createPeerWalkers, createEotbArt } from '../../../src/net/peer/peerRiders.js';
import { createPeerDressings } from '../../../src/net/peer/peerDress.js';

const air = (velY) => spriteMoveOf({ grounded: false, velY });
const frameOf = (move) => Math.floor(move.at * 3);

test('EBM1: on the ground nothing; crouched, still or walking; swimming or levitating nothing at all, whatever else holds', () => {
  assert.equal(spriteMoveOf(), null);
  assert.equal(spriteMoveOf({ grounded: true, moving: true }), null);
  assert.deepEqual(spriteMoveOf({ crouching: true }), { anim: 'crouch_idle' }, 'as the idle plays it');
  assert.deepEqual(spriteMoveOf({ crouching: true, moving: true }), { anim: 'crouch_walk' }, 'as the walk plays it');
  for (const out of [{ swimming: true }, { levitating: true }]) {
    for (const s of [{ crouching: true }, { grounded: false, velY: 3 }, { hanging: true, climbing: true }, { climbing: true }, { climbKind: 'mantle', climbAt: 0.5 }]) {
      assert.equal(spriteMoveOf({ ...s, ...out }), null, `${JSON.stringify(s)} ${JSON.stringify(out)}`);
    }
  }
});

test('EBM2: in the air off the wall the jump - rising, at the top, falling - its top a third of the takeoff speed either side of nought', () => {
  assert.equal(JUMP_TOP_SPEED, JUMP_SPEED / 3);
  for (const [velY, frame] of [[JUMP_SPEED, 0], [JUMP_TOP_SPEED + 1e-6, 0], [JUMP_TOP_SPEED, 1], [0, 1], [-JUMP_TOP_SPEED, 1], [-JUMP_TOP_SPEED - 1e-6, 2], [-30, 2]]) {
    assert.equal(jumpFrameOf(velY), frame, `${velY} m/s`);
    assert.equal(frameOf(air(velY)), frame, `${velY} m/s, the move's share`);
  }
  assert.deepEqual(air(0), { anim: 'jump', at: 0.5 }, 'the middle of its frame');
  // a standing jump's flight, step by step: its three frames hold a third of it each, to a step
  const shown = [0, 0, 0];
  for (let velY = JUMP_SPEED; velY >= -JUMP_SPEED; velY -= GRAVITY * FIXED_DT) shown[jumpFrameOf(velY)]++;
  assert.ok(Math.max(...shown) - Math.min(...shown) <= 1, `thirds: ${shown}`);
  assert.equal(frameOf(spriteMoveOf({ grounded: false, velY: 4, air: 2 })), 2, 'a peer\'s pose names its frame');
  for (const bad of [3, -1, 1.5, null]) assert.equal(frameOf(spriteMoveOf({ grounded: false, velY: 4, air: bad })), 0, `no frame named (${bad}): the speed`);
  assert.equal(spriteMoveOf({ grounded: false, crouching: true, velY: 0 }).anim, 'jump', 'a crouched jump is a jump');
});

test('EBM2b: a dodge roll under way shows the roll at its share, on the ground or in the air, crouched or running; never swimming', () => {
  assert.ok(BODY_MOVES.includes('roll'));
  for (const s of [{}, { grounded: false, velY: 3 }, { crouching: true, moving: true }, { running: true, moving: true }]) {
    assert.deepEqual(spriteMoveOf({ ...s, rollAt: 0.4 }), { anim: 'roll', at: 0.4 }, JSON.stringify(s));
  }
  assert.deepEqual(spriteMoveOf({ rollAt: 1.7 }), { anim: 'roll', at: 1 }, 'its share held to the move');
  assert.equal(spriteMoveOf({ rollAt: null }), null, 'no roll: none');
  assert.equal(spriteMoveOf({ swimming: true, rollAt: 0.4 }), null);
});

test('EBM3: on the wall - a hang, the shimmy while it moves along the lip, the climb looped while it moves on a face, held still on its first frame', () => {
  const at = (s) => spriteMoveOf(s);
  assert.deepEqual(at({ climbing: true, hanging: true }), { anim: 'hang', at: 0 });
  assert.deepEqual(at({ climbing: true, hanging: true, wallMoving: true, clock: 0.25 }), { anim: 'shimmy', at: 0.25 });
  assert.deepEqual(at({ climbing: true, hanging: true, wallMoving: true, clock: 3.75 }), { anim: 'shimmy', at: 0.75 }, 'round and round');
  assert.ok(at({ climbing: true, hanging: true, wallMoving: true, clock: -0.25 }).at === 0.75, 'a clock before nought wraps');
  assert.deepEqual(at({ climbing: true }), { anim: 'climb', at: 0 }, 'still on the face: its first frame');
  assert.deepEqual(at({ climbing: true, wallMoving: true, clock: 0.5 }), { anim: 'climb', at: 0.5 });
  assert.equal(MOVE_LOOP_S, 4 * FRAME_TIME_ON_FOOT, 'four frames at the walk\'s frame time');
  // the wall before the air and the crouch: the hands are on it
  assert.equal(at({ climbing: true, hanging: true, grounded: false, velY: -5 }).anim, 'hang');
  assert.equal(at({ climbing: true, grounded: false, crouching: true }).anim, 'climb');
});

test('EBM4: a move in flight shows its kind on its own clock - a lower the mantle backward, a catch the hang, a corner the shimmy, a leap the jump', () => {
  const kind = (climbKind, climbAt, clock = 0) => spriteMoveOf({ climbing: true, grounded: false, climbKind, climbAt, clock });
  assert.deepEqual(kind('mantle', 0.3), { anim: 'mantle', at: 0.3 });
  assert.deepEqual(kind('vault', 0.7), { anim: 'vault', at: 0.7 });
  assert.deepEqual(kind('lower', 0.25), { anim: 'mantle', at: 0.75 }, 'down over the edge: the mantle played backward');
  assert.deepEqual(kind('catch', 0.5), { anim: 'hang', at: 0 }, 'the hang it lands in');
  assert.deepEqual(kind('corner', 0.4), { anim: 'shimmy', at: 0.4 }, 'one round of the shimmy');
  assert.deepEqual(kind('leap', 0.9), { anim: 'jump', at: 0.9 }, 'its thirds: falling');
  assert.deepEqual(kind('wallrun', 0.2, 1.5), { anim: 'climb', at: 0.5 }, 'the climb\'s loop');
  assert.deepEqual(kind('reach', 0.6), { anim: 'climb', at: 0.6 });
  assert.equal(kind('somersault', 0.5), null, 'a kind with no picture: none');
  for (const [t, want] of [[1.5, 1], [-1, 0], [NaN, 0], [null, 0]]) assert.equal(kind('mantle', t).at, want, `clock ${t} clamped`);
  assert.equal(spriteMoveOf({ climbing: true, hanging: true, crouching: true, climbKind: 'vault', climbAt: 0.1 }).anim, 'vault', 'a move before the hold it began from');
  assert.deepEqual(CLIMB_MOVE_KINDS.map((k) => kind(k, 0.5)?.anim), ['hang', 'climb', 'mantle', 'vault', 'mantle', 'shimmy', 'jump', 'climb'], 'every kind the wire names');
});

test('EBM5: the motion bag carries the hang, the move and its clock, the speed up and whether the last step moved the body on the wall; the body\'s state keeps them', () => {
  const still = motionBagOf({ onWall: true, hanging: true, pos: [1, 2, 3], _prevPos: [1, 2, 3], velY: 0 });
  assert.deepEqual([still.climbing, still.hanging, still.wallMoving, still.climbKind, still.climbAt], [true, true, false, null, null]);
  assert.equal(motionBagOf({ onWall: true, hanging: true, pos: [1.01, 2, 3], _prevPos: [1, 2, 3] }).wallMoving, true, 'a step along the lip');
  assert.equal(motionBagOf({ onWall: true, pos: [1, 2 + 5e-5, 3], _prevPos: [1, 2, 3] }).wallMoving, false, 'under a tenth of a millimetre: still');
  assert.equal(motionBagOf({ climb: { isClimbing: true }, pos: [1, 2.02, 3], _prevPos: [1, 2, 3] }).wallMoving, true, 'the classic climb too');
  assert.equal(motionBagOf({ pos: [3, 2, 3], _prevPos: [1, 2, 3] }).wallMoving, false, 'off the wall a step is a walk');
  const vault = motionBagOf({ mantling: true, climbMove: { kind: 'vault', t: 0.4 }, velY: -2 });
  assert.deepEqual([vault.climbKind, vault.climbAt, vault.velY], ['vault', 0.4, -2]);
  const last = bodyState({ motion: vault });
  assert.deepEqual([last.climbing, last.hanging, last.climbKind, last.climbAt, last.velY, last.wallMoving], [true, false, 'vault', 0.4, -2, false]);
  assert.deepEqual([bodyState().climbKind, bodyState().climbAt, bodyState().velY, bodyState().climbing], [null, null, 0, false]);
  let now = 2.25;
  const dress = createDressState(() => now);
  assert.deepEqual(dress.state(last).move, { anim: 'vault', at: 0.4 });
  assert.deepEqual(dress.state(bodyState({ motion: { crouching: true, standing: true } })).move, { anim: 'crouch_idle' });
  assert.deepEqual(dress.state(bodyState({ motion: { crouching: true, forward: 1, standing: false } })).move, { anim: 'crouch_walk', at: 0.5625 }, 'its own clock: a second a frame');
  assert.deepEqual(dress.state(bodyState({ motion: { climbing: true, hanging: true, wallMoving: true, grounded: false } })).move, { anim: 'shimmy', at: 0.25 }, 'on the dress\'s clock');
  assert.equal(dress.state(bodyState({ motion: { grounded: true } })).move, null);
});

/** Five views of `anim`, held or worn. */
const views = (anim, frames, worn = false) => Array.from({ length: 5 }, (_, view) => ({ anim, view, frames, ...(worn ? { worn: 'sheath' } : {}) }));
const OWN = [...views('death', 6), ...views('death', 6, true), ...views('hurt', 1, true), ...views('idle', 1, true), ...views('walk', 4, true),
  ...views('spell', 4, true), ...views('horseidle', 1, true), ...views('gunreload', 4),
  ...['run', 'crouch_idle', 'crouch_walk', 'jump'].flatMap((anim) => [...views(anim, anim === 'jump' ? 3 : anim === 'crouch_idle' ? 1 : 4), ...views(anim, anim === 'jump' ? 3 : anim === 'crouch_idle' ? 1 : 4, true)]),
  ...['hang', 'shimmy', 'climb', 'mantle', 'vault'].flatMap((anim) => views(anim, anim === 'hang' ? 1 : 4, true))];
const LOOK = { person: true, own: OWN };
const GUNNER = { person: true, own: OWN, gun: 'rifle' };
const shows = (look, table, state) => { const got = personRecord(look, table, 2, state); return got && `${got.anim}${look.own[got.record].worn ? ':worn' : ''}`; };
const IDLE_MOVE = ['Idle', 'Move', 'IdleMelee', 'MoveMelee', 'IdleRanged', 'MoveRanged', 'IdleSpell', 'MoveSpell'];

test('EBM6: the overlay - the death first, the saddle, then the climb over any table, then the crouch and the jump over the idle and the walk alone', () => {
  assert.equal(shows(LOOK, 'Death', { dead: true, sheathed: true, move: 'hang' }), 'death:worn', 'the death first');
  assert.equal(shows(LOOK, 'IdleHorse', { move: 'hang' }), 'horseidle:worn', 'the saddle');
  for (const table of [...IDLE_MOVE, 'AttackMelee', 'AttackRanged', 'AttackSpell', 'Death']) {
    for (const sheathed of [true, false]) assert.equal(shows(GUNNER, table, { sheathed, move: 'hang', reload: 0.5 }), 'hang:worn', `${table}: the hands on the wall`);
  }
  for (const table of IDLE_MOVE) {
    assert.equal(shows(LOOK, table, { sheathed: true, move: 'jump', moveAt: 0.5 }), 'jump:worn', `${table} put away`);
    assert.equal(shows(LOOK, table, { sheathed: false, move: 'jump', moveAt: 0.5 }), table.endsWith('Spell') ? 'jump:worn' : 'jump', `${table} drawn (a spell readied frees the hands)`);
  }
  assert.equal(shows(LOOK, 'AttackMelee', { sheathed: false, move: 'crouch_idle' }), null, 'a swing keeps its class picture');
  assert.equal(shows(LOOK, 'AttackRanged', { sheathed: false, move: 'jump' }), null, 'and a shot');
  assert.equal(shows(LOOK, 'AttackSpell', { move: 'crouch_walk' }), 'spell:worn', 'a cast its spell');
  assert.equal(shows(LOOK, 'Death', { sheathed: true, move: 'crouch_idle' }), 'hurt:worn', 'a flinch its hurt');
  assert.equal(shows(GUNNER, 'IdleMelee', { reload: 0.5, move: 'crouch_idle' }), 'gunreload', 'a reload its own');
  assert.equal(shows(GUNNER, 'IdleMelee', { reload: null, move: 'crouch_idle' }), 'crouch_idle', 'none running: crouched');
  assert.equal(personRecord(LOOK, 'Idle', 2, { sheathed: true, move: 'mantle', moveAt: 0.6 }).at, 0.6, 'the move\'s share');
  assert.equal(personRecord(LOOK, 'Move', 2, { sheathed: true, move: 'crouch_walk' }).at, null, 'the crouched walk as the walk plays');
  assert.equal(shows(LOOK, 'Idle', { sheathed: true, move: 'dance' }), 'idle:worn', 'no body move: as before');
  assert.equal(shows(LOOK, 'Idle', { sheathed: true }), 'idle:worn');
  assert.equal(personRecord({ own: OWN }, 'Idle', 2, { move: 'hang' }), null, 'a foe\'s look: never');
});

test('EBM7: a move the look does not draw leaves the table to the picture it shows now - and a weapon out never takes the worn crouch', () => {
  const undrawn = { person: true, own: OWN.filter((rec) => rec.anim !== 'hang' && !(rec.anim === 'crouch_idle' && !rec.worn)) };
  assert.equal(shows(undrawn, 'Move', { sheathed: true, move: 'hang' }), 'walk:worn', 'no hang drawn: the walk worn, as now');
  assert.equal(shows(undrawn, 'Death', { sheathed: true, move: 'hang' }), 'hurt:worn');
  assert.equal(shows(undrawn, 'IdleMelee', { sheathed: false, move: 'crouch_idle' }), null, 'drawn, its held crouch undrawn: the class record');
  assert.equal(shows(undrawn, 'Idle', { sheathed: true, move: 'crouch_idle' }), 'crouch_idle:worn', 'put away it crouches');
});

/** The game's own index with every layer drawn in the idle drawn in each body move too: the forge's render landed. */
function landed() {
  const looks = structuredClone(LOOKS);
  const frames = { crouch_idle: 1, crouch_walk: 4, jump: 3, hang: 1, shimmy: 4, climb: 4, mantle: 4, vault: 4 };
  for (const body of ['male', 'female']) {
    const own = looks.bodies[body];
    for (const anim of BODY_MOVES) own.anims[anim] = { ...own.anims.idle, frames: frames[anim] };
    for (const anims of Object.values(own.layers)) if (anims.includes('idle') || anims.includes('walk')) anims.push(...BODY_MOVES);
  }
  return looks;
}
const kit = Object.assign([], { [EQUIP_SLOTS.RightHand]: { templateIndex: 120, material: 0 } });
/** A person's dressed archive on the landed index, registered; and one on today's, which draws none of the moves. */
function registered() {
  const looks = landed(), listed = new Set(forgeLayerPaths(looks));
  const io = (index, all) => ({ strips: { listed: all, strip: async () => null }, register: () => 0, looks: index });
  const moves = dressedArchive(personDressLook(488, kit, { looks, listed }), io(looks, listed));
  const today = dressedArchive(personDressLook(488, kit), io(LOOKS, new Set(forgeLayerPaths(LOOKS))));
  return { moves, today };
}

test('EBM8: the dressed sprite draws the move\'s frame from its share and names a body move for where it stands', () => {
  _resetDressed();
  try {
    const { moves, today } = registered();
    const at = (table, frame, state, archive = moves) => dressedSprite(table, 2, frame, 4, archive, 488, false, { sheathed: true, ...state });
    assert.deepEqual([at('Idle', 0, { move: 'crouch_idle' }).archive, at('Idle', 0, { move: 'crouch_idle' }).move], [moves + 1, 'crouch_idle']);
    assert.deepEqual([0.1, 0.5, 0.9].map((share) => at('Move', 0, { move: 'jump', moveAt: share }).frame), [0, 1, 2], 'rising, at the top, falling');
    assert.equal(at('Move', 0, { move: 'shimmy', moveAt: 0.6 }).frame, 2);
    assert.equal(at('Move', 3, { move: 'crouch_walk' }).frame, 3, 'the walk\'s own frame');
    assert.equal('move' in at('Idle', 0, {}), false, 'the idle worn names none');
    assert.equal(at('Idle', 0, { move: 'crouch_idle' }, today).move, undefined, 'today\'s look draws no crouch: as before');
    const look = { dressed: moves, dressedBase: 488, dressSheathed: true, dressMove: 'hang', dressMoveAt: 0 };
    const s = spriteFor('MoveMelee', 0, 1, look);
    assert.equal(s.move, 'hang', 'the flat fields reach the dress');
    assert.equal(s.view, STATE_TABLES.MoveMelee.base - STATE_TABLES.MoveMelee.base);
  } finally {
    _resetDressed();
  }
});

test('EBM9: where a move\'s picture stands - a hang and a shimmy with their hands at the lip, a climb at the reach, the rest on the feet', () => {
  for (const anim of ['crouch_idle', 'crouch_walk', 'jump', 'mantle', 'vault', null, undefined, 'death']) assert.equal(bodyMoveLift(anim, 2), 0, String(anim));
  assert.ok(Math.abs(bodyMoveLift('hang', 2.1) - (PARKOUR_HANG_DROP + 0.05 - 2.1)) < 1e-9);
  assert.equal(bodyMoveLift('shimmy', 2.1), bodyMoveLift('hang', 2.1));
  assert.ok(Math.abs(bodyMoveLift('climb', 1.9) - (POSE.CLIMB_HAND_UP + 0.05 - 1.9)) < 1e-9);
  assert.equal(bodyMoveLift('hang', 0), 0, 'no picture yet: on the feet');
});

const settle = () => new Promise((done) => setTimeout(done, 5));
/** My own body over a fake renderer, its art landing at once, in `archive`'s dress; `motion` the bag each frame. */
async function myBody(archive) {
  const renderer = { uploadTexture() {}, batch: /** @type {any} */ (null), destroyBillboardBatch() {}, drawBillboards() {},
    createBillboardBatch(/** @type {number} */ a, /** @type {string} */ rec, /** @type {any} */ size) { this.batch = { archive: a, rec, size, origin: [0, 0, 0] }; return this.batch; } };
  const dressing = createDressing({ compose: async () => 1, archiveOf: () => ({ archive, base: 488, mobileType: MOBILE_TYPES.Warrior, gender: 'male' }) });
  const body = createEotbBody({ count: () => 3035, urlFor: (key) => `/art/${key}.png`, decode: async () => ({ width: 4, height: 100, colors: new Uint32Array(400) }), dressing });
  body.attach(renderer, () => ({}));
  await settle();
  body.toggle(true, false);
  const frame = async (motion) => {
    for (let round = 0; round < 3; round++) {
      for (let tick = 0; tick < 5; tick++) body.tick(1 / 60, { motion, feet: [0, 0, 0], yaw: 0, cameraPos: [0, 1.5, -2] });
      body.draw(null, { eye: [0, 1.5, -2], feet: [0, 0, 0], yaw: 0 });
      await settle();
    }
    return { base: body.state().placed[1], archive: renderer.batch?.archive, h: renderer.batch?.size?.h };
  };
  return { frame, drop: () => dressing.drop() };
}

test('EBM10: a crouch drawn crouched stands on the feet, never sunk; undrawn the crouch sinks as before; a hang hangs from the lip', async () => {
  _resetModSettings();
  setModSetting('eye-of-the-beholder', 'Enabled', true);
  _resetDressed();
  const bodies = [];
  try {
    const { moves, today } = registered();
    const crouched = { standing: true, grounded: true, crouching: true, height: 1.2, speed: 0 };
    const drawn = await myBody(moves);
    bodies.push(drawn);
    const a = await drawn.frame(crouched);
    assert.equal(a.archive, moves + 1, 'the crouch, from the look\'s own moves');
    assert.ok(Math.abs(a.base) < 1e-9, `on the feet (${a.base})`);
    const before = await myBody(today);
    bodies.push(before);
    const b = await before.frame(crouched);
    assert.ok(Math.abs(b.base + 1.2 / 2) < 1e-9, `no crouch drawn: sunk by half the capsule, as now (${b.base})`);
    const c = await drawn.frame({ standing: false, grounded: false, climbing: true, hanging: true, height: 1.8, speed: 0 });
    assert.ok(Math.abs(c.base - bodyMoveLift('hang', c.h)) < 1e-9 && Math.abs(c.base + c.h - (PARKOUR_HANG_DROP + 0.05)) < 1e-9, `the hands at the lip (${c.base})`);
  } finally {
    for (const b of bodies) b.drop();
    _resetDressed();
    _resetModSettings();
  }
});

test('EBM11: the pose\'s crouch and air - its sender\'s law, kept 1 to 4, dropped otherwise, omitted on the feet, news at once, whole between poses', () => {
  assert.equal(POSE_CROUCH_AIR_MAX, 4);
  assert.deepEqual(crouchAirPoseOf({ crouching: true, standing: true }), { ca: 1 });
  assert.deepEqual(crouchAirPoseOf({ crouching: true, moveForward: 1 }), { ca: 1 }, 'walking crouched too');
  assert.deepEqual([4, 0, -4].map((velY) => crouchAirPoseOf({ grounded: false, velY })), [{ ca: 2 }, { ca: 3 }, { ca: 4 }]);
  for (const player of [{}, { swimming: true, crouching: true }, { levitating: true, grounded: false }, { onWall: true, hanging: true, grounded: false },
    { mantling: true, climbMove: { kind: 'leap', t: 0.2 }, grounded: false }, { climb: { isClimbing: true }, grounded: false }]) {
    assert.deepEqual(crouchAirPoseOf(player), {}, `${JSON.stringify(player)}: none (the climb rides its own fields)`);
  }
  const base = { x: 1, y: 2, z: 3, yaw: 0, pitch: 0 };
  for (const ca of [1, 2, 3, 4]) assert.equal(validPose({ ...base, ca }).ca, ca);
  for (const ca of [0, 5, -1, 1.5, '2', true, null, NaN]) assert.equal('ca' in validPose({ ...base, ca }), false, `${String(ca)}: dropped`);
  assert.deepEqual(validPose(base), validPose({ ...base, ca: 0 }), 'on the feet: the bytes it always had');
  assert.equal(slimPose(validPose({ ...base, ca: 3 })).ca, 3, 'the second wire keeps it');
  const was = validPose(base);
  assert.equal(poseChanged(was, validPose({ ...base, ca: 1 })), true, 'a crouch is news');
  assert.equal(poseChanged(validPose({ ...base, ca: 2 }), validPose({ ...base, ca: 3 })), true, 'and the top of a jump');
  assert.equal(poseChanged(validPose({ ...base, ca: 3 }), validPose({ ...base, ca: 3 })), false);
  assert.equal(lerpPose(validPose({ ...base, ca: 2 }), validPose({ ...base, ca: 4 }), 0.3).ca, 4, 'whole, never eased');
  assert.equal('ca' in lerpPose(validPose({ ...base, ca: 2 }), was, 0.3), false, 'landed: omitted');
});

test('EBM12: another player\'s move is the same law off their pose - the crouch and the air as sent, the climb off its fields, the move\'s clock rebuilt, a shimmy the feet moving along the lip', () => {
  const held = {};
  const at = (pose, feet = [0, 0, 0], ms = 0) => peerSpriteMove(held, pose, feet, ms);
  assert.equal(at({}), null);
  assert.deepEqual(at({ ca: 1 }), { anim: 'crouch_idle' });
  assert.deepEqual(at({ ca: 1, mv: 1 }), { anim: 'crouch_walk', at: 0 });
  assert.deepEqual([2, 3, 4].map((ca) => frameOf(at({ ca, mv: 1 }))), [0, 1, 2], 'its frame as its own sprite chose it');
  assert.deepEqual(at({ cl: 1 }, [0, 0, 0]), { anim: 'hang', at: 0 });
  assert.equal(at({ cl: 1 }, [0, 0, 0]).anim, 'hang', 'the same feet: still');
  assert.equal(at({ cl: 1 }, [0.02, 0.3, 0], 250).anim, 'shimmy', 'along the lip');
  assert.equal(at({ cl: 1 }, [0.02, 0.6, 0], 250).anim, 'hang', 'up and down a lip is no shimmy');
  assert.equal(at({ cl: 1 }, [5, 0.6, 0], 250).anim, 'hang', 'a snap is no shimmy');
  assert.deepEqual(at({ cl: 2 }, [5, 0.6, 0]), { anim: 'climb', at: 0 });
  assert.deepEqual(at({ cl: 2 }, [5, 0.7, 0], 500), { anim: 'climb', at: 0.5 }, 'up the face');
  const mantle = CLIMB_MOVE_KINDS.indexOf('mantle') + 1, lower = CLIMB_MOVE_KINDS.indexOf('lower') + 1;
  assert.deepEqual(at({ cl: 3, ck: mantle, cy: 180, cd: 100 }, [5, 0.7, 0], 1000), { anim: 'mantle', at: 0 }, 'begun');
  assert.deepEqual(at({ cl: 3, ck: mantle, cy: 180, cd: 100 }, [5, 1, 0], 1500), { anim: 'mantle', at: 0.5 }, 'half its time on');
  assert.deepEqual(at({ cl: 3, ck: lower, cy: -180, cd: 100 }, [5, 1, 0], 1750), { anim: 'mantle', at: 1 }, 'a new move, its own clock: the lower backward');
  assert.equal(at({ cl: 3 }, [5, 1, 0], 1800), null, 'a move unnamed: none');
});

test('EBM13: a dressed walker shows the move, hanging from the lip as my own sprite does', async () => {
  _resetDressed();
  try {
    const { moves } = registered();
    const dressings = createPeerDressings({ lane: 'walker', compose: async () => 1, archiveOf: () => ({ archive: moves, base: 488, mobileType: MOBILE_TYPES.Warrior, gender: 'male' }) });
    const art = createEotbArt({ renderer: { uploadTexture() {}, createBillboardBatch: (archive, record, size) => ({ archive, record, size, origin: [0, 0, 0] }), destroyBillboardBatch() {} },
      urlFor: (key) => `u:${key}`, decode: async () => ({ width: 50, height: 110, colors: new Uint32Array(50 * 110) }) });
    const walkers = createPeerWalkers({ art, layeredAll: () => true, dressings });
    const peer = (o) => ({ id: 'p', look: { gender: 'male', items: [] }, shown: { x: 4, y: 3, z: 9, yaw: 0, pitch: 0, mv: 0, wd: 0, an: 0, sr: 0, cn: 0, ar: 0, ...o } });
    const sync = async (o) => { for (let i = 0; i < 4; i++) { walkers.sync([peer(o)], (p) => [p.x, p.y, p.z], { eye: [4, 1, 20], dt: 0.01 }); await settle(); } return walkers.walkers.get('p'); };
    const crouched = await sync({ ca: 1 });
    assert.deepEqual([crouched.sprite?.archive, crouched.sprite?.move], [moves + 1, 'crouch_idle']);
    assert.equal(crouched.batch.origin[1], 3, 'on its feet');
    const hung = await sync({ cl: 1, cw: 0 });
    assert.equal(hung.sprite?.move, 'hang');
    assert.ok(Math.abs(hung.batch.origin[1] + hung.size.h - (3 + PARKOUR_HANG_DROP + 0.05)) < 1e-9, 'its hands at the lip');
  } finally {
    _resetDressed();
  }
});

test('EBM14: running and moving, the run, over the walk as the walk plays it; a crouch keeps its own walk, the air its jump and the wall its climb; standing still, none', () => {
  assert.deepEqual(spriteMoveOf({ grounded: true, running: true, moving: true }), { anim: 'run' });
  assert.equal(spriteMoveOf({ grounded: true, running: true, moving: false }), null, 'the run held standing still: the idle');
  assert.deepEqual(spriteMoveOf({ running: true, moving: true, crouching: true }), { anim: 'crouch_walk' }, 'a crouch keeps its pace');
  assert.equal(spriteMoveOf({ running: true, moving: true, grounded: false, velY: 3 })?.anim, 'jump');
  assert.equal(spriteMoveOf({ running: true, moving: true, climbing: true })?.anim, 'climb');
  for (const out of [{ swimming: true }, { levitating: true }]) assert.equal(spriteMoveOf({ running: true, moving: true, ...out }), null);
  assert.equal(motionBagOf({ isRunning: true }).running, true, 'the motion bag carries it');
  assert.deepEqual(spriteMoveOf({ ...motionBagOf({ isRunning: true, grounded: true }), moving: true }), { anim: 'run' });
  for (const table of ['Move', 'MoveMelee', 'MoveRanged']) {
    assert.equal(shows(LOOK, table, { sheathed: true, move: 'run' }), 'run:worn', `${table} put away`);
    assert.equal(shows(LOOK, table, { sheathed: false, move: 'run' }), 'run', `${table} drawn`);
  }
  assert.equal(personRecord(LOOK, 'Move', 2, { sheathed: true, move: 'run' }).at, null, 'its frames the walk\'s, at the run\'s pace');
  assert.equal(shows(LOOK, 'AttackMelee', { sheathed: false, move: 'run' }), null, 'a swing keeps its class picture');
  assert.equal(shows(LOOK, 'AttackSpell', { move: 'run' }), 'spell:worn', 'a cast its spell');
});

test('EBM15: another player runs by their pose - `mv` 2 the run, 1 the walk, a crouch its own walk', () => {
  const held = {};
  const at = (pose) => peerSpriteMove(held, pose, [0, 0, 0], 0);
  assert.deepEqual(at({ mv: 2 }), { anim: 'run', at: 0 });
  assert.equal(at({ mv: 1 }), null, 'walking: the walk');
  assert.equal(at({ mv: 2, ca: 1 })?.anim, 'crouch_walk');
  assert.equal(at({ mv: 2, ca: 3 })?.anim, 'jump');
  assert.equal(at({ mv: 2, st: 1 }), null, 'a sitter never runs');
});

test('EBM16: a stride keeps its own clock at the walk\'s pace, so a weapon drawn (two-frame tables) shows all four frames', () => {
  const frame = (s, clock) => Math.floor(spriteMoveOf({ moving: true, ...s, clock }).at * 4);
  assert.deepEqual([0, 0.13, 0.26, 0.38, 0.51].map((c) => frame({ running: true }, c)), [0, 1, 2, 3, 0], 'the run: an eighth of a second a frame');
  assert.deepEqual([0, 1.01, 2.01, 3.01].map((c) => frame({ crouching: true }, c)), [0, 1, 2, 3], 'crouched: a second a frame');
  assert.deepEqual([0, 0.26, 0.51, 0.76].map((c) => frame({ crouching: true, running: true }, c)), [0, 1, 2, 3], 'a crouched run: a quarter');
  for (const table of ['MoveMelee', 'Move']) {
    const shown = [0, 0.13, 0.26, 0.38].map((c) => {
      const state = { move: 'run', moveAt: spriteMoveOf({ running: true, moving: true, clock: c }).at };
      const got = personRecord(LOOK, table, 2, state);
      return Math.min(got.frames - 1, Math.floor(got.at * got.frames));
    });
    assert.deepEqual(shown, [0, 1, 2, 3], `${table}: every frame of the run`);
  }
});

test('EBM17: a dressed look\'s pictures go together, its own moves\' with its class records\', so a peer\'s art store keeps or lets go the whole look', () => {
  assert.equal(dressedSpriteLook('FD:70000:3:1'), 'FD:70000');
  assert.equal(dressedSpriteLook('FD:70001:40:2'), 'FD:70000', 'the run, from the own archive beside it');
  assert.equal(dressedSpriteLook('FD:70003:0:0'), 'FD:70002');
});
