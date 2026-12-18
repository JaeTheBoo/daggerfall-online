// @ts-check
// A clock the home tells moves the character's own clock forward, and the broker's next window runs every round of the
// step at once. Those rounds read one sky, so an unshielded step would burn a vampire in the sun for each of them in a
// single frame: ten told hours are 1800 health to a hooded vampire. The step runs shielded, as a fast travel's does.
import '../modsOff.js';
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import {
  tickPlayerMinutes,
  setSharedClock,
  setOwnMinutes,
  ownMinutes,
  resetMagicRoundMarker,
  CLASSIC_MINUTES_PER_SECOND,
} from '../../src/systems/worldTick.js';
import { setPassiveSpecialsHost, sunBurnAmount, SUN_DAMAGE_PER_ROUNDS } from '../../src/systems/passiveSpecials.js';
import { resetSyntheticTimeIncrease } from '../../src/systems/effectBroker.js';
import { applyServerFields } from '../../src/systems/serverFields.js';
import { createVampirismCurse } from '../../src/systems/vampirism.js';
import { VAMPIRE_CLANS } from '../../src/systems/infection.js';
import { CASUAL_CLOAKS, HOODED_CLOAK_VARIANTS, cloakState } from '../../src/systems/survival/temperature.js';
import { EQUIP_SLOTS } from '../../src/characters/paperdoll/paperdoll.js';
import { MINUTES_PER_DAY } from '../../src/systems/gameDate.js';

/** Noon of a classic day far from the start, on the shared clock. */
const NOON = 400 * MINUTES_PER_DAY + 12 * 60;
/** How far ahead of the page's own clock the home's told clock stands: ten hours. */
const TOLD_AHEAD_MINUTES = 600;
/** The real seconds between two sun burns at the realm's pace. */
const SECONDS_PER_BURN = SUN_DAMAGE_PER_ROUNDS / CLASSIC_MINUTES_PER_SECOND;

afterEach(() => {
  setSharedClock(null);
  setPassiveSpecialsHost(null);
  resetMagicRoundMarker(null);
  resetSyntheticTimeIncrease();
});

/** A level 36 vampire of 1262 health with a casual cloak's hood up. */
function hoodedVampire() {
  const slots = new Array(Object.keys(EQUIP_SLOTS).length).fill(null);
  slots[EQUIP_SLOTS.Cloak1] = { templateIndex: [...CASUAL_CLOAKS][0], variant: [...HOODED_CLOAK_VARIANTS][0] };
  const vampire = {
    isPlayer: true, name: 'Test', race: 'Breton', gender: 'male', level: 36,
    stats: { strength: 60, intelligence: 50, willpower: 50, agility: 60, endurance: 60, personality: 50, speed: 60, luck: 50 },
    activeEffects: [], spells: [], health: 1262, maxHealth: 1262, equip: { slots },
  };
  createVampirismCurse(vampire, VAMPIRE_CLANS.Lyrezi, { now: NOON - 60 });
  return vampire;
}

/**
 * An online session at noon, loaded on the character's own clock, standing outdoors or on holy ground.
 * @param {{ holy?: boolean }} [where]
 */
function onlineSession({ holy = false } = {}) {
  let worldNow = NOON;
  setSharedClock(() => worldNow);
  setPassiveSpecialsHost({ now: () => worldNow, isInside: () => holy, inPrison: () => false, isHolyPlace: () => holy });
  const vampire = hoodedVampire();
  setOwnMinutes(NOON - 30);
  resetMagicRoundMarker(NOON - 30);
  const sinks = { hurt: (/** @type {number} */ n) => { vampire.health = Math.max(0, vampire.health - n); }, heal: () => {} };
  /** Live `seconds` of real time, one tick. @param {number} seconds */
  const live = (seconds) => {
    worldNow += seconds * CLASSIC_MINUTES_PER_SECOND;
    return tickPlayerMinutes({ entity: vampire, classicMinutes: ownMinutes(), dt: seconds, realSeconds: seconds, sinks });
  };
  return { vampire, live };
}

test('a hooded vampire burns at the sun\'s own rate, and a told clock\'s step burns nothing', () => {
  const { vampire, live } = onlineSession();
  assert.equal(cloakState(vampire.equip.slots).hood, true);
  const burn = sunBurnAmount(vampire);
  assert.equal(burn, 12, 'a raised hood lets half of 2% through');
  for (let second = 0; second < SECONDS_PER_BURN; second++) live(1);
  assert.equal(vampire.health, 1262 - burn, 'one burn in the time between two burns');

  const before = vampire.health;
  const told = Math.floor(ownMinutes()) + TOLD_AHEAD_MINUTES;
  applyServerFields(vampire, { classicMinutes: told });
  assert.equal(ownMinutes(), told, 'the home\'s clock is taken');
  const window = live(1).magicRoundWindow;
  assert.ok(window.rounds >= TOLD_AHEAD_MINUTES, 'the step\'s rounds still run, its effects aging with the clock');
  assert.equal(vampire.health, before, 'the step was not lived in the sun');

  for (let second = 0; second < SECONDS_PER_BURN; second++) live(1);
  assert.equal(vampire.health, before - burn, 'after the step the sun burns at its own rate again');
});

test('a told clock\'s step on holy ground burns nothing either', () => {
  const { vampire, live } = onlineSession({ holy: true });
  live(1);
  const before = vampire.health;
  applyServerFields(vampire, { classicMinutes: Math.floor(ownMinutes()) + TOLD_AHEAD_MINUTES });
  live(1);
  assert.equal(vampire.health, before);
  for (let second = 0; second < SECONDS_PER_BURN; second++) live(1);
  assert.ok(vampire.health < before, 'the temple burns at its own rate after the step');
});
