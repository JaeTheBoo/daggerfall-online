// @ts-check
// A drunk potion's rounds online are the world's clock (the relay's event clock, a round each 5 real seconds), never the
// character's: a rest, a journey or the Overworld's speed moves the character's clock and leaves the potion's time
// alone, and a logout spends it as the world runs. A spell's rounds stay the character's. Offline a potion runs on the
// one clock, as Daggerfall Unity's does. The law is effects.js tickActiveEffects with potionEffects.js
// potionWorldRoundsDue; worldTick.js runMagicRoundsFor reads the world's minute for every caller.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';

import { applySpell, tickActiveEffects } from '../../../src/systems/effects.js';
import { LASTING_EFFECT_KEYS, potionWorldRoundsDue } from '../../../src/systems/spell/potionEffects.js';
import {
  setSharedClock, setWorldMinutes, setOwnMinutes, worldMinutes, alignEntityClocks, resetMagicRoundMarker,
  hearSharedClock, runMagicRoundsFor, potionRoundMinute,
} from '../../../src/systems/worldTick.js';
import { createPlayerTicker } from '../../../src/scenes/shared.js';
import { copyEffectEntry } from '../../../src/systems/save/save.js';
import { RACES } from '../../../src/systems/races.js';

afterEach(() => setSharedClock(null));

const HOUR = 60;
const POTION_ROUNDS = 10;

/** Settings that roll one magnitude and last `rounds`, as a mixed potion's effect carries them. */
const lasting = (key, rounds = POTION_ROUNDS) => ({
  type: -1, subType: -1, key,
  durationBase: rounds, durationMod: 0, durationPerLevel: 1,
  chanceBase: 100, chanceMod: 0, chancePerLevel: 1,
  magnitudeBaseLow: 10, magnitudeBaseHigh: 10, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1,
});
/** A drink of Blind, and a spell of Weakness to Fire beside it: the same kind of entry, two clocks. */
const potionOfBlind = () => ({ name: 'Potion', rangeType: 0, element: 4, bundleType: 'potion', effects: [lasting(LASTING_EFFECT_KEYS.blind)] });
const spellOfWeakness = () => ({ name: 'Spell', rangeType: 0, element: 4, effects: [lasting(LASTING_EFFECT_KEYS.weaknessFire)] });

const character = () => ({
  isPlayer: true, name: 'P', raceId: RACES.Breton, level: 5, health: 60, maxHealth: 60, magicka: 10, maxMagicka: 10, fatigue: 6000,
  stats: { strength: 50, endurance: 50, willpower: 50, agility: 50, luck: 50, intelligence: 50, personality: 50, speed: 50 },
  skills: 30, skillUses: [], items: [], career: {}, activeEffects: [],
});
const sinks = {};
/** Lands `bundle` on `drinker` with no save or chance rolled, as the drink door does. */
const land = (drinker, bundle) => applySpell(bundle, drinker.level, drinker, sinks, () => 0.5, null, { bypassSavingThrows: true, bypassChance: true });
const potionEntry = (drinker) => drinker.activeEffects.find((entry) => entry.kind === 'blind') ?? null;
const spellEntry = (drinker) => drinker.activeEffects.find((entry) => entry.kind === 'elementWeakness') ?? null;
/** Runs `calls` rounds of the character's own clock at the world's `worldMinute`. */
const roundsAt = (drinker, calls, worldMinute) => {
  for (let call = 0; call < calls; call++) tickActiveEffects(drinker, sinks, Math.random, { worldMinute });
};

/** Online, the relay's clock at `world` and heard (unless `heard` is false), the character's own at `own`. */
function onlineCharacter({ own = 8000, world = 20000, heard = true } = {}) {
  const clock = { minute: world };
  setSharedClock(() => clock.minute);
  setOwnMinutes(own);
  const drinker = character();
  drinker.lastGameMinutes = own;
  alignEntityClocks(drinker, clock.minute);
  resetMagicRoundMarker(own);
  if (heard) hearSharedClock();
  return { drinker, clock, ticker: createPlayerTicker(drinker) };
}

test('POTION CLOCK: a drunk potion\'s entry is marked as one, and a spell\'s is not; the save carries the mark and the world stamp (mutants: the mark on every bundle; on none; the stamp dropped from the save)', () => {
  const drinker = character();
  land(drinker, potionOfBlind());
  land(drinker, spellOfWeakness());
  assert.equal(potionEntry(drinker)?.bundlePotion, true);
  assert.equal(spellEntry(drinker)?.bundlePotion, undefined);
  roundsAt(drinker, 1, 5000);
  const saved = copyEffectEntry(potionEntry(drinker));
  assert.deepEqual([saved.bundlePotion, saved.worldRoundAt], [true, 5000], 'a load counts from the minute it was saved at');
});

