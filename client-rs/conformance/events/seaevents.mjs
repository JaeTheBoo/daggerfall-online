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

console.log(`seaevents: ${write('seaevents.json')} cases`);
