// The sea-and-sky events' conformance cases: the Sky-Ketch, starfall, delves and the sea serpent, each rule run through
// the real JS with edge cases (0, negatives, NaN, missing fields, places past the Bay). Run:
// `node client-rs/conformance/events/seaevents.mjs` -> fixtures/events/seaevents.json.
import { eventCases } from './cases.mjs';

const { add, write } = eventCases();

// A deterministic draw for the cases' own inputs.
let seed = 0x5eae;
const rnd = () => {
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const pick = (list) => list[Math.floor(rnd() * list.length)];
const b64 = (o) => Buffer.from(typeof o === 'string' ? o : JSON.stringify(o)).toString('base64url');
// A JSON copy with every undefined field kept as null: the Rust side holds an absent wire field as null.
const json = (v) => JSON.parse(JSON.stringify(v, (_k, x) => (x === undefined ? null : x)));

// ─────────────────────────────── THE SKY-KETCH ───────────────────────────────
{
  const L = await import('../../../src/net/ketch/ketchLaw.js');
  const W = await import('../../../src/systems/ketch/ketchWords.js');
  const S = await import('../../../src/systems/ketch/ketchSpoils.js');
  const D = await import('../../../src/net/ketch/ketchDeck.js');
  const B = await import('../../../src/net/ketch/ketchBrain.js');
  const C = await import('../../../src/net/ketch/ketchConstructs.js');
  const KW = await import('../../../src/net/ketch/ketchWarden.js');
  const R = await import('../../../src/net/ketch/ketchReceipt.js');
  const CL = await import('../../../src/net/ketch/ketchClaims.js');
  const LK = await import('../../../src/net/ketch/ketchLink.js');

  add('kt.cities', [], L.KT_STATION_CITIES);
  const theatres = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, -1, 2.5, NaN];
  for (const t of theatres) add('kt.slot', [t], L.ketchStationSlot(t));
  for (const n of [0, 1, 99_999_999, 100_000_000, 250_000_007, 899_999_999, -5, NaN, 3.7, 1e12])
    add('kt.theatreOf', [n], L.ketchTheatreOf(n)), add('kt.voyageOf', [n], L.ketchVoyageOf(n));
  const E = L.KT_EPOCH_MS;
  const nows = [0, E - 3_600_001, E - 3_600_000, E - 1, E, E + 1, E + 7 * 3600e3 - 1, E + 7 * 3600e3, E + 7.75 * 3600e3 - 1,
    E + 7.75 * 3600e3, E + 10 * 3600e3, NaN, Infinity, -Infinity];
  for (let i = 0; i < 40; i++) nows.push(E + Math.floor((rnd() - 0.1) * 30 * 24 * 3600e3));
  for (const now of nows) for (const t of [0, 2, 5, 8, 1]) add('kt.voyageAt', [now, t], L.ketchVoyageAt(now, t));
  for (let i = 0; i < 40; i++) {
    const n = pick([0, 1, 7, 100_000_000, 100_000_003, 200_000_002, 900_000_001]);
    const now = L.ketchVoyageOf(n).at + Math.floor((rnd() - 0.2) * 9 * 3600e3);
    add('kt.boards', [n, now], L.ketchBoards(n, now));
  }
  for (const [n, o] of [[0, '0123456789abcdef'], [255, 'ffffffffffffffff'], [0xffffffff, '0123456789abcdef'], [2 ** 32, '0123456789abcdef'],
    [-1, '0123456789abcdef'], [1.5, '0123456789abcdef'], [5, '0123456789ABCDEF'], [5, 'abc'], [NaN, '0123456789abcdef']])
    add('kt.roomKey', [n, o], L.ketchRoomKey(n, o));
  for (const k of ['kt:0000000a.0123456789abcdef', 'kt:ffffffff.ffffffffffffffff', 'kt:0000000A.0123456789abcdef', 'kt:000000a.0123456789abcdef',
    'kt:0000000a.0123456789abcdef0', 'gt:0000000a.0123456789abcdef', '', 'kt:'])
    add('kt.roomOf', [k], L.ketchRoomOf(k) ? [L.ketchRoomOf(k).n, L.ketchRoomOf(k).owner] : null);
  for (const s of [...L.KT_STAGES, 'nope']) add('kt.stage', [s], L.KT_STAGE[s] ?? null);

  for (const k of Object.keys(W.KT_WORDS)) add('kt.word', [k], W.KT_WORDS[k]);
  for (const k of ['sighted', 'arrived', 'lowered', 'away']) for (const t of [0, 1, 2, 4, 8, 9]) add('kt.stationWord', [k, t], W.KT_STATION_WORDS[k](t));
  for (const t of [0, 1, 2, 3, 8, 9, -1]) add('kt.city', [t], W.ketchCity(t));
  for (const e of [...Object.values(L.KT_TEXT.refuse), 'busy', 'something else', '']) add('kt.refusal', [e], W.ketchRefusal(e));
  for (const k of Object.keys(W.KT_REFUSE_WORDS)) add('kt.refuseWord', [k], W.KT_REFUSE_WORDS[k]);
  for (const n of [-1, 0, 1, 2, 3, 4, 5, 6, 1.5]) add('kt.stageName', [n], W.ketchStageName(n)), add('kt.phaseName', [n], W.ketchPhaseName(n));
  for (const k of ['keel', 'lash', 'ring', 'wave', 'discord', 'song', 'west', 'sphere', 'sentry', 'spider', 'warden', 'captain', 'tonal', 'x', 'toString'])
    add('kt.blowName', [k], W.ketchBlowName(k)), add('kt.kindName', [k], W.ketchKindName(k));
  for (const now of nows) for (const t of [0, 3, 1]) add('kt.whenLine', [now, t], W.ketchWhenLine(now, t));
  for (const p of ['sighted', 'docked', 'departing', 'away']) add('kt.skyPhase', [p], W.ketchSkyPhase(p));

  for (const [k, r, g] of [['sphere', 3, 0], ['sphere', 3, 89], ['sphere', 5, 90], ['warden', 10, 95], ['tonal', 20, 0], ['spider', 1.7, 88.2],
    ['sentry', -3, 10], ['sentry', NaN, NaN], ['nope', 4, 87]])
    add('kt.pelletsDue', [k, r, g], Object.values(S.ketchPelletsDue(k, r, g)));
  for (const k of ['sphere', 'sentry', 'spider', 'warden', 'captain', 'tonal', 'nope']) for (const d of [[0, 0], [0.34, 0.99], [0.35, 0.5], [0.999, 0.999]]) {
    const q = [...d];
    add('kt.constructPellets', [k, d], S.ketchConstructPellets(k, () => q.shift()));
  }
  add('kt.spoilsDay', ['12', '0123456789abcdef'], S.ketchSpoilsDay('12', '0123456789abcdef'));
  for (const d of ['kt:12.0123456789abcdef', 'kt:12345678901.0123456789abcdef', 'kt:.0123456789abcdef', 'kt:1.0123', 'xx', 'kt:0.ffffffffffffffff'])
    add('kt.spoilsOf', [d], S.ketchSpoilsOf(d) ? [S.ketchSpoilsOf(d).d, S.ketchSpoilsOf(d).o] : null);
  const { seededRng } = await import('../../../src/systems/wind/wind.js');
  for (const [s, l] of [[0, 1], [1, 10], [4294967295, 30], [123456, 0], [99, NaN], [7, -3], [-1, 2.7], [2 ** 33 + 5, 50]])
    add('kt.spoilsGold', [s, l], Math.round(S.KT_SPOILS_GOLD_PER_LEVEL * Math.max(1, Math.floor(Number(l) || 1)) * (0.8 + 0.4 * seededRng(s >>> 0)())));

  for (const z of [-1, 0, 3, 6, 10, 14, 20, NaN]) add('kt.bowHalf', [z], D.ketchBowHalf(z));
  for (const t of [0, 3, 7, 10.5, 16, 20, 23, 28, 31.9, 32, -5, 1e6 + 0.3, NaN]) for (const on of [true, false]) add('kt.liftYAt', [t, on], D.liftYAt(t, on));
  add('kt.course', [], json(D.KT_COURSE));
  add('kt.consts', [], json({ g: D.KT_GANGWAY, l: D.KT_LINE_LAND, rg: D.KT_RAIL_GAPS, res: D.KT_RESONATORS, so: D.KT_SOCKETS, cycle: D.KT_LIFT_CYCLE }));
  for (let k = 0; k < 8; k++) {
    const a0 = (k * Math.PI) / 4, a1 = ((k + 1) * Math.PI) / 4;
    add('kt.railRuns', [a0, a1], D.railRuns(a0, a1));
  }
  add('kt.railRuns', [-0.5, 0.5], D.railRuns(-0.5, 0.5));
  add('kt.railRuns', [2, 2.6], D.railRuns(2, 2.6));
  for (let i = 0; i < 60; i++) {
    const x = (rnd() - 0.5) * 60, z = 170 + rnd() * 60;
    add('kt.sectionAt', [x, z], D.sectionAt(x, z));
  }
  for (const [t0, t1, g, h] of [[0, 3, true, true], [1.2, 9.7, true, false], [100.25, 105.5, false, true], [5, 5, true, true], [-3, 0.5, true, true], [7, 2, true, true]])
    add('kt.hazards', [t0, t1, g, h], D.hazardsBetween(t0, t1, { gallery: g, hold: h }));
  const pts = [[0, 0, 6], [9, 5, 58], [0, 0, 30], [0, -6, 80], [0, -6, 120], [0, -12, 90], [12, 16, 58], [18, 16, 58], [24, 10, 100],
    [20, 0, 180], [0, 0, 200], [0, 0, 230], [NaN, 0, 0], [50, 0, 50], [0, 1, 236.5]];
  for (let i = 0; i < 120; i++) pts.push([(rnd() - 0.5) * 60, pick([0, -6, -12, 16, 5, 2.4]), rnd() * 240]);
  for (const [x, y, z] of pts) add('kt.zoneAt', [x, y, z], D.deckZoneAt(x, y, z));
  for (let i = 0; i < 30; i++) {
    const x = 10 + rnd() * 16, z = 172 + rnd() * 16, p = pick([0, 0.5, 2]);
    add('kt.gangwayHolds', [x, z, p], D.gangwayHolds(x, z, p));
    add('kt.onBridge', [x, z, p], D.onBridge(x, z, p));
  }
  for (const z of ['gallery', 'landing', 'hold', 'top', 'bridge', null]) add('kt.zoneFloorY', [z], D.zoneFloorY(z));
  for (const n of [0, 1, 2, 3, 4, 5, 8, 9, -2, 3.9, NaN]) add('kt.engineNeeds', [n], D.engineNeeds(n)), add('kt.spidersMax', [n], B.spidersMaxFor(n));
  for (let ri = 0; ri < 6; ri++) for (let li = 0; li < 3; li++) add('kt.hammerPhase', [ri, li], D.hammerPhase(ri, li));
  for (const w of [1, 2, 3, 4, 5, 6]) for (const n of [0, 1, 2, 3, 5, 8, 12]) add('kt.watchWave', [w, n], B.watchWave(w, n));
  for (const d of [0, 1, 2, 3, 50, 120.5, -4, NaN]) for (const c of [false, true]) add('kt.leastMs', [d, c], B.ktLeastMs(d, c));
  add('kt.leastConsts', [], [B.KT_CROSS_LEAST_MS, B.KT_SAILWALK_LEAST_MS, B.KT_FAST_RUN_MPS]);
  add('kt.kinds', [], json(C.KT_KIND_BY_K));
  add('kt.wardenBlows', [], json(KW.KW_BLOW_BY_A));
  for (const n of [-1, 0, 1, 2, 5, 8, 9, 20]) add('kt.forkCount', [n], KW.forkCountFor(n));

  const good = { d: 5, b: 'warden', o: '0123456789abcdef', s: 'abcd_ef', c: 123, x: 'dealt', l: 10, i: 1000, e: 1000 + 86400 };
  const rcs = [
    `y1.${b64(good)}.sig`, `y1.${b64(good)}.`, `y1.${b64({ ...good, m: [1, 2, 3, 4, 1, 6] })}.s`, `y1.${b64({ ...good, m: [1, 2, 3, 4, 2, 6] })}.s`,
    `y1.${b64({ ...good, n: 1 })}.s`, `y1.${b64({ ...good, x: 'stood', d: 0xffffffff })}.s`, `y1.${b64({ ...good, d: -1 })}.s`,
    `y1.${b64({ ...good, b: 'dragon' })}.s`, `y1.${b64({ ...good, o: 'ABC' })}.s`, `y1.${b64({ ...good, s: 'ab' })}.s`,
    `y1.${b64({ ...good, l: 0 })}.s`, `y1.${b64({ ...good, l: 1000 })}.s`, `y1.${b64({ ...good, e: 1000 + 7 * 86400 + 1 })}.s`,
    `y1.${b64({ ...good, e: 1000 })}.s`, `y1.${b64({ ...good, c: 1.5 })}.s`, `y2.${b64(good)}.s`, `y1.${b64(good)}`, `y1.!!.s`,
    `y1.${b64('[1,2]')}.s`, `y1.${b64('not json')}.s`, `y1.${b64({ ...good, extra: 'x'.repeat(500) })}.s`, `y1.${b64({ ...good, m: null })}.s`, 42, null,
  ];
  for (const r of rcs) add('kt.readReceipt', [r], R.readKetchReceipt(r));
  const answers = [{ ok: true, data: { recorded: true } }, { ok: true, data: { guest: true } }, { ok: true, data: { guest: true, why: 'taken' } },
    { ok: true, data: { guest: true, why: 'claimed' } }, { ok: true, data: { guest: true, recorded: true } }, { ok: true },
    { ok: false, error: 'receipt', why: 'signature' }, { ok: false, error: 'receipt', why: 'expired' }, { ok: false, error: 'not-yours' },
    { ok: false, error: 'offline' }, null, {}, { ok: 1, data: { guest: true } }];
  for (const a of answers) add('kt.claimVerdict', [a], CL.ketchClaimVerdict(a));
  for (const r of [{ sailed: 3 }, { sailed: 0 }, { sailed: -1 }, { sailed: 1.5 }, {}, null, 'x', { sailed: '3' }]) add('kt.recordText', [r], CL.ketchRecordText(r));
  for (const n of [0, 1, 12]) add('kt.claimRecorded', [n], CL.KT_CLAIM_TEXT.recorded(n));

  // The link's fold and its words.
  const mvw = (o, x, z, tx, tz, v, at) => ({ k: 'mv', o, x, z, tx, tz, v, at });
  const blow = (i, o, a, at, s) => ({ i, o, a, at, wu: 1000, sp: 400, s });
  const st = {
    k: 'st', n: 7, sg: 4, sga: 1000, cr: [['a1', 'Ann'], ['b2', 'Bo']], bd: [[1000, 0, 1, 0, 20, 0.5, 30, 30, 1, 0], [1001, 1, -3, 0, 52, 0, 20, 20], [1002, 1, 0, 0, 180, 0, 5, 5, 0, 1]],
    mv: [{ o: 1000, x: 1, z: 20, tx: 5, tz: 24, v: 2, at: 900 }, { o: 1001, x: 0, z: 0, tx: 0, tz: 0, v: 0, at: 0 }],
    bl: [blow(1, 1000, 0, 500, [['d', 1, 2, 3]]), blow(2, 1000, 1, 1900, [['a']])], wv: 3, cl: { nd: 6, bk: 2, ca: [['a1', 1]] }, br: null,
    ws: { fi: 4, wd: { x: 0, z: 211, yw: 3.14 }, bl: [], rs: [0, 0, 1, 1], h: 100, m: 100 }, fell: null, bb: 1,
  };
  const words = [
    st, mvw(1000, 2, 21, 8, 30, 3, 2100), mvw(1, 0, 210, 3, 205, 2.5, 2100), mvw(1, 0, 210, 0, 210, 2.5, 2100), mvw(1002, 0, 180, 0, 180, 0, 2000),
    { k: 'nb', b: [1003, 2, 4, 0, 90, 0, 5, 5], up: 2200, wk: 0 }, { k: 'bl', b: blow(3, 1001, 0, 2300, [['l', 0, 0, 1, 1, 2]]) },
    { k: 'bl', b: blow(4, 1, 2, 2300, [['a']]) }, { k: 'hp', h: [[1000, 12], [1001, 0], [1000, 9]] }, { k: 'dn', o: 1000, at: 2500, sw: 1 },
    { k: 'wk', o: 1002, at: 2500 }, { k: 'sg', sg: 4, at: 2600, by: 'Ann' }, { k: 'sg', sg: 2, at: 2600 }, { k: 'wave', w: 4, at: 2600 },
    { k: 'cl', cr: [], br: [], lo: [], ca: [['b2', 0]], bk: 3, nd: 7, sk: [1] }, { k: 'whp', h: 80, m: 100 }, { k: 'ph', n: 2, up: 2700, at: 2700 },
    { k: 'ward', on: 1, stun: 9000, at: 2800 }, { k: 'ward', on: 0, at: 2200 }, { k: 'rs', rs: [1, 0, 1, 1], at: 2900 },
    { k: 'fk', i: 2, at: 3000, m: 40, c: [[1, 2], [3, 4], [5, 6]] }, { k: 'fkh', i: 2, h: [30, null, 10] }, { k: 'fkh', i: 9, h: [1] },
    { k: 'fkb', i: 2, c: 1, at: 3100, n: 'Bo' }, { k: 'fkb', i: 2, c: 7 }, { k: 'stun', until: 12000, at: 3200 }, { k: 'sec', s: [[1, 2, 3, 4], [5, 6, 7]], at: 3300 },
    { k: 'lost', at: 3400 }, { k: 'fell', at: 3500, top: ['Ann', 'Bo'], n: 2 }, { k: 'wf' }, { k: 'ws', fi: 5, me: 1, wd: { x: 1, z: 2, yw: 0 }, bl: [] },
    { k: 'wl', at: 3600 }, { k: 'zz' }, null,
  ];
  let s = LK.KT_EMPTY;
  add('kt.fold', [s, { k: 'wave', w: 2 }, 10], LK.foldKetch(s, { k: 'wave', w: 2 }, 10));
  for (const w of words) {
    const now = 2000 + Math.floor(rnd() * 3000);
    const next = LK.foldKetch(s, w, now);
    add('kt.fold', [json(s), w, now], json(next));
    s = w && w.k === 'wf' ? next : next;
  }
  for (const [b, now] of [[{ x: 1, z: 2, mv: null }, 5], [{ x: 0, z: 0, mv: { x: 0, z: 0, tx: 3, tz: 4, v: 1, at: 1000 } }, 3000],
    [{ x: 0, z: 0, mv: { x: 0, z: 0, tx: 3, tz: 4, v: 1, at: 1000 } }, 99000], [{ mv: { x: 1, z: 1, tx: 1, tz: 1, v: 2, at: 0 } }, 1], [{}, 0], [null, 0]])
    add('kt.bodyAt', [b, now], LK.ktBodyAt(b, now));
  for (const o of [0, 1, 199, 200, 215, 216, 1000]) add('kt.bossId', [o], LK.ktBossId(o));
  for (const b of [{ s: [['a']] }, { s: [['d', 1]] }, { s: 'x' }, null, { s: [null, ['a']] }]) add('kt.wholeBridge', [b], LK.ktWholeBridge(b));

  // The link: a script of words at given moments, each step's lines and the link's answers.
  const scripts = [
    [[st, 2000], [{ k: 'ws', fi: 4, me: 1, wd: { x: 0, z: 211, yw: 3 }, bl: [], rs: [0, 0, 0, 0] }, 2100], [{ k: 'wave', w: 1, at: 2100 }, 2150],
      [{ k: 'wave', w: 1, at: 2100 }, 2160], [{ k: 'sg', sg: 1, at: 2200 }, 2210], [{ k: 'sg', sg: 2, at: 2200 }, 2210], [{ k: 'sg', sg: 3, at: 2200 }, 2210],
      [{ k: 'sg', sg: 4, at: 2200, by: 'Ann' }, 2210], [{ k: 'cl', ca: [['a1', 1]], bk: 1, nd: 6 }, 2300], [{ k: 'bank', n: 'Bo', at: 2300 }, 2310],
      [{ k: 'drop', n: 'Ann', why: 'struck', at: 2400 }, 2400], [{ k: 'drop', n: null, why: 'lost', at: 2400 }, 2400], [{ k: 'drop', why: 'left', at: 2400 }, 2400],
      [{ k: 'ph', n: 2, at: 2500 }, 2500], [{ k: 'ph', n: 3, at: 2500 }, 2500], [{ k: 'rs', rs: [1, 1, 0, 0], at: 2600 }, 2600], [{ k: 'rs', rs: [1, 1, 1, 1], at: 2600 }, 2600],
      [{ k: 'bl', b: { i: 7, o: 1, a: 4, at: 2700, s: [['a']] } }, 2700], [{ k: 'bl', b: { i: 8, o: 0, a: 5, at: 2700, s: [['a']] } }, 2710],
      [{ k: 'fk', i: 1, at: 2800 + 8000, m: 20, c: [[1, 1], [2, 2]] }, 2800], [{ k: 'fkb', i: 1, c: 0, n: 'Ann', at: 2900 }, 2900], [{ k: 'stun', until: 9000, at: 2950 }, 2950],
      [{ k: 'sec', s: [[0, 1, 2]], at: 3000 }, 3000], [{ k: 'fell', at: 3100, top: ['Ann'], n: 1 }, 3100], [{ k: 'no', m: 1 }, 3200], [{ k: 'lost', at: 3300 }, 3300]],
    [[{ k: 'wave', w: 2, at: 0 }, 10], [st, 20], [{ k: 'wave', w: 2, at: 0 }, 100000], [{ k: 'no', m: 2 }, 200], [{ k: 'ws', fi: 4, me: 0, bl: [] }, 300],
      [{ k: 'cl', ca: [], nd: 5 }, 400], [{ k: 'wl', at: 500 }, 500], [{ k: 'fell', at: 600, top: [], n: 0 }, 600]],
  ];
  for (const [i, script] of scripts.entries()) {
    let t = 0;
    const said = [];
    const link = LK.createKetchLink({ now: () => t, say: (x) => said.push(x), me: () => 'a1' });
    const out = [];
    for (const [w, at] of script) {
      t = at;
      said.length = 0;
      link.word(w);
      const pays = link.owed().map((o) => o.i);
      out.push({ said: [...said], st: json(link.state()), served: link.served(), joined: link.joined(), inDue: [link.inDue(at), link.inDue(at + 20000)],
        owed: json(link.owed()), carriers: link.carriers(), carrying: link.carrying(), song: [link.songBroken(1), link.songBroken(2)] });
      if (pays.length > 2) link.paid(pays[0]);
    }
    add('kt.link', [i, script], out);
  }
}

