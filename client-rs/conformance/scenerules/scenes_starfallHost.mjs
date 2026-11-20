// The fallen star's defence (starfall/starfall_host.rs): the module's own closures, read out of its source and run
// over stand-in state - the blows kept across a reload, the credited word, the leash, the hold, the master lost, the
// word's schedule and the ledger's moves said (the Bay's covens and the provinces').
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import * as LAW from '../../../src/net/starfall/starfallLaw.js';
import { starWordOf, starWordKey, STAR_RESAY_MS } from '../../../src/systems/starfall/starfallClient.js';
import { starMasterOf } from '../../../src/systems/starfall/starCoven.js';
import { STAR_COVENS, STAR_PROVINCE_COVENS } from '../../../src/systems/starfall/starfallCovens.js';
import { STAR_AT_TEXT } from '../../../src/systems/starfall/starWords.js';
import { starfallStands } from '../../../src/scenes/starfall/starfallHost.js';
import { starClockPhase, starHeldKey, starHeldLine, STAR_HUD_M } from '../../../src/systems/starfall/starfallClient.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const src = readFileSync(fileURLToPath(new URL('../../../src/scenes/starfall/starfallHost.js', import.meta.url)), 'utf8');
/** A closure's source: `function name(` to its closing brace. */
const fnSrc = (name) => {
  const i = src.indexOf(`function ${name}(`);
  let d = 0;
  for (let j = src.indexOf('{', src.indexOf(')', i)); j < src.length; j++) {
    if (src[j] === '{') d++;
    else if (src[j] === '}' && --d === 0) return src.slice(i, j + 1);
  }
  throw new Error(name);
};
const make = (names, ctx) =>
  // eslint-disable-next-line no-new-func
  new Function('ctx', `with (ctx) { ${names.map(fnSrc).join('\n')}; return { ${names.join(', ')} }; }`)(ctx);

// THE BLOWS KEPT: a store over a stand-in storage, its counts and its pruning by night
{
  const store = { text: null, getItem: () => store.text, setItem: (_k, v) => (store.text = v) };
  const ctx = { STAR_BLOWS_STORE: 'dagger:starBlows', STAR_BLOWS_WIRE_MAX: LAW.STAR_BLOWS_WIRE_MAX, stars: new Map(), who: () => ctx.me, me: 'a', blows: null };
  const F = make(['blowStore', 'blowsOf', 'creditedSaid'], ctx);
  for (const text of [null, '{}', 'not json', '[3, 4]', '{"a|10.1": 5, "a|10.2": 1.5, "b|9.0": 7, "c|x": 2}', '"str"', 'null'])
    for (const [who, key] of [['a', '10.1'], ['a', '10.2'], ['b', '9.0'], ['c', 'x'], ['0', ''], ['a', '11.1']]) {
      store.text = text;
      c.add('blowGet', [text, who, key], F.blowStore(store).get(who, key));
    }
  // a scenario: sets prune, the credited word never lowers, a star's own copy follows the character
  store.text = '{"a|8.1": 3, "a|9.1": 4, "b|10.0": 2, "q|x.1": 1}';
  ctx.blows = F.blowStore(store);
  const ops = [];
  const snap = () => JSON.parse(store.text ?? '{}');
  const S = { key: '10.3', hbWho: null, hb: 0 };
  const op = (o, f) => { const r = f(); ops.push([o, [r === undefined ? null : r, snap()]]); };
  op(['load', store.text], () => null);
  op(['set', 'a', '10.1', 6, 10], () => ctx.blows.set('a', '10.1', 6, 10));
  op(['credited', '10.1', 10, 4, false], () => F.creditedSaid('10.1', 10, 4));
  op(['credited', '10.1', 10, 9, false], () => F.creditedSaid('10.1', 10, 9));
  op(['credited', '10.1', 10, 1.5, false], () => F.creditedSaid('10.1', 10, 1.5));
  op(['credited', '10.1', 10, -1, false], () => F.creditedSaid('10.1', 10, -1));
  op(['credited', '10.1', 10, LAW.STAR_BLOWS_WIRE_MAX + 1, false], () => F.creditedSaid('10.1', 10, LAW.STAR_BLOWS_WIRE_MAX + 1));
  ctx.stars.set('10.3', S);
  op(['credited', '10.3', 10, 2, true], () => F.creditedSaid('10.3', 10, 2));
  op(['blowsOf'], () => F.blowsOf(S));
  op(['credited', '10.3', 10, 1, true], () => F.creditedSaid('10.3', 10, 1));
  ctx.me = 'b';
  op(['who', 'b'], () => null);
  op(['blowsOf'], () => F.blowsOf(S));
  op(['credited', '10.3', 12, 5, true], () => F.creditedSaid('10.3', 12, 5));
  op(['blowsOf'], () => F.blowsOf(S));
  // an equal word moves nothing, not even the old nights
  op(['set', 'b', '7.1', 3, 7], () => ctx.blows.set('b', '7.1', 3, 7));
  op(['credited', '7.1', 30, 3, false], () => F.creditedSaid('7.1', 30, 3));
  c.add('blowScenario', [ops], null);
}

