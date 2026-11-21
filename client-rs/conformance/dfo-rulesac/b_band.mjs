// src/scenes/world.js's band and raider chases against the Rust (crates/dfo-rulesac band_chase).
//
// The chase lives inside world.js's boot closure: each function's text is read out of world.js and run over a fake
// host (`with`), with the real travelBands.js, seaRaiders.js and wildAlert.js under it. The host's answers (the bands
// and raiders about, a wander, a make, a room, a journey roll, a yaw, a stand, the sea, the notice die) are drawn from a
// seeded die and written per kind as queues; the Rust door pops them in order and logs what it was asked, which must be
// what the JS was asked. After each op both books are written whole.
import { readFileSync } from 'node:fs';
import { rulesacCases, mulberry32 } from './cases.mjs';

const src = '../../../src/';
const tb = await import(`${src}systems/travel/travelBands.js`);
const sr = await import(`${src}systems/seaRaiders.js`);
const { createWildAlert } = await import(`${src}systems/wild/wildAlert.js`);
const { NATIVE_PER_M } = await import(`${src}systems/travel/travelDungeons.js`);

const world = readFileSync(new URL('../../../src/scenes/world.js', import.meta.url), 'utf8');
/** A closure function's text: from `  function name(` to its closing brace (// comments skipped). */
function grab(name) {
  const start = world.indexOf(`\n  function ${name}(`);
  if (start < 0) throw new Error(`world.js: ${name} not found`);
  let depth = 0;
  let i = world.indexOf('{', start);
  for (; i < world.length; i++) {
    const ch = world[i];
    if (ch === '/' && world[i + 1] === '/') { i = world.indexOf('\n', i); continue; }
    if (ch === '{') depth++;
    else if (ch === '}' && --depth === 0) break;
  }
  return world.slice(start, i + 1);
}
const FNS = ['travelViewBands', 'bandPrune', 'bandMake', 'bandPlace', 'bandDrop', 'bandPeerChase', 'bandSpend', 'bandHear',
  'bandWord', 'bandFrame', 'overworldLedgerHeard', 'travelViewRaiders', 'seaRaidSpend', 'seaRaidPeerChase', 'seaRaidHear',
  'seaRaidHeld', 'seaRaidWord', 'raidFrame'];
const resetLine = world.match(/tvBandSeen = \{ at: null, life: -1, list: \[\] \}; _bandChase\.clear\(\);[^\n]*?wildBands\.prune\(\(\) => false\);/);
if (!resetLine) throw new Error('world.js: the band reset not found');
const TV_RAID_LIST_MS = world.match(/const TV_RAID_LIST_MS = (\d+);/)[1];

const IMP = {
  ...tb, createWildAlert, NATIVE_PER_M,
  raiderSight: sr.raiderSight, raiderChaseStep: sr.chaseStep, RAID_NATIVE_PIXEL: sr.NATIVE_PIXEL, RAIDER_CONTACT_M: sr.RAIDER_CONTACT_M,
  RAIDER_CONTACT_PLAY_M: sr.RAIDER_CONTACT_PLAY_M, RAIDERS_WIRE_MAX: sr.RAIDERS_WIRE_MAX, RAIDER_WORD_MS: sr.RAIDER_WORD_MS,
  raiderWordOf: sr.raiderWordOf, validRaiderWord: sr.validRaiderWord, raiderLifeOf: sr.raiderLifeOf, raiderNearMe: sr.raiderNearMe,
  RAIDER_LIFE_MS: sr.RAIDER_LIFE_MS,
};
const body = `const { ${Object.keys(IMP).join(', ')} } = imp;
with (H) { return (() => {
  const TV_RAID_LIST_MS = ${TV_RAID_LIST_MS};
  let tvBandSeen = { at: null, life: -1, list: [] };
  const _bandChase = new Map(); const wildBands = createWildAlert(); const _bandSpent = new Set(); const _bandMake = new Map();
  const _bandPos = new Map(); const _bandPeer = new Map(); const _bandSpentAt = [];
  const tvRaid = { list: [], at: -Infinity, chase: new Map(), spent: new Set(), clock: 0, life: -1, peer: new Map(), spentAt: [] };
  let _bandWordKey = ''; let _bandClock = 0; let _seaRaidWordKey = '';
  ${FNS.map(grab).join('\n')}
  function reset() { ${resetLine[0]} }
  return { travelViewBands, bandFrame, bandHear, bandWord, bandDrop, overworldLedgerHeard, raidFrame, seaRaidHear, seaRaidWord, reset,
    book: () => ({ tvBandSeen, _bandChase, wildBands, _bandSpent, _bandMake, _bandPos, _bandPeer, _bandSpentAt, _bandWordKey, _bandClock, tvRaid, _seaRaidWordKey }) };
})(); }`;
const make = new Function('imp', 'H', body);