// ─────────────────────────────── STARFALL ───────────────────────────────
{
  const L = await import('../../../src/net/starfall/starfallLaw.js');
  const N = await import('../../../src/systems/starfall/starfallNight.js');
  const W = await import('../../../src/systems/starfall/starWords.js');
  const CV = await import('../../../src/systems/starfall/starCoven.js');
  const CO = await import('../../../src/systems/starfall/starfallCovens.js');
  const CL = await import('../../../src/systems/starfall/starfallClient.js');
  const SI = await import('../../../src/systems/starfall/starfallSites.js');
  const SP = await import('../../../src/systems/starfall/starSpoils.js');
  const SS = await import('../../../src/systems/starfall/starSounds.js');
  const SG = await import('../../../src/systems/starfall/starglass.js');
  const SR = await import('../../../src/net/starfall/starReceipt.js');
  const SC = await import('../../../src/net/starfall/starClaims.js');
  const FR = await import('../../../src/net/frontLaw.js');
  const { seededRng } = await import('../../../src/systems/wind/wind.js');

  const t0 = Date.UTC(2026, 9, 18), t1 = Date.UTC(2026, 10, 10);
  const instants = [t0, Date.UTC(2026, 9, 20) - 1, Date.UTC(2026, 9, 20), Date.UTC(2026, 10, 8) - 1, Date.UTC(2026, 10, 8), NaN, 0];
  for (let i = 0; i < 30; i++) instants.push(Math.floor(t0 + rnd() * (t1 - t0)));
  for (const t of instants) add('sf.runs', [t], L.starfallRuns(t)), add('sf.nightAt', [t], L.starNightAt(t));
  for (let d = 0; d < 40; d++) add('sf.frontLanes', [d * 7 + 1000], [...FR.frontLanes(d * 7 + 1000)]);
  for (const d of [0, 1, 2, 3, 4, 5, -1, 2.5, NaN]) add('sf.frontLanes', [d], [...FR.frontLanes(d)]);
  const nights = [];
  for (let i = 0; i < 25; i++) nights.push(L.starNightAt(Math.floor(t0 + rnd() * (t1 - t0))));
  nights.push(1, 0, -3, 1.5, L.starNightAt(Date.UTC(2026, 9, 31, 12)));
  for (const n of nights) for (const k of [0, 1, 2, 3, 5, 26, 27, 29, 30, -1, 1.5]) {
    add('sf.ok', [n, k], L.starOk(n, k));
    add('sf.times', [n, k], L.starTimes(n, k));
    add('sf.inWindow', [n, k], L.starInWindow(n, k));
    add('sf.lostAt', [n, k], L.starLostAt(n, k));
    add('sf.spot', [n, k], L.starSpotLocal(n, k));
    add('sf.bearing', [n, k], L.starStreakBearing(n, k));
    add('sf.roll', [n, k, 7], L.starRoll(n, k, 7));
    add('sf.heart', [n, k], N.heartStar(n, k));
  }
  for (const n of nights) add('sf.nightDay', [n], N.nightDayOfYear(n));
  for (const k of [0, 1, 2, 3, 8, 26, -1]) add('sf.lane', [k], [L.starLaneOf(k), L.starIndexOf(k), L.starOfLane(L.starLaneOf(k), 1)]);
  for (const [wz, nd] of [[10, 2], [0, 0], [-5, 3], [7, 2.9], [24, 1], [NaN, 1]]) add('sf.clearFloor', [wz, nd], L.starClearFloorMs(wz, nd));
  for (const n of [0, 1, 2, 3, 5, 8, 20, -1, NaN]) for (const h of [false, true]) add('sf.circleSize', [n, h], L.starCircleSize(n, h));
  for (const n of [499000, 7]) for (const k of [0, 2, 26]) for (const w of [0, 1, 4, -2, 3.7]) for (const px of [10, -4000])
    add('sf.killTag', [n, k, px, 200, w], L.starKillTag({ n, k, px, py: 200 }, w));
  for (const tag of ['st.499000.2.10.200.4', 'st.1234567.2.10.200.4', 'st.1.2.3.4', 'st.1.2.3.4.5.6', 'st.1.2.-3.4.5', 'xx', 'st.1.2.3.4.5'])
    add('sf.ofKillTag', [tag], ((m) => (m ? [m.n, m.k, m.px, m.py, m.w] : null))(L.starOfKillTag(tag)));

  for (const [top, c] of [[[], 0], [[], 1], [[], 5], [['Ann'], 1], [['Ann', 'Bo'], 2], [['Ann', 'Bo', 'Cy'], 3], [['Ann'], 2], [['Ann', 'Bo'], 9], [['', 3, 'Di'], 1], [null, 2], [['Ann'], 2.7]])
    add('sf.heldBy', [top, c], W.heldBy(top, c)), add('sf.regionHeld', ['Wayrest', top, c], W.STAR_REGION_TEXT.held('Wayrest', top, c)),
      add('sf.cardHeldBy', [top, c], W.STAR_CARD_TEXT.heldBy(top, c));
  add('sf.regionOmen', ['Wayrest', 'The Dust Witches', false], W.STAR_REGION_TEXT.omen('Wayrest', 'The Dust Witches'));
  add('sf.regionOmen', ['Wayrest', 'The Dust Witches', true], W.STAR_REGION_TEXT.omenHeart('Wayrest', 'The Dust Witches'));
  add('sf.regionFell', ['Sentinel'], W.STAR_REGION_TEXT.fell('Sentinel'));
  for (const w of [0, 1, 2, 3, 4, 5, 2.5]) add('sf.atWave', [w], W.STAR_AT_TEXT.wave(w));
  add('sf.atWords', [], [W.STAR_AT_TEXT.breath(), W.STAR_AT_TEXT.low(), W.STAR_AT_TEXT.held(), W.STAR_AT_TEXT.heldHeart(), W.STAR_AT_TEXT.lost(), W.STAR_AT_TEXT.dawn(),
    W.STAR_AT_TEXT.circleBroken(true), W.STAR_AT_TEXT.circleBroken(false)]);
  const C = W.STAR_CARD_TEXT;
  add('sf.cardWords', [], [C.name(true), C.name(false), C.near('X'), C.wave(2, 4), C.waits(), C.gathers(), C.breath(), C.held(), C.lost(), C.light(), C.left('1:02'),
    C.falls('9 pm'), C.falling(), C.master(true), C.master(false), C.warded(), C.felled(), C.legend(), C.takes(), C.comes(true), C.comes(false), C.rite('The Fen Witches')]);
  for (const n of [0, 1, 2, 11]) for (const her of [true, false]) add('sf.cardCircle', [n, her], C.circle(n, her));
  for (const n of [0, 1, 2, 1234]) add('sf.cardDefenders', [n], C.defenders(n));

  for (const c of [128, 131, 29, 31, 6]) add('sf.female', [c], CV.covenFemale(c));
  for (const n of nights.slice(0, 6)) for (const k of [0, 2, 26]) for (const w of [1, 2, 3, 4, 0, 6]) for (const band of [1, 2, 3, 0, 7])
    add('sf.waveFoes', [n, k, w, 6, band], CV.starWaveFoes(n, k, w, 6, band));
  for (const n of nights.slice(0, 4)) for (const call of [0, 1]) for (const band of [1, 2, 3]) add('sf.circleFoes', [n, 2, call, 5, band], CV.starCircleFoes(n, 2, call, 5, band));
  const masterJson = (m) => ({ id: m.id, career: m.career, female: m.female, name: m.name(), call: m.call(), circle: m.circle() });
  for (const band of [0, 1, 2, 3, 4]) for (const k of [0, 1, 2, 3, 5, 26, -1]) for (const lane of [null, 0, 3, 8])
    add('sf.masterOf', [band, k, lane], masterJson(CV.starMasterOf(band, k, lane == null ? null : CO.starCovenOf(5, lane))));

  const covenJson = (c) => (c ? c.id : null);
  for (let n = 0; n < 60; n++) for (const lane of [0, 1, 4, 8, 9]) add('sf.covenOf', [n * 37 + 490000, lane], covenJson(CO.starCovenOf(n * 37 + 490000, lane)));
  for (const n of [0, 1, 12, 13, -1, -14]) add('sf.covenOf', [n, 0], covenJson(CO.starCovenOf(n, 0)));
  for (const c of [...CO.STAR_COVENS, ...CO.STAR_PROVINCE_COVENS]) add('sf.coven', [c.id], {
    region: c.region, location: c.location, place: c.place, factionId: c.factionId, witches: c.witches, member: c.member(), theatre: c.theatre ?? null,
    covenLocation: c.location ? CO.covenLocation(c) : '', faction: CO.covenFactionName(c), covenWitches: CO.covenWitches(c), leader: c.leader ? c.leader() : null,
  });
  for (const lane of [0, 1, 5, 9]) add('sf.covensOfLane', [lane], CO.covensOfLane(lane).map((c) => c.id));

  for (const n of nights.slice(0, 8)) for (const k of [0, 1, 2]) {
    const T = L.starTimes(n, k);
    for (const t of [T.omenAt - 1, T.omenAt, T.streakAt, T.fallAt, T.endAt - 1, T.endAt, T.goneAt, NaN]) add('sf.clockPhase', [n, k, t], CL.starClockPhase(n, k, t));
    for (const w of [1, 4]) add('sf.standPlaces', [n, k, w, 7], CL.starStandPlaces(n, k, w, 7));
  }
  add('sf.standPlaces', [5, 1, 2, 2.5], CL.starStandPlaces(5, 1, 2, 2.5));
  for (const c of [0, 1, 3, 6, 2.5]) add('sf.circlePlaces', [c], CL.starCirclePlaces(c));
  const mines = [{ struck: true, own: false, kw: 2, kn: 7, wc: 1, hb: 40, mf: false }, { struck: false, own: true, kw: 0, kn: 9, wc: 9, hb: 99999, mf: true },
    { struck: 1, own: 0, kw: 9, kn: 200, wc: -3, hb: -1, mf: 0 }, { kw: 2.7, kn: 3.2 }];
  for (const m of mines) for (const lv of [0, 1, 30, 61, 12.9]) {
    const w = CL.starWordOf({ n: 499000, k: 26, px: -4000, py: 300 }, m, lv);
    add('sf.wordOf', [m, lv], [w, CL.starWordKey(w)]);
  }
  for (const ms of [0, 999, 1000, 1001, 61000, -5, 3600000, NaN]) add('sf.clockText', [ms], CL.clockText(ms));
  const leds = [null, { p: 0 }, { p: 1 }, { p: 2, w: 3 }, { p: 3 }, { p: 4, b: 2 }, { p: 5 }, { p: 6 }, { p: 2, w: 1, lt: 20 }, { p: 4, lt: 60, b: 3 }, { p: 9 }];
  for (const l of leds) add('sf.phaseLine', [l, 'The Coven Mother'], CL.starPhaseLine(l, 'The Coven Mother'));
  const night = nights[3];
  const heartNight = L.starNightAt(Date.UTC(2026, 9, 31, 12));
  const site = (n, k, lane, px, py, near) => ({ n, k, px, py, near, coven: CO.starCovenOf(n, lane) });
  const siteList = [site(night, 0, 0, 100, 200, 'Wayrest'), site(night, 1, 0, 120, 210, 'Betony'), site(night, 2, 0, 140, 230, 'Sentinel'),
    site(night, 24, 8, -3000, 900, 'Gideon'), site(heartNight, 2, 0, 50, 60, 'Daggerfall')];
  const siteArg = (s) => ({ n: s.n, k: s.k, px: s.px, py: s.py, near: s.near, coven: s.coven.id });
  for (const s of siteList) {
    const T = L.starTimes(s.n, s.k);
    for (const t of [T.fallAt - 1000, T.endAt - 61000, T.endAt + 5]) for (const l of leds.slice(0, 9)) for (const held of [false, true])
      add('sf.tracker', [siteArg(s), l, t, 'Master', held], CL.starTrackerModel(s, l, t, 'Master', held));
  }
  const heldMap = new Map([[CL.starHeldKey(night, 1, 120, 210), { top: ['Ann', 'Bo'], c: 4 }]]);
  const ledMap = new Map([[CL.starHeldKey(night, 0, 100, 200), { p: 4, b: 3 }], [CL.starHeldKey(night, 2, 140, 230), { p: 6 }], [CL.starHeldKey(night, 24, -3000, 900), { p: 4, b: 1 }]]);
  const T0 = L.starTimes(night, 0);
  const marksAt = [T0.omenAt - 5, T0.omenAt + 5, T0.streakAt + 1, T0.fallAt + 100, T0.fallAt + 460_000, T0.endAt + 30_000, T0.endAt + 600_000, T0.fallAt - 700_000];
  for (const t of marksAt) {
    add('sf.mapMarks', [siteList.map(siteArg), t], CL.starMapMarks(siteList, t, { held: heldMap, led: ledMap, localTime: (ms) => `at ${ms}` }));
    add('sf.timerRows', [siteList.map(siteArg), t], CL.starTimerRows(siteList, t, (key) => key === CL.starHeldKey(night, 1, 120, 210)));
  }
  add('sf.heldLine', [siteArg(siteList[0]), ['Ann'], 3], CL.starHeldLine(siteList[0], ['Ann'], 3));
  add('sf.heldLine', [null, ['Ann'], 3], CL.starHeldLine(null, ['Ann'], 3));

  // Sites over synthetic scans: a Bay scan with every coven's region, a theatre scan of world keys.
  const bay = { byRegion: new Map(), towns: [], townAt: new Map() };
  for (const r of [0, 1, 11, 16, 17, 33, 34, 38, 41, 42, 46, 55]) {
    const ids = new Set();
    const many = r === 42 ? 3 : 60;
    for (let i = 0; i < many; i++) ids.add(Math.floor(rnd() * 500) * 1000 + Math.floor(rnd() * 1000));
    const list = [...ids].sort((a, b) => a - b);
    bay.byRegion.set(r, list);
    for (const id of list) {
      const t = Math.floor(rnd() * 6);
      if (!bay.towns[r * 10 + t]) bay.towns[r * 10 + t] = { name: rnd() < 0.15 ? '' : `Town${r}.${t}`, px: id % 1000, py: Math.floor(id / 1000), region: r };
      bay.townAt.set(id, r * 10 + t);
    }
  }
  for (let i = 0; i < bay.towns.length; i++) bay.towns[i] ??= { name: `Pad${i}`, px: 0, py: 0, region: 0 };
  const bayScan = { byRegion: bay.byRegion, towns: bay.towns, townAt: { length: 0 } };
  bayScan.townAt = new Proxy({}, { get: (_o, k) => (bay.townAt.has(Number(k)) ? bay.townAt.get(Number(k)) : -1) });
  const scanArg = { byRegion: [...bay.byRegion], towns: bay.towns, townAt: [...bay.townAt] };
  const siteJson = (list) => JSON.parse(JSON.stringify(list.map((s) => ({ ...s, coven: s.coven.id }))));
  const gateOf = (day) => (day % 3 === 0 ? { px: 500, py: 250 } : null);
  // One case a scan: the scan once, every night's answer.
  const firstOf = (n) => { const l = bay.byRegion.get(CO.starCovenOf(n).region); return l ? { px: l[0] % 1000, py: Math.floor(l[0] / 1000) } : null; };
  const ns = Array.from({ length: 26 }, (_, i) => 490000 + i * 5);
  add('sf.findSites', [ns, scanArg], ns.map((n) => [siteJson(SI.findStarSites(n, bayScan)),
    siteJson(SI.findStarSites(n, bayScan, { gateSiteOf: (d) => (d % 3 === 0 ? firstOf(n) : null) }))]));
  const { worldPixelKey } = await import('../../../src/world/worldWide/worldGrid.js');
  const area = () => { const s = new Set(); for (let i = 0; i < 40; i++) s.add(worldPixelKey(-3000 + Math.floor(rnd() * 400), 600 + Math.floor(rnd() * 400))); return [...s]; };
  const byArea = new Map([[3, area()], [9, area()]]);
  const ttowns = [{ name: 'Gideon', px: -2900, py: 700, area: 3 }, { name: '', px: -2800, py: 800, area: 3 }, { name: 'Stormhold', px: -2700, py: 900 }];
  const townOf = new Map();
  for (const l of byArea.values()) for (const k of l) if (rnd() < 0.8) townOf.set(k, Math.floor(rnd() * 3));
  const tScan = { theatre: 8, byArea, towns: ttowns, townOf };
  const tArg = { byArea: [...byArea.values()], towns: ttowns, townOf: [...townOf] };
  const tn = Array.from({ length: 12 }, (_, i) => 490000 + i * 11);
  add('sf.findTheatreSites', [tn, tArg], tn.map((n) => [8, 3, 0, 9].map((lane) => siteJson(SI.findTheatreStarSites(n, lane, tScan)))));
  add('sf.findTheatreSites', [[5], { byArea: [], towns: [], townOf: [] }], [[8, 3, 0, 9].map((lane) => siteJson(SI.findTheatreStarSites(5, lane, { byArea: new Map(), towns: [], townOf: new Map() })))]);
  add('sf.siteKey', [-3000, 20, 499000, 26], SI.starSiteKey({ px: -3000, py: 20, n: 499000, k: 26 }));

  for (const [seed, lv] of [[0, 1], [1, 10], [4294967295, 30], [99, NaN], [7, -3], [123, 59]]) for (const n of [night, heartNight]) for (const k of [0, 2]) {
    const r = seededRng(seed >>> 0);
    const twice = N.heartStar(n, k) ? 2 : 1;
    const gold = Math.round(SP.STAR_SPOILS_GOLD_PER_LEVEL * Math.max(1, Math.floor(Number(lv) || 1)) * (0.8 + 0.4 * r())) * twice;
    const glass = (1 + Math.min(SP.STARGLASS_MAX - 1, Math.floor(r() * SP.STARGLASS_MAX))) * twice;
    add('sf.goldGlass', [seed, lv, n, k], [gold, glass]);
  }
  add('sf.spoilsDay', ['499000', '26'], SP.starSpoilsDay('499000', '26'));
  add('sf.spoilsText', [], [SP.STAR_SPOILS_TEXT.granted(), SP.STAR_SPOILS_TEXT.recovered(), SP.STAR_SPOILS_TEXT.kept('Ann'), SP.STAR_SPOILS_TEXT.kept(''), SP.STAR_SPOILS_TEXT.kept(null)]);
  add('sf.sounds', [], json(SS.STAR_SOUNDS));
  for (const d of [0, 343, 1000, -5, NaN, Infinity]) add('sf.heardAfter', [d], SS.starHeardAfterMs(d));
  add('sf.glassText', [], SG.STARGLASS_TEXT.glass());
  for (const it of [{ templateIndex: 576, group: 'UselessItems2' }, { templateIndex: 576, group: 'Gems' }, { templateIndex: 575, group: 'UselessItems2' }, null])
    add('sf.isGlass', [it], SG.isStarglass(it));
  for (const n of [1, 3, 0, -2, 2.7, NaN]) add('sf.glassCount', [n], SG.starglass(n).stackCount);

  const sgood = { sf: [499000, 26], s: 'abcd_ef', c: 9, l: 12, i: 1000, e: 2000 };
  const srs = [`j1.${b64(sgood)}.sig`, `j1.${b64(sgood)}.`, `j1.${b64({ ...sgood, x: 1 })}.s`, `j1.${b64({ ...sgood, sf: [499000, 30] })}.s`, `j1.${b64({ ...sgood, sf: [0, 1] })}.s`,
    `j1.${b64({ ...sgood, sf: [499000] })}.s`, `j1.${b64({ ...sgood, l: 61 })}.s`, `j1.${b64({ ...sgood, e: 1000 })}.s`, `j1.${b64({ ...sgood, s: 'a b c d' })}.s`, `y1.${b64(sgood)}.s`,
    `j1.${b64({ ...sgood, sf: [1.5, 2] })}.s`, 'j1..s', 'x'.repeat(401)];
  for (const r of srs) add('sf.readReceipt', [r], SR.readStarReceipt(r));
  const sans = [{ ok: true, data: { why: 'guest' } }, { ok: true, data: {} }, { ok: false, error: 'renown-character' }, { ok: false, error: 'receipt', why: 'clock' },
    { ok: false, error: 'receipt', why: 'expired' }, { ok: false, error: 'not-yours' }, null];
  for (const a of sans) add('sf.claimVerdict', [a], SC.starClaimVerdict(a));
  for (const r of [{ held: 3 }, { held: 0 }, { held: -1 }, null]) add('sf.recordText', [r], SC.starRecordText(r));
  for (const [n, xp] of [[3, 0], [4, 25], [1, -1]]) add('sf.claimRecorded', [n, xp], SC.STAR_CLAIM_TEXT.recorded(n, xp));
  add('sf.claimWords', [], [SC.STAR_CLAIM_TEXT.guest(), SC.STAR_CLAIM_TEXT.dayFull()]);
}

