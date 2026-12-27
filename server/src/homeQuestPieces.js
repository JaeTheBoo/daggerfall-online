// @ts-check
// A home's quest pieces kept for their steps (src/net/realm/questKeptPieces.js). A piece packed before its take's
// record holds the steps is answered with an id and kept on the take, so the page asks nothing again; it is laid in
// the save the moment the record holds them (after the game server's kill, a seat, or another quest piece packed),
// spent from its take as a piece packed then is, and told as one numbered change that puts it in the page's pack.
// A stack has no id to keep it by: it leaves the page meanwhile, and the same change brings it back.
import { HOME_FLUSH_LATER_MS } from '../../src/net/realm/charHome.js';
import { CHANGE_PIECES_MOST } from '../../src/net/realm/homeChange.js';
import { stacks, isJoinableStack, printOf, piecesOf, countOf } from '../../src/net/realm/pieceBook.js';
import { questPieceProved } from '../../src/net/realm/questBook.js';
import { questPieceKept, questPiecesDue, questStackKept } from '../../src/net/realm/questKeptPieces.js';
import { mintItemId } from '../../src/systems/item/itemIds.js';
import { questBookHeld, clockQuested } from './homeQuests.js';

/**
 * The quest arrivals of `arrivals` that wait for their steps (`waits`, homeQuests.js questArrivals), kept on held
 * character `h`'s takes: each by its arrival, with the id it is kept under, or for a stack the count the page may hold
 * of its kind meanwhile (`mostOf`: the home's count and room), the rise past it kept.
 * @param {any} h @param {any[]} arrivals @param {ReadonlySet<string>} waits @param {(a: any) => number} [mostOf]
 * @returns {Map<string, string | number>}
 */
export function questPiecesKeptIn(h, arrivals, waits, mostOf = () => 0) {
  /** @type {Map<string, string | number>} */
  const kept = new Map();
  let book = questBookHeld(h);
  for (const a of arrivals) {
    if (!waits.has(a?.i)) continue;
    if (stacks(a.it)) {
      // the stack leaves the page until the steps are held, and comes back as the change that lays it
      const most = Math.max(0, mostOf(a));
      const s = questStackKept(book, a.it, (a.n ?? countOf(a.it)) - most);
      if (!s.kept) continue;
      book = s.book;
      kept.set(a.i, most);
      continue;
    }
    const v = questPieceKept(book, a.it, mintItemId());
    if (!v.uid) continue;
    book = v.book;
    kept.set(a.i, v.uid);
  }
  if (!kept.size) return kept;
  h.heldClock = clockQuested(h.heldClock, book);
  h.dirty = true;
  h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
  return kept;
}

/**
 * The kept pieces of held character `h` whose steps are on its record, laid in its save, stored and told. Only where
 * the home holds the rules (`mode` `on`) is a piece kept. Answers how many were laid.
 * @param {any} home the Character @param {any} h @param {string} mode the home's claims
 */
export async function questPiecesLaid(home, h, mode) {
  const o = h?.owned;
  if (mode !== 'on' || !o || h.dead || typeof h.save !== 'string') return 0;
  const { book, due } = questPiecesDue(questBookHeld(h), o.rooms ?? []);
  if (!due.length) return 0;
  const save = JSON.parse(h.save);
  if (!Array.isArray(save.items)) save.items = [];
  const held = piecesOf(save);
  let b = book;
  /** @type {any[]} */
  const laid = [];
  for (const { key, it, n } of due) {
    const v = questPieceProved(b, key, printOf(it));
    if (!v.ok) continue;
    b = v.book;
    if (n !== undefined) {
      // a stack goes in beside its unworn like, and the page is told it as the record the take kept
      const row = { ...it, stackCount: Math.min(n, v.many) };
      if (!(row.stackCount > 0)) continue;
      const same = save.items.find((/** @type {any} */ x) => x && isJoinableStack(x) && printOf(x) === printOf(it));
      if (same) same.stackCount = countOf(same) + row.stackCount;
      else save.items.push(row);
      laid.push(row);
      continue;
    }
    if (held.by.has(it.uid)) continue;
    save.items.push(it);
    laid.push(it);
  }
  h.heldClock = clockQuested(h.heldClock, b);
  if (laid.length) h.save = JSON.stringify(save);
  h.dirty = true;
  h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
  /** @type {any[]} */
  const told = [];
  for (let n = 0; n < laid.length; n += CHANGE_PIECES_MOST) told.push(home._change(o, { a: laid.slice(n, n + CHANGE_PIECES_MOST) }));
  console.log(`gains: ${h.id} ${mode} quest pieces kept and laid ${laid.length}: ${due.map((d) => d.key).join(' ')}`);
  await home._keepLight();
  for (const ch of told) home._tell({ t: 'own', ...ch });
  await home._arm();
  return laid.length;
}
