// The potion effects that work on the body and the senses (src/systems/spell/potionEffects.js): the Fire, Frost and
// Lightning Shield, Feather and Burden, Swift Swim, Night Eye (render/nightEye.js) and Recall.
import { test } from 'node:test';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { applySpell, tickActiveEffects } from '../../../src/systems/effects.js';
import { maxFatigue } from '../../../src/systems/statMods.js';
import { ENDABLE_KINDS, liveBundles, canEndBundle } from '../../../src/systems/mysticism.js';
import { elementalResistanceChance } from '../../../src/systems/spellcast.js';
import { carriedWeight } from '../../../src/systems/inventory.js';
import { swimSpeed, PlayerMotor } from '../../../src/player/motor.js';
import { Collider } from '../../../src/player/collider.js';
import { motorStats } from '../../../src/scenes/shared.js';
import { Renderer } from '../../../src/render/renderer.js';
import { ENTRY_WORDS } from '../../../src/ui/hud/statusTips.js';
import {
  nightEyeColour,
  nightEyeAmbient,
  nightEyeTrilight,
  sceneLightOf,
  NIGHT_EYE_LEVEL,
  NIGHT_EYE_MAX_GAIN,
} from '../../../src/render/nightEye.js';
import {
  LASTING_EFFECT_KEYS as L,
  ELEMENTAL_SHIELD_KEYS as S,
  ELEMENTAL_SHIELD_MAX,
  RECALL_KEY,
  POTION_EFFECT_KINDS,
  SWIFT_SWIM_MAX,
  lastingPotionSpec,
  elementalShieldElement,
  isRecallEffect,
  carriedShiftKg,
  swimBoost,
} from '../../../src/systems/spell/potionEffects.js';

/** Settings that roll one magnitude and last `rounds`, as a mixed potion's effect will carry them. */
const fixed = (magnitude, rounds) => ({
  durationBase: rounds, durationMod: 0, durationPerLevel: 1,
  chanceBase: 100, chanceMod: 0, chancePerLevel: 1,
  magnitudeBaseLow: magnitude, magnitudeBaseHigh: magnitude, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1,
});
const keyed = (key, magnitude, rounds = 5) => ({ type: -1, subType: -1, key, ...fixed(magnitude, rounds) });
const potion = (...effects) => ({ name: 'Potion', rangeType: 0, element: 4, bundleType: 'potion', effects });
/** A Shield spell (Alteration 35) and an Elemental Resistance of Fire (8,0), cast on myself. */
const shieldSpell = (pool, rounds = 5) => ({ name: 'Shield', rangeType: 0, element: 4, effects: [{ type: 35, subType: -1, ...fixed(pool, rounds) }] });
const resistFireSpell = (chance, rounds = 5) => ({
  name: 'Resist Fire', rangeType: 0, element: 4,
  effects: [{ type: 8, subType: 0, ...fixed(0, rounds), chanceBase: chance }],
});

const body = (over = {}) => {
  const e = {
    isPlayer: true, level: 5, maxHealth: 100, health: 100, maxMagicka: 50, magicka: 50, fatigue: 0,
    stats: { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 },
    skills: [], activeEffects: [], spells: [], items: [], goldPieces: 0, ...over,
  };
  e.fatigue = maxFatigue(e);
  return e;
};
const drink = (e, bundle) => applySpell(bundle, e.level, e, {}, () => 0.5, null, { bypassSavingThrows: true, bypassChance: true });
const cast = (e, spell) => applySpell(spell, e.level, e, {}, () => 0.5, { entity: e }, {});
const entriesOf = (e, kind) => e.activeEffects.filter((a) => a.kind === kind && !a.ended);
const tickAll = (e, n) => {
  for (let i = 0; i < n; i++) tickActiveEffects(e, {});
};

test('the keys land as their kinds; Feather, Swift Swim and Night Eye are buffs the player may end, Burden a harm (mutants: a key unmapped; an element moved; a harm made endable)', () => {
  assert.deepEqual(lastingPotionSpec({ key: L.feather }), { kind: 'feather' });
  assert.deepEqual(lastingPotionSpec({ key: L.burden }), { kind: 'burden' });
  assert.deepEqual(lastingPotionSpec({ key: L.swiftSwim }), { kind: 'swiftSwim' });
  assert.deepEqual(lastingPotionSpec({ key: L.nightEye }), { kind: 'nightEye', bare: true });
  assert.equal(elementalShieldElement({ key: S.fire }), 0, 'Fire');
  assert.equal(elementalShieldElement({ key: S.frost }), 1, 'Frost');
  assert.equal(elementalShieldElement({ key: S.shock }), 3, 'Shock, past Disease or Poison');
  assert.equal(elementalShieldElement({ key: 'ElementalResistance-Fire' }), null, "DFU's own resistance is not one");
  assert.equal(isRecallEffect({ key: RECALL_KEY }), true);
  assert.equal(isRecallEffect({ type: 43, subType: 255 }), false, "DFU's Teleport is not Recall");
  for (const k of ['feather', 'swiftSwim', 'nightEye']) assert.ok(POTION_EFFECT_KINDS.includes(k) && ENDABLE_KINDS.has(k), `${k} may be ended`);
  assert.ok(!ENDABLE_KINDS.has('burden'), 'Burden is a harm');
});

