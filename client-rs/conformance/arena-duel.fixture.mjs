// The duel and the arena's network side, as the JS answers them: the duel's state machine driven over scripted and
// seeded scenarios, its ring geometry and words, the duelling record, both receipts as the client reads them, the arena
// law's rooms, season, queue, ladder, referee caps and both word validators, the hour's exhibition, the claims carrier's
// verdicts, the hall and bout mirror, and the challenge strip's line. crates/dfo-arena/tests/duel*.rs replays each file.
//
// Every number is canonical: a safe integer (not -0) as a JSON number, anything else as "f:<IEEE hex>", NaN and the
// infinities inside records as null (serde writes them so).
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import * as S from '../../src/net/duel/duelSession.js';
import * as R from '../../src/net/duel/duelRecord.js';
import * as DR from '../../src/net/duel/duelReceipt.js';
import * as L from '../../src/net/arena/arenaLaw.js';
import * as X from '../../src/net/arena/arenaExhibition.js';
import * as AR from '../../src/net/arena/arenaReceipt.js';
import * as C from '../../src/net/arena/arenaClaims.js';
import * as K from '../../src/net/arena/arenaLink.js';
import { arenaBoutSeed } from '../../src/net/arena/arenaBrain.js';
import { duelPromptSub } from '../../src/ui/duelPrompt.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'arena-duel');
mkdirSync(out, { recursive: true });

const buf = new DataView(new ArrayBuffer(8));
const hex = (x) => {
  buf.setFloat64(0, x);
  return buf.getUint32(0).toString(16).padStart(8, '0') + buf.getUint32(4).toString(16).padStart(8, '0');
};
/** A number as the fixture writes it, bit for bit. */
const fx = (x) => (Number.isSafeInteger(x) && !Object.is(x, -0) ? x : `f:${hex(x)}`);
/** A record, canonical: numbers by fx (NaN and the infinities null), undefined fields dropped. */
function enc(v) {
  if (typeof v === 'number') return Number.isFinite(v) ? fx(v) : null;
  if (Array.isArray(v)) return v.map((x) => (x === undefined ? null : enc(x)));
  if (v && typeof v === 'object') {
    if (ArrayBuffer.isView(v)) return [...v].map(enc);
    const o = {};
    for (const [k, x] of Object.entries(v)) if (x !== undefined && typeof x !== 'function') o[k] = enc(x);
    return o;
  }
  return v === undefined ? null : v;
}
const write = (name, data) => writeFileSync(join(out, `${name}.json`), JSON.stringify(data));

/** mulberry32, the fixture's own die (systems/wind/wind.js seededRng's law). */
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const pick = (r, list) => list[Math.floor(r() * list.length)];

// ── duelSession: geometry, words, the id's radix ─────────────────────────────────────────────
{
  const r = rng(11);
  const pts = [
    [0, 0, 0],
    [3, -2, 4],
    [1e9, 5, -1e9],
    [NaN, 0, 0],
    [0, Infinity, 0],
    [1, 2],
    [-0, 0, -0],
    [0.1, 0.2, 0.3],
  ];
  for (let i = 0; i < 40; i++) pts.push([(r() - 0.5) * 2000, (r() - 0.5) * 50, (r() - 0.5) * 2000]);
  const geo = [];
  for (let i = 0; i < pts.length; i++)
    for (let j = 0; j < pts.length; j += 5) {
      const a = pts[i],
        b = pts[j];
      const radius = pick(r, [undefined, 12, 0, 5.5, -1]);
      const bodyR = pick(r, [undefined, 0, 0.4, 20]);
      const cl = S.clampToRing(a, b, radius, bodyR);
      geo.push({
        a: a.map(fx),
        b: b.map(fx),
        radius: radius === undefined ? null : fx(radius),
        bodyR: bodyR === undefined ? null : fx(bodyR),
        gd: fx(S.groundDistance(a, b)),
        wm: fx(S.worldGroundMetres(a, b)),
        rc: S.ringCentre(a, b)?.map(fx) ?? null,
        cl: cl ? cl.map(fx) : null,
      });
    }
  const whys = [...'declined busy timeout range outdoors left dead draw fell yield cancelled'.split(' '), 'zzz', ''];
  const words = [];
  for (const w of whys)
    for (const n of [undefined, 'Ana', 'You'])
      words.push({ why: w, name: n ?? null, lost: S.duelLostText(w, n), won: S.duelWonText(w, n), text: S.duelWhyText(w, n) });
  const rings = [
    null,
    5,
    [],
    { s: 'abcdef', c: [1, 2, 3], p: 'peer1' },
    { s: 'abcde', c: [1, 2, 3], p: 'peer1' },
    { s: 'abcdef1234', c: [0, 1e5, 0], p: 'peer_x-1' },
    { s: 'abcdef1234', c: [0, 100001, 0], p: 'peer_x-1' },
    { s: 'abcdef1234', c: [-1, 0, 0], p: 'peer1' },
    { s: 'abcdef1234', c: [1024 * 32768, 0, 1024 * 32768], p: 'peer1' },
    { s: 'abcdef1234', c: [1024 * 32768 + 1, 0, 0], p: 'peer1' },
    { s: 'abcdef1234', c: [1.5, -2.25, 3], p: 'peer1', extra: 1 },
    { s: 'abcdef1234', c: [1, 2, 3, 4], p: 'peer1' },
    { s: 'abcdef1234', c: [1, '2', 3], p: 'peer1' },
    { s: 'abcdef1234', c: [1, 2, 3], p: 'pe' },
    { s: 'abcdef12345678901', c: [1, 2, 3], p: 'peer1' },
    { s: 'abc-ef1234', c: [1, 2, 3], p: 'peer1' },
    { c: [1, 2, 3], p: 'peer1' },
  ].map((x) => ({ in: x, out: enc(S.validRingRecord(x)) }));
  const radix = [];
  for (let i = 0; i < 700; i++) {
    const x = r();
    radix.push([fx(x), x.toString(36)]);
  }
  for (const x of [0, 0.5, 0.25, 1 / 3, 2 / 3, 0.999999999999, 1 - 2 ** -53, 2 ** -1074, 1e-300, 0.1, 0.7])
    radix.push([fx(x), x.toString(36)]);
  write('session-pure', { geo, words, rings, radix });
}

