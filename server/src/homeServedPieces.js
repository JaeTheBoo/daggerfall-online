// @ts-check
// What the game server rolled that lays a piece, or a mark on one, in the save the character's home holds
// (src/net/realm/servedPieceLaw.js): a soul the trapper's Soul Trap took as its foe fell goes in the first empty gem,
// Azura's Star first, as the page's kill door fills it (mysticism.js fillEmptyTrap). The gem is laid on the save at
// once and told as a numbered change, so a page that missed the frame is told it again; a checkpoint the page took
// before it heard the change carries it too (servedPiecesCaught), so the empty gem it sent is no soul spent. The page
// fills no gem of its own for such a foe, and one it fills is a change of power the piece book puts back.
import { fillEmptyTrap } from '../../src/systems/mysticism.js';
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
 * The served-piece events a batch brought for character `h` of home `home`, laid where the home holds the rules
 * (`mode` not `off`; there the page fills its own gem by the server's roll on the foe's record). The gems filled are
 * one numbered change, and each event's word goes to the page to say.
 * @param {any} home @param {any} h @param {any[]} evs @param {string} mode
 */
export async function servedPiecesLaid(home, h, evs, mode) {
  const o = h?.owned;
  if (mode === 'off' || !evs.length || !o || h.dead) return;
  const save = saveOf(h.save);
  if (!save) return;
  const { b, words } = soulsLaid(save, evs);
  if (b.length) {
    // any older word for the gem goes: the save's copy, with its soul, is the one the next checkpoint is held to
    home._pieceBookSet(h, craftBooked(home._pieceBook(h), { b }, home.arrived));
    h.save = JSON.stringify(save);
    const due = Date.now() + HOME_FLUSH_SOON_MS;
    h.due = h.dirty && h.due != null ? Math.min(h.due, due) : due;
    h.dirty = true;
    const told = home._change(o, { b: b.slice(0, 32), [SERVED_MARK]: 1 });
    console.log(`made: ${h.id} ${mode} soul laid in ${b.map((it) => it.uid).join(' ')}`);
    await home._keepLight();
    home._tell({ t: 'own', ...told });
  }
  for (const a of words) home._tell({ t: 'served', w: 'soul', a });
}

/**
 * A checkpoint `paged` the page took before it applied the changes `after`: the served pieces among them laid on it,
 * as the page will lay them, so the gem it sent empty is not read as the soul spent.
 * @param {any} paged @param {any[]} after
 */
export function servedPiecesCaught(paged, after) {
  for (const c of after) if (c?.[SERVED_MARK] === 1) placePieces(paged, c);
}
