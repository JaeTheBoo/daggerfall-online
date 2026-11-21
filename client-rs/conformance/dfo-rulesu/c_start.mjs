// The start menu's hand-off (crates/dfo-rulesu start_menu): src/ui/startWindow.js StartWindow.hitNative over the native
// frame, src/scenes/menu.js runMenu driven with the real window (a canvas, a renderer and a document stood in; the art
// and the music are unread, as their fallbacks allow), collectClassicSaveFiles, and src/main.js's boot-params law read
// out of the source (it is inline in the boot) and run as written.
import { readFileSync } from 'node:fs';
import { rulesuCases } from './cases.mjs';

process.on('unhandledRejection', () => {}); // the title music's fetch, fire-and-forget in runMenu
const quiet = console.warn;
console.warn = () => {};
console.log = ((log) => (...a) => (String(a[0]).startsWith('[menu]') ? undefined : log(...a)))(console.log);
globalThis.requestAnimationFrame = () => 0;
globalThis.addEventListener = () => {};
globalThis.removeEventListener = () => {};

/** The classic picker's overlay: each selector's element keeps its listeners, so a test can press Cancel. */
const overlay = { on: new Map() };
globalThis.document = {
  createElement: () => ({
    style: {},
    set innerHTML(_) {},
    querySelector: (sel) => ({
      textContent: '',
      addEventListener: (t, f) => overlay.on.set(`${sel}:${t}`, f),
    }),
    addEventListener: () => {},
    remove: () => overlay.on.clear(),
  }),
  body: { appendChild: () => {} },
};

const { StartWindow } = await import('../../../src/ui/startWindow.js');
const { runMenu, collectClassicSaveFiles, takePickedLoadKey } = await import('../../../src/scenes/menu.js');
const { add, write } = rulesuCases();
const tick = () => new Promise((r) => setTimeout(r, 5));

const win = new StartWindow(null);
const xs = [0, 71, 72, 125, 165, 166, 218, 219, 319];
const ys = [0, 44, 45, 59, 60, 98, 99, 113, 114, 144, 145, 159, 160, 199];
add('hitNative', [xs, ys], ys.map((y) => xs.map((x) => win.hitNative(x, y))));

/** One run of the menu: `steps` are clicks [x, y] or 'cancel' (the classic picker's Cancel); the answer is the status
 *  lines said after the menu came up and what the menu resolved (null while it has not). */
async function scenario(steps) {
  const ls = [];
  const canvas = {
    width: 320,
    height: 200,
    addEventListener: (_t, f) => ls.push(f),
    removeEventListener: () => {},
    getBoundingClientRect: () => ({ left: 0, top: 0, width: 320, height: 200 }),
  };
  const said = [];
  let resolved = null;
  runMenu(canvas, { beginFrame() {}, drawScreenQuad() {}, uploadTexture() {} }, (s) => said.push(s)).then(
    (a) => (resolved = a),
  );
  for (let i = 0; i < 200 && !ls.length; i++) await tick();
  for (const s of steps) {
    if (s === 'cancel') overlay.on.get('#cancelsaves:click')?.();
    else ls[0]({ clientX: s[0], clientY: s[1] });
    for (let i = 0; i < 4; i++) await tick();
  }
  return { said, resolved };
}
const LOAD = [100, 50],
  NEW = [100, 105],
  EXIT = [130, 150],
  MISS = [10, 10];
for (const steps of [
  [NEW],
  [EXIT],
  [EXIT, NEW],
  [MISS],
  [MISS, LOAD, 'cancel'],
  [LOAD, 'cancel', NEW],
  [LOAD, 'cancel', LOAD, 'cancel', EXIT],
])
  add('menu', [steps], await scenario(steps));

// collectClassicSaveFiles over picked paths: the SAVE0-SAVE5 segment and the seven names, case-folded
const paths = [
  'DAGGER/SAVE0/SAVETREE.DAT',
  'dagger/save0/savevars.dat',
  'SAVE3/SAVENAME.TXT',
  'x/SAVE5/IMAGE.RAW',
  'SAVE6/SAVETREE.DAT',
  'SAVE1/OTHER.DAT',
  'SAVE2/MAPSAVE.SAV',
  'SAVE2/RUMOR.DAT',
  'SAVE2/BIO.DAT',
  'SAVE4/SUB/SAVETREE.DAT',
  'xSAVE1/SAVETREE.DAT',
  'SAVE1/SAVETREE.DAT',
  'SAVE1/savetree.dat',
  'ARENA2/SAVE0',
];
const picked = paths.map((p, i) => (i % 3 ? { webkitRelativePath: p, name: 'n' } : { name: p }));
const got = collectClassicSaveFiles(picked);
add(
  'collectClassicSaveFiles',
  [paths],
  Object.fromEntries(Object.entries(got).map(([k, v]) => [k, Object.fromEntries(Object.entries(v).map(([n, f]) => [n, picked.indexOf(f)]))])),
);

// src/main.js: the menu's action into the boot's URL (SET on its action, DELETE on any other)
const main = readFileSync(new URL('../../../src/main.js', import.meta.url), 'utf8');
const a = main.indexOf("  if (action === 'load') params.set('load', '1');");
const b = main.indexOf("  params.set('classic', '1');", a);
if (a < 0 || b < 0) throw new Error('main.js: the boot-params law not found');
const law = main
  .slice(a, b + "  params.set('classic', '1');".length)
  .replace("const { takePickedLoadKey } = await import('./scenes/menu.js');", '');
const run = new Function('action', 'params', 'takePickedLoadKey', law);
for (const action of ['newGame', 'load', 'classicload', 'exit'])
  for (const key of [null, 'slot3', 0])
    for (const q of ['', 'load=1&online=1&loadkey=x', 'classicload=1&start=dev&seed=7&load=1&load=2', 'classic=0&x=1']) {
      const params = new URLSearchParams(q);
      run(action, params, () => key);
      add('bootParams', [action, key, [...new URLSearchParams(q)]], [...params]);
    }
takePickedLoadKey();
console.warn = quiet;
console.log(`dfo-rulesu c_start: ${write('c_start.json')} cases`);
