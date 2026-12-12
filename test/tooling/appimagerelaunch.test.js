// A restart of the app on Linux starts its AppImage file again, never the binary inside the folder the AppImage made:
// that folder goes when the app quits, and the binary crashed as its files went. Every restart takes its options from
// the one rule in app/lib/relaunch.cjs.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const { EXTRACT_AND_RUN_SWITCH, relaunchOptions } = require('../../app/lib/relaunch.cjs');

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');

const APPIMAGE_FILE = '/home/player/Games/Daggerfall-Online-linux-x86_64.AppImage';
const MOUNTED_BINARY = '/tmp/.mount_DaggerAbC123/daggerfall-js-app';
const UNPACKED_BINARY = '/tmp/appimage_extracted_0f1e2d3c4b5a69788796a5b4c3d2e1f0/daggerfall-js-app';

test('a copy that is not an AppImage starts its own executable again', () => {
  assert.deepEqual(relaunchOptions(['--private-server'], { env: {}, execPath: 'C:\\Games\\Daggerfall Online.exe' }), {
    args: ['--private-server'],
  });
  assert.deepEqual(relaunchOptions(['--play'], { env: { APPIMAGE: '' }, execPath: MOUNTED_BINARY }), { args: ['--play'] });
});

test('a mounted AppImage starts the AppImage file, with the same arguments', () => {
  const args = ['--private-server'];
  const options = relaunchOptions(args, { env: { APPIMAGE: APPIMAGE_FILE }, execPath: MOUNTED_BINARY });
  assert.deepEqual(options, { execPath: APPIMAGE_FILE, args: ['--private-server'] });
  assert.deepEqual(args, ['--private-server'], 'the arguments handed in are not changed');
});

test('an unpacked AppImage starts the AppImage file unpacked again, its switch first', () => {
  const options = relaunchOptions(['--play'], { env: { APPIMAGE: APPIMAGE_FILE }, execPath: UNPACKED_BINARY });
  assert.equal(EXTRACT_AND_RUN_SWITCH, '--appimage-extract-and-run');
  assert.deepEqual(options, { execPath: APPIMAGE_FILE, args: [EXTRACT_AND_RUN_SWITCH, '--play'] });
});

test('every restart in the shell and the loader takes its options from the one rule', () => {
  for (const file of ['app/main.cjs', 'app/lib/shellStart.cjs']) {
    const source = read(file);
    const restarts = source.match(/app\.relaunch\([^\n]*/g) ?? [];
    assert.ok(restarts.length > 0, `${file} restarts the app`);
    for (const restart of restarts) assert.match(restart, /^app\.relaunch\(relaunchOptions\(/, `${file}: ${restart}`);
    assert.match(source, /const \{ relaunchOptions \} = require\('\.\/(?:lib\/)?relaunch\.cjs'\);/);
  }
  assert.equal(read('app/main.cjs').match(/app\.relaunch\(/g)?.length, 4, 'the realm\'s Graphics, an update, the launcher\'s Restart, File > Private Server');
});
