// The Shield spell's share of each hit (src/systems/spell/shieldRule.js): the rule's numbers by Alteration and level,
// what one hit gives a pool, where a cast takes its rule from, the gift's frame and the wire's check of it, the
// Reprieve's whole share, the game server's hold on a claim, and the status tip's words.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  SHIELD_WHOLE,
  shieldRuleOf,
  shieldRuleFor,
  validShieldRule,
  strongerShieldRule,
  shieldTake,
} from '../../../src/systems/spell/shieldRule.js';
import { SKILLS } from '../../../src/systems/skills.js';
import { applySpell } from '../../../src/systems/effects.js';
import { buildCustomSpell, blankEffectSettings } from '../../../src/systems/spell/spellMaker.js';
import { damageShieldPool } from '../../../src/characters/playerEntity.js';
import { allyCastFrame, allyCastSpell } from '../../../src/systems/allyCast.js';
import { validCastData } from '../../../src/net/wire.js';
import { reprieveBundle } from '../../../src/systems/sigil/sigilSetPowers.js';
import { guardState, guardBookOf, allow, shieldRaised } from '../../../game-server/src/seatGuards.js';
import { stockSheet } from '../../../game-server/src/character.js';
import { GS_DOOR_STEP } from '../../../src/net/gsWire.js';
import { ENTRY_WORDS } from '../../../src/ui/hud/statusTips.js';
import { heroThreat, foeDamageGrowth } from '../../../src/systems/heroThreat.js';
import { LEVEL_CAP } from '../../../src/systems/levelCap.js';
import { setSigilOnline, setSigilRenown } from '../../../src/systems/sigil/sigil.js';
import { setPref } from '../../../src/systems/uiPrefs.js';

/** A sheet with this trained Alteration at this level. */
const sheet = (alteration, level = 1) => {
  const skills = new Array(35).fill(5);
  skills[SKILLS.Alteration] = alteration;
  return { stats: { luck: 50, willpower: 50 }, skills, activeEffects: [], level, health: 500, maxHealth: 500 };
};
const shieldSpell = (mag = 200) =>
  buildCustomSpell({
    slots: [{ type: 35, subType: 255, settings: { ...blankEffectSettings(), durationBase: 10, magnitudeBaseLow: mag, magnitudeBaseHigh: mag } }],
    rangeType: 0,
    name: 'Ward',
  });
const ruleOn = (e) => {
  const a = e.activeEffects.find((x) => x.kind === 'shield' && !x.ended);
  return { share: a.shieldShare, cap: a.shieldCap };
};

test('the rule: share 30 / 50 / 70% at Alteration 0 / 100 / 140, cap 10 / 20 / 30 up to level 10 and growing with level past it', () => {
  assert.deepEqual(shieldRuleOf(0), { share: 30, cap: 10 });
  assert.deepEqual(shieldRuleOf(50), { share: 40, cap: 15 });
  assert.deepEqual(shieldRuleOf(100), { share: 50, cap: 20 });
  assert.deepEqual(shieldRuleOf(120), { share: 60, cap: 25 });
  assert.deepEqual(shieldRuleOf(140), { share: 70, cap: 30 });
  assert.deepEqual(shieldRuleOf(140, 10), { share: 70, cap: 30 }, 'level 10 is the marks');
  assert.deepEqual(shieldRuleOf(0, 15), { share: 30, cap: 15 });
  assert.deepEqual(shieldRuleOf(100, 20), { share: 50, cap: 40 }, 'level 20 doubles the cap');
  assert.deepEqual(shieldRuleOf(140, 30), { share: 70, cap: 90 }, 'level 30 triples it; the share stays');
  assert.deepEqual(shieldRuleOf(140, 45), { share: 70, cap: 135 }, 'the level cap');
  assert.deepEqual(shieldRuleOf(140, 99), { share: 70, cap: 135 }, 'a level past the cap is held to it');
  assert.deepEqual(shieldRuleOf(500, 0), { share: 70, cap: 30 }, 'Alteration held to its top, the level to 1');
  assert.deepEqual(shieldRuleOf(NaN, NaN), { share: 30, cap: 10 }, 'nonsense reads as the lowest rule');
});

