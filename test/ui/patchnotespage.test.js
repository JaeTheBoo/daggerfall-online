// @ts-check
// The Patch Notes window in the game: the file read only in its own format and shape, newest first; the updates up
// to the game's own; when the window opens by itself (a new update, a player who played here before, never a new
// player or a development build); the read made once beside the page; the window drawn as text and its notes
// recorded as read; and the menu's wiring, pinned by its source.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  LIST_DEPTH_MAX,
  PATCH_NOTES_FORMAT,
  PATCH_NOTES_MAX_BYTES,
  readPatchNotes,
  updateOrder,
} from '../../src/systems/patchNotesFormat.js';
import {
  PATCH_NOTES_SEEN_KEY,
  PREFS_SHELF_KEY,
  _resetPatchNotesForTests,
  fetchPatchNotes,
  isFreshUpdate,
  markPatchNotesRead,
  notesUpTo,
  patchNotesReadSoFar,
  patchNotesVisitOf,
  patchNotesVisitOpens,
  playedOnThisDevice,
  readPatchNotesOnce,
} from '../../src/systems/patchNotesReader.js';
import { dayWords, patchNotesWindow } from '../../src/ui/patchNotesPane.js';
import { OUTSET } from '../../src/ui/enhanced/enhancedFrame.js';
import { fakeDocument } from '../fakeDocument.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const readRepo = (/** @type {string} */ repoPath) => readFileSync(join(ROOT, repoPath), 'utf8');

/**
 * Runs a test body with `store` as the device's storage (the global localStorage), the reader forgetting what it knew
 * before and after, and puts the real storage back.
 * @param {(store: Map<string, string>) => void | Promise<void>} testBody
 * @param {Map<string, string>} [store]
 */
async function withDeviceStore(testBody, store = new Map()) {
  const storageBefore = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  Object.defineProperty(globalThis, 'localStorage', {
    configurable: true,
    value: {
      getItem: (/** @type {string} */ key) => store.get(key) ?? null,
      setItem: (/** @type {string} */ key, /** @type {string} */ value) => store.set(key, String(value)),
    },
  });
  _resetPatchNotesForTests();
  try {
    await testBody(store);
  } finally {
    if (storageBefore) Object.defineProperty(globalThis, 'localStorage', storageBefore);
    else delete (/** @type {any} */ (globalThis).localStorage);
    _resetPatchNotesForTests();
  }
}

/** @param {string} update @param {string} title */
const entry = (update, title) => ({
  update,
  date: '2026-12-10',
  notes: [{ title, blocks: [{ kind: 'list', ordered: false, items: [{ runs: [{ text: 'The ' }, { text: title, strong: true }], list: null }] }] }],
});

test('PATCHNOTES-GAME-1: update numbers order by each part as a number', () => {
  assert.ok(updateOrder('0.0.10', '0.0.9') > 0);
  assert.ok(updateOrder('0.1.0', '0.0.99') > 0);
  assert.ok(updateOrder('1.2.3', '1.2.4') < 0);
  assert.equal(updateOrder('2.0.1', '2.0.1'), 0);
});

test('PATCHNOTES-GAME-2: the game reads its own format alone, newest first, and passes over what is not the shape', () => {
  assert.deepEqual(readPatchNotes({ format: PATCH_NOTES_FORMAT + 1, updates: [entry('0.0.2', 'A')] }), []);
  assert.deepEqual(readPatchNotes(null), []);
  const nested = (/** @type {number} */ depth) => (depth === 0 ? null : { ordered: true, items: [{ runs: [{ text: `d${depth}` }], list: nested(depth - 1) }] });
  const read = readPatchNotes({
    format: PATCH_NOTES_FORMAT,
    updates: [
      entry('0.0.9', 'Older'),
      entry('0.0.10', 'Newer'),
      entry('0.0.10', 'Twice'),
      { update: '0.0.11; rm', date: '2026-12-10', notes: [entry('0.0.1', 'x').notes[0]] },
      { update: '0.0.12', date: 'today', notes: [{ title: 7, blocks: [{ kind: 'paragraph', runs: [{ text: 'Kept', strong: 'yes' }, { text: '' }] }, { kind: 'script', runs: [] }] }] },
      { update: '0.0.13', date: '2026-12-11', notes: [{ title: 'Empty', blocks: [] }] },
      { update: '0.0.14', date: '2026-12-11', notes: [{ title: 'Deep', blocks: [{ kind: 'list', ...nested(LIST_DEPTH_MAX + 2) }] }] },
    ],
  });
  assert.deepEqual(read.map((update) => update.update), ['0.0.14', '0.0.12', '0.0.10', '0.0.9']);
  assert.equal(read[2].notes[0].title, 'Newer', 'one entry for each update, the first');
  assert.deepEqual(read[1], { update: '0.0.12', date: '', notes: [{ title: '', blocks: [{ kind: 'paragraph', runs: [{ text: 'Kept' }] }] }] });
  let depth = 0;
  for (let list = /** @type {any} */ (read[0].notes[0].blocks[0]); list; list = list.items[0].list) depth++;
  assert.equal(depth, LIST_DEPTH_MAX, 'a list deeper than the format holds is cut');
});

