// A player in the forge's dress (forgePersonLook.js): the weapon in use drawn in the right fist and the other worn, a
// bare fist jabbing, a blade and a shield on the shield's moves, two blades on the twin moves, every weapon worn in
// the idle, the walk, the hurt, the cast, the death and the fall, and a look of its own in the saddle.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { personDressLook, personMove, leadSlots, forgeShieldOf, pairedBlades, RIDE_MOVES, TORCH_LAYER } from '../../../src/systems/studioArt/forgePersonLook.js';
import { CAST_MOVE, SPARK_LAYER } from '../../../src/systems/studioArt/forgeLayers.js';
import { dressedLook, dressedWhole, dressedKey } from '../../../src/systems/studioArt/forgeDressed.js';
import { lookAs, layerPath, forgeLookAnims, layersOf } from '../../../src/systems/studioArt/forgeLayers.js';
import { offAnims } from '../../../src/systems/studioArt/forgeGuns.js';
import { isBodyMove } from '../../../src/systems/studioArt/forgeBodyMoves.js';
import { BLOW_STROKES, blowDrawn, blowRecords } from '../../../src/systems/studioArt/forgeMoves.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { createDressing, composeDressed } from '../../../src/systems/studioArt/forgePeople.js';

const IRON_PLATE = 0x0200;
const longsword = { templateIndex: 120, material: 0 }, dagger = { templateIndex: 113, material: 0 };
const kite = { templateIndex: 111, material: IRON_PLATE }, buckler = { templateIndex: 109, material: 0 };
const slotsOf = (/** @type {Record<number, any>} */ pieces) => Object.assign([], pieces);
const WARRIOR = 488;   // the man's Warrior: the class body every blade is drawn on

/** Every strip the index lists, both of each (forgeDressed.js dressedWhole's listing). */
const everyStrip = () => {
  const out = new Set();
  for (const [body, own] of Object.entries(LOOKS.bodies)) for (const [layer, anims] of Object.entries(/** @type {any} */ (own).layers)) for (const anim of anims) {
    out.add(layerPath(body, layer, anim));
    out.add(layerPath(body, layer, anim, true));
  }
  return out;
};

test('FPL1: the hand in use is drawn as the right; a shield never moves from the left', () => {
  const both = slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: dagger });
  assert.equal(leadSlots(both, 'R'), both, 'the right in use: as it is');
  const swapped = leadSlots(both, 'L');
  assert.equal(swapped[EQUIP_SLOTS.RightHand], dagger);
  assert.equal(swapped[EQUIP_SLOTS.LeftHand], longsword);
  const shielded = slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: kite });
  assert.equal(leadSlots(shielded, 'L'), shielded, 'a shield is never the weapon in use');
});

test('FPL2: a shield is its kind in its plate metal, leather and chain plain, in hand and slung', () => {
  assert.deepEqual(forgeShieldOf(kite), { held: 'shield_kite_iron', slung: 'slung_shield_kite_iron', dye: forgeShieldOf(kite)?.dye });
  assert.equal(forgeShieldOf(buckler)?.held, 'shield_buckler_plain');
  assert.equal(forgeShieldOf(longsword), null);
  assert.equal(forgeShieldOf(null), null);
});

