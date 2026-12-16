// UPDATE-SWAP (2026-10-30): the Mac app and the Windows portable exe cannot
// install, so they download their own file from the release and swap it in once they have quit (app/lib/selfSwap.cjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const { swapPlan, swapScript, swapStarterVbs, shq, cmdq } = require('../../app/lib/selfSwap.cjs');
const yes = () => true;
const no = () => false;

test('UPDATE-SWAP: who swaps - the portable exe and a Mac app in a folder it can write; never the disk image, a translocated copy, or a folder it cannot', () => {
  const portable = swapPlan({ platform: 'win32', packaged: true, portableFile: 'C:\\Games\\Daggerfall-Online-win-x64-portable.exe', execPath: 'C:\\x\\a.exe', file: 'Daggerfall-Online-win-x64-portable.exe', writable: yes });
  assert.deepEqual(portable, { kind: 'portable', target: 'C:\\Games\\Daggerfall-Online-win-x64-portable.exe', staged: 'C:\\Games\\Daggerfall-Online-win-x64-portable.exe.new' });
  assert.equal(swapPlan({ platform: 'win32', packaged: true, portableFile: 'C:\\Games\\p.exe', execPath: '', file: 'Daggerfall-Online-win-x64-portable.exe', writable: no }).kind, null);
  assert.equal(swapPlan({ platform: 'win32', packaged: true, execPath: 'C:\\Program Files\\Daggerfall Online\\Daggerfall Online.exe', file: 'Daggerfall-Online-win-x64-setup.exe', writable: yes }).kind, null, 'an installed copy installs');
  const exec = '/Applications/Daggerfall Online.app/Contents/MacOS/Daggerfall Online';
  assert.deepEqual(swapPlan({ platform: 'darwin', packaged: true, execPath: exec, file: 'Daggerfall-Online-mac-arm64.dmg', writable: yes }),
    { kind: 'mac', bundle: '/Applications/Daggerfall Online.app', staged: '/Applications/.Daggerfall Online.app.new' });
  assert.equal(swapPlan({ platform: 'darwin', packaged: true, execPath: '/Volumes/Daggerfall Online/Daggerfall Online.app/Contents/MacOS/Daggerfall Online', file: 'Daggerfall-Online-mac-arm64.dmg', writable: yes }).kind, null, 'run from the disk image');
  assert.equal(swapPlan({ platform: 'darwin', packaged: true, execPath: '/private/var/folders/x/AppTranslocation/1/d/Daggerfall Online.app/Contents/MacOS/Daggerfall Online', file: 'Daggerfall-Online-mac-arm64.dmg', writable: yes }).kind, null, 'translocated');
  assert.equal(swapPlan({ platform: 'darwin', packaged: true, execPath: exec, file: 'Daggerfall-Online-mac-arm64.dmg', writable: no }).kind, null);
  assert.equal(swapPlan({ platform: 'darwin', packaged: false, execPath: exec, file: 'x.dmg', writable: yes }).kind, null);
  assert.equal(swapPlan({ platform: 'linux', packaged: true, execPath: '/opt/x', file: 'x.AppImage', writable: yes }).kind, null);
});