// ── duelSession: the state machine, scripted ─────────────────────────────────────────────────
const SELF = 'peerMM';
const PEERS = ['peerAA', 'peerBB', 'peerZZ'];
function runScenario(seed, ops) {
  const W = {
    t: 1000,
    can: null,
    sendOk: true,
    near: {},
    reaches: {},
    myPos: null,
    peerPos: {},
    ring: {},
    names: { peerAA: 'Ana', peerZZ: 'Zed' },
  };
  let log = [];
  let lastS = null;
  const R0 = rng(seed);
  const mgr = S.createDuelManager({
    send: (d) => {
      const ok = W.sendOk;
      log.push(['send', enc(d), ok]);
      if (ok && typeof d.s === 'string') lastS = d.s;
      return ok;
    },
    now: () => W.t,
    say: (t) => log.push(['say', t]),
    peerName: (id) => W.names[id] ?? null,
    selfId: () => SELF,
    near: (p) => W.near[p] ?? true,
    can: () => W.can,
    ringFor: (p) => (p in W.ring ? W.ring[p] : [4000, 2, 8000]),
    reaches: (p) => W.reaches[p] ?? true,
    myPos: () => W.myPos,
    peerPos: (p) => W.peerPos[p] ?? null,
    onPrompt: (p) => log.push(['prompt', p]),
    onStart: (d) => log.push(['start', d.s]),
    onHp: (g) => log.push(['hp', g.s]),
    onBout: (d) => log.push(['bout', d.s]),
    onEnd: (d, e) => log.push(['end', enc(e)]),
    onReceipt: (rc) => log.push(['rc', rc]),
    onHeal: (d) => log.push(['heal', d.s]),
    rand: R0,
  });
  mgr.onChange = () => log.push(['change']);
  const sv = (s) => (s === '@last' ? (lastS ?? 'nolast0000') : s);
  const steps = [];
  for (const op of ops) {
    log = [];
    let ret = null;
    switch (op.op) {
      case 'set':
        for (const [k, v] of Object.entries(op.w)) {
          if (k === 'near' || k === 'reaches' || k === 'peerPos' || k === 'ring') Object.assign(W[k], v);
          else W[k] = v;
        }
        break;
      case 'request':
        ret = mgr.request(op.peer);
        break;
      case 'accept':
        ret = mgr.accept(op.peer);
        break;
      case 'decline':
        ret = mgr.decline(op.peer);
        break;
      case 'yield':
        ret = mgr.yieldDuel();
        break;
      case 'blow':
        ret = mgr.blow(op.kind, op.body);
        break;
      case 'frame':
        mgr.onFrame(op.from, { ...op.d, s: sv(op.d.s) }, op.sub ?? null);
        break;
      case 'ref':
        mgr.onRef({ ...op.g, s: sv(op.g.s) });
        break;
      case 'tick':
        mgr.tick();
        break;
      case 'gone':
        mgr.peerGone(op.peer);
        break;
      case 'reset':
        mgr.reset();
        break;
    }
    const d = mgr.duel;
    steps.push({
      ret: enc(ret),
      log,
      duel: d
        ? enc({
            peer: d.peer,
            s: d.s,
            c: d.c,
            sub: d.sub,
            startedAt: d.startedAt,
            n: d.n,
            phase: d.phase,
            overAt: d.overAt,
            end: d.end,
            goneSince: d.goneSince,
            outSince: d.outSince,
            fightSaid: d.fightSaid,
            h: d.h,
          })
        : null,
      live: !!mgr.live,
      fighting: mgr.fighting,
      opponent: mgr.opponent,
      states: PEERS.map((p) => mgr.stateFor(p)),
      asks: enc(mgr.asks()),
    });
  }
  return { seed, ops: ops.map((o) => enc(o)), steps };
}

const scenarios = [];
const C0 = [4000, 2, 8000];
const vit = (a, b) => [
  ['peerAA', a, 340],
  [SELF, b, 320],
];
// I challenge Ana; she says yes; the bout runs; the referee ends it with my win
scenarios.push(
  runScenario(1, [
    { op: 'request', peer: 'peerAA' },
    { op: 'request', peer: 'peerBB' },
    { op: 'frame', from: 'peerAA', d: { k: 'yes', s: '@last' }, sub: 'acctA' },
    { op: 'blow', kind: 'strike', body: { by: 'melee', d: 5 } },
    { op: 'ref', g: { k: 'bout', s: '@last', op: 'peerAA', ms: 3000, h: vit(340, 320) } },
    { op: 'set', w: { t: 4100, myPos: [4100, 2, 8000] } },
    { op: 'tick' },
    { op: 'blow', kind: 'strike', body: { by: 'melee', p: [1, 2, 3], d: 9, k: 'x', n: 77 } },
    { op: 'blow', kind: 'spell', body: { p: [1, 2, 3], d: 20, el: 2 } },
    { op: 'blow', kind: 'cast', body: {} },
    { op: 'ref', g: { k: 'hp', s: '@last', by: SELF, to: 'peerAA', d: 9, r: 0, h: vit(331, 320) } },
    { op: 'ref', g: { k: 'end', s: '@last', w: SELF, why: 'fell', rc: 'd1.abc.def' } },
    { op: 'set', w: { t: 5000 } },
    { op: 'tick' },
    { op: 'set', w: { t: 6200 } },
    { op: 'tick' },
  ]),
);
// Ana challenges me; I accept; her start arrives; I yield
scenarios.push(
  runScenario(2, [
    { op: 'frame', from: 'peerAA', d: { k: 'ask', s: 'askA00001' }, sub: 'acctA' },
    { op: 'frame', from: 'peerBB', d: { k: 'ask', s: 'askB00001' } },
    { op: 'accept', peer: 'peerAA' },
    { op: 'frame', from: 'peerAA', d: { k: 'start', s: 'askA00001', c: [10, 20, 30] } },
    { op: 'frame', from: 'peerAA', d: { k: 'start', s: 'askA00001', c: [10, 20, 30] } },
    { op: 'yield' },
    { op: 'set', w: { t: 3500 } },
    { op: 'tick' },
  ]),
);
// lapses: my ask, an ask at me, a yes never started; a decline and the re-ask's quiet
scenarios.push(
  runScenario(3, [
    { op: 'request', peer: 'peerZZ' },
    { op: 'frame', from: 'peerBB', d: { k: 'ask', s: 'askB00001' } },
    { op: 'set', w: { t: 32000 } },
    { op: 'tick' },
    { op: 'frame', from: 'peerBB', d: { k: 'ask', s: 'askB00002' } },
    { op: 'frame', from: 'peerAA', d: { k: 'ask', s: 'askA00001' } },
    { op: 'decline', peer: 'peerAA' },
    { op: 'frame', from: 'peerAA', d: { k: 'ask', s: 'askA00002' } },
    { op: 'frame', from: 'peerAA', d: { k: 'ask', s: 'askA00003' } },
    { op: 'accept', peer: 'peerBB' },
    { op: 'set', w: { t: 41000 } },
    { op: 'tick' },
  ]),
);
// crossed asks: the smaller id keeps its own
scenarios.push(
  runScenario(4, [
    { op: 'request', peer: 'peerAA' },
    { op: 'frame', from: 'peerAA', d: { k: 'ask', s: 'askA00001' } },
    { op: 'request', peer: 'peerZZ' },
    { op: 'reset' },
    { op: 'request', peer: 'peerZZ' },
    { op: 'frame', from: 'peerZZ', d: { k: 'ask', s: 'askZ00001' } },
  ]),
);
// a held start, the socket refusing; the out-of-ring and gone ends; the late draw
scenarios.push(
  runScenario(5, [
    { op: 'request', peer: 'peerAA' },
    { op: 'set', w: { sendOk: false } },
    { op: 'frame', from: 'peerAA', d: { k: 'yes', s: '@last' } },
    { op: 'set', w: { t: 2000 } },
    { op: 'tick' },
    { op: 'set', w: { sendOk: true, t: 2500 } },
    { op: 'tick' },
    { op: 'set', w: { t: 6000, peerPos: { peerAA: [4000 + 40 * 17, 0, 8000] } } },
    { op: 'tick' },
    { op: 'set', w: { t: 19000 } },
    { op: 'tick' },
    { op: 'set', w: { peerPos: { peerAA: null }, reaches: { peerAA: false } } },
    { op: 'tick' },
    { op: 'set', w: { t: 40000 } },
    { op: 'tick' },
    { op: 'set', w: { t: 42500 } },
    { op: 'tick' },
  ]),
);
// I go indoors mid-duel; and a carried-off body; and the referee's no
scenarios.push(
  runScenario(6, [
    { op: 'request', peer: 'peerAA' },
    { op: 'frame', from: 'peerAA', d: { k: 'yes', s: '@last' } },
    { op: 'set', w: { t: 1500, can: 'outdoors' } },
    { op: 'tick' },
    { op: 'set', w: { t: 4000, can: null } },
    { op: 'tick' },
    { op: 'request', peer: 'peerBB' },
    { op: 'frame', from: 'peerBB', d: { k: 'yes', s: '@last' } },
    { op: 'set', w: { t: 8000, myPos: [4000 + 40 * 20, 0, 8000] } },
    { op: 'tick' },
    { op: 'set', w: { t: 11000, myPos: null } },
    { op: 'tick' },
    { op: 'request', peer: 'peerZZ' },
    { op: 'frame', from: 'peerZZ', d: { k: 'yes', s: '@last' } },
    { op: 'ref', g: { k: 'no', s: '@last', why: 'range' } },
    { op: 'set', w: { t: 30000 } },
    { op: 'tick' },
    { op: 'ref', g: { k: 'end', s: 'nothing00', w: '', why: 'draw', rc: 'd1.x.y' } },
  ]),
);

