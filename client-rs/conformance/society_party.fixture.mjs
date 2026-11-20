// The party group of the society rules (crates/dfo-society): the party's travel, rest, walk, ping and arrival laws,
// the travel session, and the automap's store, floors and picker. Each case runs through the real JS and is written
// down for tests/party.rs to match exactly. Nothing here reads ARENA2.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

import * as rl from '../../src/systems/party/partyRestLaw.js';
import * as tl from '../../src/systems/party/partyTravelLaw.js';
import { createPartyTravel, followerSeatOf } from '../../src/systems/party/partyTravel.js';
import * as pw from '../../src/systems/party/partyWalk.js';
import * as pp from '../../src/systems/party/partyPing.js';
import * as pc from '../../src/systems/party/partyPingCaption.js';
import * as pa from '../../src/systems/party/partyArrival.js';
import * as amap from '../../src/systems/automap/automap.js';
import * as af from '../../src/systems/automap/automapFloors.js';
import * as pk from '../../src/systems/automap/automapPick.js';
import { buildAutomapModel } from '../../src/systems/automap/automapModel.js';
import { optionPath } from '../../src/ui/settings/settingsMap.js';
import { SEARCH_KINDS, searchName } from '../../src/systems/searchables.js';
import { setValue } from '../../src/systems/settings/settings.js';
import { rayAabb } from '../../src/player/activate.js';
import { nearestPerson, rayPersonDistance } from '../../src/scenes/townTalk.js';
import { pickPeerInFront } from '../../src/player/socialPick.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'society_party');
mkdirSync(out, { recursive: true });
const write = (name, data) => writeFileSync(join(out, name), JSON.stringify(data));

