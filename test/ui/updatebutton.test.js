// The Update button: shown only while an update is downloaded and ready (systems/updateReady.js), at the top right of
// the front door left of the profile mark and at the end of the pause face's row of marks (ui/enhanced/enhancedUpdate.js).
// One press saves the game, then the page reloads (a browser's new build, a version of the game the app brought) or
// the app restarts (its own code, an installer). Here: what makes one ready, the press and its refusals, the plaque on
// both faces drawn by the real menu against the repo's fake document, its numbers against the door's own, and the
// app's door for it. In a real browser: the screenshots in the pull request.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import '../chargenDom.mjs';
import {
  readyUpdate, onReadyUpdate, watchShellUpdates, watchLiveBuild, watchForUpdates, registerUpdateSave, applyReadyUpdate,
  resetReadyUpdate,
} from '../../src/systems/updateReady.js';
import { askLiveBuildTag, resetUpdateNotice, BUILD_ASK_KEPT_MS, BUILD_POLL_MS } from '../../src/net/updateNotice.js';
import { armUnloadGuard, unloadGuardArmed, resetUnloadGuard } from '../../src/systems/unloadGuard.js';
import {
  showUpdatePlaque, UPDATE_GAP, PLAQUE_CLEAR, updateReadyLine, updateTipText, updateStatusLine, updateRefusalTip,
} from '../../src/ui/enhanced/enhancedUpdate.js';
import { ENHANCED_CSS } from '../../src/ui/enhanced/enhancedStyle.js';
import { anchorSeason } from '../../src/ui/enhanced/enhancedSeason.js';
import { FRAME_ROLES, OUTSET } from '../../src/ui/enhanced/enhancedFrame.js';
import { MOTION_WINDOWS } from '../../src/ui/windowMotion.js';
import { SMALL_WINDOWS } from '../../src/ui/grimoireDress.js';
import { mountEnhancedMenu } from '../../src/ui/enhanced/enhancedMenu.js';

console.warn = () => {};
const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');

afterEach(() => {
  resetReadyUpdate();
  resetUpdateNotice();
  resetUnloadGuard();
});

/** A shell that tells the page `info` at once, and counts what the page asks of it. */
function fakeShell(info, doors = { applyUpdate: true }) {
  const asked = { apply: 0, restart: 0 };
  const shell = { onUpdateReady: (listener) => listener(info) };
  if (doors.applyUpdate) shell.applyUpdate = () => { asked.apply++; };
  if (doors.restartForUpdate) shell.restartForUpdate = () => { asked.restart++; };
  return { shell, asked };
}

/** Timers the test turns by hand. */
function handTimers() {
  const running = new Map();
  let next = 1;
  return {
    setInterval: (fn, every) => { running.set(next, { fn, every }); return next++; },
    clearInterval: (id) => running.delete(id),
    running,
    tick: async () => { for (const { fn } of running.values()) await fn(); },
  };
}

test('the app: an update it holds whole is ready, with its kind and version; one it cannot apply, or one to download by hand, shows nothing', () => {
  assert.equal(watchShellUpdates(undefined), false, 'a browser tab has no shell');
  assert.equal(watchShellUpdates({ onUpdateReady() {} }), false, 'a shell that cannot put an update in place');
  assert.equal(readyUpdate(), null);
  assert.equal(watchShellUpdates(fakeShell({ version: '0.0.740', manual: true }).shell), true);
  assert.equal(readyUpdate(), null, 'the player downloads a manual one: no button (the owner: shown only when it is ready to apply)');
  watchShellUpdates(fakeShell({ version: '0.0.740', manual: false, kind: 'game' }).shell);
  assert.deepEqual(readyUpdate(), { kind: 'game', version: '0.0.740' });
  watchShellUpdates(fakeShell({ version: '0.0.741', manual: false, kind: 'code' }).shell);
  assert.deepEqual(readyUpdate(), { kind: 'code', version: '0.0.741' });
  // a shell older than the kind restarts (its restartForUpdate), and only a version's own shape is named
  watchShellUpdates(fakeShell({ version: '<b>', manual: false }, { restartForUpdate: true }).shell);
  assert.deepEqual(readyUpdate(), { kind: 'installer', version: null });
});

