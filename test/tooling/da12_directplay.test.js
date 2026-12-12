// The app opens the game, and the launcher only when it has something to ask: the first run's game files, a saved
// folder that is not whole, or a start that asks for it (File > Private Server restarts the app on its screen). The
// game's updates are told in the game and installed at quit, so a game manager watching the process never sees an
// install-and-reopen before play. The launcher answers a controller through the game's own front-door loop
// (src/ui/menu/menuPad.js), served to its page as the one module.
//
// The choice is pure (app/lib/launcherState.cjs directPlay) and driven here; the shell's wiring, the page and the
// packing are pinned by source.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { attachMenuPad } from '../../src/ui/menu/menuPad.js';
import { DESKTOP_STAGED } from '../../scripts/desktopRelease.mjs';

const require = createRequire(import.meta.url);
const L = require('../../app/lib/launcherState.cjs');
const rd = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');

test('the app opens the game unless the launcher has something to ask', () => {
  const exe = ['C:\Games\Daggerfall Online\Daggerfall Online.exe'];
  const play = [...exe, '--play'];
  assert.equal(L.PLAY_SWITCH, '--play');
  assert.equal(L.LAUNCHER_SWITCH, '--launcher');
  assert.equal(L.PRIVATE_SERVER_SWITCH, '--private-server');
  // a saved folder, to be judged before the game is built, with the switch or without it
  assert.equal(L.directPlay(exe, { arena2Path: 'D:\DAGGER\ARENA2' }), 'D:\DAGGER\ARENA2');
  assert.equal(L.directPlay(play, { arena2Path: 'D:\DAGGER\ARENA2' }), 'D:\DAGGER\ARENA2');
  // the game's own picker, chosen once and kept: the game, with no folder
  assert.equal(L.directPlay(exe, { arena2InGame: true }), '');
  // the first run - no folder, no choice - is the launcher's card, switch or not
  for (const argv of [exe, play]) {
    assert.equal(L.directPlay(argv, {}), null);
    assert.equal(L.directPlay(argv, { arena2Path: '' }), null);
    assert.equal(L.directPlay(argv, { arena2InGame: 'yes' }), null, 'only a real true');
    assert.equal(L.directPlay(argv, null), null);
  }
  // a start that asks for the launcher gets it, files or not
  assert.equal(L.directPlay([...exe, '--launcher'], { arena2Path: 'D:\DAGGER\ARENA2' }), null);
  assert.equal(L.directPlay([...exe, '--private-server'], { arena2InGame: true }), null);
  assert.equal(L.directPlay([...play, '--private-server'], { arena2InGame: true }), null);
  // a realm's copy keeps its launcher, which signs the player in, unless it is started with --play
  assert.equal(L.directPlay(exe, { arena2InGame: true }, { realm: true }), null);
  assert.equal(L.directPlay(play, { arena2InGame: true }, { realm: true }), '');
  // a dev launch (`electron .`) reads the same
  assert.equal(L.directPlay(['electron', '.'], { arena2InGame: true }), '');
  assert.equal(L.directPlay(null, { arena2InGame: true }), null);
});

test('the launcher screen a start asks for, and the arguments a restart starts on', () => {
  assert.equal(L.launcherScreenOf(['app.exe', '--private-server']), 'private');
  assert.equal(L.launcherScreenOf(['app.exe', '--launcher']), null);
  assert.equal(L.launcherScreenOf(null), null);
  // one first-window switch: the restart's own replaces the start's, and every other argument is kept
  assert.deepEqual(L.argsForFirstWindow(['app.exe', '--private-server', '--updated'], '--play'), ['--updated', '--play']);
  assert.deepEqual(L.argsForFirstWindow(['electron', '.', '--play'], '--private-server'), ['.', '--private-server']);
  assert.deepEqual(L.argsForFirstWindow(['app.exe', '--launcher', '--play'], '--play'), ['--play']);
  // the launcher's state carries the screen to its page, and reads nothing else as one
  const stateOpenOn = (openOn) => L.initialState({ current: '0.1.1', transport: 'updater', checkEnabled: false, arena2Dir: '/a', openOn });
  assert.equal(L.viewOf(stateOpenOn('private')).openOn, 'private');
  assert.equal(L.viewOf(stateOpenOn(null)).openOn, null);
  assert.equal(L.viewOf(stateOpenOn('settings')).openOn, null);
  assert.equal(L.reduce(stateOpenOn('private'), { type: 'check-none' }).openOn, 'private', "kept through the launcher's events");
});

