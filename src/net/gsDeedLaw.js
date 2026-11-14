// @ts-check
// The `deed` frame: an act a page tells the game server of where the server stands no other side of it (a townsperson,
// a conversation, a court, a building's front door), so the server rolls what the game rolls and counts the skill
// (game-server/src/seatDeeds.js). Pure: the page writes it, the server reads it, and both read one copy.
//   pp  a pocket picked: `m` the mark the page names, or `i` (with `xs` a rest's encounter) a foe the server holds;
//       `q` the page's number for the answer, which carries the server's roll
//   tk  a question in a tone: `m` the person, `c` the conversation's number, `o` the tone (0 polite, 2 blunt)
//   pl  a Not Guilty plea: `c` the court's number, `o` 0 debate (Etiquette) or 2 lie (Streetwise)
//   dr  a front door's lock opened: `m` the door, `sn` the picks that snapped on it

export const DEED_KINDS = Object.freeze(['pp', 'tk', 'pl', 'dr']);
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

/**
 * A `deed` frame as the server takes it, or null for anything malformed.
 * @param {any} frame
 * @returns {{ k: string, q: number, m?: string, i?: number, xs?: boolean, c?: number, o?: number, sn?: number } | null}
 */
export function readGsDeed(frame) {
  if (!frame || typeof frame !== 'object' || !DEED_KINDS.includes(frame.k)) return null;
  const q = frame.q === undefined ? 0 : frame.q;
  if (!count(q)) return null;
  const mark = frame.m === undefined ? undefined : typeof frame.m === 'string' && MARK.test(frame.m) ? frame.m : null;
  if (mark === null) return null;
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

/** A mark a page names in a frame: `s` held to the frame's law, or null when nothing of it is lawful. @param {unknown} s */
export function deedMarkOf(s) {
  const m = String(s ?? '').replace(/[^\w:.,|-]/g, '_').slice(0, DEED_MARK_MAX);
  return m ? m : null;
}
