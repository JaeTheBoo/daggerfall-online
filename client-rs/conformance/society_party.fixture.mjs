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
import { executeConsoleCommand } from '../../src/systems/consoleCommands.js';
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
let R = caseRng(0x9a77e1);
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
  for (let run = 0; run < 15; run++) {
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
  for (let i = 0; i < 120; i++) {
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
  for (let i = 0; i < 120; i++) {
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
  for (let run = 0; run < 12; run++) {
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
  for (let i = 0; i < 120; i++) {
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
  for (let i = 0; i < 110; i++) {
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
  for (let i = 0; i < 90; i++) {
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

// ─── AUTOMAP FLOORS AND PICK ──────────────────────────────────────────────────────────────────────────────────────────
const yawMatrix = () => {
  const a = real(-Math.PI, Math.PI),
    c = Math.cos(a),
    s = Math.sin(a);
  return [c, 0, -s, 0, 0, 1, 0, 0, s, 0, c, 0, real(-5, 5), real(-1, 1), real(-5, 5), 1];
};
function genRow() {
  const kind = pick(['floor', 'floor', 'floor', 'floor', 'ramp', 'ramp', 'ceiling', 'wall', 'tiny']);
  const q = (v) => Math.round(v * 4) / 4;
  const x0 = q(real(-10, 10)),
    z0 = q(real(-10, 10));
  const sx = kind === 'tiny' ? 0.2 : q(real(2, 9)),
    sz = kind === 'tiny' ? 0.2 : q(real(2, 9));
  const y = kind === 'ramp' ? pick([0, 3.5]) : pick([0, 0, 0.05, 0.6, 3.5, 3.5, 7, q(real(-1, 8))]);
  const rise = kind === 'ramp' ? pick([3.5, q(real(0.5, 3.5))]) : 0;
  let positions = [x0, y, z0, x0 + sx, y + rise, z0, x0 + sx, y + rise, z0 + sz, x0, y, z0 + sz];
  if (kind === 'wall') positions = [x0, y, z0, x0 + sx, y, z0, x0 + sx, y + 3, z0, x0, y + 3, z0];
  const flip = R() < 0.5;
  const indices = flip ? [0, 2, 1, 0, 3, 2] : [0, 1, 2, 0, 2, 3];
  const up = kind === 'ceiling' ? -1 : 1;
  const row = { positions, indices };
  if (R() < 0.6) row.normals = Array.from({ length: 4 }, () => [0, up, 0]).flat();
  if (R() < 0.25) row.matrix = yawMatrix();
  if (kind === 'ceiling' && !row.normals) row.normals = [0, -1, 0, 0, -1, 0, 0, -1, 0, 0, -1, 0];
  return row;
}
const occJson = (o) => o && { w: o.w, h: o.h, cell: o.cell, x0: o.x0, z0: o.z0, covered: [...o.covered].join('') };
const chainJson = (cs) => cs.map((c) => c.flatMap((p) => [p.x, p.y]));
const link = (segs) => segs.map((s) => [{ x: s[0], y: s[1] }, { x: s[2], y: s[3] }]);
const segments = (inside, w, h) => af.splitEdges(inside, () => false, w, h).walls;
{
  R = caseRng(0xf1005);
  const levels = [];
  for (let L = 0; L < 10; L++) {
    const rows = Array.from({ length: int(3, 8) }, genRow);
    if (L === 0) rows.length = 0;
    const tris = af.floorTriangles(rows);
    const floors = af.deriveFloors(tris);
    const floors2 = af.deriveFloors(tris, { minGap: 1.5, minArea: 4 });
    const ys = Array.from({ length: 5 }, () => real(-2, 9));
    const surf = tris.map((t) => {
      const px = (t.ax + t.bx + t.cx) / 3 + real(-1, 1),
        pz = (t.az + t.bz + t.cz) / 3 + real(-1, 1);
      return [px, pz, af.surfaceY(t, px, pz)];
    });
    const thr = real(-1, 8);
    const occ = af.floorOccupancy(tris, { keep: (y) => y < thr });
    const occHalf = af.floorOccupancy(tris, { cell: 0.5 });
    const field = af.levelField(rows, floors);
    const links = af.storeyLinks(field);
    const links2 = af.storeyLinks(field, { rise: 4, join: 1 });
    const sheets = af.groupSheets(field, floors);
    const sheets2 = af.groupSheets(field, floors, { overlap: 0, rise: 0.5 });
    const rowMask = rows.map(() => (R() < 0.6 ? 1 : 0));
    const fo = af.fieldOccupancy(field, [0, 1], { rowMask: Uint8Array.from(rowMask) });
    const foAll = af.fieldOccupancy(field, [0, 1, 2]);
    const split = occ && foAll && occ.w === foAll.w && occ.h === foAll.h
      ? af.splitEdges(occ.at, foAll.at, occ.w, occ.h, (x, y) => (x + y) % 3 === 0)
      : null;
    const plans = [];
    const bounds = af.planBounds(tris);
    for (const wanted of [undefined, 1, 5, [0, 1], [1, 2.5, 0], []]) {
      const set = Array.isArray(wanted) ? wanted : [wanted ?? 0];
      const full = af.fieldOccupancy(field, [0, 1, 2, 3]);
      const pass = new Set([3, 4, 5, 20, 21]);
      const variants = [
        ['plain', {}],
        ['linkOnly', { link }],
        ['segments', { link, segments }],
        ['full', { link, full, bounds, pass }],
        ['fullOff', { link, full }],
        ['given', { floors: floors2, link, segments, cell: 0.5 }],
      ].filter(([name]) => wanted === undefined || (name !== 'fullOff' && name !== 'given'));
      for (const [name, opts] of variants) {
        const p = af.floorPlan(rows, wanted, opts);
        plans.push({
          wanted: wanted ?? null, name,
          out: { floors: p.floors, index: p.index, chains: chainJson(p.chains), openChains: chainJson(p.openChains), occupancy: occJson(p.occupancy), bounds: p.bounds },
        });
      }
    }
    const fieldJson = field && { w: field.w, h: field.h, cell: field.cell, x0: field.x0, z0: field.z0, start: [...field.start], y: [...field.y], storey: [...field.storey], row: [...field.row], count: field.count };
    const linkJson = (ls) => ls.map((l) => ({ ...l, cells: [...l.cells], far: [...l.far] }));
    levels.push({
      rows, tris, floors, floors2, ys, at: ys.map((y) => af.floorAt(floors, y)), surf, thr,
      bounds, bounds2: af.planBounds(tris, 0.5), occ: occJson(occ), occHalf: occJson(occHalf), field: fieldJson,
      links: linkJson(links), links2: linkJson(links2), sheets, sheets2, sheetOf: [...af.sheetOfStorey(sheets, floors.length + 1)],
      rowMask, fo: occJson(fo), foAll: occJson(foAll), split, plans,
    });
  }
  write('floors.json', { levels, ny: [af.FLOOR_NY, af.LEVEL_NY], gap: af.FLOOR_MIN_GAP, rise: af.STAIR_RISE });
}
{
  R = caseRng(0x91c4);
  const mat = () => (R() < 0.1 ? [1, 2, 3, 4, 2, 4, 6, 8, 0, 0, 1, 0, 0, 0, 0, 1] : R() < 0.5 ? yawMatrix() : Array.from({ length: 16 }, () => real(-2, 2)));
  const algebra = [];
  for (let i = 0; i < 40; i++) {
    const m = mat();
    const inv = pk.invertMat4(m);
    const p = vec(10);
    const box = { min: vec(5), max: null };
    box.max = box.min.map((v) => v + real(0.1, 4));
    const o = vec(10),
      d = vec(1);
    const tri = [...vec(5), ...vec(5), ...vec(5)];
    algebra.push({
      m, inv: inv && [...inv], p, tp: pk.transformPoint4(m, ...p), box, tb: pk.transformBounds(box, m), o, d, tri,
      rt: pk.rayTriangle(o, d, ...tri), ra: rayAabb(o, d, box),
    });
  }
  const hovers = [...Object.values(pk.MARKER_NAMES), 'Other', null].flatMap((name) =>
    ['exit', 'entrance', null].map((portal) => ({ name, portal, key: pk.hoverKeyForHit(name == null ? null : { name, portal }) })),
  );
  const scenes = [];
  for (let s = 0; s < 12; s++) {
    const entries = Array.from({ length: int(0, 6) }, (_, i) => {
      const r = genRow();
      const min = vec(10);
      const e = { key: `k${i}`, aabb: { min, max: min.map((v) => v + real(1, 8)) }, blockIndex: int(0, 2), elementIndex: int(0, 3), modelIndex: int(0, 5) };
      if (R() < 0.7) Object.assign(e, { positions: r.positions, indices: r.indices, matrix: r.matrix ?? [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1] });
      return e;
    });
    const model = buildAutomapModel(entries);
    const rec = { revealed: new Set(entries.filter(() => R() < 0.8).map((e) => e.key)) };
    const markers = Array.from({ length: int(0, 3) }, (_, i) => {
      const min = vec(6);
      const m = { name: pick(Object.values(pk.MARKER_NAMES)), portal: maybe(0.3, pick(['exit', 'entrance'])), id: maybe(0.3, i), note: maybe(0.3, 'a note'), teleporterKey: maybe(0.2, 'tk') };
      if (R() < 0.5) m.aabb = { min, max: min.map((v) => v + real(0.5, 3)) };
      else Object.assign(m, { bounds: { min: [-0.5, -0.5, -0.5], max: [0.5, 1, 0.5] }, matrix: yawMatrix() });
      return clean(m);
    });
    const hitJson = (h) => h && { kind: h.kind, name: h.name ?? null, portal: h.portal ?? null, id: h.id ?? null, note: h.note ?? null, tk: h.teleporterKey ?? null, key: h.key ?? null, distance: h.distance, point: h.point, normal: h.normal };
    const rays = [];
    for (let i = 0; i < 25; i++) {
      const origin = [real(-15, 15), real(5, 20), real(-15, 15)];
      const aim = entries.length && R() < 0.7 ? pick(entries) : null;
      const target = aim ? (aim.positions && R() < 0.6 ? [aim.positions[0] + 0.5, aim.positions[1], aim.positions[2] + 0.5] : aim.aabb.min.map((v, k) => (v + aim.aabb.max[k]) / 2)) : vec(10);
      const d = target.map((v, k) => v - origin[k]);
      const l = Math.hypot(...d);
      const ray = { origin, dir: d.map((v) => v / l) };
      const stats = { picks: 0, triangleTests: 0 };
      rays.push({ ray, hit: hitJson(pk.pickAutomap({ ray, model, rec, markers, stats })), tests: stats.triangleTests });
    }
    // the picker's cache over a short mouse script
    const proj = [1.2, 0, 0, 0, 0, 1.6, 0, 0, 0, 0, -1.002, -1, 0, 0, -0.2002, 0];
    const view = [1, 0, 0, 0, 0, 0, -1, 0, 0, 1, 0, 0, 0, 0, -30, 1];
    const picker = pk.createAutomapPicker();
    const script = [];
    for (let i = 0; i < 12; i++) {
      const px = pick([100, 100, 120, real(0, 400)]),
        py = pick([80, 80, real(0, 300)]),
        stamp = pick(['', '', 'a']);
      if (R() < 0.1) {
        picker.invalidate();
        script.push({ invalidate: true });
      }
      const hit = picker.pick({ proj, view, panel: { w: 400, h: 300 }, px, py, model, rec, markers, stamp });
      script.push({ px, py, stamp, hit: hitJson(hit), ray: pk.panelRay(proj, view, { w: 400, h: 300 }, px, py), picks: picker.stats.picks, tests: picker.stats.triangleTests });
    }
    scenes.push({ entries, revealed: [...rec.revealed], markers, rays, proj, view, script, order: model.rows.map((r) => r.key) });
  }
  write('pick.json', { algebra, hovers, scenes });
}

// ─── AUTOMAP STORE ────────────────────────────────────────────────────────────────────────────────────────────────────
// One scripted session over the module's store. The level is a 3x3 of floor slabs with a wall on each, in two layouts
// (the second renames a block); the collider is those boxes, with door and moved buckets among them.
const levelEntries = (layout) => {
  const out = [];
  for (let b = 0; b < 2; b++)
    for (let i = 0; i < 3; i++)
      for (let j = 0; j < 3; j++) {
        const blockName = b === 1 && layout === 1 ? 'N3' : `N${b + 1}`;
        const x = b * 12 + i * 4,
          z = j * 4;
        out.push({ key: `${b}:${i}${j}f`, aabb: { min: [x, -1, z], max: [x + 4, 0, z + 4] }, blockIndex: b, blockName, elementIndex: i, modelIndex: j });
        out.push({ key: `${b}:${i}${j}w`, aabb: { min: [x, 0, z], max: [x + 0.5, 3, z + 4] }, blockIndex: b, blockName, elementIndex: i, modelIndex: j + 3 });
      }
  return out;
};
const bucketOf = (i) => (i % 7 === 3 ? `door${i}` : i % 11 === 5 ? `moved${i}` : `b${i}`);
function storeCollider(entries) {
  const ray = (o, d, max) => {
    let best = Infinity,
      bi = -1;
    entries.forEach((e, i) => {
      const t = rayAabb(o, d, e.aabb);
      if (t !== null && t <= max && t < best) [best, bi] = [t, i];
    });
    return { best, bi };
  };
  return {
    raycastHit: (o, d, m) => {
      const r = ray(o, d, m);
      return r.bi < 0 ? null : { dist: r.best, key: bucketOf(r.bi) };
    },
    raycast: (o, d, m) => ray(o, d, m).best,
  };
}
{
  R = caseRng(0x5707e);
  const layouts = [levelEntries(0), levelEntries(1)];
  const models = layouts.map((e) => buildAutomapModel(e));
  const recJson = (r) =>
    r && {
      revealed: [...r.revealed], visited: [...r.visitedThisRun], ed: r.entranceDiscovered, lv: num(r.lastVisited), bn: r.blockNames ?? null,
      notes: [...r.notes].map(([id, n]) => [id, n.position, n.note]), tp: [...r.teleporters].map(([k, c]) => [k, c.entrance.pos, c.entrance.yawDeg, c.exit.pos, c.exit.yawDeg]),
      trail: r.trail ? [...r.trail] : null, all: !!r.trailAll, drops: r.drops ? [...r.drops] : null, layouts: r.layouts ? [...r.layouts.keys()] : null,
    };
  const keys = ['1/A', '1/B', '2/C', '-1/D#7'];
  const snaps = [];
  let now = 1000;
  let target = { dungeon: '1/A' };
  const recOf = (t) => (t.dungeon ? amap.getDungeonAutomap(t.dungeon) : amap.getInteriorAutomap());
  const ops = [];
  amap.registerAutomapConsoleCommands();
  setValue('Map', 'AutomapNumberOfDungeons', 2);
  amap.resetAutomapStore();
  for (let s = 0; s < 260; s++) {
    now += pick([0, 1, 5, 60]);
    const r = s === 0 ? 0 : R();
    let op;
    if (r < 0.06) {
      op = { op: 'enter', key: pick(keys), now, load: R() < 0.2 };
      amap.enterDungeonAutomap(op.key, now, { fromLoad: op.load });
      target = { dungeon: op.key };
    } else if (r < 0.09) {
      op = { op: 'exit', now: R() < 0.3 ? null : now };
      amap.exitDungeonAutomap(op.now);
    } else if (r < 0.13) {
      op = { op: 'snapshot', now: R() < 0.3 ? null : now };
      op.out = clean(amap.snapshotAutomap(op.now));
      snaps.push(op.out);
    } else if (r < 0.15) {
      op = { op: 'restore', snap: pick([null, { x: { revealed: ['j', 'k'], notes: [['3', { position: [1, 2, 3], note: 'n' }], ['x', {}]], drops: [[1, 2, 3, 4, 5, 6], [1]], lastVisited: 5 } }, ...snaps.slice(-3)]) };
      amap.restoreAutomap(op.snap);
    } else if (r < 0.16) {
      op = { op: 'reset' };
      amap.resetAutomapStore();
    } else if (r < 0.18) {
      op = { op: 'keep', n: int(0, 3) };
      setValue('Map', 'AutomapNumberOfDungeons', op.n);
    } else if (r < 0.2) {
      op = { op: 'interior', disc: R() < 0.5 };
      amap.enterInteriorAutomap({ dungeonEntranceDiscovered: op.disc });
      target = { interior: true };
    } else if (r < 0.21) {
      op = { op: 'leaveInterior' };
      amap.exitInteriorAutomap();
    } else if (r < 0.29) {
      op = { op: 'bind', layout: int(0, 1) };
      op.out = amap.bindAutomapLayout(recOf(target), models[op.layout]);
    } else if (r < 0.32) {
      op = { op: 'command', name: pick(['map_revealall', 'map_hideall', 'map_teleportmode']) };
      op.out = executeConsoleCommand(op.name);
    } else if (r < 0.37) {
      const live = amap.liveDungeonAutomapKey();
      op = { op: 'merge', key: pick([live, live, ...keys, null]), rows: pick([null, ['0:00f', '0:01w', 'zz', 3, '1:22f'], ['0:00f']]) };
      op.out = amap.mergePartyAutomap(op.key, op.rows);
    } else if (r < 0.55) {
      const rec = recOf(target);
      const layout = int(0, 1);
      op = { op: 'reveal', layout, eye: [real(0, 24), real(0.5, 2.5), real(0, 12)], fwd: (() => { const d = [real(-1, 1), real(-0.8, 0.1), real(-1, 1)]; const l = Math.hypot(...d); return d.map((v) => v / l); })() };
      op.out = rec ? amap.automapRevealTick(rec, { eye: op.eye, fwd: op.fwd, collider: storeCollider(layouts[layout]), model: models[layout], isDoorBucket: (k) => k.startsWith('door'), isMovedBucket: (k) => k.startsWith('moved') }).rays : null;
    } else if (r < 0.58) {
      op = { op: 'entrance', at: R() < 0.1 ? null : vec(12), centre: vec(12) };
      const rec = recOf(target);
      if (rec) amap.automapEntranceTick(rec, op.at, op.centre, storeCollider(layouts[0]));
    } else if (r < 0.7) {
      const rec = recOf(target);
      const name = pick([null, null, null, null, 'UserNoteMarker_0', 'UserNoteMarker_1', 'UserNoteMarker_x', 'PortalMarker']);
      op = { op: 'note', name, point: maybe(0.9, vec(3)), normal: maybe(0.7, [0, 1, 0]), edit: R() < 0.7, verb: pick(['add', 'add', 'remove', 'set']), text: pick(['', 'a short note', 'x'.repeat(70)]), id: int(0, 3) };
      const hit = R() < 0.05 ? null : clean({ name: op.name, point: op.point, normal: op.normal });
      op.hit = hit;
      if (rec) op.out = op.verb === 'add' ? amap.tryAddOrEditUserNote(rec, hit, { editOnCreation: op.edit }) : op.verb === 'remove' ? amap.tryRemoveUserNote(rec, hit) : amap.setUserNote(rec, op.id, op.text);
    } else if (r < 0.74) {
      const rec = recOf(target);
      op = { op: 'portal', a: { pos: pick([[1, 2, 3], vec(5)]), yawDeg: pick([0, 90, -45, real(-180, 180)]) }, b: { pos: pick([[4, 5, 6], vec(5)]), yawDeg: pick([0, 180, real(-180, 180)]) } };
      if (rec) op.out = amap.recordTeleporterConnection(rec, op.a, op.b);
    } else if (r < 0.92) {
      const rec = recOf(target);
      op = { op: 'trail', eye: [real(0, 8), pick([1.7, 4.7, real(-1, 6)]), real(0, 8)], fall: pick([null, null, real(2, 8)]) };
      if (rec) op.out = amap.automapTrailTick(rec, op.eye, undefined, op.fall);
    } else {
      const rec = recOf(target);
      op = { op: pick(['revealAll', 'hideAll']), layout: int(0, 1) };
      if (rec) op.out = op.op === 'revealAll' ? amap.revealAllAutomap(rec, models[op.layout]) : amap.hideAllAutomap(rec);
    }
    op.target = target.dungeon ?? null;
    const rec = recOf(target);
    op.rec = recJson(rec);
    op.inside = amap.automapIsPlayerInside();
    op.live = amap.liveDungeonAutomapKey();
    op.has = keys.filter((k) => amap.getDungeonAutomap(k) != null);
    if (rec && R() < 0.2) {
      op.way = amap.automapWaySteps(rec).map((w) => [w.entrance.pos, w.exit.pos]);
      op.points = amap.automapTrailPoints(rec);
    }
    ops.push(clean(op));
  }
  const fmt = [0, 0.05, -0.04, -1.25, 1.25, 2.35, NaN, Infinity, 123.456, -0].map((v) => ({ v: num(v), s: amap.formatF1(v) }));
  const yaws = [0, 90, -45, 33.3].map((y) => ({ y, q: amap.yawQuaternion(y), s: amap.quaternionString(amap.yawQuaternion(y)) }));
  const locs = [null, { name: 'Fort' }, { regionIndex: 17, name: 'Cave' }, { arena: true, regionIndex: 3, mapTableData: { mapId: -5 } }, { arena: true, capital: true, regionIndex: 3, name: 'X' }, { country: true, regionIndex: 70, name: 'Lair', mapTableData: { mapId: 99 } }].map((loc) => ({ loc, key: amap.automapKeyOf(loc), named: amap.automapKeyOf(loc, 'Given') }));
  const ids = [null, 'UserNoteMarker_3', 'UserNoteMarker_', 'UserNoteMarker_1.5', 'UserNoteMarker_-2', 'Other_1', 'UserNoteMarker_ 4'].map((n) => ({ n, id: amap.userNoteIdFromName(n) }));
  write('store.json', { ops, layouts, fmt, yaws, locs, ids });
}

// ─── THE TRAVEL SESSION ───────────────────────────────────────────────────────────────────────────────────────────────
// A scripted party over a fake host whose answers are the step's world, written down whole. Prompts and journeys are
// numbered by the host in call order; a later step answers a prompt or ends a journey by that number.
{
  R = caseRng(0x101);
  const runs = [];
  const flush = () => new Promise((r) => setTimeout(r, 0));
  for (let run = 0; run < 8; run++) {
    const me = pick(['a1', 'a2']);
    const names = { a1: 'Ann', a2: 'Bo', a3: 'Cy' };
    const L = [100, 200];
    let W = null;
    let log = [];
    let promptN = 0;
    const open = new Map();
    const travels = [];
    const memberOf = (a) => W.party?.members.find((m) => m.acct === a);
    const host = {
      social: () => (W.party === undefined ? null : { party: W.party, acct: me, now: () => W.now, leads: () => !!W.party && W.party.leader === me }),
      gathered: () => (W.party ? W.gathered.map(memberOf).filter(Boolean) : []),
      nearLeader: () => W.nearLeader,
      here: () => ({ x: W.here[0], y: W.here[1] }),
      outdoors: () => W.outdoors,
      alive: () => W.alive,
      busy: () => W.busy,
      moving: () => W.moving,
      journeying: () => W.journeying,
      refusal: () => W.refusal,
      fare: (to, opts) => ({ opts, computed: { totalCost: W.cost, piecesCost: W.pieces }, afford: W.afford, unwell: W.unwell }),
      canAfford: () => W.afford,
      myToggles: () => tl.tripOptionsOf(W.toggles),
      feet: () => ({ x: W.feet[0], z: W.feet[1] }),
      get radius() {
        return W.radius;
      },
      placeName: (to, fallback) => fallback || `Place ${to.x},${to.y}`,
      prompt: (rows, yes, no) => {
        const h = ++promptN;
        open.set(h, { yes, no });
        log.push(['prompt', h, rows]);
        return h;
      },
      closePrompt: (h) => {
        open.delete(h);
        log.push(['close', h]);
      },
      say: (t) => log.push(['say', t]),
      mid: (t, s) => log.push(['mid', t, s ?? null]),
      tabOpen: () => W.tab,
      travel: (p, opts, computed) => {
        const b = p.besideAt?.() ?? null;
        log.push(['travel', travels.length, p.pixel.x, p.pixel.y, p.name, p.besideText ?? null, p.besideMissedText ?? null, p.besideSeat ?? null, b && [b.x, b.y, b.z], tl.tripBits(opts), computed?.totalCost ?? null]);
        return new Promise((resolve) => travels.push(resolve));
      },
      openMap: () => log.push(['map']),
      clock: () => W.clock,
      relayOk: () => W.relay,
      poseDirty: () => log.push(['dirty']),
    };
    const pt = createPartyTravel(host);
    let clock = 10_000;
    const skew = pick([0, 5000]);
    let round = null;
    let lp = [...L];
    const steps = [];
    for (let s = 0; s < 34; s++) {
      clock += pick([100, 260, 300, 1000, 3000, 20_000]);
      const now = clock + skew;
      // the leader's round, when the leader is another
      if (me !== 'a1') {
        if (!round && R() < 0.25) round = { x: pick([L[0] + 3, 7]), y: pick([L[1], 9]), o: int(0, 7), at: Math.round(now) - int(0, 2000) };
        else if (round && round.go == null && R() < 0.12) round = { ...round, go: Math.round(now) };
        else if (round && R() < 0.08) round = null;
        if (round?.go != null && R() < 0.4) lp = [round.x, round.y];
        else if (R() < 0.1) lp = [...L];
      }
      const mine = pt.poseFields();
      const pose = (a) => {
        if (a === me) return { px: W?.here?.[0] ?? L[0], py: W?.here?.[1] ?? L[1], in: 0, ...mine };
        if (a === 'a1') return { px: lp[0], py: lp[1], in: pick([0, 0, 0, 1]), loc: maybe(0.3, 'Hold'), ...(round ? { tv: round } : {}), wx: maybe(0.3, (lp[0] + 0.5) * 32768), wy: maybe(0.3, 2), wz: maybe(0.3, (499 - lp[1] + 0.5) * 32768) };
        const lead = me === 'a1' ? pt.state.trip : null;
        return { px: pick([L[0], lp[0]]), py: L[1], in: 0, ...(lead && R() < 0.5 ? { tr: lead.at } : {}), ...(lead && R() < 0.1 ? { td: lead.at } : {}) };
      };
      const party = R() < 0.03 ? null : {
        leader: 'a1',
        members: ['a1', 'a2', 'a3'].map((a) => clean({ acct: a, name: names[a], online: R() < 0.95, p: R() < 0.05 ? null : pose(a) })),
      };
      const was = W;
      const keep = (k, fresh) => (was && R() < 0.85 ? was[k] : fresh());
      W = {
        party, now, clock, outdoors: keep('outdoors', () => R() < 0.9), alive: keep('alive', () => R() < 0.97), busy: keep('busy', () => R() < 0.12),
        moving: keep('moving', () => R() < 0.2), journeying: keep('journeying', () => R() < 0.1),
        refusal: keep('refusal', () => (R() < 0.1 ? pick(['You cannot travel while enemies are near.', 'Not now.']) : null)),
        afford: keep('afford', () => R() < 0.85), unwell: keep('unwell', () => R() < 0.1), cost: keep('cost', () => pick([0, 12, 340.6])), pieces: keep('pieces', () => pick([0, 5])),
        toggles: keep('toggles', () => int(0, 7)), feet: keep('feet', () => [real(-2, 2), real(-2, 2)]), radius: keep('radius', () => pick([2, 50])),
        relay: keep('relay', () => R() < 0.95), tab: keep('tab', () => R() < 0.2), nearLeader: keep('nearLeader', () => R() < 0.75),
        here: R() < 0.6 ? [...lp] : keep('here', () => [L[0] + 1, L[1]]), gathered: keep('gathered', () => ['a1', 'a2', 'a3'].filter((a) => a !== me && R() < 0.7)),
      };
      log = [];
      const r = open.size && R() < 0.35 ? 0.8 : travels.some(Boolean) && R() < 0.35 ? 0.9 : R();
      let op;
      if (r < 0.55) {
        op = { op: 'tick' };
        pt.tick();
      } else if (r < 0.66) {
        const pickTo = { pixel: { x: pick([L[0] + 3, W.here[0], 50]), y: pick([L[1], 60]) }, name: pick(['', 'Wayrest']) };
        const bits = int(0, 7);
        op = { op: 'propose', x: pickTo.pixel.x, y: pickTo.pixel.y, name: pickTo.name, bits, pc: R() < 0.1, cost: pick([0, 25]), none: R() < 0.05 };
        op.out = pt.propose(op.none ? null : pickTo, { ...tl.tripOptionsOf(bits), playerControlled: op.pc }, { totalCost: op.cost, piecesCost: 0 });
      } else if (r < 0.71) {
        op = { op: 'command', name: pick(['leader', 'travel']) };
        op.out = pt.command(op.name);
      } else if (r < 0.75) {
        op = { op: 'respond', yes: R() < 0.6 };
        op.out = pt.respond(op.yes);
      } else if (r < 0.85 && open.size) {
        const h = pick([...open.keys()]);
        op = { op: 'answer', h, yes: R() < 0.6 };
        const a = open.get(h);
        open.delete(h);
        (op.yes ? a.yes : a.no)();
      } else if (r < 0.92 && travels.some(Boolean)) {
        const i = pick(travels.map((t, k) => (t ? k : -1)).filter((k) => k >= 0));
        op = { op: 'resolve', i, went: R() < 0.6 };
        travels[i](op.went);
        travels[i] = null;
      } else if (r < 0.95) {
        op = { op: 'mapOffer' };
        op.out = pt.mapOffer();
      } else if (r < 0.97) {
        op = { op: 'sent' };
        pt.sent(pt.poseFields());
      } else if (r < 0.98) {
        op = { op: 'openMap' };
        pt.openMap();
      } else {
        op = { op: 'reset' };
        pt.reset();
      }
      await flush();
      const st = pt.state;
      const t = st.trip;
      steps.push(clean({
        W, ...op, log, status: pt.status(), pose: pt.poseFields(),
        state: {
          trip: t && { at: t.at, x: t.x, y: t.y, o: t.o, name: t.name, go: t.go ?? null, goSent: !!t.goSent, started: !!t.started, arrived: !!t.arrived, count: t.count ?? null },
          vote: st.vote, decline: st.decline, near: st.near, asked: st.asked, promptFor: st.promptFor, mapPending: st.mapPending,
          stay: st.stay && [st.stay.x ?? null, st.stay.y ?? null],
          follow: st.follow && { at: st.follow.at, x: st.follow.x ?? null, y: st.follow.y ?? null, o: st.follow.o ?? null, acct: st.follow.acct, name: st.follow.name ?? null, since: st.follow.since, from: [st.follow.from?.px ?? null, st.follow.from?.py ?? null] },
        },
      }));
    }
    runs.push({ me, steps });
  }
  write('travel.json', { runs });
}
