// A server foe's wind-ups (game-server/src/windups.js): its brain winds up at the seat it hunts, the foes frame carries
// the wind-up as a room host's record does, a client draws it on its puppet, and the blow's harm comes at the landing,
// judged where the seat's shadow stands then. A seat with a measured lag is held for it (seatLag.js), so the landing is
// judged where the seat stood when its own screen showed it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { WebSocket } from 'ws';
import { mintToken, importPublicKeyB64 } from '../../src/net/identityToken.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { encodeFrame, readInputBatch } from '../../src/net/gsWire.js';
import { validFoeRecord } from '../../src/net/wire.js';
import { stockSheet } from '../../game-server/src/character.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { MovementShadow } from '../../game-server/src/shadow.js';
import { createGameServer } from '../../game-server/src/gameServer.js';
import { LagMeter, LAG_MAX_MS, SeatTrail, noteLag } from '../../game-server/src/seatLag.js';
import { HOLD_MARGIN_MS, HOLD_MAX_MS, holdOf, holdWindup } from '../../game-server/src/windups.js';
import { tacticsNow } from '../../src/ai/tacticsClock.js';
import { LOCAL_TARGET, TACT } from '../../src/ai/tactics.js';
import { BLOW, inBlow, liveBlows, resetBlows, windupNear, withBlowRoom } from '../../src/ai/foeBlows.js';
import { WIRE_KINDS, WIRE_LANDED, WIRE_LANDED_S, applyBlowRecord, puppetBlow, puppetBlowTurn } from '../../src/ai/puppetBlows.js';
import { punishSeconds } from '../../src/ai/tells.js';
import { VIT_ACK_MS } from '../../game-server/src/seatVitals.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';
const CLASS_ROOM = 'dungeon:m187853213';
/** A beast whose one telegraphed shape is the lunge. */
const GRIZZLY = 4;
/** A class archer: of the tier, it aims its shots. */
const ARCHER = 130;

/** The same rolls every run. */
function seeded(seed = 7) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

const random = Math.random;
/** The brain's own dice seeded, so its wind-ups, feints and chains come the same every run. */
function seedBrain(t, seed = 11) {
  Math.random = seeded(seed);
  t.after(() => (Math.random = random));
}

/** The formula pinned to `dmg`. */
function pinnedRoll(t, dmg) {
  registerFormulaOverride('calculateAttackDamage', () => dmg);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
}

/** A floor 40 m square at y 0 and a wall across x = 3. */
function walled() {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const wall = [3, 0, -20, 3, 4, -20, 3, 4, 20, 3, 0, -20, 3, 4, 20, 3, 0, 20];
  const back = [3, 0, -20, 3, 4, 20, 3, 4, -20, 3, 0, -20, 3, 0, 20, 3, 4, 20];
  return colliderOfPlace({ v: 1, room: CEMETERY, buckets: [{ key: 'floor', tris: floor }, { key: 'wall', tris: [...wall, ...back] }] });
}

/** The cemetery's foes all dead but one of `kind` at each of `spots` in the walled room, at `level`. */
async function foesAt(spots, kind = GRIZZLY, level = 12) {
  const foes = new RoomFoes({ level: dungeonLevel(files, CEMETERY), rolls: seeded() });
  await foes.stand(5);
  for (const f of foes.foes) f.dead = true;
  foes.level = { ...foes.level, collider: walled() };
  const stood = [];
  for (const [k, at] of spots.entries()) {
    const f = await foes._build({ mobileType: kind, gender: 'unspecified', x: at[0], y: at[1], z: at[2], spawnDistanceType: 0 }, level);
    f.i = k;
    f.entity.level = level;
    for (let a = 0; a < 3; a++) f.ai.feet[a] = at[a];
    foes.foes[k] = f;
    stood.push(f);
  }
  return { foes, stood };
}

/** A seat the room table holds at `pos`, its movement not replayed; each frame it is sent is kept with the brain's time. */
function tableSeat(n, pos) {
  const sent = [];
  return {
    rid: `seat000${n}`,
    account: `acct-${n}`,
    sheet: stockSheet(),
    sent,
    send: (frame) => sent.push({ at: tacticsNow(), frame }),
    shadow: { anchored: true, yaw: 0, motor: { pos: [...pos], height: 1.8 }, step() {} },
  };
}

/** A table holding each of `rooms` ([key, foes, seat]), and a step that runs it one 50 ms tick. */
function tableOf(rooms) {
  const table = new RoomTable();
  for (const [key, foes, seat] of rooms) table.join(key, seat).foes = foes;
  let tick = 0;
  return () => table.step(++tick * 50);
}

/** Steps until `done` holds, at most `max` ticks; answers whether it did. */
function stepUntil(step, done, max = 2400) {
  for (let k = 0; k < max && !done(); k++) step();
  return done();
}

