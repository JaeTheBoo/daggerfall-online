// @ts-check
// What the game server rolled that lays a piece, or a mark on one, in the save the character's home holds
// (src/net/realm/servedPieceLaw.js): a soul the trapper's Soul Trap took as its foe fell goes in the first empty gem,
// Azura's Star first, as the page's kill door fills it (soulTraps.js fillEmptyTrap). The gem is laid on the save at
// once and told as a numbered change, so a page that missed the frame is told it again; a checkpoint the page took
// before it heard the change carries it too (servedPiecesCaught), so the empty gem it sent is no soul spent. The page
// fills no gem of its own for such a foe. A Create Item's piece is minted here, under an id of the home's, for the row
// the page picked, and told as a change that adds it (`m`). A gem or a piece the page makes itself is put back.
import { fillEmptyTrap } from '../../src/systems/soulTraps.js';
import { createTempItem } from '../../src/systems/createItem.js';
import { mintItemId } from '../../src/systems/item/itemIds.js';
import { servedPiecesAdded } from '../../src/net/realm/servedPieceLaw.js';
import { itemIsIdentified } from '../../src/systems/item/itemKnown.js';
import { lawfulItem } from '../../src/systems/item/itemLaw.js';
import { DWARVEN_DRAGON_ID } from '../../src/characters/dwarvenDragonId.js';
import { placePieces } from '../../src/net/realm/pieceBook.js';
import { HOME_FLUSH_SOON_MS } from '../../src/net/realm/charHome.js';
import { craftBooked } from './homeCrafts.js';

/** The mark a change of these pieces carries, so a checkpoint from before it is read with it laid. */
export const SERVED_MARK = 'sp';

const saveOf = (/** @type {unknown} */ text) => {
  try {
    const v = typeof text === 'string' ? JSON.parse(text) : null;
    return v && typeof v === 'object' && !Array.isArray(v) ? v : null;
  } catch {
    return null;
  }
};

/**
 * Soul events `evs` laid on save `save` (parsed, in place): each soul taken in the first empty gem of the pack. Answers
 * the gems filled, as the save now holds them, and the word each event comes to (SOUL_TRAP_TEXT's keys).
 * @param {any} save @param {any[]} evs
 */
export function soulsLaid(save, evs) {
  /** @type {any[]} */
  const b = [];
  /** @type {string[]} */
  const words = [];
  const items = Array.isArray(save?.items) ? save.items : [];
  for (const ev of evs) {
    // a clockwork has no soul to take, and its trap says nothing (mysticism.js attemptSoulTrap)
    if (ev?.k !== 'soul' || ev.t === DWARVEN_DRAGON_ID) continue;
    if (ev.ok !== 1) {
      words.push('trapFail');
      continue;
    }
    // a gem with no id cannot be told to the page by its id: it is not filled, as an unlawful soul is not
    const gem = fillEmptyTrap(items.filter((it) => typeof it?.uid === 'string'), ev.t);
    const lawful = !!gem && lawfulItem(gem);
    if (gem && !lawful) gem.trappedSoulType = null;
    if (lawful) b.push(JSON.parse(JSON.stringify(gem)));
    words.push(lawful ? 'trapSuccess' : 'trapNoneEmpty');
  }
  return { b, words };
}

/**
 * Conjured pieces for the `conj` events of `evs`, put in save `save`'s pack (parsed, in place), each minted as the
 * page's picker mints it (createItem.js createTempItem) at the save's classic minute `minutes`, under a new id.
 * Answers the pieces, as the save now holds them.
 * @param {any} save @param {any[]} evs @param {number} minutes
 */
export function conjuredLaid(save, evs, minutes) {
  /** @type {any[]} */
  const m = [];
  for (const ev of evs) {
    if (ev?.k !== 'conj') continue;
    const it = createTempItem(ev.x, { gender: save.gender === 'female' ? 'female' : 'male', nowMinutes: minutes, rounds: ev.r });
    if (!it || !lawfulItem(it)) continue;
    it.uid = mintItemId();
    (Array.isArray(save.items) ? save.items : (save.items = [])).push(it);
    m.push(JSON.parse(JSON.stringify(it)));
  }
  return m;
}

