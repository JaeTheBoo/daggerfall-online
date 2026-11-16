// A blow's strike in the forge's dress (eotbStrike.js, eotbDressed.js personRecord): the weapon's strike where the
// studio draws it, its frame picked by how far the blow has run - the landing frame as the blow lands, the guard held to
// the swing's end - for the player's own body and another player's walker alike; the swing's record where it is not.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { swingOf, shotSwingOf, strikeShare, SWING_FRAMES } from '../../../src/player/eyeOfTheBeholder/eotbStrike.js';
import { personRecord } from '../../../src/player/eyeOfTheBeholder/eotbDressed.js';
import { personDressLook } from '../../../src/systems/studioArt/forgePersonLook.js';
import { FORGE_MOVES, FORGE_STRIKES } from '../../../src/systems/studioArt/forgeMoves.js';
import { HIT_FRAME_MELEE } from '../../../src/characters/weaponStates.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';

const slotsOf = (/** @type {Record<number, any>} */ pieces) => Object.assign([], pieces);
const longsword = { templateIndex: 120, material: 0 }, mace = { templateIndex: 124, material: 0 };
const kite = { templateIndex: 111, material: 0x0200 };
/** The index with every strike drawn wherever the thrust is: the studio once the strikes are rendered. */
const drawnLooks = () => {
  const looks = structuredClone(LOOKS);
  for (const body of Object.values(looks.bodies)) {
    for (const move of Object.keys(FORGE_STRIKES)) body.anims[move] = { frames: 8, cell: [2, 1], root: [0, 0] };
    for (const anims of Object.values(body.layers)) if (anims.includes('thrust')) anims.push(...Object.keys(FORGE_STRIKES));
  }
  return looks;
};

test('STRIKE1: a melee clip\'s blow runs over the weapon\'s five frames, whatever its stroke\'s length; any other clip none', () => {
  const clip = { table: 'AttackMelee', frames: [3, 4, 5], i: 0, timer: 0, interval: 1 / 3 };
  assert.equal(SWING_FRAMES, 5);
  assert.equal(swingOf(clip), 0);
  assert.ok(Math.abs(swingOf({ ...clip, i: 1, timer: 1 / 6 }) - 2.5) < 1e-9, 'half its second frame: half the swing');
  assert.equal(swingOf({ ...clip, i: 3 }), 5, 'run out');
  assert.equal(swingOf({ ...clip, table: 'AttackSpell' }), null, 'a cast');
  assert.equal(swingOf(null), null);
  assert.equal(swingOf({ ...clip, frames: [] }), null);
  assert.ok(Math.abs(shotSwingOf({ table: 'AttackMelee', frames: [0, 1, 2], i: 2, tick: 0.2 }, 0.1) - 25 / 6) < 1e-9, 'a walker\'s shot and its clock');
  assert.equal(shotSwingOf(null, 0), null);
});

test('STRIKE2: the strike lands as the blow does, its guard back three-quarters of the way to the hit after it', () => {
  for (const [move, { frames, at }] of Object.entries(FORGE_STRIKES)) {
    const shown = (/** @type {number} */ swing) => Math.floor(strikeShare(move, swing) * frames);
    assert.equal(shown(0), 0, `${move}: from its guard`);
    assert.equal(shown(HIT_FRAME_MELEE), at, `${move}: the landing frame on the hit`);
    assert.equal(shown(HIT_FRAME_MELEE - 0.01), at - 1, `${move}: the frame before it just short`);
    assert.equal(shown(HIT_FRAME_MELEE * 1.75), frames - 1, `${move}: back at its guard`);
    assert.equal(shown(SWING_FRAMES), frames - 1, `${move}: held to the swing's end`);
  }
});

test('STRIKE3: a dressed blow plays its weapon\'s strike where the studio draws it; not drawn, beside a shield, or with no blow, the swing\'s record', () => {
  const looks = drawnLooks();
  const sword = personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }), { looks });
  const got = personRecord(sword, 'AttackMelee', 2, { swing: HIT_FRAME_MELEE });
  assert.deepEqual({ ...got, at: Math.floor(got.at * got.frames) }, { record: FORGE_MOVES.cut + 2, frames: 8, at: 4, anim: 'cut' }, 'the cut, landing');
  const hacker = personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: mace }), { looks });
  assert.equal(personRecord(hacker, 'AttackMelee', 0, { swing: 1 })?.anim, 'hack', 'a mace hacks');
  const fist = personDressLook(488, slotsOf({}), { looks });
  assert.equal(personRecord(fist, 'AttackMelee', 4, { swing: 1 })?.anim, 'stab', 'a bare fist stabs');
  assert.equal(personRecord(sword, 'AttackMelee', 2, {}), null, 'no blow running: the swing\'s record');
  const shielded = personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: kite }), { looks });
  assert.equal(personRecord(shielded, 'AttackMelee', 2, { swing: 2 }), null, 'a shield keeps its cut');
  const undrawn = personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }));
  assert.equal(undrawn.own[FORGE_MOVES.cut].stands, 'cut', 'the studio as it stands: the thrust stands in');
  assert.equal(personRecord(undrawn, 'AttackMelee', 2, { swing: 2 }), null, 'so the swing\'s record plays, as before');
});

test('STRIKE4: the player\'s body and another player\'s walker pass their blow\'s progress to the dress', () => {
  const src = (/** @type {string} */ p) => readFileSync(new URL(`../../../src/${p}`, import.meta.url), 'utf8');
  assert.match(src('player/eyeOfTheBeholder/eotbBody.js'), /dressSwing: swingOf\(isAnimating\)/);
  assert.match(src('player/eyeOfTheBeholder/eotbSprite.js'), /swing: look\.dressSwing \?\? null/);
  assert.match(src('net/peer/peerRiders.js'), /dressSwing: shotSwingOf\(r\.shot, r\.clock\)/);
});