// seeded fuzz
const WHYS = ['declined', 'cancelled', 'busy', 'timeout', 'range', 'outdoors', 'left', 'dead', 'draw', 'fell', 'yield'];
for (let seed = 100; seed < 150; seed++) {
  const r = rng(seed * 7919);
  const ops = [];
  let t = 1000;
  const sid = () => (r() < 0.8 ? '@last' : pick(r, ['junkS00001', 'askA00001', 'askB00001']));
  const pt = () => [4000 + (r() - 0.5) * 2000, (r() - 0.5) * 10, 8000 + (r() - 0.5) * 2000];
  for (let i = 0; i < 50; i++) {
    const x = r();
    const peer = pick(r, PEERS);
    if (x < 0.14) {
      t += Math.floor(r() * 9000);
      const w = { t };
      const calm = seed % 2 === 0;
      if (calm) {
        if (r() < 0.2) w.myPos = pt();
        ops.push({ op: 'set', w });
        continue;
      }
      if (r() < 0.2) w.can = pick(r, [null, null, 'outdoors', 'dead', 'busy']);
      if (r() < 0.15) w.sendOk = r() < 0.75;
      if (r() < 0.2) w.near = { [peer]: r() < 0.8 };
      if (r() < 0.15) w.reaches = { [peer]: r() < 0.8 };
      if (r() < 0.2) w.myPos = r() < 0.3 ? null : pt();
      if (r() < 0.2) w.peerPos = { [peer]: r() < 0.3 ? null : pt() };
      if (r() < 0.1) w.ring = { [peer]: r() < 0.3 ? null : pt() };
      ops.push({ op: 'set', w });
    } else if (x < 0.3) ops.push({ op: 'tick' });
    else if (x < 0.4) ops.push({ op: 'request', peer });
    else if (x < 0.46) ops.push({ op: 'accept', peer });
    else if (x < 0.5) ops.push({ op: 'decline', peer });
    else if (x < 0.53) ops.push({ op: 'yield' });
    else if (x < 0.58) ops.push({ op: 'blow', kind: pick(r, ['strike', 'spell', 'end']), body: { d: Math.floor(r() * 30) } });
    else if (x < 0.82) {
      const k = pick(r, ['ask', 'ask', 'yes', 'yes', 'yes', 'no', 'start', 'start', 'start', 'cancel', 'end', 'strike']);
      const d = { k, s: sid() };
      if (k === 'start') d.c = pt();
      if ((k === 'cancel' && r() < 0.7) || k === 'end') d.why = pick(r, WHYS);
      const op = { op: 'frame', from: peer, d };
      if (r() < 0.5) op.sub = pick(r, ['acctA', 'acctB', '']);
      ops.push(op);
    } else if (x < 0.94) {
      const k = pick(r, ['no', 'bout', 'hp', 'hp', 'end', 'end', 'zz']);
      const g = { k, s: sid() };
      if (k === 'bout' || k === 'hp') g.h = vit(Math.floor(r() * 340), Math.floor(r() * 320));
      if (k === 'end') {
        g.w = pick(r, ['', SELF, peer]);
        if (r() < 0.5) g.rc = 'd1.body.sig';
      }
      if (k === 'end' || k === 'no') g.why = pick(r, WHYS);
      ops.push({ op: 'ref', g });
    } else if (x < 0.97) ops.push({ op: 'gone', peer });
    else ops.push({ op: 'reset' });
  }
  scenarios.push(runScenario(seed, ops));
}
write('session-scenarios', scenarios);

