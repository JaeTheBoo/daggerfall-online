// @ts-check
// The `deed` frame: an act a page tells the game server of where the server has no other side of it (a person, a
// conversation, a court, a front door), so it rolls what the game rolls and counts the skill (seatDeeds.js).
//   pp  a pocket: `m` the page's mark for a person, or `i` a held foe (`xs` a rest's); `q` its answer's number
//   tk  a question in a tone: `m` the person, `c` the conversation's number, `o` the tone (0 polite, 2 blunt)
//   pl  a Not Guilty plea: `c` the court's number, `o` 0 debate (Etiquette) or 2 lie (Streetwise)
//   dr  a front door's lock opened: `m` the door, `sn` the picks that snapped on it (`bs`, below, the door bashed)
//   tg  a held foe met the player first (only its page sees it detect): `i` the foe (`xs` a rest's), `q` its answer

import { readGsBash } from './gsBashLaw.js';

import { CREATE_ITEM_ROWS } from '../systems/createItemRows.js';

export const DEED_KINDS = Object.freeze(['pp', 'tk', 'pl', 'dr', 'tg']);
/** A Create Item's piece picked: `x` its row (createItemRows.js), one for each cast the server saw land (seatDeeds.js). */
export const DEED_CONJURE = 'ci';
/** An Identify's pass: `u` the ids of the pieces staged, once each, one pass for each cast the server saw land. */
export const DEED_IDENTIFY = 'id';
/** The most pieces one pass names (servedPieceLaw.js IDENTIFY_PIECES_MOST). */
export const DEED_IDENTIFY_MOST = 256;
const UID = /^[0-9a-f]{16}$/;
/** The tones a question or a plea counts a skill in: 0 polite or debate (Etiquette), 2 blunt or lie (Streetwise). */
export const DEED_TONES = Object.freeze([0, 2]);
/** The longest mark a page may name: a person's, a door's. */
export const DEED_MARK_MAX = 96;
/** The most picks a front door's snaps may name (gsWire.js GS_PICK_SNAPS_MAX). */
export const DEED_SNAPS_MAX = 255;
/** How long a page waits for the server's roll of a pocket before it gives up and shows nothing. */
export const DEED_ANSWER_MS = 4000;

const MARK = /^[\w:.,|-]{1,96}$/;
const count = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
/** Piece ids, 1 to DEED_IDENTIFY_MOST of them, each once. @param {unknown} u */
const uidsOk = (u) => Array.isArray(u) && u.length >= 1 && u.length <= DEED_IDENTIFY_MOST && new Set(u).size === u.length && u.every((x) => typeof x === 'string' && UID.test(x));

/**
 * A `deed` frame as the server takes it, or null for anything malformed.
 * @param {any} frame
 * @returns {{ k: string, q: number, m?: string, i?: number, xs?: boolean, c?: number, o?: number, sn?: number, x?: number, u?: string[] } | null}
 */
export function readGsDeed(frame) {
  if (frame?.k === DEED_CONJURE) return count(frame.x) && frame.x < CREATE_ITEM_ROWS.length ? { k: DEED_CONJURE, q: 0, x: frame.x } : null;
  if (frame?.k === DEED_IDENTIFY) return uidsOk(frame.u) ? { k: DEED_IDENTIFY, q: 0, u: [...frame.u] } : null;
  if (frame?.k === 'bs') return readGsBash(frame);
  if (!frame || typeof frame !== 'object' || !DEED_KINDS.includes(frame.k)) return null;
  const q = frame.q === undefined ? 0 : frame.q;
  if (!count(q)) return null;
  const mark = frame.m === undefined ? undefined : typeof frame.m === 'string' && MARK.test(frame.m) ? frame.m : null;
  if (mark === null) return null;
  if (frame.k === 'tg') {
    if (!count(frame.i) || !(frame.xs === undefined || frame.xs === 1)) return null;
    return { k: 'tg', q, i: frame.i, xs: frame.xs === 1 };
  }
  if (frame.k === 'pp') {
    if (frame.i !== undefined) {
      if (!count(frame.i) || (frame.xs !== undefined && frame.xs !== 1)) return null;
      return { k: 'pp', q, i: frame.i, xs: frame.xs === 1 };
    }
    return mark ? { k: 'pp', q, m: mark } : null;
  }
  if (frame.k === 'dr') {
    const sn = frame.sn === undefined ? 0 : frame.sn;
    return mark && count(sn) && sn <= DEED_SNAPS_MAX ? { k: 'dr', q, m: mark, sn } : null;
  }
  if (!count(frame.c) || !DEED_TONES.includes(frame.o)) return null;
  if (frame.k === 'pl') return { k: 'pl', q, c: frame.c, o: frame.o };
  return mark ? { k: 'tk', q, m: mark, c: frame.c, o: frame.o } : null;
}

/**
 * The server's answer to a pocket picked, as the page takes it: `ok` 1 the hand went in unseen, `g` the gold it
 * pinched (0 for nothing of value), `no` 1 for no attempt at all (a pocket tried before, a foe out of reach), or null
 * for anything malformed. @param {any} frame
 * @returns {{ q: number, ok: boolean, g: number, no: boolean } | null}
 */
export function readGsDeedAnswer(frame) {
  if (!frame || frame.t !== 'deed' || frame.k !== 'pp' || !count(frame.q)) return null;
  if (frame.ok !== 0 && frame.ok !== 1) return null;
  if (frame.no !== undefined && frame.no !== 1) return null;
  const g = frame.g === undefined ? 0 : frame.g;
  return count(g) && g <= 6 ? { q: frame.q, ok: frame.ok === 1, g, no: frame.no === 1 } : null;
}

/** The skill slots a tongue's answer may name (skills.js SKILL_COUNT, pinned by test). */
export const DEED_SKILL_SLOTS = 35;

/**
 * The server's answer to a held foe's meeting (`tg`), as the page takes it: `ok` 1 the foe was talked down, `s` the
 * language skill it was rolled in, `no` 1 for no roll at all (a foe met before, one with no tongue, out of sight), or
 * null for anything malformed. @param {any} frame
 * @returns {{ q: number, ok: boolean, s: number, no: boolean } | null}
 */
export function readGsTongueAnswer(frame) {
  if (!frame || frame.t !== 'deed' || frame.k !== 'tg' || !count(frame.q)) return null;
  if ((frame.ok !== 0 && frame.ok !== 1) || (frame.no !== undefined && frame.no !== 1)) return null;
  if (frame.no === 1) return { q: frame.q, ok: false, s: -1, no: true };
  return count(frame.s) && frame.s < DEED_SKILL_SLOTS ? { q: frame.q, ok: frame.ok === 1, s: frame.s, no: false } : null;
}

/** A mark a page names in a frame: `s` held to the frame's law, or null when nothing of it is lawful. @param {unknown} s */
export function deedMarkOf(s) {
  const m = String(s ?? '').replace(/[^\w:.,|-]/g, '_').slice(0, DEED_MARK_MAX);
  return m ? m : null;
}