test('POTION CLOCK: online a potion spends a round only as the world\'s minute passes - a hundred rounds of a rest spend none - and it ends ten world rounds after it was drunk; a spell beside it spends every round (mutants: the raise spent; the stamp never moved; the end a round early or late; the spell held too)', () => {
  const drinker = character();
  land(drinker, potionOfBlind());
  land(drinker, spellOfWeakness());
  assert.equal(potionEntry(drinker)?.roundsRemaining, POTION_ROUNDS - 1, 'the drink\'s first round ran as it landed');
  roundsAt(drinker, 100, 5000);
  assert.equal(potionEntry(drinker)?.roundsRemaining, POTION_ROUNDS - 1, 'a raise of the character\'s clock spends none of it');
  assert.equal(spellEntry(drinker), null, 'the spell ran out on the character\'s clock');
  roundsAt(drinker, 3, 5001);
  assert.equal(potionEntry(drinker)?.roundsRemaining, POTION_ROUNDS - 2, 'one world minute, one round, however many of the character\'s');
  roundsAt(drinker, 1, 5009);
  assert.equal(potionEntry(drinker)?.roundsRemaining, 0, 'eight more minutes, eight more rounds');
  assert.ok(potionEntry(drinker), 'at nought it stands until the next round, as every entry does');
  roundsAt(drinker, 1, 5010);
  assert.equal(potionEntry(drinker), null, 'ten world rounds from its first');
});

test('POTION CLOCK: a span the page did not tick is spent whole - a logout past its end ends it at once, a shorter one leaves the rest - and a clock that stepped back or is not heard yet spends none (mutants: the span spent as one round; a back step spending; NaN read as a minute)', () => {
  const drinker = character();
  land(drinker, potionOfBlind());
  roundsAt(drinker, 1, 5000);
  roundsAt(drinker, 5, Number.NaN);
  assert.equal(potionEntry(drinker)?.roundsRemaining, POTION_ROUNDS - 1, 'held while the relay\'s clock is unheard');
  roundsAt(drinker, 1, 4990);
  assert.equal(potionEntry(drinker)?.roundsRemaining, POTION_ROUNDS - 1, 'a clock set back spends nothing');
  assert.equal(potionEntry(drinker)?.worldRoundAt, 4990, 'and the stamp follows it back');
  roundsAt(drinker, 1, 4994);
  assert.equal(potionEntry(drinker)?.roundsRemaining, POTION_ROUNDS - 5, 'four minutes away, four rounds spent');
  roundsAt(drinker, 1, 4994 + 12 * HOUR);
  assert.equal(potionEntry(drinker), null, 'twelve hours away: it ran out while the world ran');
  assert.equal(potionWorldRoundsDue({}, 100), 0, 'an entry with no stamp is stamped and owed none');
});

test('POTION CLOCK: offline a potion spends a round each round, as Daggerfall Unity\'s one clock does (mutants: the world arm run offline)', () => {
  const drinker = character();
  land(drinker, potionOfBlind());
  roundsAt(drinker, POTION_ROUNDS - 1, null);
  assert.equal(potionEntry(drinker)?.roundsRemaining, 0);
  roundsAt(drinker, 1, null);
  assert.equal(potionEntry(drinker), null);
});

test('POTION CLOCK through the ticker: online an eight-hour rest leaves a potion as it was and runs a spell out, and three of the world\'s minutes spend three rounds; offline the rest spends the potion as before (mutants: the tick handing no world minute; the minute the character\'s)', () => {
  const { drinker, clock, ticker } = onlineCharacter();
  land(drinker, potionOfBlind());
  land(drinker, spellOfWeakness());
  ticker.tick(1 / 60);
  ticker.advance(8 * HOUR);
  assert.equal(worldMinutes(), 20000, 'the world did not move');
  assert.equal(potionEntry(drinker)?.roundsRemaining, POTION_ROUNDS - 1, 'the rest spent none of the potion');
  assert.equal(spellEntry(drinker), null, 'and all of the spell');
  clock.minute += 3;
  ticker.tick(1 / 60);
  assert.equal(potionEntry(drinker)?.roundsRemaining, POTION_ROUNDS - 4);

  setSharedClock(null);
  setWorldMinutes(8000);
  const offline = character();
  offline.lastGameMinutes = 8000;
  resetMagicRoundMarker(8000);
  land(offline, potionOfBlind());
  createPlayerTicker(offline).advance(8 * HOUR);
  assert.equal(potionEntry(offline), null, 'offline the rest is the one clock\'s, and the potion with it');
});

test('POTION CLOCK: the round runner reads the world\'s minute for a caller that names none (a rest window runs it directly), and holds a potion until the relay\'s clock is heard (mutants: the default null online; the unheard clock read)', () => {
  const { drinker, clock, ticker } = onlineCharacter({ heard: false });
  land(drinker, potionOfBlind());
  assert.ok(Number.isNaN(potionRoundMinute()), 'unheard: no minute to count on');
  clock.minute += 5;
  ticker.tick(1 / 60);
  assert.equal(potionEntry(drinker)?.roundsRemaining, POTION_ROUNDS - 1, 'held');
  hearSharedClock();
  assert.equal(potionRoundMinute(), 20005);
  runMagicRoundsFor(drinker, 9000, 9000 + 8 * HOUR, { sinks });
  assert.equal(potionEntry(drinker)?.roundsRemaining, POTION_ROUNDS - 1, 'a rest window\'s own rounds spend none');
  clock.minute += 2;
  runMagicRoundsFor(drinker, 9480, 9482, { sinks });
  assert.equal(potionEntry(drinker)?.roundsRemaining, POTION_ROUNDS - 3);
  setSharedClock(null);
  assert.equal(potionRoundMinute(), null, 'offline: the one clock');
});
