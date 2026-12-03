// The fleet's law for the foes the game server holds and for the open world's cells (tools/lib/fleetLed.mjs), and a
// host's own figures while a fleet runs (tools/hostSampler.mjs). Pure: no fleet, no host.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ledOf, fieldHome, mergeLed, ledLine, RUNNER_START_M, SPREAD_M, DUNGEON_LED_EVERY } from '../../tools/lib/fleetLed.mjs';
import { metresOfPixel, nearestEdge, pixelOfWire, UNITS_PER_M } from '../../tools/lib/fieldBot.mjs';
import { costOf, BOT_COST } from '../../tools/lib/fleetPlan.mjs';
import { cellRoomOfWire, worldRoom } from '../../src/net/wire.js';
import { unitsOf, groupOf, threadOf, netOf, memOf } from '../../tools/hostSampler.mjs';

const bot = (over = {}) => ({ n: 7, kind: 'country', px: 200, py: 440, fighter: true, field: true, ...over });

test('fleet led: with --led a fighter with a body on the game server leads foes: outdoors and in a building each one, in a dungeon one in three', () => {
  assert.equal(ledOf(bot(), { led: 0 }), false);
  assert.equal(ledOf(bot({ fighter: false }), { led: 1 }), false);
  assert.equal(ledOf(bot(), { led: 1 }), true);
  assert.equal(ledOf(bot({ field: false }), { led: 1 }), false, 'a bot of the open world with no seat in its cell leads nothing');
  assert.equal(ledOf(bot({ kind: 'interior', field: false }), { led: 1 }), true);
  assert.deepEqual([0, 1, 2, 3].map((n) => ledOf(bot({ kind: 'dungeon', n, field: false }), { led: 1 })), [true, false, false, true]);
  assert.equal(DUNGEON_LED_EVERY, 3);
});

test('fleet led: a bot of the open world stands at its own spot round its place, in its place’s cell; a runner starts just inside its cell at the nearest edge', () => {
  const mid = metresOfPixel(200, 440);
  const spots = new Set();
  for (let n = 0; n < 200; n++) {
    const at = fieldHome(bot({ n, kind: 'town', fighter: n % 2 === 0 }), { runners: 1 });
    assert.equal(at.edge, null, 'a town’s bot is no runner');
    const far = Math.hypot(at.home[0] - mid[0], at.home[2] - mid[2]);
    assert.ok(far <= SPREAD_M.town, `inside the town’s spread: ${far}`);
    spots.add(`${Math.round(at.home[0])},${Math.round(at.home[2])}`);
  }
  assert.ok(spots.size > 190, `each at its own spot: ${spots.size}`);
  // runners: every fighter of the open country at --runners 1, none at 0, about half at 0.5
  const run = (share) => Array.from({ length: 200 }, (_, n) => fieldHome(bot({ n }), { runners: share })).filter((at) => at.edge).length;
  assert.deepEqual([run(0), run(1)], [0, 200]);
  assert.ok(Math.abs(run(0.5) - 100) <= 12, `${run(0.5)} of 200`);
  assert.equal(fieldHome(bot({ fighter: false }), { runners: 1 }).edge, null);
  const at = fieldHome(bot(), { runners: 1 });
  assert.deepEqual(at.edge, nearestEdge(at.home));
  assert.equal(Math.abs(at.home[at.edge.axis] - at.edge.at), RUNNER_START_M);
  const wire = [at.home[0] * UNITS_PER_M, 0, at.home[2] * UNITS_PER_M];
  assert.equal(cellRoomOfWire(wire[0], wire[2]), worldRoom(200, 440), 'still in its own cell');
  assert.deepEqual(pixelOfWire([mid[0] * UNITS_PER_M, 0, mid[2] * UNITS_PER_M]), { px: 200, py: 440 });
  // what such a bot costs its thread: more than a quiet cell, less than a body among a dungeon's walls
  assert.deepEqual([costOf({ kind: 'town' }), costOf({ kind: 'town', field: true }), costOf({ kind: 'dungeon', gs: true })], [BOT_COST.cell, BOT_COST.field, BOT_COST.gs]);
  assert.ok(BOT_COST.cell < BOT_COST.field && BOT_COST.field < BOT_COST.gs);
});

