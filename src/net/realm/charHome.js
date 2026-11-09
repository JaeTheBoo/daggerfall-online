// @ts-check
// A realm character's home on the relay (server/src/characterHome.js), as the home and the page read it: its socket's
// path and frames, its clocks, and which changes it sends to the vault soon. The page holds one socket to its
// character's home while it plays. The home keeps the character in memory, keeps each change in its own storage, and
// commits to the vault (src/net/realm/vaultWire.js) in groups.
import { REALM_CHARACTER_RE } from '../identityToken.js';
import { liquidWealthOf } from './realmGoldLaw.js';
import { possessedItemLists } from '../../systems/item/possessedItems.js';
import { ledgerKeyOf } from '../../systems/item/itemIds.js';

/** The relay's path to a character's home: `/char/<realm id>`. */
export const CHAR_HOME_PREFIX = '/char/';
/** The realm id a path names, or null. @param {string} pathname */
export const charHomeIdOf = (pathname) => {
  const id = pathname.startsWith(CHAR_HOME_PREFIX) ? pathname.slice(CHAR_HOME_PREFIX.length) : '';
  return REALM_CHARACTER_RE.test(id) ? id : null;
};

/** A change to gold, items or the level goes to the vault within this long. */
export const HOME_FLUSH_SOON_MS = 2_000;
/** Any other change goes within this long. */
export const HOME_FLUSH_LATER_MS = 180_000;
/** After its socket closes, the home keeps the character this long for a reconnect, then commits and lets it go. */
export const HOME_LINGER_MS = 30_000;
/** A lease lent for an act and not given back is taken back this long after the home lent it. */
export const HOME_LEND_MS = 60_000;
/** A commit that found the vault away is tried again after this long, doubling to HOME_RETRY_MAX_MS. */
export const HOME_RETRY_MS = 2_000;
export const HOME_RETRY_MAX_MS = 60_000;
/** A vault line gathers commits this long, then sends them as one request. */
export const LINE_TICK_MS = 1_000;
/** How many vault lines a relay runs. A character's line is fixed by its id. */
export const VAULT_LINES = 16;
/** The most characters of a save one frame carries: a longer save goes in parts. */
export const HOME_PART_CHARS = 256 * 1024;
/**
 * The longest frame a socket carries: a part and its head. A save is JSON text, so a character of a part is at most two
 * in its frame (a quote, a backslash), but a part's cut may split a pair of surrogates, and a lone one is six.
 */
export const HOME_FRAME_MAX = 2 * HOME_PART_CHARS + 4096;
/** How long a checkout waits for another home of the player to commit and let its character go, before it takes its own. */
export const HOME_LETGO_MS = 10_000;
/** The field a checkpoint's save carries last: `<page mark>.<count>`, the page that sent it and which of its saves.
 *  The home hands the save back as it holds it, so a later hello reads whose save the home holds. */
export const HOME_STAMP_FIELD = 'realmCk';

/** The relay's door for the game server's read of a seat's record: the save the character's home holds. */
export const GS_REC_PATH = '/v1/gs/rec';
/** The most bytes a read's body may be: the player's token and the revision the game server holds. */
export const GS_REC_MAX_BYTES = 16 * 1024;
/** A save's revision as the home names it: the first 16 bytes of its SHA-256, in hex. */
export const GS_REC_REV_RE = /^[a-f0-9]{32}$/;

/** The vault line that commits character `id`. @param {string} id */
export const lineOf = (id) => parseInt(id.slice(1, 9), 16) % VAULT_LINES;

/** The socket's close codes. */
/** The home's law: each part of the gold's move to the server raises it, and a page whose hello names an older one
 *  is closed with `reload`, since it reads gold its own way. */
export const HOME_LAW_V = 1;
export const HOME_CLOSE = Object.freeze({
  /** a hello the home cannot take: no token, a bad one, another character's */
  refused: 4400,
  /** a newer socket took the character */
  replaced: 4409,
  /** the home lost the character: a newer checkout, a death, a ban */
  lost: 4410,
});

/**
 * The frames a save rides in: `{ ...head, i, of, d }`, `d` a part of `text` (one part for a short save).
 * @param {Record<string, unknown>} head @param {string} text
 */
export function framesOf(head, text) {
  const of = Math.max(1, Math.ceil(text.length / HOME_PART_CHARS));
  return Array.from({ length: of }, (_, i) => ({
    ...head,
    i,
    of,
    d: text.slice(i * HOME_PART_CHARS, (i + 1) * HOME_PART_CHARS),
  }));
}

/**
 * A save's parts as they come, put back together. `take(frame)` answers the whole text once its last part is in, and
 * null before. After a null, `why` says whether the stream was refused: 'parts' for a part out of order or of another
 * count, 'too-large' past `max` characters, null while it waits for more. A refused stream starts again at part 0.
 * @param {number} max
 */
export function partsReader(max) {
  /** @type {string[]} */
  let parts = [];
  let size = 0;
  let count = 0;
  const reader = {
    /** @type {null | 'parts' | 'too-large'} */
    why: null,
    /** @param {{ i?: unknown, of?: unknown, d?: unknown }} f @returns {string | null} */
    take(f) {
      const refuse = (/** @type {'parts' | 'too-large'} */ why) => {
        parts = [];
        size = 0;
        reader.why = why;
        return null;
      };
      reader.why = null;
      const { i, of, d } = f;
      if (!Number.isSafeInteger(i) || !Number.isSafeInteger(of) || typeof d !== 'string') return refuse('parts');
      const n = /** @type {number} */ (i);
      const all = /** @type {number} */ (of);
      if (n === 0) {
        parts = [];
        size = 0;
        count = all;
      }
      if (n !== parts.length || all < 1 || n >= all || all !== count) return refuse('parts');
      size += d.length;
      if (size > max) return refuse('too-large');
      parts.push(d);
      if (parts.length < all) return null;
      const text = parts.join('');
      parts = [];
      size = 0;
      return text;
    },
  };
  return reader;
}

/** FNV-1a over a string, as 8 hex digits. @param {string} s */
const fnv = (s) => {
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 0x01000193);
  return (h >>> 0).toString(16).padStart(8, '0');
};

/**
 * What a save holds of value: its level, its gold and every piece it possesses with its count. Two saves with one
 * print differ in nothing the vault must hear of soon. A piece's wear is left out, so a fight does not make every
 * checkpoint urgent.
 * @param {any} save
 */
export function urgentPrintOf(save) {
  if (!save || typeof save !== 'object') return '';
  const pieces = [];
  for (const list of possessedItemLists(save))
    for (const it of list) pieces.push(`${ledgerKeyOf(it) ?? it?.templateIndex ?? '?'}x${it?.stackCount ?? 1}`);
  pieces.sort();
  return `${save.level ?? 0}|${liquidWealthOf(save)}|${pieces.length}|${fnv(pieces.join(','))}`;
}
