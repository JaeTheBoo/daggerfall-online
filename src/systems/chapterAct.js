// @ts-check
// A hall's price factor online, checked on the server. A chapter's band, its Season's doctrine and its patron move a
// hall's training and spells (npcChapterLaw.js chapterHallFactor). The page prices by the chapter sheet it read, and a
// priced act carries that factor as `f`. The judge holds the sheet the game server reads from the account service
// (game-server/src/chapterPull.js), and an act's `f` must be the factor of the hall its seat stands in, by that sheet.
// The page's own run carries no seat: its `f` is the one its window showed, so its prediction is unchanged.
import { t } from './textManager.js';
import { chapterHallFactor, chapterHallShut, chapterSeasonOf, chapterPatronOf, isRollFaction } from '../net/npcChapterLaw.js';
import { regionOk } from '../net/nodeLaw.js';
import { GUILDS } from './guild/guilds.js';
import { DIVINES } from './guild/guildFactions.js';
import { actPlaceOf } from './actPlace.js';

/** The code a judge's thread answers while it has held no sheet: the page asks again (actKinds.js ACT_ASK_AGAIN). */
export const SHEET_WAIT = 'sheet';
/** The code for a seat no reader can place: the page says the player must be there. */
const SEAT_UNPLACED = 'seat';

const movedText = () => t('realm.act.chapterPrice', 'The prices here have changed. Open the window again.');
const shutText = () => t('realm.act.hallShut', "The hall is shut this Season, by the watch's order.");

/**
 * A chapter's row as it crosses to a judge's thread: `[faction, region, strength, doctrine, patron, shut]`, what a
 * hall's factor reads.
 * @typedef {[number, number, number, string | null, string | null, boolean]} ChapterRow
 * @typedef {{ rev: number, closed: boolean, dev: boolean, rows: ChapterRow[] }} ChapterWire
 */

/**
 * The service's answer to the game server's read as a judge's thread takes it, at revision `rev`, or null for an
 * answer that is no sheet. A row is kept as the page's sheet keeps it (chapterSheet.js): a whole faction and region
 * and a Strength that is a number. The Chapters shut make a sheet that prices every hall as DFU's.
 * @param {any} answer @param {number} rev @returns {ChapterWire | null}
 */
export function chapterSheetWire(answer, rev) {
  if (!Number.isSafeInteger(rev)) return null;
  if (answer?.error === 'chapters-closed') return { rev, closed: true, dev: false, rows: [] };
  if (!Array.isArray(answer?.chapters)) return null;
  /** @type {ChapterRow[]} */
  const rows = [];
  for (const c of answer.chapters) {
    if (!(Number.isSafeInteger(c?.f) && Number.isSafeInteger(c?.region) && Number.isFinite(c?.strength))) continue;
    const s = chapterSeasonOf(c);
    rows.push([c.f, c.region, c.strength, s.doctrine, chapterPatronOf(c.patron)?.id ?? null, s.shut]);
  }
  return { rev, closed: false, dev: answer.dev === true, rows };
}

/** A row as a chapter: what chapterHallFactor and chapterHallShut read, as the page's sheet hands them. @param {ChapterRow} r */
const chapterOfRow = (r) => ({ strength: r[2], doctrine: r[3], patron: r[4] ? { id: r[4] } : null, shut: r[5] });
const rowOk = (/** @type {unknown} */ r) =>
  Array.isArray(r) &&
  r.length === 6 &&
  Number.isSafeInteger(r[0]) &&
  Number.isSafeInteger(r[1]) &&
  Number.isFinite(r[2]) &&
  (r[3] === null || typeof r[3] === 'string') &&
  (r[4] === null || typeof r[4] === 'string') &&
  typeof r[5] === 'boolean';

/** @type {{ rev: number, closed: boolean, dev: boolean, of: Map<string, ReturnType<typeof chapterOfRow>> } | null} */
let held = null;

/**
 * The judge's door: the sheet the main thread posted (chapterSheetWire's), held until the next. A post that is no
 * sheet leaves the last one standing, so an outage keeps the last revision; null forgets it. Answers whether it held.
 * @param {unknown} wire
 */
export function setChapterSheet(wire) {
  if (wire === null) {
    held = null;
    return false;
  }
  const w = /** @type {any} */ (wire);
  if (!w || !Number.isSafeInteger(w.rev) || typeof w.closed !== 'boolean' || !Array.isArray(w.rows) || !w.rows.every(rowOk))
    return false;
  held = { rev: w.rev, closed: w.closed, dev: w.dev === true, of: new Map(w.rows.map((r) => [`${r[0]}|${r[1]}`, chapterOfRow(r)])) };
  return true;
}

/** The sheet this thread holds, as a line says it: its revision, and how many chapters. */
export const heldChapterSheet = () => (held ? { rev: held.rev, closed: held.closed, dev: held.dev, chapters: held.of.size } : null);

/** A hall's key as the training act names it (skillActs.js hallKey) as its chapter's faction: a temple's divine's id, a
 *  guild's own id, or null. @param {unknown} g */
export function hallFactionOfKey(g) {
  if (typeof g !== 'string') return null;
  if (Object.hasOwn(DIVINES, g)) return DIVINES[/** @type {keyof typeof DIVINES} */ (g)];
  return Object.hasOwn(GUILDS, g) ? GUILDS[/** @type {keyof typeof GUILDS} */ (g)].factionId : null;
}

/**
 * The factors an honest page names for `service` at a hall of `chapter` by `sheet`. `guild` is the player's guild as
 * the home said it; left out, the home said nothing, and a patron's member's price is taken where the chapter has one.
 * While the Chapters are a developer's alone, DFU's price is taken too: a page outside them reads no sheet.
 * @param {NonNullable<typeof held>} sheet @param {any} chapter @param {string} service @param {string | null | undefined} guild
 */
function factorsOf(sheet, chapter, service, guild) {
  const out = [chapterHallFactor(chapter, service, guild ?? null)];
  if (guild === undefined && chapter?.patron) out.push(chapterHallFactor(chapter, service, chapter.patron.id));
  if (sheet.dev) out.push(1);
  return out;
}

/**
 * Why act `a`'s factor `a.f` is not the one its hall charges for `service` ('training', or 'spells' for a spell bought
 * or made), or null when it is. With no seat (the page's own run) its `f` stands. On the judge: `seat` for a seat no
 * reader places, SHEET_WAIT while this thread has held no sheet, a shut hall's words, or words for a price that moved.
 * `hall` is the chapter's faction, the hall's guild's own id (hallFactionOfKey); left out, the seat's building's. The
 * caller ties it to the building. `guild` is the player's guild as the home said it (see factorsOf).
 * @param {any} a @param {string} service @param {{ hall?: number | null, guild?: string | null }} [o]
 * @returns {string | null}
 */
export function chapterFactorRefusal(a, service, { hall, guild } = {}) {
  const place = actPlaceOf(a);
  if (place === null) return null;
  if (!place || !regionOk(place.regionIndex)) return SEAT_UNPLACED;
  if (!held) return SHEET_WAIT;
  const faction = hall === undefined ? (place.building?.factionId ?? null) : hall;
  const chapter = !held.closed && isRollFaction(faction) ? (held.of.get(`${faction}|${place.regionIndex}`) ?? null) : null;
  if (chapterHallShut(chapter)) return shutText();
  return factorsOf(held, chapter, service, guild).includes(a?.f) ? null : movedText();
}