// THE LEASH, THE HOLD, THE MASTER LOST
{
  let clock = 0;
  const camp = { sprang: false, ago: 0, forgot: 0, peerSprang: () => camp.sprang, peerHeldAgo: () => camp.ago, forgetPeer: () => camp.forgot++ };
  const ctx = { STAR_ORPHAN_MS: LAW.STAR_ORPHAN_MS, STAR_RESTAND_MS: 4000, camp, now: () => clock, foes: { foes: [] }, NONE: [] };
  const F = make(['leashSlipped', 'holds', 'masterLost'], ctx);
  ctx.masterSeen = (S) => ctx.foes.foes.some((f) => f.site === S.sites.m && !f.dead);
  const S = { awayAt: NaN, lostAt: NaN, sites: { base: 'b', m: 'm' } };
  const ops = [];
  for (const [t, inside] of [[0, true], [100, false], [5000, false], [10099, false], [10100, false], [10200, true], [10300, false], [20300, false]])
    ops.push([['leash', t, inside], F.leashSlipped(S, t, inside)]);
  for (const [sp, ago] of [[false, 0], [true, 0], [true, 9999], [true, 10000], [true, NaN]]) {
    camp.sprang = sp; camp.ago = ago; camp.forgot = 0;
    ops.push([['holds', sp, ago], [F.holds(S), camp.forgot > 0]]);
  }
  for (const [t, seen] of [[0, false], [3999, false], [4000, false], [4100, true], [5000, false], [9000, false]]) {
    clock = t;
    ctx.foes.foes = seen ? [{ site: 'm' }] : [{ site: 'm', dead: true }];
    ops.push([['lost', t, seen], F.masterLost(S)]);
  }
  c.add('leashScenario', [ops], null);
}

// THE WORD'S SCHEDULE: a word at once, again on a change, once more a moment after, every STAR_WORD_MS
{
  let sent = [],
    ok = true;
  const ctx = {
    session: () => ({ starReady: () => true, sendStar: (w) => (sent.push(w), ok) }),
    starWordOf, starWordKey, playerEntity: { level: 12 }, STAR_WORD_MS: LAW.STAR_WORD_MS, STAR_RESAY_MS,
  };
  const F = make(['word'], ctx);
  for (const site of [{ n: 100, k: 3, px: 400, py: 200 }, { n: 101, k: 9, px: 4321, py: 3999 }]) {
    const S = { site, struck: false, own: false, stoodWave: 0, kn: 0, wc: 0, hb: 0, mf: false, wordAt: -Infinity, saidKey: undefined, resayAt: Infinity };
    const ops = [];
    const step = (t, change = {}, okNow = true) => {
      Object.assign(S, change);
      ok = okNow;
      sent = [];
      F.word(S, t);
      ops.push([['word', t, { struck: S.struck, own: S.own, kw: S.stoodWave, kn: S.kn, wc: S.wc, hb: S.hb, mf: S.mf }, okNow], sent]);
    };
    step(0); step(500); step(999); step(1000); step(1999); step(2000);
    step(2100, { struck: true }, false); step(2101, { struck: true }); step(2500); step(3101); step(3200);
    step(6000, { own: true, stoodWave: 2, kn: 3 }); step(6400, { hb: 77 }); step(7400); step(9400, { wc: 2, mf: true }); step(99999, { stoodWave: 9, kn: -4, hb: 1e9 });
    c.add('wordScenario', [ops, site], null);
  }
}