test('fleet led: the threads’ figures are one: counts summed, each wait’s spread, and a line that says them', () => {
  const part = (n) => ({ fighters: n, field: 10, crossings: 2, asks: 3, stood: 2, refused: 1, swings: 9, verdicts: 8, landed: 3, blowsRefused: 1, foeSwings: 4, harms: 4, kills: 1, lists: 1, claims: 2, granted: 2, carried: 1, carryKept: 1, carryLost: 0, deaths: 0, rises: 0, waits: { verdict: [10, 20, 30], stood: [5], claim: [] } });
  assert.equal(mergeLed([null, undefined]), null);
  const m = mergeLed([part(4), null, part(6)]);
  assert.deepEqual([m.fighters, m.field, m.asks, m.kills, m.carryKept], [10, 20, 6, 2, 2]);
  assert.deepEqual(m.waits, { verdict: { n: 6, p50: 20, p99: 30, max: 30 }, stood: { n: 2, p50: 5, p99: 5, max: 5 }, claim: { n: 0, p50: null, p99: null, max: null } });
  assert.equal(ledLine(m), '20 bodies in cells, 4 crossings; 10 lead foes: 6 asked, 4 stood, 2 refused; 18 swings, 16 verdicts (20/30 ms): 6 landed, 2 refused; 8 foe swings, 8 blows taken; 2 kills, 2 lists, 4 claims, 4 granted (none); carried 2: kept 2, lost 0; 0 deaths, 0 rises');
  assert.equal(ledLine(null), '');
});

test('host sampler: a unit’s group, a thread’s line, the network’s bytes and the memory are read as Linux writes them', () => {
  assert.deepEqual(unitsOf('caddy'), ['caddy.service']);
  assert.deepEqual(unitsOf('dfo-beta-gs.service'), ['dfo-beta-gs.service']);
  assert.deepEqual(unitsOf('dfo-beta-relay@*', () => 'dfo-beta-relay@0.service loaded active running Daggerfall Online\n  dfo-beta-relay@1.service loaded active running Daggerfall Online\n\n3 loaded units listed.'), ['dfo-beta-relay@0.service', 'dfo-beta-relay@1.service']);
  assert.deepEqual(groupOf({ cpu: 'usage_usec 42034096\nuser_usec 1\n', memory: '4076863488\n' }), { cpuS: 42.034096, rssMb: 3888 });
  assert.equal(groupOf({ cpu: null, memory: '1' }), null);
  assert.deepEqual(groupOf({ cpu: 'usage_usec 5\n', memory: null }), { cpuS: 0.000005, rssMb: null });
  // a thread's name may hold spaces and brackets: the fields are counted from its last bracket
  const stat = '1387987 (Worker (3) x) S 1 1 1 0 -1 4194560 100 0 0 0 250 50 0 0 20 0 37 0 100 1 2';
  assert.deepEqual(threadOf(stat), { name: 'Worker (3) x', cpuS: 3 });
  assert.equal(threadOf('garbage'), null);
  const dev = 'Inter-|   Receive\n face |bytes\n    lo: 500 1 0 0 0 0 0 0 600 1 0 0 0 0 0 0\n  eth0: 1000 2 0 0 0 0 0 0 2000 3 0 0 0 0 0 0\n   wg0: 10 1 0 0 0 0 0 0 20 1 0 0 0 0 0 0\n';
  assert.deepEqual(netOf(dev), { rx: 1010, tx: 2020 });
  assert.deepEqual(memOf('MemTotal:       2048 kB\nMemFree: 1 kB\nMemAvailable:   1024 kB\n'), { availMb: 1, totalMb: 2 });
});