test('PATCHNOTES-GAME-3: the game shows the updates up to its own, or all of them in a development build', () => {
  const updates = [entry('0.0.12', 'C'), entry('0.0.11', 'B'), entry('0.0.10', 'A')];
  assert.deepEqual(notesUpTo(updates, '0.0.11').map((update) => update.update), ['0.0.11', '0.0.10']);
  assert.equal(notesUpTo(updates, null).length, 3);
});

test('PATCHNOTES-GAME-4: the window opens by itself for an update new to the player, never for a new player or a development build', () => {
  const updates = [entry('0.0.12', 'C'), entry('0.0.11', 'B'), entry('0.0.10', 'A')];
  assert.deepEqual(patchNotesVisitOf(updates, { own: null, seen: '0.0.10', returning: true }), { opens: false, fresh: [], readNow: null });
  assert.deepEqual(patchNotesVisitOf(updates, { own: '0.0.11', seen: null, returning: false }), { opens: false, fresh: [], readNow: '0.0.11' }, 'a new player has read this update');
  assert.deepEqual(patchNotesVisitOf(updates, { own: '0.0.11', seen: null, returning: true }), { opens: true, fresh: ['0.0.11'], readNow: null }, 'a player from before the record reads the newest once');
  assert.deepEqual(patchNotesVisitOf(updates, { own: '0.0.12', seen: '0.0.10', returning: true }), { opens: true, fresh: ['0.0.12', '0.0.11'], readNow: null });
  assert.deepEqual(patchNotesVisitOf(updates, { own: '0.0.12', seen: '0.0.12', returning: true }), { opens: false, fresh: [], readNow: null });
  assert.deepEqual(patchNotesVisitOf([], { own: '0.0.12', seen: null, returning: true }), { opens: false, fresh: [], readNow: null });
});

/**
 * A fetch that answers one file.
 * @param {number} status @param {string} [text]
 */
function answering(status, text = '') {
  /** @type {Array<{ url: string, init: any }>} */
  const asked = [];
  const fetchFile = /** @type {typeof fetch} */ (/** @type {unknown} */ (async (/** @type {string} */ url, /** @type {any} */ init) => {
    asked.push({ url, init });
    return { ok: status >= 200 && status < 300, status, text: async () => text };
  }));
  return { fetchFile, asked };
}

test('PATCHNOTES-GAME-5: the file is read beside the page, past the cache, and a file that is not the feed\'s fails', async () => {
  const file = JSON.stringify({ format: PATCH_NOTES_FORMAT, updates: [entry('0.0.10', 'A')] });
  const web = answering(200, file);
  const read = await fetchPatchNotes(web.fetchFile, 'https://daggerfalljs.dev/play/?online=1');
  assert.equal(web.asked[0].url, 'https://daggerfalljs.dev/play/patch-notes.json');
  assert.equal(web.asked[0].init.cache, 'no-cache');
  assert.deepEqual(read, { updates: readPatchNotes(JSON.parse(file)), failed: false });
  const app = answering(200, file);
  await fetchPatchNotes(app.fetchFile, 'dagger://game/play/index.html');
  assert.equal(app.asked[0].url, 'dagger://game/play/patch-notes.json', 'the app\'s game reads the file its own release carries');
  assert.deepEqual(await fetchPatchNotes(answering(404).fetchFile, 'https://x.example/play/'), { updates: [], failed: false }, 'a page with no file failed at nothing');
  assert.deepEqual(await fetchPatchNotes(answering(503).fetchFile, 'https://x.example/play/'), { updates: [], failed: true });
  assert.deepEqual(await fetchPatchNotes(answering(200, '{not json').fetchFile, 'https://x.example/play/'), { updates: [], failed: true });
  const tooLarge = file + ' '.repeat(PATCH_NOTES_MAX_BYTES);
  assert.deepEqual(await fetchPatchNotes(answering(200, tooLarge).fetchFile, 'https://x.example/play/'), { updates: [], failed: true }, 'a file past the cap, though it reads');
});