test('a caster\'s rule: their trained Alteration (trained 200 reads 140) and, by default, their level', () => {
  assert.deepEqual(shieldRuleFor(sheet(0)), { share: 30, cap: 10 });
  assert.deepEqual(shieldRuleFor(sheet(100, 30)), { share: 50, cap: 60 });
  assert.deepEqual(shieldRuleFor(sheet(200, 30)), { share: 70, cap: 90 });
  assert.deepEqual(shieldRuleFor(sheet(100, 30), 10), { share: 50, cap: 20 }, 'a cast\'s own level when given');
  assert.deepEqual(shieldRuleFor({}), { share: 30, cap: 10 }, 'no skills, no level: the lowest');
});

test('the cap keeps pace with foes\' blows: it grows as they have for the caster\'s level and Renown, and never less than by level', (t) => {
  assert.deepEqual(shieldRuleOf(100, 31, 5.01), { share: 50, cap: 100 }, 'foes strike five times harder: the cap is five times its mark');
  assert.deepEqual(shieldRuleOf(100, 45, 2), { share: 50, cap: 90 }, 'the level\'s own growth stands where it is more');
  assert.deepEqual(shieldRuleOf(100, 30, NaN), { share: 50, cap: 60 }, 'nonsense grows nothing');

  setPref('lootRarity', true);
  setSigilOnline(true);
  setSigilRenown(41);
  t.after(() => setSigilOnline(false));
  const player = { ...sheet(100, 31), isPlayer: true };
  assert.deepEqual(shieldRuleFor(player), { share: 50, cap: Math.floor(20 * heroThreat(31, 41).damage) });
  assert.equal(shieldRuleFor(player).cap, 100, 'level 31 and Renown 41, where the level alone gives 62');
  assert.equal(foeDamageGrowth({ ...player, _mentor: { level: 31 } }, 31), heroThreat(31).damage, 'no Renown while mentoring');
  assert.equal(shieldRuleFor(sheet(100, 31)).cap, 62, 'a foe\'s Shield grows by its level alone');
  assert.equal(shieldRuleFor({ ...player, peer: true }).cap, 62, 'and so does a peer\'s stand-in\'s');

  // a game server's record reads the Renown laid on it, never this process's session
  const record = { ...player, peer: true, servedPlayer: true, servedRenown: 20 };
  assert.equal(foeDamageGrowth(record, 31), heroThreat(31, 20).damage);
  assert.equal(foeDamageGrowth({ ...record, servedRenown: null }, 31), heroThreat(31).damage);

  setPref('lootRarity', false);
  t.after(() => setPref('lootRarity', true));
  assert.equal(shieldRuleFor(player).cap, 62, 'the ladder off: foes strike as Daggerfall\'s, and the cap grows by level alone');
  assert.equal(foeDamageGrowth(record, 31), heroThreat(31, 20).damage, 'a record is always online, where the ladder is on');
});

test('the highest cap a caster can reach passes the wire on a gift', () => {
  const highest = shieldRuleOf(500, LEVEL_CAP, heroThreat(LEVEL_CAP, 99).damage);
  assert.equal(highest.cap, 164);
  assert.deepEqual(validCastData(allyCastFrame(shieldSpell(), LEVEL_CAP, 'peer-0002', highest)).spell.shieldRule, highest);
});

test('a rule from elsewhere is checked; two rules merge part by part, no cap the stronger', () => {
  assert.deepEqual(validShieldRule({ share: 40, cap: 15 }), { share: 40, cap: 15 });
  assert.deepEqual(validShieldRule({ share: 100, cap: null }), SHIELD_WHOLE);
  for (const bad of [null, 7, {}, { share: 0, cap: 5 }, { share: 101, cap: 5 }, { share: 40.5, cap: 5 }, { share: 40, cap: 0 }, { share: 40, cap: 2.5 }, { share: '40', cap: 5 }]) {
    assert.equal(validShieldRule(bad), null, JSON.stringify(bad));
  }
  assert.deepEqual(strongerShieldRule({ share: 30, cap: 60 }, { share: 50, cap: 20 }), { share: 50, cap: 60 });
  assert.deepEqual(strongerShieldRule({ share: 30, cap: 60 }, SHIELD_WHOLE), { share: 100, cap: null });
});

