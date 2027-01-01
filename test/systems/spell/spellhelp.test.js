// @ts-check
// What gear adds to a spell that helps and to a potion (src/systems/spell/spellHelp.js): Healing Hands and Lasting on
// the caster's own spells and on its gifts, Apothecary on what its wearer drinks, and nothing on what harms.
import '../../modsOff.js';
import { afterEach, beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { validCastData } from '../../../src/net/wire.js';
import { allyCastFrame, allyCastSpell } from '../../../src/systems/allyCast.js';
import { applySpell } from '../../../src/systems/effects.js';
import { computeEntityMods } from '../../../src/systems/entityMods.js';
import { SUPPORT_MOST } from '../../../src/systems/loot/supportAffixes.js';
import '../../../src/systems/loot/supportPowers.js';
import {
  NO_HELP,
  castHelpOf,
  heldSpellHelp,
  helpedHeal,
  helpedRounds,
  potionHelpOf,
} from '../../../src/systems/spell/spellHelp.js';
import { FATIGUE_MULTIPLIER } from '../../../src/systems/statMods.js';
import { _resetForTests, setPref } from '../../../src/systems/uiPrefs.js';
import { affix, wearSupport } from '../../supportPieces.mjs';
import { plainPlayer } from '../../tradeoffPieces.mjs';

/** An effect of 20 points a time, and of 10 rounds. @param {number} type @param {number} subType */
const effect = (type, subType) => ({
  type,
  subType,
  durationBase: 10,
  durationMod: 0,
  durationPerLevel: 1,
  chanceBase: 100,
  chanceMod: 0,
  chancePerLevel: 1,
  magnitudeBaseLow: 20,
  magnitudeBaseHigh: 20,
  magnitudeLevelBase: 0,
  magnitudeLevelHigh: 0,
  magnitudePerLevel: 1,
});
const HEAL = effect(10, 8);
const HEAL_FATIGUE = effect(10, 9);
const REGENERATE = effect(18, 255);
const FORTIFY_STRENGTH = effect(9, 0);
const DRAIN_STRENGTH = effect(7, 0);
/** A caster-only spell of these effects. @param {...any} effects */
const spell = (...effects) => ({ name: 'Test', element: 4, rangeType: 0, effects });
/** A player of 100 health with these affixes on. @param {...any} lines */
function wearer(...lines) {
  const player = plainPlayer({ level: 1, health: 10 });
  wearSupport(player, ...lines.map((line) => [line]));
  computeEntityMods(player);
  return player;
}
/** What a spell gives `target` as it lands. @param {any} landed @param {any} target @param {any} caster @param {object} [ctx] */
function land(landed, target, caster, ctx = {}) {
  let healed = 0;
  let fatigue = 0;
  const sinks = {
    heal: (/** @type {number} */ n) => (healed += n),
    restoreFatigue: (/** @type {number} */ n) => (fatigue += n),
  };
  applySpell(landed, 1, target, sinks, () => 0.5, caster && { entity: caster }, ctx);
  return { healed, fatigue: fatigue / FATIGUE_MULTIPLIER, active: target.activeEffects ?? [] };
}
const roundsLeft = (/** @type {any[]} */ active) => active.map((entry) => entry.roundsRemaining ?? entry.rounds);

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
});
afterEach(() => _resetForTests());

test('the shares are the worn affixes’, held to their tops, and none without them', () => {
  assert.deepEqual(castHelpOf(plainPlayer()), NO_HELP);
  assert.deepEqual(castHelpOf(wearer(affix('healingHands', 12), affix('lasting', 15), affix('apothecary', 30))), {
    more: 12,
    longer: 15,
  });
  assert.deepEqual(potionHelpOf(wearer(affix('healingHands', 12), affix('apothecary', 20))), { more: 20, longer: 20 });
  const most = [affix('healingHands', 18), affix('healingHands', 18), affix('healingHands', 18)];
  assert.equal(castHelpOf(wearer(...most)).more, SUPPORT_MOST.healingHands);
});

test('a heal gives more in whole points, and only a helpful effect lasts longer', () => {
  assert.deepEqual([helpedHeal(20, 12), helpedHeal(20, 0), helpedHeal(0, 40), helpedHeal(3, 40)], [22, 20, 0, 4]);
  assert.equal(helpedRounds(REGENERATE, 10, 15), 12);
  assert.equal(helpedRounds(FORTIFY_STRENGTH, 10, 30), 13);
  assert.equal(helpedRounds(DRAIN_STRENGTH, 10, 30), 10);
  assert.equal(helpedRounds(REGENERATE, 0, 30), 0);
});

test('a player’s own heal, Regenerate and Fortify take what they wear', () => {
  const plain = wearer();
  const helped = wearer(affix('healingHands', 18), affix('lasting', 20));
  assert.equal(land(spell(HEAL), plain, plain).healed, 20);
  assert.equal(land(spell(HEAL), helped, helped).healed, 24);
  assert.equal(land(spell(HEAL_FATIGUE), helped, helped).fatigue, 24);
  const [before] = roundsLeft(land(spell(FORTIFY_STRENGTH), wearer(), null, {}).active);
  const caster = wearer(affix('lasting', 20));
  const [after] = roundsLeft(land(spell(FORTIFY_STRENGTH), caster, caster).active);
  assert.equal(after - before, 2, `${before} rounds, then ${after}`);
  assert.equal(land(spell(REGENERATE), helped, helped).healed, 24, 'its first round');
});

test('a gift to a mate carries its caster’s share over the wire, held to what gear can give', () => {
  const caster = wearer(affix('healingHands', 18), affix('lasting', 20));
  const frame = allyCastFrame(spell(HEAL), 5, 'mate', null, castHelpOf(caster));
  assert.deepEqual(frame.spell.help, { more: 18, longer: 20 });
  const heard = /** @type {any} */ (validCastData(frame));
  assert.ok(heard, 'the relay passes it on');
  assert.deepEqual(heard.spell.help, frame.spell.help);
  const mate = wearer();
  assert.equal(land(allyCastSpell(heard.spell), mate, null, { allyCast: true }).healed, 24);
  const greedy = { ...allyCastSpell(heard.spell), help: { more: 900, longer: 900 } };
  assert.equal(land(greedy, wearer(), null, { allyCast: true }).healed, 20 * (1 + SUPPORT_MOST.apothecary / 100));
  assert.deepEqual(heldSpellHelp({ more: -5, longer: NaN }), NO_HELP);
  assert.equal(allyCastFrame(spell(HEAL), 5, 'mate', null, NO_HELP).spell.help, undefined);
  assert.equal(
    allyCastFrame({ ...spell(HEAL), shieldRule: { share: 100, cap: null } }, 5, 'mate', null, castHelpOf(caster)).spell
      .help,
    undefined,
    'a power’s own gift takes none',
  );
});

test('the mate’s own gear adds nothing to a gift, and a caster’s adds nothing to a spell it did not cast', () => {
  const helped = wearer(affix('healingHands', 18));
  assert.equal(
    land(allyCastSpell(allyCastFrame(spell(HEAL), 5, 'me').spell), helped, null, { allyCast: true }).healed,
    20,
  );
  assert.equal(land(spell(HEAL), helped, null).healed, 20);
  assert.equal(land(spell(HEAL), wearer(), helped).healed, 20);
});

test('a potion takes its drinker’s Apothecary, not the healer’s own', () => {
  const drinker = wearer(affix('apothecary', 30), affix('healingHands', 18));
  assert.equal(land(spell(HEAL), drinker, null, { help: potionHelpOf(drinker), bypassSavingThrows: true }).healed, 26);
});
