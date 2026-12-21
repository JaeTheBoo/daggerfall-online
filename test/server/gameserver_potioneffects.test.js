// The game server and a potion's keyed effects (src/systems/spell/potionEffects.js): a save's told entries of their
// kinds count for nothing, a bottle the server judged lands them on the seat's target and the sheet every roll reads
// wears them, the count is credited for what a Fortify of a vital raises and what a temporary Drain gives back, an
// elemental shield raises the count's Shield pool, and a page swimming under Swift Swim moves as free movement.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { characterSave } from '../../tools/lib/playStage.mjs';
import { recordStats } from '../../game-server/src/character.js';
import { SeatMagic } from '../../game-server/src/seatMagic.js';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { magicFiles } from '../../game-server/src/magicFiles.js';
import { toldOff } from '../../game-server/src/seatBuffs.js';
import { overridePotionRecipes, potionRecipeKey } from '../../src/systems/potions.js';
import { POTION_EFFECT_KEYS, LASTING_EFFECT_KEYS, ELEMENTAL_SHIELD_KEYS, fortifiedBlow, blindToHit } from '../../src/systems/spell/potionEffects.js';
import { liveStat, liveStatTotal, fortifyPoolOn } from '../../src/systems/statMods.js';
import { readGsVit } from '../../src/net/gsWire.js';
import { unmodelled } from '../../src/scenes/gsShadowHost.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

/** Orc Strength: Fortify Strength on the caster, in SPELLS.STD. */
const ORC_STRENGTH = 82;
/** Test recipes, one keyed effect each at a fixed magnitude and duration, keyed by ingredients no real recipe uses. */
const RECIPES = [];
/** The recipe key of a test bottle of `effect` at `magnitude` (or between `low` and it) for `rounds`. */
function bottleOf(effect, magnitude, rounds, low = magnitude) {
  const ingredients = [900 + RECIPES.length, 950 + RECIPES.length];
  RECIPES.push({ name: `test${RECIPES.length}`, price: 1, ingredients, effect, displayName: effect, textureRecord: 0, settings: { magnitudeBaseLow: low, magnitudeBaseHigh: magnitude, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, durationBase: rounds, durationMod: 0 } });
  overridePotionRecipes(RECIPES);
  return potionRecipeKey(ingredients);
}
after(() => overridePotionRecipes([]));