const MET = ['avoided', 'ignored', 'met'];
const FROM = ['', 'aaa', 'mmm', 'mmz', 'zzz', 'Zed'];
const ME = 'mmm';

/** One scenario: `ops` run over a host; `raid` runs the sea's ops, else the land's. */
function run(seed, raid) {
  const R = mulberry32(seed * 7919 + (raid ? 3 : 1));
  const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
  const pick = (l) => l[Math.floor(R() * l.length)];
  const Q = {}, C = {};
  const ask = (kind, args, answer) => { (Q[kind] ??= []).push(answer); (C[kind] ??= []).push(args); return answer; };
  let st = {};
  const seenBands = new Map();   // every band met (the whole object; the queues carry ids)
  const known = new Set();
  const H = Object.create(null, Object.getOwnPropertyDescriptors({
    worldMoveBusy: () => st.busy,
    get travelView() { return { active: st.up }; },
    get playerEntity() { return { health: st.hold ? 0 : 100, preventEnemySpawns: false, level: 5 }; },
    modes: { deathUp: () => false, mode: 'exterior' },
    gamePaused: () => false,
    playerAfloat: () => false,
    isEnhanced: () => true,
    walkMode: true,
    playerSpawned: true,
    getPref: () => true,
    get player() { return { isPlayerSwimming: false, pos: [st.feet[0], 0, st.feet[1]], feetAt: () => [0, 0, 0] }; },
    _inAnyLocationRect: () => st.off,
    bandNowMs: () => st.ms,
    raidNowMs: () => st.ms,
    state: { worldCoords: (p) => ({ x: p[0], z: p[2] }) },
    worldTimeScale: () => st.scale,
    wildStealth: () => st.stealth,
    performance: { now: () => st.perf },
    get online() { return { id: ME }; },
    playerTravelPixel: () => ({ x: st.pixel[0], y: st.pixel[1] }),
    bandOk: () => true,
    bandsNear: (o) => {
      const all = tb.bandsNear({ ...o, ok: () => true }).filter(() => R() < 0.15);
      for (const b of all) { seenBands.set(b.id, b); known.add(b.id); }
      ask('near', [o.at.x, o.at.y, o.ms, o.night], all.map((b) => ({ id: b.id })));
      return all;
    },
    bandNight: (ms) => ask('night', [ms], R() < 0.4),
    wanderAt: (b, ms) => { const p = tb.wanderAt(b, ms, () => true); ask('wander', [b.id, ms], [p.x, p.z]); return p; },
    maps: { getClimateIndex: () => 0, getFaunaBand: () => 0 },
    bandLevelOf: () => 1, bandSizeOf: () => 1, wildBornHere: () => false, WILD_PACK_MULT: 4, seededRng: () => null, bandMakeSeed: (b) => { st.makeFor = b.id; return 0; },
    enemyDisplayName: (t) => `foe${t}`,
    rollGroupComposition: () => {
      const hit = R() < 0.15 ? (R() < 0.5 ? null : { mobileTypes: [] }) : { mobileTypes: [int(0, 40), int(0, 40)] };
      const mk = hit?.mobileTypes?.length ? { mobileTypes: hit.mobileTypes, name: `foe${hit.mobileTypes[0]}` } : null;
      ask('make', [st.makeFor], mk);
      return hit;
    },
    bandRoom: (mk) => ask('room', [mk], R() < 0.85),
    journeyMet: () => ask('met', [], pick(MET)),
    bandYaw: (pos) => ask('yaw', [pos.x, pos.z], R() * 6 - 3),
    bandStand: (mk, yaw, dist) => ask('stand', [mk, yaw, dist], R() < 0.5),
    owSaySpent: (id) => { ask('say', [id], null); },
    // the sea's
    warmAshesOn: () => st.at, raidQuarry: () => true,
    navalRaidersOn: () => st.naval,
    raidShips: (at) => { ask('ships', [at], null); },
    get naval() { return { raiderHeld: () => st.held.map(([id, x, z]) => ({ id, pos: [x, 0, z] })) }; },
    isNight: () => st.night, minuteNow: () => 0,
    raidContact: () => { ask('contact', [], null); },
    raidersNear: (o) => {
      const all = sr.raidersNear({ ...o, open: () => true, sea: () => true }).filter(() => R() < 0.7);
      for (const r of all) known.add(r.id);
      return ask('raiders', [o.at.x, o.at.y, o.ms], all.map((r) => ({ id: r.id, x: r.x, z: r.z })));
    },
    tvRaidOpen: () => true,
    tvRaidSea: (x, z) => ask('sea', [x, z], R() < 0.97),
  }));
  const realRandom = Math.random;
  Math.random = () => ask('roll', [], R());
  const w = make(IMP, H);
  Math.random = realRandom;
  const bm = w.book;

  const snap = () => {
    const b = bm();
    const ids = [...known];
    const t = b.tvRaid;
    if (raid) {
      return { raid: { list: t.list.map((r) => r.id), at: t.at, chase: [...t.chase].map(([id, c]) => [id, c.raider.id, c.pos.x, c.pos.z, c.best, c.bestAt]),
        spent: [...t.spent], clock: t.clock, life: t.life, peer: [...t.peer].map(([id, p]) => [id, p.x, p.z, p.at, p.from, p.hold]),
        spentAt: [...t.spentAt], wordKey: b._seaRaidWordKey } };
    }
    return {
      seen: { at: b.tvBandSeen.at ? [b.tvBandSeen.at.x, b.tvBandSeen.at.y] : null, life: b.tvBandSeen.life, night: b.tvBandSeen.night ?? null,
        list: b.tvBandSeen.list.map((o) => o.id) },
      chase: [...b._bandChase].map(([id, c]) => [id, c.band.id, c.pos.x, c.pos.z, c.gainAt, c.best, c.dist, c.tries, c.retryAt, c.yaw ?? null]),
      wild: ids.filter((id) => b.wildBands.alerted(id) || b.wildBands.unaware(id)).map((id) => [id, b.wildBands.alerted(id), b.wildBands.alertedAt(id)]),
      spent: [...b._bandSpent], make: [...b._bandMake], pos: [...b._bandPos].map(([id, p]) => [id, p.ms, p.x, p.z]),
      peer: [...b._bandPeer].map(([id, p]) => [id, p.x, p.z, p.at, p.from, p.hold]), spentAt: [...b._bandSpentAt], wordKey: b._bandWordKey,
      clock: b._bandClock,
    };
  };

  // the world: a pixel, a clock, the feet near a band or a raider
  const life0 = int(2000, 4000);
  let ms = (raid ? sr.RAIDER_LIFE_MS : tb.BAND_LIFE_MS) * life0 + int(0, 600000);
  let perf = int(1000, 100000);
  let pixel = [int(-300, 1300), int(-100, 600)];
  let feet = [pixel[0] * 32768 + 16384, (499 - pixel[1]) * 32768 + 16384];
  let now = int(0, 1e6);
  const ops = [];
  const out = [];
  const nearFeet = () => {
    const list = raid ? bm().tvRaid.list : bm().tvBandSeen.list;
    if (!list.length || R() < 0.3) return;
    const o = pick(list);
    const p = raid ? { x: o.x, z: o.z } : tb.wanderAt(seenBands.get(o.id) ?? o, ms, () => true);
    const m = raid ? sr.NATIVE_PIXEL / 819.2 : NATIVE_PER_M;
    const a = R() * Math.PI * 2, d = R() * (raid ? 1100 : 250);
    feet = [p.x + Math.sin(a) * d * m, p.z + Math.cos(a) * d * m];
  };
  const word = () => {
    const ids = [...known].filter((id) => (raid ? id[0] === 'r' : id[0] === 'b'));
    const n = int(0, 4);
    const e = Array.from({ length: n }, () => [R() < 0.9 && ids.length ? pick(ids) : pick(['b1.2.3', 'r1.2.3', 'x', 7]),
      feet[0] + int(-5000, 5000), feet[1] + int(-5000, 5000), pick([0, 1, 1, 2])]);
    return R() < 0.05 ? pick([null, 'x', [[1, 2]]]) : e;
  };
  const N = int(25, 45);
  for (let k = 0; k < N; k++) {
    const r = R();
    perf += int(0, 2500);
    now += int(0, 2500);
    if (R() < 0.04) ms += (raid ? sr.RAIDER_LIFE_MS : tb.BAND_LIFE_MS) * int(1, 2);
    else ms += int(0, 3000);
    if (R() < 0.05) pixel = [pixel[0] + int(-3, 3), pixel[1] + int(-3, 3)];
    if (R() < 0.3) nearFeet();
    st = { busy: R() < 0.04, up: R() < 0.85, hold: R() < 0.04, off: R() < 0.03, ms, feet, scale: pick([1, 1, 4, 12, 30, 60]), stealth: int(0, 60),
      perf, pixel, at: R() < 0.93, naval: R() < 0.05, held: R() < 0.5 ? [] : [['r1.2.3', 5, 6]], night: R() < 0.3 };
    let op;
    if (!raid) {
      if (r < 0.55) op = { op: 'frame', now, dt: pick([0.016, 0.033, 0.1, 0.1, 0.25]) };
      else if (r < 0.7) op = { op: 'hear', from: pick(FROM), raw: word(), hold: pick([tb.BAND_WORD_MS, 20000]), aged: pick([0, 0, 1500, 4000]) };
      else if (r < 0.82) op = { op: 'word', frame: R() < 0.6, full: R() < 0.4 };
      else if (r < 0.88) op = { op: 'view' };
      else if (r < 0.93) op = { op: 'heard', ids: [...known].filter(() => R() < 0.2) };
      else if (r < 0.97) op = { op: 'drop' };
      else op = { op: 'reset' };
    } else {
      if (r < 0.6) op = { op: 'rframe', dt: pick([0.016, 0.033, 0.1, 0.1, 0.25]) };
      else if (r < 0.75) op = { op: 'rhear', from: pick(FROM), raw: word(), hold: pick([sr.RAIDER_WORD_MS, 20000]), aged: pick([0, 0, 1500, 4000]) };
      else if (r < 0.9) op = { op: 'rword', frame: R() < 0.6, full: R() < 0.4 };
      else op = { op: 'heard', ids: [...known].filter(() => R() < 0.2) };
    }
    const keys = raid ? ['hold', 'busy', 'at', 'naval', 'held', 'scale', 'up', 'feet', 'night', 'perf', 'ms', 'pixel']
      : ['busy', 'up', 'hold', 'off', 'ms', 'feet', 'scale', 'stealth', 'perf', 'pixel'];
    op.st = Object.fromEntries(keys.map((k) => [k, st[k]]));
    let ret = null, frame = op.frame ? {} : null;
    switch (op.op) {
      case 'frame': w.bandFrame(op.now, op.dt); break;
      case 'hear': w.bandHear(op.from, op.raw, op.hold, op.aged); break;
      case 'word': ret = w.bandWord(frame, op.full); break;
      case 'view': ret = w.travelViewBands().map((b) => b.id); break;
      case 'heard': w.overworldLedgerHeard({ k: 'sp', ids: op.ids }); break;
      case 'drop': w.bandDrop(); break;
      case 'reset': w.reset(); break;
      case 'rframe': w.raidFrame(op.dt); break;
      case 'rhear': w.seaRaidHear(op.from, op.raw, op.hold, op.aged); break;
      case 'rword': ret = w.seaRaidWord(frame, op.full); break;
    }
    ops.push(op);
    out.push({ ret, frame, ...snap() });
  }
  return [[ops, Q], [out, C]];
}

// the make's roll is not handed the band: bandMakeSeed, read just before it, notes it (`st.makeFor`)
const bandCases = rulesacCases();
const raidCases = rulesacCases();
for (let seed = 1; seed <= 18; seed++) {
  const [a, b] = run(seed, false);
  bandCases.add('band', a, b);
}
for (let seed = 1; seed <= 22; seed++) {
  const [a, b] = run(seed, true);
  raidCases.add('raid', a, b);
}
// overworldLedgerFrame's stale test, over the real lives
const staleCases = rulesacCases();
for (const id of ['b1.2.100', 'b1.2.98', 'b1.2.99', 'r1.2.50', 'r1.2.48', 'b', 'r', 'x.y.7', 'b1.2.x']) {
  for (const [bl, rl] of [[100, 50], [101, 49], [99, 51]]) {
    const stale = id[0] === 'b' ? tb.bandLifeOf(id) < bl - 1 : sr.raiderLifeOf(id) < rl - 1;
    staleCases.add('stale', [id, bl, rl], stale);
  }
}
console.log(`dfo-rulesac b_band: ${bandCases.write('b_band.json')} band runs, ${raidCases.write('c_raid.json')} raid runs, ${staleCases.write('d_stale.json')} stale cases`);