test('the ready update is told to its listeners once per change, and a listener that throws stops no other', () => {
  const heard = [];
  onReadyUpdate(() => { throw new Error('a broken listener'); });
  const stop = onReadyUpdate((update) => heard.push(update));
  const info = { version: '0.0.740', manual: false, kind: 'game' };
  watchShellUpdates(fakeShell(info).shell);
  watchShellUpdates(fakeShell(info).shell);
  assert.deepEqual(heard, [{ kind: 'game', version: '0.0.740' }], 'the same news twice is one change');
  stop();
  watchShellUpdates(fakeShell({ ...info, version: '0.0.741' }).shell);
  assert.equal(heard.length, 1, 'unsubscribed');
});

test('the browser: the site asked on the build poll\'s rhythm - another build is ready, this one again clears it, no answer changes nothing', async () => {
  const timers = handTimers();
  let live = null;
  const stop = watchLiveBuild({ ask: async () => live, own: 'this-build', timers });
  const [{ every }] = timers.running.values();
  assert.equal(every, BUILD_POLL_MS, 'the world\'s own rhythm, so one answer serves both');
  assert.equal(readyUpdate(), null, 'nothing asked at the start: the page just loaded is current');
  await timers.tick();
  assert.equal(readyUpdate(), null, 'offline, a dev page: silent');
  live = 'a-newer-build';
  await timers.tick();
  assert.deepEqual(readyUpdate(), { kind: 'page', version: null }, 'a build has no version to name');
  live = null;
  await timers.tick();
  assert.deepEqual(readyUpdate(), { kind: 'page', version: null }, 'a failed ask keeps what was known');
  live = 'this-build';
  await timers.tick();
  assert.equal(readyUpdate(), null, 'a rollback: this page is the site\'s again');
  stop();
  assert.equal(timers.running.size, 0, 'stopped');
  // an unstamped bundle never calls a build new
  const unstamped = handTimers();
  watchLiveBuild({ ask: async () => 'a-newer-build', own: '', timers: unstamped });
  await unstamped.tick();
  assert.equal(readyUpdate(), null);
});

