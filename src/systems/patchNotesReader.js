// @ts-check
// The patch notes after the intro. The game reads the patch notes file beside its own page once a visit
// (systems/patchNotesFormat.js) and shows the updates up to its own (buildTag.js UPDATE). The newest update a player
// has read is kept on the device, so the Patch Notes page opens by itself once for each new update. A player new to
// this device starts with none to read: the notes so far are older than their first game. A player who played here
// before this page kept a record reads the newest update's notes once.
import { UPDATE } from '../buildTag.js';
import { appStorage } from './appStorage.js';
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

/** The device's storage key for the newest update whose notes the player read. */
export const PATCH_NOTES_SEEN_KEY = 'dagger.patchNotesSeen';

/**
 * The prefs shelf's storage key (systems/uiPrefs.js STORAGE_KEY): a shelf stored before the game ran marks a player who
 * played on this device before. Named here rather than kept on the shelf: uiPrefs.js travels in the relay's bundle,
 * and a change to it is a new relay.
 */
export const PREFS_SHELF_KEY = 'dagger.ui.v1';

/**
 * One value from the device's storage; null where there is none, or no storage, or the storage refuses.
 * @param {string} key
 * @returns {string | null}
 */
function storedValue(key) {
  try {
    return appStorage()?.getItem(key) ?? null;
  } catch {
    return null;
  }
}

/** Whether the prefs shelf is stored on the device now. */
const shelfStoredNow = () => storedValue(PREFS_SHELF_KEY) !== null;

/** Whether the prefs shelf was stored when this module loaded. The menu loads it at boot (main.js), before the front
 *  door can write the shelf. */
let shelfStoredAtLoad = shelfStoredNow();

/** Whether the player played on this device before this page: the prefs shelf was there before it ran. */
export const playedOnThisDevice = () => shelfStoredAtLoad;

/** The newest update read as this visit knows it: undefined until the device's storage is read. @type {string | null | undefined} */
let seenMark;

/**
 * Records `update` as the newest read, for this visit and on the device.
 * @param {string} update
 */
function recordSeen(update) {
  seenMark = update;
  try {
    appStorage()?.setItem(PATCH_NOTES_SEEN_KEY, update);
  } catch {
    // storage refused: this visit still knows, so the page does not open again before a reload
  }
}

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

/** The newest update the player read, as the device keeps it. @returns {string | null} */
const seenUpdate = () => {
  if (seenMark === undefined) seenMark = storedValue(PATCH_NOTES_SEEN_KEY);
  const seen = seenMark;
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
    visit = patchNotesVisitOf(updates, { own: UPDATE, seen: seenUpdate(), returning: playedOnThisDevice() });
    if (visit.readNow) recordSeen(visit.readNow);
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
  if (seen === null || updateOrder(newest, seen) > 0) recordSeen(newest);
}

/** Forgets this visit's read, decision and seen mark, and reads the device again as a page load does, for the tests. */
export function _resetPatchNotesForTests() {
  reading = null;
  readAnswered = null;
  visit = null;
  seenMark = undefined;
  shelfStoredAtLoad = shelfStoredNow();
}
