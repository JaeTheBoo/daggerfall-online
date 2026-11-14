// A fleet run from two machines (tools/loadFleet.mjs --part, --sync): each builds the whole plan and plays its own
// lots of it, every step on one wall clock, and the report (tools/loadReport.mjs) reads the parts as one run. A part
// that skewed the plan's mix, or steps that drifted apart, would make the two machines' figures two different tests.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { partOf, inPart, syncSchedule, threadsFor } from '../../tools/lib/fleetPlan.mjs';
import { parseFleetArgs } from '../../tools/loadFleet.mjs';
import { stepOf, stepText } from '../../tools/loadReport.mjs';

test('a part is lots of a count: 0/5 a fifth, 1,2,3,4/5 the rest, and nothing else is taken', () => {
  assert.equal(partOf(''), null);
  assert.deepEqual(partOf('0/5'), { mod: 5, set: new Set([0]) });
  assert.deepEqual(partOf('1,2,3,4/5'), { mod: 5, set: new Set([1, 2, 3, 4]) });
  for (const bad of ['5/5', '0/1', '0,1/2', 'a/5', '0/', '1-4/5', '0/5/2']) assert.throws(() => partOf(bad), /--part takes lots/, bad);
  assert.equal(inPart(null, 7), true, 'the whole fleet plays every bot');
});

test('the parts of a fleet share its bots out: each bot to one part, a fifth to the fifth, and each part with the plan’s own mix of roles', () => {
  const small = partOf('0/5');
  const rest = partOf('1,2,3,4/5');
  const all = Array.from({ length: 1500 }, (_, n) => n);
  for (const n of all) assert.notEqual(inPart(small, n), inPart(rest, n), `bot ${n} falls to one part`);
  const mine = all.filter((n) => inPart(small, n));
  assert.ok(Math.abs(mine.length / all.length - 0.2) < 0.03, `a fifth: ${mine.length}`);
  // a bot's role goes by its number's remainder (three in ten fight, seven in ten walk): a part keeps those shares,
  // where every fifth number would make half its bots fighters
  const share = (list, most) => list.filter((n) => n % 10 < most).length / list.length;
  assert.ok(Math.abs(share(mine, 3) - 0.3) < 0.06, `fighters ${share(mine, 3)}`);
  assert.ok(Math.abs(share(mine, 7) - 0.7) < 0.06, `walkers ${share(mine, 7)}`);
  // and each step of a ramp gives the part about its fifth
  for (const [from, to] of [[0, 100], [100, 500], [500, 1000], [1000, 1500]]) {
    const got = mine.filter((n) => n >= from && n < to).length / (to - from);
    assert.ok(Math.abs(got - 0.2) < 0.08, `bots ${from} to ${to}: ${got}`);
  }
  // a part's bots are dealt to its own threads by their numbers in the whole plan
  const plan = all.slice(0, 40).map((n) => ({ n, kind: 'town', room: `world:${n % 3},0`, gs: false }));
  const lists = threadsFor(plan.filter((b) => inPart(small, b.n)), 2);
  assert.deepEqual(lists.flat().sort((a, b) => a - b), plan.filter((b) => inPart(small, b.n)).map((b) => b.n));
});

test('the clock of a ramp: each step joins, plays and ends at seconds every part works out alike', () => {
  const s = syncSchedule([100, 500, 1500], { at: 1000, rate: 4, welcomeWait: 60, hold: 300, gap: 120 });
  assert.deepEqual(s, [
    { step: 100, joinAt: 1_000_000, holdAt: 1_085_000, endAt: 1_385_000 },
    { step: 500, joinAt: 1_505_000, holdAt: 1_665_000, endAt: 1_965_000 },
    { step: 1500, joinAt: 2_085_000, holdAt: 2_395_000, endAt: 2_695_000 },
  ]);
});

test('the fleet’s knobs: a part and its clock are taken, a part that is none is refused', () => {
  const o = parseFleetArgs(['--steps', '100,500', '--part', '1,2,3,4/5', '--sync', '1763000000', '--sync-gap', '90']);
  assert.deepEqual([o.part, o.partOf.mod, [...o.partOf.set], o.sync, o['sync-gap']], ['1,2,3,4/5', 5, [1, 2, 3, 4], 1763000000, 90]);
  assert.equal(parseFleetArgs(['--steps', '100']).partOf, null);
  assert.throws(() => parseFleetArgs(['--part', '7/5']), /--part takes lots/);
  assert.throws(() => parseFleetArgs(['--sync', '-1']), /cannot be negative/);
  for (const gone of ['--ws', '--deflate']) assert.throws(() => parseFleetArgs([gone, '1']), /unknown argument/, gone);
});

test('the report reads two parts as one step: the bots summed, each part’s own lines named, the hosts cut to the time both played', () => {
  const row = (bots, from, to, late = 0) => ({
    bots, whole: 500, late, played: { from, to },
    relay: { welcomed: bots, of: bots, p50: 50, p99: 90, held: bots, closes: {} },
    gs: { welcomed: 3, of: 3, p50: 40, p99: 80, held: 3, want: 3, flags: 0, fixes: 0, closes: {} },
    pose: { p50: 60, p99: 200 }, account: { calls: 9, errors: {} }, cpu: { threadMax: 0.4, loopP99Ms: 12, saturated: false },
  });
  const sample = (at, cpuS) => ({ at, load: [1, 1, 1], mem: { availMb: 9000, totalMb: 10000 }, net: { rx: at, tx: at }, units: { 'dfo-beta-gs.service': { cpuS, rssMb: 100 } }, sockets: 5 });
  const box = [sample(900, 0), sample(1000, 10), sample(2000, 20), sample(3000, 30), sample(4000, 90)];
  const s = stepOf(row(100, 1000, 3500), { box }, [{ name: 'the box’s bots', row: row(400, 1500, 3000, 7) }]);
  assert.equal(s.bots, 500);
  assert.deepEqual(s.played, { from: 1500, to: 3000 }, 'the time both parts played');
  assert.deepEqual([s.box.samples, s.box.units['dfo-beta-gs'].cores], [2, 10], 'the samples inside it only');
  const text = stepText(s, 'the VPS’s bots').join('\n');
  assert.match(text, /^== 500 bots\n the VPS’s bots: 100 bots\n {2}joined: relay 100\/100/);
  assert.match(text, /\n the box’s bots: 400 bots, joined 7 s late\n {2}joined: relay 400\/400/);
  // one part alone reads as it always did: no part's name, its own time
  const alone = stepOf(row(100, 1000, 3500), { box });
  assert.deepEqual([alone.bots, alone.played, alone.others], [100, { from: 1000, to: 3500 }, []]);
  assert.doesNotMatch(stepText(alone).join('\n'), /bots: 100 bots/);
});