test('UPDATE-SWAP: the scripts wait for the app to end, keep the old copy until the new one is in place, and start it straight into the game', () => {
  const win = swapScript({ kind: 'portable', target: 'C:\\Games\\100%\\p.exe', staged: 'C:\\Games\\100%\\p.exe.new' }, { pid: 42, relaunch: true, args: ['--play'] });
  assert.match(win, /tasklist \/FI "PID eq 42"/);
  assert.match(win, /move \/y "C:\\Games\\100%%\\p\.exe\.new" "C:\\Games\\100%%\\p\.exe"/, 'a percent sign is doubled');
  assert.match(win, /if %tries% geq 60 goto done/, 'the move is tried for a minute');
  assert.doesNotMatch(win, /timeout/, 'timeout quits at once with no console input, so its waits were no wait');
  assert.equal(win.match(/ping -n 2 127\.0\.0\.1 >nul/g).length, 2, 'both waits are a second, by ping');
  assert.match(win, /start "" "C:\\Games\\100%%\\p\.exe" "--play"/);
  assert.match(swapScript({ kind: 'portable', target: 'C:\\p.exe', staged: 'C:\\p.exe.new' }, { pid: 42, relaunch: false }), /rem no restart/);
  const mac = swapScript({ kind: 'mac', bundle: "/Applications/Player's Daggerfall Online.app", staged: "/Applications/.Player's Daggerfall Online.app.new" }, { pid: 7, relaunch: true, args: ['--play'] });
  assert.match(mac, /while kill -0 7 2>\/dev\/null; do sleep 1; done/);
  assert.ok(mac.includes(`if mv ${shq("/Applications/Player's Daggerfall Online.app")} ${shq("/Applications/Player's Daggerfall Online.app.old")}; then`));
  assert.ok(mac.includes(`else mv ${shq("/Applications/Player's Daggerfall Online.app.old")} ${shq("/Applications/Player's Daggerfall Online.app")}; fi`), 'put back if the move fails');
  assert.ok(mac.includes(`open -n ${shq("/Applications/Player's Daggerfall Online.app")} --args '--play'`));
  assert.equal(shq("a'b"), `'a'\\''b'`);
  assert.equal(cmdq('a%b'), '"a%%b"');
  assert.throws(() => swapScript({ kind: 'mac', bundle: '/a.app', staged: '/b' }, { pid: 0, relaunch: false }));
});

test('UPDATE-SWAP: the wiring - a notice starts the swap, the game is told it can restart, and the script starts only once the quit is sure', () => {
  const main = readFileSync(new URL('../../app/main.cjs', import.meta.url), 'utf8');
  const notice = main.slice(main.indexOf('async function noticeCheck()'), main.indexOf('/** AUDIT INSTALL L2-6'));
  // the download is held to the size and sha256 the release's signed statement lists, never to what the host says
  assert.match(notice, /if \(!statement\) return null;[\s\S]*startSwap\(version, latest, statement\);/, 'a release whose statement fails is never swapped in');
  const swap = main.slice(main.indexOf('function startSwap('), main.indexOf('/** AUDIT INSTALL L2-6'));
  assert.match(swap, /const signed = latest\.assetName \? statement\.files\.get\(latest\.assetName\) : null;\s*if \(!plan\.kind \|\| !signed \|\| !latest\.download\) return;/,
    'a file the statement does not list is never downloaded');
  assert.match(swap, /await downloadChecked\(latest\.download, plan\.kind === 'portable' \? plan\.staged : dest, signed\);/);
  assert.match(main, /if \(swapping\(r\.version\)\) return;/, 'no download-it line while the copy updates itself');
  assert.match(main, /updateReady = \{ version, told: false, swap: plan \};\s*updateReady\.told = tellGame\(\{ version, manual: false \}\);/);
  assert.match(main, /if \(updateReady\?\.swap\) \{ restartingForUpdate = true; quitForSwap\(\); return; \}/, 'the update screen\'s end');
  assert.match(main, /app\.on\('will-quit', \(\) => \{\s*const plan = updateReady\?\.swap;/, 'at will-quit: a quit called off swaps nothing');
  assert.match(main, /if \(size !== check\.size\) throw/);
  assert.match(main, /if \(hash\.digest\('hex'\) !== check\.sha256\) throw/, 'the sha256 is always checked: every signed file lists one');
});

test('UPDATE-SWAP-HIDDEN: the Windows script starts in one hidden console, and its starter deletes itself', () => {
  const vbs = swapStarterVbs('C:\\Users\\A B\\Temp\\daggerfall-online-swap-42.cmd');
  assert.ok(vbs.includes('.Run "cmd.exe /d /c ""C:\\Users\\A B\\Temp\\daggerfall-online-swap-42.cmd""", 0, False'), 'window style 0, not waited on');
  assert.ok(vbs.includes('DeleteFile WScript.ScriptFullName'));
  assert.throws(() => swapStarterVbs('C:\\a"b.cmd'));
});
