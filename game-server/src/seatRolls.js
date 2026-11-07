// The game server's roll of a seat's own swing, shaft or spell at a foe. A record's sheet is its player's own
// (src/systems/ownPowers.js), so each power reads it as the seat's own client reads its entity. A path keeps its
// windows, stacks and marks in its module, the local player's, and one process serves many seats: so each roll runs
// with that seat's own memory of its martial and arcane paths in their place. Importing the two modules here
// registers their powers in every worker that rolls. A foe's blow at a seat runs through here too, its scale held out.
import { asMartialSeat, martialSeatMemory, martialStrike } from '../../src/systems/martialPowers.js';
import { asArcaneSeat, arcaneSeatMemory } from '../../src/systems/arcanePowers.js';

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

/**
 * `roll()`, a foe's blow at a seat, with the foe's own scale held out. The struck client scales the blow by its copy
 * of the foe (gsFoesHost.js servedRoll), which wears the foe's marks and holds its own player's scales of it, so the
 * scale is applied there, once. Answers the roll.
 */
export function rollAtSeat(entity, roll) {
  const scale = entity.damageScale;
  if (scale === undefined || scale === 1) return roll();
  entity.damageScale = 1;
  try {
    return roll();
  } finally {
    entity.damageScale = scale;
  }
}