/** Foe `i`'s records in the foes frames `seat` was sent, each with the brain's time it went. */
const recordsOf = (seat, i) =>
  seat.sent
    .filter((s) => s.frame.t === 'foes')
    .flatMap((s) => s.frame.data.f.filter((r) => r.i === i).map((r) => ({ at: s.at, full: s.frame.data.lc != null, r })));
/** The harm frames `seat` was sent. */
const harmsOf = (seat) => seat.sent.filter((s) => s.frame.t === 'harm');

/**
 * A grizzly of the tier winds up its lunge at a seat beside it and lands it, the seat standing still. Halfway through,
 * a seat joins and the room owes a full frame. Answers the foe, the seat, the blow and the brain's times it began and
 * landed.
 */
async function lungeLanded(t) {
  seedBrain(t);
  pinnedRoll(t, 10);
  const {
    foes,
    stood: [f],
  } = await foesAt([[-5, 0, -5]]);
  const seat = tableSeat(1, [-5, 0, -3.4]);
  const step = tableOf([[CEMETERY, foes, seat]]);
  assert.ok(stepUntil(step, () => f.ai._tac?.state === 'windup'), 'it wound up');
  const b = f.ai._tac.blow;
  const live = { inRoom: withBlowRoom(foes, () => liveBlows().get(f.ai)), onClient: liveBlows().size };
  stepUntil(step, () => tacticsNow() >= (b.start + b.land) / 2);
  foes.owed = true;
  stepUntil(step, () => tacticsNow() >= b.land + WIRE_LANDED_S + 0.3);
  return { foes, f, seat, b, live };
}

test('windups: a foe of the tier winds up at the seat it hunts, on its room\'s own live blows, and its harm comes at the landing and not before', { skip }, async (t) => {
  const { f, seat, b, live } = await lungeLanded(t);
  assert.equal(b.kind, 'lunge');
  assert.equal(f.target, seat);
  assert.equal(b.key, LOCAL_TARGET, 'at the seat it hunts, which its brain reads as its player');
  assert.ok(inBlow(b, seat.shadow.motor.pos[0], seat.shadow.motor.pos[2]), 'its mark lies over the seat');
  assert.equal(live.inRoom, b, 'on the room\'s own live blows');
  assert.equal(live.onClient, 0, 'and none on the set a client keeps');
  const harms = harmsOf(seat);
  assert.deepEqual(harms.filter((h) => h.at > b.start && h.at < b.land), [], 'no harm while it winds up');
  const landed = harms.find((h) => h.at >= b.land);
  assert.ok(landed && landed.at - b.land <= 0.25, 'the harm comes as it lands');
  assert.equal(landed.frame.dmg, Math.round(10 * b.mult), 'weighed by its shape');
  assert.equal(landed.frame.far, undefined);
});

test('windups: the foes frame carries the wind-up while it winds up, its landing for a moment after, then nothing', { skip }, async (t) => {
  const { f, seat, b } = await lungeLanded(t);
  const recs = recordsOf(seat, f.i);
  const first = recs.find((x) => x.r.wk !== undefined);
  assert.ok(first, 'a record carried it');
  const { at, r } = first;
  assert.ok(at >= b.start && at - b.start <= 0.15, 'from the next frame');
  assert.deepEqual(validFoeRecord(r), r, 'a record the wire takes');
  assert.equal(WIRE_KINDS[r.wk & 7], 'lunge');
  assert.equal(r.wk & WIRE_LANDED, 0);
  assert.equal(r.wn, b.n);
  assert.ok(Math.abs(r.wy - b.yaw) <= 0.001);
  assert.ok(r.wo.every((v, a) => Math.abs(v - b.origin[a]) <= 0.01), 'wound up where the foe stands');
  assert.ok(Math.abs(at + r.wl / 1000 - b.land) <= 0.001, 'landing when the server\'s lands');
  assert.equal(r.g, seat.rid, 'at the seat it hunts');
  const live = recs.filter((x) => x.r.wk !== undefined && (x.r.wk & WIRE_LANDED) === 0);
  assert.ok(
    live.every((x) => x.at < b.land && x.r.wn === b.n && x.r.wk === r.wk && Math.abs(x.at + x.r.wl / 1000 - b.land) <= 0.001),
    'each record before the landing says the same blow and landing',
  );
  assert.equal(live.filter((x) => !x.full).length, 1, 'a delta sends it once, not each frame');
  const said = recs.filter((x) => x.r.wk !== undefined && (x.r.wk & WIRE_LANDED) !== 0);
  assert.ok(said.length > 0, 'its landing said');
  assert.ok(
    said.every((x) => x.r.wn === b.n && x.r.wl === 0 && x.at >= b.land && x.at - b.land <= WIRE_LANDED_S + 0.15),
    'for a moment after it lands',
  );
  const after = recs.filter((x) => x.at > said.at(-1).at);
  assert.ok(after.length > 0 && after.every((x) => x.r.wk === undefined && x.r.wl === undefined), 'then the fields go');
});