// ── duelRecord ───────────────────────────────────────────────────────────────────────────────
{
  const nums = [0, 1, 2, 3, 7, 8, -1, 0.5, 2.9, 1e300, NaN, Infinity, 2 ** 53, 2 ** 53 - 1, 1e21 / 3];
  const kd = [];
  for (const w of nums) for (const l of nums) kd.push([fx(w), fx(l), fx(R.duelKd(w, l))]);
  const recs = [null, 5, 'x', [], {}, { wins: 3, losses: 1 }, { wins: 1, losses: 8 }, { wins: 0, losses: 0 }, { wins: 5 },
    { wins: 2.5, losses: 1 }, { wins: -2, losses: 3 }, { wins: 1, losses: 3 }, { wins: 2, losses: 3 }, { wins: 1, losses: 6 },
    { wins: 5, losses: 8 }, { wins: 9007199254740991, losses: 1 }, { wins: 9007199254740991, losses: 3 }, { wins: 1, losses: 9007199254740991 },
    { wins: 7, losses: 16 }, { wins: 3, losses: 400 }, { wins: 1, losses: 200 }];
  const text = recs.map((x) => [x, R.duelRecordText(x)]);
  const unc = ['draw', 'guest', 'gap', 'pair', 'winner', 'zz', null].map((w) => [w, R.duelUncountedText(w)]);
  const answers = [
    null,
    { ok: false },
    { ok: true },
    { ok: true, data: { wins: 3, losses: 1 } },
    { ok: true, data: { wins: 3 } },
    { ok: true, data: { wins: 3.5, losses: 1 } },
    { ok: true, data: { wins: 3, losses: 1, gates: { closed: 4 }, raids: { defended: -2 }, serpents: { slain: 1.5 }, dragons: { slain: 0 }, sds: { broken: 9 } } },
    { ok: true, data: { wins: 0, losses: 0, gates: { closed: 'x' }, raids: 5 } },
    { ok: 1, data: { wins: 1, losses: 2 } },
  ];
  const parsed = [];
  for (const a of answers) {
    let got;
    const recs2 = R.createDuelRecords({ read: async () => a, onRecord: (_id, rec) => (got = rec) });
    recs2.get('acct1');
    await new Promise((res) => setTimeout(res, 0));
    parsed.push([a, got ?? null]);
  }
  write('record', { kd, text, unc, parsed });
}

// ── the receipts the client reads ────────────────────────────────────────────────────────────
const b64 = (s) => Buffer.from(s, 'utf8').toString('base64url');
function receiptCases(V, bodies) {
  const list = [];
  for (const body of bodies) {
    const j = typeof body === 'string' ? body : JSON.stringify(body);
    list.push(`${V}.${b64(j)}.`, `${V}.${b64(j)}.c2lnbmF0dXJl`, `x${V}.${b64(j)}.`, `${V}.${b64(j)}`, `${V}.${b64(j)}..`);
  }
  list.push('', '...', `${V}..`, `${V}.!!!.`, `${V}.a.`, `${V}.ab.`, `${V}.abcde.`, `${V}.${'A'.repeat(700)}.`);
  list.push(`${V}.${Buffer.from([0xef, 0xbb, 0xbf, ...Buffer.from(JSON.stringify(bodies[0]))]).toString('base64url')}.`);
  list.push(`${V}.${Buffer.from([0x7b, 0xff, 0x7d]).toString('base64url')}.`);
  return list;
}
{
  const ok = { f: ['acctAAAA', 'acctBBBB'], w: 0, n: '0123456789ab', i: 1000, e: 2000 };
  const bodies = [
    ok,
    { ...ok, w: 1, extra: 'yes' },
    { ...ok, w: 2 },
    { ...ok, f: ['acctAAAA', 'acctAAAA'] },
    { ...ok, f: ['acctAAAA'] },
    { ...ok, f: ['acc', 'acctBBBB'] },
    { ...ok, n: '0123456789AB' },
    { ...ok, n: '0123456789a' },
    { ...ok, e: 1000 },
    { ...ok, e: 1000 + 86400 },
    { ...ok, e: 1001 + 86400 },
    { ...ok, i: 1.5 },
    { ...ok, s: 'x' },
    { ...ok, z: null },
    { ...ok, q: 1 },
    [1, 2],
    'null',
    '{"f":["acctAAAA","acctBBBB"],"w":0.0,"n":"0123456789ab","i":1000,"e":2000.0}',
    '{"f":["acctAAAA","acctBBBB"],"w":0,"w":1,"n":"0123456789ab","i":1000,"e":2000}',
    '  {"f":["acctAAAA","acctBBBB"],"w":1,"n":"0123456789ab","i":1e3,"e":2e3}  ',
    '{bad json',
  ];
  const duel = receiptCases('d1', bodies).map((r) => [r, enc(DR.readDuelReceipt(r))]);
  const lad = { a: 'l', j: '0123456789abcdef', s: 'acctAAAA', q: 3, u: 2, r: 1, h: 'fall', i: 1000, e: 2000 };
  const pvp = { a: 'p', j: 'fedcba9876543210', f: ['acctAAAA', 'acctBBBB'], r: 2, h: 'judges', i: 1000, e: 2000 };
  const abodies = [
    lad,
    pvp,
    { ...lad, z: 'aaaaaaaaaaaaaaaa' },
    { ...lad, z: 'short' },
    { ...lad, f: ['x'] },
    { ...lad, q: 10 },
    { ...lad, u: 4 },
    { ...lad, r: 2 },
    { ...lad, h: 'zz' },
    { ...lad, s: 'ab' },
    { ...pvp, r: 3 },
    { ...pvp, s: 'acctAAAA' },
    { ...pvp, f: ['acctAAAA', 'acctAAAA'] },
    { ...pvp, a: 'x' },
    { ...pvp, j: 'FEDCBA9876543210' },
    { ...pvp, e: 1000 + 7 * 86400 },
    { ...pvp, e: 1001 + 7 * 86400 },
    { ...pvp, w: 1 },
    { ...lad, extra: [1] },
    'true',
  ];
  const arena = receiptCases('a1', abodies).map((r) => [r, enc(AR.readArenaReceipt(r))]);
  write('receipts', { duel, arena });
}

