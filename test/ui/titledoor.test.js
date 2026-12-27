// The title screen is the front door: the menu opens at once on the held title (the continent and the game's mark),
// with no sky and no masthead of its own and the doors in a band under the mark. The main theme is asked for at once
// and again at each press until the browser lets it play. The title and the theme go when a game is chosen.
// Mutants: tools/mutants/titledoor.json.
import '../modsOff.js';
import '../chargenDom.mjs';   // the menu's half mounts under the shared minimal DOM (globals); the title's half on its own page
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { runTitleScreen, runTitleFrontDoor, DOORS_FADE_MS } from '../../src/ui/intro/introScreen.js';
import { titleHeld, holdTitle, TITLE_HELD } from '../../src/ui/intro/titleHeld.js';
import { mountEnhancedMenu } from '../../src/ui/enhanced/enhancedMenu.js';
import { ENHANCED_CSS } from '../../src/ui/enhanced/enhancedStyle.js';
import { introPage, fakeTheme, settle } from '../introDom.mjs';

const read = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const quiet = (fn) => { const warn = console.warn; console.warn = () => {}; try { return fn(); } finally { console.warn = warn; } };

/** A stand-in for the WebGL landscape: it counts its draws and answers every point as on the screen. */
function fakeLandscape({ throwOnRender = false } = {}) {
  const landscape = {
    renders: 0, disposed: 0,
    mapReady: Promise.resolve(true),
    project: () => [10, 20, true],
    render() { landscape.renders++; if (throwOnRender) throw new Error('a draw that throws'); },
    dispose() { landscape.disposed++; },
  };
  return landscape;
}

/** Mount the title screen on a page with a fake landscape, and turn its first two frames so the landscape is made. */
async function mountTitle({ throwOnRender = false } = {}) {
  const page = introPage(), landscape = fakeLandscape({ throwOnRender });
  let menu = null;
  const release = runTitleScreen({ doc: page.doc, makeLandscape: () => landscape, onReveal: () => { menu = page.mountMenu(); } });
  page.frame(); page.frame(); await settle();
  return { page, landscape, menu, release };
}