test('one ask of the site answers every caller inside its window - the world\'s poll and the page\'s watch - and a later one asks again', async () => {
  let fetched = 0;
  const fetchImpl = async () => { fetched++; return { ok: true, text: async () => `<meta name="build-tag" content="b${fetched}">` }; };
  const first = askLiveBuildTag('https://example.test/', 1_000, fetchImpl);
  const second = askLiveBuildTag('https://example.test/', 1_000 + BUILD_ASK_KEPT_MS - 1, fetchImpl);
  assert.equal(first, second, 'the same answer');
  assert.equal(await second, 'b1');
  assert.equal(fetched, 1);
  assert.equal(await askLiveBuildTag('https://example.test/', 1_000 + BUILD_ASK_KEPT_MS, fetchImpl), 'b2', 'past the window, asked again');
  assert.ok(BUILD_ASK_KEPT_MS < BUILD_POLL_MS, 'never longer than a poll: each poll hears the site');
  resetUpdateNotice();
  await askLiveBuildTag('https://example.test/', 1_000, fetchImpl);
  assert.equal(fetched, 3, 'a fresh page asks');
  // the world's poll shares it; a page a game server refused asks the site now
  const screen = read('src/ui/updateScreen.js');
  assert.match(screen, /return askLiveBuildTag\(globalThis\.location\?\.href \?\? ''\)\.then\(\(tag\) => buildUpdateSeen\(tag, BUILD_TAG\) === 'changed'/);
  assert.match(screen, /export function pageOutdated\(now = Date\.now\(\)\) \{[\s\S]*?fetchLiveBuildTag\(globalThis\.location\?\.href \?\? ''\)/);
});

test('a page starts the watch at boot, behind its own door: the app\'s news where a shell is, else the site', async () => {
  const boot = read('src/main.js');
  assert.match(boot, /\n {2}import\('\.\/systems\/updateReady\.js'\)\n\s*\.then\(\(updates\) => updates\.watchForUpdates\(globalThis\.daggerShell\)\)\n\s*\.catch\(/);
  assert.doesNotMatch(boot, /^import .*updateReady/m, 'off the entry\'s static graph');
  assert.equal(watchForUpdates(fakeShell({ version: '0.0.740', manual: false, kind: 'game' }).shell), true);
  assert.deepEqual(readyUpdate(), { kind: 'game', version: '0.0.740' });
  const was = { setInterval: globalThis.setInterval, clearInterval: globalThis.clearInterval };
  const timers = handTimers();
  Object.assign(globalThis, { setInterval: timers.setInterval, clearInterval: timers.clearInterval });
  try {
    assert.equal(watchForUpdates(undefined), true);
    assert.equal(timers.running.size, 1, 'a tab watches the site');
  } finally {
    Object.assign(globalThis, was);
  }
});

test('the press: held by a fight or a death, refused where the game cannot save, else saved first and then put in place', async () => {
  assert.equal(await applyReadyUpdate(), 'none', 'nothing ready');
  const reloads = [];
  const order = [];
  watchLiveBuild({ ask: async () => 'a-newer-build', own: 'this-build', timers: { setInterval: (fn) => fn(), clearInterval() {} } });
  await new Promise((resolve) => { setImmediate(resolve); });
  assert.equal(readyUpdate()?.kind, 'page');
  let busy = true;
  let canSave = false;
  const release = registerUpdateSave({ busy: () => busy, save: () => { order.push('save'); return canSave; } });
  const reload = () => { order.push('reload'); reloads.push(1); };
  armUnloadGuard(() => true);
  assert.equal(await applyReadyUpdate({ reload }), 'held');
  assert.deepEqual(order, [], 'held before any save');
  busy = false;
  assert.equal(await applyReadyUpdate({ reload }), 'unsaved');
  assert.deepEqual(order, ['save'], 'no reload over an unsaved game');
  assert.ok(unloadGuardArmed(), 'and the page still asks before it goes');
  canSave = true;
  assert.equal(await applyReadyUpdate({ reload }), 'going');
  assert.deepEqual(order, ['save', 'save', 'reload'], 'saved, then reloaded');
  assert.equal(unloadGuardArmed(), false, 'no "Leave site?" between the player and the update');
  // a game that went takes its part with it; another's release is not this one's
  const other = registerUpdateSave({ busy: () => true, save: () => true });
  release();
  assert.equal(await applyReadyUpdate({ reload }), 'held', 'the newest game\'s part stands');
  other();
  assert.equal(await applyReadyUpdate({ reload }), 'going', 'with no game in play (the front door) nothing is saved');
  assert.equal(reloads.length, 2);
});

test('the press waits on a save that lands later, but not for ever; a save that throws or is refused keeps the game', async () => {
  watchShellUpdates(fakeShell({ version: '0.0.740', manual: false, kind: 'game' }).shell);
  const { shell, asked } = fakeShell(null);
  let landed = null;
  registerUpdateSave({ busy: () => false, save: () => new Promise((resolve) => { landed = resolve; }) });
  const pressed = applyReadyUpdate({ shell, wait: 1_000 });
  assert.equal(await applyReadyUpdate({ shell }), 'none', 'a second press while the first saves does nothing');
  assert.equal(asked.apply, 0, 'not before the save lands');
  landed(true);
  assert.equal(await pressed, 'going');
  assert.equal(asked.apply, 1, 'the app puts it in place');
  registerUpdateSave({ busy: () => false, save: () => new Promise(() => {}) });
  assert.equal(await applyReadyUpdate({ shell, wait: 5 }), 'going', 'a save that never answers: the page\'s own leave keeps it');
  registerUpdateSave({ busy: () => false, save: async () => false });
  assert.equal(await applyReadyUpdate({ shell, wait: 1_000 }), 'unsaved');
  registerUpdateSave({ busy: () => false, save: () => { throw new Error('the slot is full'); } });
  assert.equal(await applyReadyUpdate({ shell }), 'unsaved');
  assert.equal(asked.apply, 2);
  // a shell older than the button's door: the update screen's restart, which applies every kind
  registerUpdateSave({ busy: () => false, save: () => true });
  const old = fakeShell(null, { restartForUpdate: true });
  assert.equal(await applyReadyUpdate({ shell: old.shell }), 'going');
  assert.equal(old.asked.restart, 1);
});

test('the plaque: drawn only while an update is ready, in place as the news comes, its words saying what a press does and why one did nothing', async () => {
  const home = globalThis.document.createElement('div');
  home.append(Object.assign(globalThis.document.createElement('button'), { className: 'px-profile' }));
  const view = showUpdatePlaque(home);
  assert.equal(home.querySelector('.px-update'), null, 'none while nothing is ready');
  watchShellUpdates(fakeShell({ version: '0.0.740', manual: false, kind: 'game' }).shell);
  const plaque = home.querySelector('.px-update');
  assert.ok(plaque, 'drawn when the news comes, the face not redrawn');
  assert.equal(plaque.tagName, 'BUTTON');
  assert.equal(plaque.querySelector('.px-updatename').textContent, 'Update');
  assert.equal(plaque.querySelector('.px-updateline').textContent, '0.0.740 is ready');
  assert.equal(plaque.title, 'Saves your game, then reloads it on the new version.');
  // a fight holds it, and the tooltip says why
  registerUpdateSave({ busy: () => true, save: () => true });
  plaque.click();
  await new Promise((resolve) => { setImmediate(resolve); });
  assert.equal(plaque.querySelector('.px-updateline').textContent, 'Not during a fight');
  assert.equal(plaque.title, updateRefusalTip('held'));
  assert.equal(plaque.disabled, false, 'pressed again after the fight');
  registerUpdateSave({ busy: () => false, save: () => false });
  plaque.click();
  await new Promise((resolve) => { setImmediate(resolve); });
  assert.equal(plaque.querySelector('.px-updateline').textContent, 'Cannot save here');
  assert.equal(plaque.title, updateRefusalTip('unsaved'));
  // a save still on its way: one press at a time, and the button back when the save is refused
  let landSave = () => {};
  registerUpdateSave({ busy: () => false, save: () => new Promise((resolve) => { landSave = resolve; }) });
  plaque.click();
  assert.equal(plaque.querySelector('.px-updateline').textContent, 'Saving');
  assert.equal(plaque.disabled, true, 'not pressed again while it saves');
  landSave(false);
  await new Promise((resolve) => { setImmediate(resolve); });
  assert.equal(plaque.querySelector('.px-updateline').textContent, 'Cannot save here');
  assert.equal(plaque.disabled, false);
  view.stop();
  // the site's build, and a code update's restart
  const site = { kind: 'page', version: null };
  assert.equal(updateReadyLine(site), 'New version ready');
  assert.equal(updateStatusLine('going', site), 'Reloading');
  const code = { kind: 'code', version: '0.0.741' };
  assert.equal(updateStatusLine('going', code), 'Restarting');
  assert.equal(updateTipText(code), 'Saves your game, then restarts the app on the new version.');
  assert.equal(updateStatusLine('going', { kind: 'installer', version: null }), 'Restarting');
  assert.equal(updateStatusLine('saving', site), 'Saving');
  assert.equal(updateRefusalTip('going'), null);
});

test('the plaque goes when the update does, is out of reach under a window, and a stopped face hears nothing more', () => {
  const home = globalThis.document.createElement('div');
  const timers = handTimers();
  let live = 'a-newer-build';
  watchLiveBuild({ ask: async () => live, own: 'this-build', timers });
  const covered = showUpdatePlaque(home, { inert: true });
  return timers.tick().then(async () => {
    assert.equal(home.querySelector('.px-update')?.getAttribute('inert'), '', 'a window over the face: out of reach as the marks are');
    live = 'this-build';
    await timers.tick();
    assert.equal(home.querySelector('.px-update'), null, 'a rollback takes it away');
    covered.stop();
    live = 'another-build';
    await timers.tick();
    assert.equal(home.querySelector('.px-update'), null, 'the face is gone: it draws nothing');
  });
});

test('the menu wears it: left of the profile on the front door, at the end of the marks over a game, inside the pause face, let go on every redraw', () => {
  watchShellUpdates(fakeShell({ version: '0.0.740', manual: false, kind: 'game' }).shell);
  const host = globalThis.document.createElement('div');
  const door = mountEnhancedMenu(host, { mode: 'boot', hooks: {}, onAction() {} });
  const plaque = host.querySelector('.px-update');
  assert.ok(plaque, 'on the front door');
  assert.equal(plaque.parentNode, host.querySelector('.px-home'), 'on the home itself, beside the profile mark');
  door.unmount();
  const paused = globalThis.document.createElement('div');
  const pause = mountEnhancedMenu(paused, { mode: 'pause', hooks: {}, onAction() {} });
  assert.ok(paused.querySelector('.px-update'), 'over a game');
  pause.unmount();
  const menu = read('src/ui/enhanced/enhancedMenu.js');
  assert.match(menu, /\n {2}home\.append\(profileMark\(\)\);\n {2}updateView = showUpdatePlaque\(home\);/, 'the door: beside the profile, no marks between');
  assert.match(menu, /updateView = showUpdatePlaque\(home, \{ chain: \[mark, envelope, laurel, gem\], inert: accountOpen \|\| timersOpen \|\| postOpen \|\| seasonOpen \|\| shopOpen \}\);/,
    'the pause face: after the gem, out of reach under each of its windows');
  assert.match(menu, /'\.px-win, \.px-clock, \.px-foot, \.px-profile, \.px-timersmark, \.px-postmark, \.px-seasonmark, \.px-shopmark, \.px-update'/, 'a press on it never resumes the game');
  assert.match(menu, /\n {2}stopTimers\(\);[^\n]*\n {2}stopUpdate\(\);[^\n]*\n {2}stopPost\(\);/, 'a redraw lets the last face\'s watch go');
  assert.match(menu, /\n {6}stopShop\(\);[^\n]*\n {6}stopUpdate\(\);/, 'and an unmount');
  assert.match(read('src/ui/enhanced/enhancedUpdate.js'), /anchorSeason\(plaque, chain, home\.querySelector\?\.\('\.px-profile'\), home, MARK_GAP, UPDATE_GAP\)/);
});

/** A rule's body in the skin, by its exact selector at the start of a line. */
function rule(sel, css = ENHANCED_CSS) {
  const match = css.match(new RegExp(`(?:^|\\n)\\s*${sel.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')} \\{([^}]*)\\}`));
  assert.ok(match, `${sel} is styled`);
  return match[1];
}
/** A length a rule declares, in px. */
function px(body, prop) {
  const match = body.match(new RegExp(`(?:^|[;{\\s])${prop}: (\\d+)px`));
  assert.ok(match, `${prop} is declared in px: ${body}`);
  return Number(match[1]);
}
/** The body of the one @media block whose condition is exactly `cond` and which holds `sel` at the start of a line. */
function mediaRule(cond, sel) {
  const starts = new RegExp(`(?:^|\\n)\\s*${sel.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')} \\{`);
  const blocks = [...ENHANCED_CSS.matchAll(/@media ([^{]+) \{\n([\s\S]*?)\n\}/g)].filter((m) => m[1] === cond && starts.test(m[2]));
  assert.equal(blocks.length, 1, `one @media ${cond} block styles ${sel}`);
  return rule(sel, `\n${blocks[0][2]}`);
}

test('the numbers: 14px clear of the profile, as tall as its portrait, the Plus frame, and the corners\' band while it stands', () => {
  assert.equal(PLAQUE_CLEAR, 14, 'the owner\'s gap between two framed plaques');
  assert.equal(UPDATE_GAP, PLAQUE_CLEAR + 2 * OUTSET, 'box to box, each frame reaching OUTSET past its box');
  assert.equal(UPDATE_GAP, 26);
  for (const list of [FRAME_ROLES.window, MOTION_WINDOWS, SMALL_WINDOWS]) assert.ok(list.includes('.px-update'), 'framed and unfolding as the profile is');
  const plaque = rule('.px-update');
  assert.equal(px(plaque, 'min-height'), px(rule('.px-portrait'), 'height'), 'as tall as the portrait on the door');
  assert.equal(px(rule('.px-over .px-update'), 'min-height'), px(rule('.px-over .px-portrait'), 'height'), 'and over a game');
  assert.equal(px(mediaRule('(max-width: 480px)', '.px-update'), 'min-height'), px(mediaRule('(max-width: 480px)', '.px-portrait'), 'height'), 'and on a phone');
  const lines = rule('.px-updatename, .px-updateline');
  const bound = px(lines, 'max-width');
  assert.equal(bound, 140, 'both lines bounded in px, the profile caption\'s bound');
  // the band: the profile's box from the right edge, the gap, the plaque at its widest, the frame
  const profile = rule('.px-profile');
  const profileBox = px(profile, 'right') + px(rule('.px-portrait'), 'width') + px(profile, 'gap') + 140;
  const plaqueBox = 2 * Number(plaque.match(/padding: 0 (\d+)px;/)[1]) + 2 * Number(plaque.match(/border: (\d+)px solid/)[1]) + bound;
  const reach = profileBox + UPDATE_GAP + plaqueBox + OUTSET;
  assert.equal(reach, 432);
  const wordmark = rule('.px-wordmark:has(.brand-logo)').match(/width: min\((\d+)px, (\d+(?:\.\d+)?)vw\);/);
  const edge = Number(wordmark[1]) + 2 * reach - 1;
  const band = mediaRule(`(min-width: 481px) and (max-width: ${edge}px)`, '.px-home:not(.px-over):has(> .px-update) > .px-stage:not(.px-acctstage)');
  const top = px(band, 'padding-top');
  assert.ok(top > px(plaque, 'top') + px(plaque, 'min-height') + OUTSET, `${top}px clears the plaque`);
  assert.doesNotMatch(band, /padding-bottom|padding: /, 'the door\'s foot reserve is its own');
  // a phone's pause face: under the profile on its own line, 14px clear, and the window below it
  const phone = mediaRule('(max-width: 480px)', '.px-over > .px-update');
  const profileTop = px(rule('.px-over .px-profile'), 'top');
  const portrait = px(rule('.px-over .px-portrait'), 'height');
  assert.equal(px(phone, 'top'), profileTop + portrait + OUTSET + PLAQUE_CLEAR + OUTSET);
  assert.equal(px(phone, 'right'), px(rule('.px-over .px-profile'), 'right'), 'under the profile, its right edge');
  const stage = mediaRule('(max-width: 480px)', '.px-over:has(> .px-update) > .px-stage:not(.px-acctstage):not(.px-timersstage)');
  assert.ok(px(stage, 'padding-top') > px(phone, 'top') + portrait + OUTSET, 'the pause window below it');
});

test('the row\'s anchor: each mark its gap from the one before, and the plaque at the end its own wider gap', () => {
  const box = (left, width) => ({
    getBoundingClientRect: () => ({ left, right: left + width, top: 0, width, height: 58 }),
    style: {},
    offsetHeight: 58,
  });
  const host = box(0, 1600);
  const profile = box(1400, 180);
  const hourglass = box(1330, 60);
  const plaque = box(1100, 140);
  const frame = globalThis.requestAnimationFrame;
  globalThis.requestAnimationFrame = (place) => place();
  try {
    anchorSeason(plaque, [hourglass], profile, host, 10, UPDATE_GAP)?.();
  } finally {
    globalThis.requestAnimationFrame = frame;
  }
  assert.equal(hourglass.style.right, `${1600 - 1400 + 10}px`, 'the marks keep their own gap');
  assert.equal(plaque.style.right, `${1600 - 1330 + UPDATE_GAP}px`, 'the plaque stands its gap from the last mark');
});

test('the app: the news names what putting it in place takes, and the page\'s door applies it - a reload for the game, a restart for the rest', () => {
  const main = read('app/main.cjs');
  const preload = read('app/preload.cjs');
  assert.match(preload, /\n {2}applyUpdate: \(\) => ipcRenderer\.send\('dagger:apply-update'\),\n/);
  assert.match(main, /gameWindow\.webContents\.send\('dagger:update-ready', payload\.manual \? payload : \{ \.\.\.payload, kind: readyKind\(\) \}\);/);
  assert.match(main, /const readyKind = \(\) => \(updateReady\?\.game \? \(updateReady\.code \? 'code' : 'game'\) : 'installer'\);/);
  assert.match(main, /function applyUpdate\(\) \{\n {2}if \(updateReady\?\.game && !updateReady\.code\) \{ reloadOntoUpdate\(\); return; \}\n {2}restartForUpdate\(\);\n\}/,
    'a version of the game reloads the page, as File > Restart to Update does; code, a swap or an installer restart');
  assert.match(main, /ipcMain\.on\('dagger:apply-update', \(e\) => \{\n {2}if \(gameWindow && !gameWindow\.isDestroyed\(\) && e\.sender === gameWindow\.webContents\) applyUpdate\(\);\n\}\);/,
    'the game\'s own window alone');
});
