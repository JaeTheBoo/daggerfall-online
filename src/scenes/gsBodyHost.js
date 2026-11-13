// The page's half of a held foe's body (game-server/src/loot.js). A foe of this page's own pools that the game server
// holds dies by the server's word, and what its body carries is the server's roll: the room's one list for it, this
// player's own bonus beside it, and what reached the foe alive. The page lays that list on the body in place of its
// own roll, and each piece the player takes off it is claimed of the server, which grants it under an id its home
// knows. A claimed piece is out of the pack until the verdict, as a dungeon's is (systems/loot/claimLedger.js): given
// on the grant, back on the body when refused. A body whose list never comes keeps the page's own roll.
import { isGoldPieces } from '../systems/inventory.js';
import { roomClaimId } from '../systems/roomLoot.js';
import { createClaimLedger } from '../systems/loot/claimLedger.js';
import { shareableRecord } from '../net/bodyLoot.js';
import { mintSharedStamp } from '../net/wire.js';
import { actThroughHome } from '../systems/realmActs.js';

/** How long a body waits for the server's list before it shows the page's own roll, in milliseconds. */
export const BODY_LIST_WAIT_MS = 5_000;
/** How long after a foe fell here a record that says it stands is believed: one sent before the server heard of
 *  the blow that felled it says so too, and is still on its way. */
export const BODY_LIVES_AFTER_MS = 750;
/** The most words of bodies this page has not laid out yet that it keeps; the oldest goes first. */
export const BODY_WORDS_KEPT = 64;

/** Whether a container's name is a held foe's body: an encounter's, by its number. */
const isBodyKey = (/** @type {unknown} */ k) => typeof k === 'string' && /^enc:\d+$/.test(k);

/**
 * `send` puts a frame on the game server's socket and answers whether it went. `lane` answers the server's loot lane
 * for this room (net/gsLootLane.js), which holds each container's list, this player's bonus, the ids of granted
 * pieces and why claims were refused. `entity` is the player, `selfId` its relay id, `say` its line of text. A foe's
 * pool lays pieces on its body after the first (`f._gsPool.lay`), so none lands under an open window.
 * @param {{ send: (frame: object) => boolean, lane: () => any, entity: any, selfId?: () => string|null, say?: (line: string) => void, now?: () => number }} io
 */