test('one hit: the pool takes its share up to the cap, a pool it fills is spent, a whole rule takes the hit whole', () => {
  const rule = { share: 50, cap: 20 };
  assert.deepEqual(shieldTake(10, 100, rule), { taken: 5, spent: 5 }, 'half of a small hit');
  assert.deepEqual(shieldTake(100, 100, rule), { taken: 20, spent: 20 }, 'the cap on a big one');
  assert.deepEqual(shieldTake(100, 7, rule), { taken: 7, spent: 7 }, 'a pool short of its share gives what it holds');
  assert.deepEqual(shieldTake(100, 20, rule), { taken: 20, spent: 20 }, 'a share that fills the room spends it all');
  assert.deepEqual(shieldTake(30, 100, SHIELD_WHOLE), { taken: 30, spent: 30 }, 'whole');
  assert.deepEqual(shieldTake(130, 100, SHIELD_WHOLE), { taken: 100, spent: 100 }, 'whole, past the pool');
  assert.deepEqual(shieldTake(100, 100, rule, 1.5), { taken: 20, spent: 20 / 1.5 }, 'a soak makes a point last longer');
  assert.deepEqual(shieldTake(0, 100, rule), { taken: 0, spent: 0 });
  assert.deepEqual(shieldTake(10, 0, rule), { taken: 0, spent: 0 });
  // on the one damage door, an entry with no rule takes its wearer's
  const e = sheet(100, 30);
  e.activeEffects = [{ kind: 'shield', shieldRemaining: 100, startingShield: 100, roundsRemaining: 5 }];
  assert.equal(damageShieldPool(e, 100), 50, 'the wearer\'s 50%, under a cap of 60');
});

test('a cast\'s rule: the caster\'s at the cast\'s level, a gift\'s own, the lowest for a gift with none, the wearer\'s for a power; a recast keeps the stronger', () => {
  const rolls = () => 0.5;
  const me = sheet(0, 30);
  applySpell(shieldSpell(), 30, me, {}, rolls, { entity: sheet(100, 30) }, {});
  assert.deepEqual(ruleOn(me), { share: 50, cap: 60 }, 'the caster\'s Alteration, at level 30');
  const gifted = sheet(0, 30);
  applySpell({ ...shieldSpell(), shieldRule: { share: 60, cap: 45 } }, 30, gifted, {}, rolls, null, { allyCast: true });
  assert.deepEqual(ruleOn(gifted), { share: 60, cap: 45 }, 'a gift keeps the rule its caster sent');
  const bare = sheet(140, 30);
  applySpell(shieldSpell(), 30, bare, {}, rolls, null, { allyCast: true });
  assert.deepEqual(ruleOn(bare), { share: 30, cap: 10 }, 'a gift with no rule: the lowest, never the wearer\'s');
  const ward = sheet(100, 20);
  applySpell(shieldSpell(), 20, ward, {}, rolls, null, { powerCast: true });
  assert.deepEqual(ruleOn(ward), { share: 50, cap: 40 }, 'a power has no caster: its wearer\'s');
  const recast = sheet(0, 30);
  applySpell(shieldSpell(), 10, recast, {}, rolls, null, {});
  assert.deepEqual(ruleOn(recast), { share: 30, cap: 10 });
  applySpell(shieldSpell(), 30, recast, {}, rolls, null, {});
  assert.deepEqual(ruleOn(recast), { share: 30, cap: 30 }, 'merged: the stronger cap');
  applySpell(shieldSpell(), 10, recast, {}, rolls, null, {});
  assert.deepEqual(ruleOn(recast), { share: 30, cap: 30 }, 'and a weaker recast never lowers it');
  assert.equal(recast.activeEffects.filter((a) => a.kind === 'shield').length, 1, 'one pool');
});

