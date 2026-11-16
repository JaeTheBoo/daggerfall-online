// The driver on a bench wagon's bench in the forge's dress (forgePersonLook.js `seated`, DRIVE_MOVES): a look of its own -
// the bench's two moves alone, five views each, every weapon worn and a shield slung - keyed apart from the standing and
// the mounted looks, and whole only once the bench's strips are listed. And the forge's driver (tools/sprite-forge/
// driving.py) seated on the game's own numbers: the hips, the feet and the fists where the world's reins end.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { personDressLook, personMove, DRIVE_MOVES, RIDE_MOVES, TORCH_LAYER } from '../../../src/systems/studioArt/forgePersonLook.js';
import { dressedKey, dressedWhole } from '../../../src/systems/studioArt/forgeDressed.js';
import { lookAs, forgeLookAnims, forgeLayerPaths, HORSE_LAYER } from '../../../src/systems/studioArt/forgeLayers.js';
import { benchLanded } from '../../benchLanded.mjs';
import { MIRRORED_VIEWS } from '../../../src/systems/studioArt/forgeMirror.js';
import { personKey } from '../../../src/systems/studioArt/forgePeople.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { FORGE_REINS } from '../../../src/world/wagonModels.js';
import { SEATED_HIP_HEIGHT, SEAT_FOOT_AHEAD, SEAT_FOOT_SIDE, SEAT_ANKLE } from '../../../src/player/seatPose.js';

const WARRIOR = 488;
const longsword = { templateIndex: 120, material: 0 }, kite = { templateIndex: 111, material: 0x0200 };
const slotsOf = (/** @type {Record<number, any>} */ pieces) => Object.assign([], pieces);
const armed = slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: kite });
const driving = readFileSync(new URL('../../../tools/sprite-forge/driving.py', import.meta.url), 'utf8');
/** A number the forge's driver names at the top level (`NAME = 0.42`). @param {string} name */
const forgeNumber = (name) => {
  const m = driving.match(new RegExp(`^${name} = (-?[\\d.]+)`, 'm'));
  assert.ok(m, `driving.py names ${name}`);
  return Number(m[1]);
};

test('SEAT1: seated, a look of its own - the bench\'s two moves alone, five views each at the forge\'s frames, the weapon worn and the shield slung, no torch in a fist on the reins (mutants: the class records kept, a move drawn bare, the shield in hand, the torch held)', () => {
  assert.deepEqual(DRIVE_MOVES, { IdleBench: 'benchidle', MoveBench: 'benchdrive' });
  const look = personDressLook(WARRIOR, armed, { seated: true, torch: true });
  assert.equal(look.seated, true);
  assert.equal(look.mounted, undefined, 'no saddle');
  assert.deepEqual(look.records, [], 'no class record plays on the bench');
  assert.deepEqual(forgeLookAnims(look).sort(), Object.values(DRIVE_MOVES).sort());
  // five views of each move, and a twin beside a mirrored view whose hip pieces swap sides (forgeMirror.js)
  assert.equal(look.own.filter((/** @type {any} */ rec) => !rec.mirror).length, 10);
  assert.ok(look.own.filter((/** @type {any} */ rec) => rec.mirror).every((/** @type {any} */ rec) => MIRRORED_VIEWS.includes(rec.view)),
    'a twin only for a mirrored view');
  for (const [anim, frames] of [['benchidle', 1], ['benchdrive', 4]]) {
    for (let view = 0; view < 5; view++) {
      const at = personMove(look, anim, view, true);
      assert.ok(at >= 0, `${anim}, view ${view}`);
      assert.equal(look.own[at].frames, frames, `${anim}: its frames`);
    }
  }
  assert.ok(look.own.every((/** @type {any} */ rec) => rec.worn === 'sheath'), 'every weapon worn');
  const worn = lookAs(look, { worn: 'sheath' });
  assert.equal(worn.weapon, null, 'nothing in either fist');
  assert.equal(worn.shield, undefined);
  assert.ok(worn.gear.some((/** @type {string} */ l) => l.startsWith('sheath_')), 'the blade sheathed');
  assert.ok(worn.gear.includes('slung_shield_kite_iron'), 'the shield slung');
  assert.ok(!worn.gear.includes(TORCH_LAYER) && !look.gear.includes(TORCH_LAYER), 'both fists on the reins: no torch');
  assert.equal(personDressLook(WARRIOR, armed, { seated: true, looks: benchLanded() }).own.find((/** @type {any} */ r) => r.anim === 'benchdrive').frames, 4, 'the index\'s own frames once it has them');
});