test('windups: a client draws the server\'s wind-up on its puppet; one who joins halfway draws the rest, and a landing said is drawn as none', { skip }, async (t) => {
  const { f, seat, b } = await lungeLanded(t);
  t.after(resetBlows);
  const recs = recordsOf(seat, f.i);
  const { at, r } = recs.find((x) => x.r.wk !== undefined);
  const feet = seat.shadow.motor.pos;
  const puppet = { feet: [...f.ai.feet] };
  applyBlowRecord(puppet, r, { origin: r.wo, me: r.g === seat.rid, now: at });
  const mark = puppetBlow(puppet);
  assert.equal(mark?.kind, 'lunge', 'its mark drawn');
  assert.ok(Math.abs(mark.land - b.land) <= 0.002, 'landing when the server\'s does');
  assert.equal(puppetBlowTurn(puppet, feet, at + 0.05).hold, true, 'its arm held');
  puppetBlowTurn(puppet, feet, b.land);
  assert.equal(puppet._blowVerdict, true, 'judged on my feet for my own cues');
  const joined = recs.find((x) => x.full && x.at > b.start && x.at < b.land);
  assert.ok(joined?.r.wk !== undefined, 'a full frame halfway carries it');
  const late = { feet: [...f.ai.feet] };
  applyBlowRecord(late, joined.r, { origin: joined.r.wo, me: true, now: joined.at });
  const rest = puppetBlow(late);
  assert.ok(Math.abs(rest.land - b.land) <= 0.002, 'the joiner\'s lands with it');
  assert.ok(rest.start < joined.at - 0.1, 'drawn part-filled');
  assert.ok(rest.land - rest.start >= BLOW.lunge.windup - 1e-9);
  const said = recs.find((x) => x.r.wk !== undefined && (x.r.wk & WIRE_LANDED) !== 0);
  const fresh = { feet: [...f.ai.feet] };
  applyBlowRecord(fresh, said.r, { origin: said.r.wo, me: true, now: said.at });
  assert.equal(puppetBlow(fresh), null, 'a landing it never saw wound up draws nothing');
});

test('windups: the server judges the landing at its own time from the seat\'s shadow: out of the mark by then, it misses and overreaches; out after, it lands', { skip }, async (t) => {
  seedBrain(t);
  pinnedRoll(t, 10);
  const {
    foes,
    stood: [f],
  } = await foesAt([[-5, 0, -5]]);
  const home = [-5, 0, -3.4];
  const seat = tableSeat(1, home);
  const pos = seat.shadow.motor.pos;
  const step = tableOf([[CEMETERY, foes, seat]]);
  assert.ok(stepUntil(step, () => f.ai._tac?.state === 'windup'), 'it wound up');
  const b = f.ai._tac.blow;
  assert.ok(stepUntil(step, () => b.lateIn != null), 'its late sample taken');
  assert.equal(b.lateIn, true, 'the seat was in its mark late');
  // A step aside, past the lunge's width, before its landing
  const side = [Math.cos(b.yaw), -Math.sin(b.yaw)];
  pos[0] += side[0] * 3;
  pos[2] += side[1] * 3;
  assert.equal(inBlow(b, pos[0], pos[2]), false);
  assert.ok(tacticsNow() < b.land, 'before it lands');
  stepUntil(step, () => f.ai._tac.state !== 'windup');
  const s = f.ai._tac;
  assert.equal(s.state, 'overreach', 'it missed');
  assert.ok(Math.abs(s.until - s.landed.at - punishSeconds('lunge', b.guard, true)) < 1e-9, 'a perfect dodge\'s window');
  stepUntil(step, () => harmsOf(seat).some((h) => h.at >= b.land));
  assert.deepEqual(harmsOf(seat).find((h) => h.at >= b.land).frame, { t: 'harm', i: f.i, dmg: 0, far: 1 }, 'its blow a miss');
  stepUntil(step, () => tacticsNow() > b.land + 0.2);
  assert.ok(recordsOf(seat, f.i).some((x) => x.at > b.land && x.r.ws === 2), 'the overreach told');

  // The next wind-up: the seat back in its mark, and out of it and of any reach only as the server rolls the blow
  pos.splice(0, 3, ...home);
  assert.ok(stepUntil(step, () => f.ai._tac?.state === 'windup' && f.ai._tac.blow !== b), 'it wound up again');
  const next = f.ai._tac.blow;
  const roll = foes.blow.bind(foes);
  let away = null;
  foes.blow = (foe, at, nowMs) => {
    if (foe === f && f.ai._blowVerdict === true && !away) {
      pos[0] += Math.cos(next.yaw) * 3;
      pos[2] -= Math.sin(next.yaw) * 3;
      away = [...pos];
    }
    return roll(foe, at, nowMs);
  };
  stepUntil(step, () => harmsOf(seat).some((h) => h.at >= next.land));
  assert.ok(away && !inBlow(next, away[0], away[2]), 'the seat stood out of its mark as the blow was rolled');
  assert.ok(Math.hypot(away[0] - f.ai.feet[0], away[2] - f.ai.feet[2]) > 3, 'and past any reach');
  assert.equal(harmsOf(seat).find((h) => h.at >= next.land).frame.dmg, Math.round(10 * next.mult), 'yet it lands: its landing judged it');
});

