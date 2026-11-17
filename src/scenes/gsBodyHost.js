// The page's half of a held foe's body (game-server/src/loot.js). A foe the game server holds dies by the server's
// word, and what its body carries is the server's roll: the room's one list for it, what reached the foe alive, and
// this player's own bonus beside it. The page shows that list on the body, for the foe's own page and for every page
// that stands a puppet of it, and follows the room's word as others take from it. Each piece a player takes off it is
// claimed of the server, which grants it under an id its home knows. A claimed piece is out of the pack until the
// verdict, as a dungeon's is (systems/loot/claimLedger.js). The page never rolls a list in the server's place: a
// body with no list of the server's holds nothing.
import { isGoldPieces, addItem, addGoldPieces } from '../systems/inventory.js';
import { roomClaimId, composeRoomView, listMovesSince, markPersonal, pieceCount, ROOM_LAPSED_TEXT } from '../systems/roomLoot.js';
import { createClaimLedger } from '../systems/loot/claimLedger.js';
import { mintSharedStamp } from '../net/wire.js';
import { actThroughHome } from '../systems/realmActs.js';
import { coinMarked } from '../systems/coinOrigin.js';
import { TOLD } from '../systems/gainGate.js';
import { isQuestPiece } from '../systems/loot/serverBodies.js';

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
 * pieces and why claims were refused. `entity` is the player, `selfId` its relay id, `say` its line of text.
 * @param {{ send: (frame: object) => boolean, lane: () => any, entity: any, selfId?: () => string|null, say?: (line: string) => void, now?: () => number }} io
 */
