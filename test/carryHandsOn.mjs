// The world's hands on a character's bag and pack (scenes/world.js carryHands), for the tests of a professions' book.
import { bagTakesOf, giveCarried, heldOf, mintCarried, roomFor, takeCarried } from '../src/systems/materialsBag.js';
import { homeHeldOf, takeWordOf } from '../src/systems/takeWords.js';

/** The hands on `entity`. `flush` is its checkpoint, and answers whether the save landed.
 *  @param {any} entity @param {() => Promise<boolean>} flush @returns {any} */
export const carryHandsOn = (entity, flush) => ({
  held: (/** @type {string} */ key) => heldOf(entity, key, { counter: false }),
  heldAll: (/** @type {string} */ key) => heldOf(entity, key),
  saved: homeHeldOf,
  word: takeWordOf,
  room: (/** @type {string} */ key) => roomFor(entity, key),
  mint: (/** @type {string} */ key, /** @type {number} */ n) => mintCarried(entity, key, n),
  give: (/** @type {string} */ key, /** @type {number} */ n) => giveCarried(entity, key, n),
  take: (
    /** @type {string} */ key,
    /** @type {number} */ n,
    /** @type {any} */ id,
    /** @type {any} */ order,
    counter = false,
  ) => takeCarried(entity, key, n, id, order, { counter }),
  stamped: (/** @type {string} */ id) => Object.hasOwn(bagTakesOf(entity), id),
  unstamp: (/** @type {string} */ id) => {
    delete entity.bagTakes?.[id];
  },
  stamps: () => Object.entries(bagTakesOf(entity)).map(([id, take]) => ({ id, .../** @type {any} */ (take) })),
  flush,
});