// ── the arena law ────────────────────────────────────────────────────────────────────────────
{
  const keys = ['arena:hall', 'arena:b0123456789abcdef', 'arena:b0123456789ABCDEF', 'arena:b0123', 'arena:x0', 'arena:x00',
    'arena:x123456789', 'arena:x1234567890', 'arena:pABCDEF', 'arena:pABCDE1', 'arena:pABCDEFG', 'arena:x12', 'hall', '', null];
  const rooms = keys.map((k) => ({
    k,
    hall: L.isArenaHall(k),
    bout: L.isArenaBoutRoom(k),
    ex: L.isArenaExhibitionRoom(k),
    exHour: L.arenaExhibitionHourOf(k),
    priv: L.isArenaPrivateRoom(k),
    code: L.arenaPrivateCodeOf(k),
    floor: L.isArenaFloorRoom(k),
    any: L.isArenaRoom(k),
    id: L.arenaBoutIdOf(k),
  }));
  const floorOf = ['0123456789abcdef', 'x12', 'x012', 'pABCDEF', 'pABCDE', 'b0123456789abcdef', '', null].map((o) => [o, L.arenaFloorRoomOf(o)]);
  const exRoom = [0, 5, 5.9, -3, NaN, 1e15, 1e20, 123456789].map((h) => [fx(h), L.arenaExhibitionRoom(h)]);
  const typed = ['abc-def', ' ab cd ef ', 'ß', 'a b c﻿d\u0085e', 'abcdefghijklmnopq', '', 'x-y-z-1-2-3-4-5-6'].map((s) => [s, L.privateCodeTyped(s)]);
  const codes = [];
  for (let seed = 1; seed < 30; seed++) {
    const r = rng(seed);
    const calls = [];
    const code = L.arenaPrivateCode((n) => {
      const b = Array.from({ length: n }, () => Math.floor(r() * (seed % 3 === 0 ? 256 : 260)) % 256);
      calls.push(b);
      return b;
    });
    codes.push({ calls, code });
  }
  const r = rng(77);
  const season = [];
  const times = [0, -5, NaN, L.ARENA_SEASON_EPOCH_S, L.ARENA_SEASON_EPOCH_S - 1, L.ARENA_SEASON_EPOCH_S + L.ARENA_SEASON_S, 1.5e9, 2e9, 1e12, 1790553600.7];
  for (let i = 0; i < 40; i++) times.push(L.ARENA_SEASON_EPOCH_S + Math.floor((r() - 0.3) * 3e8));
  for (const t of times)
    season.push([fx(t), fx(L.arenaSeasonOf(t)), fx(L.arenaWeekOf(t)), fx(L.arenaSeasonDay(t))]);
  const ends = [1, 2, 0, -4, 2.7, 10].map((s) => [fx(s), fx(L.arenaSeasonEndsS(s))]);
  const bands = [0, -5, 9999, 10000, 25000, 1e9, NaN].map((w) => [fx(w), fx(L.matchBand(w))]);
  const queues = [];
  for (let k = 0; k < 60; k++) {
    const n = Math.floor(r() * 9);
    const q = [];
    for (let i = 0; i < n; i++)
      q.push({ sub: `s${Math.floor(r() * 7)}${i}`, rating: 800 + Math.floor(r() * 600), at: Math.floor(r() * 50000), ...(r() < 0.3 ? { casual: true } : {}) });
    const now = 50000 + Math.floor(r() * 40000);
    const apartSet = new Set(r() < 0.5 ? [`${q[0]?.sub}|${q[1]?.sub}`] : []);
    const apart = (a, b) => apartSet.has(`${a}|${b}`) || apartSet.has(`${b}|${a}`);
    queues.push({ q, now, apart: [...apartSet], pairs: L.pairQueue(q, now, apart).map(([a, b]) => [a.sub, b.sub]) });
  }
  const banners = ['red', 'blue', 'green', '', null, 5].map((b) => [b, L.bannerClaim(b)]);
  const foes = [];
  for (const m of [2, 4, 5, 20, 24, 28, 29, 36, 128, 145, 999])
    for (const lv of [null, 1, 7, 13, 0, -3])
      for (const elite of [false, true]) foes.push({ m, lv, elite, out: enc(L.arenaFoeStats(m, lv, { elite })) });
  const bouts = [];
  for (let t = -1; t <= 10; t++) for (let b = -1; b <= 4; b++) bouts.push({ t, b, out: enc(L.arenaLadderBout(t, b)) });
  const ladders = [];
  for (let k = 0; k < 40; k++) {
    const won = [];
    const upto = Math.floor(r() * 42);
    for (let i = 0; i < upto; i++) if (r() < 0.95) won.push({ tier: Math.floor(i / 4), bout: i % 4 });
    if (r() < 0.2) won.push({ tier: 9, bout: 3 });
    const rec = r() < 0.5 ? { wins: 3, losses: -1, yields: 2.5, falls: 4, streak: 1e300, best: 2 } : r() < 0.5 ? {} : undefined;
    ladders.push({ won: won.map((w) => [w.tier, w.bout]), rec: rec ?? null, out: enc(L.arenaLadderOf(won, rec)) });
  }
  const full = [];
  for (let i = 0; i < 40; i++) full.push({ tier: Math.floor(i / 4), bout: i % 4 });
  ladders.push({ won: full.map((w) => [w.tier, w.bout]), rec: null, out: enc(L.arenaLadderOf(full)) });
  ladders.push({ won: [[0.5, 0], [0, 0]], rec: null, out: enc(L.arenaLadderOf([{ tier: 0.5, bout: 0 }, { tier: 0, bout: 0 }])) });
  const vitality = [];
  for (const cl of [null, 0, 1, 7, 30, 1000, 1001, 2.5, -1])
    for (const lv of [null, 1, 6, 60, 61, 0.5, NaN])
      for (const tier of [0, 4, 5, 9, 10, -1]) vitality.push([cl, fx(lv), tier, L.ladderVitality(cl, lv, tier)]);
  const vat = [1, 2, 0, -5, 70, 66.6, NaN].map((l) => [fx(l), L.ladderVitalityAt(l)]);
  const caps = [];
  const was = [null, [8, 0], [8, 1], [33, 0], [8, 2], [8.5, 0], [-1, 0], [0, 1], [8]];
  for (const rr of [0, 1, 2, 5])
    for (const w of [-1, 113, 120, 130, 131, 50])
      for (const m of [0, 3, 9, 10, -1, 2.5]) for (const wa of was) caps.push({ r: rr, w, m, wa, cap: L.arenaBlowCap({ r: rr, w, m, wa }) });
  caps.push({ r: 0, w: null, m: null, wa: null, cap: L.arenaBlowCap({ r: 0 }) });
  write('arena-law', { rooms, floorOf, exRoom, typed, codes, season, ends, bands, queues, banners, foes, bouts, ladders, vitality, vat, caps });
}