test('TITLE-DOOR: the mark makes room for the doors - the band starts at the mark\'s foot, worked from the logo file\'s own size; the title stands under the menu (mutants: TITLEDOOR-band-at-the-centre, TITLEDOOR-title-over-the-menu, TITLEDOOR-host-ground-wins)', () => {
  const intro = read('src/ui/intro/introScreen.js');
  const sheet = /const STYLE = `[\s\S]*?`;/.exec(intro)[0];
  // the doors' band begins where the mark ends: its centre plus half its height - the file's own height over width,
  // halved, read off the PNG's IHDR so a new logo reddens this and not a layout
  const png = readFileSync(new URL('../../src/assets/branding/daggerfall-online.png', import.meta.url));
  const half = png.readUInt32BE(20) / png.readUInt32BE(16) / 2;
  const band = sheet.match(/--intro-doors-top:calc\(var\(--intro-title-y\) \+ var\(--intro-title-w\) \* ([\d.]+)\)/);
  assert.ok(band, 'the band is the mark\'s centre plus a share of its width');
  const share = Number(band[1]);
  assert.ok(share >= half && share < half + 0.01, `the share (${share}) is half the mark's height over its width (${half.toFixed(4)}), rounded up - never into the mark`);
  assert.match(sheet, /\.intro-title\{position:absolute;left:50%;top:var\(--intro-title-y\);width:var\(--intro-title-w\);/, 'and the mark stands where the band was worked from');
  // the title under the menu: the menu's host stands at 12
  const menuZ = Number(read('src/ui/enhanced/enhancedMenu.js').match(/host\.style\.cssText = 'position:fixed;inset:0;z-index:(\d+);/)[1]);
  const titleZ = Number(sheet.match(/#intro\{position:fixed;inset:0;z-index:(\d+);/)[1]);
  assert.ok(titleZ < menuZ, `the title at ${titleZ} under the menu's ${menuZ}`);
  // the menu's sheet reads the band and goes see-through over the title
  assert.ok(ENHANCED_CSS.includes('#enhanced-menu[data-over-title] { background: transparent !important; }'), 'the host\'s own opaque ground (runEnhancedMenu\'s inline style) gives way');
  assert.ok(ENHANCED_CSS.includes('#enhanced-menu .px-home.px-title > .px-stage:not(.px-acctstage) { justify-content: center; padding-top: calc(var(--intro-doors-top, 62dvh) + 6px); }'), 'the doors stand in the band under the mark');
});

test('TITLE-DOOR: the boot home on the held title draws no sky and no masthead and its host goes see-through; a section covers it with its own ground and comes home to it; the pause face and an unheld page never wear it (mutants: TITLEDOOR-sky-under-the-title, TITLEDOOR-host-stays-opaque, TITLEDOOR-pause-on-the-title)', () => {
  globalThis.document.documentElement ??= globalThis.document.createElement('html');
  const html = globalThis.document.documentElement;
  holdTitle(true);
  assert.equal(html.dataset.introTitle, TITLE_HELD);
  assert.equal(titleHeld(), true);
  const host = globalThis.document.createElement('div');
  globalThis.document.body.append(host);
  const menu = quiet(() => mountEnhancedMenu(host, { mode: 'boot', hooks: {}, onAction() {} }));
  try {
    const home = () => host.querySelector('.px-home');
    assert.ok(home().className.split(' ').includes('px-title'), 'the home on the title');
    assert.equal(host.querySelectorAll('.px-ground').length, 0, 'no sky: the map is the ground');
    assert.equal(host.querySelectorAll('.px-wordmark').length + host.querySelectorAll('.px-vignette').length, 0, 'no masthead and no second vignette: the title\'s mark and its own');
    assert.ok(host.querySelectorAll('.doorbtn').length > 0, 'the doors stand on it');
    assert.equal(host.dataset.overTitle, '', 'the host see-through over the title');
    // a section: its own ground over the held title, and its way home is the title again
    quiet(() => host.querySelector('.door-settings').click());
    assert.equal(home(), null, 'the shell, not the home');
    assert.equal(host.dataset.overTitle, undefined, 'the host opaque again');
    assert.ok(host.querySelectorAll('.px-ground').length > 0, 'the shell keeps its sky');
    quiet(() => host.querySelector('.railhome').click());
    assert.ok(home().className.split(' ').includes('px-title'), 'home is the title');
    assert.equal(host.dataset.overTitle, '');
    // the title let go: the home draws its own sky and masthead again
    holdTitle(false);
    assert.equal(titleHeld(), false);
    quiet(() => host.querySelector('.door-settings').click());
    quiet(() => host.querySelector('.railhome').click());
    assert.ok(!home().className.split(' ').includes('px-title'));
    assert.ok(host.querySelectorAll('.px-ground').length > 0 && host.querySelectorAll('.px-wordmark').length === 1, 'the sky and the masthead back');
    assert.equal(host.dataset.overTitle, undefined);
  } finally { menu.unmount(); host.remove(); }
  // the pause face never stands on a title, held or not
  holdTitle(true);
  const paused = globalThis.document.createElement('div');
  globalThis.document.body.append(paused);
  const pause = quiet(() => mountEnhancedMenu(paused, { mode: 'pause', hooks: {}, onAction() {} }));
  try {
    assert.ok(!paused.querySelector('.px-home').className.split(' ').includes('px-title'), 'the pause face is the game\'s');
    assert.equal(paused.dataset.overTitle, undefined);
  } finally { pause.unmount(); paused.remove(); holdTitle(false); }
});

test('TITLE-DOOR: the menu opens at once on the title, inert while it fades in and then its first door focused; the map comes two frames later and shows once built; the release takes the title and the page\'s mark away (mutants: TITLEDOOR-menu-live-at-once, TITLEDOOR-release-keeps-the-mark)', async () => {
  const page = introPage(), landscape = fakeLandscape();
  let opened = 0, menu = null, made = 0;
  const release = runTitleScreen({ doc: page.doc, makeLandscape: () => { made++; return landscape; }, onReveal: () => { opened++; menu = page.mountMenu(); } });
  assert.equal(opened, 1, 'the menu is up at once, on the title');
  const intro = page.doc.getElementById('intro');
  assert.equal(intro.getAttribute('aria-hidden'), 'true', 'a picture under the menu: its words are the menu\'s');
  assert.equal(titleHeld(page.doc), true, 'the page says the title is held');
  assert.equal(menu.inert, true, 'inert while it fades in');
  assert.deepEqual(menu.faded, [[{ opacity: 0 }, { opacity: 1 }], { duration: DOORS_FADE_MS, easing: 'ease-out' }], 'fading in');
  page.frame();
  assert.equal(made, 0, 'the menu paints before the map is asked for');
  page.frame(); await settle();
  assert.equal(made, 1, 'two frames later, the map');
  assert.ok(intro.querySelector('.intro-landscape').classList.contains('intro-shown'), 'shown once built');
  page.timers();
  assert.equal(menu.inert, false, 'live once faded in');
  assert.equal(page.doc.activeElement, menu.querySelector('button'), 'its first door has the focus');
  assert.equal(typeof release, 'function', 'the one call that lets the title go');
  release(); release();
  assert.equal(page.doc.getElementById('intro'), null, 'the title is gone');
  assert.equal(titleHeld(page.doc), false, 'and the page\'s mark with it');
  assert.equal(landscape.disposed, 1, 'and its GPU work, once');
  assert.equal((page.win.listeners.resize ?? []).length, 0, 'and its listener');
});

test('TITLE-DOOR: the still title draws once when its map is built and again only on a resize - never every frame (mutants: TITLEDOOR-draws-every-frame)', async () => {
  const { page, landscape, release } = await mountTitle();
  assert.equal(page.frame(), 1, 'the built map\'s one draw');
  assert.equal(landscape.renders, 1);
  assert.equal(page.pending, 0, 'and no frame after it');
  page.fire('resize'); page.fire('resize');
  assert.equal(page.pending, 1, 'a resize draws it again, once');
  page.frame();
  assert.equal(landscape.renders, 2);
  assert.equal(page.pending, 0);
  release();
  page.fire('resize');
  assert.equal(page.pending, 0, 'a title let go draws nothing more');
});

test('TITLE-DOOR: a map that breaks keeps the title and the menu, lets its GPU work go and asks for no more frames (mutants: TITLEDOOR-broken-map-redrawn)', async () => {
  const { page, landscape, menu, release } = await mountTitle({ throwOnRender: true });
  quiet(() => page.frame());
  assert.equal(landscape.disposed, 1, 'the broken map let go');
  page.fire('resize');
  assert.equal(page.pending, 0, 'and never drawn again');
  assert.equal(titleHeld(page.doc), true, 'the title and its mark stay');
  assert.ok(menu.isConnected, 'and the menu on it');
  release();
});

test('TITLE-DOOR: a menu that cannot open on the title lets the title go, and the front door opens it on its own sky', () => {
  const page = introPage();
  const release = quiet(() => runTitleScreen({ doc: page.doc, makeLandscape: fakeLandscape, onReveal: () => { throw new Error('a menu that throws'); } }));
  assert.equal(release, null, 'no title to stand on');
  assert.equal(page.doc.getElementById('intro'), null);
  assert.equal(titleHeld(page.doc), false);
  assert.equal(page.pending, 0, 'and no frame left asking for a map');
});

test('TITLE-DOOR: the main theme is asked for at once - the desktop app plays it with no press; a browser that refuses is asked again at each press until it plays, and then no more (mutants: TITLEDOOR-theme-waits-for-a-press, TITLEDOOR-press-asks-nothing)', async () => {
  // the desktop app: no press needed
  const desktop = introPage(), app = fakeTheme({ allowed: true });
  let resolveApp;
  const appDoor = runTitleFrontDoor(() => { desktop.mountMenu(); return new Promise((resolve) => { resolveApp = resolve; }); }, { doc: desktop.doc, theme: app });
  await settle();
  assert.deepEqual(app.calls, ['unlock', 'prepare', 'start'], 'playing before any press');
  resolveApp('new');
  assert.equal(await appDoor, 'new');
  // a browser: refused until the player's first press
  const page = introPage(), theme = fakeTheme();
  let resolveMenu;
  const door = runTitleFrontDoor(() => { page.mountMenu(); return new Promise((resolve) => { resolveMenu = resolve; }); }, { doc: page.doc, theme });
  await settle();
  assert.deepEqual(theme.calls, ['unlock', 'prepare'], 'asked at once, refused, nothing started');
  page.press('pointerdown');
  await settle();
  assert.equal(theme.calls.filter((call) => call === 'unlock').length, 2, 'asked again in the press');
  assert.ok(!theme.calls.includes('start'), 'still refused');
  theme.allow();
  page.press('keydown', { key: 'a' });
  await settle();
  assert.equal(theme.calls.filter((call) => call === 'start').length, 1, 'a key press lets it play');
  const asked = theme.calls.length;
  page.press('pointerdown'); page.press('keydown', { key: 'b' });
  await settle();
  assert.equal(theme.calls.length, asked, 'a playing theme is asked nothing more');
  resolveMenu('load');
  assert.equal(await door, 'load');
});

test('TITLE-DOOR: the choice lets the title and the theme go - before the scene asks for the GPU or a sound - with every listener the door laid (mutants: TITLEDOOR-theme-kept, TITLEDOOR-title-kept)', async () => {
  const page = introPage(), theme = fakeTheme({ allowed: true });
  let resolveMenu;
  const door = runTitleFrontDoor(() => { page.mountMenu(); return new Promise((resolve) => { resolveMenu = resolve; }); }, { doc: page.doc, theme });
  await settle();
  assert.equal(titleHeld(page.doc), true, 'on the title');
  assert.ok(page.documentListeners > 0, 'the door listens for presses');
  resolveMenu('online');
  assert.equal(await door, 'online');
  assert.equal(page.doc.getElementById('intro'), null, 'the title went with the menu');
  assert.equal(titleHeld(page.doc), false);
  assert.equal(theme.disposed, true, 'the theme let go');
  assert.equal(page.documentListeners, 0, 'and every listener the door laid');
});

test('TITLE-DOOR: a hidden page holds the theme and a page shown again asks for it back (mutants: TITLEDOOR-plays-hidden)', async () => {
  const page = introPage(), theme = fakeTheme({ allowed: true });
  let resolveMenu;
  const door = runTitleFrontDoor(() => new Promise((resolve) => { resolveMenu = resolve; }), { title: false, doc: page.doc, theme });
  await settle();
  page.doc.hidden = true; page.press('visibilitychange');
  await settle();
  assert.equal(theme.calls.at(-1), 'pause');
  page.doc.hidden = false; page.press('visibilitychange');
  await settle();
  assert.equal(theme.calls.at(-1), 'unlock', 'back on the player\'s return');
  resolveMenu('new');
  await door;
});

test('TITLE-DOOR: main.js opens the front door on the title with the theme; ?nointro (the probes\') opens the menu on its own sky, silent, whatever the presses (mutants: TITLEDOOR-silent-door-plays)', async () => {
  const main = read('src/main.js');
  assert.match(main, /const titleShown = !params\.has\('nointro'\);/);
  assert.match(main, /\}, \{ title: titleShown, music: titleShown \}\)\.finally\(detachMenuPad\);/);
  const page = introPage(), theme = fakeTheme({ allowed: true });
  const door = runTitleFrontDoor(() => Promise.resolve('load'), { title: false, music: false, doc: page.doc, theme });
  page.press('pointerdown'); page.press('keydown', { key: 'a' });
  assert.equal(await door, 'load');
  assert.equal(page.doc.getElementById('intro'), null, 'no title was ever built');
  assert.deepEqual(theme.calls, ['dispose'], 'and nothing asked of the theme');
});