test('windups: a foe killed as it winds up takes its mark with it, from its room\'s live blows and from each client\'s puppet', { skip }, async (t) => {
  seedBrain(t);
  t.after(resetBlows);
  const {
    foes,
    stood: [f],
  } = await foesAt([[-5, 0, -5]]);
  const seat = tableSeat(1, [-5, 0, -3.4]);
  const step = tableOf([[CEMETERY, foes, seat]]);
  assert.ok(stepUntil(step, () => f.ai._tac?.state === 'windup'), 'it wound up');
  const b = f.ai._tac.blow;
  stepUntil(step, () => tacticsNow() >= b.start + 0.2);
  assert.equal(withBlowRoom(foes, () => liveBlows().has(f.ai)), true);
  const killed = tacticsNow();
  foes._land(f, seat, 1e9, foes.nowMs);
  assert.equal(f.dead, true);
  assert.equal(withBlowRoom(foes, () => liveBlows().has(f.ai)), false, 'its mark gone from its room');
  stepUntil(step, () => tacticsNow() >= killed + 0.2);
  const recs = recordsOf(seat, f.i);
  const wound = recs.find((x) => x.r.wk !== undefined);
  const dead = recs.filter((x) => x.at > killed);
  assert.ok(dead.length > 0 && dead.every((x) => x.r.wk === undefined && x.r.ws === undefined), 'its record says no wind-up');
  const puppet = { feet: [...b.origin] };
  applyBlowRecord(puppet, wound.r, { origin: wound.r.wo, me: true, now: wound.at });
  applyBlowRecord(puppet, dead[0].r, { origin: null, me: true, now: dead[0].at });
  assert.equal(puppetBlow(puppet), null, 'and a client\'s mark goes');
  assert.equal(puppetBlowTurn(puppet, seat.shadow.motor.pos, dead[0].at).hold, 'cancel', 'its held arm dropped');
});

test('windups: rooms on one thread keep their own live blows: a wind-up in one is near no body in another, and none is the client\'s', { skip }, async (t) => {
  seedBrain(t);
  resetBlows();
  const rooms = [await foesAt([[-5, 0, -5]]), await foesAt([[-5, 0, -5]])];
  const seats = [tableSeat(1, [-5, 0, -3.4]), tableSeat(2, [-5, 0, -3.4])];
  const step = tableOf([
    [CEMETERY, rooms[0].foes, seats[0]],
    [CLASS_ROOM, rooms[1].foes, seats[1]],
  ]);
  const winding = (k) => rooms[k].stood[0].ai._tac?.state === 'windup';
  let leaked = 0;
  const wound = stepUntil(step, () => {
    leaked += liveBlows().size;
    return winding(0) || winding(1);
  });
  assert.ok(wound, 'a foe wound up');
  const [own, other] = winding(0) ? rooms : [rooms[1], rooms[0]];
  const feet = seats[0].shadow.motor.pos;
  const now = tacticsNow();
  assert.equal(withBlowRoom(own.foes, () => windupNear(feet, now)), true, 'near the body in its own room');
  assert.equal(withBlowRoom(other.foes, () => windupNear(feet, now, other.stood[0].ai)), false, 'near none in the other, at the same spot');
  assert.equal(windupNear(feet, now), false, 'nor on the set a client keeps');
  assert.equal(leaked, 0);
});