test('FPL3: every person wears the weapon on the class canvases in the idle, the walk and the hurt, and casts, dies and falls with it worn', () => {
  const look = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }));
  assert.ok(look?.person);
  for (const anim of ['idle', 'walk', 'hurt']) {
    for (let view = 0; view < 5; view++) {
      const at = personMove(look, anim, view, true);
      assert.ok(at >= 0, `${anim} worn, view ${view}`);
      const rec = look.own[at];
      assert.ok(Number.isInteger(rec.record), `${anim}: on a class record's canvas`);
      assert.match(LOOKS.looks[WARRIOR].records[rec.record].anim, new RegExp(`^${anim}`), `${anim}: on its own class record`);
    }
  }
  for (const anim of ['spell', 'death', 'fallen']) assert.ok(personMove(look, anim, 0, true) >= 0, `${anim} worn`);
  // the class's own moves come first, so a foe's records keep their place (forgeMoves.js FORGE_MOVES), its strokes
  // struck in the person's own hold: the class axe's on its haft, the long sword's in one hand. The class's run, last,
  // never rides in: a person gains its own by the body moves' gate (forgeBodyMoves.js)
  const classOwn = LOOKS.looks[WARRIOR].own.filter((/** @type {any} */ rec) => !isBodyMove(rec.anim));
  assert.ok(LOOKS.looks[WARRIOR].own.some((/** @type {any} */ rec) => rec.anim === 'run'), 'the class runs');
  assert.equal(look.hold, '1h');
  assert.ok(BLOW_STROKES.every((stroke) => blowDrawn(look, stroke)), 'the long sword\'s blows drawn');
  assert.deepEqual(look.own.slice(0, classOwn.length), blowRecords(classOwn, '1h'));
  const worn = lookAs(look, { worn: 'sheath' });
  assert.equal(worn.weapon, null, 'nothing in the fist');
  assert.ok(worn.gear.some((/** @type {string} */ l) => l.startsWith('sheath_')), 'the blade sheathed');
  assert.ok(!worn.gear.some((/** @type {string} */ l) => l.startsWith('scabbard_')), 'never its empty sheath');
  assert.ok(look.gear.some((/** @type {string} */ l) => l.startsWith('scabbard_')), 'drawn, its sheath empty');
});

test('FPL4: a bare fist holds nothing and jabs where the class swings', () => {
  const look = personDressLook(WARRIOR, slotsOf({}));
  assert.equal(look?.weapon, null);
  assert.ok(look.records.some((/** @type {any} */ rec) => rec.anim === 'thrust'), 'the jab');
  assert.ok(!look.records.some((/** @type {any} */ rec) => /^attack_/.test(rec.anim)), 'no class swing');
  assert.equal(dressedLook(WARRIOR, slotsOf({}))?.weapon, LOOKS.looks[WARRIOR].weapon, 'a foe still holds its class weapon');
});

test('FPL4b: a one-handed blade or mace alone cuts one-handed with the shield\'s slash; a two-handed blade keeps the class swing', () => {
  const anims = (/** @type {any} */ item) => new Set(personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: item })).records.map((/** @type {any} */ rec) => rec.anim));
  for (const templateIndex of [113, 114, 116, 117, 118, 119, 120, 121, 124]) {   // dagger .. katana, the mace
    const own = anims({ templateIndex, material: 0 });
    assert.ok(own.has('slash') && !own.has('attack_sword'), `${templateIndex}: the one-handed cut`);
    assert.ok(own.has('walk') && own.has('idle'), `${templateIndex}: the class walk and idle kept`);
  }
  for (const templateIndex of [122, 123]) {   // the claymore and the dai-katana
    const own = anims({ templateIndex, material: 0 });
    assert.ok(own.has('attack_sword') && !own.has('slash'), `${templateIndex}: two hands, the class swing`);
  }
  const axe = anims({ templateIndex: 127, material: 0 });
  assert.ok(axe.has('attack_axe') && !axe.has('slash'), 'an axe keeps its overhead swing');
  const paired = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: dagger }), { paired: true });
  assert.ok(paired.records.some((/** @type {any} */ rec) => rec.anim === 'twinslash'), 'a pair keeps the twin cut');
});

