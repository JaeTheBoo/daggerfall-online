// A blow in the forge's dress (eotbStrike.js, eotbDressed.js personRecord): the owner's blow for the swing's stroke and
// the weapon's hold where the studio draws it, its frame picked by how far the swing has run - the landing frame as the
// blow lands, the guard held to the swing's end - for the player's own body and another player's walker alike; the
// swing's record where it is not.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { swingOf, shotSwingOf, blowShare, SWING_FRAMES } from '../../../src/player/eyeOfTheBeholder/eotbStrike.js';
import { personRecord } from '../../../src/player/eyeOfTheBeholder/eotbDressed.js';
import { personDressLook } from '../../../src/systems/studioArt/forgePersonLook.js';
import { BLOW_HOLDS, BLOW_STROKES, FORGE_BLOW, FORGE_MOVES, blowMove } from '../../../src/systems/studioArt/forgeMoves.js';
import { HIT_FRAME_MELEE } from '../../../src/characters/weaponStates.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';

const slotsOf = (/** @type {Record<number, any>} */ pieces) => Object.assign([], pieces);
const longsword = { templateIndex: 120, material: 0 }, mace = { templateIndex: 124, material: 0 };
const claymore = { templateIndex: 122, material: 0 }, warAxe = { templateIndex: 128, material: 0 };
const kite = { templateIndex: 111, material: 0x0200 };
const BLOWS = BLOW_HOLDS.flatMap((hold) => BLOW_STROKES.map((stroke) => blowMove(stroke, hold)));
/** The index with every blow drawn wherever the thrust is, and the pair's where its twin moves are: the studio once the
 *  blows are rendered. */
const drawnLooks = () => {
  const looks = structuredClone(LOOKS);
  for (const body of Object.values(looks.bodies)) {
    for (const move of BLOWS) body.anims[move] = { frames: FORGE_BLOW.frames, cell: [2, 1], root: [0, 0] };
    for (const anims of Object.values(body.layers)) {
      if (anims.includes('thrust')) anims.push(...BLOWS);
      else if (anims.includes('twinslash')) anims.push(...BLOW_STROKES.map((stroke) => blowMove(stroke, 'pair')));
    }
  }
  return looks;
};
/** The index with no blow drawn: each body's blows left out of its animations and its layers. */
const undrawnLooks = () => {
  const looks = structuredClone(LOOKS);
  for (const body of Object.values(looks.bodies)) {
    for (const move of BLOWS) delete body.anims[move];
    for (const [layer, anims] of Object.entries(body.layers)) body.layers[layer] = anims.filter((/** @type {string} */ a) => !BLOWS.includes(a));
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

test('STRIKE2: the blow lands as the swing does, its guard back three-quarters of the way to the hit after it', () => {
  const { frames, at } = FORGE_BLOW;
  const shown = (/** @type {number} */ swing) => Math.floor(blowShare(swing) * frames);
  assert.equal(shown(0), 0, 'from its guard');
  assert.equal(shown(HIT_FRAME_MELEE), at, 'the landing frame on the hit');
  assert.equal(shown(HIT_FRAME_MELEE - 0.01), at - 1, 'the frame before it just short');
  assert.equal(shown(HIT_FRAME_MELEE * 1.75), frames - 1, 'back at its guard');
  assert.equal(shown(SWING_FRAMES), frames - 1, 'held to the swing\'s end');
});

test('STRIKE3: a dressed blow plays the swing\'s stroke in the weapon\'s hold where drawn; not drawn, beside a shield, bare-fisted or with no stroke, the swing\'s record', () => {
  const looks = drawnLooks();
  const anim = (/** @type {any} */ look, /** @type {string} */ stroke) => personRecord(look, 'AttackMelee', 0, { swing: 1, stroke })?.anim ?? null;
  const sword = personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }), { looks });
  const got = personRecord(sword, 'AttackMelee', 2, { swing: HIT_FRAME_MELEE, stroke: 'side' });
  assert.deepEqual({ ...got, at: Math.floor(got.at * got.frames) }, { record: FORGE_MOVES.blowside + 2, frames: 9, at: 4, anim: 'side1h' }, 'the side cut, landing');
  assert.deepEqual(BLOW_STROKES.map((stroke) => anim(sword, stroke)), ['over1h', 'side1h', 'thrust1h'], 'each stroke its own');
  assert.equal(anim(personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: mace }), { looks }), 'over'), 'over1h', 'a mace in one hand');
  assert.equal(anim(personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: warAxe }), { looks }), 'thrust'), 'thrusthaft', 'a war axe on its haft');
  assert.equal(anim(personDressLook(482, slotsOf({ [EQUIP_SLOTS.RightHand]: claymore }), { looks }), 'over'), 'overhilt', 'a claymore on its hilt');
  const pair = personDressLook(482, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: longsword }), { looks, paired: true });
  assert.equal(anim(pair, 'side'), 'sidepair', 'a pair\'s right then left');
  assert.equal(anim(personDressLook(488, slotsOf({}), { looks }), 'over'), null, 'a bare fist keeps its jab');
  assert.equal(anim(sword, null), null, 'no stroke: the swing\'s record');
  assert.equal(personRecord(sword, 'AttackMelee', 2, { stroke: 'over' }), null, 'no blow running: the swing\'s record');
  const shielded = personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: kite }), { looks });
  assert.equal(anim(shielded, 'side'), null, 'a shield keeps its cut');
  assert.equal(anim(personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword })), 'over'), 'over1h', 'the studio as it stands draws them');
  const undrawn = personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }), { looks: undrawnLooks() });
  assert.equal(undrawn.own[FORGE_MOVES.blowover].stands, 'blowover', 'no blow drawn: the thrust stands in');
  assert.equal(anim(undrawn, 'over'), null, 'so the swing\'s record plays, as before');
});

test('STRIKE4: the player\'s body and another player\'s walker pass their blow\'s progress and its stroke to the dress', () => {
  const src = (/** @type {string} */ p) => readFileSync(new URL(`../../../src/${p}`, import.meta.url), 'utf8');
  const body = src('player/eyeOfTheBeholder/eotbBody.js');
  assert.match(body, /dressSwing: swingOf\(isAnimating\), dressStroke: isAnimating\?\.stroke \?\? null/);
  assert.match(body, /clip\.stroke = strokeOfState\(last\.swingState\)/, 'the stroke as the blow starts, kept to its end');
  assert.match(src('combat/weapon/weaponRig.js'), /swingState: playerWeapon\.machine\.state/);
  assert.match(src('player/eyeOfTheBeholder/eotbSprite.js'), /swing: look\.dressSwing \?\? null, stroke: look\.dressStroke \?\? null/);
  const peers = src('net/peer/peerRiders.js');
  assert.match(peers, /dressSwing: shotSwingOf\(r\.shot, r\.clock\), dressStroke: r\.shot\?\.stroke \?\? null/);
  assert.match(peers, /stroke: o\.field === 'an' \? strokeOfState\(POSE_STRIKES\[pose\.as \| 0\]\) : null/, 'a walker\'s stroke off the swing its pose sends');
});
