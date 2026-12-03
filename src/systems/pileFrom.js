// @ts-check
// Who put down a piece this player just took from a shared container (roomLoot.js putterOf). The grant names the
// giver here as it hands the piece over, and the pack watch reads it when it asks the home for the piece, so the
// home can ask the giver's home to give it up (net/realm/pieceBook.js, kind `pile`). A leaf: it imports nothing.

/** @type {WeakMap<object, string>} a piece handed over whole, by the object that went into the pack */
const givers = new WeakMap();
/** @type {{ item: any, from: string }[]} the newest stacks handed over: a stack merges into the pack's own */
const stacksFrom = [];
/** The most stacks kept. */
const STACKS_KEPT = 32;

/** `item`, about to go into the pack, was put down by character `from`. @param {any} item @param {string | null} from */
export function pileFrom(item, from) {
  if (!item || typeof item !== 'object' || typeof from !== 'string' || !from) return;
  givers.set(item, from);
  stacksFrom.push({ item, from });
  if (stacksFrom.length > STACKS_KEPT) stacksFrom.shift();
}
/** Who put `item` down, or null. @param {any} item */
export const pileFromOf = (item) => (item && typeof item === 'object' ? (givers.get(item) ?? null) : null);
/** The stacks handed over, newest last, each with its giver. */
export const pileStacks = () => stacksFrom;