/**
 * The `idfy` events of `evs` laid on save `save` (parsed, in place): each piece of the pack its roll took is known now,
 * as the trade window's spell pass makes it (tradeModes.js identifySpellPass). Answers the pieces it changed, and each
 * pass's tally: one already known counts, as DFU counts it.
 * @param {any} save @param {any[]} evs
 */
export function identifiedLaid(save, evs) {
  /** @type {any[]} */
  const b = [];
  /** @type {{ s: number, n: number }[]} */
  const tallies = [];
  const items = Array.isArray(save?.items) ? save.items : [];
  for (const ev of evs) {
    if (ev?.k !== 'idfy') continue;
    let s = 0;
    for (const uid of ev.u) {
      const it = items.find((x) => x?.uid === uid);
      if (!it) continue;
      if (itemIsIdentified(it)) s++;
      else if (ev.y.includes(uid)) {
        it.isIdentified = true;
        if (!b.some((x) => x.uid === uid)) b.push(JSON.parse(JSON.stringify(it)));
        s++;
      }
    }
    tallies.push({ s, n: ev.u.length });
  }
  return { b, tallies };
}

/**
 * The served-piece events a batch brought for character `h` of home `home`, laid where the home holds the rules
 * (`mode` not `off`; there the page fills its own gem by the server's roll on the foe's record). The gems filled and
 * the pieces conjured are one numbered change, and each event's word goes to the page to say.
 * @param {any} home @param {any} h @param {any[]} evs @param {string} mode
 */
export async function servedPiecesLaid(home, h, evs, mode) {
  const o = h?.owned;
  if (mode === 'off' || !evs.length || !o || h.dead) return;
  const save = saveOf(h.save);
  if (!save) return;
  const { b, words } = soulsLaid(save, evs);
  const known = identifiedLaid(save, evs);
  b.push(...known.b.filter((it) => !b.some((x) => x.uid === it.uid)));
  const sky = home._fieldsOf(h).classicMinutes;
  const m = conjuredLaid(save, evs, Number.isFinite(sky) ? Math.floor(sky) : 0);
  if (b.length || m.length) {
    // any older word for the gem goes: the save's copy, with its soul, is the one the next checkpoint is held to
    home._pieceBookSet(h, craftBooked(home._pieceBook(h), { b }, home.arrived));
    h.save = JSON.stringify(save);
    const due = Date.now() + HOME_FLUSH_SOON_MS;
    h.due = h.dirty && h.due != null ? Math.min(h.due, due) : due;
    h.dirty = true;
    const told = home._change(o, { ...(b.length ? { b: b.slice(0, 32) } : {}), ...(m.length ? { m: m.slice(0, 32) } : {}), [SERVED_MARK]: 1 });
    if (b.length) console.log(`made: ${h.id} ${mode} soul or knowledge laid in ${b.map((it) => it.uid).join(' ')}`);
    if (m.length) console.log(`made: ${h.id} ${mode} conjured ${m.map((it) => it.uid).join(' ')}`);
    await home._keepLight();
    home._tell({ t: 'own', ...told });
  }
  for (const a of words) home._tell({ t: 'served', w: 'soul', a });
  for (const it of m) home._tell({ t: 'served', w: 'conj', u: it.uid });
  for (const { s, n } of known.tallies) home._tell({ t: 'served', w: 'idfy', s, n });
}

/**
 * A checkpoint `paged` the page took before it applied the changes `after`: the served pieces among them laid on it,
 * as the page will lay them, so the gem it sent empty is not read as the soul spent.
 * @param {any} paged @param {any[]} after
 */
export function servedPiecesCaught(paged, after) {
  for (const c of after) if (c?.[SERVED_MARK] === 1) placePieces(paged, c);
  for (const c of after) if (c?.[SERVED_MARK] === 1) servedPiecesAdded(paged, c);
}