/** A fighter's record seated in a room whose count is held, with the room's magic beside it. */
async function seated() {
  const { spellsByIndex } = await magicFiles({ arena2: ARENA2 });
  const read = await recordStats(await characterSave(ARENA2, { name: 'Ann', kind: 'fighter', level: 10 }), { arena2: ARENA2 });
  const room = { log: () => {}, key: 'dungeon:test', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
  room.vitals = new RoomVitals(room, { mode: 'enforce' });
  const magic = new SeatMagic({ rolls: () => 0, std: () => spellsByIndex, openedOf: () => 0, vitals: room.vitals, roundMs: ROUND_MS });
  room.spells = { magic };
  const sent = [];
  const carry = {};
  const seat = { account: 'acct', ci: 'r1', name: 'Ann', rid: 'relay0001', sheet: read.sheet, sheetFrom: 'record', level: 10, events: { carry }, sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  room.vitals.join(seat, { vt: true, signed: 10 }, 0);
  return { room, magic, seat, sheet: read.sheet, sent, carry, spellsByIndex };
}

/** Drinks a granted bottle of recipe `key` on the room's magic at `nowMs`. */
function drink(magic, seat, key, nowMs = 0) {
  magic.granted(seat, 1, nowMs);
  assert.equal(magic.drank(seat, key, nowMs), true, 'the bottle is judged');
}

test('potion server: a save\'s told entries of a potion\'s kinds count for nothing: no Fortify Attack, Fortify Health, Blind or Drain', { skip }, async () => {
  const save = JSON.parse(await characterSave(ARENA2, { name: 'Ann', kind: 'fighter', level: 10 }));
  const plain = (await recordStats(JSON.stringify(save), { arena2: ARENA2 })).sheet;
  save.activeEffects = [
    { kind: 'fortifyAttack', magnitude: 900, roundsRemaining: 9999 },
    { kind: 'fortifyPool', pool: 'health', magnitude: 300, given: 0, roundsRemaining: 9999 },
    { kind: 'blind', magnitude: 20, roundsRemaining: 99 },
    { kind: 'tempDrainAttribute', stat: 'strength', magnitude: 5, roundsRemaining: 99 },
  ];
  const sheet = (await recordStats(JSON.stringify(save), { arena2: ARENA2 })).sheet;
  assert.equal(fortifiedBlow(sheet, 100), 100, 'no told Fortify Attack in a blow');
  assert.equal(sheet.maxHealth, plain.maxHealth, 'no told Fortify Health in the maximum');
  assert.equal(blindToHit(sheet), 0);
  assert.equal(liveStat(sheet, 'strength'), liveStat(plain, 'strength'));
  const told = { activeEffects: [{ kind: 'fortifyAttack', magnitude: 9 }, { kind: 'blind', magnitude: 9 }, { kind: 'swiftSwim', magnitude: 9 }, { kind: 'disease', statMods: {} }] };
  assert.equal(toldOff(told), 2, 'two of them raised something');
  assert.deepEqual(told.activeEffects, [{ kind: 'disease', statMods: {} }]);
});

test('potion server: a judged bottle lands its keyed effects, the sheet wears them, one Fortify of each, and they go with the character', { skip }, async () => {
  const { magic, seat, sheet, carry, spellsByIndex } = await seated();
  const strength = liveStatTotal(sheet, 'strength');
  drink(magic, seat, bottleOf(POTION_EFFECT_KEYS.fortifyAttack, 40, 30));
  assert.equal(fortifiedBlow(sheet, 100), 140, 'a blow the server rolls reads it');
  drink(magic, seat, bottleOf(POTION_EFFECT_KEYS.fortifyAttack, 20, 30));
  assert.equal(fortifiedBlow(sheet, 100), 140, 'a weaker one is refused, as online on the page');
  drink(magic, seat, bottleOf(POTION_EFFECT_KEYS.fortifyAttack, 60, 30));
  assert.equal(fortifiedBlow(sheet, 100), 160, 'a stronger one replaces it');
  drink(magic, seat, bottleOf(POTION_EFFECT_KEYS.fortifyAttack, 70, 30, 10));
  assert.equal(fortifiedBlow(sheet, 100), 170, 'a bottle lands at its most, whatever the room\'s dice say');
  drink(magic, seat, bottleOf(LASTING_EFFECT_KEYS.blind, 10, 5));
  drink(magic, seat, bottleOf(LASTING_EFFECT_KEYS.blind, 10, 5));
  assert.equal(blindToHit(sheet), 20, 'a Blind stacks');
  drink(magic, seat, bottleOf(LASTING_EFFECT_KEYS.drainStrength, 5, 5));
  assert.equal(liveStatTotal(sheet, 'strength'), strength - 5, 'a temporary Drain in the attribute');
  magic.selfCast(seat, spellsByIndex.get(ORC_STRENGTH), 10, 0);
  const spell = liveStatTotal(sheet, 'strength') - (strength - 5);
  assert.ok(spell > 0, 'a Fortify Strength spell');
  drink(magic, seat, bottleOf('9,0', spell + 7, 30));
  assert.equal(liveStatTotal(sheet, 'strength'), strength - 5 + spell + 7, 'beside it a bottle\'s Fortify Strength counts only as the stronger, as online on the page');
  drink(magic, seat, bottleOf(LASTING_EFFECT_KEYS.weaknessFire, 25, 5));
  assert.ok(magic.targetOf(seat).activeEffects.some((a) => a.kind === 'elementWeakness' && a.element === 'fire'), 'a Weakness on the target a foe\'s spell meets');
  // the short ones run out in the room's rounds and leave the sheet
  for (let k = 1; k <= 8; k++) magic.step(k * ROUND_MS);
  assert.deepEqual([blindToHit(sheet), liveStatTotal(sheet, 'strength'), fortifiedBlow(sheet, 100)], [0, strength + spell + 7, 170]);
  magic.park(seat, 1_000);
  assert.ok(carry.buffs.some((a) => a.kind === 'fortifyAttack' && a.magnitude === 70), 'the Fortify goes with the character');
  assert.equal(fortifiedBlow(sheet, 100), 100, 'and off this room\'s sheet');
});

test('potion server: a Fortify Health bottle raises the maximum before the report\'s rise is paid, and credits what it raised', { skip }, async () => {
  const { room, seat, sheet, sent } = await seated();
  const before = sheet.maxHealth;
  room.vitals.report(seat, readGsVit({ t: 'vit', n: 1, w: 0, h: before, hm: before }), 0);
  const gain = fortifyPoolOn({ activeEffects: [{ kind: 'fortifyPool', pool: 'health', magnitude: 100 }] }, 'health', before);
  assert.ok(gain > before / 2, 'past the slack a shown maximum is allowed');
  seat.vitals.credit = 0;
  const key = bottleOf(POTION_EFFECT_KEYS.fortifyHealth, 100, 30);
  room.spells.magic.granted(seat, 1, 0);
  const r = room.vitals.report(seat, readGsVit({ t: 'vit', n: 2, w: 0, h: before + gain, hm: before + gain, p: [key] }), 100);
  assert.deepEqual(r, { hp: before + gain }, 'the whole rise paid');
  assert.equal(seat.vitals.max, before + gain);
  assert.equal(sent.filter((f) => f.t === 'vit' && f.c).length, 0, 'no cut');
});

test('potion server: a temporary Drain credits what it took as it ends or is dispelled', { skip }, async () => {
  const { room, magic, seat, spellsByIndex } = await seated();
  const gains = [];
  const gain = room.vitals.gain.bind(room.vitals);
  room.vitals.gain = (s, g, nowMs) => {
    gains.push(g);
    gain(s, g, nowMs);
  };
  drink(magic, seat, bottleOf(LASTING_EFFECT_KEYS.drainHealth, 20, 3));
  assert.deepEqual(gains, [], 'it takes, and the page reports the loss');
  for (let k = 1; k <= 5; k++) magic.step(k * ROUND_MS);
  assert.deepEqual(gains, [{ h: 20, m: 0, f: 0 }], 'its end gives it back');
  drink(magic, seat, bottleOf(LASTING_EFFECT_KEYS.drainHealth, 15, 30), 6 * ROUND_MS);
  const dispel = [...spellsByIndex.values()].find((s) => s?.effects?.some((e) => e?.type === 6 && (e.subType & 0xff) === 0));
  magic.selfCast(seat, dispel, 10, 7 * ROUND_MS);
  assert.deepEqual(gains.at(-1), { h: 15, m: 0, f: 0 }, 'a Dispel gives it back too');
});

test('potion server: an elemental shield raises the count\'s Shield pool, at most 50, and stands its ward on the target', { skip }, async () => {
  const { magic, seat } = await seated();
  drink(magic, seat, bottleOf(ELEMENTAL_SHIELD_KEYS.fire, 80, 10));
  assert.equal(seat.vitals.g.shield, 50);
  assert.ok(seat.vitals.g.shieldUntil > 10 * ROUND_MS, 'for its rounds');
  assert.ok(seat.vitals.g.shieldShare > 0, 'by the drinker\'s own rule');
  assert.ok(magic.targetOf(seat).activeEffects.some((a) => a.kind === 'elementalResistance' && a.element === 0 && a.chance === 50));
});

test('potion server: a foe\'s spell lands on the count\'s health and maxima without writing them into the record\'s own', { skip }, async () => {
  const { magic, seat, sheet, spellsByIndex } = await seated();
  const [max, raw] = [sheet.maxHealth, sheet.rawMaxHealth];
  seat.vitals.max = max + 37;
  const spell = spellsByIndex.get(50);
  for (let k = 0; k < 3; k++) magic.land(seat, { entity: { level: 5 } }, spell, k * 1000, {});
  assert.deepEqual([sheet.maxHealth, sheet.rawMaxHealth], [max, raw]);
  assert.equal(magic.targetOf(seat).maxHealth, max, 'the target reads the sheet\'s own between landings');
});

test('potion server: a page swimming under Swift Swim moves as free movement, which the server holds to a speed and the walls', () => {
  const motor = (swimBoost) => ({ swimming: true, swimSpeedScale: 1, stats: { swimBoost } });
  assert.equal(unmodelled(motor(1)), false);
  assert.equal(unmodelled(motor(1.5)), true);
  assert.equal(unmodelled({ ...motor(1.5), swimming: false }), false, 'only while it swims');
});