// ── the arena's words, both ways ─────────────────────────────────────────────────────────────
{
  const r = rng(4242);
  let bad = false;
  /** A clean word draws from `good` alone; a bad one (a third of them) from both. */
  const pk = (good, worse = []) => pick(r, bad ? [...good, ...worse] : good);
  const fid = () => pk(['p0', 'p1', 'a0', 'a3'], ['a4', 'x']);
  const nm = () => pk(['Ana', 'B', 'x'.repeat(40), 'Zed the Bold'], ['', 'x'.repeat(41), 'a\u0001b']);
  const n0 = (lo, hi) => pk([lo, hi, Math.floor((lo + hi) / 2)], [lo - 1, hi + 1, 1.5, '3', null]);
  const ins = [
    { k: 'q' }, { k: 'q', lv: 5, b: 'red', u: 1 }, { k: 'q', lv: 0, b: 'pink', u: 2 }, { k: 'q', lv: 999.5 },
    { k: 'x' }, { k: 'ls', junk: 1 }, { k: 'yd' }, { k: 'out' }, { k: 'zz' }, null, 5, [],
    { k: 'y', o: '0123456789abcdef' }, { k: 'n', o: '0123456789abcdeF' }, { k: 'y' },
    { k: 'in', r: 'f' }, { k: 'in', r: 's', tier: 9, bout: 3, lv: 999, mh: 99999, b: 'blue', z: 'aaaaaaaaaaaaaaaa' },
    { k: 'in', r: 'f', tier: 10, bout: 0 }, { k: 'in', r: 'f', tier: 0 }, { k: 'in', r: 'f', lv: 0 }, { k: 'in', r: 'f', mh: 100000 },
    { k: 'in', r: 'f', z: 'AAAAAAAAAAAAAAAA' }, { k: 'in', r: 'f', b: 'nope', tier: null, bout: 1 }, { k: 'in', r: 'g' },
    { k: 'hit', i: 'p0', d: 12.5, r: 0 }, { k: 'hit', i: 'a3', d: 0, r: 2, w: -1, m: 15, q: 2147483647 },
    { k: 'hit', i: 'a4', d: 1, r: 0 }, { k: 'hit', i: 'p1', d: -1, r: 0 }, { k: 'hit', i: 'p1', d: 10001, r: 0 },
    { k: 'hit', i: 'p1', d: 1, r: 3 }, { k: 'hit', i: 'p1', d: 1, r: 1, w: 10000 }, { k: 'hit', i: 'p1', d: 1, r: 1, m: 16 },
    { k: 'hit', i: 'p1', d: 1, r: 1, q: -1 }, { k: 'hit', i: 'p1', d: '1', r: 1 },
    { k: 'ch', c: 1 }, { k: 'ch', c: -1 }, { k: 'ch', c: 0 },
    { k: 'ps', a: 'open', bn: 'red' }, { k: 'ps', a: 'join', bn: 'x' }, { k: 'ps', a: 'pick' }, { k: 'ps', a: 'pick', r: 'm1', b: '' },
    { k: 'ps', a: 'pick', r: 'm0' }, { k: 'ps', a: 'pick', b: 'm999' }, { k: 'ps', a: 'pick', b: 'm1000' }, { k: 'ps', a: 'kick', m: 'm12' },
    { k: 'ps', a: 'kick', m: '' }, { k: 'ps', a: 'lock', l: 1 }, { k: 'ps', a: 'lock', l: 2 }, { k: 'ps', a: 'go', r: 'm1' },
    { k: 'ps', a: 'close' }, { k: 'ps', a: 'nope' },
  ];
  const bill = () => {
    const v = { n: nm() };
    if (r() < 0.5) v.r = n0(0, 4000);
    if (r() < 0.3) v.t = pk(['champion', null], ['Champ', '', 'x'.repeat(25)]);
    if (r() < 0.3) v.b = pk(['red', 'blue', null], ['green']);
    if (r() < 0.3) v.m = n0(0, 999);
    return bad && r() < 0.1 ? null : v;
  };
  const stF = () => [fid(), nm(), n0(0, 3), n0(0, 99999), n0(1, 99999), pk(['', 'fall', 'yield'], ['zz']), pk([0, 1], [2]),
    n0(-1, 999), n0(0, 100), pk(['', 'Sentinel'], ['x'.repeat(41)]), pk(['', 'the Bold'], [5])];
  const ev = () => {
    const e = { k: pk(['call', 'hit', 'fall', 'end', 'verdict', 'miss', 'yield'], ['zz']), at: pk([123456.5, 1e15, 0], [1e16, 'x']) };
    if (r() < 0.5) e.a = fid();
    if (r() < 0.3) e.b = fid();
    if (r() < 0.3) e.dmg = n0(0, 99999);
    if (r() < 0.2) e.n = n0(-1, 3);
    if (r() < 0.3) e.side = pk([null, 0, 3], [4, 1.5]);
    if (r() < 0.3) e.how = pk(['fall'], ['x'.repeat(13), 5]);
    return e;
  };
  const outs = [];
  for (let i = 0; i < 700; i++) {
    const k = pick(r, ['qd', 'qx', 'no', 'of', 'go', 'live', 'st', 'st', 'st', 'ev', 'hp', 'mv', 'atk', 'blow', 'rc', 'cr', 'sp', 'pss', 'pss', 'zz']);
    const m = { k };
    bad = r() < 0.35;
    switch (k) {
      case 'qd': m.n = n0(0, 256); m.band = n0(0, 4000); break;
      case 'qx': case 'no': m.m = pk(['busy', ''], ['x'.repeat(81), 5]); break;
      case 'of': case 'go':
        m.o = pk(['0123456789abcdef'], ['0123', 5]); m.vs = bill(); m.until = pk([1e12 + 0.5], [1e16, 'x']); m.side = n0(0, 1);
        if (r() < 0.5) m.u = pk([1, 0], [true]);
        break;
      case 'live': {
        const n = pk([0, 1, 2, 3], [25]);
        m.l = Array.from({ length: n }, () => {
          const ex = r() < 0.3;
          const b = { o: pk(['0123456789abcdef'], ['zz']), kind: ex ? 'ex' : pk(['pvp', 'pve'], ['xx']), sp: n0(0, 60), at: pk([5.5, 7], [1e16]) };
          if (ex) { b.h = n0(0, 999999999); b.a = pk([{ b: 'red' }, { b: 'pink' }, 'red', null]); b.b = pk([{ b: 'blue' }, undefined]); }
          else { b.a = bill(); if (r() < 0.5) b.b = pk([bill(), 0, '', null]); }
          if (r() < 0.3) b.tier = n0(0, 9);
          if (r() < 0.3) b.u = pk([1, 2]);
          return b;
        });
        if (bad && r() < 0.1) m.l = 'x';
        break;
      }
      case 'st':
        m.o = pk(['0123456789abcdef'], ['x']);
        m.kind = pk(['pvp', 'pve', 'ex'], ['zz']);
        if (m.kind === 'ex' || r() < 0.1) m.h = n0(0, 999999999);
        m.ph = pk(['wait', 'call', 'fight', 'done', 'void'], ['zz']);
        m.pa = pk([1000.25, 5], [1e16, 'x']);
        if (r() < 0.6) m.fa = pk([2000.5, null], [1e16, 'x']);
        m.lim = pk([180000, 0, 0.5], [1e10]);
        m.f = bad && r() < 0.1 ? 'x' : Array.from({ length: pk([0, 1, 2, 2, 2, 3, 4], [5]) }, stF);
        m.me = pk(['', 'p0', 'p1'], ['q9', 5]);
        if (r() < 0.8) m.sp = n0(0, 60);
        if (r() < 0.3) m.u = pk([1, 0]);
        if (r() < 0.3) { m.tier = n0(0, 9); m.bout = n0(0, 3); }
        if (r() < 0.3) m.res = pk([null, { side: 1, how: 'fall' }, { side: null, how: 'judges' }], [{ side: 4, how: 'x' }, { how: 'x' }, [], 0, { side: 0, how: 'x'.repeat(13) }]);
        break;
      case 'ev':
        m.e = bad && r() < 0.1 ? {} : Array.from({ length: pk([0, 1, 3], [65]) }, ev);
        break;
      case 'hp':
        m.h = Array.from({ length: pk([0, 1, 2], [5]) }, () => (bad && r() < 0.2 ? 'x' : [fid(), n0(0, 99999), n0(1, 99999)]));
        break;
      case 'mv':
        m.i = pk(['a0', 'a3'], ['p0', 'a4']); m.x = pk([1.5, 1e5], [100001, 'x']); m.z = -2.25; m.tx = 3; m.tz = 4.5;
        m.v = pk([0, 5, 50, 2.5], [51, -1]); m.at = pk([1e12], [1e16]);
        break;
      case 'atk':
        m.i = pk(['a0', 'a3'], ['p0']); m.at = pk([1e12], [1e16]); m.x = 1.5; m.z = pk([2], ['x']); m.tg = fid();
        if (r() < 0.5) { m.s = pk(['lunge', 'sweep', 'slam'], ['poke']); m.yw = pk([1.5, -10], [11]); m.ox = 3; m.oz = pk([4], [1e6]); }
        break;
      case 'blow':
        m.i = pk(['a0'], ['p0']); m.d = n0(0, 9999); m.to = pk(['p0', 'p1'], ['p2', 'a0']);
        break;
      case 'rc':
        m.r = pk(['a1.x.y'], ['x'.repeat(641), 5]);
        break;
      case 'cr':
        m.c = pk([1, -1], [0]); m.n = n0(1, 60);
        break;
      case 'sp':
        m.n = n0(0, 60);
        break;
      case 'pss': {
        m.c = pk(['ABCDEF', 'X23456'], ['abcdef']); m.hn = nm(); m.hm = pk(['m1', ''], ['m0']); m.h = pk([0, 1], [2]);
        m.me = pk(['m2', '']); m.r = pk(['', 'm3']); m.b = pk(['', 'm4'], ['x']);
        m.m = Array.from({ length: pk([0, 2, 3]) }, () => [pk(['m1', 'm2'], ['q']), nm(), pk([0, 1], [2]), pk([0, 1]), pk(['', 'champ'], ['Champ']), pk(['', 'red'], ['pink'])]);
        m.o = pk(['', '0123456789abcdef'], ['x']); m.ph = pk(['', 'fight'], ['zz']);
        m.f = pk([[], ['m1', 'm2']], [['m1'], ['m1', 'x']]);
        m.hist = Array.from({ length: pk([0, 1, 2]) }, () => [nm(), nm(), pk([-1, 0, 1], [2]), pk(['fall'], ['x'.repeat(13)])]);
        m.lo = pk([0, 1], [2, undefined]);
        break;
      }
    }
    outs.push(m);
  }
  const enc2 = (v) => JSON.parse(JSON.stringify(v));
  write('arena-words', {
    ins: ins.map((m) => [enc2(m) ?? null, enc(L.validArenaIn(m))]),
    outs: outs.map((m) => [enc(enc2(m)), enc(L.validArenaOut(enc2(m)))]),
    noText: L.ARENA_NO_TEXT,
  });
}