test('windups: the shadow keeps the way its player last looked, and a waiting foe the seat turns its back on comes in', { skip }, async (t) => {
  const still = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };
  let clock = 1000;
  const trail = new SeatTrail();
  const shadow = new MovementShadow({ level: { collider: walled() }, stats: { speed: 50, running: 30, swimming: 30 }, report: () => {}, clock: () => clock, trail });
  const frames = [0.25, 0.75, 1.25].map((yaw) => encodeFrame(1 / 60, still, yaw, 0));
  shadow.push(readInputBatch({ t: 'in', f: frames, p: [0, 0, 0], w: null }));
  clock = 1040;
  shadow.push(readInputBatch({ t: 'in', f: frames, p: [1, 0, 0], w: null, free: true, at: 1 }));
  shadow.step(1050);
  assert.equal(shadow.yaw, 1.25, 'its batch\'s last frame');
  assert.deepEqual([trail.n, trail.at[0], trail.at[1]], [2, 1000, 1040], 'each batch noted on the trail as it arrived, by the server clock and not by its own word');
  assert.deepEqual(trail.seen(1020), { feet: [0.5, 0, 0], yaw: 1.25 }, 'the body between the two');

  // Below the tier, so no wind-up comes between
  seedBrain(t);
  const { foes, stood } = await foesAt(
    [
      [-5, 0, -5],
      [-8, 0, -4],
      [-2, 0, -4],
    ],
    GRIZZLY,
    5,
  );
  const seat = tableSeat(1, [-5, 0, 5]);
  const pos = seat.shadow.motor.pos;
  const step = tableOf([[CEMETERY, foes, seat]]);
  const dist = (f) => Math.hypot(f.ai.feet[0] - pos[0], f.ai.feet[2] - pos[2]);
  const atRing = (f) => dist(f) <= (f.ai.stopDistance ?? 2.25) + TACT.RING_GAP + TACT.RING_SLACK;
  // The seat faces the foes as they come
  seat.shadow.yaw = Math.PI;
  let w = null;
  assert.ok(stepUntil(step, () => !!(w = stood.find((f) => f.ai._tac?.state === 'wait' && atRing(f))), 200), 'two foes on its tokens, one waits at the ring');
  const face = (toward) => {
    const yaw = Math.atan2(w.ai.feet[0] - pos[0], w.ai.feet[2] - pos[2]);
    seat.shadow.yaw = toward ? yaw : yaw + Math.PI;
  };
  for (let k = 0; k < 10; k++) {
    face(true);
    step();
    assert.equal(w.ai._tac.state, 'wait', 'faced, it holds the ring');
  }
  assert.ok(
    stepUntil(step, () => (face(false), w.ai._tac.state === 'engage'), 3),
    'its back turned, it comes in',
  );
  const holders = stood.filter((f) => f !== w);
  assert.ok(holders.every((f) => ['engage', 'swing'].includes(f.ai._tac.state)), 'while the two on its tokens still hold them');
});

test('windups: an elite archer winds up its aimed shot at the seat, the frame carries its line, and the shot it looses is aimed', { skip }, async (t) => {
  seedBrain(t, 3);
  const {
    foes,
    stood: [f],
  } = await foesAt([[-5, 0, -5]], ARCHER);
  f.entity.eliteFoe = true;
  const seat = tableSeat(1, [-5, 0, 5]);
  const loosed = [];
  const launch = foes.shots.flights.launch.bind(foes.shots.flights);
  foes.shots.flights.launch = (spec) => {
    loosed.push({ at: tacticsNow(), aimed: spec.data?.aimed === true });
    return launch(spec);
  };
  const step = tableOf([[CEMETERY, foes, seat]]);
  assert.ok(stepUntil(step, () => f.ai._tac?.state === 'windup'), 'it wound up');
  const b = f.ai._tac.blow;
  assert.equal(b.kind, 'aimed');
  stepUntil(step, () => tacticsNow() >= b.land + 1);
  const r = recordsOf(seat, f.i).find((x) => x.r.wk !== undefined)?.r;
  assert.equal(WIRE_KINDS[r.wk & 7], 'aimed');
  assert.ok(Math.abs(r.wp - b.ahead) <= 0.01, 'its line\'s length');
  const shot = loosed.find((x) => x.at >= b.land);
  assert.ok(shot?.aimed, 'loosed at its landing, aimed');
  assert.deepEqual(loosed.filter((x) => x.at > b.start && x.at < b.land), [], 'and nothing loosed while it aims');
});

/**
 * A grizzly of the tier winds up its lunge at a seat whose client is `rtt` ms away, half each way, and which claims a
 * lag of `claimed` ms (none: no measure). Each tick the server gets the client's place from `rtt / 2` ago, stamped as
 * it arrives. The client steps 3 m aside `leave` s after its own screen shows the landing. `during` runs once in the
 * hold, past the landing the record tells. A `twin` seat stands where the seat stood, unmeasured, behind it in the
 * room. A `blind` seat's trail keeps nothing, so the brain reads it where the server believes it at each tick.
 * Answers the foe, the seat, the twin, the blow, the told landing, the brain's time it landed, and the seat's first
 * harm from it with the brain's time it went.
 */
