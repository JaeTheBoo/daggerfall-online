// A seat's melee blow rolled with its page's own swing terms (game-server/src/seatSwing.js): the wire's terms
// (net/gsWire.js readGsSwingTerms), what the page sends (net/gsSwingTerms.js, scenes/gsBlowHost.js), and the server's
// judgement of each term against the record before it rolls.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsHit, readGsSwingTerms, GS_SWING_WAYS, GS_PRESS_MAX } from '../../src/net/gsWire.js';
import { gsSwingTerms } from '../../src/net/gsSwingTerms.js';
import { keepServedSwing, sendServedSwing, _resetServedSwings } from '../../src/scenes/gsBlowHost.js';
import { SWING_MODS } from '../../src/combat/playerWeapon.js';
import { seatSwing, swingTechnique, techniqueReach, PRESS_MS } from '../../game-server/src/seatSwing.js';
import { kindEntity } from '../../tools/lib/playKinds.mjs';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { equipItem, equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { SKILLS, skillValue } from '../../src/systems/skills.js';
import { OFF_HAND_BLOW } from '../../src/combat/twoHands/handsLaw.js';
import { TECHNIQUES } from '../../src/combat/technique/techniqueRoster.js';
import { techniqueFatigue } from '../../src/combat/techniques.js';

/** A ranger's sheet, as its record reads, holding `blade` with the line of `technique` where one is named. */
function sheetWith(technique = null, template = WEAPONS.Shortsword) {
  const e = kindEntity({ spellsByIndex: new Map() }, 'ranger', { name: 'Sylvane' });
  const blade = createWeapon(template, 2, () => 0.5);
  if (technique) Object.assign(blade, { rarity: 'rare', affixes: [{ id: 'technique', param: technique, value: 1 }] });
  e.items.push(blade);
  equipItem(e, blade, EQUIP_SLOTS.RightHand);
  return { sheet: e, blade };
}
/** A room as the swing reads it: its log, its walls (none), the seat's technique clocks and its costs. */
function roomOf() {
  const lines = [];
  const clocks = { ready: new Map() };
  const spent = [];
  return { lines, clocks, spent, key: 'world:12,27', log: (l) => lines.push(l), sees: () => true, shots: { _seat: () => clocks }, vitals: { spent: (_s, which, n) => spent.push([which, n]) } };
}
/** A foe 1.6 m ahead of the seat, its back to the seat unless `facing`. */
const foeAhead = ({ facing = false, at = 1.6, health = 100 } = {}) => ({ i: 1, entity: { health, maxHealth: 100 }, ai: { feet: [0, 0, at], yaw: facing ? Math.PI : 0, height: 1.8, detected: true }, trailN: 0, trail: new Float32Array(30) });
const seatOf = (sheet) => ({ name: 'Sylvane', sheet, shadow: { anchored: true, motor: { pos: [0, 0, 0] } } });

test('seat swing: the wire reads a swing’s way, hand, technique and press, and refuses a malformed one', () => {
  assert.deepEqual([...GS_SWING_WAYS].sort(), Object.keys(SWING_MODS).sort(), 'the ways are the swing modifiers’ own');
  assert.deepEqual(readGsHit({ t: 'hit', i: 2, xs: 1, kind: 'melee', q: 4, sw: 2, tc: 'whirlwind', tu: 9 }), { i: 2, kind: 'melee', dmg: 0, xs: true, q: 4, sw: 2, tc: 'whirlwind', tu: 9 });
  assert.deepEqual(readGsHit({ t: 'hit', i: 0, kind: 'melee', oh: 1 }), { i: 0, kind: 'melee', dmg: 0, oh: 1 });
  assert.deepEqual(readGsSwingTerms({}), {});
  for (const bad of [{ sw: GS_SWING_WAYS.length }, { sw: -1 }, { oh: 2 }, { tc: '' }, { tc: 'x'.repeat(33) }, { tu: 3 }, { tc: 'slam', tu: GS_PRESS_MAX + 1 }, { tc: 'slam', tu: 0 }]) {
    assert.equal(readGsHit({ t: 'hit', i: 0, kind: 'melee', ...bad }), null, JSON.stringify(bad));
  }
});

test('seat swing: the page sends its swing’s way and hand, and its technique with one number for each press', () => {
  const use = { id: 'whirlwind' };
  const weapon = { machine: { state: 'StrikeLeft' }, techniqueBlow: { id: 'whirlwind', use }, offStrike: true };
  const first = gsSwingTerms(weapon);
  assert.deepEqual({ ...first, tu: 0 }, { sw: GS_SWING_WAYS.indexOf('StrikeLeft'), oh: 1, tc: 'whirlwind', tu: 0 }, 'a technique from the off hand names that hand');
  assert.equal(gsSwingTerms({ ...weapon, offStrike: false }).oh, undefined, 'the lead hand’s names none');
  assert.equal(gsSwingTerms(weapon).tu, first.tu, 'every blow of one press carries its number');
  weapon.techniqueBlow = { id: 'whirlwind', use: { id: 'whirlwind' } };
  assert.notEqual(gsSwingTerms(weapon).tu, first.tu, 'the next press another');
  assert.deepEqual(gsSwingTerms({ machine: { state: 'StrikeDown' }, techniqueBlow: null, offStrike: true }), { sw: GS_SWING_WAYS.indexOf('StrikeDown'), oh: 1 });
  // the frame that goes up carries them, beside the swing's number
  _resetServedSwings();
  const foe = { _encId: 5, entity: {}, ai: { feet: [0, 0, 0] } };
  keepServedSwing(foe, { machine: { state: 'StrikeUp' }, strikingWeapon: null, offStrike: true }, [], [0, 0, 1], null, null, 0, 1000);
  const sent = [];
  assert.equal(sendServedSwing({ t: 'hit', i: 5, xs: 1, kind: 'melee', dmg: 0 }, (f) => sent.push(f) > 0), true);
  // beside the piece it struck with: a bare hand here (gsWire.js hitHand)
  assert.deepEqual(sent, [{ t: 'hit', i: 5, xs: 1, kind: 'melee', dmg: 0, q: 1, bh: 1, sw: GS_SWING_WAYS.indexOf('StrikeUp'), oh: 1 }]);
  _resetServedSwings();
});

test('seat swing: the back is the server’s own reading, the way the page’s, and an off hand only a pair’s', () => {
  const { sheet, blade } = sheetWith();
  const room = roomOf();
  const behind = seatSwing(room, seatOf(sheet), foeAhead(), { sw: GS_SWING_WAYS.indexOf('StrikeDown') }, blade, 0);
  assert.equal(behind.opts.backstabSkill, skillValue(sheet, SKILLS.Backstabbing), 'a foe whose back is to the seat is a backstab’s chance');
  assert.deepEqual([behind.opts.damageMod, behind.opts.toHitMod], [SWING_MODS.StrikeDown.damage, SWING_MODS.StrikeDown.toHit]);
  const front = seatSwing(room, seatOf(sheet), foeAhead({ facing: true }), {}, blade, 0);
  assert.deepEqual([front.opts.backstabSkill, front.opts.damageMod, front.opts.toHitMod], [0, 0, 0], 'a foe that faces the seat is none, and a swing that names no way has none');
  // an off hand the record does not hold is rolled as the lead's, and said once
  const seat = seatOf(sheet);
  const lone = seatSwing(room, seat, foeAhead({ facing: true }), { oh: 1 }, blade, 0);
  assert.equal(lone.opts.blowShare, undefined);
  seatSwing(room, seat, foeAhead({ facing: true }), { oh: 1 }, blade, 0);
  assert.equal(room.lines.filter((l) => l.includes('an off hand its record does not hold')).length, 1);
  // a pair's off hand strikes less surely and less hard
  const other = createWeapon(WEAPONS.Shortsword, 2, () => 0.5);
  sheet.items.push(other);
  equipItem(sheet, other, EQUIP_SLOTS.LeftHand);
  const pair = seatSwing(roomOf(), seatOf(sheet), foeAhead({ facing: true }), { oh: 1 }, blade, 0);
  assert.equal(pair.opts.blowShare, OFF_HAND_BLOW.blowShare);
  assert.ok(pair.opts.toHitMod <= 0, 'the off hand’s to-hit term');
});

test('seat swing: a technique the blade carries weighs its blow and reaches by its own reach, once a cooldown; one it does not carry swings plain', () => {
  const { sheet, blade } = sheetWith('crush', WEAPONS.Mace);
  const room = roomOf();
  const seat = seatOf(sheet);
  const crush = seatSwing(room, seat, foeAhead({ facing: true }), { tc: 'crush', tu: 1 }, blade, 1000);
  assert.equal(crush.technique, 'crush');
  assert.equal(crush.weigh(10), Math.round(10 * TECHNIQUES.crush.base * 1.01), 'the technique’s multiplier at its line’s power');
  assert.equal(crush.weigh(0), 0, 'a miss stays a miss');
  assert.equal(crush.opts.toHitMod, SWING_MODS[TECHNIQUES.crush.strike].toHit + TECHNIQUES.crush.toHit, 'its own strike and to-hit');
  assert.deepEqual(room.spent, [['f', techniqueFatigue(TECHNIQUES.crush)]], 'its fatigue paid once');
  // Skull Crack strikes one foe a press: a second foe of the same press is plain
  const second = seatSwing(room, seat, { ...foeAhead({ facing: true }), i: 2 }, { tc: 'crush', tu: 1 }, blade, 1010);
  assert.equal(second.technique, null);
  // inside its cooldown a new press swings plain; past it, it goes again
  assert.equal(seatSwing(room, seat, foeAhead({ facing: true }), { tc: 'crush', tu: 2 }, blade, 1000 + PRESS_MS + 10).technique, null);
  assert.equal(seatSwing(room, seat, foeAhead({ facing: true }), { tc: 'crush', tu: 3 }, blade, 1000 + TECHNIQUES.crush.cooldown * 1000).technique, 'crush');
  // a technique the mace carries no line of, and a bow's, swing plain
  assert.equal(seatSwing(room, seat, foeAhead({ facing: true }), { tc: 'slam', tu: 4 }, blade, 99_000).technique, null);
  assert.equal(swingTechnique(sheet, blade, 'volley'), null);
  assert.ok(room.lines.some((l) => l.includes('a technique its record does not carry')) && room.lines.some((l) => l.includes('a technique before its cooldown')));
  // Headsman's Chop takes more of a foe that has lost more
  const axe = sheetWith('execute', WEAPONS.War_Axe);
  const chop = seatSwing(roomOf(), seatOf(axe.sheet), foeAhead({ facing: true, health: 50 }), { tc: 'execute', tu: 1 }, axe.blade, 0);
  assert.equal(chop.weigh(10), Math.round(10 * (TECHNIQUES.execute.base * 1.01 + 0.5)));
  // a Ground Slam reaches a foe four metres off, past a plain swing's reach; a lane's dash its lane
  const slam = sheetWith('slam', WEAPONS.Mace);
  assert.equal(seatSwing(roomOf(), seatOf(slam.sheet), foeAhead({ facing: true, at: 4.2 }), { tc: 'slam', tu: 1 }, slam.blade, 0).far, true);
  assert.equal(seatSwing(roomOf(), seatOf(slam.sheet), foeAhead({ facing: true, at: 6 }), { tc: 'slam', tu: 1 }, slam.blade, 0).far, false);
  assert.equal(techniqueReach({ reach: 2.5 }, TECHNIQUES.lunge), TECHNIQUES.lunge.length + TECHNIQUES.lunge.halfW);
});

test('seat swing: a werebeast\'s blow names its Gauntlets\' technique, and the record carries it', () => {
  const { sheet } = sheetWith();
  sheet.isInBeastForm = true;
  equipTableOf(sheet)[EQUIP_SLOTS.Gloves] = { group: 'Armor', templateIndex: 103, rarity: 'rare', affixes: [{ id: 'technique', param: 'haymaker', value: 1 }] };
  const claws = seatSwing(roomOf(), seatOf(sheet), foeAhead({ facing: true }), { tc: 'haymaker', tu: 1 }, null, 0);
  assert.deepEqual([claws.technique, claws.weigh(10)], ['haymaker', Math.round(10 * TECHNIQUES.haymaker.base * 1.01)]);
});
