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
  const part = (n) => ({ fighters: n, field: 10, crossings: 2, asks: 3, stood: 2, refused: 1, swings: 9, verdicts: 8, foeSwings: 4, harms: 4, kills: 1, lists: 1, claims: 2, granted: 2, carried: 1, carryKept: 1, carryLost: 0, deaths: 0, rises: 0, waits: { verdict: [10, 20, 30], stood: [5], claim: [] } });
  assert.equal(mergeLed([null, undefined]), null);
  const m = mergeLed([part(4), null, part(6)]);
  assert.deepEqual([m.fighters, m.field, m.asks, m.kills, m.carryKept], [10, 20, 6, 2, 2]);
  assert.deepEqual(m.waits, { verdict: { n: 6, p50: 20, p99: 30, max: 30 }, stood: { n: 2, p50: 5, p99: 5, max: 5 }, claim: { n: 0, p50: null, p99: null, max: null } });
  assert.equal(ledLine(m), '20 bodies in cells, 4 crossings; 10 lead foes: 6 asked, 4 stood, 2 refused; 18 swings, 16 verdicts (20/30 ms); 8 foe swings, 8 blows taken; 2 kills, 2 lists, 4 claims, 4 granted (none); carried 2: kept 2, lost 0; 0 deaths, 0 rises');
  assert.equal(ledLine(null), '');
});

test('host sampler: a unit’s group, a thread’s line, the network’s bytes and the memory are read as Linux writes them', () => {
  assert.deepEqual(unitsOf('caddy'), ['caddy.service']);
  assert.deepEqual(unitsOf('dfo-beta-gs.service'), ['dfo-beta-gs.service']);
  assert.deepEqual(unitsOf('dfo-beta-relay@*', () => 'dfo-beta-relay@0.service loaded active running DFO\n  dfo-beta-relay@1.service loaded active running DFO\n\n3 loaded units listed.'), ['dfo-beta-relay@0.service', 'dfo-beta-relay@1.service']);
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