// The cases' own generator (mulberry32), so every run writes the same fixtures.
const caseRng = (s) => {
  let a = s >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), a | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
};
const R = caseRng(0x9a77e1);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const real = (lo, hi) => lo + R() * (hi - lo);
const pick = (list) => list[Math.floor(R() * list.length)];
const maybe = (p, v) => (R() < p ? v : undefined);
// A number JSON can carry, or its name.
const num = (n) => (Number.isNaN(n) ? 'NaN' : n === Infinity ? 'Infinity' : n === -Infinity ? '-Infinity' : Object.is(n, -0) ? '-0' : n);
const nums = (a) => (a == null ? null : [...a].map(num));
const clean = (o) => JSON.parse(JSON.stringify(o ?? null));
// partyPingCaption.js's own clean, which it does not export.
const cleanOf = (s) =>
  String(s ?? '')
    .replace(/\s+/g, ' ')
    .replace(/[^\w .'-]/g, '')
    .trim()
    .slice(0, 48);

// ─── POSES AND SEATS ──────────────────────────────────────────────────────────────────────────────────────────────────
const NOW = 5_000_000;
const stampNear = () => pick([NOW - int(0, 90_000), NOW + int(0, 4000), NOW + int(5001, 20_000), 0, -5, NOW - 1, NOW]);
function genPose() {
  const p = {};
  if (R() < 0.8) {
    p.px = int(100, 104);
    p.py = int(200, 203);
  }
  if (R() < 0.7) p.in = pick([0, 0, 1, 2]);
  if (R() < 0.4) p.loc = pick(['', 'Privateer\'s Hold', 'Daggerfall']);
  if (R() < 0.5) {
    const x = p.px ?? 100, y = p.py ?? 200;
    p.wx = x * 32768 + int(-20, 33000);
    p.wy = real(-5, 50);
    p.wz = (499 - y) * 32768 + int(-20, 33000);
  }
  if (R() < 0.5) p.tv = { x: int(100, 104), y: int(200, 203), o: pick([0, 1, 5, 7, 2.5]), at: stampNear(), ...(R() < 0.5 ? { go: stampNear() } : {}) };
  if (R() < 0.3) p.tr = pick([p.tv?.at ?? 1, NOW, 7]);
  if (R() < 0.3) p.td = pick([p.tv?.at ?? 1, NOW, 7]);
  if (R() < 0.5) p.ready = R() < 0.7;
  for (const k of ['readyAt', 'restStartedAt', 'voteAt', 'restEnemyAt']) if (R() < 0.5) p[k] = stampNear();
  if (R() < 0.4) p.restCancelAt = int(0, 3);
  if (R() < 0.4) p.restCancelFor = pick(['a1', 'a2', 'a3']);
  if (R() < 0.3) p.nr = pick([1, 0, true, false]);
  if (R() < 0.4) p.rs = pick([1, 0, true]);
  return p;
}
function genMember(acct) {
  const m = { acct: acct ?? `a${int(1, 5)}` };
  const nm = R();
  if (nm < 0.7) m.name = `Name${int(1, 9)}`;
  else if (nm < 0.8) m.name = '';
  const o = R();
  if (o < 0.3) m.online = false;
  else if (o < 0.7) m.online = true;
  m.p = R() < 0.85 ? genPose() : null;
  return m;
}
const genMembers = (n) => Array.from({ length: n }, (_, i) => genMember(R() < 0.8 ? `a${i + 1}` : undefined));

// ─── REST LAW ─────────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const stamp = [];
  for (const v of [NOW, NOW + 5000, NOW + 5001, -1, 0, NaN, Infinity, null, 1e300, NOW - 1e6])
    for (const slack of [5000, 0]) stamp.push({ v: num(v), now: NOW, slack, out: num(rl.stampOf(v, NOW, slack)) });
  const present = [];
  const latest = [];
  const votes = [];
  const mirror = [];
  const cooldown = [];
  const alone = [];
  const together = [];
  for (let i = 0; i < 100; i++) {
    const m = R() < 0.05 ? null : genMember();
    present.push({ m, out: rl.memberPresent(m) });
    mirror.push({ m, out: rl.mirrorKey(m) });
    const tg = R() < 0.5;
    alone.push({ m, together: tg, alone: rl.restsAlone(m), apart: rl.restsApart(m, tg) });
    const members = genMembers(int(0, 4));
    const mine = pick([undefined, NOW - 100, -Infinity, NaN, NOW + 10_000]);
    const key = pick(['restStartedAt', 'voteAt']);
    latest.push({ members, key, mine: num(mine ?? NaN), mineSet: mine !== undefined, out: rl.latestStamp(members, key, mine, NOW) });
    cooldown.push({ members, mine: num(mine ?? NaN), out: rl.cooldownStamp(members, mine, NOW) });
    const last = pick([undefined, NOW - 30_000, NOW - 70_000, NaN]);
    const timeout = pick([60_000, 10_000]);
    votes.push({ p: m?.p ?? null, last: num(last ?? NaN), timeout, out: rl.voteStands(m?.p, NOW, last, timeout) });
    const party = R() < 0.2 ? null : { leader: pick(['a1', 'a2', 'zz']), members };
    const mineOn = R() < 0.8;
    const iLead = R() < 0.3;
    together.push({ mineOn, party, iLead, out: rl.partyRestsTogether(mineOn, party, iLead) });
  }
  const cancels = [];
  for (let run = 0; run < 30; run++) {
    const steps = [];
    let members = genMembers(int(1, 4));
    const seen = rl.snapshotCancels(members);
    const snap = [...seen].map(([k, v]) => [k, v]);
    const me = pick(['a1', 'a2', 'a3']);
    for (let s = 0; s < 6; s++) {
      if (s > 0) members = members.map((m) => (R() < 0.5 ? m : { ...m, p: m.p ? { ...m.p, restCancelAt: int(0, 3), restCancelFor: pick(['a1', 'a2', 'a3']) } : m.p }));
      const hit = rl.cancelRequestFor(members, me, seen);
      steps.push({ members, out: hit ? hit.acct : null });
    }
    cancels.push({ me, snap, steps });
  }
  const nightMoved = [];
  for (let i = 0; i < 200; i++) {
    const high = pick([NOW - 50_000, NOW - 1000, 0, NOW]);
    const at = pick([0, NOW - 40_000, NOW - 2000, NOW, NOW - 500, NaN]);
    const fresh = pick([30_000, 1000]);
    const night = R() < 0.7;
    nightMoved.push({ high, at: num(at), fresh, night, out: rl.nightMoved(high, at, NOW, night, fresh) });
  }
  const watches = [];
  for (let run = 0; run < 20; run++) {
    const freshMs = pick([30_000, 5000]), gapMs = pick([60_000, 2000]);
    const w = rl.createNightWatch({ freshMs, gapMs });
    const steps = [];
    let now = NOW;
    for (let s = 0; s < 40; s++) {
      now += int(0, 20_000);
      const r = R();
      if (r < 0.75) {
        const acct = pick(['a1', 'a2', 'a3']);
        const posed = R() < 0.85;
        const at = pick([now, now - int(0, 40_000), 0, now - 100]);
        const night = R() < 0.8;
        const due = R() < 0.3;
        steps.push({ op: 'moved', acct, posed, at, now, night, due, out: w.moved(acct, posed, at, now, night, due) });
      } else if (r < 0.85) {
        const keep = ['a1', 'a2', 'a3'].filter(() => R() < 0.6);
        w.keep(keep.map((acct) => ({ acct })));
        steps.push({ op: 'keep', keep });
      } else if (r < 0.9) {
        w.clear();
        steps.push({ op: 'clear' });
      } else {
        const acct = pick(['a1', 'a2', 'a3']);
        steps.push({ op: 'high', acct, out: w.highOf(acct) ?? null });
      }
    }
    watches.push({ freshMs, gapMs, steps });
  }
  const carried = [];
  for (let i = 0; i < 200; i++) {
    const q = {};
    for (const k of ['withParty', 'resterAlone', 'exempt', 'dead', 'near', 'here', 'busy', 'town']) q[k] = R() < (k === 'withParty' || k === 'near' ? 0.8 : 0.25);
    carried.push({ q, out: rl.carriedNightAction(q) });
  }
  const kinds = [];
  for (const own of [undefined, 'rough', 'camp', 'bed', 'x'])
    for (const theirs of [undefined, 'rough', 'camp', 'bed', 'y']) kinds.push({ own: own ?? null, theirs: theirs ?? null, out: rl.carriedRestKind(own, theirs) });
  const kindOf = (t) => (t % 3 === 0 ? 'bed' : t % 3 === 1 ? 'camp' : null);
  const campOf = (t) => (t % 2 === 0 ? 'open' : 'done');
  const camps = [];
  for (let run = 0; run < 25; run++) {
    const waitMs = pick([15_000, 3000]);
    const freshMs = pick([40_000, 8000]);
    const w = rl.createCampWatch({ kindOf, campOf, waitMs, freshMs });
    const steps = [];
    let now = NOW;
    let members = genMembers(int(1, 4));
    const me = pick(['a2', 'a3', 'a0']);
    for (let s = 0; s < 15; s++) {
      now += int(0, 4000);
      const r = R();
      if (s > 0) members = members.map((m) => (R() < 0.6 || !m.p ? m : { ...m, p: { ...m.p, restStartedAt: pick([now - int(0, 9000), m.p.restStartedAt ?? 0]), restEnemyAt: pick([m.p.restEnemyAt, int(0, 3)]), rs: pick([1, 0, m.p.rs]) } }));
      if (r < 0.2) {
        w.open(members, now);
        steps.push({ op: 'open', members, now });
      } else if (r < 0.27) {
        w.close();
        steps.push({ op: 'close' });
      } else {
        const camp = members.filter(() => R() < 0.8).map((m) => m.acct);
        const v = w.verdict({ me, members, inCamp: (m) => camp.includes(m.acct), now });
        steps.push({ op: 'verdict', members, camp, now, out: v ?? null });
      }
    }
    camps.push({ waitMs, freshMs, me, steps, open: w.isOpen() });
  }
  const clear = [];
  for (let i = 0; i < 100; i++) {
    const feet = Array.from({ length: int(0, 3) }, () => (R() < 0.1 ? null : [real(-5, 5), real(0, 2), real(-5, 5)]));
    const p = { x: real(-5, 5), z: real(-5, 5) };
    const min = pick([1, 2.5, 0]);
    const env = { overlapSphere: R() < 0.3 ? () => true : () => false };
    const passes = rl.campPasses(env, feet, min);
    clear.push({ feet, x: p.x, z: p.z, min, envHit: env.overlapSphere(), out: rl.campClear(p, feet, min), passes: passes.map((e) => !!e.overlapSphere?.(p, 1)) });
  }
  write('rest_law.json', {
    stamp, present, latest, votes, mirror, cooldown, alone, together, cancels, nightMoved, watches, carried, kinds, camps, clear,
    aloneText: [rl.restAloneText(true), rl.restAloneText(false)], path: optionPath('card:peerSprites'), apartText: rl.REST_APART_TEXT,
  });
}

// ─── TRAVEL LAW ───────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const bits = [];
  for (let i = 0; i < 8; i++) {
    const o = { speedCautious: !!(i & 1), sleepModeInn: !!(i & 2), travelShip: !!(i & 4) };
    bits.push({ o, out: tl.tripBits(o) });
  }
  const optsOf = [0, 1, 2, 3, 4, 7, 5.5, -1, 8, 2 ** 33 + 5, null, NaN].map((b) => ({ b: num(b), out: tl.tripOptionsOf(b) }));
  const rounds = [];
  const answers = [];
  const tallies = [];
  const trips = [];
  const beside = [];
  const journeyed = [];
  for (let i = 0; i < 120; i++) {
    const p = R() < 0.05 ? null : genPose();
    const timeout = pick([60_000, 10_000]);
    rounds.push({ p, timeout, out: tl.tripRoundOf(p, NOW, timeout) });
    const at = pick([p?.tr, p?.td, NOW, 0, -1, 7]) ?? 0;
    answers.push({ p, at, out: tl.tripAnswerOf(p, at) });
    const gathered = genMembers(int(0, 4));
    const tally = tl.tripTally(gathered, at);
    tallies.push({ gathered, at, out: tally, sets: tl.tripSetsOut(tally), count: tl.tripCountText(tally) });
    const members = genMembers(int(1, 4));
    const party = R() < 0.1 ? null : { leader: pick(['a1', 'a2']), members };
    const leader = R() < 0.1 ? null : (party?.members.find((m) => m.acct === party.leader) ?? genMember('a1'));
    const me = pick(['a1', 'a2', 'a3', null]);
    const outdoors = R() < 0.8;
    const hereP = R() < 0.2 ? null : { x: int(100, 104), y: int(200, 203) };
    trips.push({ party, me, leader, outdoors, here: hereP, out: tl.leaderTripOf({ party, me, leader, outdoors, here: hereP }) });
    const bx = pick([p?.px, 100, 101]) ?? 100, by = pick([p?.py, 200, 201]) ?? 200;
    beside.push({ p, x: bx, y: by, out: tl.besideTargetOf(p, bx, by) });
    const was = R() < 0.1 ? null : { px: int(100, 104), py: int(200, 204) };
    const nw = R() < 0.1 ? null : { px: int(100, 104), py: int(200, 204) };
    journeyed.push({ was, now: nw, out: tl.leaderJourneyed(was, nw) });
  }
  // the probe: its walls and floors are functions of the numbers the law hands it
  const probeOf = (c) => ({
    clear: (from, dir, dist) => (Math.floor(dir[0] * 10) + Math.floor(dir[2] * 10) + c + Math.floor(dist)) % 3 !== 0,
    floor: (pos) => {
      const k = Math.floor(pos[0] * 4) + Math.floor(pos[2] * 4) + c;
      return k % 7 === 0 ? null : [pos[0], pos[1] + (k % 5) * 0.4 - 0.6, pos[2]];
    },
  });
  const landings = [];
  for (let i = 0; i < 200; i++) {
    const at = [real(-50, 50), real(-5, 5), real(-50, 50)];
    const c = int(0, 20);
    const first = pick([0, 1, 3, 7, 9, 2.5, -1, 15]);
    landings.push({ at, c, first, out: tl.besideLandingOf(at, probeOf(c), first) });
  }
  const fares = [];
  for (let i = 0; i < 60; i++) {
    const computed = R() < 0.1 ? null : { totalCost: pick([0, 12.4, 12.5, -3, 1e6, undefined]), piecesCost: pick([5.5, 0, undefined, 99]) };
    const afford = R() < 0.6, short = R() < 0.5;
    fares.push({ computed: clean(computed), afford, short, out: tl.fareText(computed, afford, short) });
  }
  const offers = [];
  for (let i = 0; i < 60; i++) {
    const trip = { name: pick(['Ada', 'your leader']), inside: pick(['dungeon', 'building', null]), loc: pick(['', 'Shedungent']) };
    const dest = pick(['', 'Daggerfall', undefined]);
    const fare = pick(['The journey costs nothing.', 'x']);
    const unwell = R() < 0.3;
    const leaderName = pick(['', 'Bo', undefined]);
    offers.push({ trip, dest: dest ?? null, fare, unwell, leaderName: leaderName ?? null, rows: tl.leaderOfferRows(trip, dest, fare, unwell), ask: tl.tripAskRows(leaderName, dest, fare, unwell) });
  }
  write('travel_law.json', { bits, optsOf, rounds, answers, tallies, trips, beside, journeyed, landings, fares, offers, offsets: tl.BESIDE_OFFSETS, text: tl.PARTY_TRAVEL_TEXT });
}