// ---- the run's report (tools/loadReport.mjs): the fleet's row, the game server's journal and each host's samples ----
test('load report: the game server’s own lines are read, and a step’s window gives the main loop and each worker at its worst, the refusals by reason and the seat lines by kind', async () => {
  const { mainLine, workerLine, journalOf, gsOf } = await import('../../tools/loadReport.mjs');
  assert.deepEqual(mainLine('main: seats 12 workers 24/24 loop p50 0.07 ms p99 0.68 ms max 1.06 ms busy 3% rss 4776 MB'), { seats: 12, workers: 24, of: 24, p50: 0.07, p99: 0.68, max: 1.06, busy: 3, rssMb: 4776 });
  assert.equal(mainLine('worker 1: rooms 0'), null);
  assert.deepEqual(workerLine('worker 3: rooms 2 seats 9 ticks 200 p50 0.10 ms p99 1.50 ms late p99 0.07 ms busy 12% heap 107 MB builds waiting 1 lines dropped 4'), { worker: 3, rooms: 2, seats: 9, ticks: 200, p50: 0.1, p99: 1.5, late: 0.07, busy: 12, heapMb: 107, builds: 1, dropped: 4 });
  const host = 'box node[77]:';
  const text = [
    `1000.000000 ${host} main: seats 5 workers 24/24 loop p50 0.07 ms p99 0.50 ms max 1.00 ms busy 1% rss 4000 MB`,
    `1010.000000 ${host} main: seats 9 workers 24/24 loop p50 0.07 ms p99 2.50 ms max 9.00 ms busy 4% rss 4100 MB`,
    `1010.500000 ${host} worker 3: rooms 2 seats 9 ticks 200 p50 0.10 ms p99 1.50 ms late p99 0.07 ms busy 12% heap 107 MB builds waiting 1 lines dropped 4`,
    `1011.000000 ${host} worker 3: rooms 1 seats 4 ticks 200 p50 0.10 ms p99 0.50 ms late p99 3.00 ms busy 2% heap 150 MB builds waiting 0 lines dropped 1`,
    `1011.200000 ${host} worker 4: rooms 0 seats 0 ticks 200 p50 0.00 ms p99 0.00 ms late p99 0.01 ms busy 0% heap 90 MB builds waiting 0 lines dropped 0`,
    `1012.000000 ${host} stand: Load Bot 7 in world:12,27 asked for a 0: refused, too many asks`,
    `1013.000000 ${host} vitals: Load Bot 7 in world:12,27 fell (its own): the count at 5 of 30; no blow on it in 10 s`,
    `1014.000000 ${host} TypeError: something threw in a worker`,
    `2000.000000 ${host} main: seats 99 workers 24/24 loop p50 0.07 ms p99 99.00 ms max 99.00 ms busy 99% rss 9999 MB`,
    'not a journal line',
  ].join('\n');
  const lines = journalOf(text);
  assert.equal(lines.length, 9);
  assert.deepEqual(lines[0], [1_000_000, 'main: seats 5 workers 24/24 loop p50 0.07 ms p99 0.50 ms max 1.00 ms busy 1% rss 4000 MB']);
  const g = gsOf(lines, 1_000_000, 1_020_000);
  assert.deepEqual(g.main, { samples: 2, seats: 9, p99: 2.5, max: 9, busy: 4, rssMb: 4100 });
  assert.deepEqual([g.workers.n, g.workers.withSeats, g.workers.seatsMost, g.workers.roomsMost, g.workers.p99, g.workers.late, g.workers.busy, g.workers.heapMb, g.workers.builds, g.workers.dropped, g.workers.busiest.worker], [2, 1, 9, 2, 1.5, 3, 12, 150, 1, 5, 3]);
  assert.deepEqual(g.refusals, { 'stand: too many asks': 1 });
  assert.equal(g.kinds.fell, 1);
  assert.deepEqual([g.faultCount, g.faults[0]], [1, 'TypeError: something threw in a worker']);
  assert.equal(gsOf(lines, 5_000_000, 6_000_000).main, null, 'a window with no lines says so');
});