export function createGsBodies({ send, lane, entity, selfId = () => null, say = () => {}, now = () => performance.now() }) {
  /** Each body the server's list is shown on, or waits for, by its container's name. @type {Map<string, any>} */
  const bodies = new Map();
  /** The room's last word of each body, for one whose foe has not fallen here yet. @type {Map<string, any>} */
  const words = new Map();
  const stamp = mintSharedStamp();
  let claimN = 0;
  // the claimer's ledger: a take is lifted out of the hands, given on the grant, said again until it is answered
  const ledger = createClaimLedger({ entity, say, newId: () => roomClaimId(selfId() ?? 'self', stamp, ++claimN) });

  /** This player's own bonus for the body, kept once it is here: its pieces, and the count left of each place. */
  function ownBonus(body) {
    const row = body.bonus ? null : lane()?.bonus.get(body.canon);
    if (row?.g !== body.word.g) return body.bonus;
    const pieces = row.pieces.map((/** @type {any} */ piece) => markPersonal({ ...piece }));
    body.bonus = { h: row.h, pieces, left: new Map(pieces.map((/** @type {any} */ piece, /** @type {number} */ bp) => [bp, pieceCount(piece)])) };
    return body.bonus;
  }

  /**
   * The body's list as the server's word has it now: the room's places not gone, at the counts left, what reached
   * the foe alive, then this player's bonus, each less this player's claims in flight. Written in place, so every
   * holder of the list reads it, and never under an open window: a take composed away would be lost.
   */
  function compose(body) {
    if (!body.filled || body.open) return;
    const w = body.word;
    const pending = ledger.pending(body.canon);
    const stored = Array.isArray(w.s) ? w.s : [];
    const state = { taken: new Set(Array.isArray(w.x) ? w.x : []), counts: new Map(Array.isArray(w.c) ? w.c : []), stored, ids: stored.map((_, i) => w.si?.[i] ?? `s:${i}`) };
    const { list, seen } = composeRoomView(body.base.items, body.base.full, state, [], pending);
    const own = ownBonus(body);
    own?.pieces.forEach((/** @type {any} */ piece, /** @type {number} */ bp) => {
      const left = (own.left.get(bp) ?? 0) - (pending.stored.get(`b${bp}`) ?? 0);
      if (left <= 0) return;
      if (Number.isInteger(piece.stackCount)) piece.stackCount = left;
      list.push(piece);
      seen.set(piece, { bp, n: pieceCount(piece) });
    });
    // the server grants this coin and the home tells it as a change: the page claims it of nobody
    if (actThroughHome()) coinMarked(list, TOLD);
    // what the body's quest put on it is no part of the server's list, and stays
    const quests = body.list.filter(isQuestPiece);
    body.list.length = 0;
    body.list.push(...list, ...quests);
    body.seen = seen;
    body.dirty = false;
    const f = body.f;
    if (f.entity.items !== body.list) f.entity.items = body.list;
    // a body pressed while it was empty was shut; a piece the server laid back on it opens it again
    if (list.length && f.corpseDisabled && !f.corpseDestroyed) f.corpseDisabled = false;
  }

  /** The server's list shown on the body, once its word and its list are both here. Answers whether it was. */
  function fill(body) {
    const word = words.get(body.canon);
    const base = lane()?.bases.get(body.canon);
    if (body.filled || !word || !base || base.g !== word.g) return false;
    body.word = word;
    body.base = base;
    body.filled = true;
    if (body.shut) body.f.corpseDisabled = false;
    body.shut = false;
    compose(body);
    return true;
  }

  /** A piece the player laid on the body is no piece of the server's: it goes back to the pack it came from. */
  function handBack(piece) {
    if (isGoldPieces(piece)) addGoldPieces(entity, pieceCount(piece), 'told');
    else addItem((entity.items ??= []), piece);
  }

  /** The claim's frame: the container's terms as the server minted them, and the one claim. */
  function frameOf(body, id, place, n) {
    const { g, lv, n: fighters = 1, tm } = body.word;
    const claim = { id, n, tm, ...('bp' in place ? { bp: place.bp, ...(body.bonus?.h ? { bh: body.bonus.h } : {}) } : place) };
    return { t: 'claim', w: { k: body.canon, g, lv, ...(fighters > 1 ? { n: fighters } : {}), tm, h: body.base.h, ...('bp' in place ? { bq: [claim] } : { q: [claim] }) } };
  }

  /**
   * What the player did to the body's list since it was last written, read by which pieces it holds. A piece gone,
   * or fallen in count, is a take, claimed of the server: it leaves the player's hands until the verdict. A frame
   * that did not go is said again under the same id.
   */
  function settle(body) {
    const { takes, grows, puts } = listMovesSince(body.seen, body.list, isQuestPiece);
    for (const g of grows) {
      g.obj.stackCount -= g.by;
      g.info.n -= g.by;
      handBack({ ...g.obj, stackCount: g.by });
    }
    for (const obj of puts) {
      body.list.splice(body.list.indexOf(obj), 1);
      handBack(obj);
    }
    for (const { obj, info, k } of takes) {
      const place = info.bp !== undefined ? { bp: info.bp } : info.p !== undefined ? { p: info.p } : { sp: info.sp };
      const c = ledger.take(body.canon, 'bp' in place ? { sp: `b${place.bp}` } : place, obj, k, { body, place }, now());
      c.meta.frame = frameOf(body, c.id, place, k);
      send(c.meta.frame);
    }
    if (takes.length) body.dirty = true;
  }

  /** The body read and written again: the player's takes first, then the list, and neither under an open window. */
  function read(body) {
    if (!body.filled || body.open || bodies.get(body.canon) !== body) return;
    settle(body);
    if (body.dirty) compose(body);
  }

  /**
   * A claim's verdict. What was granted goes to the player's hands under the server's id, and a bonus place it came
   * from is spent by that much. A take refused for where the player stands is said as that. What was not granted
   * shows on the body again while the room's word still has it.
   */
  function verdict(id, g) {
    const c = ledger.get(id);
    if (!c || c.done) return;
    const at = lane();
    const { body, place } = c.meta;
    const granted = Math.max(0, Math.min(c.n, Math.trunc(Number(g)) || 0));
    const gold = isGoldPieces(c.item);
    const own = 'bp' in place ? body.bonus : null;
    if (granted > 0) {
      const uid = at?.uids.get(id) ?? null;
      if (uid) at.uids.delete(id);
      // a stack's own record stays on the body for the count left, so the id goes on what is given, never on it
      if (uid && !gold && c.item && typeof c.item === 'object') {
        if (Number.isInteger(c.item.stackCount)) c.item = { ...c.item, uid };
        else if (Object.isExtensible(c.item)) c.item.uid = uid;
      }
      // a realm character's granted coin comes as its home's own change, never twice
      if (gold && actThroughHome()) c.give = 0;
      const left = (own?.left.get(place.bp) ?? 0) - granted;
      if (own && left > 0) own.left.set(place.bp, left);
      else own?.left.delete(place.bp);
    } else if (at?.whys.get(id) === 'bonus') own?.left.delete(place.bp);
    const why = granted > 0 ? null : (at?.refusedText?.(id) ?? null);
    if (why) say(why);
    ledger.resolve(id, granted, { withdrawn: !!why });
    body.dirty = true;
  }

  /** The server holds no container for a claim's body: every take in flight on the body is settled as not
   *  granted, never said again, and the body is let go. */
  function unborn(id) {
    const c = ledger.get(id);
    if (!c || c.done) return;
    const { body } = c.meta;
    for (const open of ledger.open(body.canon)) if (open.meta.body === body) verdict(open.id, 0);
    if (bodies.get(body.canon) === body) release(body);
  }

  /** A body let go: the server's list is no longer its to show, and no list of the page's takes its place. It
   *  holds nothing from here and is asked for no more, which `_gsBody` false says. */
  function release(body) {
    const f = body.f;
    if (f.entity) f.entity.items = (f.entity.items ?? []).filter(isQuestPiece);
    if (body.shut) f.corpseDisabled = false;
    if (f._gsBody === body.canon) f._gsBody = false;
    bodies.delete(body.canon);
  }

  /**
   * A body set aside as its room is left. The server carries a seat's bodies to the room it stands in next
   * (game-server/src/ledCarry.js), so the body is not let go for good: it keeps its quest's pieces, shows nothing
   * of the server's, is shut where it holds nothing, and is marked to be asked for again (`_gsCarry`). A room that
   * has no body for it leaves it so: it may lie in a room the player comes back to.
   */
  function park(body) {
    const f = body.f;
    const kept = (f.entity?.items ?? []).filter(isQuestPiece);
    if (f.entity) f.entity.items = kept;
    f._gsBody = null;
    f._gsCarry = true;
    f._gsShut = !kept.length;
    f.corpseDisabled = f._gsShut;
    bodies.delete(body.canon);
  }

  /** What a pool's doors ask of a body the server's list is on (scenes/bodyLootHost.js, scenes/cityGuards.js). */
  const doorOf = (body) => ({
    /** The window over the body tells when it opens and closes: its takes are read as it closes. */
    window: (openWindow) => {
      if (typeof openWindow !== 'function') return openWindow;
      const opened = () => void (body.open = true);
      const closed = () => {
        body.open = false;
        body.dirty = true;
        read(body);
      };
      return (hooks) => openWindow({ ...hooks, opened, closed });
    },
    /** A take made with no window (the quick door's row, a lone quiver): read at once. */
    after: () => read(body),
    /** How many pieces the body holds for this player now. */
    count: () => (body.filled ? body.list.length : 0),
  });

  return {
    /**
     * A held foe lies dead here, this page's own or its puppet of another's. What the page rolled for its body is
     * gone for good, and the body takes the server's list as soon as it is here. Until then it is shut, however
     * long that is. Answers whether the body is the server's.
     */
    fell(f) {
      if (f?._gs == null || !f.entity || f._gsBody === false || !lane()) return false;
      const canon = `enc:${f._gs}`;
      if (bodies.has(canon)) return bodies.get(canon).f === f;
      // a body no one may search is left alone; one this keeper shut as it set it aside is its own to open
      if (f.corpseDisabled && !f._gsShut) return false;
      f._gsCarry = f._gsShut = false;
      f.entity._gsAway = false;
      const list = (f.entity.items ?? []).filter(isQuestPiece);
      // a body that holds its quest's pieces is open for them at once; any other is shut until the list comes
      const body = { f, canon, at: now(), word: null, base: null, bonus: null, list, seen: new Map(), filled: false, shut: !list.length, open: false, dirty: false, door: null };
      body.door = doorOf(body);
      f.entity.items = body.list;
      if (body.shut) f.corpseDisabled = true;
      f._gsBody = canon;
      bodies.set(canon, body);
      fill(body);
      return true;
    },
    /**
     * The room the player stands in has no body for `f`, set aside as its own room was left: the server keeps it
     * in the room it fell in, for a mate who fought there. It is a target again, holds nothing here, and says where
     * it is to be searched from when it is pressed (scenes/corpseMarker.js).
     */
    away(f) {
      if (!f?.entity || !f._gsCarry) return false;
      f.entity._gsAway = true;
      if (f._gsShut) f.corpseDisabled = false;
      return true;
    },
    /** The doors of `f`'s body while the server's list is on it or waited for, or null: the body is the page's. */
    of(f) {
      const body = f?._gsBody ? bodies.get(f._gsBody) : null;
      return body?.f === f ? body.door : null;
    },
    /** One `loot` frame as the wire read it (gsWire.js readGsLoot): the words of bodies are kept, each verdict on a
     *  claim of this page's is settled, a claim the server has no body for is settled too, and each body the frame
     *  moved is read and written again. */
    loot(read0) {
      for (const w of read0?.l ?? []) {
        if (!isBodyKey(w?.k)) continue;
        words.delete(w.k);
        words.set(w.k, w);
        while (words.size > BODY_WORDS_KEPT) words.delete(words.keys().next().value);
        const body = bodies.get(w.k);
        if (body?.filled && w.g === body.word.g) {
          body.word = w;
          body.dirty = true;
        }
        for (const y of Array.isArray(w.y) ? w.y : []) if (Array.isArray(y)) verdict(y[0], y[1]);
      }
      for (const [id, why] of read0?.n ?? []) if (why === 'unborn') unborn(id);
      for (const body of bodies.values()) {
        if (!body.filled) fill(body);
        else if (!body.bonus && lane()?.bonus.get(body.canon)?.g === body.word.g) body.dirty = true;
        read(body);
      }
    },
    /** The server's record says `f` stands: the death was this page's alone, so the server has no body for it,
     *  and the body holds nothing. */
    lives(f, nowMs = now()) {
      const body = f?._gsBody ? bodies.get(f._gsBody) : null;
      if (body?.f === f && !body.filled && nowMs - body.at >= BODY_LIVES_AFTER_MS) release(body);
    },
    /** Whether the server's list is on `f`'s body, or still waited for: its page keeps the foe held while so. */
    holds: (f) => !!f?._gsBody && bodies.get(f._gsBody)?.f === f,
    /**
     * Each report. A claim with no verdict in time shows on its body again, and is said again under the same id,
     * which the server answers from its ledger. Each body is read for the player's takes.
     */
    pump(nowMs = now()) {
      const { lapsed, resay } = ledger.due(nowMs);
      for (const c of lapsed) c.meta.body.dirty = true;
      // a take that came back unanswered is said, as a dungeon's is: it looked like a body refilling itself
      if (lapsed.length) say(ROOM_LAPSED_TEXT());
      for (const c of resay) send(c.meta.frame);
      for (const body of [...bodies.values()]) read(body);
    },
    /** `f` left its pool: its body is tracked no more. */
    forget(f) {
      const body = f?._gsBody ? bodies.get(f._gsBody) : null;
      if (body?.f === f) release(body);
    },
    /**
     * The socket closed or left the room. No claim in flight is answered there, so nothing comes to the pack
     * without its verdict, and no list is that room's any more: every body is set aside (`park`) for the room the
     * player stands in next, where the server may lay its list on it again.
     */
    stop() {
      for (const body of bodies.values()) if (body.filled && !body.open) settle(body);
      ledger.clear();
      for (const body of [...bodies.values()]) park(body);
      words.clear();
    },
    /** How many claims wait for their verdict. */
    get pending() {
      return ledger.open().length;
    },
  };
}