test('PATCHNOTES-GAME-6: the file is read once a visit; a development build opens nothing and records nothing; what was shown is recorded, never backwards', () =>
  withDeviceStore(async (store) => {
    const once = answering(200, JSON.stringify({ format: PATCH_NOTES_FORMAT, updates: [entry('0.0.10', 'A')] }));
    const first = readPatchNotesOnce(once.fetchFile, 'https://x.example/play/');
    assert.equal(readPatchNotesOnce(once.fetchFile, 'https://x.example/play/'), first);
    await first;
    assert.equal(once.asked.length, 1);
    assert.equal(patchNotesVisitOpens((await first).updates), false, 'this test runs a development build');
    assert.equal(store.get(PATCH_NOTES_SEEN_KEY), undefined);
    markPatchNotesRead([entry('0.0.11', 'B'), entry('0.0.10', 'A')]);
    assert.equal(store.get(PATCH_NOTES_SEEN_KEY), '0.0.11');
    markPatchNotesRead([entry('0.0.9', 'Older')]);
    assert.equal(store.get(PATCH_NOTES_SEEN_KEY), '0.0.11', 'never backwards');
    store.set(PATCH_NOTES_SEEN_KEY, 'not a number');
    _resetPatchNotesForTests();
    markPatchNotesRead([entry('0.0.9', 'Older')]);
    assert.equal(store.get(PATCH_NOTES_SEEN_KEY), '0.0.9');
    assert.equal(isFreshUpdate('0.0.10'), false);
  }));

/** The elements under a fake element that were not removed, depth first. @param {any} node @returns {any[]} */
const walk = (node) => node.children.filter((child) => !child.removed).flatMap((child) => [child, ...walk(child)]);

/**
 * Draws the window and answers its list, where the notes go.
 * @param {() => void} [onClose]
 * @returns {{ stage: any, list: any }}
 */
function drawWindow(onClose = () => {}) {
  const stage = /** @type {any} */ (patchNotesWindow({ onClose }));
  return { stage, list: walk(stage).find((node) => node.className === 'pn-list') };
}

/**
 * Runs an async test body with a fake document as the global `document` until the body's promise settles.
 * @param {(document: ReturnType<typeof fakeDocument>) => Promise<void>} testBody
 */
async function withDocumentUntilDone(testBody) {
  const document = fakeDocument();
  /** @type {any} */ (globalThis).document = document;
  try {
    await testBody(document);
  } finally {
    delete (/** @type {any} */ (globalThis).document);
  }
}