test('SEAT2: the seated look is keyed apart from the standing and the mounted looks, both as a look and as a person\'s kit (mutants: the seat unkeyed, keyed as the saddle)', () => {
  const seated = personDressLook(WARRIOR, armed, { seated: true });
  const standing = personDressLook(WARRIOR, armed);
  const mounted = personDressLook(WARRIOR, armed, { mounted: true });
  assert.equal(new Set([dressedKey(seated), dressedKey(standing), dressedKey(mounted)]).size, 3, 'three looks');
  const person = { gender: 'male', race: 1, face: 0, lead: 'R', slots: armed };
  const kits = [personKey(person), personKey({ ...person, seated: true }), personKey({ ...person, mounted: true })];
  assert.equal(new Set(kits).size, 3, 'three kits');
  assert.match(kits[1], /\|s(\||$)/, 'the seat in the kit');
});

test('SEAT3: the seated look is whole once the bench\'s strips are listed, never before - until then no seated look is made and the sprite stands as it did (mutants: wholeness unread, the bench taken for the saddle)', () => {
  const landed = benchLanded();
  const seated = personDressLook(WARRIOR, armed, { seated: true, looks: landed });
  assert.equal(dressedWhole(seated, new Set(forgeLayerPaths(landed)), landed), true, 'landed: whole');
  assert.equal(dressedWhole(personDressLook(WARRIOR, armed, { seated: true }), new Set(forgeLayerPaths(LOOKS)), LOOKS), true, 'the index as drawn');
  // an index the bench is not drawn in yet: no seated look is whole, and the sprite stands
  const unlanded = structuredClone(LOOKS);
  for (const body of /** @type {any[]} */ (Object.values(unlanded.bodies))) {
    for (const anim of Object.values(DRIVE_MOVES)) delete body.anims?.[anim];
    for (const [name, anims] of Object.entries(body.layers ?? {})) {
      body.layers[name] = /** @type {string[]} */ (anims).filter((anim) => !Object.values(DRIVE_MOVES).includes(anim));
    }
  }
  assert.equal(dressedWhole(personDressLook(WARRIOR, armed, { seated: true, looks: unlanded }), new Set(forgeLayerPaths(unlanded)), unlanded),
    false, 'not before the bench is drawn');
  assert.ok(!landed.bodies.male.layers[HORSE_LAYER].includes('benchidle'), 'no horse on the bench');
  assert.ok(Object.values(RIDE_MOVES).every((anim) => !Object.values(DRIVE_MOVES).includes(anim)), 'the bench\'s moves are not the saddle\'s');
});

test('SEAT4: THE FORGE\'S DRIVER SITS ON THE GAME\'S NUMBERS - driving.py\'s hips, soles and fists are the seat\'s (seatPose.js) and the world\'s reins\' (wagonModels.js FORGE_REINS); its moves and frames the seated look\'s (mutants: a fist moved, the hips\' height, a foot, a move\'s frames)', () => {
  assert.ok(Math.abs(forgeNumber('SEATED_HIP') - SEATED_HIP_HEIGHT) < 1e-9, `the hips over the footboard: ${forgeNumber('SEATED_HIP')} vs ${SEATED_HIP_HEIGHT}`);
  assert.equal(forgeNumber('FOOT_AHEAD'), SEAT_FOOT_AHEAD);
  assert.equal(forgeNumber('FOOT_SIDE'), SEAT_FOOT_SIDE);
  assert.equal(forgeNumber('ANKLE'), SEAT_ANKLE);
  assert.equal(forgeNumber('REIN_AHEAD'), FORGE_REINS.ahead, 'the fists ahead of the hips');
  assert.equal(forgeNumber('REIN_SIDE'), FORGE_REINS.side, 'either side of the body\'s middle');
  assert.equal(forgeNumber('REIN_UP'), FORGE_REINS.up, 'over the footboard');
  const lift = driving.match(/^REIN_LIFT = \{'L': (-?[\d.]+), 'R': (-?[\d.]+)\}/m);
  assert.ok(lift, 'driving.py names REIN_LIFT');
  assert.deepEqual([Number(lift[1]), Number(lift[2])], [0, FORGE_REINS.rightLift], 'the right fist a little over the left');
  const drive = driving.match(/^DRIVE = \{'benchidle': (\d+), 'benchdrive': (\d+)\}/m);
  assert.ok(drive, 'driving.py names its moves');
  const look = personDressLook(WARRIOR, armed, { seated: true });
  assert.deepEqual([Number(drive[1]), Number(drive[2])], ['benchidle', 'benchdrive'].map((anim) => look.own.find((/** @type {any} */ r) => r.anim === anim).frames));
  assert.match(driving, /^ANIMS = \{'benchidle': benchidle, 'benchdrive': benchdrive\}/m, 'both moves rendered');
});
