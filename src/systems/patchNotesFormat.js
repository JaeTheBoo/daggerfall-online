// @ts-check
// The patch notes file's shape, the one table of it: scripts/patchNotesFeed.mjs writes it when a page is built for
// players, and the game reads it beside its own page (systems/patchNotesReader.js). The game reads only its own format and
// passes over any part that is not this shape, so it never draws what it cannot read. Every word is plain text.

/** The file's name, beside the game's page. */
export const PATCH_NOTES_FILE = 'patch-notes.json';

/** The file's format. A change of shape takes the next number. */
export const PATCH_NOTES_FORMAT = 1;

/** The largest file the feed writes and the game reads. */
export const PATCH_NOTES_MAX_BYTES = 512 * 1024;

/** How deep lists nest: an item deeper than this is dropped. */
export const LIST_DEPTH_MAX = 4;

/** An update number, as scripts/updateNumber.mjs gives one. */
const UPDATE_NUMBER_RE = /^\d+\.\d+\.\d+$/;

/** A day, as the feed writes one. */
const DAY_RE = /^\d{4}-\d{2}-\d{2}$/;

/** @typedef {{ text: string, strong?: true }} TextRun a piece of a line, strong where the note put it in bold */
/** @typedef {{ runs: TextRun[], list: NoteList | null }} ListItem an item, and the list nested under it */
/** @typedef {{ ordered: boolean, items: ListItem[] }} NoteList a list, numbered or bulleted */
/** @typedef {{ kind: 'heading' | 'paragraph', runs: TextRun[] } | ({ kind: 'list' } & NoteList)} NoteBlock */
/** @typedef {{ title: string, blocks: NoteBlock[] }} PatchNote one pull request's notes under one title */
/** @typedef {{ update: string, date: string, notes: PatchNote[] }} PatchNotesUpdate one update's notes */

/** Whether a value is an update number. @param {unknown} value @returns {value is string} */
export const isUpdateNumber = (value) => typeof value === 'string' && UPDATE_NUMBER_RE.test(value);

/**
 * Which of two update numbers is newer: below 0 when `a` is older than `b`, above 0 when it is newer, 0 when they are
 * the same.
 * @param {string} a
 * @param {string} b
 * @returns {number}
 */
export function updateOrder(a, b) {
  const left = a.split('.').map(Number);
  const right = b.split('.').map(Number);
  for (let part = 0; part < 3; part++) if (left[part] !== right[part]) return left[part] - right[part];
  return 0;
}

/** @param {unknown} value @returns {TextRun[]} */
function runsOf(value) {
  if (!Array.isArray(value)) return [];
  return value
    .filter((run) => typeof run?.text === 'string' && run.text !== '')
    .map((run) => (run.strong === true ? { text: run.text, strong: /** @type {true} */ (true) } : { text: run.text }));
}

/** @param {unknown} value @param {number} depth @returns {NoteList | null} */
function listOf(value, depth) {
  const list = /** @type {any} */ (value);
  if (depth > LIST_DEPTH_MAX || !Array.isArray(list?.items)) return null;
  const items = list.items
    .map((item) => ({ runs: runsOf(item?.runs), list: listOf(item?.list, depth + 1) }))
    .filter((item) => item.runs.length > 0 || item.list !== null);
  return items.length > 0 ? { ordered: list.ordered === true, items } : null;
}

/** @param {unknown} value @returns {NoteBlock | null} */
function blockOf(value) {
  const block = /** @type {any} */ (value);
  if (block?.kind === 'heading' || block?.kind === 'paragraph') {
    const runs = runsOf(block.runs);
    return runs.length > 0 ? { kind: block.kind, runs } : null;
  }
  if (block?.kind === 'list') {
    const list = listOf(block, 1);
    return list ? { kind: 'list', ...list } : null;
  }
  return null;
}

/** @param {unknown} value @returns {PatchNote | null} */
function noteOf(value) {
  const note = /** @type {any} */ (value);
  const blocks = Array.isArray(note?.blocks) ? note.blocks.map(blockOf).filter((block) => block !== null) : [];
  if (blocks.length === 0) return null;
  return { title: typeof note.title === 'string' ? note.title : '', blocks };
}

/**
 * The updates a patch notes file holds, newest first, one entry for each update number. A file of another format
 * holds none, and an update or a note that is not the format's shape is passed over.
 * @param {unknown} json the file, parsed
 * @returns {PatchNotesUpdate[]}
 */
export function readPatchNotes(json) {
  const file = /** @type {any} */ (json);
  if (file?.format !== PATCH_NOTES_FORMAT || !Array.isArray(file.updates)) return [];
  /** @type {Map<string, PatchNotesUpdate>} */
  const byNumber = new Map();
  for (const entry of file.updates) {
    if (!isUpdateNumber(entry?.update) || byNumber.has(entry.update) || !Array.isArray(entry.notes)) continue;
    const notes = entry.notes.map(noteOf).filter((note) => note !== null);
    if (notes.length === 0) continue;
    byNumber.set(entry.update, { update: entry.update, date: DAY_RE.test(entry.date) ? entry.date : '', notes });
  }
  return [...byNumber.values()].sort((a, b) => updateOrder(b.update, a.update));
}