test('a gift\'s frame carries its caster\'s rule for a Shield alone, the Reprieve\'s whole one first, and the wire checks it', () => {
  const caster = sheet(100, 30);
  const frame = allyCastFrame(shieldSpell(), 30, 'peer-0002', shieldRuleFor(caster));
  assert.deepEqual(frame.spell.shieldRule, { share: 50, cap: 60 });
  const passed = validCastData(frame);
  assert.deepEqual(passed.spell.shieldRule, { share: 50, cap: 60 }, 'an honest rule passes the wire');
  assert.deepEqual(allyCastSpell(passed.spell).shieldRule, { share: 50, cap: 60 }, 'and reaches the gift');
  const heal = buildCustomSpell({ slots: [{ type: 10, subType: 255, settings: { ...blankEffectSettings(), magnitudeBaseLow: 5, magnitudeBaseHigh: 5 } }], rangeType: 0 });
  assert.equal(allyCastFrame(heal, 30, 'peer-0002', shieldRuleFor(caster)).spell.shieldRule, undefined, 'no Shield, no rule');
  const reprieve = reprieveBundle(40);
  assert.deepEqual(reprieve.shieldRule, SHIELD_WHOLE, 'the Reprieve\'s share for allies takes hits whole');
  const sent = validCastData(allyCastFrame(reprieve, 30, 'peer-0002', shieldRuleFor(sheet(0, 30))));
  assert.deepEqual(sent.spell.shieldRule, { share: 100, cap: null }, 'its own rule before its caster\'s');
  for (const bad of [{ share: 0, cap: 5 }, { share: 101, cap: 5 }, { share: 40, cap: 0 }, { share: 40, cap: 256 }, { share: 40, cap: 1.5 }, { share: 40 }, 'whole']) {
    const forged = allyCastFrame(shieldSpell(), 30, 'peer-0002');
    forged.spell.shieldRule = bad;
    assert.equal(validCastData(forged), null, `the wire refuses ${JSON.stringify(bad)}`);
  }
  assert.ok(validCastData(allyCastFrame(shieldSpell(), 30, 'peer-0002')), 'a frame with no rule still passes');
});

test('the game server holds a Shield claim to its rule: the strongest of the live Shields, a fresh one after the rounds, whole for a pool with none', () => {
  const EMPTY = guardBookOf(stockSheet());
  const blow = (raw, at = 10_000) => ({ w: 1, d: raw, raw, foe: 'f1', at, hp: 500, max: 500, ev: 0, claimed: false });
  const claim = (G, raw, n, at) => allow(G, EMPTY, blow(raw, at), [[GS_DOOR_STEP.shield, n]], []).kept;
  const G = guardState();
  shieldRaised(G, 200, 20_000, 10_000, { share: 30, cap: 10 });
  assert.equal(claim(G, 100, 100), 10, 'the cap');
  shieldRaised(G, 200, 20_000, 11_000, { share: 50, cap: 60 });
  assert.deepEqual([G.shieldShare, G.shieldCap], [50, 60], 'a stronger live Shield lifts the rule');
  shieldRaised(G, 200, 20_000, 12_000, { share: 30, cap: 10 });
  assert.deepEqual([G.shieldShare, G.shieldCap], [50, 60], 'a weaker one never lowers it');
  assert.equal(claim(G, 100, 100), 50 + 1, 'half the blow, and the carry for the page\'s rounding');
  shieldRaised(G, 200, 60_000, 50_000, { share: 30, cap: 10 });
  assert.deepEqual([G.shieldShare, G.shieldCap], [30, 10], 'past its rounds a new cast stands on its own rule');
  const carried = { ...guardState(), shield: 40, shieldTop: 40, shieldUntil: 30_000 };
  assert.equal(claim(carried, 30, 30), 30, 'a carried pool with no rule takes the blow whole');
  const carry = readFileSync(new URL('../../../game-server/src/vitalsCarry.js', import.meta.url), 'utf8');
  assert.match(carry, /GUARD_VALUES = Object\.freeze\(\[[^\]]*'shieldShare', 'shieldCap'\]\)/, 'a room\'s carry keeps the rule');
});

test('the status tip says how the Shield splits each hit', () => {
  assert.equal(ENTRY_WORDS.shield({ shieldRemaining: 40, shieldShare: 50, shieldCap: 60 }), 'Absorbs 40 more damage. It takes 50% of each hit, up to 60 damage.');
  assert.equal(ENTRY_WORDS.shield({ shieldRemaining: 40, shieldShare: 100, shieldCap: null }), 'Absorbs 40 more damage. It takes each hit whole.');
  assert.equal(ENTRY_WORDS.shield({ shieldRemaining: 40, shieldShare: 60, shieldCap: null }), 'Absorbs 40 more damage. It takes 60% of each hit.');
  assert.equal(ENTRY_WORDS.shield({ shieldRemaining: 40 }), 'Absorbs 40 more damage.', 'an entry with no rule says what it holds');
});
