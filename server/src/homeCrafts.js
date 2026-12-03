// @ts-check
// A craft the judge rolled (net/realm/actKinds.js CRAFT_KINDS) goes on the save the home holds at once
// (server/src/characterHome.js `_do`), as an arrival does (homeArrivals.js): the pieces it took out leave the save, the
// ones it changed stand as the judge made them, each new one goes in under an id the home mints, and each stack's count
// moves. So the page's next frame and checkpoint find the craft's result held already, and a copy of a piece from
// before the craft never stands again. A piece the craft names that the save no longer holds lays nothing, and the page
// asks again.
import { craftLaid } from '../../src/net/realm/craftBook.js';
import { pieceBookOf } from '../../src/net/realm/pieceBook.js';
import { lawfulItem } from '../../src/systems/item/itemLaw.js';
import { mintItemId } from '../../src/systems/item/itemIds.js';

/**
 * The judge's craft answer `pc` laid on `save` (parsed, in place): `{ pc }` the answer as laid, each new piece with the
 * id the home gave it, or `{ pc: null }` for an act that moved no piece; null when a piece or a count it names no longer
 * stands in the save, or a piece it makes is no lawful one (the item law's own refusal), and nothing was laid.
 * @param {any} save @param {import('../../src/net/realm/craftBook.js').CraftPieces | undefined} pc
 */
export function craftOnSave(save, pc) {
  if (!pc) return { pc: null };
  const made = [...(pc.b ?? []), ...(pc.n ?? []), ...(pc.s ?? []).flatMap((e) => (e[1] > 0 ? [e[3]] : []))];
  if (!made.every((it) => lawfulItem(it))) return null;
  const laid = craftLaid(save, pc, { mint: () => mintItemId(), strict: true });
  return laid ? { pc: laid } : null;
}

/**
 * `book` with the pieces a craft took out or changed let go of (`arrived`, the home's copies of what arrived since the
 * save, in place too): an arrival accepted or a change of power recorded before the craft is no word for that piece now,
 * so only the save's copy, the craft's, stands at the next checkpoint.
 * @param {any} book @param {import('../../src/net/realm/craftBook.js').CraftPieces} pc @param {Map<string, any>} arrived
 */
export function craftBooked(book, pc, arrived) {
  const gone = new Set([...(pc.x ?? []), ...(pc.b ?? []).map((it) => it.uid)]);
  if (!gone.size) return book;
  for (const uid of gone) arrived.delete(uid);
  const b = pieceBookOf(book) ?? {};
  if (b.ar) b.ar = b.ar.filter(([u]) => !gone.has(u));
  if (b.up) b.up = b.up.filter(([u]) => !gone.has(u));
  return pieceBookOf(b);
}