test('an elemental shield lands a Shield pool and its element\'s ward at once, each capped at 50 (mutants: a half dropped; the cap lifted; the element read wrong)', () => {
  const e = body();
  const r = drink(e, potion(keyed(S.fire, 30, 6)));
  assert.equal(r.buffs, 1);
  const [pool] = entriesOf(e, 'shield');
  assert.equal(pool.startingShield, 30);
  assert.equal(pool.shieldRemaining, 30);
  const [ward] = entriesOf(e, 'elementalResistance');
  assert.deepEqual([ward.element, ward.chance], [0, 30]);
  assert.equal(elementalResistanceChance(e, 0), 30, 'the ward is the game\'s own Resist Fire');
  assert.equal(elementalResistanceChance(e, 1), 0, 'and no other element\'s');

  const strong = body();
  drink(strong, potion(keyed(S.shock, 80)));
  assert.equal(entriesOf(strong, 'shield')[0].startingShield, ELEMENTAL_SHIELD_MAX);
  assert.equal(elementalResistanceChance(strong, 3), ELEMENTAL_SHIELD_MAX);
  const frost = body();
  drink(frost, potion(keyed(S.frost, 20)));
  assert.equal(elementalResistanceChance(frost, 1), 20);
  const none = body();
  assert.equal(drink(none, potion(keyed(S.fire, 0))).buffs ?? 0, 0, 'no magnitude, no shield');
  assert.equal(none.activeEffects.length, 0);
});

test('an elemental shield joins a Shield and a ward in force as a recast does: the pool tops up to its first size, the ward keeps its chance (mutants: a second pool stood; the pool past its first size; the ward\'s chance replaced)', () => {
  const e = body();
  cast(e, shieldSpell(40, 3));
  cast(e, resistFireSpell(20, 3));
  const [pool] = entriesOf(e, 'shield');
  pool.shieldRemaining = 10;
  drink(e, potion(keyed(S.fire, 25, 8)));
  assert.equal(entriesOf(e, 'shield').length, 1, 'one pool');
  assert.equal(pool.shieldRemaining, 35, '10 left, and 25 more');
  drink(e, potion(keyed(S.fire, 25, 8)));
  assert.equal(pool.shieldRemaining, 40, 'never past the first pool of 40');
  assert.ok(pool.roundsRemaining >= 7, 'its rounds renewed to the potion\'s');
  const wards = entriesOf(e, 'elementalResistance');
  assert.equal(wards.length, 1, 'one ward of fire');
  assert.equal(wards[0].chance, 20, 'the ward in force keeps its own chance');
  assert.ok(wards[0].roundsRemaining >= 7);
  // a ward of another element stands beside it
  drink(e, potion(keyed(S.frost, 15)));
  assert.equal(entriesOf(e, 'elementalResistance').length, 2);
  // the shield's bundle is the player's to end: both halves are buffs
  const fresh = body();
  drink(fresh, potion(keyed(S.fire, 10)));
  assert.equal(canEndBundle(liveBundles(fresh)[0]), true);
});

test('Feather lightens the load and Burden adds to it, every reader of carriedWeight following, never below nothing (mutants: the sign turned; the floor gone; the floor lifting a debt)', () => {
  const e = body({ goldPieces: 8000 });   // 20 kg of coin
  assert.equal(carriedWeight(e), 20);
  drink(e, potion(keyed(L.feather, 5, 3)));
  assert.equal(carriedShiftKg(e), -5);
  assert.equal(carriedWeight(e), 15);
  drink(e, potion(keyed(L.burden, 12, 3)));
  assert.equal(carriedWeight(e), 27, 'Burden adds, and both stack');
  drink(e, potion(keyed(L.feather, 100, 3)));
  assert.equal(carriedWeight(e), 0, 'Feather never takes the load below nothing');
  tickAll(e, 4);
  assert.equal(entriesOf(e, 'feather').length + entriesOf(e, 'burden').length, 0, 'all three end');
  assert.equal(carriedWeight(e), 20, 'the load is the pack\'s own again');
  assert.equal(carriedWeight(body()), 0);
  const owed = body({ goldPieces: -8000 });
  drink(owed, potion(keyed(L.feather, 5, 3)));
  assert.equal(carriedWeight(owed), -20, 'a purse below nothing still reads below it, which the purse checks look for');
  drink(owed, potion(keyed(L.burden, 12, 3)));
  assert.equal(carriedWeight(owed), -13, 'Feather and Burden summed: 7 kg more');
});

