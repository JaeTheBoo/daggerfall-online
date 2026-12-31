// @ts-check
// The account service's made words on the page (net/realm/madeGrant.js): what a professions answer put in the pack or
// laid on a held piece is told to the proof door as kind `made` (proofTold.js), with the service's words as its proof
// (`pf: { mg }`). A brew's or a mix's potions, a withdrawal's units and a carried harvest's goods are told by their kind, a temper
// and a reforge on the piece they changed. A crafted piece carries its own record: it is told as the pack watch first
// sees it in the lists (`madeSeen`), since the host mints it after the answer is heard. One not seen lapses.
import { MADE_PER_ENTRY } from '../net/realm/madeGrant.js';
import { stacks } from '../net/realm/pieceBook.js';
import { mintPieces, temperItem, reforgeItem } from './smithItems.js';
import { laySocketTry } from './loot/socketCraft.js';
import { potionsMadeOf } from './alchemyItems.js';
import { mintMaterialItem } from './professions/profItems.js';
import { extraStored } from '../net/bagLaw.js';
import { proofTold, proofOf } from './proofTold.js';
import { PROOF_CHARS_MAX } from '../net/realm/proofBook.js';

/** The proved kind the service's goods are asked under. */
export const MADE_KIND = 'made';
/** How long a crafted piece's record waits for the piece to be seen, and how many wait at once. */
const MADE_KEPT_MS = 10 * 60_000;
const MADE_HELD_MAX = 64;

/** @type {Map<string, { word: string, at: number }>} a crafted piece's record, by its provenance */
let pieces = new Map();
let now = () => Date.now();

/** The words told of `it` before, of kind made, with `word` after them: two brews of one potion rise as one stack.
 *  @param {any} it @param {string} word */
function told(it, word) {
  const was = proofOf(it);
  const mg = was?.k === MADE_KIND && Array.isArray(/** @type {any} */ (was.pf)?.mg) ? /** @type {any} */ (was.pf).mg : [];
  let words = [...new Set([...mg, word])].slice(-MADE_PER_ENTRY);
  // the newest kept where the proof would be too long: a craft's records are the longest words
  while (words.length > 1 && JSON.stringify({ mg: words }).length > PROOF_CHARS_MAX) words = words.slice(1);
  proofTold(it, MADE_KIND, { mg: words });
}

/**
 * A professions answer heard (`data`, the service's), before the host lays what it made in the pack: its words told
 * for it. A craft's pieces by their records; a brew's or a mix's potions, a withdrawal's units and a carried harvest's goods by
 * their kinds. @param {any} data
 */
export function madeAnswered(data) {
  if (!data || typeof data !== 'object') return;
  const t = now();
  for (const [p, e] of pieces) if (t - e.at >= MADE_KEPT_MS) pieces.delete(p);
  for (const p of Array.isArray(data.pieces) ? data.pieces : []) {
    if (typeof p?.record !== 'string') continue;
    const it = mintPieces({ ...data, pieces: [p] })[0];
    if (!it) continue;
    // a stacking piece (a craft's arrows) rises by its kind; a single one is told as it is seen
    if (stacks(it)) told(it, p.record);
    else if (typeof p.provenance === 'string') pieces.set(p.provenance, { word: p.record, at: t });
  }
  while (pieces.size > MADE_HELD_MAX) pieces.delete(/** @type {string} */ (pieces.keys().next().value));
  if (typeof data.mw !== 'string') return;
  const potions = potionsMadeOf(data);   // a brew's or a mix's
  if (potions) {
    if (potions[0]) told(potions[0], data.mw);
    return;
  }
  for (const m of new Set([data.material, data.gem, data.extra && !extraStored(data) ? data.extra : null])) {
    const it = typeof m === 'string' ? mintMaterialItem(m) : null;
    if (it) told(it, data.mw);
  }
}

/** A harvest's trophy (`it`, a fish or a mount) before it goes in the pack, told with the word of the answer that gave
 *  it (`data.mw`), which names it among its goods. @param {any} it @param {any} data */
export function madeGiven(it, data) {
  if (it && typeof data?.mw === 'string') proofTold(it, MADE_KIND, { mg: [data.mw] });
}

/** Piece `it` first seen in the lists: a crafted piece the service's answer named is told its record. @param {any} it */
export function madeSeen(it) {
  if (!pieces.size || typeof it?.provenance !== 'string') return;
  const e = pieces.get(it.provenance);
  if (!e) return;
  pieces.delete(it.provenance);
  proofTold(it, MADE_KIND, { mg: [e.word] });
}

/** A temper's answer laid on `item` (smithItems.js temperItem), its word told with the change, and the piece's record
 *  re-signed at its new quality beside it. @param {any} item @param {any} data */
export function madeTempered(item, data) {
  const took = temperItem(item, data);
  if (took && typeof data?.mw === 'string')
    proofTold(item, MADE_KIND, { mg: [data.mw, ...(typeof data.record === 'string' ? [data.record] : [])] });
  return took;
}

/** A reforge's answer laid on line `index` of `item` (smithItems.js reforgeItem), its word told with the change and
 *  the line. @param {any} item @param {number} index @param {any} data */
export function madeReforged(item, index, data) {
  const line = reforgeItem(item, index, data?.seed);
  if (line && typeof data?.mw === 'string') proofTold(item, MADE_KIND, { mg: [data.mw], x: index });
  return line;
}

/** A socket try's answer laid on `item` (loot/socketCraft.js laySocketTry), its word told with the change. Answers
 *  whether the piece took it. @param {any} item @param {any} data */
export function madeSocketed(item, data) {
  const took = laySocketTry(item, data);
  if (took && typeof data?.mw === 'string') proofTold(item, MADE_KIND, { mg: [data.mw] });
  return took;
}

/** For a test: every crafted piece's record let go, and the clock they lapse by. @param {() => number} [clock] */
export function madeReset(clock = () => Date.now()) {
  pieces = new Map();
  now = clock;
}
