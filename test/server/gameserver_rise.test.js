// A character that dies in a dungeon the game server runs and rises where it fell - the starting dungeon's own
// respawn, an ally's raising - is in the fight again on the server's count (game-server/src/seatVitals.js _rise), on
// the word of its client's reports (src/scenes/gsVitalsHost.js). Without it the seat stayed out of the fight for
// good: no foe hunted it, and its blows and takes were refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { WebSocket } from 'ws';
import { RoomVitals, VIT_RISE_MS, VIT_ACK_MS, VIT_FELL_LOOK_MS, VIT_RAISE_M, VIT_RAISE_MS, VIT_UNRISEN_MS, START_MAP_ID, RISE_MODES, RISE_UNHEARD, foeWord, fellWord, bodyWord } from '../../game-server/src/seatVitals.js';
import { seatFrame } from '../../game-server/src/seats.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { createLevelSource } from '../../game-server/src/levels.js';
import { createGameServer, riseFromEnv, foesWord } from '../../game-server/src/gameServer.js';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { readGsCast, readGsVitDown } from '../../src/net/gsWire.js';
import { skip, room, caster, clientRig, fx, files, ARENA2, CEMETERY } from './spellRoom.mjs';
import { servedCasts } from '../../src/systems/servedCasts.js';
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

test('rise, the page: the report that says the rise goes at once, inside the pace of the report before it, and the pace runs on from it', () => {
  const entity = { health: 60, maxHealth: 100, magicka: 0, maxMagicka: 0, fatigue: 0, stats: {} };
  const sent = [];
  const waits = [];
  const timers = { setTimeout: (fn, ms) => waits.push(ms), clearTimeout: () => {} };
  const host = createGsVitalsHost({ mode: 'dungeon' }, { live: () => true, send: (f) => (sent.push(f), true), entity, now: () => 0, timers });
  host.welcome(true);
  host.pump(0);
  entity.health = 0;
  host.pump(1000);
  assert.equal(sent.at(-1).h, 0, 'its death is said');
  // an ordinary change inside the pace waits its turn
  entity.fatigue = 3;
  assert.equal(host.pump(1010), false, 'a moved vital of a dead player is held by the pace');
  assert.deepEqual(waits, [GS_VIT_REPORT_MS - 10]);
  // the rise does not
  entity.health = 30;
  assert.equal(host.pump(1020), true, 'the rise is not held');
  assert.deepEqual([sent.length, sent.at(-1).h, sent.at(-1).rz, sent.at(-1).f], [3, 30, 1, 3], 'said with what else moved');
  // once: the next report waits a whole pace from the rise's
  assert.equal(host.pump(1020), false, 'the same instant sends no second one');
  assert.equal(host.pump(1020 + GS_VIT_REPORT_MS - 1), false, 'nor does any instant inside the pace');
  assert.equal(sent.length, 3);
  assert.equal(host.pump(1020 + GS_VIT_REPORT_MS), true, 'the pace runs on from the rise\'s report');
  assert.equal(sent.at(-1).rz, 1);
  // a rise the socket did not take is tried again at the next pump, not at the next turn
  let up = false;
  const late = [];
  const other = createGsVitalsHost({ mode: 'dungeon' }, { live: () => true, send: (f) => up && late.push(f) > 0, entity, now: () => 0, timers });
  other.welcome(true);
  up = true;
  entity.health = 0;
  other.pump(0);
  entity.health = 30;
  up = false;
  assert.equal(other.pump(10), false, 'the socket takes nothing');
  up = true;
  assert.equal(other.pump(20), true, 'said as soon as it does');
  assert.deepEqual([late.length, late.at(-1).rz], [2, 1]);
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
  assert.deepEqual(quiet.lines.filter((l) => l.includes(' fell (')), ['vitals: acct-a in dungeon:test fell (its own): the count at 60 of 100; no blow on it in 10 s; its body not falling, at height 0']);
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
  // a death with no blow says how the server's copy of the body stood: a fall is told from a death with no cause
  const falling = { pos: [0, 40.4, 0], falling: true, fallStart: 62.9 };
  assert.equal(fellWord({ blows: [], max: 50 }, 50, 5000, 'its own', falling), 'fell (its own): the count at 50 of 50; no blow on it in 10 s; its body falling, 22.5 m down so far, at height 40');
  assert.equal(bodyWord({ pos: [0, 3.2, 0], falling: false, swimming: true, riding: true }), '; its body not falling, swimming, riding, at height 3');
  assert.equal(fellWord({ blows: [], max: 50 }, 50, 5000, 'its own'), 'fell (its own): the count at 50 of 50; no blow on it in 10 s', 'and nothing where no body is held');
  assert.equal(fellWord({ blows: [{ at: 4000, d: 2.6, kind: 'Bat' }], max: 50 }, 3.4, 5000, 'its own', falling).includes('body'), false, 'a death by a blow says the blow alone');
  // where the server only measures, a count at nothing is a death that would have been
  const measured = roomOf('log');
  const b = seatOf();
  measured.vitals.join(b, { vt: true, signed: 5 }, 0);
  measured.vitals.report(b, vit(1, 0, 40), 0);
  measured.vitals.harm(b, foeOf(), 55, 500);
  measured.vitals.step(500 + VIT_ACK_MS);
  assert.equal(measured.lines.some((l) => l.includes(' fell (')), false);
});

