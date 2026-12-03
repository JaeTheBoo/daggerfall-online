// The fleet's fighter (tools/lib/fightBot.mjs): the foes it fights, its pace and reach, the take it asks, and a step's
// merged feel.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  FightBrain,
  FIGHT,
  FIGHT_SWING_MS,
  startFighter,
  feelOfFighters,
  mergeFeel,
  feelLine,
} from '../../tools/lib/fightBot.mjs';
import { readGsClaim } from '../../src/net/gsWire.js';
import { WEAPON_REACH } from '../../src/combat/playerWeapon.js';

const ME = 'pload00001ab';
const foes = (records) => ({ t: 'foes', data: { k: 'dungeon:m1', f: records } });

test('fight bot: it fights a foe hunting it, or one hunting nobody whose number falls to it, never one hunting another', () => {
  const brain = new FightBrain({ rid: ME, rank: 1, of: 2 });
  brain.heard({ t: 'welcome', foes: true });
  brain.heard(
    foes([
      { i: 2, h: 10, f: [3, 0, 0], g: '' },
      { i: 3, h: 10, f: [2, 0, 0], g: 'pother0001' },
      { i: 4, h: 10, f: [6, 0, 0], g: ME },
      { i: 5, h: 10, f: [1, 0, 0] },
    ]),
  );
  assert.equal(brain.pick([0, 0, 0], 0).index, 5, 'the nearest it owns');
  brain.heard(foes([{ i: 5, d: 1, h: 0 }]));
  assert.equal(brain.pick([0, 0, 0], 0).index, 4, 'a dead one is no foe, and one hunting another is left');
  brain.heard(foes([{ i: 4, g: '' }]));
  assert.equal(brain.pick([0, 0, 0], 0), null, 'a foe that stops hunting it falls to its owner');
});

test('fight bot: it closes on its foe, swings only in reach and at its pace, and gives up on one it cannot reach', () => {
  const brain = new FightBrain({ rid: ME, rand: () => 0 });
  brain.heard(foes([{ i: 1, h: 10, f: [0, 0, 10], g: ME }]));
  const plan = brain.steer([0, 0, 0], 0);
  assert.deepEqual([plan.forward, plan.run, Math.round(plan.yaw * 100)], [1, true, 0]);
  const sent = [];
  const io = { sendHit: (data) => sent.push(data), send: () => true };
  brain.act([0, 0, 0], 0, io);
  assert.equal(sent.length, 0, 'out of reach');
  brain.heard(foes([{ i: 1, f: [0, 0, WEAPON_REACH * FIGHT.reachShare - 0.1] }]));
  brain.steer([0, 0, 0], 100);
  brain.act([0, 0, 0], 100, io);
  brain.act([0, 0, 0], 100 + FIGHT_SWING_MS - 1, io);
  brain.act([0, 0, 0], 100 + FIGHT_SWING_MS, io);
  assert.deepEqual(
    sent,
    [
      { i: 1, kind: 'melee' },
      { i: 1, kind: 'melee' },
    ],
    'one swing a pace',
  );
  brain.heard(foes([{ i: 1, f: [0, 0, 8] }]));
  brain.steer([0, 0, 0], 10_000);
  assert.equal(brain.steer([0, 0, 0], 10_000 + FIGHT.stuckMs), null, 'no closer in its time: let go a while');
  assert.equal(brain.pick([0, 0, 0], 10_000 + FIGHT.stuckMs + 1), null);
});

test("fight bot: at a foe it felled it asks the body's first place left, a claim the server reads, and asks once", () => {
  const brain = new FightBrain({ rid: ME, rand: () => 0 });
  brain.heard(foes([{ i: 7, h: 4, f: [1, 0, 0], g: ME }]));
  const sent = [];
  const io = { sendHit: () => true, send: (frame) => sent.push(frame) > 0 };
  brain.steer([0, 0, 0], 0);
  brain.act([0, 0, 0], 0, io);
  brain.heard(foes([{ i: 7, h: 0, d: 1 }]));
  brain.heard({ t: 'loot', l: [{ k: 'corpse:7', g: 3, lv: 2, tm: 99, h: 'abc', x: [0] }] });
  assert.equal(brain.tally.kills, 1);
  assert.equal(brain.steer([0, 0, 0], 2000).forward, 0, 'it stands at the body');
  brain.act([0, 0, 0], 2000, { ...io, settledAt: 1000 });
  assert.equal(sent.length, 0, 'not yet settled after a jump');
  brain.act([0, 0, 0], 3000, { ...io, settledAt: 1000 });
  assert.equal(sent.length, 1);
  const claim = readGsClaim(sent[0]);
  assert.ok(claim, 'a claim the server reads');
  assert.deepEqual([claim.k, claim.q[0].p, claim.q[0].n], ['corpse:7', 1, 1]);
  brain.act([0, 0, 0], 3500, io);
  assert.equal(sent.length, 1, 'once while it waits');
  brain.heard({ t: 'loot', l: [{ k: 'corpse:7', g: 3, lv: 2, tm: 99, h: 'abc', x: [0, 1], y: [[claim.q[0].id, 1]] }] });
  assert.deepEqual([brain.tally.verdicts, brain.tally.granted], [1, 1]);
  assert.equal(brain.pick([0, 0, 0], 4000), null, 'a body taken from is done');
});

test("fight bot: its socket's frames feed its feel and brain, and a step merges every fighter's samples and counts", () => {
  const clock = { at: 0 };
  const sent = [];
  const pongs = {};
  const sock = {
    readyState: 1,
    send: (text) => sent.push(text),
    ping: (data) => sent.push(`ping ${data}`),
    on: (name, fn) => (pongs[name] = fn),
  };
  const one = startFighter({ rid: ME, level: null, pos: () => [0, 0, 0], sendHit: () => true, now: () => clock.at });
  one.tap(sock);
  one.act();
  assert.ok(sent.includes('ping 1'));
  clock.at = 40;
  pongs.pong(Buffer.from('1'));
  one.said('{"t":"in","f":[]}');
  one.heard(JSON.stringify({ t: 'welcome', foes: true }));
  one.heard(JSON.stringify(foes([{ i: 1, h: 9, f: [0, 0, 0] }])));
  one.said(JSON.stringify({ t: 'hit', i: 1, kind: 'melee' }));
  clock.at = 140;
  one.heard(JSON.stringify(foes([{ i: 1, h: 5 }])));
  const part = feelOfFighters([one]);
  assert.deepEqual([part.samples.roundTrip, part.samples.blow, part.counts.blows], [[40], [100], 1]);
  const merged = mergeFeel([part, part, null]);
  assert.equal(merged.bots, 2);
  assert.deepEqual(merged.measures.blow, { unit: 'ms', n: 2, p50: 100, p95: 100, p99: 100 });
  assert.match(feelLine(merged), /^feel 2 bots: roundTrip 40\/40\/40 \(2\) blow 100\/100\/100 \(2\)/);
  one.reset();
  assert.equal(one.feel.counts.blows, 0);
});