async function laggedLunge(t, { rtt = 120, claimed = rtt, leave = Infinity, during = null, twin = false, blind = false } = {}) {
  seedBrain(t);
  pinnedRoll(t, 10);
  const {
    foes,
    stood: [f],
  } = await foesAt([[-5, 0, -5]]);
  const home = [-5, 0, -3.4];
  const trail = new SeatTrail();
  const seat = { ...tableSeat(1, home), trail: blind ? { note: () => {}, seen: () => null } : trail };
  if (claimed != null) noteLag(seat, claimed);
  const table = new RoomTable();
  table.join(CEMETERY, seat).foes = foes;
  const other = twin ? tableSeat(2, home) : null;
  if (other) table.join(CEMETERY, other);
  const oneWay = rtt / 2000;
  let leaveAt = Infinity;
  let aside = home;
  let tick = 0;
  let b = null;
  let landedAt = null;
  const step = () => {
    const nowMs = ++tick * 50;
    const sent = tacticsNow() + 0.05 - oneWay;
    const pos = sent >= leaveAt ? aside : home;
    seat.shadow.motor.pos = [...pos];
    seat.trail.note(nowMs, pos, 0);
    table.step(nowMs);
    if (b && landedAt === null && f.ai._tac?.blow !== b) landedAt = tacticsNow();
  };
  assert.ok(stepUntil(step, () => f.ai._tac?.state === 'windup'), 'it wound up');
  b = f.ai._tac.blow;
  const told = b.land - b.hold;
  // Its own screen shows the landing one way after the server's told landing
  leaveAt = told + oneWay + leave;
  aside = [home[0] + Math.cos(b.yaw) * 3, 0, home[2] - Math.sin(b.yaw) * 3];
  assert.equal(inBlow(b, aside[0], aside[2]), false, 'aside is out of its mark');
  if (during) {
    stepUntil(step, () => tacticsNow() >= told);
    assert.ok(tacticsNow() < b.land, 'in the hold');
    during({ foes, f, seat, table, nowMs: tick * 50 });
  }
  stepUntil(step, () => tacticsNow() >= b.land + 0.6);
  const first = harmsOf(seat).find((h) => h.at >= told);
  return { f, seat, other, b, told, landedAt, harm: first?.frame ?? null, harmAt: first?.at ?? null, recs: recordsOf(seat, f.i) };
}

/** `b` held for `seat` as a foe's wind-up is, its foe winding it up. */
const holdWindupOf = (b, seat) => holdWindup({ ai: { _tac: { state: 'windup', blow: b } } }, seat);

test('windups: a seat with 120 ms of lag that leaves the mark in time on its own screen is missed, though the server\'s landing came before it left', { skip }, async (t) => {
  for (const leave of [-0.06, -0.02]) {
    const { f, b, told, landedAt, harm, harmAt } = await laggedLunge(t, { rtt: 120, leave });
    assert.ok(Math.abs(b.hold - (120 + HOLD_MARGIN_MS) / 1000) < 1e-9, 'held its round trip and a batch');
    assert.deepEqual(harm, { t: 'harm', i: f.i, dmg: 0, far: 1 }, `a miss, leaving ${leave} s`);
    assert.equal(f.ai._tac.state, 'overreach', 'and the foe overreached');
    assert.ok(told < b.land && b.land <= landedAt && landedAt <= harmAt, 'the verdict after the hold, and the harm after it');
  }
});

test('windups: the same seat with no lag measured is held for none, and struck', { skip }, async (t) => {
  const { b, harm } = await laggedLunge(t, { rtt: 120, claimed: null, leave: -0.02 });
  assert.equal(b.hold, 0);
  assert.equal(harm?.dmg, Math.round(10 * b.mult), 'the server judged its own landing');
});

test('windups: a seat that leaves the mark after its own screen showed the landing is struck, though the body the server held at the landing had left', { skip }, async (t) => {
  const { b, landedAt, harm, harmAt } = await laggedLunge(t, { rtt: 120, leave: 0.07 });
  assert.equal(harm?.dmg, Math.round(10 * b.mult));
  assert.equal(harm.far, undefined);
  assert.ok(b.land <= landedAt && landedAt <= harmAt);
  const live = await laggedLunge(t, { rtt: 120, leave: 0.07, blind: true });
  assert.equal(live.harm?.far, 1, 'read at the tick of the landing, it would have dodged');
});

test('windups: the record tells the landing unheld, and through the hold it tells the blow landed', { skip }, async (t) => {
  const { b, told, recs } = await laggedLunge(t, { rtt: 120, leave: 0.07 });
  const first = recs.find((x) => x.r.wk !== undefined);
  assert.ok(Math.abs(first.at + first.r.wl / 1000 - told) <= 0.001, 'its landing as the brain began it');
  const held = recs.filter((x) => x.at >= told && x.at < b.land && x.r.wk !== undefined);
  assert.ok(held.length > 0 && held.every((x) => (x.r.wk & WIRE_LANDED) !== 0 && x.r.wl === 0), 'landed through the hold');
  assert.ok(recs.filter((x) => x.at < told && x.r.wk !== undefined).every((x) => (x.r.wk & WIRE_LANDED) === 0));
});