// THE LEDGER'S MOVES SAID: the Bay's covens and the provinces' (their leader's call)
{
  const said = [];
  const ctx = {
    starMasterOf, sayAt: (_S, id, text) => said.push([id, text]), playStarSound: () => {}, audio: null,
    STAR_AT_TEXT, STAR_LOW_LIGHT: LAW.STAR_LOW_LIGHT, STAR_LOST_DARK: LAW.STAR_LOST_DARK,
    P_WAVE: LAW.P_WAVE, P_BREATH: LAW.P_BREATH, P_MASTER: LAW.P_MASTER, P_HELD: LAW.P_HELD, P_LOST: LAW.P_LOST,
  };
  const F = make(['ledgerSaid'], ctx);
  const P = [LAW.P_WAVE, LAW.P_BREATH, LAW.P_MASTER, LAW.P_HELD, LAW.P_LOST];
  const ledgers = [];
  for (const p of P) for (const w of [1, 2, 4]) for (const lt of [80, 25, 10]) ledgers.push({ p, w, lt, why: p === LAW.P_LOST ? (w === 1 ? LAW.STAR_LOST_DARK : 2) : 0, b: (w % 3) + 1 });
  const covens = [null, STAR_COVENS[0], STAR_PROVINCE_COVENS[0], STAR_PROVINCE_COVENS[5]];
  let i = 0;
  for (const coven of covens)
    for (const heart of [false, true])
      for (const L of ledgers) {
        const was = i % 7 === 0 ? null : ledgers[(i * 5 + 3) % ledgers.length];
        i++;
        said.length = 0;
        F.ledgerSaid({ site: { k: i % 12, coven }, heartStar: heart, own: i % 2 === 0, heart: [0, 0, 0] }, L, was);
        c.add('ledgerSaid', [L, was, i % 12, coven?.id ?? null, heart], [...said]);
      }
  // the light low as the star is lost says nothing of it; low before it fell, it does
  for (const [p, lt, wlt] of [[LAW.P_LOST, 10, 80], [LAW.P_WAVE, 10, 80], [LAW.P_HELD, 25, 26], [LAW.P_BREATH, 26, 80]]) {
    said.length = 0;
    const L = { p, w: 2, lt, why: 2, b: 1 }, was = { p: LAW.P_WAVE, w: 2, lt: wlt, why: 0, b: 1 };
    F.ledgerSaid({ site: { k: 3, coven: null }, heartStar: false, own: true, heart: [0, 0, 0] }, L, was);
    c.add('ledgerSaid', [L, was, 3, null, false], [...said]);
  }
  for (const her of [false, true]) c.add('circleBroken', [her], STAR_AT_TEXT.circleBroken(her));
}
// a method of the host's returned object, as a function
const methodSrc = (name) => {
  const i = src.indexOf(`    ${name}(`);
  let d = 0;
  for (let j = src.indexOf('{', src.indexOf(')', i)); j < src.length; j++) {
    if (src[j] === '{') d++;
    else if (src[j] === '}' && --d === 0) return `function ${src.slice(i, j + 1).trim()}`;
  }
  throw new Error(name);
};
// eslint-disable-next-line no-new-func
const makeM = (name, ctx) => new Function('ctx', `with (ctx) { ${methodSrc(name)}; return ${name}; }`)(ctx);