// ── the hour's exhibition ────────────────────────────────────────────────────────────────────
{
  const r = rng(9);
  const mins = [0, -10, NaN, 59, 60, 8 * 60, 8 * 60 + 19.9, 8 * 60 + 20, 21 * 60 + 5, 22 * 60, 1e9, 2 ** 31 * 60 + 600, 2 ** 32 * 60 + 500];
  for (let i = 0; i < 300; i++) mins.push(Math.floor(r() * 5e7) + (r() < 0.2 ? r() : 0));
  const ex = mins.map((m) => [fx(m), enc(X.exhibitionFor(m)), fx(X.hourIndexOf(m))]);
  const hashes = [];
  for (const n of [0, 1, -1, 2 ** 31, 2 ** 32 + 5, 1.5, -2.7, NaN, 123456789, 3e10])
    for (const s of [0, 1, 7, -1, undefined]) hashes.push([fx(n), s === undefined ? null : s, X.arenaHash(n, s)]);
  const ids = [0, 1, 17, 123456, 2 ** 32 + 3, -1, 2.5, NaN].map((h) => [fx(h), X.exhibitionBoutId(h)]);
  const seeds = ['0123456789abcdef', 'ffffffff00000000', 'x12', ' 12', '-1f', '0x1f', 'abcdefgh', '', 'g', '+ff', ' ab', '12345678ab'].map((o) => [o, arenaBoutSeed(o)]);
  write('exhibition', { ex, hashes, ids, seeds, kept: X.EXHIBITION_KEPT_HOURS });
}

// ── the claims carrier's verdicts ────────────────────────────────────────────────────────────
{
  const answers = [null, { ok: true }, { ok: true, data: { why: 'guest' } }, { ok: true, data: { recorded: true } }, { ok: false, error: 'receipt', why: 'signature' },
    { ok: false, error: 'receipt', why: 'expired' }, { ok: false, error: 'receipt' }, { ok: false, error: 'offline' }, { ok: false }, { ok: 1 }];
  const verdict = answers.map((a) => [a, C.arenaClaimVerdict(a)]);
  const claims = [null, { a: 'l', s: 'me01' }, { a: 'l', s: 'you1' }, { a: 'p', f: ['you1', 'me01'] }, { a: 'p', f: ['you1', 'x'] }, { a: 'p' }, { a: 'p', f: 'me01' }];
  const mine = [];
  for (const c of claims) for (const me of ['me01', '', null]) mine.push([c, me, C.arenaReceiptIsMine(c, me)]);
  const kept = ['a1.x.y', { r: 'a1.x.y', c: 'ch1' }, { r: 5 }, null, 7, {}].map((e) => [e, C.arenaKeptReceipt(e)]);
  const entry = [];
  for (const ch of ['ch1', '', null]) for (const n of ['Ana', '', null]) entry.push([ch, n, C.arenaKeptEntry('a1.x.y', ch, n)]);
  write('claims', { verdict, mine, kept, entry, mendable: C.ARENA_CLAIM_MENDABLE });
}

