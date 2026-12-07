// tools/fetch-data.sh downloads the freeware game files and unpacks arena2/. It unpacks the zip only when its SHA-256
// is the one the script records, and deletes any other file it got. Each case runs the script with a curl and an unzip
// that record their calls and fetch nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { delimiter, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const FETCH = fileURLToPath(new URL('../../tools/fetch-data.sh', import.meta.url));
const SCRIPT = readFileSync(FETCH, 'utf8');
const RECORDED_SUM = /^ZIP_SHA256=([0-9a-f]{64})$/m.exec(SCRIPT)?.[1];
const shMissing = spawnSync('sh', ['-c', 'exit 0']).status !== 0 && 'no sh here';
const PATH_KEY = Object.keys(process.env).find((name) => name.toUpperCase() === 'PATH') ?? 'PATH';
const forwardSlashes = (path) => path.replace(/\\/g, '/');

const STAND_INS = {
  curl: '#!/bin/sh\necho "curl $*" >> "$CALL_LOG"\nwhile [ $# -gt 0 ]; do [ "$1" = -o ] && printf "%s" "$DOWNLOAD" > "$2"; shift; done\n',
  unzip: '#!/bin/sh\necho "unzip $*" >> "$CALL_LOG"\nmkdir -p arena2\n',
};

/**
 * Runs fetch-data.sh into a new folder, where curl "downloads" `download`. With `sumAsRecorded`, sha256sum answers the
 * recorded sum, standing in for the real zip.
 * @param {{ download?: string, sumAsRecorded?: boolean, setUp?: (destination: string) => void }} [options]
 */
function runFetch({ download = '<html>not the zip</html>', sumAsRecorded = false, setUp = () => {} } = {}) {
  const root = mkdtempSync(join(tmpdir(), 'dfo-fetch-'));
  const bin = join(root, 'bin');
  const destination = join(root, 'dfdata');
  mkdirSync(bin);
  mkdirSync(destination);
  const standIns = sumAsRecorded ? { ...STAND_INS, sha256sum: `#!/bin/sh\necho "${RECORDED_SUM}  $1"\n` } : STAND_INS;
  for (const [name, text] of Object.entries(standIns)) {
    writeFileSync(join(bin, name), text);
    chmodSync(join(bin, name), 0o755);
  }
  setUp(destination);
  const callLog = join(root, 'calls.log');
  const environment = { ...process.env, [PATH_KEY]: `${bin}${delimiter}${process.env[PATH_KEY]}`, CALL_LOG: forwardSlashes(callLog), DOWNLOAD: download };
  const run = spawnSync('sh', [forwardSlashes(FETCH), forwardSlashes(destination)], { env: environment, encoding: 'utf8' });
  const calls = existsSync(callLog) ? readFileSync(callLog, 'utf8').trim().split('\n') : [];
  return { status: run.status, stderr: run.stderr, calls, root, destination };
}

test('the recorded sum is a whole SHA-256, and curl fails on an HTTP error rather than saving the error page', () => {
  assert.match(RECORDED_SUM ?? '', /^[0-9a-f]{64}$/);
  assert.match(SCRIPT, /^ {2}curl -fsSL -o gamefiles\.zip "https:\/\/drive\.usercontent\.google\.com\/download\?id=[^"]+"$/m);
});

test('a download that is not the recorded zip is deleted, and nothing is unpacked', { skip: shMissing }, (t) => {
  const run = runFetch();
  t.after(() => rmSync(run.root, { recursive: true, force: true }));
  assert.equal(run.status, 1);
  assert.match(run.stderr, /gamefiles\.zip is not the expected file \(SHA-256 [0-9a-f]{64}\)\. It was deleted, and nothing was unpacked\./);
  assert.equal(existsSync(join(run.destination, 'gamefiles.zip')), false);
  assert.equal(existsSync(join(run.destination, 'arena2')), false);
  assert.deepEqual(run.calls.map((call) => call.split(' ')[0]), ['curl']);
});

test('the recorded zip is unpacked', { skip: shMissing }, (t) => {
  const run = runFetch({ sumAsRecorded: true });
  t.after(() => rmSync(run.root, { recursive: true, force: true }));
  assert.equal(run.status, 0, run.stderr);
  assert.deepEqual(run.calls.slice(1), ['unzip -q gamefiles.zip arena2/*']);
});

test('an arena2 already there is used as it is, and nothing is downloaded', { skip: shMissing }, (t) => {
  const run = runFetch({ setUp: (destination) => mkdirSync(join(destination, 'arena2')) });
  t.after(() => rmSync(run.root, { recursive: true, force: true }));
  assert.equal(run.status, 0, run.stderr);
  assert.deepEqual(run.calls, []);
});