// ─────────────────────────────── DELVES ───────────────────────────────
{
  const D = await import('../../../src/net/delve/delveLaw.js');
  const DW = await import('../../../src/systems/delve/delveWords.js');
  const DV = await import('../../../src/systems/delve/delveVault.js');
  for (const k of [...D.DELVE_KIND_NAMES, 'nope', 'toString']) add('dv.kind', [k], [D.delveKind(k), D.isWaveKind(k)]);
  for (const id of [0, 1, 4, 7, 8]) add('dv.kindById', [id], D.delveKindById(id));
  for (const n of [0, 1, 3, 4, 8, 9, -2, 2.6, NaN, Infinity]) add('dv.party', [n], [D.delveParty(n), D.braziersFor(n), D.sealCount(n), D.holdWaveSize(2, n)]);
  for (const w of [0, 1, 2, 3, 9, -1]) add('dv.holdWave', [w, 3], D.holdWaveSize(w, 3));
  for (const m of [0, 5, 12.5, -3, NaN]) add('dv.errand', [m], D.delveErrandMs(m));
  for (const t of ['elite', 'regular', '']) add('dv.tier', [t], [D.holdCaptainTraits(t), D.litanyCount(t)]);
  for (const k of [0, 3, 5]) add('dv.showMs', [k], D.litanyShowMs(k));
  for (const seed of [0, 1, 0xdeadbeef, -7]) for (const i of [0, 1, 5]) add('dv.springCount', [seed, i], D.springCount(seed, i));
  for (const lvs of [[], [1], [10, 20, 30], [0, 99, NaN]]) add('dv.hp', [lvs], [D.springHp(lvs), D.sealHp(lvs, 3), D.sealHp(lvs, 0)]);
  for (const k of [2, 3, 4, 5, 6, 7]) add('dv.sealRoute', [k], [D.sealRouteM(k), D.sealWindowMs(k)]);
  const kinds = D.DELVE_KIND_NAMES;
  const sites = [];
  for (let i = 0; i < 24; i++) {
    const x = Math.round((rnd() - 0.5) * 4000) / 100, z = Math.round((rnd() - 0.5) * 4000) / 100, y = pick([0, -3.2, 6]);
    const vault = pick([null, [x + 3, y, z], [x, y, z - 4], [x - 2, y, z + 1], [x, y, z]]);
    sites.push({ i, kind: kinds[i % kinds.length], x, y, z, r: pick([4, 5, 6.5]), tier: pick(['regular', 'elite']), ...(vault ? { vault } : {}) });
  }
  for (const s of sites) {
    const k = s.kind === 'seals' ? pick([3, 4, 5, 6, 9]) : pick([2, 3, 4, 7]);
    add('dv.spots', [s, k], {
      litany: D.litanyPlates(s), gates: D.holdGates(s), heart: D.siteHeart(s), springs: D.springSpots(s, k), braziers: D.brazierSpots(s, k),
      axis: D.vaultAxis(s), weigh: D.weighPlates(s), drift: D.driftSpots(s), weights: D.weightSpots(s), seals: D.sealSpots(s, k),
      plates: D.delvePlates(s), breaks: D.breakSpots(s, { k }),
    });
    for (let j = 0; j < 6; j++) {
      const px = s.x + (rnd() - 0.5) * 2 * (s.r + 3), pz = s.z + (rnd() - 0.5) * 2 * (s.r + 3), py = s.y + pick([0, 2.9, 3.1]);
      add('dv.inWard', [s, px, py, pz], [D.inWard(s, px, py, pz), D.plateAt(D.delvePlates(s), px, py, pz)]);
    }
    const plates = D.delvePlates(s);
    if (plates.length) add('dv.inWard', [s, plates[1][0] + 0.3, plates[1][1], plates[1][2]], [D.inWard(s, plates[1][0] + 0.3, plates[1][1], plates[1][2]), D.plateAt(plates, plates[1][0] + 0.3, plates[1][1], plates[1][2])]);
    for (const seed of [0, 12345, 0xffffffff]) add('dv.ledger', [s, 'acc1', seed, 5000], json(D.newDelveLedger(s, 'acc1', seed, 5000)));
  }
  for (const [seed, i, k] of [[1, 2, 4], [99, 0, 5], [0, 0, 0], [7, 3, 1]]) add('dv.litanyOrder', [seed, i, k], D.litanyOrder(seed, i, k));
  add('dv.planHash', [sites], D.delvePlanHash(sites));
  add('dv.planHash', [sites.slice(0, 3)], D.delvePlanHash(sites.slice(0, 3)));
  add('dv.planHash', [[]], D.delvePlanHash([]));
  for (const k of kinds) add('dv.gatherMs', [k], D.gatherMs(k));
  for (const [h, i, w, ly] of [[123, 4, 2, 0], [4294967295, 9999, -1, 3.5], [0, 0, 999, 9]]) add('dv.killTag', [h, i, w, ly], D.delveKillTag(h, i, w, ly));
  for (const tag of ['dv.123.4.2.0', 'dv.12345678901.1.1.1', 'dv.1.2.3.10', 'dv.1.2.3', 'st.1.2.3.4']) {
    const m = D.delveOfKillTag(tag);
    add('dv.ofKillTag', [tag], m ? [m.h, m.i, m.w, m.ly] : null);
  }
  add('dv.consts', [], [D.DELVE_PACE_MPS, D.DELVE_BURDEN, D.DELVE_PRESS_M, D.HOLD_CAPTAIN_MIN_MS, D.VIGIL_LIGHT, DV.DELVE_VAULT_GOLD_PER_LEVEL, DW.DELVE_SAY_S, DW.DELVE_SAY_LONG_S]);
  const N = DW.DELVE_NEAR_TEXT;
  for (const k of [3, 5]) add('dv.near', ['litany', k, ''], N.litany(k));
  for (const look of ['tomb', 'pool', 'altar', '']) add('dv.near', ['springs', 3, look], N.springs(look, 3));
  for (const kind of ['hold', 'vigil', 'brazier', 'weighing', 'seals']) add('dv.near', [kind, 0, ''], N[kind]());
  const tables = { hold: DW.DELVE_HOLD_TEXT, litany: DW.DELVE_LITANY_TEXT, springs: DW.DELVE_SPRINGS_TEXT, vigil: DW.DELVE_VIGIL_TEXT, brazier: DW.DELVE_BRAZIER_TEXT,
    weighing: DW.DELVE_WEIGHING_TEXT, seals: DW.DELVE_SEALS_TEXT, carry: DW.DELVE_CARRY_TEXT, piece: DW.DELVE_PIECE_TEXT, vault: DW.DELVE_VAULT_TEXT, room: DW.DELVE_ROOM_TEXT };
  for (const [tn, T] of Object.entries(tables)) for (const [k, fn] of Object.entries(T))
    add('dv.line', [tn, k, 4, 2], tn === 'hold' && k === 'wave' ? fn(2, 4) : fn(4));
}

