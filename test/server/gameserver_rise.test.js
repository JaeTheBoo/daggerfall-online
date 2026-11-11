// A character that dies in a dungeon the game server runs and rises where it fell - the starting dungeon's own
// respawn, an ally's raising - is in the fight again on the server's count (game-server/src/seatVitals.js _rise), on
// the word of its client's reports (src/scenes/gsVitalsHost.js). Without it the seat stayed out of the fight for
// good: no foe hunted it, and its blows and takes were refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { RoomVitals, VIT_RISE_MS } from '../../game-server/src/seatVitals.js';
import { stockSheet } from '../../game-server/src/character.js';
import { readGsVit, GS_VIT_REPORT_MS, GS_RISE_SAY_MS } from '../../src/net/gsWire.js';
import { respawnHealth } from '../../src/systems/deathRespawn.js';
import { createGsVitalsHost } from '../../src/scenes/gsVitalsHost.js';

function roomOf(mode = 'enforce') {
  const lines = [];
  const room = { log: (line) => lines.push(line), key: 'dungeon:test', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
  room.vitals = new RoomVitals(room, { mode });
  return { vitals: room.vitals, lines };
}
function seatOf() {
  const sheet = Object.assign(stockSheet(), { level: 5, maxHealth: 100, health: 100, items: [] });
  const sent = [];
  return { account: 'acct-a', ci: 'r1', name: 'acct-a', rid: 'relay0001', sheet, sheetFrom: 'record', level: 5, sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
}
const vit = (n, w, h, extra = {}) => ({ n, w, h, hm: 100, m: null, mm: null, f: null, fm: null, u: [], g: [], ...extra });

test('rise: a dead count whose client says it rose where it fell is in the fight again at half its maximum, not before the wait, and only on that word', () => {
  const { vitals, lines } = roomOf();
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 100), 0);
  vitals.report(seat, vit(2, 0, 0), 1000);
  assert.deepEqual([seat.vitals.dead, vitals.out(seat), vitals.refuses(seat, 'blow')], [true, true, true], 'dead on its own word, and out of the fight');
  assert.deepEqual(vitals.report(seat, vit(3, 0, 50), 2000), { dead: true }, 'a report that does not say so leaves it dead');
  assert.deepEqual(vitals.report(seat, vit(4, 0, 50, { rz: true }), 1000 + VIT_RISE_MS - 1), { dead: true }, 'nor one inside the wait');
  assert.equal(seat.vitals.dead, true);
  assert.deepEqual(vitals.report(seat, vit(5, 0, 50), 1000 + VIT_RISE_MS), { dead: true }, 'nor, past the wait, one that does not say it rose');
  const said = vitals.report(seat, vit(6, 0, 50, { rz: true }), 1000 + VIT_RISE_MS);
  assert.deepEqual([seat.vitals.dead, vitals.out(seat), vitals.refuses(seat, 'blow')], [false, false, false], 'in the fight again');
  assert.deepEqual(said, { hp: respawnHealth(100) }, 'at half its maximum');
  assert.equal(seat.vitals.rose, 1);
  assert.ok(lines.some((line) => line.includes('rose where it fell, at 50 health')), lines.join('\n'));
  // its first report is held to that half, as a seat that joins again after its death
  const { vitals: other } = roomOf();
  const high = seatOf();
  other.join(high, { vt: true, signed: 5 }, 0);
  other.report(high, vit(1, 0, 100), 0);
  other.report(high, vit(2, 0, 0), 1000);
  assert.deepEqual(other.report(high, vit(3, 0, 100, { rz: true }), 1000 + VIT_RISE_MS), { hp: respawnHealth(100) }, 'a client that says it rose whole is held to the half');
  // a living count that says it rose is as it was
  const live = seatOf();
  const { vitals: third } = roomOf();
  third.join(live, { vt: true, signed: 5 }, 0);
  third.report(live, vit(1, 0, 80), 0);
  assert.deepEqual(third.report(live, vit(2, 0, 80, { rz: true }), 5000), { hp: 80 });
  assert.equal(live.vitals.rose, 0);
});

test('rise wire: a report may say it rose, by a one and nothing else', () => {
  const frame = { t: 'vit', n: 1, w: 0, h: 50, hm: 100 };
  assert.equal(readGsVit(frame).rz, undefined);
  assert.equal(readGsVit({ ...frame, rz: 1 }).rz, true);
  for (const bad of [0, 2, true, '1']) assert.equal(readGsVit({ ...frame, rz: bad }), null, JSON.stringify(bad));
});

test('rise, the page: a player whose health comes back from nought says it rose in every report for a while, at the reports\' pace, and no other report says it', () => {
  const entity = { health: 60, maxHealth: 100, magicka: 0, maxMagicka: 0, fatigue: 0, stats: {} };
  const sent = [];
  const timers = { setTimeout: () => 1, clearTimeout: () => {} };
  const host = createGsVitalsHost({ mode: 'dungeon' }, { live: () => true, send: (f) => (sent.push(f), true), entity, now: () => 0, timers });
  host.welcome(true);
  host.pump(0);
  assert.equal(sent.at(-1).rz, undefined, 'alive: nothing said');
  entity.health = 0;
  host.pump(1000);
  assert.deepEqual([sent.at(-1).h, sent.at(-1).rz], [0, undefined], 'dead: its death, and no rise');
  host.pump(2000);
  assert.equal(sent.length, 2, 'a dead player\'s count that does not move sends nothing');
  entity.health = 50;
  host.pump(4000);
  assert.deepEqual([sent.at(-1).h, sent.at(-1).rz], [50, 1], 'risen: said with its health');
  const from = sent.length;
  for (let t = 4000 + GS_VIT_REPORT_MS; t < 4000 + GS_RISE_SAY_MS; t += GS_VIT_REPORT_MS) host.pump(t);
  const more = sent.slice(from);
  assert.ok(more.length >= 2 && more.every((f) => f.rz === 1 && f.h === 50), 'and again at each report\'s turn, though nothing moved');
  host.pump(4000 + GS_RISE_SAY_MS);
  const quiet = sent.length;
  host.pump(4000 + GS_RISE_SAY_MS + 1000);
  assert.equal(sent.length, quiet, 'then no more: nothing moved');
  entity.health = 40;
  host.pump(4000 + GS_RISE_SAY_MS + 2000);
  assert.deepEqual([sent.at(-1).h, sent.at(-1).rz], [40, undefined]);
  // a new welcome forgets a fall
  entity.health = 0;
  host.pump(20_000);
  host.welcome(true);
  entity.health = 50;
  host.pump(21_000);
  assert.equal(sent.at(-1).rz, undefined, 'a seat that joined again says nothing: its join is its rise');
});