// ─── PARTY WALK ───────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const genWalk = () => {
    if (R() < 0.15) return null;
    const w = { x: int(10, 12), y: int(20, 22), at: NOW - int(0, 40_000), go: 0, h: null };
    w.go = w.at + int(0, 5000);
    if (R() < 0.4) w.h = pick([NOW - int(0, 400_000), w.go - 1, w.go + 10]);
    if (R() < 0.5) {
      w.sx = int(-5, 5);
      w.sz = int(-5, 5);
    }
    return w;
  };
  const genDest = () => ({ pixel: { x: int(10, 12), y: int(20, 22) }, point: R() < 0.5 ? { x: real(-5.5, 5.5), z: real(-5.5, 5.5) } : null });
  const genJd = () => (R() < 0.2 ? null : { x: int(10, 12), y: int(20, 22), spot: R() < 0.5 });
  const cases = [];
  for (let i = 0; i < 200; i++) {
    const tw = genWalk();
    const now = NOW + int(-1000, 5000);
    const dest = genDest();
    const jd = genJd();
    const any = R() < 0.5;
    const gathered = int(0, 2);
    const stops = Array.from({ length: int(0, 3) }, () => pick([null, NOW - int(0, 40_000), NOW + int(0, 60_000), tw?.go ?? 0]));
    const journeying = R() < 0.6, ended = R() < 0.2;
    const mine = R() < 0.2 ? null : { at: pick([tw?.at ?? null, null, 5]), yes: R() < 0.7, go: pick([tw?.go ?? null, null, tw?.h ?? 3, NOW]), ...(R() < 0.3 ? { balk: true } : {}) };
    const held = R() < 0.3 ? null : { acct: pick(['a1', 'a2']), tw: genWalk(), at: NOW - int(0, 20_000) };
    const seen = { acct: pick(['a1', 'a2']), present: R() < 0.5, tw: genWalk() };
    const q = { tw, mine: mine ?? pw.NO_WALK_ANSWER, gathered: R() < 0.6, journeying, onWalk: R() < 0.6, was: R() < 0.5, free: R() < 0.7, now };
    const stopQ = { was: R() < 0.5, journeying, ended, following: R() < 0.6, why: pick([null, 'health', 'foe', 'ocean']) };
    cases.push({
      tw, now, dest, jd, any, gathered, stops, journeying, ended, mine, held, seen, q, stopQ,
      lapsed: pw.walkHaltLapsed(tw, now), of: pw.walkOf(dest, now), same: pw.sameWalkDest(tw, jd, any),
      begin: pw.walkBegin(tw, dest, now, gathered), step: pw.leaderWalkStep({ tw, journeying, dest: jd, ended, stops, now }),
      halt: pw.leaderMustHalt(tw, stops, now), heard: pw.walkHeard(held, seen, now), answer: pw.memberAnswer(mine, tw),
      following: pw.memberFollowing(mine, tw), stop: pw.memberStopOf(stopQ), mstep: pw.memberWalkStep(q),
    });
    const h = cases[cases.length - 1].heard;
    h.at = num(h.at);
  }
  // walkAskStands with its own round, written down
  const asks = [];
  for (let i = 0; i < 100; i++) {
    const tw = genWalk();
    const round = pick([tw?.at ?? null, 5, null]);
    const now = NOW + int(-1000, 40_000);
    const danger = R() < 0.2;
    asks.push({ tw, round, now, danger, out: pw.walkAskStands({ tw, round, now, danger }) });
  }
  write('walk.json', { cases, asks });
}