// ─────────────────────────────── THE SEA SERPENT ───────────────────────────────
{
  const L = await import('../../../src/net/serpent/serpentLaw.js');
  const HL = await import('../../../src/net/serpent/serpentHoardLaw.js');
  const BD = await import('../../../src/net/serpent/serpentBody.js');
  const BR = await import('../../../src/net/serpent/serpentBrain.js');
  const ST = await import('../../../src/systems/serpent/serpentStrike.js');
  const SI = await import('../../../src/systems/serpent/serpentSite.js');
  const OM = await import('../../../src/systems/serpent/serpentOmen.js');
  const SP = await import('../../../src/systems/serpent/serpentSpoils.js');
  const SS = await import('../../../src/systems/serpent/serpentSounds.js');
  const RC = await import('../../../src/net/serpent/serpentReceipt.js');
  const CL = await import('../../../src/net/serpent/serpentClaims.js');
  const LK = await import('../../../src/net/serpent/serpentLink.js');
  const r2 = (v) => Math.round(v * 100) / 100;

  // The law and the clock.
  const t0 = L.serpentTimes(10001);
  const nows = [t0.omenAt - 1, t0.omenAt, t0.riseAt - 1, t0.riseAt, t0.riseAt + 11999, t0.riseAt + 12000, t0.sealAt, t0.soundAt - 1, t0.soundAt,
    t0.soundAt + 14999, t0.soundAt + 15000, 0, 1_792_454_400_000, NaN, Infinity];
  for (let i = 0; i < 30; i++) nows.push(Math.round(1_792_000_000_000 + rnd() * 40 * 86_400_000));
  for (const now of nows) {
    const t = Number.isFinite(now) ? L.serpentAt(now) : null;
    const ph = L.serpentPhase(t, now);
    const cd = L.serpentCountdown(t, now);
    add('sp.at', [now], [L.serpentDayAt(now), t, ph, L.serpentSwims(ph), L.serpentMarked(ph), cd, L.serpentCountdownWords(cd)]);
  }
  for (const fell of [null, t0.riseAt, t0.riseAt + 60000, t0.soundAt, t0.riseAt - 1, NaN])
    for (const dt of [0, 59_999, 60_000, 74_999, 75_000, 9e5])
      add('sp.phase', [t0, t0.riseAt + dt, fell], L.serpentPhase(t0, t0.riseAt + dt, fell));
  add('sp.phase', [null, 5, null], L.serpentPhase(null, 5));
  for (const d of [0, 1, 2, 3, 10001, -1, 1.5, NaN, 2 ** 53 + 1]) add('sp.isDay', [d], L.isSerpentDay(d));
  for (const dt of [-1, 0, 1000, t0.soundAt - t0.riseAt - 1, t0.soundAt - t0.riseAt, t0.soundAt - t0.riseAt + 14999, t0.soundAt - t0.riseAt + 15000])
    for (const day of [10001, 10002]) add('sp.admits', [day, L.serpentTimes(day).riseAt + dt], [L.serpentAdmits(day, L.serpentTimes(day).riseAt + dt), L.serpentHolds(day, L.serpentTimes(day).riseAt + dt)]);
  for (const ms of [0, 1, 999, 1000, 1001, 59_000, 59_001, 60_000, 247_000, 3_600_000, -5, NaN, Infinity]) add('sp.clock', [ms], L.serpentClock(ms));
  for (const day of [0, 1, 9999, 10001, 123457, -3]) {
    const sx = (rnd() - 0.5) * 2e7, sz = (rnd() - 0.5) * 2e7, ka = Math.floor(rnd() * 2 ** 28), kb = Math.floor(rnd() * 2 ** 28);
    add('sp.rolls', [day, sx, sz, ka, kb], [[0, 1, 5, 7, 8, 9].map((k) => L.serpentRoll(day, k)), L.serpentRiseYaw(day), L.serpentBossOf(day).id,
      L.serpentLaneScore(day, ka, kb), L.serpentAlongAt(day, ka, kb), L.serpentRing(day, sx, sz)]);
  }
  for (const [x, z] of [[0, 0], [-0.4, 0.5], [1.5, -2.5], [123456.49, -7.5], [NaN, 1]]) add('sp.siteKey', [x, z], L.serpentSiteKey(x, z));
  for (const [a, b] of [[[1, 2], [1.2, 2.4]], [[1, 2], [1.6, 2]], [[NaN, 2], [NaN, 2]], [null, [1, 2]]])
    add('sp.sameSite', [a, b], L.sameSerpentSite(a && { sx: a[0], sz: a[1] }, b && { sx: b[0], sz: b[1] }));
  add('sp.bosses', [], [L.SERPENT_BOSSES, L.serpentBossById('nope').id, L.serpentBossById('sethrakul').id]);
  add('sp.lines', [], [L.sightingLine({ near: 'Sentinel', at: '14:32', boss: 'Sethrakul' }), L.risingLine({ near: 'Wayrest', boss: 'Sethrakul', left: '4m 07s' }),
    L.sealLine({ near: 'Alinor', boss: 'Sethrakul', at: '15:00' }), L.soundLine({ near: 'Sentinel', boss: 'Sethrakul' })]);
  for (const [near, top] of [['Sentinel', ['Ama', 'Bel', 'Cor']], ['', ['Ama']], ['X', []], ['Y', ['', 3, 'Bo', 'Cy']], ['Z', null]])
    add('sp.slain', [near, top], L.slainLine({ near, boss: 'Sethrakul', top }));
  add('sp.consts', [], [L.SERPENT_SURFACE_MS, L.SERPENT_DIVE_MS, L.SERPENT_LANE_TRIES, L.SERPENT_SITE_LAW, L.SERPENT_BRAIN_V, L.SERPENT_BRAIN_MIN, HL.SERPENT_EMBERS, L.SERPENT_PHASES]);

  // The body.
  for (const s of [-1, 0, 2, 4, 6.5, 9, 30, 90, 150, 168, 200, NaN]) add('sp.radius', [s], BD.radiusAt(s));
  const legs = [];
  let at = 1000, x = 10, z = -20, yw = 0.3;
  for (let i = 0; i < 9; i++) {
    const arc = rnd() < 0.5;
    const L0 = { k: arc ? 1 : 0, at, x: r2(x), z: r2(z), yw: Math.round(yw * 1e4) / 1e4, v: pick([1, 11, 14, 34]) };
    if (arc) { L0.r = pick([30, 60, 120]); L0.sd = pick([1, -1]); }
    if (i === 5) L0.j = 1;
    legs.push(L0);
    at += Math.round(800 + rnd() * 4000);
    const h = BD.legAt(L0, at);
    x = h.x; z = h.z; yw = h.yw;
  }
  const ts = [0, 999, 1000, 3000, legs[4].at + 10, legs[8].at + 5000, 60000];
  for (const L0 of legs) for (const t of [L0.at - 5, L0.at, L0.at + 2500]) add('sp.legAt', [L0, t], BD.legAt(L0, t));
  for (const t of ts) {
    add('sp.headAt', [legs, t], BD.headAt(legs, t));
    for (const s of [0, 7, 50, 168, 400]) add('sp.spine', [legs, t, s], BD.spinePoint(legs, t, s));
    add('sp.legFrom', [legs, t], [BD.legFrom(legs, t, 0, 11), BD.legFrom(legs, t, 1, 14, 60, -1), BD.legFrom(legs, t, 1, 14, 60, 0)]);
    const f = { legs: legs.map((l) => ({ ...l })) };
    BR.pruneLegs(f, t);
    add('sp.prune', [legs, t], legs.length - f.legs.length);
  }
  add('sp.headAt', [[], 5], BD.headAt([], 5));
  add('sp.spine', [[], 5, 9], BD.spinePoint([], 5, 9));
  const longLegs = Array.from({ length: 30 }, (_, i) => ({ k: 0, at: i * 100, x: 0, z: i, yw: 0, v: 2 }));
  add('sp.prune', [longLegs, 2000], longLegs.length - (() => { const f = { legs: longLegs.map((l) => ({ ...l })) }; BR.pruneLegs(f, 2000); return f.legs.length; })());
  for (const [list, e] of [[legs.slice(0, 4), legs[2]], [legs.slice(0, 4), { ...legs[3], v: 99 }], [legs.slice(0, 4), legs[3]], [[], legs[0]]]) {
    const l = list.map((q) => ({ ...q }));
    add('sp.timeline', [list, e], [BD.onTimeline(l, e, BD.sameLeg), l]);
  }
  const modes = [{ at: 1000, m: 1 }, { at: 3000, m: 2 }, { at: 5000, m: 3 }, { at: 9000, m: 5 }];
  for (const [list, e] of [[modes, { at: 4000, m: 2 }], [modes, { at: 6000, m: 3 }], [modes, { at: 2000, m: 1 }], [modes, { at: 9500, m: 0 }]]) {
    const l = list.map((q) => ({ ...q }));
    add('sp.modeTimeline', [list, e], [BD.onTimeline(l, e, BD.sameMode), l]);
  }
  for (const m of [0, 1, 2, 3, 4, 5, 9]) for (const s of [0, 20, 100]) for (const t of [0, 4321]) add('sp.depthOf', [m, s, t, 1000], BD.depthOf(m, s, t, 1000));
  for (const t of [0, 1000, 1700, 2500, 3000, 3600, 5100, 9000, 10000, 30000]) for (const s of [0, 35])
    add('sp.depthAt', [modes, s, t], [BD.depthAt(modes, s, t), BD.modeAt(modes, t)]);
  add('sp.depthAt', [[], 10, 50], [BD.depthAt([], 10, 50), BD.modeAt([], 50)]);
  const coils = [{ x: 5, z: -3, th: 0.4, at: 2000, off: 0 }, { x: 5, z: -3, th: 0.4, at: 2000, off: 6000 }, { x: 0, z: 0, th: -2, at: 2000, w: 3000 }, { x: 1, z: 1, th: 1, at: 2000, w: 1000, off: 2500 }];
  for (const c of coils) {
    for (const t of [1000, 2500, 3800, 5000, 7000, 9000]) add('sp.coil', [c, t], [BD.coilAngleAt(c, t), BD.coilWeight(c, t)]);
    for (const s of [0, 11, 22, 60, 140, 168]) add('sp.coilPoint', [c, s], BD.coilPoint(c, s));
  }
  add('sp.coil', [null, 5], [null, BD.coilWeight(null, 5)]);
  const bodies = [{ legs, modes, coil: null }, { legs, modes: [{ at: 0, m: 2 }], coil: coils[0] }, { legs: [], modes: [], coil: null }, { legs, modes: [{ at: 0, m: 3 }], coil: coils[2] }];
  for (const b of bodies) for (const t of [2600, 5200, 8000]) {
    const pts = BD.bodyAt(b, t);
    const rp = pts.map((p) => ({ ...p }));
    add('sp.body', [b, t], { pts: rp, any: BD.anyExposed(pts), head: BD.headExposed(b, pts, t), headStun: BD.headExposed(b, pts, t, true),
      near: BD.nearestExposed(pts, pts[3].x + 4, pts[3].z - 2), box: BD.segmentBox(pts, 2, -0.5), boxF: BD.segmentBox(pts, 5, 0, (a, c) => [a * 2, c - 1]) });
  }
  add('sp.bodyConsts', [], [BD.BODY_LEN, BD.RADII, BD.MODE_NAMES, BD.MODES_KEPT, BD.LEGS_KEPT, BD.EXPOSED_M]);

  // The brain's reads.
  add('sp.attacks', [], BR.SERPENT_ATTACK_BY_ID);
  for (const hl of [-1, 0, 1, 2, 3, 4, 5, 1.5, NaN]) add('sp.hull', [hl], [BR.clampHull(hl), BR.refOf(hl)]);
  for (const a of [0, 3.2, -3.2, Math.PI, -Math.PI, 7, -7, 100, NaN]) add('sp.wrapYaw', [a], BR.serpentWrapYaw(a));
  for (const c of [...coils, null]) for (const t of [1000, 2000, 7000]) add('sp.coilHolds', [c, t], BR.coilHolds({ coil: c }, t));
  const players = { a: { share: 10 }, b: { share: 5, retired: true }, c: { share: 0 }, d: { share: 3, retired: false } };
  add('sp.shipsFighting', [{ players }], BR.serpentShipsFighting({ players }));
  for (const p of [{ on: 2 }, { on: -1, hl: 3 }, { hl: -1 }, { hl: 0 }, {}, { on: null, hl: 1 }]) add('sp.onShip', [p], BR.serpentOnShip(p));
  add('sp.brainConsts', [], [BR.ARENA_R, BR.ENGAGE_R, BR.ADMIT_R, BR.FAN_R, BR.CRUISE_V, BR.RAM_V, BR.SERPENT_DRAWN_MS, BR.SHIP_REF, BR.SERPENT_HIT_CAP_X,
    BR.SERPENT_HAND_REF, BR.ZONES, BR.SERPENT_PHASE_AT, BR.SERPENT_SHIELD_MS, BR.SERPENT_PHASE_NAMES, BR.SERPENT_POOL_TICK_MS, BR.ramLen(), BR.ramReach(),
    BR.SPIT_FLIGHT_MS, BR.CRUSH, BR.GRIP, BR.MAEL_R, BR.MAEL_EYE_R, BR.MAEL_PULL, BR.MAEL_SWIRL, BR.MAEL_GRIND, BR.SERPENT_HAND_SHARE]);

  // The blows.
  const boats = [];
  for (let i = 0; i < 6; i++) boats.push({ x: r2((rnd() - 0.5) * 300), z: r2((rnd() - 0.5) * 300), yw: r2(rnd() * 6), hl: pick([4, 9, 14]), hw: pick([1.5, 3, 4.5]) });
  boats.push({ x: 0, z: 0, yw: 0, hl: 5, hw: 2 });
  const atks = [];
  for (let a = 0; a < 9; a++) for (let j = 0; j < 3; j++) {
    const cx = r2((rnd() - 0.5) * 200), cz = r2((rnd() - 0.5) * 200);
    const tg = j === 2 ? [[0, 0]] : [[cx, cz], [r2(cx + (rnd() - 0.5) * 300), r2(cz + (rnd() - 0.5) * 300)]];
    atks.push({ a, at: 10000, x: r2(cx - 20), z: r2(cz + 10), yw: r2(rnd() * 6 - 3), tg });
  }
  atks.push({ a: 0, at: 0, tg: [] }, { a: 1, at: 0, x: 0, z: 0, yw: 0, tg: [[0, 0], [0, 0]] });
  for (const atk of atks) {
    for (const bt of boats) add('sp.meets', [atk, bt, 12000], [ST.shapeMeets(atk, bt, 12000), ST.shapeMeets(atk, bt, 10000), ST.shoveOf(atk, bt)]);
    add('sp.ramHead', [atk], [9999, 10000, 11000, 14400, 14401].map((t) => ST.ramHead(atk, t)));
    add('sp.glob', [atk], [9000, 9099, 9500, 10000, 10001].map((t) => ST.globAt(atk, t)).concat([ST.globAt(atk, 9500, 3)]));
    if (atk.a === 3 && atk.tg.length) {
      const p = ST.poolOf(atk);
      add('sp.pool', [atk], [p, ST.poolBites(p, p.x + 5, p.z, 12000), ST.poolBites(p, p.x + 14, p.z, 12000), ST.poolBites(p, p.x, p.z, 19000), ST.poolBites(p, p.x, p.z, 9999)]);
    }
  }
  for (const n of [0, 1, 2, 3]) add('sp.fleetShare', [n], ST.fleetShare(n));
  const wholes = [{ maxHull: 400, maxSail: 100 }, { maxHull: 37, maxSail: 13 }, { maxHull: 0, maxSail: 0 }];
  for (const key of ['lash', 'ram', 'breach', 'spit', 'roar']) for (const wh of wholes) for (const k of [1, 2 / 3]) {
    const carry = { hull: 0.3, sail: -0.2, crew: 0.45, venom: 0 };
    const h = ST.shipHurt(BR.SERPENT_ATTACK_TABLE[key], wh, k, carry);
    const h2 = ST.shipHurt(BR.SERPENT_ATTACK_TABLE[key], wh, k, null);
    add('sp.hurt', [key, wh, k], [h, carry, h2]);
  }
  for (const wh of wholes) for (const k of [1, 2 / 3]) {
    const carry = { hull: 0.1, sail: 0, crew: 0, venom: 0.4 };
    add('sp.crush', [wh, k], [ST.crushHurt(wh, k, carry), ST.venomHurt(7, k, carry), ST.venomHurt(7, k), carry]);
    for (const dt of [0.25, 1, 3.3]) add('sp.grip', [wh, dt, k], [ST.gripHurt(wh, dt, { hull: 0.5, crew: 0.9 }, k), ST.grindHurt(wh, dt, 0.7, k)]);
  }
  for (const mh of [0, 50, 1000, -5]) add('sp.venomBite', [mh], ST.venomBite(BR.SERPENT_ATTACK_TABLE.spit.pool, mh));
  for (const age of [0, 1, 2.5, 3]) add('sp.shoveLeft', [[4, -2], age], ST.shoveLeft([4, -2], age));
  const mael = { at: 5000, x: 10, z: 20 };
  for (const [px, pz] of [[10, 20], [10, 50], [100, 100], [300, 20], [10, 249], [10, 250.5]]) for (const t of [4000, 5000, 7000, 12000])
    add('sp.mael', [mael, px, pz, t], ST.maelPull(mael, px, pz, t));
  add('sp.mael', [null, 0, 0, 0], ST.maelPull(null, 0, 0, 0));
  add('sp.strikeConsts', [], [ST.SERPENT_PAIR_SHARE, ST.SERPENT_THROW_X, ST.SERPENT_CANVAS_X, ST.SHOVE_S, ST.MAEL_GROW_MS]);

  // The site.
  const N = 32768;
  const lanes = [];
  for (let i = 0; i < 40; i++) {
    const far = i % 4 === 3; // past the Bay
    const ax = Math.floor((rnd() - 0.5) * (far ? 3000 : 900)), ay = Math.floor((rnd() - 0.5) * (far ? 3000 : 900));
    const bx = ax + Math.floor((rnd() - 0.5) * 40), by = ay + Math.floor((rnd() - 0.5) * 40);
    const port = (px, py, j) => ({ px, py, name: pick(['Sentinel', 'Wayrest', '', 'Alinor']), region: pick([0, 17, 20, 64, 70, 99]), road: { x: px + j, y: py - j } });
    lanes.push({ key: `L${i}`, a: port(ax, ay, 1), b: port(bx, by, -1) });
  }
  lanes.push({ key: 'bad', a: { px: 1.5, py: 0, name: 'X', region: 0, road: { x: 0, y: 0 } }, b: { px: 9000, py: 0, name: 'Y', region: 0, road: { x: 0, y: 0 } } });
  const wayOf = (lane) => {
    const p = (q) => ({ x: (q.px + 0.5) * N, z: (499 - q.py + 0.5) * N });
    const a = p(lane.a), b = p(lane.b), m = { x: (a.x + b.x) / 2 + N * 2, z: (a.z + b.z) / 2 };
    const pts = [a, m, b];
    let len = 0;
    for (let i = 1; i < pts.length; i++) len += Math.hypot(pts[i].x - pts[i - 1].x, pts[i].z - pts[i - 1].z);
    return { len, pts };
  };
  const open = (px, py) => (((px * 31 + py * 17) % 7) + 7) % 7 !== 0;
  for (const day of [1, 3, 10001, 10003, 54321]) {
    add('sp.tries', [day, lanes], SI.serpentLaneTries(day, lanes).map((t) => [t.i, t.ends, t.score]));
    add('sp.findSite', [day, lanes], json(SI.findSerpentSite(day, { lanes, wayOf, open })));
  }
  add('sp.findSite', [1, []], SI.findSerpentSite(1, { lanes: [], wayOf, open }));
  for (const [x, z] of [[0, 0], [-1, -1], [N * 3.5, N * -2.2], [1e7, 3e7]]) add('sp.pixel', [x, z], SI.sitePixelOfNative(x, z));
  for (const k of [0, 0.3, 0.5, 1, 2]) add('sp.along', [wayOf(lanes[0]), k], SI.pointAlong(wayOf(lanes[0]), k));
  add('sp.siteOfWord', [7, 1e6, -2e6, 'Off Hegathe'], json(SI.siteOfWord(7, { sx: 1e6, sz: -2e6, pl: 'Off Hegathe' })));
  const ring = L.serpentRing(7, 1e6, -2e6);
  for (const [px, py] of [[30, 560], [Math.floor(ring.cx), Math.floor(ring.cy)], [Math.floor(ring.cx) + 3, Math.floor(ring.cy)], [Math.floor(ring.cx) + 4, Math.floor(ring.cy)]])
    add('sp.inRing', [ring, px, py], [OM.insideSerpentRing(ring, px, py), OM.insideSerpentRing(ring, px, py, 0)]);
  add('sp.inRing', [null, 0, 0], [OM.insideSerpentRing(null, 0, 0), false]);

  // The omen, frame by frame.
  for (const [settle, fellDays, siteless] of [[0, [], -1], [1500, [10001], -1], [0, [], 10001]]) {
    let now = 0;
    const said = [];
    const site = (day) => (day === siteless ? null : SI.siteOfWord(day, { sx: 1e6 + day, sz: -2e6, pl: `Port ${day}` }));
    const fellAt = (day) => (fellDays.includes(day) ? L.serpentTimes(day).riseAt + 60_000 : null);
    const localTime = (m) => `T${m % 1440}`;
    const om = OM.createSerpentOmen({ now: () => now, site, say: (l) => said.push(l), localTime, fellAt, settleMs: settle });
    const steps = [];
    for (const day of [10001, 10003]) {
      const t = L.serpentTimes(day);
      for (const n of [t.omenAt - 10, t.omenAt, t.omenAt + 1000, t.omenAt + 2000, t.riseAt + 5, t.riseAt + 20000, t.riseAt + 70000, t.sealAt + 1, t.soundAt + 1, t.soundAt + 20000])
        steps.push(n);
    }
    const out = [];
    for (const n of steps) {
      now = n;
      said.length = 0;
      const c = om.frame();
      out.push(json([c ? c.phase : null, [...said], om.mapMark(), om.swimming()]));
    }
    add('sp.omen', [settle, fellDays, siteless, steps], out);
  }

  // The hoard, the sounds, the receipt and the claims.
  for (const [seed, lv, e] of [[0, 1, 'dealt'], [12345, 30, 'stood'], [0xffffffff, NaN, 'dealt'], [-7, 0, 'stood'], [99, 2.7, 'x'], [5, -3, 'dealt']])
    add('sp.gold', [seed, lv, e], SP.rollSerpentSpoils(seed, lv, e).gold);
  const boss = L.SERPENT_BOSSES[0];
  add('sp.spoilsText', [], [SP.SERPENT_SPOILS_TEXT.granted(boss), SP.SERPENT_SPOILS_TEXT.recovered, SP.SERPENT_SPOILS_TEXT.kept('Ama', boss), SP.SERPENT_SPOILS_TEXT.kept('', boss),
    SP.SERPENT_SPOILS_KEYS, SP.SERPENT_SPOILS_RECORDS_MAX, SP.serpentSpoilsDay(10001), SP.SERPENT_SPOILS_GOLD_PER_LEVEL, SP.STOOD_GOLD, SP.SERPENT_SPOILS_LEGENDARY, SP.SERPENT_SPOILS_SOURCE]);
  add('sp.sounds', [], [SS.SERPENT_SOUNDS, SS.SERPENT_VOICE_ROWS]);
  const good = { d: 10001, b: 'sethrakul', s: 'acc_12345678', c: 77, x: 'dealt', h: 2, l: 30, i: 1000, e: 1000 + 86400 };
  const rcs = [`l1.${b64(good)}.sig`, `l1.${b64(good)}.`, `l1.${b64({ ...good, m: [1, 2, 3, 4, 1, 6] })}.s`, `l1.${b64({ ...good, m: [1, 2, 3, 4, 2, 6] })}.s`,
    `l1.${b64({ ...good, n: 1 })}.s`, `l1.${b64({ ...good, o: 1 })}.s`, `l1.${b64({ ...good, x: 'stood', h: -1 })}.s`, `l1.${b64({ ...good, h: 5 })}.s`, `l1.${b64({ ...good, h: 1.5 })}.s`,
    `l1.${b64({ ...good, b: 'Seth' })}.s`, `l1.${b64({ ...good, b: '' })}.s`, `l1.${b64({ ...good, d: -1 })}.s`, `l1.${b64({ ...good, l: 1000 })}.s`, `l1.${b64({ ...good, e: 1000 })}.s`,
    `l1.${b64({ ...good, e: 1000 + 7 * 86400 + 1 })}.s`, `l1.${b64({ ...good, s: 'a b' })}.s`, `l1.${b64({ ...good, m: null })}.s`, `l1.${b64({ ...good, x: 'won' })}.s`,
    `y1.${b64(good)}.s`, `l1.${b64(good)}`, 'l1.!!.s', `l1.${b64({ ...good, pad: 'x'.repeat(500) })}.s`, 42, null];
  for (const r of rcs) add('sp.receipt', [r], RC.readSerpentReceipt(r));
  add('sp.receiptConsts', [], [RC.SERPENT_RECEIPT_V, RC.SERPENT_RECEIPT_TTL_S, RC.SERPENT_RECEIPT_MAX, RC.SERPENT_EARNED, RC.SERPENT_RECEIPT_LV_MAX]);
  add('sp.claimText', [], [CL.SERPENT_CLAIM_TEXT.recorded(3, 120, boss), CL.SERPENT_CLAIM_TEXT.recorded(1, 0, boss), CL.SERPENT_CLAIM_TEXT.guest, CL.SERPENT_CLAIM_TEXT.title(), CL.SERPENT_CLAIM_TEXT.aura(),
    CL.SERPENT_HONOUR_KEYS, CL.SERPENT_CLAIM_MENDABLE, CL.SERPENT_CLAIMS_KEY, CL.SERPENT_SETTLED_KEY, CL.SERPENT_SETTLED_MAX, CL.SERPENT_CLAIMS_MAX, CL.SERPENT_CLAIM_RETRY_MS, CL.SERPENT_ME_POLL_MS]);
  for (const a of [{ ok: true, data: {} }, { ok: true, data: { why: 'guest' } }, { ok: false, error: 'renown-character' }, { ok: false, error: 'receipt', why: 'signature' },
    { ok: false, error: 'receipt', why: 'expired' }, { ok: false, error: 'network' }, {}, null])
    add('sp.verdict', [a], CL.serpentClaimVerdict(a));
  for (const r of [{ slain: 3 }, { slain: 0 }, { slain: -1 }, { slain: 1.5 }, {}, null, 'x']) add('sp.record', [r], CL.serpentRecordText(r));

  // The link: the fold, then the link's own keeping.
  const site = { day: 10001, sx: 1_000_123.4, sz: -2_000_456.6 };
  const leg = (at, xx) => ({ k: 0, at, x: xx, z: 0, yw: 0, v: 11 });
  const words = [
    { k: 'hp', h: 5, m: 9 },
    { k: 'st', d: 10001, b: 'sethrakul', sx: site.sx, sz: site.sz, ph: 1, h: 900, m: 1000, legs: [leg(1000, 0)], modes: [{ at: 0, m: 1 }], coil: null, mael: null, atk: null, sh: 0, su: 0, sa: 0, n: 2, op: 1, fell: null, gone: null, bb: 1 },
    { k: 'sw', l: leg(2000, 11), sx: site.sx, sz: site.sz },
    { k: 'sw', l: leg(2000, 11), sx: site.sx, sz: site.sz },
    { k: 'sw', l: leg(1500, 5), sx: site.sx, sz: site.sz },
    { k: 'dv', at: 3000, m: 2, sx: site.sx, sz: site.sz },
    { k: 'dv', at: 3500, m: 2, sx: site.sx, sz: site.sz },
    { k: 'atk', i: 1, a: 3, at: 4000, x: 1, z: 2, yw: 0.5, tg: [[3, 4]], s: 'acc1', sx: site.sx, sz: site.sz },
    { k: 'atk', i: 2, a: 0, at: 4100, x: 1, z: 2, yw: 0.5, tg: [[3, 4]], sx: site.sx, sz: site.sz },
    { k: 'hp', h: 800, m: 1000, sx: site.sx, sz: site.sz },
    { k: 'hp', h: 700, m: 1000, n: 3, sx: site.sx, sz: site.sz },
    { k: 'coil', i: 1, s: 'acc1', x: 5, z: 6, th: 0.3, at: 5000, until: 29000, h: 60, m: 60, sx: site.sx, sz: site.sz },
    { k: 'ch', i: 1, h: 40, sx: site.sx, sz: site.sz },
    { k: 'ch', i: 2, h: 10, sx: site.sx, sz: site.sz },
    { k: 'cb', i: 1, at: 7000, su: 16000, n: 'Ama', sx: site.sx, sz: site.sz },
    { k: 'coil', i: 1, s: 'acc1', x: 5, z: 6, th: 0.3, at: 5000, w: 5200, until: 29000, h: 60, m: 60, sx: site.sx, sz: site.sz },
    { k: 'coil', i: 2, s: 'acc2', x: 5, z: 6, th: 0.3, at: 8000, until: 32000, h: 60, m: 60, off: 9000, sx: site.sx, sz: site.sz },
    { k: 'ph', n: 2, until: 12000, sx: site.sx, sz: site.sz },
    { k: 'coil', i: 3, s: 'acc2', x: 5, z: 6, th: 0.3, at: 8000, until: 32000, h: 60, m: 60, sx: site.sx, sz: site.sz },
    { k: 'cr', i: 3, at: 9000, sx: site.sx, sz: site.sz },
    { k: 'cx', i: 3, at: 9100, sx: site.sx, sz: site.sz },
    { k: 'mael', at: 10000, x: 1, z: 1, sx: site.sx, sz: site.sz },
    { k: 'no', m: 'reload' }, { k: 'no', m: 'reload' }, { k: 'no', m: 'something new' },
    { k: 'at', d: 10001, sx: 5, sz: 6, pl: 'Hegathe' }, { k: 'at', d: 9999, sx: 1, sz: 1, pl: 'Old' },
    { k: 'rcpt', r: rcs[0] }, { k: 'rcpt', r: rcs[1] }, { k: 'rcpt', r: 'bad' },
    { k: 'fell', d: 10003, at: 11000, top: ['X'], n: 1, sx: site.sx, sz: site.sz },
    { k: 'fell', at: 12000, top: ['Ama', 'Bel'], n: 2, sx: site.sx, sz: site.sz },
    { k: 'fell', at: 12500, top: ['Ama'], n: 1, dm: [1, 2, 3, 4, 0, 6], sx: site.sx, sz: site.sz },
    { k: 'fell', d: 10001, at: 12000, top: ['Q'], n: 1, sx: 5, sz: 5 },
    { k: 'gone', at: 20000, sx: site.sx, sz: site.sz },
    { k: 'zz', sx: site.sx, sz: site.sz },
    { k: 'st', d: 10003, b: 'sethrakul', sx: site.sx, sz: site.sz, ph: 1, h: 1, m: 1, legs: [], modes: [], coil: { i: 9, x: 0, z: 0 }, mael: null, atk: null, sh: 0, su: 0, sa: 0, n: 1, op: 0, fell: { at: 1, top: [], n: 0 }, gone: null },
    null,
  ];
  let s = LK.SERPENT_STATE_EMPTY;
  const folds = [];
  for (let i = 0; i < words.length; i++) { s = LK.foldSerpent(s, words[i], 100 + i); folds.push(json(s)); }
  add('sp.fold', [words], folds);
  add('sp.noText', [], LK.SERPENT_NO_TEXT);
  let now = 0;
  const heard = [];
  const lk = LK.createSerpentLink({ now: () => now, say: (l) => heard.push(['say', l]), onFell: (d, f, at) => heard.push(['fell', d, f, at]), onReceipt: (r) => heard.push(['rcpt', r]), site: () => site });
  const steps = [];
  for (let i = 0; i < words.length; i++) {
    now = 500 + i;
    heard.length = 0;
    lk.word(words[i]);
    steps.push(json([[...heard], lk.state(), lk.served(), lk.fellAt(10001, site), lk.fellAt(10003, site), lk.receipt(10001), lk.toldAt(10001)]));
    if (i === words.length - 3) lk.leave();
  }
  add('sp.link', [words, site], steps);
}

console.log(`seaevents: ${write('seaevents.json')} cases`);