test('FPL5: a blade and a shield play the shield\'s guard, march and slash and block when struck; slung on the back worn', () => {
  const look = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: kite }));
  assert.equal(look.shield, 'shield_kite_iron');
  assert.ok(look.gear.includes('shield_kite_iron'));
  const anims = new Set(look.records.map((/** @type {any} */ rec) => rec.anim));
  for (const anim of ['guard', 'march', 'slash']) assert.ok(anims.has(anim), anim);
  assert.ok(!anims.has('walk') && !anims.has('idle'), 'the class walk and idle become the shield\'s');
  assert.ok(personMove(look, 'block', 2, false) >= 0, 'the block');
  assert.ok(lookAs(look, { worn: 'sheath' }).gear.includes('slung_shield_kite_iron'), 'slung while the blade is sheathed');
  assert.ok(!lookAs(look, { worn: 'sheath' }).gear.includes('shield_kite_iron'));
});

test('FPL6: two blades held as a pair play the twin moves, the left\'s sheath empty; not paired, the left is worn', () => {
  const slots = slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: dagger });
  const pair = personDressLook(WARRIOR, slots, { paired: true });
  assert.match(pair.off, /^dagger_[a-z]+_l$/, 'the left fist holds its own dagger, drawn');
  const anims = new Set(pair.records.map((/** @type {any} */ rec) => rec.anim));
  for (const anim of ['twinguard', 'twinmarch', 'twinslash']) assert.ok(anims.has(anim), anim);
  assert.deepEqual(offAnims(pair).sort(), ['twinguard', 'twinmarch', 'twinslash']);
  assert.ok(pair.gear.some((/** @type {string} */ l) => /^scabbard_dagger_.*_l$/.test(l)), 'the left\'s sheath empty');
  const one = personDressLook(WARRIOR, slots);
  assert.equal(one.off, undefined);
  assert.ok(one.gear.some((/** @type {string} */ l) => /^sheath_dagger_.*_l$/.test(l)), 'the left\'s blade sheathed');
  assert.notEqual(dressedKey(pair), dressedKey(one), 'a pair is a look of its own');
});

test('FPL7: in the saddle, a look of its own: the mounted moves alone, the weapon worn, the horse in its coat', () => {
  const look = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }), { mounted: true, coat: 5 });
  assert.equal(look.mounted, true);
  assert.equal(look.coat, 5);
  assert.deepEqual(look.records, []);
  assert.deepEqual(forgeLookAnims(look).sort(), Object.values(RIDE_MOVES).sort());
  assert.ok(look.own.every((/** @type {any} */ rec) => rec.worn === 'sheath'));
  const foot = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }));
  assert.notEqual(dressedKey(look), dressedKey(foot));
});

test('FPL8: a person\'s look is whole once every layer its records and moves draw is drawn, nothing in a bare fist asked', () => {
  const listed = everyStrip();
  const bare = personDressLook(WARRIOR, slotsOf({}));
  assert.equal(dressedWhole(bare, listed), true, 'a bare fist, its jab and its moves');
  const dressed = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: kite }));
  assert.equal(dressedWhole(dressed, listed), true, 'a blade and a shield');
  const missing = new Set([...listed].filter((p) => !p.includes('/body_guard')));
  assert.equal(dressedWhole(dressed, missing), false, 'the guard\'s bare body missing');
});

test('FPL9: a person\'s dressing keeps the look it showed before, so a pair turning between its hands never composes again', async () => {
  const held = [];
  const looks = { a: { archive: 70000, base: 488 }, b: { archive: 70002, base: 488 } };
  const dressing = createDressing({ compose: async () => 1, hold: (archives) => held.push(archives), archiveOf: (/** @type {any} */ p) => looks[p.kit] ?? null, keep: 2 });
  const settle = () => new Promise((resolve) => setTimeout(resolve, 0));
  dressing.step({ kit: 'a' }, 'a');
  await settle();
  dressing.step({ kit: 'b' }, 'b');
  await settle();
  dressing.step({ kit: 'b' }, 'b');
  assert.deepEqual(held.at(-1), [70002, 70000], 'the blade\'s look held beside the gun\'s');
  dressing.step({ kit: 'none' }, 'none');
  assert.deepEqual(held.at(-1), [], 'no look: every one let go');
});