test('Swift Swim multiplies swimming speed by its per cent, every one summed, at most double; the motor reads it through motorStats (mutants: the cap lifted; the boost not passed; the getter fixed at 1)', () => {
  const e = body();
  assert.equal(swimBoost(e), 1);
  assert.equal(motorStats(e).swimBoost, 1);
  drink(e, potion(keyed(L.swiftSwim, 30)));
  assert.equal(swimBoost(e), 1.3);
  drink(e, potion(keyed(L.swiftSwim, 50)));
  assert.equal(swimBoost(e), 1.8, 'two potions stack');
  drink(e, potion(keyed(L.swiftSwim, 90)));
  assert.equal(swimBoost(e), 1 + SWIFT_SWIM_MAX / 100, 'at most double');
  assert.equal(motorStats(e).swimBoost, 2);
  assert.equal(swimSpeed(8, 50), 8 * 0.25 + 2, "DFU's GetSwimSpeed, unchanged without a boost");
  assert.equal(swimSpeed(8, 50, 2), 2 * (8 * 0.25 + 2));
  const swimmer = body();
  const motor = new PlayerMotor(new Collider(() => 0), motorStats(swimmer));
  const plain = motor.swimSpeedNow();
  drink(swimmer, potion(keyed(L.swiftSwim, 50)));
  assert.ok(Math.abs(motor.swimSpeedNow() / plain - 1.5) < 1e-9, 'the motor swims half again as fast');
});

test('Night Eye lands with no magnitude and lasts its duration (mutants: a bare effect refused)', () => {
  const e = body();
  assert.equal(drink(e, potion(keyed(L.nightEye, 0, 3))).lasting, 1, 'duration only');
  assert.equal(entriesOf(e, 'nightEye').length, 1);
  tickAll(e, 3);
  assert.equal(entriesOf(e, 'nightEye').length, 0);
  assert.equal(drink(e, potion(keyed(L.nightEye, 0, 0))).lasting ?? 0, 0, 'no round, no Night Eye');
  assert.equal(drink(e, potion(keyed(L.feather, 0, 3))).lasting ?? 0, 0, 'a Feather of nothing does not land');
});

test('Night Eye lifts a dark ambient toward the default ambient in its own hue, at most six times; a bright or black light stays (mutants: the gain uncapped; a bright light lifted; the hue lost)', () => {
  const close = (a, b) => a.every((v, i) => Math.abs(v - b[i]) < 1e-6);
  assert.ok(close(nightEyeColour([0.12, 0.12, 0.12]), [0.45, 0.45, 0.45]), "a dungeon's ambient reaches the default");
  assert.ok(close(nightEyeColour([0.05, 0.1, 0.15]), [0.15, 0.3, 0.45]), 'a blue night stays blue');
  assert.ok(close(nightEyeColour([0.01, 0.02, 0.05]), [0.06, 0.12, 0.3]), `at most ${NIGHT_EYE_MAX_GAIN} times`);
  assert.ok(close(nightEyeColour([0.6, 0.5, 0.4]), [0.6, 0.5, 0.4]), 'daylight stays');
  assert.ok(close(nightEyeColour([NIGHT_EYE_LEVEL, 0, 0]), [NIGHT_EYE_LEVEL, 0, 0]));
  assert.ok(close(nightEyeColour([0, 0, 0]), [0, 0, 0]), 'black stays black');
});

