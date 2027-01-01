// @ts-check
// What the Enchanting Station's page keeps between its drawings: the pieces chosen to be taken apart, how the list is
// sifted, and the run under way. It touches no page, so it is tested on its own.
import { RARITY_ORDER, RARITIES, rarityAttr } from '../../../systems/loot/lootRarity.js';
import { sweepSpares } from '../../../systems/loot/sweepSpares.js';
import { freshPackSift } from '../../packPicker.js';

/** A listed piece with the Enchanting experience the service would pay for it.
 *  @typedef {import('./disenchantPieces.js').CraftedPiece & { xp: number }} BenchPiece */
/** A run through the chosen pieces: how many it has asked for, of how many, the one it is at, what it waits for, and the
 * pieces already `gone`. `isStopping` ends it once the piece it is at is answered.
 * @typedef {{ at: number, of: number, name: string, waits: string | null, gone: Set<string>, isStopping: boolean }} Run
 */

/** The page's state. `armedAt` is when the first of the two presses came, or null. `redraw` draws the page again and
 *  `paint` only what changes under it; each is the page's that stands now. */
export const freshDisenchant = () => ({
  chosen: /** @type {Set<string>} */ (new Set()),
  sift: freshPackSift(),
  armedAt: /** @type {number | null} */ (null),
  run: /** @type {Run | null} */ (null),
  word: /** @type {string[] | null} */ (null),
  heights: /** @type {Map<string, number>} */ (new Map()),
  letListGo: () => {},
  redraw: () => {},
  paint: () => {},
});
/** @typedef {ReturnType<typeof freshDisenchant>} DisenchantState */

/** Whether the station can take a piece apart: one under one Essence, the service refuses. @param {BenchPiece} piece */
export const givesEssence = (piece) => piece.essence >= 1;

/** Ends the run once the piece it is at is answered. Answers whether there was one to end. @param {DisenchantState} state */
export function stopRun(state) {
  if (!state.run || state.run.isStopping) return false;
  state.run.isStopping = true;
  state.paint();
  return true;
}

/** Lets go of what was chosen and said: a page opened again never holds pieces chosen on an earlier visit.
 *  @param {DisenchantState} state */
export function letPicksGo(state) {
  state.chosen.clear();
  state.armedAt = null;
  state.word = null;
}

/** Starts the page plain. @param {DisenchantState} state */
export function resetDisenchant(state) {
  stopRun(state);
  state.letListGo();
  Object.assign(state, freshDisenchant());
}

/** Chooses a piece, or lets it go. Any change asks for both presses again. @param {DisenchantState} state
 *  @param {string} provenance */
export function togglePiece(state, provenance) {
  if (!state.chosen.delete(provenance)) state.chosen.add(provenance);
  state.armedAt = null;
}

/** The pieces one press chooses among those shown: all that give Essence, but what a sweep spares.
 *  @param {readonly BenchPiece[]} shown */
export const sweptPieces = (shown) => shown.filter((piece) => givesEssence(piece) && !sweepSpares(piece.item));

/** Chooses every piece a sweep takes of those shown, beside what is chosen already. @param {DisenchantState} state
 *  @param {readonly BenchPiece[]} shown */
export function chooseShown(state, shown) {
  for (const piece of sweptPieces(shown)) state.chosen.add(piece.provenance);
  state.armedAt = null;
}

/** The pieces chosen that the pack still holds, in the pack's order. @param {DisenchantState} state
 *  @param {readonly BenchPiece[]} pieces */
export const chosenOf = (state, pieces) =>
  pieces.filter((piece) => givesEssence(piece) && state.chosen.has(piece.provenance));

/** The tiers of some pieces, the highest first: "1 Legendary, 4 Rare". Common is not named.
 *  @param {readonly BenchPiece[]} pieces */
export function tierWords(pieces) {
  const tiers = pieces.map((piece) => rarityAttr(piece.item));
  return [...RARITY_ORDER]
    .reverse()
    .map((tier) => ({ tier, count: tiers.filter((one) => one === tier).length }))
    .filter(({ count }) => count > 0)
    .map(({ tier, count }) => `${count} ${RARITIES[/** @type {keyof typeof RARITIES} */ (tier)].label}`)
    .join(', ');
}

/**
 * What some pieces come to. The Essence past the Stores' `room` is `lost`, and the experience stops at the room its track
 * has left, as the service counts both.
 * @param {readonly BenchPiece[]} pieces
 * @param {{ room: number, xpRoom: number, fee: number }} station `fee` the enchanter's gold for one piece
 */
export function totalsOf(pieces, { room, xpRoom, fee }) {
  const sum = (/** @type {(piece: BenchPiece) => number} */ read) =>
    pieces.reduce((total, piece) => total + read(piece), 0);
  const essence = sum((piece) => piece.essence);
  return {
    count: pieces.length,
    essence,
    lost: Math.max(0, essence - room),
    xp: Math.min(
      xpRoom,
      sum((piece) => piece.xp),
    ),
    gold: pieces.length * fee,
    withGems: pieces.filter((piece) => piece.loses).length,
  };
}