test('windups: the hold is capped, so a forged lag buys no more than HOLD_MAX_MS, and anything that is no time holds for none', { skip }, async (t) => {
  // Past the hold its true round trip earns, the cap leaves it 55 ms here, and the brain's beat a little more
  const { b, told, harm } = await laggedLunge(t, { rtt: 120, claimed: 5000, leave: 0.25 });
  assert.equal(b.hold, HOLD_MAX_MS / 1000);
  assert.equal(harm?.dmg, Math.round(10 * b.mult), 'a step 250 ms after its own landing is too late, as no forged lag holds the blow 5 s');
  assert.ok(b.land - told <= HOLD_MAX_MS / 1000 + 1e-9);
  for (const junk of [NaN, -1, Infinity, '120', null, undefined]) {
    const seat = {};
    noteLag(seat, junk);
    assert.deepEqual([seat.lagMs, holdOf(seat)], [undefined, 0], String(junk));
  }
  assert.equal(holdOf({ lagMs: 0 }), HOLD_MARGIN_MS / 1000, 'a seat beside the server still waits for its batch');
  const meter = new LagMeter();
  assert.equal(meter.pong(1, 10), null, 'a pong with no ping out');
  const n = meter.ping(100);
  assert.equal(meter.pong(n + 1, 150), null, 'nor one that answers another');
  assert.equal(meter.pong(n, 100 + LAG_MAX_MS + 1), null, 'nor one past a stall');
  const lags = [80, 300, 90, 85, 1500].map((rtt, k) => meter.pong(meter.ping(k * 1000), k * 1000 + rtt));
  assert.deepEqual(lags, [80, 190, 90, 87.5, 90], 'the median of the last few: one slow pong moves it little');
});

test('windups: an aimed shot and a charge are never held: the arrow and the run are their judges', () => {
  for (const kind of ['aimed', 'charge']) {
    const b = { kind, start: 1, land: 2 };
    holdWindupOf(b, { lagMs: 120 });
    assert.deepEqual([b.hold, b.start, b.land], [0, 1, 2], kind);
  }
  const lunge = { kind: 'lunge', start: 1, land: 2 };
  holdWindupOf(lunge, { lagMs: 120 });
  assert.deepEqual([lunge.start, lunge.land].map((v) => Math.round(v * 1000)), [1195, 2195], 'a lunge is held whole');
  holdWindupOf(lunge, { lagMs: 120 });
  assert.equal(Math.round(lunge.land * 1000), 2195, 'once');
});

test('windups: a foe killed in the hold lands nothing, and nor does one whose seat has gone', { skip }, async (t) => {
  const killed = await laggedLunge(t, { rtt: 120, during: ({ foes, f, seat, nowMs }) => foes._land(f, seat, 1e9, nowMs) });
  assert.equal(killed.f.dead, true);
  assert.equal(killed.harm, null, 'no harm');
  const gone = await laggedLunge(t, { rtt: 120, twin: true, during: ({ table, seat, nowMs }) => table.leave(CEMETERY, seat, nowMs) });
  assert.equal(gone.harm, null, 'no harm');
  assert.ok(inBlow(gone.b, gone.other.shadow.motor.pos[0], gone.other.shadow.motor.pos[2]), 'though a seat stands in its mark');
  assert.deepEqual(harmsOf(gone.other).filter((h) => h.at >= gone.told && h.at < gone.b.land + 0.2), [], 'which it does not strike');
  assert.notEqual(gone.f.ai._tac?.blow, gone.b, 'the blow went with its seat');
});

/** The seat's count taken to 0 by two blows and called dead once its client said nothing, under enforce. */
function deadOnTheCount(foes, seat, f, nowMs) {
  foes.vitals.enforce = true;
  foes.vitals.harm(seat, f, 1e6, nowMs);
  foes.vitals.harm(seat, f, 1e6, nowMs);
  foes.vitals.step(nowMs + VIT_ACK_MS);
  assert.equal(seat.vitals.dead, true, 'dead on the count');
}

