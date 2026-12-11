// @ts-check
// The Patch Notes window: each update's notes up to this game's own, newest first, the ones new to the player marked
// New (systems/patchNotesReader.js). The front door opens it by itself once for each new update, and the door's plaque
// opens it again. Every word is drawn as text, never as markup.
//
// The menu draws its face again on each change. Once the file has answered, the window fills at once, so the repaint
// finds the list as long as before and puts its scroll back. Before that, the list shows a line saying it is reading,
// and an old window's late answer, finding its root gone, draws nothing.
import { t } from '../systems/textManager.js';
import { UPDATE } from '../buildTag.js';
import {
  isFreshUpdate,
  markPatchNotesRead,
  notesUpTo,
  patchNotesReadSoFar,
  readPatchNotesOnce,
} from '../systems/patchNotesReader.js';

/** @typedef {import('../systems/patchNotesFormat.js').PatchNotesUpdate} PatchNotesUpdate */
/** @typedef {import('../systems/patchNotesFormat.js').NoteBlock} NoteBlock */
/** @typedef {import('../systems/patchNotesFormat.js').NoteList} NoteList */
/** @typedef {import('../systems/patchNotesFormat.js').TextRun} TextRun */

/** The window's style element's id. */
export const PATCH_NOTES_STYLE_ID = 'daggerfall-online-patch-notes-style';
/** The id of the window's title, which names the dialog. */
const PATCH_NOTES_TITLE_ID = 'patch-notes-title';
const PATCH_NOTES_CSS = `
.px-patchwin .pn-head { display: flex; align-items: center; justify-content: space-between; gap: 12px; flex: 0 0 auto; }
.px-patchwin .pn-title { margin: 0; font-size: 22px; letter-spacing: 0.18em; text-transform: uppercase; color: #efe8d6; }
.px-patchwin .pn-list { flex: 1 1 auto; min-height: 0; margin-top: 16px; overflow-y: auto; overscroll-behavior: contain; }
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
 * Fills the list with what the file held, and records what it showed as read.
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
 * Draws the notes into the window's list: at once when this visit has read the file, else a line saying it is
 * reading and the notes when the file answers.
 * @param {HTMLElement} list
 */
function drawNotes(list) {
  const root = el('div', 'patchnotes');
  const reading = el('p', 'meta', t('patchNotes.reading', 'Reading the patch notes.'));
  root.append(reading);
  list.append(root);
  const answered = patchNotesReadSoFar();
  if (answered) {
    fill(root, reading, answered);
    return;
  }
  void readPatchNotesOnce().then((read) => {
    if (root.isConnected !== false) fill(root, reading, read);
  });
}

/**
 * The Patch Notes window on a stage that dims what is under it: a dialog with its title, a Close button and the
 * notes. When it opens, the focus goes to Close, unless a repaint put the focus back inside it already.
 * @param {{ onClose: () => void }} options onClose runs when the player presses Close
 * @returns {HTMLElement} the stage, to stand over the front door
 */
export function patchNotesWindow({ onClose }) {
  injectPatchNotesStyle();
  const stage = el('div', 'px-patchstage');
  const win = el('div', 'px-win px-patchwin');
  win.setAttribute('role', 'dialog');
  win.setAttribute('aria-modal', 'true');
  win.setAttribute('aria-labelledby', PATCH_NOTES_TITLE_ID);
  for (const corner of ['tl', 'tr', 'bl', 'br']) win.append(el('span', `px-gem px-corner px-${corner}`));
  const body = el('div', 'px-body');
  const head = el('div', 'pn-head');
  const title = el('h3', 'pn-title', t('patchNotes.title', 'Patch Notes'));
  title.id = PATCH_NOTES_TITLE_ID;
  const close = el('button', 'act pn-close', t('patchNotes.close', 'Close'));
  close.setAttribute('type', 'button');
  close.onclick = () => onClose();
  head.append(title, close);
  const list = el('div', 'pn-list');
  drawNotes(list);
  body.append(head, list);
  win.append(body);
  stage.append(win);
  globalThis.requestAnimationFrame?.(() => {
    if (!win.contains(document.activeElement)) close.focus({ preventScroll: true });
  });
  return stage;
}