test('PATCHNOTES-GAME-7: the window draws a line at once, then each update as text, and records it read', () => withDeviceStore(async (store) => {
  const steps = {
    update: '0.0.12',
    date: '2026-12-11',
    notes: [{ title: '', blocks: [
      { kind: 'heading', runs: [{ text: 'Steps' }] },
      { kind: 'paragraph', runs: [{ text: 'Do this.' }] },
      { kind: 'list', ordered: false, items: [{ runs: [{ text: 'Outer' }], list: { ordered: true, items: [{ runs: [{ text: 'Inner' }], list: null }] } }] },
    ] }],
  };
  const file = JSON.stringify({ format: PATCH_NOTES_FORMAT, updates: [steps, entry('0.0.11', 'Shields'), entry('0.0.10', 'Torches')] });
  const read = readPatchNotesOnce(answering(200, file).fetchFile, 'https://x.example/play/');
  await withDocumentUntilDone(async (document) => {
    const { list } = drawWindow();
    assert.equal(walk(list).find((node) => node.tagName === 'P')?.textContent, 'Reading the patch notes.');
    await read;
    await Promise.resolve();
    const drawn = walk(list);
    assert.deepEqual(drawn.filter((node) => node.tagName === 'H3').map((node) => node.textContent), ['Update 0.0.12', 'Update 0.0.11', 'Update 0.0.10']);
    assert.deepEqual(drawn.filter((node) => node.tagName === 'H4').map((node) => node.textContent), ['Shields', 'Torches'], 'a note with no title draws none');
    assert.deepEqual(drawn.filter((node) => node.tagName === 'H5').map((node) => node.children[0].textContent), ['Steps']);
    assert.deepEqual(drawn.filter((node) => node.tagName === 'STRONG').map((node) => node.textContent), ['Shields', 'Torches']);
    const outer = drawn.find((node) => node.tagName === 'UL').children[0];
    assert.equal(outer.children[0].textContent, 'Outer');
    assert.equal(outer.children[1].tagName, 'OL', 'a list inside a list item');
    assert.equal(outer.children[1].children[0].children[0].textContent, 'Inner');
    assert.ok(!drawn.some((node) => node.textContent === 'Reading the patch notes.'), 'the line gives way');
    assert.ok(document.head.children.some((node) => node.tagName === 'STYLE'));
  });
  assert.equal(store.get(PATCH_NOTES_SEEN_KEY), '0.0.12');
  for (const [status, words] of [[503, 'The patch notes did not load. Open this page again later.'], [404, 'There are no patch notes for this update.']]) {
    _resetPatchNotesForTests();
    const answered = readPatchNotesOnce(answering(/** @type {number} */ (status)).fetchFile, 'https://x.example/play/');
    await withDocumentUntilDone(async () => {
      const { list } = drawWindow();
      await answered;
      await Promise.resolve();
      assert.ok(walk(list).some((node) => node.textContent === words), String(status));
    });
  }
  _resetPatchNotesForTests();
  const late = readPatchNotesOnce(answering(200, file).fetchFile, 'https://x.example/play/');
  await withDocumentUntilDone(async () => {
    const { list } = drawWindow();
    const root = list.children[0];
    root.isConnected = false;
    await late;
    await Promise.resolve();
    assert.equal(root.children.length, 1, 'a window the menu took away while the file was read draws nothing');
  });
}));

test('PATCHNOTES-GAME-8: the prefs shelf at load tells a player who played on this device before from a new one, and the device keeps the update read', async () => {
  await withDeviceStore((store) => {
    assert.equal(playedOnThisDevice(), false, 'no shelf: a new player');
    markPatchNotesRead([entry('0.0.10', 'A')]);
    store.set(PREFS_SHELF_KEY, '{}');
    assert.equal(playedOnThisDevice(), false, 'a shelf written during the visit is not one from before it');
    _resetPatchNotesForTests();
    assert.equal(playedOnThisDevice(), true, 'a shelf at load: a player who played here before');
    markPatchNotesRead([entry('0.0.9', 'Older')]);
    assert.equal(store.get(PATCH_NOTES_SEEN_KEY), '0.0.10', 'the next load reads the update read from the device');
  });
  assert.match(readRepo('src/systems/uiPrefs.js'), new RegExp(`\\nconst STORAGE_KEY = '${PREFS_SHELF_KEY.replace(/\./g, '\\.')}';\\n`), 'the shelf\'s own key');
  assert.doesNotMatch(readRepo('src/systems/uiPrefs.js'), /patchNotes/i, 'nothing of the notes on the shelf: uiPrefs.js travels with the relay');
});

test('PATCHNOTES-GAME-9: a day is written in the player\'s language, and none is none', () => {
  assert.equal(dayWords(''), '');
  assert.equal(dayWords('not a day'), '');
  assert.match(dayWords('2026-12-10'), /2026/);
});

