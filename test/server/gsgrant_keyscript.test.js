// infra/realm/grant-key.sh, dry run: the game server's public half written into a keys file of the test's own, with
// chown and systemctl stood in for. A new half replaces the old and keeps every other line; the same half changes
// nothing; a line that is no key, a file it cannot read and a file that is not there each stop it with nothing changed.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, readdirSync, rmSync, chmodSync, existsSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { tmpdir } from 'node:os';

const SCRIPT = resolve('infra/realm/grant-key.sh');
const bash = spawnSync('bash', ['-c', 'command -v grep'], { encoding: 'utf8' });
const realGrep = bash.status === 0 ? bash.stdout.trim() : '';
const skip = process.platform === 'win32' || !realGrep ? 'needs bash' : false;
const half = (c) => `GS_GRANT_PUBLIC_KEY=${c.repeat(43)}`;

/** A dry run's room: the keys file, stand-ins for chown and systemctl, and (`grepFails`) a grep that cannot read. */
function room({ keys = 'A=1\n' + half('o') + '\nB=2\n', grepFails = false } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'grant-key-'));
  const bin = join(dir, 'bin');
  mkdirSync(bin);
  const stub = (name, body) => {
    writeFileSync(join(bin, name), `#!/bin/bash\n${body}\n`);
    chmodSync(join(bin, name), 0o755);
  };
  stub('chown', 'exit 0');
  stub('systemctl', `echo "$*" >> "${join(dir, 'systemctl.log')}"`);
  if (grepFails) stub('grep', `if [ "$1" = "-v" ]; then echo "grep: read error" >&2; exit 2; fi\nexec "${realGrep}" "$@"`);
  const file = join(dir, 'account.env');
  if (keys != null) writeFileSync(file, keys);
  const run = (input) =>
    spawnSync('bash', [SCRIPT], {
      input,
      encoding: 'utf8',
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}`, GRANT_KEYS_FILE: file },
    });
  const restarts = () => (existsSync(join(dir, 'systemctl.log')) ? readFileSync(join(dir, 'systemctl.log'), 'utf8') : '');
  const left = () => readdirSync(dir).filter((name) => name.startsWith('account.env.'));
  return { file, run, restarts, left, done: () => rmSync(dir, { recursive: true, force: true }) };
}

test('grant-key.sh: a new half replaces the old, every other line kept, and the account service restarts; the same half again changes nothing', { skip }, () => {
  const r = room();
  try {
    const first = r.run(`${half('N')}\n`);
    assert.equal(first.status, 0, first.stderr);
    assert.equal(readFileSync(r.file, 'utf8'), `A=1\nB=2\n${half('N')}\n`);
    assert.equal(r.restarts(), 'restart dfo-beta-accounts\n');
    assert.deepEqual(r.left(), [], 'no file of its own left behind');
    const again = r.run(`${half('N')}\n`);
    assert.equal(again.status, 0);
    assert.match(again.stdout, /has this grant key already/);
    assert.equal(r.restarts(), 'restart dfo-beta-accounts\n', 'no restart for nothing');
  } finally {
    r.done();
  }
  const only = room({ keys: `${half('o')}\n` });
  try {
    assert.equal(only.run(`${half('N')}\n`).status, 0, 'a file of the half alone keeps no other line, and that is no error');
    assert.equal(readFileSync(only.file, 'utf8'), `${half('N')}\n`);
  } finally {
    only.done();
  }
});

test('grant-key.sh: a line that is no key, a keys file it cannot read, or none, stops it with nothing changed', { skip }, () => {
  const r = room();
  const was = readFileSync(r.file, 'utf8');
  try {
    const junk = r.run('GS_GRANT_PUBLIC_KEY=short\n');
    assert.equal(junk.status, 1);
    assert.match(junk.stdout, /no grant key came in/);
    assert.equal(readFileSync(r.file, 'utf8'), was);
  } finally {
    r.done();
  }
  const unread = room({ grepFails: true });
  const before = readFileSync(unread.file, 'utf8');
  try {
    const failed = unread.run(`${half('N')}\n`);
    assert.equal(failed.status, 1, 'a read error is no empty file');
    assert.match(failed.stdout, /could not read .*: nothing changed/);
    assert.equal(readFileSync(unread.file, 'utf8'), before, 'never cut short');
    assert.deepEqual(unread.left(), []);
    assert.equal(unread.restarts(), '');
  } finally {
    unread.done();
  }
  const none = room({ keys: null });
  try {
    const missing = none.run(`${half('N')}\n`);
    assert.equal(missing.status, 1);
    assert.match(missing.stdout, /run vault-stack.sh first/);
  } finally {
    none.done();
  }
});