test('windups and the count: a held landing comes off the seat\'s count after the hold, its harm carrying the word and the seed its door rolls on', { skip }, async (t) => {
  const { seat, b, harm, harmAt } = await laggedLunge(t, { rtt: 120 });
  assert.ok(harm.dmg > 0 && harmAt >= b.land, 'struck, after the hold');
  const L = seat.vitals;
  const blow = L.blows.at(-1);
  assert.deepEqual([harm.w, harm.ev], [blow.w, blow.ev], 'the frame names the count\'s change and its seed');
  assert.ok(Number.isInteger(harm.ev) && harm.ev >= 0 && harm.ev <= 0xffffffff);
  assert.ok(blow.d > 0 && L.hp === L.max - blow.d, `the count took it (${L.hp} of ${L.max})`);
});

test('windups and the count: a seat dead on the count is no brain\'s player and held for by no foe, and one that dies in the hold is struck by nothing', { skip }, async (t) => {
  seedBrain(t);
  pinnedRoll(t, 10);
  const {
    foes,
    stood: [f],
  } = await foesAt([[-5, 0, -5]]);
  const seat = { ...tableSeat(1, [-5, 0, -3.4]), trail: new SeatTrail() };
  noteLag(seat, 120);
  const step = tableOf([[CEMETERY, foes, seat]]);
  deadOnTheCount(foes, seat, f, 0);
  assert.equal(stepUntil(step, () => f.ai._tac?.state === 'windup', 200), false, 'no wind-up at it');
  assert.equal(f.target, null, 'no foe hunts it');
  assert.equal(f.ai._tac?.blow ?? null, null, 'so none is held for it');
  assert.deepEqual(harmsOf(seat), []);
  const dies = await laggedLunge(t, { rtt: 120, during: ({ foes: room, f: foe, seat: struck, nowMs }) => deadOnTheCount(room, struck, foe, nowMs) });
  assert.equal(dies.harm, null, 'a seat that died in the hold is struck by nothing');
  assert.notEqual(dies.f.ai._tac?.blow, dies.b, 'the blow went with its seat');
});

test('windups: a seat\'s fatigue spell that empties a server foe staggers it, and its record carries the stagger', { skip }, async (t) => {
  seedBrain(t);
  const {
    foes,
    stood: [f],
  } = await foesAt([[-5, 0, -5]]);
  const seat = tableSeat(1, [-5, 0, -3.4]);
  const step = tableOf([[CEMETERY, foes, seat]]);
  assert.ok(stepUntil(step, () => !!f.ai._tac), 'its brain stands');
  const sinks = foes.spells._sinks(f, seat, seat.sheet, null);
  assert.equal(sinks.drainFatigue(1e6), true, 'the drain staggered it');
  assert.equal(f.entity.fatigue, 0);
  assert.equal(f.ai._tac.state, 'staggered');
  assert.ok(stepUntil(step, () => recordsOf(seat, f.i).some(({ r }) => r.ws === 1), 20), 'the foes frame says it is staggered');
});


test('windups: the game server pings each seat\'s socket, the seat keeps its round trip, and its batches go on its trail', { skip }, async (t) => {
  const { subtle } = globalThis.crypto;
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  const publicKey = await importPublicKeyB64(raw, { subtle });
  const gs = await createGameServer({ port: 0, publicKey, placeOf: () => dungeonLevel(files, CEMETERY), log: () => {} });
  t.after(() => gs.close());
  const tok = await mintToken({ s: 'acct-lag', n: 'Tester', k: 'linked', ad: 'gs' }, kp.privateKey, { subtle, nowS: Math.floor(Date.now() / 1000) });
  const ws = new WebSocket(`ws://localhost:${gs.port}/play`);
  t.after(() => ws.close());
  const closed = new Promise((resolve) => ws.on('close', (code) => resolve(code)));
  const welcomed = new Promise((resolve, reject) => {
    ws.on('message', (d) => JSON.parse(String(d)).t === 'welcome' && resolve(true));
    closed.then((code) => reject(new Error(`the socket closed with ${code} before the welcome`)));
  });
  ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok, room: CEMETERY, id: 'relay0001' })));
  await welcomed;
  const seat = gs.rooms.get(CEMETERY).players.get('acct-lag');
  const until = async (ok) => {
    for (let k = 0; k < 150 && !ok(); k++) await new Promise((r) => setTimeout(r, 20));
    return ok();
  };
  assert.ok(await until(() => typeof seat.lagMs === 'number'), 'a round trip measured');
  assert.ok(seat.lagMs >= 0 && seat.lagMs < LAG_MAX_MS);
  const still = { forward: 0, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };
  const at = seat.shadow.motor.pos;
  ws.send(JSON.stringify({ t: 'in', f: [encodeFrame(1 / 60, still, 0.5, 0)], j: [], p: [at[0], at[1], at[2]], w: null, anchor: true, free: true, a: 0 }));
  assert.ok(await until(() => seat.trail.n > 0), 'a batch noted');
  assert.equal(seat.trail.seen(Infinity).yaw, 0.5, 'where it stood and the way it looked');
});
