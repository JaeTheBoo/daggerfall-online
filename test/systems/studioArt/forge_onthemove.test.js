// Actions on the move (src/systems/studioArt/forgeOnTheMove.js, tools/sprite-forge/onthemove.py):
//
//   OTM1  each action's own on the move is named alike in the forge and the game
//   OTM2  a person's look gains an action on the move only where every layer it stacks there is drawn and listed
//   OTM3  the dress plays it while the body walks; standing, or where it is not drawn, the action's own
//   OTM4  the player's body and a peer's walker tell the dress whether they walk
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { onTheMove, onTheMoveEntries, playsOnTheMove } from '../../../src/systems/studioArt/forgeOnTheMove.js';
import { personDressLook } from '../../../src/systems/studioArt/forgePersonLook.js';
import { personRecord } from '../../../src/player/eyeOfTheBeholder/eotbDressed.js';
import { BLOW_HOLDS, BLOW_STROKES, blowMove } from '../../../src/systems/studioArt/forgeMoves.js';
import { GUN_MOVES } from '../../../src/systems/studioArt/forgeGuns.js';
import { CAST_MOVE, forgeLayerPaths, layerPath } from '../../../src/systems/studioArt/forgeLayers.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';

const src = (/** @type {string} */ p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const slotsOf = (/** @type {Record<number, any>} */ pieces) => Object.assign([], pieces);
const longsword = { templateIndex: 120, material: 0 };
const WARRIOR = 488;

/** The index with each animation drawn on the move too, by every layer that draws the action. */
const movingLooks = () => {
  const looks = structuredClone(LOOKS);
  for (const body of Object.values(looks.bodies)) {
    for (const [act, at] of Object.entries(body.anims)) body.anims[onTheMove(act)] ??= at;
    for (const anims of Object.values(body.layers)) anims.push(...anims.map(onTheMove));
  }
  return looks;
};

test('OTM1: each action\'s own on the move is named alike in the forge and the game', () => {
  const py = src('tools/sprite-forge/onthemove.py');
  assert.match(py, /\{f'\{b\}walk': \(b, 'walk'\) for b in blows\.BLOWS\}/, 'every blow on the move in the forge');
  for (const stroke of BLOW_STROKES) for (const hold of BLOW_HOLDS) assert.equal(onTheMove(blowMove(stroke, hold)), `${stroke}${hold}walk`);
  const acts = ['bow', CAST_MOVE, ...Object.values(GUN_MOVES).flatMap((g) => [g.attack, g.reload]).filter(Boolean)];
  for (const act of acts) assert.match(py, new RegExp(`'${onTheMove(act)}': \\('${act}', '\\w+'\\)`), `${act}: the forge's ${onTheMove(act)}`);
  assert.equal(onTheMove('bow'), 'bowshotwalk', 'the bow\'s shot, never its walk at the ready');
});

test('OTM2: a person\'s look gains an action on the move only where every layer it stacks there is drawn and listed', () => {
  const looks = movingLooks();
  const listed = new Set(forgeLayerPaths(looks));
  const look = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }), { looks, listed });
  const anims = new Set(look.own.map((/** @type {any} */ rec) => rec.anim));
  for (const stroke of BLOW_STROKES) assert.ok(anims.has(`${stroke}1hwalk`), `${stroke}: the long sword's blow on the move`);
  assert.equal(look.own.filter((/** @type {any} */ rec) => rec.anim === 'over1hwalk').length, 5, 'five views');
  assert.ok(look.own.some((/** @type {any} */ rec) => rec.anim === onTheMove(CAST_MOVE) && rec.worn === 'sheath'), 'the cast on the move, the weapon worn');
  assert.ok(playsOnTheMove(look, 'over1h', false, listed, looks));
  const gap = new Set(listed);
  gap.delete(layerPath(look.body, 'body', 'over1hwalk', true));
  assert.equal(playsOnTheMove(look, 'over1h', false, gap, looks), false, 'a strip not listed: the action stands');
  const studio = new Set(forgeLayerPaths(LOOKS));
  const drawn = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }), { looks: LOOKS, listed: studio });
  assert.ok(playsOnTheMove(drawn, 'over1h', false, studio, LOOKS), 'the studio as it stands: the long sword\'s blow drawn on the move');
  assert.deepEqual(onTheMoveEntries({ ...look, mounted: true }, listed, looks), [], 'never in the saddle');
});

test('OTM3: the dress plays an action on the move while the body walks; standing, or where it is not drawn, the action\'s own', () => {
  const looks = movingLooks();
  const listed = new Set(forgeLayerPaths(looks));
  const look = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }), { looks, listed });
  const blow = (/** @type {boolean} */ moving) => personRecord(look, 'AttackMelee', 0, { swing: 2, stroke: 'over', moving })?.anim;
  assert.equal(blow(true), 'over1hwalk', 'struck walking');
  assert.equal(blow(false), 'over1h', 'struck standing');
  assert.equal(personRecord(look, 'AttackSpell', 0, { moving: true })?.anim, onTheMove(CAST_MOVE), 'cast walking');
  const still = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }));
  assert.equal(personRecord(still, 'AttackMelee', 0, { swing: 2, stroke: 'over', moving: true })?.anim, 'over1h', 'not drawn on the move: the blow as it stands');
});

test('OTM4: the player\'s body and a peer\'s walker tell the dress whether they walk', () => {
  assert.match(src('src/player/eyeOfTheBeholder/eotbBody.js'), /dressStroke: isAnimating\?\.stroke \?\? null, dressMoving: !last\.stopped/);
  assert.match(src('src/player/eyeOfTheBeholder/eotbSprite.js'), /stroke: look\.dressStroke \?\? null, moving: !!look\.dressMoving/);
  assert.match(src('src/net/peer/peerRiders.js'), /dressStroke: r\.shot\?\.stroke \?\? null, dressMoving: peerMoving\(pose\)/);
});
