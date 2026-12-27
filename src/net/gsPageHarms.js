// @ts-check
// The harm a page lands on its player that no game server counted: a foe's spell or its round the page landed, the
// blow of a foe the page runs, a foe's thorns or the bleed its blow left, or a harm no foe dealt, by its cause (a fall,
// a trap). The vitals host hears each at the damage door and names it in its next report (scenes/gsVitalsHost.js), so
// the server's balance log holds all that hurts a player, not only the blows it rolls (game-server/src/balanceLog.js
// notePageHarms). It is the page's word: the server logs it and checks nothing by it.
import { HARM_CAUSES } from '../systems/harmCause.js';

/** What harmed the player, as a report names it (append only: the kind is on the wire). */
export const GS_PAGE_HARM = Object.freeze({ spell: 0, round: 1, blow: 2, other: 3, thorns: 4, bleed: 5 });
/** The most harms one report names: harms with the same foe and the same way are summed into one. */
export const GS_PAGE_HARMS_MAX = 16;
/** A number to the hundredth. */
const hundredths = (/** @type {number} */ value) => Math.round(value * 100) / 100;

/**
 * @typedef {{ k: number, n: number, t?: number, l?: number, d?: number, sp?: number, el?: number, i?: number, xs?: 1, c?: number }} GsPageHarm
 * A harm as a report names it: its kind `k` (GS_PAGE_HARM) and the health it took `n`, to the hundredth. For a foe's
 * harm, the foe's type `t`, level `l` and damage scale `d`, a spell's index `sp`, its element `el`, and the server's
 * id of the foe (`i`, with `xs` for one held outside the room's own list) when the page knows it. For a harm no foe
 * dealt, the code of its cause `c` (systems/harmCause.js), when the page knows it.
 */
/** The fields that make two harms the same harm: all but the health they took. */
const harmKey = (/** @type {GsPageHarm} */ harm) => `${harm.k},${harm.t},${harm.l},${harm.d},${harm.sp},${harm.el},${harm.i},${harm.xs},${harm.c}`;

/**
 * @typedef {{ kind: 'spell' | 'round' | 'blow' | 'thorns' | 'bleed', foe: any, spell?: any, element?: number | null, id?: { i: number, xs?: 1 } | null }} FoeHarmSource
 * The foe whose harm landed, how it landed, and the server's id of that foe when the page knows it.
 */
/** @typedef {FoeHarmSource | { cause: import('../systems/harmCause.js').HarmCause }} PageHarmSource a foe's harm, or a cause no foe dealt */

/** The report's entry for a harm of `amount` health, or null when it took none; a null `source` is a harm nothing names.
 * @param {PageHarmSource | null} source @param {number} amount @returns {GsPageHarm | null} */
export function pageHarmOf(source, amount) {
  const n = Number.isFinite(amount) ? hundredths(amount) : 0;
  if (!(n > 0)) return null;
  if (!source || !('foe' in source) || !source.foe || !Object.hasOwn(GS_PAGE_HARM, source.kind)) {
    const code = source && 'cause' in source ? HARM_CAUSES[source.cause]?.code : null;
    return code == null ? { k: GS_PAGE_HARM.other, n } : { k: GS_PAGE_HARM.other, n, c: code };
  }
  const { foe, kind, spell, element: roundElement, id } = source;
  /** @type {GsPageHarm} */
  const harm = { k: GS_PAGE_HARM[kind], n };
  if (Number.isInteger(foe.mobileType) && foe.mobileType >= 0) harm.t = foe.mobileType;
  if (Number.isInteger(foe.level) && foe.level >= 1) harm.l = foe.level;
  const scale = Number.isFinite(foe.damageScale) ? hundredths(foe.damageScale) : 0;
  if (scale > 0) harm.d = scale;
  if (kind === 'spell' && Number.isInteger(spell?.index) && spell.index >= 0) harm.sp = spell.index;
  const element = kind === 'spell' ? spell?.element : roundElement;
  if (element != null && Number.isInteger(element) && element >= 0) harm.el = element;
  if (id && Number.isSafeInteger(id.i) && id.i >= 0) {
    harm.i = id.i;
    if (id.xs === 1) harm.xs = 1;
  }
  return harm;
}

/**
 * Adds `harm` to the report's list: onto the same harm's health when the list has it, else as a new entry while
 * there is room. A harm with no room is left out, so a report never grows past `most`.
 * @param {GsPageHarm[]} list
 * @param {GsPageHarm | null} harm
 * @param {number} [most]
 * @returns {boolean} whether the harm is in the list
 */
export function addPageHarm(list, harm, most = GS_PAGE_HARMS_MAX) {
  if (!harm) return false;
  const key = harmKey(harm);
  const same = list.find((entry) => harmKey(entry) === key);
  if (same) {
    same.n = hundredths(same.n + harm.n);
    return true;
  }
  if (list.length >= most) return false;
  list.push({ ...harm });
  return true;
}