// ─── PING, CAPTION, ARRIVAL ───────────────────────────────────────────────────────────────────────────────────────────
// The fake world tests/party.rs builds the same way: walls on planes x = wx[i] and z = wz[i] (an odd wall a gate),
// stepped ground, and a capsule that drops onto it, now and then shoved or under a ceiling.
const genWorld = () => ({
  wx: Array.from({ length: int(0, 3) }, () => real(-20, 20)),
  wz: Array.from({ length: int(0, 3) }, () => real(-20, 20)),
  base: real(-2, 2),
});
function fakeCol(w) {
  const ray = (o, d, max) => {
    let best = Infinity,
      key = null;
    w.wx.forEach((p, i) => {
      if (d[0] === 0) return;
      const t = (p - o[0]) / d[0];
      if (t >= 0 && t <= max && t < best) [best, key] = [t, i % 2 ? `gate:${i}` : `wall${i}`];
    });
    w.wz.forEach((p, i) => {
      if (d[2] === 0) return;
      const t = (p - o[2]) / d[2];
      if (t >= 0 && t <= max && t < best) [best, key] = [t, i % 2 ? `gate:z${i}` : `wallz${i}`];
    });
    return { best, key };
  };
  const floorY = (x, z) => Math.floor(x * 0.37 + z * 0.21) * 0.5 + w.base;
  return {
    raycastHit: (o, d, m) => {
      const r = ray(o, d, m);
      return r.best === Infinity ? null : { dist: r.best, key: r.key };
    },
    raycast: (o, d, m) => ray(o, d, m).best,
    move(pos, dx, dy) {
      const x = pos[0],
        z = pos[2];
      const fy = floorY(x, z);
      const want = pos[1] + dy;
      const grounded = want <= fy;
      pos[1] = grounded ? fy : want;
      if ((((Math.floor(x * 3) % 7) + 7) % 7) === 0) pos[0] = x + 0.3;
      const hitCeiling = (((Math.floor(z * 2) % 11) + 11) % 11) === 0;
      return { grounded, hitCeiling, groundKey: grounded ? `g${Math.floor(fy * 2)}` : undefined };
    },
  };
}
const groundOf = (x, z) => (x > 30 && z < -30 ? NaN : 0.02 * x + 0.01 * z + ((Math.floor(x / 8) + Math.floor(z / 8)) % 2 ? 1.5 : 0));
const vec = (s) => [real(-s, s), real(-s, s), real(-s, s)];
const genDir = () => pick([vec(1), [real(-1, 1), real(-0.6, -0.05), real(-1, 1)], [0, 0, 0], [0, -1, 0]]);
{
  const cases = [];
  for (let i = 0; i < 120; i++) {
    const world = genWorld();
    const col = fakeCol(world);
    const eye = [real(-10, 10), real(1, 12), real(-10, 10)];
    const dir = genDir();
    const reach = pick([undefined, 64, 700, 0, 5]);
    const buildings = Array.from({ length: int(0, 3) }, () => {
      const a = vec(25);
      return { aabb: { min: a, max: a.map((v) => v + real(1, 20)) } };
    });
    const along = () => {
      const t = real(0, 40);
      return [eye[0] + dir[0] * t + real(-0.5, 0.5), eye[1] + dir[1] * t, eye[2] + dir[2] * t + real(-0.5, 0.5)];
    };
    const marks = Array.from({ length: int(0, 4) }, () => ({ at: R() < 0.9 ? (R() < 0.6 ? along() : vec(30)) : undefined, mine: R() < 0.3 }));
    const dist = pick([real(0, 70), 0.1, NaN, 64, 64.0001]);
    const normal = pick([undefined, [0, 1, 0], [1, 0.2, 0], [0, 0.49, 0.8]]);
    const hit = R() < 0.15 ? null : { dist: pick([real(0, 30), NaN]), normal };
    const down = pick([null, { dist: real(0, 10) }, { dist: 0.01 }, { dist: NaN }]);
    const g = reach === undefined ? pp.pingGround(eye, dir, groundOf) : pp.pingGround(eye, dir, groundOf, reach);
    const b = reach === undefined ? pp.buildingStop(eye, dir, col, buildings) : pp.buildingStop(eye, dir, col, buildings, reach);
    const m = pp.markUnderLook(eye, dir, marks);
    cases.push({
      world, eye, dir, reach: reach ?? null, buildings, marks, dist: num(dist), hit: hit && { dist: num(hit.dist), normal: hit.normal },
      down: down && num(down.dist), ground: nums(g), building: b ? b.dist : null, mark: m ? marks.indexOf(m) : null,
      aim: nums(reach === undefined ? pp.aimPoint(eye, dir, dist) : pp.aimPoint(eye, dir, dist, reach)),
      settle: nums(pp.settleAim(eye, dir, hit, down)),
    });
  }
  const places = [];
  const word = () => pick(['', 'abc', 'Owner Name!', 'x'.repeat(40), 'a.b-c', '42', 'ünï']);
  for (let i = 0; i < 150; i++) {
    const mode = pick(['exterior', null, 'dungeon', 'interior', 'other']);
    const id = R() < 0.1 ? null : clean({
      kind: pick(['dungeon', 'guild', 'vault x', undefined, 7]),
      mapId: pick([int(0, 9e6), -5, 3.7, undefined, NaN]),
      size: maybe(0.5, pick(['s', 'L'])),
      day: maybe(0.3, pick([int(0, 400), word()])),
      s: maybe(0.2, word()),
      b: maybe(0.2, int(0, 9)),
      buildingKey: maybe(0.6, pick([int(0, 2 ** 31), '12', 'x', -3])),
      instance: maybe(0.4, pick([{ owner: word(), epoch: pick([3, '4', 'x', undefined]) }, { owner: null }, 'flat'])),
      private: maybe(0.4, R() < 0.5),
      privateRoom: maybe(0.4, pick([word(), 7])),
      boatUid: maybe(0.3, pick([word(), 991])),
    });
    const pixel = R() < 0.15 ? null : { x: pick([int(0, 999), real(-5, 5), NaN]), y: pick([int(0, 499), -3.5]) };
    places.push({ mode, id, pixel: pixel && { x: num(pixel.x), y: num(pixel.y) }, out: pp.pingPlace(mode, id, pixel) });
  }
  const keys = ['w', 'w:1.2', '', 'a b', 'x'.repeat(96), 'x'.repeat(97), 'd:1:a,b', 'é', 'i:3.4.5'].map((k) => ({ k, ok: pp.placeOk(k) }));
  const fades = [];
  for (let i = 0; i < 80; i++) {
    const born = real(0, 1000),
      until = born + pick([real(0, 600), 5000]);
    const now = pick([born - 1, born, born + real(0, 200), until - real(0, 400), until, real(0, 6000)]);
    const inn = maybe(0.3, pick([0, 50])),
      out2 = maybe(0.3, pick([0, 80]));
    fades.push({ now, born, until, inn: inn ?? null, out: out2 ?? null, a: num(pp.fadeAlpha(now, born, until, inn, out2)) });
  }
  const routes = [];
  for (let i = 0; i < 40; i++) {
    const from = [real(-15, 40), real(-2, 4), real(-40, 15)];
    const to = [from[0] + real(-20, 20), 0, from[2] + real(-20, 20)];
    const circles = Array.from({ length: int(0, 3) }, () => [from[0] + real(-15, 15), from[2] + real(-15, 15), real(1, 5)]);
    const clear = circles.length
      ? (a, b) => !circles.some(([cx, cz, r]) => Math.hypot(b[0] - cx, b[2] - cz) < r)
      : undefined;
    const ground = R() < 0.15 ? undefined : groundOf;
    const route = pp.groundRoute(from, to, ground, clear);
    routes.push({ from, to, circles, ground: !!ground, route: route && route.map(nums) });
  }
  const ribbons = [];
  for (let i = 0; i < 25; i++) {
    const pts = Array.from({ length: int(0, 3) }, () => vec(2));
    const shape = R() < 0.5 ? undefined : { dash: real(0.05, 0.5), gap: real(0.05, 0.3), lift: real(0, 0.3), half: real(0.01, 0.1) };
    ribbons.push({ pts, shape: shape ?? null, out: nums(pp.pathRibbon(pts, shape)) });
  }
  write('ping.json', { cases, places, keys, fades, routes, ribbons });
}
{
  const cleans = [undefined, null, '  The  Wolf\t\nKing ', 'Ünïcode name!', 'a'.repeat(60), "O'Neil-Smith Jr.", ' x y', 42].map((s) => ({
    s: s === undefined ? null : String(s ?? ''), raw: s ?? null,
  }));
  const subjects = [];
  for (let i = 0; i < 60; i++) {
    const crowd = Array.from({ length: int(0, 4) }, () => ({ name: pick(['Ann', '', '!!', 'Bo b', undefined]), elite: R() < 0.3, dist: pick([real(0, 30), Infinity, 3]) }));
    const has = R() < 0.9;
    subjects.push({ crowd: clean(crowd).map((c, j) => ({ ...c, dist: num(crowd[j].dist) })), has, out: pc.pingSubject([0, 1, 0], [0, 0, 1], { collider: has ? {} : null, crowd }) });
  }
  const names = [];
  for (const kind of [...Object.keys(SEARCH_KINDS), 'nope']) for (const locked of [false, true]) names.push({ kind, locked, name: searchName(kind, locked), kindName: SEARCH_KINDS[kind]?.name ?? null });
  const crowds = [];
  for (let i = 0; i < 60; i++) {
    const world = genWorld();
    const col = R() < 0.8 ? fakeCol(world) : null;
    const eye = [real(-3, 3), real(1, 2), real(-3, 3)];
    const dir = [real(-1, 1), real(-0.1, 0.1), real(-1, 1)];
    const reach = pick([5, 20, 64]);
    const persons = Array.from({ length: int(0, 4) }, (_, j) => ({ pos: [eye[0] + dir[0] * j * 3 + real(-0.3, 0.3), real(0, 1), eye[2] + dir[2] * j * 3 + real(-0.3, 0.3)], n: pick(['Ann', '', 'Lord Bo!', undefined]) }));
    const peers = Array.from({ length: int(0, 3) }, (_, j) => (R() < 0.15 ? { id: 'x' } : { id: `p${j}`, feet: [eye[0] + dir[0] * (j + 1) * 4, real(0, 1), eye[2] + dir[2] * (j + 1) * 4], n: pick(['Kai', ' ']) }));
    const o = [eye[0], eye[1], eye[2]];
    const np = nearestPerson(o, dir, persons);
    const pe = pickPeerInFront(o, dir, peers, reach, rayPersonDistance);
    crowds.push({
      world, col: !!col, eye, dir, reach,
      person: np && { d: num(np.distance), name: np.entry.n ?? null },
      peer: pe && { d: num(pe.distance), name: pe.peer.n ?? null },
      out: pc.pingCrowd(eye, dir, reach, persons, peers, (p) => p.n, (p) => p.n, col).map((c) => ({ name: c.name, dist: num(c.dist) })),
    });
  }
  write('caption.json', { cleans: cleans.map((c) => ({ ...c, out: cleanOf(c.raw) })), subjects, names, crowds });
}
{
  const supported = [];
  for (let i = 0; i < 80; i++) {
    const world = genWorld();
    const at = pick([[real(-10, 10), real(-3, 4), real(-10, 10)], [NaN, 0, 0]]);
    const minY = pick([undefined, -Infinity, real(-3, 3)]);
    const seat = pick([0, 1, 2, 5, 7, 2.5, -1, 13]);
    const c = fakeCol(world);
    const s = minY === undefined ? pa.supportedPartyPosition(c, at) : pa.supportedPartyPosition(c, at, minY);
    const b = minY === undefined ? pa.partyArrivalBeside(at, c, seat) : pa.partyArrivalBeside(at, c, seat, minY);
    const off = [real(-50, 50), real(-50, 50)],
      comp = real(-3, 3),
      sea = real(-4, 1);
    const state = { localFromWorld: (x, z) => [x - off[0], z - off[1]], compensation: [0, comp, 0] };
    const feet = { x: at[0] + off[0], y: at[1] - comp, z: at[2] + off[1] };
    const l = pa.besideLeaderLanding(feet, seat, state, fakeCol(world), sea);
    const land = (v) => v && { pos: nums(v.pos), yaw: v.yaw === undefined ? 'none' : v.yaw, groundKey: v.groundKey };
    supported.push({ world, at: nums(at), minY: minY === undefined ? null : num(minY), seat, off, comp, sea, feet: nums([feet.x, feet.y, feet.z]), s: land(s), b: land(b), l: land(l) });
  }
  const lands = [];
  for (let i = 0; i < 40; i++) {
    const step = pick([0, 100, 250, 1500]),
      base = real(0, 1e6);
    const script = Array.from({ length: int(1, 5) }, () => ({ at: R() < 0.6, beside: R() < 0.3, sup: R() < 0.4 }));
    let calls = 0,
      attempt = -1;
    const said = [];
    const L = (tag) => ({ pos: [attempt, tag, 0], groundKey: null });
    const seams = {
      sync: () => (attempt += 1),
      besideLanding: (feet, seat) => (script[attempt % script.length].beside ? { ...L(1), yaw: seat } : null),
      supportedLanding: (at) => (script[attempt % script.length].sup ? { pos: [attempt, 2, at[0]], groundKey: 'own' } : null),
      waiting: (line) => said.push(line),
      clock: { wait: () => Promise.resolve(), now: () => base + calls++ * step },
    };
    const seat = int(0, 3);
    const pick2 = { besideAt: () => (script[attempt % script.length].at ? { x: 1, y: 2, z: 3 } : null), besideSeat: seat };
    let out;
    try {
      const r = await pa.createPartyArrival(seams).land(pick2, [9, 9, 9]);
      out = { landing: r.landing, beside: r.beside };
    } catch (e) {
      out = e.name;
    }
    lands.push({ step, base, script, seat, attempts: attempt + 1, said, out });
  }
  const lines = [];
  for (let i = 0; i < 30; i++) {
    const p = { besideAt: () => null, besideText: pick([undefined, '', 'Beside.']), besideMissedText: pick([undefined, '', 'No room.']) };
    const party = R() < 0.5,
      beside = R() < 0.5 ? { pos: [0, 0, 0] } : null;
    lines.push({ bt: p.besideText ?? null, bm: p.besideMissedText ?? null, party, beside: !!beside, out: pa.createPartyArrival({}).arrivalLine(p, party, beside, 'Ordinary.') });
  }
  write('arrival.json', { supported, lands, lines, text: pa.PARTY_ARRIVAL_TEXT, waitMs: pa.PARTY_ARRIVAL_WAIT_MS, pollMs: pa.PARTY_ARRIVAL_POLL_MS });
}