test('FPL10: a person\'s look is composed whole before it shows - its records and its own moves beside them', async () => {
  const asked = [];
  const made = await composeDressed({ archive: 70004 }, async (archive) => { asked.push(archive); return archive === 70004 ? 3 : 4; });
  assert.deepEqual(asked.sort(), [70004, 70005]);
  assert.equal(made, 7, 'a rider\'s look, no records at all, still shows: its count is a number, never null');
});

test('FPL11: a shield with an empty right fist still plays the shield\'s moves, its cut for the swing', () => {
  const look = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.LeftHand]: kite }));
  assert.equal(look.weapon, null);
  assert.equal(look.shield, 'shield_kite_iron');
  const anims = new Set(look.records.map((/** @type {any} */ rec) => rec.anim));
  for (const anim of ['guard', 'march', 'slash']) assert.ok(anims.has(anim), anim);
  assert.ok(!anims.has('thrust'), 'no jab: the shield is never drawn in it');
});

test('FPL12: a pair of blades stays as it is whichever struck; a blade and a gun is not one', () => {
  assert.equal(pairedBlades(slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: dagger })), true);
  assert.equal(pairedBlades(slotsOf({ [EQUIP_SLOTS.RightHand]: { templateIndex: 124, material: 0 }, [EQUIP_SLOTS.LeftHand]: dagger })), true, 'a mace');
  assert.equal(pairedBlades(slotsOf({ [EQUIP_SLOTS.RightHand]: { templateIndex: 122, material: 0 }, [EQUIP_SLOTS.LeftHand]: dagger })), false, 'a claymore takes both hands');
  assert.equal(pairedBlades(slotsOf({ [EQUIP_SLOTS.RightHand]: longsword })), false);
});

test('FPL13: a crossbow put away is slung on the back, either hand\'s, over a shield put away with it; a shield beside an axe, a Pistolet or a crossbow is slung while it is out', async () => {
  const { sheathOf } = await import('../../../src/systems/studioArt/forgeWardrobe.js');
  const { CROSSBOW_TEMPLATE } = await import('../../../src/characters/crossbowIds.js');
  const { PISTOLET_TEMPLATE } = await import('../../../src/characters/thunderlockIds.js');
  const drawn = { sheath_crossbow_dwarven: ['idle'], sheath_crossbow_iron: ['idle'] };
  const xbow = { templateIndex: CROSSBOW_TEMPLATE, material: 4 };
  assert.deepEqual(sheathOf(xbow, false, drawn), ['sheath_crossbow_dwarven']);
  assert.deepEqual(sheathOf(xbow, false, drawn, true), ['sheath_crossbow_dwarven'], 'the left hand\'s, on the back too');
  assert.deepEqual(sheathOf(xbow, true, drawn), [], 'in the hand, nothing worn');
  const looks = structuredClone(LOOKS);
  for (const body of ['male', 'female']) looks.bodies[body].layers.slung_shield_kite_iron ??= ['idle'];
  for (const right of [{ templateIndex: 127, material: 0 }, { templateIndex: PISTOLET_TEMPLATE, material: 0 }]) {
    const look = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: right, [EQUIP_SLOTS.LeftHand]: kite }), { looks });
    assert.equal(look.shield, undefined, `${right.templateIndex}: no shield's moves`);
    assert.ok(look.gear.includes('slung_shield_kite_iron'), `${right.templateIndex}: slung while it is out`);
    assert.ok(!look.gear.includes('shield_kite_iron'));
  }
  looks.bodies.male.layers.sheath_crossbow_dwarven = ['idle'];
  looks.bodies.male.layers.sheath_crossbow_dwarven_kite = ['idle'];
  const both = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: xbow, [EQUIP_SLOTS.LeftHand]: kite }), { looks });
  assert.ok(both.sheath.gear.includes('sheath_crossbow_dwarven_kite'), 'put away with a kite shield: the crossbow over the kites');
  assert.ok(!both.sheath.gear.includes('sheath_crossbow_dwarven'));
  const alone = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: xbow }), { looks });
  assert.ok(alone.sheath.gear.includes('sheath_crossbow_dwarven'), 'alone: nearest the back');
  const blade = personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: kite }), { looks });
  assert.equal(blade.gear.includes('slung_shield_kite_iron'), !blade.shield, 'a blade holds it on the arm, never slung as well');
});

