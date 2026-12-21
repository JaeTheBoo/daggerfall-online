// @ts-check
// The harm a page lands on its player that no game server counted: a foe's spell or its round the page landed, the
// blow of a foe the page runs, a foe's thorns, a fall or a trap. The vitals host hears each at the damage door and
// names it in its next report (scenes/gsVitalsHost.js), so the server's balance log holds every foe's damage, not only
// the blows it rolls (game-server/src/balanceLog.js notePageHarms). It is the page's word: the server logs it and
// checks nothing by it.

/** What harmed the player, as a report names it (append only: the kind is on the wire). */
export const GS_PAGE_HARM = Object.freeze({ spell: 0, round: 1, blow: 2, other: 3, thorns: 4 });
/** The most harms one report names: harms with the same foe and the same way are summed into one. */
export const GS_PAGE_HARMS_MAX = 16;
/** A number to the hundredth. */
const hundredths = (/** @type {number} */ value) => Math.round(value * 100) / 100;

/**
 * @typedef {{ k: number, n: number, t?: number, l?: number, d?: number, sp?: number, el?: number, i?: number, xs?: 1 }} GsPageHarm
 * A harm as a report names it: its kind `k` (GS_PAGE_HARM) and the health it took `n`, to the hundredth. For a foe's
 * harm, the foe's type `t`, level `l` and damage scale `d`, a spell's index `sp`, its element `el`, and the server's
 * id of the foe (`i`, with `xs` for one held outside the room's own list) when the page knows it.
 */
/** The fields that make two harms the same harm: all but the health they took. */
const harmKey = (/** @type {GsPageHarm} */ harm) => `${harm.k},${harm.t},${harm.l},${harm.d},${harm.sp},${harm.el},${harm.i},${harm.xs}`;

/**
 * @typedef {{ kind: 'spell' | 'round' | 'blow' | 'thorns', foe: any, spell?: any, element?: number | null, id?: { i: number, xs?: 1 } | null }} PageHarmCause
 * The foe whose harm landed, how it landed, and the server's id of that foe when the page knows it.
 */
/**
 * The report's entry for a hurt that took `took` health, or null when it took none; a null `cause` is a fall or a trap.
 * @param {PageHarmCause | null} cause @param {number} took @returns {GsPageHarm | null}
 */
export function pageHarmOf(cause, took) {
  const n = Number.isFinite(took) ? hundredths(took) : 0;
  if (!(n > 0)) return null;
  const foe = cause?.foe;
  if (!foe || !Object.hasOwn(GS_PAGE_HARM, cause.kind)) return { k: GS_PAGE_HARM.other, n };
  /** @type {GsPageHarm} */
  const harm = { k: GS_PAGE_HARM[cause.kind], n };
  if (Number.isInteger(foe.mobileType) && foe.mobileType >= 0) harm.t = foe.mobileType;
  if (Number.isInteger(foe.level) && foe.level >= 1) harm.l = foe.level;
  const scale = Number.isFinite(foe.damageScale) ? hundredths(foe.damageScale) : 0;
  if (scale > 0) harm.d = scale;
  if (cause.kind === 'spell' && Number.isInteger(cause.spell?.index) && cause.spell.index >= 0) harm.sp = cause.spell.index;
  const element = cause.kind === 'spell' ? cause.spell?.element : cause.element;
  if (Number.isInteger(element) && element >= 0) harm.el = element;
  if (Number.isSafeInteger(cause.id?.i) && cause.id.i >= 0) {
    harm.i = cause.id.i;
    if (cause.id.xs === 1) harm.xs = 1;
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
