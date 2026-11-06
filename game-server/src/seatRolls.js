// The game server's roll of a seat's blow at a foe, a swing's and a shaft's, with the seat's martial path in it. A
// record's sheet is another machine's, so no fold meant for the local player runs on it; a path's passive is the seat's
// own, so the roll reads the sheet as the seat's own client reads it, with that seat's memory of its path. Importing
// martialPowers.js here registers the paths' blow in every worker that rolls a blow.
import { asMartialSeat, martialSeatMemory, martialStrike } from '../../src/systems/martialPowers.js';

/** Each sheet's memory of its path, for as long as the sheet is the seat's. */
const memories = new WeakMap();

/** A record's sheet as the online client reads its own: not another machine's, and with Master Skills in force. */
export const ownView = (sheet) => Object.create(sheet, { peer: { value: false }, _online: { value: true } });

/** The seat memory of `sheet`, made the first time it is rolled on. */
function memoryOf(sheet) {
  let memory = memories.get(sheet);
  if (!memory) {
    memory = martialSeatMemory(sheet, ownView(sheet));
    memories.set(sheet, memory);
  }
  return memory;
}

/**
 * `roll()`, a seat's blow at `target` rolled on `sheet`, with the seat's path in it as on its client: the passive
 * weighs the blow, and a blow that lands is told to the path, as the client's strike listener is told. Answers the roll.
 */
export function rollAsSeat(sheet, target, roll) {
  const memory = memoryOf(sheet);
  return asMartialSeat(memory, () => {
    const dmg = roll();
    if (dmg > 0) martialStrike(memory.view, target, dmg);
    return dmg;
  });
}