test('a Resurrect the server hears: a count that fell beside the caster is raised, its rise says so, and no other count is', () => {
  const lines = [];
  const room = { log: (line) => lines.push(line), key: 'dungeon:m5', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
  const vitals = new RoomVitals(room, { mode: 'enforce' });
  const fallen = { ...seatOf(), shadow: { anchored: true, motor: { pos: [4, 0, 3] } } };
  const far = { ...seatOf(), account: 'acct-far', name: 'acct-far', shadow: { anchored: true, motor: { pos: [40, 0, 0] } } };
  const healer = { ...seatOf(), account: 'acct-h', name: 'acct-h', shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  for (const s of [fallen, far, healer]) {
    vitals.join(s, { vt: true, signed: 5 }, 0);
    vitals.report(s, vit(1, 0, 100), 0);
  }
  vitals.report(fallen, vit(2, 0, 0), 1000);
  vitals.report(far, vit(2, 0, 0), 1000);
  assert.deepEqual([fallen.vitals.fellAt, far.vitals.fellAt, healer.vitals.fellAt ?? null], [[4, 0, 3], [40, 0, 0], null]);
  // the caster stands 5 m from one body and 40 m from the other; its own count is never raised, nor a living one
  assert.equal(vitals.raised(healer, [0, 0, 0], 5000), 1);
  assert.deepEqual([fallen.vitals.raisedMs, far.vitals.raisedMs], [5000, -Infinity]);
  assert.ok(lines.includes('vitals: acct-h in dungeon:m5 raised acct-a'), lines.join('\n'));
  assert.equal(vitals.raised(fallen, [4, 0, 3], 5000), 0, 'a dead seat raises nobody, least of all itself');
  assert.equal(vitals.raised(healer, [4 + VIT_RAISE_M + 0.1, 0, 3], 5000), 0, 'past the reach');
  // the raised count's rise says the Resurrect; the other's says none was heard
  vitals.report(fallen, vit(3, 0, 30, { rz: true }), 6000);
  vitals.report(far, vit(3, 0, 30, { rz: true }), 6000);
  assert.ok(lines.includes('vitals: acct-a in dungeon:m5 rose where it fell, at 50 health, raised'), lines.join('\n'));
  assert.ok(lines.includes('vitals: acct-far in dungeon:m5 rose where it fell, at 50 health, no Resurrect heard'));
  // a Resurrect long past is no longer the rise's reason, and a death after it forgets it
  assert.equal(vitals.riseWord({ raisedMs: 5000 }, 5000 + VIT_RAISE_MS), 'raised');
  assert.equal(vitals.riseWord({ raisedMs: 5000 }, 5001 + VIT_RAISE_MS), 'no Resurrect heard');
  assert.equal(vitals.raised(healer, [4, 0, 3], 7000), 0, 'a count that rose is raised no more, though it once fell here');
  vitals.report(fallen, vit(4, 0, 0), 9000);
  assert.equal(fallen.vitals.raisedMs, -Infinity);
});

test('a count a Resurrect raised rises at once, where any other waits out its death', () => {
  const room = { log() {}, key: 'dungeon:m5', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
  const vitals = new RoomVitals(room, { mode: 'enforce' });
  const fallen = { ...seatOf(), shadow: { anchored: true, motor: { pos: [4, 0, 3] } } };
  const alone = { ...seatOf(), account: 'acct-far', name: 'acct-far', shadow: { anchored: true, motor: { pos: [40, 0, 0] } } };
  const healer = { ...seatOf(), account: 'acct-h', name: 'acct-h', shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  for (const s of [fallen, alone, healer]) {
    vitals.join(s, { vt: true, signed: 5 }, 0);
    vitals.report(s, vit(1, 0, 100), 0);
  }
  vitals.report(fallen, vit(2, 0, 0), 1000);
  vitals.report(alone, vit(2, 0, 0), 1000);
  assert.equal(vitals.raised(healer, [0, 0, 0], 1500), 1);
  vitals.report(fallen, vit(3, 0, 30, { rz: true }), 1600);
  vitals.report(alone, vit(3, 0, 30, { rz: true }), 1600);
  assert.deepEqual([fallen.vitals.dead, alone.vitals.dead], [false, true], 'the Resurrect raises inside the wait');
  assert.deepEqual([vitals.refuses(fallen, 'hit'), vitals.refuses(alone, 'hit')], [false, true]);
  vitals.report(alone, vit(4, 0, 30, { rz: true }), 999 + VIT_RISE_MS);
  assert.equal(alone.vitals.dead, true, 'not a moment before the wait is over');
  vitals.report(alone, vit(5, 0, 30, { rz: true }), 1000 + VIT_RISE_MS);
  assert.equal(alone.vitals.dead, false);
});

test('what lets a count rise is said by its room: the starting dungeon, the open country, or nothing', () => {
  // a room's foes are keyed by their location, so the place is read off the room's level: its map's id
  const word = (mapId, led = false, key = 'dungeon:50050') => new RoomVitals({ key, led, level: mapId === undefined ? undefined : { location: { mapTableData: { mapId } } }, log() {} }, { mode: 'enforce' }).riseWord({}, 0);
  assert.deepEqual([word(START_MAP_ID), word(START_MAP_ID + 1), word(5), word(undefined, false, 'dungeon:m187853213')], ['the starting dungeon', 'no Resurrect heard', 'no Resurrect heard', 'no Resurrect heard']);
  assert.deepEqual([word(9, true, 'world:13,12'), word(undefined, false, 'building:9'), word(undefined, false, undefined)], ['in the open', 'no Resurrect heard', 'no Resurrect heard']);
});

test('a cast may say it is a Resurrect at a fallen mate, by a one and nothing else; and a seat out of the fight claims no loot', () => {
  const cast = { t: 'cast', n: 1, k: 0, h: 7, d: [0, 0, 1], o: 1 };
  assert.deepEqual([readGsCast(cast).rz, readGsCast({ ...cast, rz: 1 }).rz, readGsCast({ ...cast, rz: 2 }), readGsCast({ ...cast, rz: true })], [undefined, true, null, null]);
  const seat = { ...seatOf(), roomKey: 'dungeon:test', close: (code, why) => assert.fail(`closed: ${why}`) };
  const claimed = [];
  const refused = [];
  let out = false;
  const foes = { vitals: { refuses: (s, kind) => out && refused.push(kind) > 0 }, loot: { claim: (s, claim) => claimed.push(claim.k) } };
  const rooms = new Map([['dungeon:test', { foes, players: new Map() }]]);
  const frame = JSON.stringify({ t: 'claim', w: { k: 'corpse:1', g: 1, lv: 1, tm: 1, q: [] } });
  assert.equal(seatFrame(rooms, seat, frame), 1, 'a living seat\'s claim reaches the room\'s loot');
  out = true;
  assert.equal(seatFrame(rooms, seat, frame), undefined);
  assert.deepEqual([claimed, refused], [['corpse:1'], ['claim']]);
});

test('a Resurrect goes up from its caster\'s page as a cast that says so, and the room\'s count hears it beside the body', { skip }, async () => {
  const rig = clientRig({ live: () => true });
  try {
    assert.equal(servedCasts().raise(rig.touch, [0, 1.7, 0], [0, 0, 1]), true);
    const frame = rig.sent.at(-1);
    assert.deepEqual([frame.t, frame.rz, frame.o, frame.k], ['cast', 1, 1, 0]);
    rig.modes.mode = 'menu';
    assert.equal(servedCasts().raise(rig.touch, [0, 1.7, 0], [0, 0, 1]), false, 'not where the server counts nothing');
    rig.modes.mode = 'interior';
    assert.equal(servedCasts().raise({ ...rig.touch, name: 'Other', effects: [fx(1, 0)] }, [0, 1.7, 0], [0, 0, 1]), false, 'nor a spell that is not in the book');
    assert.equal(servedCasts().raise(rig.touch, null, [0, 0, 1]), false);
    assert.equal(rig.sent.length, 1);
    // the server: the caster stands 2 m from where its mate fell
    const { foes } = await room([[9, 0, 9]]);
    foes.nowMs = 1000;
    const healer = caster([0, 0, 0], [rig.touch]);
    const fallen = caster([2, 0, 0], [], 'seat0002');
    foes.vitals.ledger(healer, 1000);
    foes.vitals._die(foes.vitals.ledger(fallen, 1000), 1000, 'its own', true);
    const said = foes.spells.cast(healer, readGsCast(frame), 2000);
    assert.equal(fallen.vitals.raisedMs, 2000, JSON.stringify(said));
    // a cast that does not say so raises nobody
    fallen.vitals.raisedMs = -Infinity;
    foes.spells.cast(healer, readGsCast({ ...frame, n: 2, rz: undefined }), 9000);
    assert.equal(fallen.vitals.raisedMs, -Infinity);
  } finally {
    rig.host.stop();
  }
});

// ---- GS_RISE: a rise in place that nothing explains, on the rooms the server builds from the game's files ----
const HOLD = 'dungeon:m187853213';
const CELL = 'world:12,27';
const SHOP = 'interior:m56939654.65792';
const ROOT = new URL('../../', import.meta.url);
/** A room's level as the server's own source builds it for the room's key, where its reach holds the open world. */
const levelOf = skip ? null : createLevelSource(ARENA2, ROOT, { reach: 'all', loaded: files });

/** The room's foes as seatPlayer makes them for a level the server built, health enforced, with every line it logs. */
function builtRoom(level, rise, vitals = 'enforce') {
  const lines = [];
  const foes = new RoomFoes({ level, log: (line) => lines.push(line), vitals, ...(rise ? { rise } : {}) });
  return { foes, vitals: foes.vitals, lines };
}

/** A seat whose count died at `diedMs` where it stands, in `vitals`. */
function fallenIn(vitals, diedMs, over = {}) {
  const seat = { ...seatOf(), shadow: { anchored: true, motor: { pos: [4, 0.4, 3] } }, ...over };
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 100), 0);
  vitals.report(seat, vit(2, 0, 0), diedMs);
  return seat;
}
const deadWords = (seat) => seat.sent.filter((f) => f.t === 'vit' && f.d === 1);

test('GS_RISE is log unless it says refuse, any other word stops the start, and the start line says which', () => {
  assert.deepEqual(RISE_MODES, ['log', 'refuse']);
  assert.deepEqual([riseFromEnv(undefined), riseFromEnv(''), riseFromEnv('log'), riseFromEnv('refuse')], ['log', 'log', 'log', 'refuse']);
  assert.throws(() => riseFromEnv('on'), /GS_RISE must be one of log, refuse: on/);
  const said = (rise) => foesWord({ vitals: 'enforce', foeSpells: 'server', heldSwings: 'log', rise });
  assert.equal(said('log'), ", running dungeon foes, health enforced, landing foes' spells, held foes' swings logged, rises with no reason logged");
  assert.equal(said('refuse'), ", running dungeon foes, health enforced, landing foes' spells, held foes' swings logged, rises with no reason refused");
  assert.equal(foesWord({ vitals: 'measure', foeSpells: 'page', heldSwings: 'page', rise: 'log' }), ', running dungeon foes, health measured, rises with no reason logged');
  // under `all` the count enforces health as under enforce and the pools beside it, and the line says so
  assert.equal(foesWord({ vitals: 'all', foeSpells: 'page', heldSwings: 'page', rise: 'refuse' }), ', running dungeon foes, health and pools enforced, rises with no reason refused');
  // the main thread reads it from the environment and hands it to the server it starts, and to each room worker
  const main = readFileSync(new URL('../../game-server/src/gameServer.js', import.meta.url), 'utf8');
  assert.ok(main.includes('const rise = riseFromEnv(process.env.GS_RISE);') && /createGameServer\(\{ port: [^\n]*heldSwings, rise, onGrant/.test(main));
  assert.ok(main.includes('${foes ? foesWord({ vitals, foeSpells, heldSwings, rise }) : \'\'}'), 'and its start line says it');
  assert.ok(main.includes('setup: { ...setup, enforce, foes, vitals, foeSpells, heldSwings, rise, passKey'), 'the workers’ setup carries it');
  const worker = readFileSync(new URL('../../game-server/src/roomWorker.js', import.meta.url), 'utf8');
  assert.ok(/heldSwings = 'page', rise = 'log', [^\n]*\} = workerData;/.test(worker) && worker.includes('foeSpells, heldSwings, rise, feel, passOpen: pass?.open ?? null });'), 'and a worker seats with it');
});

test('GS_RISE reaches the count of a room the server builds: a seat joined over a real socket stands in a room that refuses, or does not', { skip }, async (t) => {
  const { subtle } = globalThis.crypto;
  const keys = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const publicKey = await importPublicKeyB64(Buffer.from(new Uint8Array(await subtle.exportKey('raw', keys.publicKey))).toString('base64url'), { subtle });
  const seated = async (opts, account) => {
    const gs = await createGameServer({ port: 0, host: '127.0.0.1', publicKey, placeOf: levelOf, log() {}, workers: 0, setup: { reach: 'all' }, reportMs: Infinity, enforce: true, foes: true, ...opts });
    t.after(() => gs.close());
    const tok = await mintToken({ s: account, n: account, k: 'linked', ad: 'gs' }, keys.privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
    const ws = new WebSocket(`ws://127.0.0.1:${gs.port}/play`);
    await new Promise((resolve, reject) => ws.once('open', resolve).once('error', reject));
    const welcome = new Promise((resolve) => ws.on('message', (data) => JSON.parse(String(data)).t === 'welcome' && resolve(undefined)));
    ws.send(JSON.stringify({ t: 'hello', tok, room: CEMETERY, stats: { speed: 50, running: 30, swimming: 30 }, vt: 1 }));
    await welcome;
    return gs.rooms.get(CEMETERY).foes.vitals;
  };
  assert.equal((await seated({ vitals: 'enforce', rise: 'refuse' }, 'acct-r')).refuseRise, true);
  assert.equal((await seated({ vitals: 'enforce' }, 'acct-l')).refuseRise, false, 'unsaid, it only logs');
  assert.equal((await seated({ vitals: 'measure', rise: 'refuse' }, 'acct-m')).refuseRise, false, 'and where health is only measured the server refuses nothing');
});

test('refuse: a rise in place in an ordinary dungeon with no Resurrect heard leaves the count dead; a seat that stays is called dead again, once a death, and one on its way out hears nothing', { skip }, () => {
  const { foes, vitals, lines } = builtRoom(levelOf(CEMETERY), 'refuse');
  const where = foes.key;
  const died = 1000;
  const first = died + VIT_RISE_MS;
  const seat = fallenIn(vitals, died);
  assert.equal(vitals.riseWord(seat.vitals, first), RISE_UNHEARD);
  // inside the wait a death holds, the word is not weighed at all
  assert.deepEqual(vitals.report(seat, vit(3, 0, 50, { rz: true }), first - 1), { dead: true });
  assert.deepEqual([seat.vitals.unrisenAt, seat.vitals.unheard, lines.filter((l) => l.includes('refused')).length], [null, 0, 0]);
  // past it, it is refused: the count stays dead and out of the fight, and the log says so with where it fell
  assert.deepEqual(vitals.report(seat, vit(4, 0, 50, { rz: true }), first), { dead: true });
  assert.deepEqual([seat.vitals.dead, vitals.out(seat), vitals.refuses(seat, 'blow'), seat.vitals.rose], [true, true, true, 0]);
  assert.deepEqual(lines.filter((l) => l.includes('rose')), [`vitals: acct-a in ${where} said it rose where it fell, at 4,0,3, with no Resurrect heard: refused`]);
  // its page says so again for a while: one refusal, one line
  for (let k = 1; k <= 3; k++) vitals.report(seat, vit(4 + k, 0, 50, { rz: true }), first + k * 250);
  assert.deepEqual([seat.vitals.unheard, lines.filter((l) => l.includes('refused')).length, deadWords(seat).length], [1, 1, 0], 'and no word yet: it has sent no step');
  // its steps say it stands in the room: called dead again, by the frame its page takes for a death, not before the wait
  const rooms = new Map([[where, { foes, players: new Map() }]]);
  const steps = (s, nowMs) => {
    foes.nowMs = nowMs;
    Object.assign(s, { roomKey: where, close: (code, why) => assert.fail(`closed: ${why}`) });
    s.shadow.push ??= () => {};
    return seatFrame(rooms, s, JSON.stringify({ t: 'in', f: [], p: [4, 0.4, 3], anchor: true, a: 0 }));
  };
  steps(seat, first + VIT_UNRISEN_MS - 1);
  assert.equal(deadWords(seat).length, 0, 'a Resurrect’s cast may still be on its way');
  const word = seat.vitals.word;
  steps(seat, first + VIT_UNRISEN_MS);
  assert.deepEqual(deadWords(seat), [{ t: 'vit', w: word + 1, d: 1 }]);
  assert.deepEqual(readGsVitDown(seat.sent.at(-1)), { w: word + 1, c: 0, d: true }, 'the page reads it as a death');
  // once a death: more steps, and another try after its page showed the death, bring no second word
  steps(seat, first + VIT_UNRISEN_MS + 50);
  vitals.report(seat, vit(9, word + 1, 0), first + 2000);
  vitals.report(seat, vit(10, word + 1, 50, { rz: true }), first + 6000);
  steps(seat, first + 8000);
  assert.deepEqual([deadWords(seat).length, seat.vitals.dead, seat.vitals.toldAgain], [1, true, true]);
  assert.equal(vitals.summary(seat), '2 deaths, 1 rises refused, refused while out: 1 blow', 'the death called again is a fresh one');
  // a page on its way out to its respawn's place says it rose too, and sends no step: refused, and told nothing
  const gone = fallenIn(vitals, died, { account: 'acct-gone', name: 'acct-gone' });
  for (let k = 0; k < 20; k++) vitals.report(gone, vit(3 + k, 0, 50, { rz: true }), first + k * 250);
  assert.deepEqual([gone.vitals.dead, gone.vitals.unheard, deadWords(gone).length], [true, 1, 0]);
  assert.equal(lines.filter((l) => l.includes('acct-gone') && l.includes('refused')).length, 1);
  // a seat that says nothing of a rise is answered nothing for its steps
  const quiet = fallenIn(vitals, died, { account: 'acct-quiet', name: 'acct-quiet' });
  steps(quiet, first + 9000);
  vitals.stayed(quiet, first + 9000);
  assert.equal(deadWords(quiet).length, 0);
  // it joins again, as a page that walked back in: dead until its first report, which stands, so alive at half,
  // and what the older seat said is not this one's
  const again = { ...seatOf(), account: 'acct-gone', name: 'acct-gone', shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  gone.left = true;
  vitals.join(again, { vt: true, signed: 5 }, first + 10_000);
  assert.equal(again.vitals.dead, true);
  vitals.report(again, vit(1, 0, respawnHealth(100), { rz: true }), first + 10_100);
  assert.deepEqual([again.vitals.dead, again.vitals.hp, again.vitals.unrisenAt], [false, respawnHealth(100), null]);
  steps(again, first + 12_000);
  assert.equal(deadWords(again).length, 0);
  // its next death there is refused its rise as the first was, said in the log once a character, and told again once
  vitals.report(again, vit(2, 0, 50), first + 12_100);
  vitals.report(again, vit(3, 0, 0), first + 13_000);
  vitals.report(again, vit(4, 0, 50, { rz: true }), first + 13_000 + VIT_RISE_MS);
  steps(again, first + 13_000 + VIT_RISE_MS + VIT_UNRISEN_MS);
  assert.deepEqual([again.vitals.dead, again.vitals.unheard, deadWords(again).length], [true, 2, 1]);
  assert.equal(lines.filter((l) => l.includes('acct-gone') && l.includes('refused')).length, 1);
});

test('refuse: every rise the server has a reason for still stands: a Resurrect heard before or just after the page said so, the starting dungeon, the open country; and a building refuses as a dungeon does', { skip }, async () => {
  const died = 1000;
  const first = died + VIT_RISE_MS;
  // a Resurrect heard before the rise
  const { foes, vitals, lines } = builtRoom(levelOf(CEMETERY), 'refuse');
  const healer = { ...seatOf(), account: 'acct-h', name: 'acct-h', shadow: { anchored: true, motor: { pos: [0, 0.4, 0] } } };
  vitals.join(healer, { vt: true, signed: 5 }, 0);
  const raised = fallenIn(vitals, died);
  assert.equal(vitals.raised(healer, [0, 0.4, 0], first - 2500), 1);
  assert.deepEqual(vitals.report(raised, vit(3, 0, 30, { rz: true }), first - 2000), { hp: 30 }, 'at once, inside the wait, at the lower word of its page');
  // and one whose cast came a moment after its mate's page said it rose: refused at first, risen by the next report
  const late = fallenIn(vitals, died, { account: 'acct-late', name: 'acct-late' });
  assert.deepEqual(vitals.report(late, vit(3, 0, 30, { rz: true }), first), { dead: true });
  assert.equal(late.vitals.unrisenAt, first);
  assert.equal(vitals.raised(healer, [0, 0.4, 0], first + 300), 1);
  assert.deepEqual(vitals.report(late, vit(4, 0, 30, { rz: true }), first + 400), { hp: 30 });
  assert.equal(late.vitals.unrisenAt, null);
  vitals.stayed(late, first + 5000);
  assert.deepEqual([deadWords(late).length, late.vitals.dead, vitals.summary(late)], [0, false, '1 deaths, 1 rises refused']);
  assert.ok(lines.includes(`vitals: acct-late in ${foes.key} rose where it fell, at 50 health, raised`), lines.join('\n'));
  // the starting dungeon and a cell of open country, each the room the server builds for its key
  for (const [level, why] of [[levelOf(HOLD), 'the starting dungeon'], [levelOf(CELL), 'in the open']]) {
    const at = builtRoom(level, 'refuse');
    const seat = fallenIn(at.vitals, died);
    assert.deepEqual(at.vitals.report(seat, vit(3, 0, 50, { rz: true }), first), { hp: respawnHealth(100) }, why);
    assert.deepEqual([seat.vitals.unrisenAt, seat.vitals.unheard], [null, 0]);
    at.vitals.stayed(seat, first + 5000);
    assert.equal(deadWords(seat).length, 0, why);
    assert.ok(at.lines.includes(`vitals: acct-a in ${at.foes.key} rose where it fell, at 50 health, ${why}`), at.lines.join('\n'));
  }
  // a building: no respawn stands a player in it, so its rise with no Resurrect heard is refused as a dungeon's is
  const shop = builtRoom(await levelOf(SHOP), 'refuse');
  const inside = fallenIn(shop.vitals, died);
  assert.deepEqual(shop.vitals.report(inside, vit(3, 0, 50, { rz: true }), first), { dead: true });
  shop.vitals.stayed(inside, first + VIT_UNRISEN_MS);
  assert.deepEqual([inside.vitals.dead, deadWords(inside).length], [true, 1]);
});

test('log, the default: the same rise stands as it always did, and the log says once what refuse would have done to a seat that stayed', { skip }, () => {
  const { foes, vitals, lines } = builtRoom(levelOf(CEMETERY));
  const died = 1000;
  const first = died + VIT_RISE_MS;
  assert.equal(vitals.refuseRise, false);
  const seat = fallenIn(vitals, died);
  assert.deepEqual(vitals.report(seat, vit(3, 0, 50, { rz: true }), first), { hp: respawnHealth(100) });
  assert.deepEqual([seat.vitals.dead, vitals.refuses(seat, 'blow'), seat.vitals.rose], [false, false, 1]);
  assert.ok(lines.includes(`vitals: acct-a in ${foes.key} rose where it fell, at 50 health, no Resurrect heard`));
  assert.equal(lines.some((l) => l.includes('refused')), false);
  vitals.stayed(seat, first + VIT_UNRISEN_MS - 1);
  assert.equal(lines.some((l) => l.includes('would have')), false);
  vitals.stayed(seat, first + VIT_UNRISEN_MS);
  vitals.stayed(seat, first + VIT_UNRISEN_MS + 50);
  assert.deepEqual(lines.filter((l) => l.includes('would have')), [`vitals: acct-a in ${foes.key} stayed after it rose where it fell with no Resurrect heard: GS_RISE=refuse would have called it dead again`]);
  assert.deepEqual([deadWords(seat).length, seat.vitals.dead, vitals.summary(seat)], [0, false, '1 deaths'], 'nothing is sent, and the leave line is as it was');
  // its next death is weighed afresh, and the log says it once a seat
  vitals.report(seat, vit(4, 0, 0), first + 20_000);
  assert.deepEqual([seat.vitals.unrisenAt, seat.vitals.toldAgain], [null, false]);
  vitals.report(seat, vit(5, 0, 50, { rz: true }), first + 20_000 + VIT_RISE_MS);
  vitals.stayed(seat, first + 30_000);
  assert.deepEqual([seat.vitals.toldAgain, lines.filter((l) => l.includes('would have')).length], [true, 1]);
  // a page that left for its respawn's place and sent no step is said nothing of
  const gone = fallenIn(vitals, died, { account: 'acct-gone', name: 'acct-gone' });
  vitals.report(gone, vit(3, 0, 50, { rz: true }), first);
  assert.equal(lines.some((l) => l.includes('acct-gone') && l.includes('would have')), false);
  // where health is only measured the server calls no death, so it weighs no rise and says nothing of one that stays
  const measured = builtRoom(levelOf(CEMETERY), 'refuse', 'measure');
  const counted = fallenIn(measured.vitals, died);
  measured.vitals.report(counted, vit(3, 0, 50, { rz: true }), first);
  measured.vitals.stayed(counted, first + 5000);
  assert.deepEqual([counted.vitals.dead, counted.vitals.unrisenAt, counted.vitals.unheard, deadWords(counted).length], [false, null, 0, 0]);
  assert.deepEqual(measured.lines.filter((l) => l.includes('rose')), [`vitals: acct-a in ${measured.foes.key} rose where it fell, at 50 health, no Resurrect heard`]);
});

test('the page says it rose only in the mode it fell in: a respawn out of a dungeon or a building says nothing to the room it leaves', () => {
  const entity = { health: 60, maxHealth: 100, magicka: 0, maxMagicka: 0, fatigue: 0, stats: {} };
  const sent = [];
  const modes = { mode: 'dungeon' };
  const host = createGsVitalsHost(modes, { live: () => true, send: (f) => (sent.push(f), true), entity, now: () => 0, timers: { setTimeout: () => 1, clearTimeout: () => {} } });
  host.welcome(true);
  host.pump(0);
  entity.health = 0;
  host.pump(1000);
  assert.equal(sent.at(-1).h, 0);
  // the respawn heals first and leaves the dungeon; its socket stands until the body moves, and frames still come
  // (a line's Succession leaves while the fallen still lies dead: where it fell is where it first lay)
  modes.mode = 'exterior';
  host.pump(4000);
  entity.health = 50;
  for (let t = 5000; t < 5000 + GS_RISE_SAY_MS; t += GS_VIT_REPORT_MS) host.pump(t);
  assert.deepEqual(sent.slice(2).map((f) => [f.h, f.rz]), [[50, undefined]], 'its health goes once, and never as a rise');
  // a fall and a rise in one mode is said, in each of the three: the open country's respawn stays in its cell
  for (const mode of ['exterior', 'interior', 'dungeon']) {
    modes.mode = mode;
    host.welcome(true);
    entity.health = 0;
    host.pump(20_000);
    entity.health = 30;
    host.pump(24_000);
    assert.deepEqual([sent.at(-1).h, sent.at(-1).rz], [30, 1], mode);
  }
});