test('FPL14: a torch lit in an empty left hand is held up where a shield is with the weapon drawn, carried ahead at rest with it put away, and left off the wall', () => {
  const looks = structuredClone(LOOKS);
  // the moves the forge draws it in (tools/sprite-forge/torch3p.py ANIMS)
  const TORCH_ANIMS = ['guard', 'march', 'slash', 'hurt', 'idle_bow', 'walk_bow', 'hurt_bow', 'cast', 'run', 'crouch_idle', 'crouch_walk', 'jump'];
  for (const body of ['male', 'female']) looks.bodies[body].layers[TORCH_LAYER] = TORCH_ANIMS.filter((a) => looks.bodies[body].anims[a]);
  const sword = slotsOf({ [EQUIP_SLOTS.RightHand]: longsword });
  const listed = new Set([...everyStrip(), ...['male'].flatMap((b) => TORCH_ANIMS.flatMap((a) => [layerPath(b, TORCH_LAYER, a), layerPath(b, TORCH_LAYER, a, true)]))]);
  const lit = personDressLook(WARRIOR, sword, { torch: true, looks, listed });
  assert.equal(lit.torch, TORCH_LAYER);
  assert.ok(lit.gear.includes(TORCH_LAYER), 'held, the weapon drawn');
  assert.ok(lit.sheath.gear.includes(TORCH_LAYER), 'and put away');
  const anims = new Set(lit.records.map((/** @type {any} */ rec) => rec.anim));
  for (const a of ['guard', 'march', 'slash']) assert.ok(anims.has(a), `drawn: the shield's ${a}`);
  for (const a of ['idle', 'walk', 'attack_axe', 'attack_sword']) assert.ok(!anims.has(a), `never the class ${a}`);
  for (const [as, anim] of [['idle', 'idle_bow'], ['walk', 'walk_bow'], ['hurt', 'hurt_bow']]) {
    const at = personMove(lit, as, 0, true);
    assert.ok(at >= 0 && lit.own[at].anim === anim, `put away, the ${as} is the bow at rest's: the fist carried ahead`);
  }
  for (const move of ['run', 'jump', 'climb']) assert.ok(personMove(lit, move, 0, true) >= 0, `the ${move}: on the wall it is not drawn, so it never keeps the climb`);
  assert.ok(personMove(lit, 'run', 0, false) >= 0, 'the run held');
  assert.ok(dressedWhole(lit, listed, looks), 'whole once drawn');
  for (const rec of [...lit.records, ...lit.own].filter((/** @type {any} */ r) => TORCH_ANIMS.includes(r.anim))) {
    assert.ok(layersOf(lookAs(lit, rec), rec.anim, looks).includes(TORCH_LAYER), `${rec.anim}${rec.worn ? ' worn' : ''}: in the fist`);
  }
  assert.notEqual(dressedKey(lit), dressedKey(personDressLook(WARRIOR, sword, { looks, listed })), 'a look of its own');
  const bare = personDressLook(WARRIOR, slotsOf({}), { torch: true, looks });
  assert.equal(bare.torch, TORCH_LAYER, 'a bare fist holds it too');
  assert.ok(bare.records.some((/** @type {any} */ rec) => rec.anim === 'slash') && !bare.records.some((/** @type {any} */ rec) => rec.anim === 'thrust'), 'and cuts, never jabs');
  for (const [why, slots, how] of [['a shield', { [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: kite }, {}],
    ['a pair', { [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: dagger }, { paired: true }],
    ['a second weapon', { [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: dagger }, {}]]) {
    assert.ok(!personDressLook(WARRIOR, slotsOf(slots), { torch: true, looks, ...how }).gear.includes(TORCH_LAYER), `${why}: the left hand is taken`);
  }
  const unlit = structuredClone(LOOKS);
  for (const body of ['male', 'female']) delete unlit.bodies[body].layers[TORCH_LAYER];
  assert.ok(!personDressLook(WARRIOR, sword, { torch: true, looks: unlit }).gear.includes(TORCH_LAYER), 'not drawn: none');
  assert.ok(!personDressLook(WARRIOR, sword, { torch: true, mounted: true, looks }).gear.includes(TORCH_LAYER), 'in the saddle: the reins');
});

test('FPL15: a player casts their own cast where the body draws it, the light in the hand, answering for the spell; else the class\'s spell', () => {
  const sword = slotsOf({ [EQUIP_SLOTS.RightHand]: longsword });
  const before = personDressLook(WARRIOR, sword);
  const spell = personMove(before, 'spell', 0, true);
  assert.ok(spell >= 0 && before.own[spell].anim === (LOOKS.bodies.male.anims[CAST_MOVE] ? CAST_MOVE : 'spell'), 'the studio as drawn');
  const looks = structuredClone(LOOKS);
  for (const body of ['male', 'female']) {
    looks.bodies[body].anims[CAST_MOVE] = { frames: 4 };
    for (const [layer, anims] of Object.entries(looks.bodies[body].layers)) if (anims.includes('spell') && !/^(sword|axe|staff|dagger|mace|flail|warhammer|spark)(_|$)/.test(layer)) anims.push(CAST_MOVE);
    looks.bodies[body].layers[SPARK_LAYER] = ['spell', CAST_MOVE];
  }
  const look = personDressLook(WARRIOR, sword, { looks });
  const at = personMove(look, 'spell', 2, true);
  assert.ok(at >= 0, 'the spell table finds it');
  assert.equal(look.own[at].anim, CAST_MOVE, 'the player\'s own cast');
  assert.ok(layersOf(lookAs(look, look.own[at]), CAST_MOVE, looks).includes(SPARK_LAYER), 'the light in the hand');
  assert.ok(!layersOf(lookAs(look, look.own[at]), CAST_MOVE, looks).some((l) => /^sword/.test(l)), 'the weapon put away');
  assert.ok(!look.own.some((rec) => rec.anim === 'spell'), 'never the class\'s spell besides');
  const listed = new Set([...everyStrip(), ...['male'].flatMap((b) => Object.entries(looks.bodies[b].layers).filter(([, a]) => a.includes(CAST_MOVE)).flatMap(([l]) => [layerPath(b, l, CAST_MOVE), layerPath(b, l, CAST_MOVE, true)]))]);
  assert.ok(dressedWhole(look, listed, looks), 'whole once drawn');
});

test('FPL16: a pair\'s left fist draws its own weapon where its layer is drawn, else the class sword', () => {
  const pair = (/** @type {any} */ left, /** @type {any} */ looks) => personDressLook(WARRIOR, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: left }), { paired: true, ...(looks ? { looks } : {}) });
  const mace = { templateIndex: 124, material: 0 };
  const looks = structuredClone(LOOKS);
  for (const body of ['male', 'female']) for (const layer of ['dagger_iron_l', 'mace_iron_l']) looks.bodies[body].layers[layer] = ['twinguard', 'twinmarch', 'twinslash'];
  assert.equal(pair(dagger, looks).off, 'dagger_iron_l', 'an iron dagger is an iron dagger');
  assert.equal(pair(mace, looks).off, 'mace_iron_l', 'a mace a mace');
  delete looks.bodies.male.layers.mace_iron_l;
  assert.equal(pair(mace, looks).off, 'sword_l', 'not drawn: the class sword');
  const off = pair(dagger, looks);
  assert.ok(off.records.some((/** @type {any} */ rec) => rec.anim === 'twinguard'), 'the twin moves');
});
