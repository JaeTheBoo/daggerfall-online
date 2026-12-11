// @ts-check
// The patch notes after the intro. The game reads the patch notes file beside its own page once a visit
// (systems/patchNotesFormat.js) and shows the updates up to its own (buildTag.js UPDATE). The newest update a player
// has read is kept on the prefs shelf, so the Patch Notes page opens by itself once for each new update. A player new
// to this device starts with none to read: the notes so far are older than their first game. A player who played here
// before this page kept a record reads the newest update's notes once.
import { UPDATE } from '../buildTag.js';
import { getPref, setPref, prefsWereStored } from './uiPrefs.js';
import {
  PATCH_NOTES_FILE,
  PATCH_NOTES_MAX_BYTES,
  isUpdateNumber,
  readPatchNotes,
  updateOrder,
} from './patchNotesFormat.js';

/** @typedef {import('./patchNotesFormat.js').PatchNotesUpdate} PatchNotesUpdate */
/** @typedef {{ updates: PatchNotesUpdate[], failed: boolean }} PatchNotesRead what the page found, and whether it failed */
/** @typedef {{ opens: boolean, fresh: string[], readNow: string | null }} PatchNotesVisit */

/** The prefs shelf's key for the newest update read. */
export const PATCH_NOTES_SEEN_PREF = 'patchNotesSeen';

/** How long the game waits for the file before it shows none. */
export const PATCH_NOTES_WAIT_MS = 10000;

/**
 * The patch notes beside the page at `pageUrl`. A page with no file (a development build) has none, and nothing
 * failed; no answer, or a file too large to be the feed's, has none, and the read failed.
 * @param {typeof fetch} [fetchFile]
 * @param {string} [pageUrl]
 * @returns {Promise<PatchNotesRead>}
 */
export async function fetchPatchNotes(fetchFile = globalThis.fetch, pageUrl = globalThis.location?.href) {
  try {
    const url = new URL(PATCH_NOTES_FILE, pageUrl).href;
    const answer = await fetchFile(url, { cache: 'no-cache', signal: AbortSignal.timeout(PATCH_NOTES_WAIT_MS) });
    if (!answer.ok) return { updates: [], failed: answer.status !== 404 };
    const text = await answer.text();
    if (text.length > PATCH_NOTES_MAX_BYTES) return { updates: [], failed: true };
    return { updates: readPatchNotes(JSON.parse(text)), failed: false };
  } catch {
    return { updates: [], failed: true };
  }
}

/** This visit's read of the file, asked for once. @type {Promise<PatchNotesRead> | null} */
let reading = null;
/** The same read once the file has answered. @type {PatchNotesRead | null} */
let readAnswered = null;

/**
 * The patch notes beside this page, read once a visit: every caller gets the same answer.
 * @param {typeof fetch} [fetchFile]
 * @param {string} [pageUrl]
 * @returns {Promise<PatchNotesRead>}
 */
export function readPatchNotesOnce(fetchFile, pageUrl) {
  reading ??= fetchPatchNotes(fetchFile, pageUrl).then((read) => (readAnswered = read));
  return reading;
}

/**
 * This visit's read of the file if the file has answered, or null: a window drawn again fills at once with it.
 * @returns {PatchNotesRead | null}
 */
export const patchNotesReadSoFar = () => readAnswered;

/**
 * The updates this game may show: those up to its own update, or all of them in a development build.
 * @param {PatchNotesUpdate[]} updates newest first
 * @param {string | null} [own] this game's update number
 * @returns {PatchNotesUpdate[]}
 */
export function notesUpTo(updates, own = UPDATE) {
  if (!isUpdateNumber(own)) return updates;
  return updates.filter((entry) => updateOrder(entry.update, own) <= 0);
}

/**
 * What a visit does with the notes: whether the page opens by itself, which updates are new to the player, and an
 * update to record as read now, without showing anything.
 * @param {PatchNotesUpdate[]} updates newest first
 * @param {{ own: string | null, seen: string | null, returning: boolean }} player this game's update, the newest the
 *   player read, and whether they played on this device before
 * @returns {PatchNotesVisit}
 */
export function patchNotesVisitOf(updates, { own, seen, returning }) {
  if (!isUpdateNumber(own)) return { opens: false, fresh: [], readNow: null };
  const shown = notesUpTo(updates, own);
  if (!isUpdateNumber(seen)) {
    if (!returning) return { opens: false, fresh: [], readNow: own };
    const newest = shown.slice(0, 1).map((entry) => entry.update);
    return { opens: newest.length > 0, fresh: newest, readNow: null };
  }
  const fresh = shown.filter((entry) => updateOrder(entry.update, seen) > 0).map((entry) => entry.update);
  return { opens: fresh.length > 0, fresh, readNow: null };
}

/** The newest update the player read, as the shelf keeps it. @returns {string | null} */
const seenUpdate = () => {
  const seen = getPref(PATCH_NOTES_SEEN_PREF);
  return isUpdateNumber(seen) ? seen : null;
};

/** This page's visit, decided once, at the front door. @type {PatchNotesVisit | null} */
let visit = null;

/**
 * Decides this visit once, from the notes read: whether the Patch Notes page opens by itself. A player new to this
 * device has this update recorded as read.
 * @param {PatchNotesUpdate[]} updates
 * @returns {boolean}
 */
export function patchNotesVisitOpens(updates) {
  if (!visit) {
    visit = patchNotesVisitOf(updates, { own: UPDATE, seen: seenUpdate(), returning: prefsWereStored() });
    if (visit.readNow) setPref(PATCH_NOTES_SEEN_PREF, visit.readNow);
  }
  return visit.opens;
}

/**
 * Whether an update's notes are new to the player on this visit.
 * @param {string} update
 * @returns {boolean}
 */
export const isFreshUpdate = (update) => visit?.fresh.includes(update) ?? false;

/**
 * Records the notes the player was shown as read: the newest of them, unless the shelf holds a newer one.
 * @param {PatchNotesUpdate[]} shown newest first
 */
export function markPatchNotesRead(shown) {
  const newest = shown[0]?.update;
  if (!isUpdateNumber(newest)) return;
  const seen = seenUpdate();
  if (seen === null || updateOrder(newest, seen) > 0) setPref(PATCH_NOTES_SEEN_PREF, newest);
}

/** Forgets this visit's read and decision, for the tests. */
export function _resetPatchNotesForTests() {
  reading = null;
  readAnswered = null;
  visit = null;
}