test('load report: a host’s samples in a step’s window give each service’s cores at the mean and the worst, its relays as one row, its busiest threads and what the machine had left', async () => {
  const { samplesOf, hostOf, stepOf, stepText } = await import('../../tools/loadReport.mjs');
  const unit = (gs, r0, r1) => ({ 'dfo-beta-gs.service': { cpuS: gs, rssMb: 4000 + gs }, 'dfo-beta-relay@0.service': { cpuS: r0, rssMb: 100 }, 'dfo-beta-relay@1.service': { cpuS: r1, rssMb: 120 } });
  const sample = (at, gs, r0, r1, t) => ({ at, load: [gs / 10, 0, 0], mem: { availMb: 100_000 - gs * 100, totalMb: 126_000 }, net: { rx: at * 1000, tx: at * 2000 }, units: unit(gs, r0, r1), threads: [[11, 'MainThread', t], [12, 'WorkerThread', t * 3]], sockets: gs * 10 });
  const text = [JSON.stringify({ at: 1, host: 'box', cores: 64, units: ['dfo-beta-gs.service'], every: 5000 }), JSON.stringify(sample(10_000, 0, 0, 0, 0)), JSON.stringify(sample(20_000, 20, 5, 1, 2)), JSON.stringify(sample(30_000, 30, 6, 6, 4)), JSON.stringify(sample(90_000, 99, 99, 99, 99))].join('\n');
  const { head, samples } = samplesOf(text);
  assert.deepEqual([head.host, head.cores, samples.length], ['box', 64, 4]);
  const h = hostOf(samples, 10_000, 30_000);
  assert.deepEqual([h.samples, h.seconds], [3, 20]);
  // the game server: 30 CPU seconds in 20 s, and 20 in its worst 10
  assert.deepEqual(h.units['dfo-beta-gs'], { n: 1, cores: 1.5, coresWorst: 2, oneWorst: 2, rssMb: 4030 });
  // two relays as one row: 12 CPU seconds in 20 s, 6 in the worst 10 (both spans), and one relay's worst alone
  assert.deepEqual(h.units['dfo-beta-relay@*'], { n: 2, cores: 0.6, coresWorst: 0.6, oneWorst: 0.5, rssMb: 220 });
  assert.deepEqual(h.threads, { n: 2, busiest: ['WorkerThread 0.6', 'MainThread 0.2'], over80: 0, over50: 1 });
  assert.deepEqual([h.load, h.memLeastMb, h.netMbS, h.sockets], [3, 97_000, { rx: 1, tx: 2 }, 300]);
  assert.equal(hostOf(samples, 40_000, 50_000), null, 'no two samples in the window');
  // a step: the fleet's row with what each source said in its seconds, and the lines a person reads
  const row = { bots: 100, played: { from: 10_000, to: 30_000 }, relay: { welcomed: 100, of: 100, p50: 50, p99: 90, held: 100, closes: {} }, gs: { welcomed: 100, of: 100, p50: 60, p99: 99, held: 100, want: 100, flags: 0, fixes: 0, closes: {} }, pose: { p50: 40, p99: 80 }, account: { calls: 9, errors: {} }, cpu: { threadMax: 0.4, loopP99Ms: 12, saturated: false } };
  const step = stepOf(row, { journal: [], box: samples, vps: [] });
  assert.deepEqual([step.bots, step.box.seconds, step.vps, step.gs.main], [100, 20, null, null]);
  const said = stepText(step).join('\n');
  assert.match(said, /== 100 bots/);
  assert.match(said, /the box: dfo-beta-gs 1\.5 cores \(worst 2\), 4030 MB; dfo-beta-relay@\* x2 0\.6 cores \(worst 0\.6, one 0\.5\), 220 MB; load 3, memory left 97000 MB/);
  assert.match(said, /the VPS: no samples/);
  assert.equal(/SATURATED/.test(said), false);
  assert.match(stepText(stepOf({ ...row, cpu: { ...row.cpu, saturated: true } })).join('\n'), /SATURATED/);
});
