// @ts-check
// The Patch Notes page: each update's notes up to this game's own, newest first, the ones new to the player marked
// New (systems/patchNotesReader.js). The front door opens it by itself once for each new update; the door's plaque and the
// pause window's System page open it again. Every word is drawn as text, never as markup.
//
// It draws at once and fills when the file answers. The menu repaints at once and the file answers later, so the page
// stands with a line saying it is reading, and fills its own nodes. A repaint builds a new page, and the old one's
// answer, finding its root gone, draws nothing.
import { t } from '../systems/textManager.js';
import { UPDATE } from '../buildTag.js';
import { isFreshUpdate, markPatchNotesRead, notesUpTo, readPatchNotesOnce } from '../systems/patchNotesReader.js';

/** @typedef {import('../systems/patchNotesFormat.js').PatchNotesUpdate} PatchNotesUpdate */
/** @typedef {import('../systems/patchNotesFormat.js').NoteBlock} NoteBlock */
/** @typedef {import('../systems/patchNotesFormat.js').NoteList} NoteList */
/** @typedef {import('../systems/patchNotesFormat.js').TextRun} TextRun */

/** The page's style element's id. */
export const PATCH_NOTES_STYLE_ID = 'daggerfall-online-patch-notes-style';
const PATCH_NOTES_CSS = `
.patchnotes .card.patchnote h4 { font-size: 16px; margin: 18px 0 8px; color: #e5d5ab; }
.patchnotes .card.patchnote h5 { font-size: 14px; margin: 14px 0 6px; color: #d8cfae; }
.patchnotes .card.patchnote p { margin: 0 0 10px; line-height: 1.5; }
.patchnotes .card.patchnote ul, .patchnotes .card.patchnote ol { margin: 0 0 10px; padding-left: 22px; line-height: 1.5; }
.patchnotes .card.patchnote li { margin: 0 0 4px; }
.patchnotes .patchnote-new { margin-left: 10px; padding: 1px 8px; border: 1px solid #c9a94a; color: #f3e19a;
  font-size: 11px; letter-spacing: 0.12em; text-transform: uppercase; }
`;

function injectPatchNotesStyle() {
  if (typeof document === 'undefined' || document.getElementById(PATCH_NOTES_STYLE_ID)) return;
  const style = document.createElement('style');
  style.id = PATCH_NOTES_STYLE_ID;
  style.textContent = PATCH_NOTES_CSS;
  (document.head ?? document.body).append(style);
}

/**
 * A new element with a class and text.
 * @param {string} tag @param {string | null} [className] @param {string | null} [text]
 * @returns {HTMLElement}
 */
function el(tag, className = null, text = null) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== null) node.textContent = text;
  return node;
}

/** @param {HTMLElement} parent @param {TextRun[]} runs */
function appendRuns(parent, runs) {
  for (const run of runs) parent.append(el(run.strong ? 'strong' : 'span', null, run.text));
}

/** @param {NoteList} list @returns {HTMLElement} */
function listElement(list) {
  const element = el(list.ordered ? 'ol' : 'ul');
  for (const item of list.items) {
    const entry = el('li');
    appendRuns(entry, item.runs);
    if (item.list) entry.append(listElement(item.list));
    element.append(entry);
  }
  return element;
}

/** @param {NoteBlock} block @returns {HTMLElement} */
function blockElement(block) {
  if (block.kind === 'list') return listElement(block);
  const element = el(block.kind === 'heading' ? 'h5' : 'p');
  appendRuns(element, block.runs);
  return element;
}

/**
 * A day as the player's language writes it, or '' for none.
 * @param {string} day YYYY-MM-DD
 * @returns {string}
 */
export function dayWords(day) {
  if (!day) return '';
  const date = new Date(`${day}T12:00:00Z`);
  if (Number.isNaN(date.getTime())) return '';
  return date.toLocaleDateString([], { year: 'numeric', month: 'long', day: 'numeric', timeZone: 'UTC' });
}

/** @param {PatchNotesUpdate} entry @returns {HTMLElement} */
function updateCard(entry) {
  const card = el('article', 'card patchnote');
  card.append(el('h3', null, t('patchNotes.update', 'Update {update}', { update: entry.update })));
  const meta = el('p', 'meta', dayWords(entry.date));
  if (isFreshUpdate(entry.update)) meta.append(el('span', 'patchnote-new', t('patchNotes.new', 'New')));
  card.append(meta);
  for (const note of entry.notes) {
    if (note.title) card.append(el('h4', null, note.title));
    for (const block of note.blocks) card.append(blockElement(block));
  }
  return card;
}

/**
 * Fills the page with what the file held, and records what it showed as read.
 * @param {HTMLElement} root @param {HTMLElement} reading the line it replaces
 * @param {import('../systems/patchNotesReader.js').PatchNotesRead} read
 */
function fill(root, reading, read) {
  reading.remove();
  const shown = notesUpTo(read.updates, UPDATE);
  if (shown.length === 0) {
    const empty = el('div', 'card');
    empty.append(el('p', 'meta', read.failed
      ? t('patchNotes.failed', 'The patch notes did not load. Open this page again later.')
      : t('patchNotes.none', 'There are no patch notes for this update.')));
    root.append(empty);
    return;
  }
  for (const entry of shown) root.append(updateCard(entry));
  markPatchNotesRead(shown);
}

/**
 * Draws the Patch Notes page into a pane's body: a line at once, the notes when the file answers.
 * @param {HTMLElement} body
 */
export function drawPatchNotesPane(body) {
  injectPatchNotesStyle();
  const root = el('div', 'patchnotes');
  const reading = el('p', 'meta', t('patchNotes.reading', 'Reading the patch notes.'));
  root.append(reading);
  body.append(root);
  void readPatchNotesOnce().then((read) => {
    if (root.isConnected !== false) fill(root, reading, read);
  });
}