test('a lifted light remembers the scene\'s own: a saved and restored light is never lifted twice, and off puts the scene\'s own back (mutants: the lift read as the scene\'s; the trilight left dark)', () => {
  const own = new Float32Array([0.1, 0.1, 0.1]);
  const lit = nightEyeAmbient(own);
  assert.equal(sceneLightOf(lit), own);
  assert.equal(sceneLightOf(own), own);
  const again = nightEyeAmbient(lit);
  assert.ok(Math.abs(again[0] - 0.45) < 1e-6, 'lifted from the scene\'s own, not from the lift');
  own.fill(0.05);   // an owner that changes its colour in place is followed on the next lift
  assert.ok(Math.abs(nightEyeAmbient(again)[0] - 0.3) < 1e-6);
  const tri = { sky: new Float32Array([0.1, 0.1, 0.1]), ground: new Float32Array([0.05, 0.05, 0.05]) };
  const litTri = nightEyeTrilight(tri);
  assert.ok(Math.abs(litTri.sky[0] - 0.45) < 1e-6 && Math.abs(litTri.ground[0] - 0.3) < 1e-6);
  assert.equal(nightEyeTrilight(litTri), litTri, 'a lifted trilight is kept as it is');
  assert.equal(sceneLightOf(litTri), tri);
  assert.equal(nightEyeTrilight(null), null);

  // The renderer: on lifts the light in force and each new light set; off puts the scene's own back.
  const r = Object.assign(Object.create(Renderer.prototype), { _ambient: new Float32Array([0.1, 0.1, 0.1]), _ambientTri: null, _nightEyeOn: false, _frameStamp: 0, _sunScale: 0 });
  const scene = r._ambient;
  r.setNightEye(false);
  assert.equal(r._ambient, scene, 'off with nothing lifted changes nothing');
  r.setNightEye(true);
  assert.ok(Math.abs(r._ambient[0] - 0.45) < 1e-6);
  const dungeon = new Float32Array([0.06, 0.06, 0.06]);
  r.setLighting(dungeon, 0, null, { sky: [0.1, 0.1, 0.1], ground: [0.05, 0.05, 0.05] });
  assert.ok(Math.abs(r._ambient[0] - 0.36) < 1e-6, 'a light set while it lasts is lifted at once');
  assert.ok(Math.abs(r._ambientTri.sky[0] - 0.45) < 1e-6, 'and the trilight with it');
  const saved = r._ambient;
  r.setLighting(new Float32Array([1, 1, 1]), 0);   // a panel's own light...
  r._ambient = saved;   // ...and the save put back, as the passes do
  r.setNightEye(true);
  assert.ok(Math.abs(r._ambient[0] - 0.36) < 1e-6, 'never lifted twice');
  r.setNightEye(false);
  assert.equal(r._ambient, dungeon, 'off: the scene\'s own light');
});

test('Recall raises its marker on a CasterOnly arrival only, the rest of the bottle landing (mutants: the marker on any arrival)', () => {
  const e = body();
  const r = drink(e, potion(keyed(RECALL_KEY, 0, 0), keyed(L.feather, 5)));
  assert.equal(r.recall, true);
  assert.equal(entriesOf(e, 'feather').length, 1, 'the rest of the bottle lands');
  assert.equal(e.activeEffects.some((a) => a.kind === 'recall'), false, 'Recall itself leaves no entry');
  const thrown = applySpell({ ...potion(keyed(RECALL_KEY, 0, 0)), rangeType: 2 }, 1, body(), {}, () => 0.5, null, { bypassSavingThrows: true, bypassChance: true });
  assert.ok(!thrown.recall, 'only a CasterOnly arrival');
});

test('the status tips say what each entry does (mutants: a tip dropped; Swift Swim past its cap)', () => {
  assert.match(ENTRY_WORDS.feather({ magnitude: 12 }), /12 kg less/);
  assert.match(ENTRY_WORDS.burden({ magnitude: 7.4 }), /7 kg more/);
  assert.match(ENTRY_WORDS.swiftSwim({ magnitude: 140 }), /100% faster/);
  assert.match(ENTRY_WORDS.nightEye({}), /dark/);
});

test('the scenes wire them: the player\'s magic asks Night Eye each frame and hands a Recall to the Teleport seam, refused as a Teleport spell is; every host takes the anchor at once (mutants: the ask dropped; the flag not passed; the stroke unboosted)', () => {
  const read = (p) => readFileSync(new URL(`../../../src/scenes/${p}`, import.meta.url), 'utf8');
  const hm = read('hostMagic.js');
  assert.ok(hm.includes("renderer?.setNightEye?.(hasActiveEffect(playerEntity, 'nightEye'));"));
  assert.ok(hm.includes('if (why) say(why);\n      else onTeleport?.({ recall: true });'));
  assert.ok(hm.includes('spellRefusal?.(asTeleport) ?? sandSpellRefusal(asTeleport) ?? pvpSpellRefusal(asTeleport)'));
  const both = 'onTeleport: (o) => (o?.recall ? recallToAnchor() : teleportPrompt()),';
  for (const host of ['world.js', 'exterior.js']) assert.equal(read(host).split(both).length - 1, 2, `${host}: its own magic and the modes it mounts`);
  assert.ok(read('worldModes.js').includes('onTeleport: host.onTeleport ? (o) => host.onTeleport(o) : null,'));
  assert.ok(read('dungeonContext.js').includes('if (opts.onTeleport) { opts.onTeleport(o); return; }'));
  const motor = readFileSync(new URL('../../../src/player/motor.js', import.meta.url), 'utf8');
  assert.ok(motor.includes('speed = swimSpeed(speed, this.stats.swimming ?? 0, this.stats.swimBoost ?? 1);'), 'the swim stroke too');
});