export function createGsBodies({ send, lane, entity, selfId = () => null, say = () => {}, now = () => performance.now() }) {
  /** Each body the server's list is laid on, or waits for, by its container's name. @type {Map<string, any>} */
  const bodies = new Map();
  /** The room's last word of each body, for one whose foe has not fallen here yet. @type {Map<string, any>} */
  const words = new Map();
  const stamp = mintSharedStamp();
  let claimN = 0;
  // the claimer's ledger: a take is lifted out of the hands, given on the grant, said again until it is answered
  const ledger = createClaimLedger({ entity, say, newId: () => roomClaimId(selfId() ?? 'self', stamp, ++claimN) });

  /** More pieces on a body after its list was first laid, each remembered by the server's place for it. */
  function layMore(body, laid) {
    if (!laid.length || bodies.get(body.canon) !== body) return;
    for (const [piece, place] of laid) body.byObj.set(piece, place);
    const pieces = laid.map(([piece]) => piece);
    if (typeof body.f._gsPool?.lay === 'function') body.f._gsPool.lay(body.f, pieces);
    else (body.f.entity.items ??= []).push(...pieces);
    if (body.shut) body.f.corpseDisabled = false;
  }

  /** This player's own bonus for the body, as the pieces to lay: each with its place in the bonus. A piece that
   *  never rides a room's word is left out, as it could never be claimed. */
  function bonusOf(body) {
    const bonus = lane()?.bonus.get(body.canon);
    if (body.bonus || !body.terms || bonus?.g !== body.terms.g) return [];
    body.bonus = true;
    return bonus.pieces.map((piece, bp) => [{ ...piece }, { bp, ...(bonus.h ? { bh: bonus.h } : {}) }]).filter(([piece]) => shareableRecord(piece));
  }

  /** The server's list laid on the body, once its word and its list are both here. Answers whether it was laid. */
  function fill(body) {
    const word = words.get(body.canon);
    const base = lane()?.bases.get(body.canon);
    if (body.filled || !word || !base || base.g !== word.g) return false;
    const gone = new Set(Array.isArray(word.x) ? word.x : []);
    const counts = new Map(Array.isArray(word.c) ? word.c : []);
    const laid = [];
    base.items.forEach((piece, p) => {
      if (!gone.has(p)) laid.push([counts.has(p) ? { ...piece, stackCount: counts.get(p) } : piece, { p }]);
    });
    (Array.isArray(word.s) ? word.s : []).forEach((piece, i) => laid.push([{ ...piece }, { sp: word.si?.[i] ?? `s:${i}` }]));
    body.terms = { g: word.g, lv: word.lv, n: word.n ?? 1, tm: word.tm };
    body.h = base.h;
    const list = [...laid.filter(([piece]) => shareableRecord(piece)), ...bonusOf(body)];
    for (const [piece, place] of list) body.byObj.set(piece, place);
    body.f.entity.items = list.map(([piece]) => piece);
    if (body.shut) body.f.corpseDisabled = false;
    body.filled = true;
    return true;
  }

  /** The claim's frame: the container's terms as the server minted them, and the one claim. */
  function frameOf(body, id, place, n) {
    const { g, lv, n: fighters, tm } = body.terms;
    const claim = { id, n, tm, ...('bp' in place ? { bp: place.bp, ...(place.bh ? { bh: place.bh } : {}) } : 'sp' in place ? { sp: place.sp } : { p: place.p }) };
    return { t: 'claim', w: { k: body.canon, g, lv, ...(fighters > 1 ? { n: fighters } : {}), tm, h: body.h, ...('bp' in place ? { bq: [claim] } : { q: [claim] }) } };
  }

  /** A claim's verdict: what was granted goes to the player's hands under the server's id, and what was not goes
   *  back on the body, with the server's reason said. */
  function settle(id, g) {
    const c = ledger.get(id);
    if (!c || c.done) return;
    const at = lane();
    const { body, place } = c.meta;
    const lifted = c.give;
    const granted = Math.max(0, Math.min(c.n, Math.trunc(Number(g)) || 0));
    const gold = isGoldPieces(c.item);
    if (granted > 0) {
      const uid = at?.uids.get(id) ?? null;
      if (uid) at.uids.delete(id);
      if (uid && !gold && c.item && typeof c.item === 'object' && Object.isExtensible(c.item)) c.item.uid = uid;
      // a realm character's granted coin comes as its home's own change, never twice
      if (gold && actThroughHome()) c.give = 0;
    }
    // a take the server refused for where this player stands is said as that, never as another's take
    const why = granted > 0 ? null : (at?.refusedText?.(id) ?? null);
    if (why) say(why);
    ledger.resolve(id, granted, { withdrawn: !!why });
    const back = lifted - granted;
    if (back <= 0) return;
    layMore(body, [[Number.isInteger(c.item?.stackCount) ? { ...c.item, stackCount: back } : { ...c.item }, place]]);
  }

  /** A body let go: one still waiting shows the page's own roll again. */
  function release(body) {
    if (!body.filled && body.f.entity) body.f.entity.items = body.own;
    if (body.shut && !body.filled) body.f.corpseDisabled = false;
    if (body.f._gsBody === body.canon) body.f._gsBody = null;
    bodies.delete(body.canon);
  }

  return {
    /** A held foe of this page's own died by the server's word: its body carries nothing of the page's roll, and
     *  takes the server's list as soon as it is here. Until then it is shut. Answers whether the body is the server's. */
    fell(f) {
      if (f?._gs == null || !f.entity || f.corpseDisabled || !lane()) return false;
      const canon = `enc:${f._gs}`;
      if (bodies.has(canon)) return true;
      const body = { f, canon, own: f.entity.items ?? [], at: now(), terms: null, h: null, filled: false, bonus: false, shut: true, byObj: new WeakMap() };
      f.entity.items = [];
      f.corpseDisabled = true;
      f._gsBody = canon;
      bodies.set(canon, body);
      fill(body);
      return true;
    },
    /**
     * The player took `n` of `obj` off a body (scenes/bodyLootHost.js settleOwn). Where the piece is one the server
     * laid, the take is claimed of it: the piece leaves the player's hands until the verdict. Answers whether it was.
     */
    took(f, obj, n) {
      const body = f?._gsBody ? bodies.get(f._gsBody) : null;
      const place = body?.filled && obj ? (body.byObj.get(obj) ?? null) : null;
      if (!place || !(n > 0)) return false;
      const c = ledger.take(body.canon, 'bp' in place ? { sp: `b${place.bp}` } : place, obj, n, { body, place }, now());
      c.meta.frame = frameOf(body, c.id, place, n);
      if (send(c.meta.frame)) return true;
      // a frame that never left is no claim: the piece stays in the hands it was taken to
      ledger.keep((x) => x === c);
      return false;
    },
    /** One `loot` frame as the wire read it (gsWire.js readGsLoot): the words of bodies are kept, each verdict on a
     *  claim of this page's is settled, and a body whose list or bonus is now here is laid out. */
    loot(read) {
      for (const w of read?.l ?? []) {
        if (!isBodyKey(w?.k)) continue;
        words.delete(w.k);
        words.set(w.k, w);
        while (words.size > BODY_WORDS_KEPT) words.delete(words.keys().next().value);
        for (const y of Array.isArray(w.y) ? w.y : []) if (Array.isArray(y)) settle(y[0], y[1]);
      }
      for (const body of bodies.values()) {
        if (!body.filled) fill(body);
        else layMore(body, bonusOf(body));
      }
    },
    /** The server's record says `f` stands: the death was this page's alone, so the body waits for no list of
     *  the server's and shows the page's own roll. */
    lives(f, nowMs = now()) {
      const body = f?._gsBody ? bodies.get(f._gsBody) : null;
      if (body?.f === f && !body.filled && nowMs - body.at >= BODY_LIVES_AFTER_MS) release(body);
    },
    /** Whether the server's list is laid on `f`'s body, or still waited for: its page keeps the foe held while so. */
    holds: (f) => !!f?._gsBody && bodies.get(f._gsBody)?.f === f,
    /** Each report: a body that waited too long for its list shows the page's own roll, and a claim with no
     *  verdict yet is said again under the same id, which the server answers from its ledger. */
    pump(nowMs = now()) {
      for (const body of [...bodies.values()]) if (!body.filled && nowMs - body.at >= BODY_LIST_WAIT_MS) release(body);
      for (const c of ledger.due(nowMs).resay) if (bodies.get(c.container) === c.meta.body) send(c.meta.frame);
    },
    /** `f` left its pool: its body is tracked no more. */
    forget(f) {
      const body = f?._gsBody ? bodies.get(f._gsBody) : null;
      if (body?.f === f) release(body);
    },
    /** The socket closed or left the room. The server forgets a seat's held foes as it goes, so no claim in flight
     *  can be answered: each piece goes with its claimer, and no body is the server's. */
    stop() {
      ledger.keep(() => true, now());
      ledger.clear();
      for (const body of [...bodies.values()]) release(body);
      words.clear();
    },
    /** How many claims wait for their verdict. */
    get pending() {
      return ledger.open().length;
    },
  };
}
