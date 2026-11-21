// The player before creation and the boot's door: playerEntity.js (the literal, surfacePlayer), testPresetHost.js
// createTestPreset (which arm runs, the heir's failed-birth notice), realmSaves.js setRealmNotice / takeRealmNotice,
// legacy/store.js newestSaveOf with places.js loadSearch, and shared.js exitToTitleMenu's once-only last word.
// createTestPreset is driven with a stub boot and a fetch that refuses every file: the arm shows by what it fetched,
// what it said and what it wrote, never by a copy of its own test.
import { rulessCases } from './cases.mjs';

const { add, write } = rulessCases();
const clone = (v) => JSON.parse(JSON.stringify(v ?? null));

// a page the host modules can load in: a location, a session storage, a fetch that records and refuses
const store = new Map();
globalThis.sessionStorage = {
  getItem: (k) => (store.has(k) ? store.get(k) : null),
  setItem: (k, v) => store.set(k, String(v)),
  removeItem: (k) => store.delete(k),
};
globalThis.location = { pathname: '/play/', search: '', href: '/play/', reload() {} };
globalThis.history = { state: null, replaceState() {} };
let fetched = [];
globalThis.fetch = async (url) => { fetched.push(String(url).replace('./arena2/', '')); return { ok: false, status: 404 }; };

const pe = await import('../../../src/characters/playerEntity.js');
const { playerEntity, surfacePlayer } = pe;
add('preChargenPlayer', [], clone(playerEntity));

// surfacePlayer: no window, a ?shot page, another page with and without the handle
for (const win of [false, true]) for (const search of ['', '?shot', '?shot=1&x=2', '?x=1', '?shots']) for (const had of [false, true]) {
  if (win) globalThis.window = had ? { __playerEntity: 1 } : {}; else delete globalThis.window;
  location.search = search;
  surfacePlayer();
  const w = globalThis.window;
  add('surfacePlayer', [win, search, had], !w ? 'nothing' : w.__playerEntity === playerEntity ? 'publish' : (had && !('__playerEntity' in w)) ? 'withdraw' : 'nothing');
}
delete globalThis.window;
location.search = '';

const { setRealmNotice, takeRealmNotice } = await import('../../../src/systems/realmSaves.js');
for (const text of ['The heir could not be born: x.', '', 'two\nlines']) {
  store.clear();
  const ok = setRealmNotice(sessionStorage, text);
  add('realmNotice', [text], [ok, takeRealmNotice(sessionStorage), takeRealmNotice(sessionStorage)]);
}

const { newestSaveOf } = await import('../../../src/systems/legacy/store.js');
const { loadSearch } = await import('../../../src/systems/legacy/places.js');
const INFO = [
  [0, { characterId: 'a', dateAndTime: { realTime: 5 } }],
  [3, { characterId: 'b', dateAndTime: { realTime: 9 } }],
  [7, { characterId: 'a', dateAndTime: { realTime: 12 } }],
  [9, { characterId: 'a', dateAndTime: { realTime: '12' } }],
  [11, { characterId: 'c' }],
  [12, null],
];
for (const id of ['a', 'b', 'c', 'z', '']) for (const search of ['?legacyborn=1&region=3&loc=9', '?realm=1&x=2&legacyborn', '']) {
  const key = newestSaveOf(INFO, id);
  add('bornAddress', [INFO, id, '/play/', search], key >= 0 ? `/play/${loadSearch(search, key)}` : null);
}

// exitToTitleMenu: a last word set runs once and the door is retried; none set goes straight to the path
const shared = await import('../../../src/scenes/shared.js');
for (const words of [0, 1, 2]) {
  const steps = [];
  location.href = 'unset';
  if (words) shared.setBeforeTitleExit(() => { steps.push('word'); if (words === 2) throw new Error('refused'); });
  else shared.setBeforeTitleExit(null);
  shared.exitToTitleMenu();
  steps.push(location.href);
  await new Promise((r) => setTimeout(r, 20));
  steps.push(location.href);
  shared.exitToTitleMenu();
  steps.push(location.href);
  add('exitToTitleMenu', [words], steps);
}

// createTestPreset's arm
const { createTestPreset } = await import('../../../src/scenes/testPresetHost.js');
const { setPendingClassicSave } = await import('../../../src/systems/classicSave.js');
const warnings = [];
console.warn = (...a) => warnings.push(String(a[0]));
const logged = console.log;
console.log = () => {};
const PARAMS = ['', '?legacyborn', '?legacyborn&load=2', '?class=4', '?class=', '?class=x', '?class=1.5', '?class=4&legacyborn',
  '?load=1', '?classicload', '?classicload&load=1', '?class=17&load=1'];
for (const test of [false, true]) for (const done of [false, true]) for (const pending of [false, true]) for (const q of PARAMS) for (const realmNew of [false, true]) {
  if (test && (done || pending || q)) continue;
  if (realmNew && !q.includes('legacyborn')) continue;
  playerEntity.chargenDone = done;
  setPendingClassicSave(pending ? { slots: 1 } : null);
  store.clear();
  fetched = [];
  warnings.length = 0;
  location.href = 'unset';
  const boot = {
    params: new URLSearchParams(q), testPreset: test ? { label: 'probe' } : null, testEntry: {}, realmNew,
    legacyReady: Promise.resolve({ bornResult: () => null, onBorn() {} }), farStart: Promise.resolve(),
    starts: { page: null }, townTalk: { showOverlay() {} }, questInitAtGameStart() {},
  };
  createTestPreset(boot);
  await new Promise((r) => setTimeout(r, 30));
  const notice = takeRealmNotice(sessionStorage);
  const classFile = fetched.find((n) => /^CLASS/.test(n)) ?? null;
  const way = warnings.some((w) => w.startsWith('[testroom]')) ? 'test'
    : notice != null ? 'legacy'
    : 'spellsByIndex' in boot ? 'headless'
    : fetched.length ? 'wizard' : 'none';
  add('bootWay', [{ test, done, pending, q, realmNew }], [way, way === 'headless' ? classFile : null, notice]);
}
console.log = logged;
console.log(`dfo-ruless a_boot: ${write('a_boot.json')} cases`);
process.exit(0);
