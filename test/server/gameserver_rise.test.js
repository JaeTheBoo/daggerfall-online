// A character that dies in a dungeon the game server runs and rises where it fell - the starting dungeon's own
// respawn, an ally's raising - is in the fight again on the server's count (game-server/src/seatVitals.js _rise), on
// the word of its client's reports (src/scenes/gsVitalsHost.js). Without it the seat stayed out of the fight for
// good: no foe hunted it, and its blows and takes were refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { RoomVitals, VIT_RISE_MS, VIT_ACK_MS, VIT_FELL_LOOK_MS, foeWord, fellWord } from '../../game-server/src/seatVitals.js';
import { readGsLine } from '../../tools/lib/gsJournal.mjs';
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

// ---- every death is said: what the count held, and the blows the server rolled at the seat before it ----
const RAT = 0;
const foeOf = (over = {}) => ({ t: RAT, i: 4, enc: true, entity: { damageScale: 1 }, ...over });

test('fell: a foe is named in the log by its kind and the marks it wears', () => {
  assert.equal(foeWord(foeOf()), 'Rat');
  assert.equal(foeWord(foeOf({ led: true, entity: { eliteFoe: true } })), 'Rat (elite, held)');
  assert.equal(foeWord(foeOf({ entity: { champion: 2 } })), 'Rat (champion)');
  assert.equal(foeWord(foeOf({ t: 60000 })), 'foe 60000');
  assert.equal(foeWord(null), 'no foe');
});

test('fell: a death the page says itself is logged with what the server’s count held and the blows it rolled before, and one with no blow says so', () => {
  const { vitals, lines } = roomOf();
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 100), 0);
  // an old blow, out of the look; then two inside it, the last an elite's at three times the roll
  vitals.harm(seat, foeOf(), 5, 1000);
  vitals.harm(seat, foeOf(), 10, 1000 + VIT_FELL_LOOK_MS);
  vitals.harm(seat, foeOf({ led: true, entity: { eliteFoe: true, damageScale: 3 } }), 4, 2000 + VIT_FELL_LOOK_MS);
  assert.equal(seat.vitals.hp, 100 - 5 - 10 - 12);
  // the page says it fell: the count held 73, so the page lost health the server never took
  vitals.report(seat, vit(2, seat.vitals.word, 0), 3000 + VIT_FELL_LOOK_MS);
  const line = lines.find((l) => l.includes(' fell ('));
  assert.equal(line, 'vitals: acct-a in dungeon:test fell (its own): the count at 73 of 100; 2 blows in 10 s took 22; the last a Rat (elite, held) for 12');
  assert.equal(lines.filter((l) => l.includes(' fell (')).length, 1, 'said once');
  // the log's reader takes the line
  assert.deepEqual(readGsLine(line), { kind: 'fell', name: 'acct-a', room: 'dungeon:test', why: 'its own', count: 73, max: 100, blows: '2 blows in 10 s took 22; the last a Rat (elite, held) for 12' });
  // no blow of the server's before it: the death was the page's own
  const quiet = roomOf();
  const other = seatOf();
  quiet.vitals.join(other, { vt: true, signed: 5 }, 0);
  quiet.vitals.report(other, vit(1, 0, 60), 0);
  quiet.vitals.report(other, vit(2, 0, 0), 1000);
  assert.deepEqual(quiet.lines.filter((l) => l.includes(' fell (')), ['vitals: acct-a in dungeon:test fell (its own): the count at 60 of 100; no blow on it in 10 s']);
});

test('fell: a death the server calls is said the same way before its own line, and a death it only measures is not', () => {
  const { vitals, lines } = roomOf();
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 40), 0);
  vitals.harm(seat, foeOf(), 55, 500);
  assert.ok(seat.vitals.hp <= 0);
  vitals.step(500 + VIT_ACK_MS - 1);
  assert.equal(lines.some((l) => l.includes(' fell (')), false, 'not before its client has had its time to answer');
  vitals.step(500 + VIT_ACK_MS);
  const said = lines.filter((l) => l.includes(' fell (') || l.includes('died on the server'));
  assert.deepEqual(said, ['vitals: acct-a in dungeon:test fell (no word): the count at -15 of 100; 1 blow in 10 s took 55; the last a Rat for 55', "vitals: acct-a in dungeon:test died on the server's count (no word)"]);
  assert.equal(fellWord({ blows: [{ at: 0, d: 7, kind: 'Rat' }, { at: 4000, d: 2.6, kind: 'Bat' }], max: 50 }, 3.4, 5000, 'its own'), 'fell (its own): the count at 3 of 50; 2 blows in 10 s took 10; the last a Bat for 3');
  // where the server only measures, a count at nothing is a death that would have been
  const measured = roomOf('log');
  const b = seatOf();
  measured.vitals.join(b, { vt: true, signed: 5 }, 0);
  measured.vitals.report(b, vit(1, 0, 40), 0);
  measured.vitals.harm(b, foeOf(), 55, 500);
  measured.vitals.step(500 + VIT_ACK_MS);
  assert.equal(measured.lines.some((l) => l.includes(' fell (')), false);
});