test('the shell - the first window chosen at boot, the folder judged first, the update check the game\'s', () => {
  const main = rd('app/main.cjs');
  const ready = main.slice(main.indexOf('app.whenReady().then('), main.indexOf("app.on('window-all-closed'"));
  assert.match(ready, /\n {2}openFirstWindow\(\);\n/);
  assert.match(ready, /function openFirstWindow\(\) \{\s*const direct = directPlay\(process\.argv, loadConfig\(\), \{ realm: !!REALM \}\);\s*if \(direct === null\) runLauncher\(\{ screen: launcherScreenOf\(process\.argv\) \}\);\s*else runDirect\(direct\);\s*\}/);
  // a dock click while the direct start judges its folder does not open a second window beside the game
  assert.match(ready, /app\.on\('activate', \(\) => \{ if \(BrowserWindow\.getAllWindows\(\)\.length === 0 && !directStarting\) openFirstWindow\(\); \}\);/);
  const run = main.slice(main.indexOf('async function runDirect('), main.indexOf('// The launcher\'s two words.'));
  // the saved folder judged in a process of its own (R2-D1), and one that is not whole opens the launcher
  assert.match(run, /const r = folderAnswer\(await askArena2\(\{ op: 'judge', dir \}, \{ deadline: JUDGE_DEADLINE_MS \}\)\);\s*if \(!r\.dir\) \{ runLauncher\(\); return; \}\s*setArena2\(r\.dir\);/);
  assert.match(run, /\} else setArena2\(null\);/);
  // the version played kept, as Play keeps it (the launcher's NEW marks)
  // PIN MOVED: DA13 - the GAME's version, which the channel moves past the install's own (gameVersion)
  assert.match(run, /saveConfig\(\{ \.\.\.loadConfig\(\), lastPlayed: gameVersion\(\) \}\);\s*(\/\/[^\n]*\n\s*)*createWindow\(\)\.catch\(\(\) => \{\}\);/);
  // AUDIT DA12: the window stands from createWindow's first line - why the check need not wait on its load
  const cw = main.slice(main.indexOf('async function createWindow('));
  assert.match(cw, /^async function createWindow\(\{ onShown = null \} = \{\}\) \{\n  const win = new BrowserWindow\(\{/);
  assert.match(run, /\} finally \{ directStarting = false; \}/);
  // the check the launcher would have run, inside the same gates - its answer the game's, installed at quit
  // PIN MOVED: DA13 - the game's own channel first, and the installer's path, quietly, for what it cannot carry
  assert.match(run, /if \(!updateChecksEnabled\(\)\) return;\s*(\/\/[^\n]*\n\s*)*askGame\(\)\.then\(\(g\) => \{ if \(g === 'installer'\) askInstaller\(\); \}\);\s*startRechecks\(\);/);
  assert.match(main.slice(main.indexOf('function askInstaller()')), /^function askInstaller\(\) \{\s*if \(currentUpdateTransport\(\) === 'updater'\) askUpdater\(\)\.catch\(\(\) => \{\}\);\s*else noticeCheck\(\)\.then\(tellNotice, \(\) => \{\}\);\s*\}/);
  assert.match(main, /au\.autoInstallOnAppQuit = true;/, 'an update found while playing installs at quit - no reopen for a game manager to lose');
  assert.doesNotMatch(run, /installNow|quitAndInstall/, 'never an install before play');
});

test("File > Private Server: the game closes through the unload guard, and the app starts again on the launcher's screen", () => {
  const main = rd('app/main.cjs');
  assert.match(main, /\.\.\.\(REALM \|\| priv \? \[\] : \[\{ label: 'Private Server\.\.\.', click: \(\) => openPrivateServer\(\) \}\]\),/);
  const open = main.slice(main.indexOf('function openPrivateServer()'), main.indexOf('function restartIntoPrivateServer()'));
  assert.match(open, /if \(launcher\) \{ launcher\.win\.focus\(\); return; \}/, 'with the launcher open, its own Private server button is one click away');
  assert.match(open, /restartOnPrivateServer = true;\s*gameWindow\.close\(\);/);
  const restart = main.slice(main.indexOf('function restartIntoPrivateServer()'));
  assert.match(restart, /^function restartIntoPrivateServer\(\) \{\s*restartOnPrivateServer = false;\s*app\.relaunch\(relaunchOptions\(argsForFirstWindow\(process\.argv, PRIVATE_SERVER_SWITCH\)\)\);\s*app\.quit\(\);\s*\}/);
  // the restart waits until the window is gone, and Stay calls it off
  const created = main.slice(main.indexOf('async function createWindow('));
  assert.match(created, /win\.on\('closed', \(\) => \{ if \(restartOnPrivateServer\) restartIntoPrivateServer\(\); \}\);/);
  assert.match(created, /if \(leaves\(choice\)\) e\.preventDefault\(\);\s*else restartOnPrivateServer = false;/);
  // the launcher's page shows the screen the start asked for once its front page is up, and only once
  const page = rd('app/launcher/launcher.js');
  assert.match(page, /if \(v\.openOn && !openOnShown && v\.panel === 'news'\) \{\s*openOnShown = true;\s*show\(v\.openOn\);\s*\}/);
});

test('DA12: the launcher answers a controller - the game\'s own pad loop, one module, packed beside the page', () => {
  const html = rd('app/launcher/index.html');
  assert.match(html, /<script src="launcher\.js"><\/script>\s*<script type="module" src="pad\.js"><\/script>/);
  const pad = rd('app/launcher/pad.js');
  assert.match(pad, /^import \{ attachMenuPad \} from '\.\/menuPad\.js';$/m);
  assert.match(pad, /^attachMenuPad\(\{ focusStyle: false \}\);$/m, 'the page\'s CSP refuses a style written by script');
  // served by its one name: packed beside the page, the source tree's own unpacked
  const main = rd('app/main.cjs');
  assert.match(main, /const MENU_PAD = app\.isPackaged \? path\.join\(LAUNCHER_DIR, 'menuPad\.js'\) : path\.join\(__dirname, '\.\.', 'src', 'ui', 'menu', 'menuPad\.js'\);/);
  assert.match(main, /const p = parts\.length === 1 && parts\[0\] === 'menuPad\.js'\s*\? MENU_PAD/);
  const build = JSON.parse(rd('app/package.json')).build;
  assert.ok(build.files.includes('launcher/**'), 'packed beside the page');
  assert.ok(DESKTOP_STAGED.some((s) => s.from === 'src/ui/menu/menuPad.js' && s.to === 'app/launcher/menuPad.js'), 'copied there from the menu\'s own folder');
  // the pad's focus is drawn by the page's own stylesheet
  const css = rd('app/launcher/launcher.css');
  for (const sel of ['.plaque.pad-focus', '.play:not(:disabled).pad-focus', '.link.pad-focus', '.check input.pad-focus', '.feed.pad-focus']) {
    assert.ok(css.includes(sel), `${sel} is drawn`);
  }
});

test('DA12: focusStyle false writes no style into the page - the default still does', () => {
  const made = [];
  const doc = {
    defaultView: { requestAnimationFrame: () => 1, cancelAnimationFrame: () => {}, performance: { now: () => 0 } },
    head: { append: (e) => made.push(e) },
    createElement: (tag) => ({ tag, remove() {} }),
    querySelector: () => null,
  };
  attachMenuPad({ doc, getPads: () => [], focusStyle: false })();
  assert.deepEqual(made, []);
  attachMenuPad({ doc, getPads: () => [] })();
  assert.equal(made.length, 1);
  assert.equal(made[0].tag, 'style');
});