// ── the hall and the bout mirror ─────────────────────────────────────────────────────────────
{
  const r = rng(31);
  const bill = { n: 'Rival', r: 1200, b: 'blue' };
  const words = [
    { k: 'qd', n: 3, band: 200 },
    { k: 'of', o: '0123456789abcdef', vs: bill, until: 90000.5 },
    { k: 'of', o: '0123456789abcdef', vs: bill, until: 90000, u: 1 },
    { k: 'qx', m: 'declined' },
    { k: 'go', o: '0123456789abcdef', side: 1, vs: bill, u: 1 },
    { k: 'live', l: [{ o: 'fedcba9876543210', kind: 'pvp', a: bill, sp: 3, at: 5 }] },
    { k: 'hp', h: [] },
  ].map((w) => L.validArenaOut(w));
  const halls = [];
  let s = K.HALL_EMPTY;
  for (const w of [...words, null]) {
    const now = 1000 + Math.floor(r() * 9000);
    const off = pick(r, [0, 250.5, -100]);
    s = K.foldHall(s, w, now, off);
    halls.push({ w: enc(w), now, off: fx(off), s: enc(s) });
  }
  const fighter = (id, name, side, hp, max, out, ai, mob, tmp) => [id, name, side, hp, max, out, ai, mob, tmp, ai ? '' : 'Daggerfall', ''];
  const names = (i, mob) => (i % 2 === 0 ? { name: `AI${i}-${mob}`, home: 'Sentinel', ...(i === 2 ? { epithet: 'the Grim' } : {}) } : null);
  const mirrors = [];
  const sts = [
    { k: 'st', o: '0123456789abcdef', kind: 'pvp', ph: 'wait', pa: 5000.5, lim: 180000, f: [fighter('p0', 'Ana', 0, 300, 302, '', 0, -1, 50), fighter('p1', 'Bo', 1, 0, 310, '', 0, -1, 30)], me: 'p1', sp: 4 },
    { k: 'st', o: 'abcdef0123456789', kind: 'pve', ph: 'fight', pa: 7000, fa: 6500.25, lim: 0, tier: 5, bout: 3, f: [fighter('p0', 'Ana', 0, 200, 302, '', 0, -1, 50), fighter('a0', 'Wolf', 1, 20, 30, '', 1, 5, 0), fighter('a1', 'Bear', 1, 0, 30, 'fall', 1, 4, 100), fighter('a2', 'Rat', 2, 3, 3, '', 1, 2, 25)], me: 'p0', sp: 0, res: { side: 0, how: 'fall' } },
    { k: 'st', o: '00000001aaaaaaaa', kind: 'ex', h: 42, ph: 'void', pa: 1, lim: 180000, f: [fighter('a0', 'X', 0, 30, 30, '', 1, 140, 77), fighter('a1', 'Y', 1, 30, 30, 'yield', 1, 141, 12)], me: '', sp: 60 },
    { k: 'st', o: '00000001aaaaaaaa', kind: 'ex', h: 42, ph: 'heal', pa: 9, fa: 3, lim: 180000, f: [fighter('a0', 'X', 0, 10, 30, '', 1, 140, 77), fighter('a1', 'Y', 1, 5, 30, 'yield', 1, 141, 12)], me: '', sp: 60, res: { side: null, how: 'judges' } },
  ].map((x) => L.validArenaOut(x));
  let prev = null;
  for (const [i, st] of sts.entries()) {
    const now = 10000 + i * 777;
    const off = [0, 120.5, -40, 7][i];
    const usePrev = i === 3;
    const M = K.mirrorOf(st, now, { prev: usePrev ? prev : null, off, names });
    const clock = { off: i === 1 ? null : 33.25 };
    const evs = L.validArenaOut({
      k: 'ev',
      e: [
        { k: 'walk', at: now + 500.5 },
        { k: 'fight', at: now + 900 },
        { k: 'hit', at: now + 1000, a: st.f[0][0], dmg: 7 },
        { k: 'hit', at: now + 900, a: 'a3' },
        { k: 'miss', at: now + 1100, a: st.f[1][0] },
        { k: 'fall', at: now + 1200, a: st.f[1][0] },
        { k: 'yield', at: now + 1200, a: st.f[1][0] },
        { k: 'end', at: now + 1300, side: 0, how: 'fall' },
        { k: 'verdict', at: now + 1400, side: 1, how: 'x' },
        { k: 'heal', at: now + 1000 },
        { k: 'done', at: now + 2000 },
      ].slice(0, 4 + i * 2),
    }).e;
    const before = enc({ ...M, b: { ...M.b, fighters: M.b.fighters.map((f) => ({ ...f })) } });
    const heard = K.mirrorEvents(M, evs, now + 50, clock);
    const mine = K.mirrorHealth(M, [[st.f[0][0], 1, 400], ['p1', 2, 300], ['zz', 1, 1]]);
    mirrors.push({ st: enc(st), now, off: fx(off), usePrev, before, evs: enc(evs), clock0: i === 1 ? null : fx(33.25), heard: enc(heard), clock: fx(clock.off), mine, after: enc(M) });
    prev = M;
  }
  // a mirror of fewer than two sides: newBout throws
  let threw = false;
  try {
    K.mirrorOf(L.validArenaOut({ k: 'st', o: '0123456789abcdef', kind: 'pvp', ph: 'wait', pa: 1, lim: 1, f: [fighter('p0', 'A', 0, 1, 1, '', 0, -1, 0)], me: '' }), 0);
  } catch {
    threw = true;
  }
  const walks = [];
  for (let i = 0; i < 200; i++) {
    const mv = { x: (r() - 0.5) * 40, z: (r() - 0.5) * 40, tx: (r() - 0.5) * 40, tz: (r() - 0.5) * 40, v: pick(r, [0, 5, 3.3, 6]), at: 1e12 + Math.floor(r() * 1e4) };
    if (i % 17 === 0) { mv.tx = mv.x; mv.tz = mv.z; }
    const now = 1e12 + Math.floor(r() * 2e4) + r();
    const off = pick(r, [0, 500.5, -2000]);
    walks.push({ mv: enc(mv), now: fx(now), off: fx(off), at: K.walkAt(mv, now, off)?.map(fx) ?? null, done: K.walkDone(mv, now, off) });
  }
  const verdicts = [
    L.validArenaOut(sts[1] && { ...JSON.parse(JSON.stringify(sts[1])), k: 'st' }),
    { k: 'st' },
    { k: 'st', res: { side: null, how: 'x' } },
    { k: 'ev', e: [{ k: 'hit', at: 1 }, { k: 'verdict', at: 2, side: 1 }] },
    { k: 'ev', e: [{ k: 'end', at: 2 }] },
    { k: 'ev', e: [] },
    { k: 'hp', h: [] },
    null,
  ].map((w) => [enc(w), K.verdictOfWord(w), L.validArenaOut(w) != null]);
  write('link', { halls, mirrors, threw, walks, verdicts });
}

// ── the challenge strip's line ───────────────────────────────────────────────────────────────
write('prompt', {
  sub: [0, 1, 999, 1000, 1001, 29999.5, 30000, -5, NaN, Infinity, 1e12].map((ms) => [fx(ms), duelPromptSub(ms)]),
  ttl: S.DUEL_ASK_TTL_MS,
});

console.log('arena-duel fixtures written to', out);