test('PATCHNOTES-GAME-10: the menu opens the window from the door\'s plaque and by itself for a new update, on no rail', () => {
  const menu = readRepo('src/ui/enhanced/enhancedMenu.js');
  for (const rail of ['SECTIONS_BOOT', 'SECTIONS_CLASSIC', 'SECTIONS_PAUSE']) {
    assert.doesNotMatch(menu.slice(menu.indexOf(`const ${rail} = [`)).split('\n')[0], /Patch Notes/, `${rail} has no page for it`);
  }
  assert.doesNotMatch(menu, /\['patch', 'Patch Notes'\]|patch: drawPatchNotesPane/, 'no System page and no page table');
  assert.match(menu, /patchNotes\.onclick = \(\) => \{ patchNotesOpen = true; render\(\); \};\n {4}reads\.append\(tuts, patchNotes\);/);
  const face = menu.slice(menu.indexOf('function renderHome('), menu.indexOf('function appendPxFoot('));
  assert.match(face, /\n {2}appendPxFoot\(home\);\n[^]*if \(patchNotesWaiting && !offer && !accountOpen\) \{\n {4}patchNotesWaiting = false;\n {4}patchNotesOpen = true;\n {2}\}/, 'it waits for the language offer and the account window');
  assert.match(face, /if \(patchNotesOpen && !accountOpen\) \{\n {4}for \(const node of home\.children\) node\.setAttribute\('inert', ''\);\n {4}home\.append\(patchNotesWindow\(\{ onClose: closePatchNotes \}\)\);\n {4}closeOnOutsideTap\(home, '\.px-patchwin', closePatchNotes, \{ swallow: true \}\);/, 'drawn last, over a door out of reach, and a tap outside closes it');
  assert.match(menu, /\n {4}: patchNotesOpen \? \(\) => closePatchNotes\(\) {3}\/\/ /, 'Escape closes it');
  assert.match(menu, /\n {2}patchNotesOpen = false;\n {2}patchNotesWaiting = false;\n/, 'a new menu starts with it shut');
  assert.match(menu, /\n {2}if \(mode === 'boot'\) openPatchNotesWhenNew\(host\);\n/);
  const opener = menu.slice(menu.indexOf('function openPatchNotesWhenNew('), menu.indexOf('function closePatchNotes('));
  assert.match(opener, /if \(!patchNotesVisitOpens\(read\.updates\) \|\| app !== host \|\| mode !== 'boot'\) return;\n {4}patchNotesWaiting = true;\n {4}if \(section === 'home'\) render\(\);/);
});

test('PATCHNOTES-GAME-11: the window is a named dialog with Close, and drawn again after the read it fills at once', () => withDeviceStore(async () => {
  const read =readPatchNotesOnce(answering(200, JSON.stringify({ format: PATCH_NOTES_FORMAT, updates: [entry('0.0.10', 'A')] })).fetchFile, 'https://x.example/play/');
  assert.equal(patchNotesReadSoFar(), null, 'nothing before the file answers');
  await withDocumentUntilDone(async () => {
    let closed = 0;
    const { stage, list } = drawWindow(() => closed++);
    assert.equal(stage.className, 'px-patchstage');
    const win = stage.children[0];
    assert.equal(win.className, 'px-win px-patchwin');
    assert.deepEqual(win.attrs, { role: 'dialog', 'aria-modal': 'true', 'aria-labelledby': 'patch-notes-title' });
    const title = walk(win).find((node) => node.tagName === 'H3');
    assert.equal(title.id, 'patch-notes-title');
    assert.equal(title.textContent, 'Patch Notes');
    const close = walk(win).find((node) => node.tagName === 'BUTTON');
    assert.equal(close.textContent, 'Close');
    close.onclick();
    assert.equal(closed, 1);
    await read;
    assert.deepEqual(patchNotesReadSoFar(), await read);
    assert.ok(walk(list).some((node) => node.textContent === 'Update 0.0.10'));
    const again = drawWindow();
    assert.ok(walk(again.list).some((node) => node.textContent === 'Update 0.0.10'), 'filled before any await');
  });
  _resetPatchNotesForTests();
  assert.equal(patchNotesReadSoFar(), null, 'the tests\' reset forgets it');
}));

/** A pattern that matches the text itself. @param {string} source */
const literally = (source) => source.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/**
 * The gap of the first rule for a selector, in pixels.
 * @param {string} sheet @param {string} selector
 * @returns {number}
 */
function gapOf(sheet, selector) {
  const gap = sheet.match(new RegExp(`\n\\s*${literally(selector)} \\{[^}]*gap: (\\d+)px;`))?.[1];
  assert.ok(gap, `${selector} has a gap`);
  return Number(gap);
}

test('PATCHNOTES-GAME-12: the foot\'s plaques stand apart past their frames, and its two rows of pages stand level', () => {
  const style = readRepo('src/ui/enhanced/enhancedStyle.js');
  const calm = readRepo('src/ui/uiCalmStyle.js');
  const menu = readRepo('src/ui/enhanced/enhancedMenu.js');
  const roomBetweenFrames = (/** @type {number} */ gap) => gap - 2 * OUTSET;
  for (const selector of ['.px-footreads', '.px-footright', '.px-footpages']) {
    assert.ok(roomBetweenFrames(gapOf(style, selector)) >= 14, `${selector}: 14px between two frames`);
  }
  assert.ok(roomBetweenFrames(gapOf(calm, '.px-home:not(.px-over) .px-foot')) >= 8, 'a compact foot: 8px between two frames');
  assert.match(menu, /pages\.append\(shots, about\);\n {4}right\.append\(pages\);/, 'Screenshots and About in a row of their own');
  assert.match(style, /\.px-footpages \{ flex-basis: 100%; display: flex;/, 'the row takes a whole line of the box');
  const leftGap = Number(style.match(/\.px-footleft \{[^}]*gap: (\d+)px; \}/)?.[1]);
  assert.match(style, /\.px-footleft \.px-build \{ line-height: var\(--px-build-line\); \}/, 'the build line as tall as the rise counts it');
  const desktop = style.match(/@media \(min-width: (\d+)px\) and \(min-height: (\d+)px\) \{\n {2}\.px-footleft ~ \.px-footright \{ margin-bottom: calc\(var\(--px-build-line\) \+ (\d+)px\); \}\n[^\n]*\n {2}\.px-foot:has\(> \.px-footright\) \{ grid-template-columns: auto 1fr auto; \}/);
  assert.ok(desktop, 'the right box rises clear of the build line, and takes the width the left pair leaves');
  assert.equal(Number(desktop[3]), leftGap, 'by the left column\'s own gap');
  const compact = calm.match(/@media \(max-width: (\d+)px\), \(max-height: (\d+)px\) \{/);
  assert.deepEqual([Number(desktop[1]), Number(desktop[2])], [Number(compact?.[1]) + 1, Number(compact?.[2]) + 1], 'the rise stops where the compact foot starts');
  assert.match(calm, /\.px-home:not\(\.px-over\) \.px-footpages, \.px-home:not\(\.px-over\) \.px-footreads \{ display: contents; \}/, 'a compact foot is one flow');
});

test("the compact foot leaves the doors their band: the top row's frames inside the foot, the build line 8px under the frames over it, and on a short, wide screen the build line ends the last row", () => {
  const calm = readRepo('src/ui/uiCalmStyle.js');
  const compactBlock = calm.match(/@media \(max-width: (\d+)px\), \(max-height: (\d+)px\) \{\n([\s\S]*?)\n\}/);
  assert.ok(compactBlock, "the compact foot's block");
  const [, narrowestWidth, shortestHeight, compactRules] = compactBlock;
  const footTop = Number(compactRules.match(/\.px-home:not\(\.px-over\) \.px-foot \{[^}]*padding-top: (\d+)px;/)?.[1]);
  assert.ok(footTop >= OUTSET, "the top row's frames stand inside the foot");
  const buildRule = compactRules.match(/\.px-home:not\(\.px-over\) \.px-foot \.px-build \{([^}]*)\}/)?.[1] ?? '';
  assert.match(buildRule, /flex-basis: 100%;/, "a phone's build line takes a row of its own");
  const buildRise = -Number(buildRule.match(/margin-top: (-?\d+)px;/)?.[1] ?? 0);
  const buildRoom = gapOf(calm, '.px-home:not(.px-over) .px-foot') - buildRise - OUTSET;
  assert.ok(buildRoom >= 8, `the build line 8px under the frames over it, not ${buildRoom}px`);
  const shortWide = calm.match(
    /@media \(min-width: (\d+)px\) and \(max-height: (\d+)px\) \{\n {2}\.px-home:not\(\.px-over\) \.px-foot \.px-build \{ flex-basis: auto; margin-top: 0; \}\n\}/,
  );
  assert.ok(shortWide, "a short, wide screen's build line ends the last row");
  assert.deepEqual(
    [Number(shortWide[1]), Number(shortWide[2])],
    [Number(narrowestWidth) + 1, Number(shortestHeight)],
    "past a phone's width, within the compact foot's height",
  );
});
