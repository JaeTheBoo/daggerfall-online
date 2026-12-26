// The game server's roll of a seat's own swing, shaft or spell at a foe. A record's sheet is its player's own
// (src/systems/ownPowers.js), so each power reads it as the seat's own client reads its entity. A path keeps its
// windows, stacks and marks in its module, the local player's, and one process serves many seats: so each roll runs
// with that seat's own memory of its martial and arcane paths in their place. Importing the two modules here
// registers their powers in every worker that rolls. A foe's blow at a seat runs through here too, its scale held out.
import { asMartialSeat, martialSeatMemory, martialStrike } from '../../src/systems/martialPowers.js';
import { asArcaneSeat, arcaneSeatMemory } from '../../src/systems/arcanePowers.js';
import { registerAttackResolutionListener } from '../../src/combat/formulas.js';
import { dodgingWord } from '../../src/combat/dodgeRoll.js';
import { GS_HARM_ARMOUR_MAX, GS_HARM_DODGING } from '../../src/net/gsWire.js';
import { beforeArmourTimes } from '../../src/combat/hitBeforeArmour.js';
import { seatThreatOf } from './seatChallenge.js';

/** Each sheet's memory of its paths, for as long as the sheet is the seat's. */
const memories = new WeakMap();

/** The seat memory of `sheet`, made the first time it is rolled on. */
function memoryOf(sheet) {
  let memory = memories.get(sheet);
  if (!memory) {
    memory = { martial: martialSeatMemory(), arcane: arcaneSeatMemory() };
    memories.set(sheet, memory);
  }
  return memory;
}

/** Runs `fn`, a roll on `sheet`, with that seat's memory of its paths in place. Answers what `fn` answers. */
export function asSeat(sheet, fn) {
  const memory = memoryOf(sheet);
  return asMartialSeat(memory.martial, () => asArcaneSeat(memory.arcane, fn));
}

/**
 * `roll()`, a seat's blow at `target` rolled on `sheet`, with the seat's paths in it as on its client: the passive
 * weighs the blow, and a blow that lands is told to the path, as the client's strike listener is told. Answers the roll.
 */
export function rollAsSeat(sheet, target, roll) {
  return asSeat(sheet, () => {
    const dmg = roll();
    if (dmg > 0) martialStrike(sheet, target, dmg);
    return dmg;
  });
}

/** The name a seat's roll is heard under while it rolls (rollNotedAsSeat). */
const ROLL_HEARD = 'gs:seatRoll';

/**
 * `roll()` as rollAsSeat rolls it, and what the formula said of that blow: whether its critical strike and its
 * backstab came up. The page's own roll tells its hit numbers these; a seat's page hears them in the verdict.
 * Answers `{ dmg, critical, backstab }`.
 * @param {any} sheet @param {any} target @param {() => number} roll
 */
export function rollNotedAsSeat(sheet, target, roll) {
  const noted = { critical: false, backstab: false };
  registerAttackResolutionListener(ROLL_HEARD, (/** @type {any} */ r) => {
    if (r.attacker !== sheet || r.target !== target) return;
    noted.critical = !!r.critical;
    noted.backstab = !!r.backstab;
  });
  try {
    const dmg = rollAsSeat(sheet, target, roll);
    return { dmg, ...noted };
  } finally {
    registerAttackResolutionListener(ROLL_HEARD, null);
  }
}

/**
 * A verdict's words for a roll's notes (net/gsWire.js readGsBlow): `cr` its critical strike, `bs` its backstab.
 * Only a blow that took health says them, as the hit numbers show neither on a miss or a nought.
 * @param {{ critical?: boolean, backstab?: boolean } | null | undefined} noted @param {number} landed
 */
export function rollWords(noted, landed) {
  if (!noted || !(landed > 0)) return {};
  return { ...(noted.critical ? { cr: 1 } : {}), ...(noted.backstab ? { bs: 1 } : {}) };
}

/** Sets `key` on `entity` back to `value`, or takes it off where it was never set. */
function putBack(entity, key, value) {
  if (value === undefined) delete entity[key];
  else entity[key] = value;
}

/**
 * `roll()`, a foe's blow at `seat`, with the foe's own scale held out. The struck client scales the blow by its copy
 * of the foe (gsFoesHost.js servedRoll), which wears the foe's marks and holds its own player's scales of it, so the
 * scale is applied there, once. Whether the blow lands is the server's, so the roll reads the struck seat's own hero
 * miss cut where the foe answers it (seatChallenge.js answersSeatHero), not the cut of the seat it was built for.
 * Answers the roll.
 * @param {any} entity @param {any} seat @param {() => number} roll
 */
export function rollAtSeat(entity, seat, roll) {
  const [scale, missCut] = [entity.damageScale, entity.heroMissCut];
  const seatMissCut = entity.answersHero ? seatThreatOf(seat).missCut : 0;
  if ((scale === undefined || scale === 1) && (missCut ?? 0) === seatMissCut) return roll();
  // the roll weighs the blow's heavy part by the scale that is laid on it after (combat/foeHeavyHarm.js)
  entity.damageScaleHeldOut = scale;
  entity.damageScale = 1;
  entity.heroMissCut = seatMissCut;
  try {
    return roll();
  } finally {
    delete entity.damageScaleHeldOut;
    putBack(entity, 'damageScale', scale);
    putBack(entity, 'heroMissCut', missCut);
  }
}

/** The name a foe's blow at a seat is heard under while it rolls (rollAtSeatHeard). */
const FOE_ROLL_HEARD = 'gs:foeRollAtSeat';

/**
 * `roll()` as rollAtSeat rolls it, and what the formula said of that blow at the seat's sheet: its resolution, with
 * whether the seat's Dodging dodged it or let it graze (combat/dodgeRoll.js). Answers `{ dmg, resolution }`, the
 * resolution null where the formula said nothing of a blow at that sheet.
 * @param {any} entity @param {any} seat @param {() => number} roll
 */
export function rollAtSeatHeard(entity, seat, roll) {
  let resolution = null;
  registerAttackResolutionListener(FOE_ROLL_HEARD, (/** @type {any} */ heard) => {
    if (heard.attacker === entity && heard.target === seat.sheet) resolution = heard;
  });
  try {
    return { dmg: rollAtSeat(entity, seat, roll), resolution };
  } finally {
    registerAttackResolutionListener(FOE_ROLL_HEARD, null);
  }
}

/**
 * A `harm` frame's word for the seat's Dodging (net/gsWire.js GS_HARM_DODGING) on a foe's blow that landed `landed`:
 * `dw` 1 a dodge, 2 a graze, none for any other blow. The struck page says it as its own roll would.
 * @param {any} resolution the blow's resolution (rollAtSeatHeard) @param {number} landed
 */
export function dodgingWords(resolution, landed) {
  const word = dodgingWord(resolution, landed);
  return word ? { dw: GS_HARM_DODGING[/** @type {'dodge'|'graze'} */ (word)] } : {};
}

/**
 * A `harm` frame's word for the seat's armour on a foe's blow that landed `landed`: `ar`, what it stopped for each 100
 * points that landed, none where it stopped nothing. A share and not a number, as the page lands the blow at its own scale
 * of the foe.
 * @param {any} resolution the blow's resolution (rollAtSeatHeard) @param {number} landed
 */
export function armourWords(resolution, landed) {
  const stopped = landed > 0 ? Math.round((beforeArmourTimes(resolution) - 1) * 100) : 0;
  return stopped > 0 ? { ar: Math.min(GS_HARM_ARMOUR_MAX, stopped) } : {};
}
