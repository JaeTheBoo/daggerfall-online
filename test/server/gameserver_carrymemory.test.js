// Each character's carries kept over a stop of the game server (game-server/src/carryMemory.js): written once as the
// stop leaves, after every seat handed its carries back, and read once at the next start, which deletes the file so a
// crash later brings back nothing stale. Through two real room workers, and a torn file that starts clean.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { readCarries, writeCarries, CARRY_FILE } from '../../game-server/src/carryMemory.js';
import { carryKeyOf } from '../../game-server/src/seatEvents.js';
import { createRoomPool } from '../../game-server/src/pool.js';

const CI = `r${'d'.repeat(20)}`;
const WHO = { s: 'acct-bea', n: 'Bea', rc: 1, ci: CI };
const KEY = carryKeyOf(WHO.s, CI);
const folder = (t) => {
  const dir = mkdtempSync(join(tmpdir(), 'gs-carrymem-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  return dir;
};

test('carry memory: what the stop writes the start reads, once; a torn line is left out with one line, and a missing file is none', (t) => {
  const dir = folder(t);
  const lines = [];
  const log = (l) => lines.push(l);
  const a = { runS: 1.5, swing: { n: 3, at: 1_700_000_000_000 }, foes: [{ n: 4, health: 9, at: 1_700_000_000_000 }] };
  assert.equal(writeCarries(dir, [[KEY, a], ['nobody', null], ['k2', { runS: 0 }]], { log }), 2, 'one with no carries is not written');
  assert.deepEqual([...readCarries(dir, { log })], [[KEY, a], ['k2', { runS: 0 }]]);
  assert.equal(existsSync(join(dir, CARRY_FILE)), false, 'the start deletes the file it read');
  assert.equal(readCarries(dir, { log }).size, 0, 'so a crash later reads none');
  writeFileSync(join(dir, CARRY_FILE), `${JSON.stringify({ k: KEY, d: a })}\nnot json\n${JSON.stringify({ k: 'x', d: [1] })}\n{"k":"y","d":{"ru`);
  assert.deepEqual([...readCarries(dir, { log })], [[KEY, a]]);
  assert.deepEqual(lines, [
    `carry memory: 2 characters' carries kept from the last run, in ${dir}`,
    `carry memory: 0 characters' carries kept from the last run, in ${dir}`,
    `carry memory: 1 characters' carries kept from the last run, 3 lines that did not read left out, in ${dir}`,
  ]);
  // a disk that refuses the write is one line, and nothing half written stands
  const broken = {
    mkdirSync: () => {},
    openSync: () => 7,
    writeSync: () => {
      throw new Error('full');
    },
    closeSync: () => {},
    fsyncSync: () => {},
    renameSync: () => assert.fail('not put in place'),
  };
  assert.equal(writeCarries(dir, [[KEY, a]], { log, fs: /** @type {any} */ (broken) }), 0);
  assert.match(lines.at(-1), /^carry memory: .* could not be written \(full\); no carries kept$/);
});

test('carry memory: through two real room workers, the carries a seat handed back before the stop are its character\'s after the start; with no memory they are none', async (t) => {
  const places = folder(t);
  const memory = folder(t);
  const until = async (ok) => {
    for (let i = 0; i < 1000 && !ok(); i++) await new Promise((resolve) => setTimeout(resolve, 10));
    assert.ok(ok());
  };
  const sit = async (pool) => {
    let closed = false;
    const seat = pool.join({ ws: { close: () => (closed = true) }, room: 'dungeon:m9999901', who: WHO, hello: { tok: 't' } });
    // a room with no walls closes its seat; the socket's close leaves
    await until(() => closed);
    seat.leave();
  };
  const lines = [];
  const first = createRoomPool({ count: 2, setup: { places, memory }, log: (l) => lines.push(l), reportMs: 1e9, onEvent: () => {} });
  await sit(first);
  await until(() => first.carryOf(KEY) !== null);
  const kept = first.carryOf(KEY);
  await first.close();
  assert.ok(existsSync(join(memory, CARRY_FILE)), 'the stop wrote them');
  assert.equal(JSON.parse(readFileSync(join(memory, CARRY_FILE), 'utf8').trim()).k, KEY);
  const again = createRoomPool({ count: 2, setup: { places, memory }, log: (l) => lines.push(l), reportMs: 1e9, onEvent: () => {} });
  t.after(() => again.close());
  assert.deepEqual(again.carryOf(KEY), JSON.parse(JSON.stringify(kept)), 'the same carries, as the last seat handed them back');
  assert.ok(lines.includes(`carry memory: 1 characters' carries kept from the last run, in ${memory}`));
  // a seat of the new run goes on from them
  await sit(again);
  await until(() => again.carryOf(KEY) !== kept);
  assert.ok(Math.abs(again.carryOf(KEY).swing.at - kept.swing.at) < 1, 'its swing bucket\'s time is the one it left with');
  const bare = createRoomPool({ count: 1, setup: { places }, log: () => {}, reportMs: 1e9, onEvent: () => {} });
  t.after(() => bare.close());
  assert.equal(bare.carryOf(KEY), null, 'with no memory a start knows none');
});