// THE FESTIVAL STANDS, AND THE NIGHT'S PHASES
for (const t of [0, Date.UTC(2026, 9, 19, 23, 59), Date.UTC(2026, 9, 20), Date.UTC(2026, 9, 31, 12), Date.UTC(2026, 10, 7, 23, 59), Date.UTC(2026, 10, 8), Date.UTC(2026, 10, 8, 0, 16), Date.UTC(2026, 10, 8, 0, 20), Date.UTC(2026, 10, 9), NaN])
  c.add('starfallStands', [t], starfallStands(t));
{
  const t0 = Date.UTC(2026, 9, 25, 20);
  const n0 = LAW.starNightAt(t0);
  const sites = [];
  for (let n = n0 - 1; n < n0 + 2; n++) for (const k of [0, 1, 2, 5]) sites.push([n, k, 400 + k, 300 - n % 7]);
  sites.push([n0, 2, 4321, 3999]);
  for (const dt of [0, 600000, 1800000, 2700000, 3600000, 5400000, 7200000, 9000000]) {
    const t = t0 + dt;
    const out = [];
    for (const [n, k, px, py] of sites) {
      const phase = starClockPhase(n, k, t);
      if (phase === 'none' || phase === 'gone') continue;
      out.push([starHeldKey(n, k, px, py), phase]);
    }
    c.add('starPhases', [sites, t], out);
  }
}
// THE NEAREST STAR
{
  const ctx = { feet: () => ctx.f, f: null, stars: new Map(), dist2: (a, x, z) => Math.hypot(a[0] - x, a[2] - z), STAR_HUD_M };
  const nearest = makeM('nearest', ctx);
  const rows = [[true, 'fallen', [0, 0, 10]], [true, 'after', [0, 0, 5]], [false, 'fallen', [0, 0, 1]], [true, 'omen', [0, 0, 2]], [true, 'fallen', [4000, 0, -2500]], [true, 'fallen', [0, 0, 7]], [true, 'fallen', [0, 0, -5]]];
  rows.forEach(([known, phase, heart], i) => ctx.stars.set(i, { known, phase, heart, i }));
  for (const f of [null, [0, 0, 0], [0, 0, 4], [3990, 9, -2490], [0, 0, 500], [0, 0, -394.9], [0, 0, 405]]) {
    ctx.f = f;
    c.add('nearestStar', [rows, f], nearest()?.i ?? null);
  }
}
// THE STAR WORDS: receipts, holds (first said, a province's only to its own lane), ledgers (credited, the moves)
{
  const out = [];
  const sites = [{ n: 7, k: 1, px: 10, py: 20, near: 'Wayrest', lane: 0 }, { n: 7, k: 2, px: 4321, py: 3999, near: 'Mournhold', lane: 3 }, { n: 7, k: 3, px: 4321, py: 3999, near: 'Mournhold', lane: 3 }];
  let lane = 0;
  const ctx = {
    rewards: { receipt: (r) => out.push(['receipt', r]) },
    held: new Map(), ledgers: new Map(), stars: new Map(), starHeldKey,
    creditedSaid: (key, n, hm) => out.push(['credited', key, n, hm ?? null]),
    nightSites: () => sites, now: () => 0, starHeldLine, laneOfSite: (s) => s?.lane ?? 0, myLane: () => lane,
    say: (line) => out.push(['say', line]),
    ledgerSaid: (_S, w, was) => out.push(['moves', was]),
  };
  const onStar = makeM('onStar', ctx);
  ctx.stars.set('7.1@10,20', { said: new Set() });
  ctx.stars.set('7.3@4321,3999', { said: new Set() });
  const ops = [];
  const word = (w, myLane = 0) => { lane = myLane; out.length = 0; onStar(w); ops.push([['word', w, myLane], [...out]]); };
  word(null);
  word({ k: 'rc', r: 'v1.abc.' });
  word({ k: 'hds', l: [[7, 1, 10, 20, 500], [7, 9, 1, 1, 600]] });
  word({ k: 'hd', n: 7, s: 1, px: 10, py: 20, top: ['Ann', 'Bo'], c: 4, at: 900 });
  word({ k: 'hd', n: 7, s: 1, px: 10, py: 20, top: ['Ann'], c: 5, at: 950 });
  word({ k: 'hd', n: 7, s: 2, px: 4321, py: 3999, top: ['Cy'], c: 2, at: 990 });
  word({ k: 'hd', n: 7, s: 3, px: 4321, py: 3999, top: [], c: 0, at: 991 });
  word({ k: 'hd', n: 7, s: 3, px: 4321, py: 3999, top: ['Di'], c: 1, at: 992 }, 3);
  word({ k: 'st', n: 7, s: 1, px: 10, py: 20, p: 2, w: 1, lt: 90, hm: 3 });
  word({ k: 'st', n: 7, s: 1, px: 10, py: 20, p: 2, w: 2, lt: 80 });
  word({ k: 'st', n: 7, s: 2, px: 4321, py: 3999, p: 4, w: 4, lt: 20, hm: 0 });
  ops.push([['held'], [...ctx.held].map(([k, v]) => [k, v.top, v.c, v.at ?? null])]);
  c.add('starWords', [ops, sites], null);
}
console.log(`scenerules scenes_starfallHost: ${c.write('scenes_starfallHost.json')} cases`);
