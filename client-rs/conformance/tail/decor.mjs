// Housing decor as the JS answers it (crates/dfo-tail/src/decor): the decor law (net/decorLaw.js) on seeded and
// hand-made pieces, and the client's own rules round it (systems/decor/*.js, scenes/decor/). Inputs go through JSON
// first, so the JS reads what the Rust reads.
import { enc, src } from './enc.mjs';

const law = await import(src('net/decorLaw.js'));
const draft = await import(src('systems/decor/decorDraft.js'));
const acts = await import(src('systems/decor/decorActs.js'));
const look = await import(src('systems/decor/decorLook.js'));
const doorways = await import(src('systems/decor/decorDoorways.js'));
const placer = await import(src('systems/decor/decorPlacer.js'));
const doors = await import(src('systems/decor/decorInteriorDoors.js'));
const hotbar = await import(src('systems/decor/decorHotbar.js'));
const favs = await import(src('systems/decor/decorFavourites.js'));
const cat = await import(src('systems/decor/decorCatalogue.js'));
const use = await import(src('systems/decor/decorUse.js'));
const grants = await import(src('systems/decor/decorGrants.js'));
const furnish = await import(src('systems/decor/decorFurnish.js'));
const items = await import(src('systems/decor/decorItems.js'));
const stranded = await import(src('systems/decor/homeStranded.js'));
const tool = await import(src('scenes/decor/decorTool.js'));
const room = await import(src('scenes/decor/decorRoom.js'));
const custom = await import(src('world/customModels.js'));
const court = await import(src('systems/court.js'));
const gold = await import(src('net/realm/realmGoldLaw.js'));

const J = (x) => (x === undefined ? null : JSON.parse(JSON.stringify(x)));
const mulberry = (seed) => () => {
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const R = mulberry(0xdec0);
const pick = (a) => a[Math.floor(R() * a.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const real = (lo, hi) => lo + R() * (hi - lo);

const NAMES = ['Chair', 'chair 2', '  My   Bed ', 'Bed 10', 'Bed 2', 'Candle with base', 'x'.repeat(33), 'bad<b>', 'tab\tname', ' nbsp　', 'Ünïcödé', '😀 smile', '', 7, 'é'.repeat(32), '😀'.repeat(16), '😀'.repeat(17)];
const STATIONS = [...law.DECOR_STATIONS, 'nope', 'constructor', 5, null];
const anyVal = () => pick([null, true, false, 0, -1, 1.5, 'x', '', [], {}, [1, 2, 3], 1e21]);
function item() {
  if (R() < 0.15) return anyVal();
  return {
    t: pick([0, 8, 131, 217, 230, 601, 9999, 10000, -1, 1.5, '5']),
    ...(R() < 0.8 ? { g: pick([null, 2, 3, 8, 14, 63, 64, -1]) } : {}),
    ...(R() < 0.6 ? { m: pick([null, 0, 3, 65535, 65536]) } : {}),
    ...(R() < 0.5 ? { v: pick([null, 1, 255, 256]) } : {}),
    ...(R() < 0.4 ? { a: pick([null, 0, 255, 300]) } : {}),
    ...(R() < 0.4 ? { p: pick([null, 7, 65535, 70000, 2.5]) } : {}),
    ...(R() < 0.3 ? { pv: pick([null, '0123456789abcdef', '0123456789ABCDEF', 'short', 5]) } : {}),
    ...(R() < 0.3 ? { mk: pick([null, 'Maker', ' Maker ', 'M\u0001x', '', 7, 'Q'.repeat(40)]) } : {}),
  };
}
function piece() {
  const p = {};
  if (R() < 0.95) p.id = pick(['abc123', 'A_b-9', '_rest', '', 'x'.repeat(25), 'ok id', 5, 'p' + int(0, 99)]);
  const model = R() < 0.45;
  if (model) p.model = pick([41000, 41116, 9002, 62317, 43010, 1, 999999, 1000000, 0, -5, 2.5]);
  else if (R() < 0.5) p.model = null;
  if (!model || R() < 0.1)
    p.flat = pick([[210, int(0, 30)], [175, 3], [505, 2], [100, int(0, 30)], [200, 11], [99999, 511], [100000, 0], [1, 512], [207, 4], [1, 2, 3], 'flat', null]);
  if (R() < 0.35) p.item = item();
  p.pos = R() < 0.9 ? [real(-60, 60), real(-3, 12), real(-60, 60)] : pick([[0, 0], [300, 0, 0], ['1', 0, 0], null]);
  if (R() < 0.08) p.pos = [real(-300, 300), 0, real(-1, 1)];
  p.rot = R() < 0.9 ? [real(-180, 180), real(-90, 90), real(-180, 180)] : pick([[200, 0, 0], [0, 0], 'rot', null, ['95', 0, 0]]);
  p.scale = R() < 0.9 ? pick([1, real(0.25, 4), 0.25, 4]) : pick([0.2, 5, '1', null]);
  if (R() < 0.3) p.light = R() < 0.8 ? { color: [R(), R(), R()], range: real(1, 30), intensity: real(0.01, 4) } : anyVal();
  if (R() < 0.3) p.storage = pick([true, false, 'yes']);
  p.paid = R() < 0.85 ? pick([0, int(0, 400), 20, 400]) : pick([401, -1, 2.5, '5', null]);
  if (R() < 0.2) p.station = pick(STATIONS);
  if (R() < 0.3) p.name = pick(NAMES);
  if (R() < 0.15) p.hung = pick([true, false, 1]);
  return p;
}
const pieces = [
  ...Array.from({ length: 220 }, piece),
  { id: 'm1', model: 41000, pos: [0, 0, 0], rot: [0, 0, 0], scale: 1, paid: 20 },
  { id: 'f1', flat: [210, 3], pos: [-0.0001, 0.0004, 1.23456], rot: [-0.04, 90.05, 180], scale: 1.23456, paid: 0, light: { color: [1, 0.12345, 0], range: 5.555, intensity: 0.005 } },
  { id: 'own1', flat: [207, 4], item: { t: 131, g: 3 }, pos: [0, 1, 0], rot: [0, 0, 0], scale: 1, paid: 0 },
  { id: 'own2', model: 41000, item: { t: 220, g: 8, m: 2, pv: '0123456789abcdef', mk: 'Maker' }, pos: [0, 1, 0], rot: [0, 0, 0], scale: 1, paid: 0 },
  { id: 'fig', flat: [175, 3], pos: [0, 0, 0], rot: [0, 0, 0], scale: 2, paid: 0 },
  { id: 'hung', flat: [200, 11], pos: [0, 7.9, 47], rot: [10, 0, 0], scale: 1, paid: 40, hung: true },
  { id: 'hungtree', flat: [505, 11], pos: [0, 1, 0], rot: [0, 0, 0], scale: 1, paid: 40, hung: true },
  { id: 'stat', model: 41116, pos: [0, 0, 0], rot: [0, 0, 0], scale: 1, paid: 60, station: 'cooking', name: ' Hearth  one ' },
  { id: 'trophy', flat: [600, 1], item: { t: 601, g: 14, p: 12 }, pos: [0, 1, 0], rot: [0, 0, 0], scale: 1, paid: 0 },
  { id: 'arr', flat: [207, 1], item: { t: 131, g: 3 }, pos: [0, 1, 0], rot: [0, 0, 0], scale: 1, paid: 0 },
  { id: 'cap', flat: [210, 3], pos: [0, 9, 0], rot: [100, 0, 0], scale: 1, paid: 10 },
  { id: 'yfar', model: 43000, pos: [48.0004, 0, 0], rot: [0, 0, 0], scale: 1, paid: 10 },
  { id: 'fromrot', flat: [200, 1], rot: '9', pos: [0, 0, 0], scale: 1, paid: 0 },
  { id: 'armor', flat: [200, 1], item: { t: 100, g: 2 }, pos: [0, 0, 0], rot: [0, 0, 0], scale: 1, paid: 0 },
  null,
  5,
  'piece',
  [],
];

const lawCases = () => {
  const P = pieces.map(J);
  return {
    capOf: [0, -1, 1, 100, 200, 209, 210, 333, 500, 599.9, 600, 1e9, NaN, Infinity, -0, 0.5].map((g) => ({ g: enc(g), out: law.decorCapOf(g) })),
    itemOf: [...P.map((p) => p?.item), ...Array.from({ length: 100 }, () => J(item()))].map((x) => ({ in: x ?? null, out: J(law.decorItemOf(x)) })),
    whatOf: P.map((p) => ({ in: p, out: J(law.decorWhatOf(p)) })),
    lightOf: [...P.map((p) => p?.light), { color: [1, 1, 1], range: 1, intensity: 4 }, { color: [0, 0, 0], range: 30.004, intensity: 1 }, { color: [0, 0.0005, 0.9995], range: 1.005, intensity: 0.004 }].map((x) => ({ in: x ?? null, out: J(law.decorLightOf(x)) })),
    nameOf: [...NAMES, null, false, ['a'], ' ', 'a\u0000b', 'a\u007fb', 'ok>'].map((x) => ({ in: x, out: law.decorNameOf(x) })),
    placeOf: P.map((p) => ({ in: p, out: J(law.decorPlaceOf(p)) })),
    pieceOf: P.map((p) => ({ in: p, out: J(law.decorPieceOf(p)) })),
    yardPlaceOf: P.map((p) => ({ in: p, out: J(law.decorYardPlaceOf(p)) })),
    yardPieceOf: P.map((p) => ({ in: p, out: J(law.decorYardPieceOf(p)) })),
    yardHighOk: [...P, { pos: [0, '8', 0] }, { pos: [0, 8.0001, 0] }, { pos: 'x' }].map((p) => ({ in: p, out: law.decorYardHighOk(p) })),
    preds: P.map((p) => ({
      in: p,
      mount: law.decorIsMount(p),
      trophy: law.decorIsTrophy(p),
      mirrored: law.decorFlatMirrored(p),
      figure: law.decorIsFigure(p),
      drawn: J(law.decorDrawnScale(p)),
      scaleOk: law.decorScaleOk(p),
    })),
    mountFrame: [...P.map((p) => p?.rot), [0, 0, 0], [90, 45, 30], [-180, -90, 180], ['5', 0, 0], { 0: 30, 1: 10 }, null].map((r) => ({ in: r ?? null, out: enc(law.decorMountFrame(r)) })),
    price: Array.from({ length: 150 }, () => [pick([real(0, 3), 0, -1, NaN, Infinity, 1e308, real(0, 0.2)]), pick([1, real(0, 4), 0, NaN, -1])]).map(([r, s]) => ({ r: enc(r), s: enc(s), out: law.decorPrice(r, s) })),
    refund: [0, 1, 2, 3, 399, 400, -2, 2.5, '4', null, 1e17, true].map((p) => ({ in: p, out: law.decorRefund(p) })),
    saleBack: [P.slice(0, 40), [], null, 'x', [{ paid: 5 }, null, { paid: 7 }]].map((x) => ({ in: J(x), out: law.decorSaleBack(J(x)) })),
    rescale: Array.from({ length: 80 }, () => [real(0, 3), pick([0, 20, int(0, 400), -5, 2.5, '7', null]), pick([1, real(0.25, 4)])]).map(([r, p, s]) => ({ r, p, s, out: law.decorRescale(r, p, s) })),
    goldMove: [
      ...Array.from({ length: 300 }, () => {
        const was = pick([null, 0, true, { paid: int(0, 400) }, { paid: int(0, 400), station: pick(STATIONS) }, { paid: '50' }, { paid: -5 }, { paid: 2.5 }, { paid: null }]);
        const now = pick([null, 0, { paid: int(0, 400) }, { paid: int(0, 400), station: pick(STATIONS) }, { paid: 'x' }, { station: 'alchemy' }, { paid: 10, station: ['spells'] }, { paid: 10, station: '__proto__' }]);
        const ledger = pick([undefined, null, int(0, 400), '30', -1, 12.5]);
        return { was, now, ledger };
      }),
      { was: { paid: 100, station: 'alchemy' }, now: { paid: 100, station: 'alchemy' }, ledger: undefined },
    ].map(({ was, now, ledger }) => ({ was: J(was), now: J(now), ledger: ledger ?? null, undef: ledger === undefined, out: enc(law.decorGoldMove(J(was), J(now), ledger === undefined ? undefined : J(ledger))) })),
    mint: Array.from({ length: 8 }, () => {
      const draws = Array.from({ length: 12 }, () => R());
      let i = 0;
      return { draws, out: law.mintDecorId(() => draws[i++]) };
    }),
    baseKeys: [
      ...['m0:0', 'm12:41000', 'm1234:999999', 'm12345:1', 'm01:1', 'm1:0123', 'f0:210.3', 'f9999:99999.999', 'f1:100000.1', 'f1:1.1000', 'f1:01.2', 'intdoor:0', 'intdoor:499', 'intdoor:1000', 'intdoor:01', 'x', '', 'm1:2:3', 'f1:2', 'm-1:2', 'M1:2'],
      5,
      null,
    ].map((k) => ({ in: k, what: J(law.decorBaseWhat(k)), door: law.decorIsDoorKey(k) })),
    baseKeyOf: [[3, 41000, 0], [0, 210, 3], [12, 99999, 511]].map(([a, b, c]) => ({ a, b, c, m: law.decorBaseModelKey(a, b), f: law.decorBaseFlatKey(a, b, c) })),
    hiddenOf: [['m1:2', 'f0:210.3', 'intdoor:3'], ['m1:2', 'm1:2'], ['m2:1', 'm10:1', 'f1:1.1'], [], Array(201).fill('m1:2'), Array.from({ length: 200 }, (_, i) => `m${i}:1`), ['m1:2', 5], 'm1:2', null].map((x) => ({ in: x, out: law.decorHiddenOf(x) })),
    ids: ['a', 'x'.repeat(24), 'x'.repeat(25), 'a b', '_rest', '', 'Ab-_9', 'é'].map((s) => ({ s, id: law.DECOR_ID_RE.test(s), txn: law.DECOR_TXN_RE.test(s.repeat(16)), txn1: law.DECOR_TXN_RE.test(s) })),
    stations: law.DECOR_STATIONS.map((s) => ({ s, fee: law.DECOR_STATION_FEES[s], name: law.DECOR_STATION_NAMES[s], service: law.DECOR_STATION_SERVICES[s] ?? null })),
    keptBack: [...law.DECOR_OWN_KEPT_BACK],
    yardHighWhy: law.DECOR_YARD_HIGH_WHY,
    consts: { cap: law.DECOR_CAP, hall: law.DECOR_HALL_CAP, yardCap: law.DECOR_YARD_CAP, yardPos: law.DECOR_YARD_POS_MAX, yardHigh: law.DECOR_YARD_HIGH, hidden: law.DECOR_HIDDEN_CAP, priceMax: law.DECOR_PRICE_MAX, batch: law.DECOR_BATCH_BYTES },
  };
};

const draftCases = () => {
  const roomOf = () => {
    const out = [];
    for (let i = int(0, 5); i > 0; i--) {
      const p = J(piece());
      if (p && typeof p === 'object' && !Array.isArray(p)) {
        p.id = pick(['a', 'b', 'c', 'd', 'e', 1, 2, null, '']);
        out.push(p);
      }
    }
    return out;
  };
  const cases = Array.from({ length: 50 }, () => {
    const before = roomOf();
    const after = R() < 0.4 ? before.map((p) => (R() < 0.5 ? { ...p, scale: 2, paid: int(0, 400) } : p)).concat(roomOf()) : roomOf();
    return { before: J(before), after: J(after) };
  });
  return {
    delta: cases.map(({ before, after }) => ({ before, after, out: J(draft.decorDelta(before, after)) })),
    parts: cases.map(({ before, after }) => ({ before, after, out: enc(draft.decorDraftParts(before, after)) })),
    text: [0, -1, 1, -1234567, 1234567, NaN, 12.5, -0.0005].map((d) => ({ d: enc(d), out: draft.decorDraftText(d) })),
    hall: [{ pay: 5, back: 3 }, { pay: 0, back: 1500 }, { pay: 1200, back: 0 }, { pay: 0, back: 0 }, null].map((p) => ({ in: p, out: draft.decorHallDraftText(p) })),
    txn: Array.from({ length: 3 }, () => {
      const draws = Array.from({ length: 24 }, () => R());
      let i = 0;
      return { draws, out: draft.mintDecorTxn(() => draws[i++]) };
    }),
  };
};

const actsCases = () => {
  const rows = () =>
    Array.from({ length: int(0, 4) }, () => {
      const r = [pick([0, 20, int(0, 400), 401]), pick([0, int(0, 400)])];
      if (R() < 0.3) r.push(pick([...law.DECOR_STATIONS, 'nope']));
      return r;
    });
  const units = () => Object.fromEntries(Array.from({ length: int(0, 3) }, () => [pick(['a', 'b', 'c']), pick([0, int(1, 500), 119990])]));
  const accounts = (g) => Array.from({ length: 20 }, () => ({ accountGold: g }));
  const funds = (e) => court.totalGoldAmount(e) + Math.max(0, Number(gold.accountOfSave(e, gold.REALM_EMPIRE_ACCOUNT)?.accountGold) || 0);
  const pay = Array.from({ length: 80 }, () => ({ rows: rows(), units: units(), w: pick(['a', 'b', 'z']), purse: pick([0, 100, 100000, 1e6]), bank: pick([null, 0, 50000]) }));
  const big = Object.fromEntries(Array.from({ length: 64 }, (_, i) => [`r${i}`, 1]));
  pay.push({ rows: [[40, 0]], units: big, w: 'new', purse: 1e6, bank: null }, { rows: [[40, 0]], units: big, w: 'r1', purse: 1e6, bank: null }, { rows: [[400, 0, 'enchant']], units: {}, w: 'a', purse: 100, bank: 250000 });
  const entityOf = (c) => ({ sceneDecorPaid: { ...c.units }, items: [], goldPieces: c.purse, ...(c.bank === null ? {} : { bankAccounts: accounts(c.bank) }) });
  return {
    payOf: pay.map(({ rows }) => ({ rows, out: acts.decorPayOf(rows) })),
    payRule: pay.map((c) => {
      const e = entityOf(c);
      const had = funds(e);
      const r = acts.DECOR_RULES.decorPay(e, { w: c.w, p: c.rows });
      return { rows: c.rows, units: c.units, w: c.w, funds: had, out: r, paid: had - funds(e), units_after: e.sceneDecorPaid };
    }),
    backRule: Array.from({ length: 60 }, () => ({ units: units(), w: pick(['a', 'b', 'z']), g: pick([0, 5, 300, 1e6]), s: pick([0, 1]), bank: pick([null, 0]) })).map((c) => {
      const e = entityOf({ ...c, purse: 0 });
      const had = funds(e);
      const r = acts.DECOR_RULES.decorBack(e, { w: c.w, g: c.g, ...(c.s ? { s: c.s } : {}) });
      return { units: c.units, w: c.w, g: c.g, s: c.s, account: c.bank !== null, out: r, given: funds(e) - had, units_after: e.sceneDecorPaid };
    }),
    editPrice: Array.from({ length: 80 }, () => [real(0, 3), J(piece()), pick([1, real(0.25, 4)])])
      .filter(([, p]) => p && typeof p === 'object' && !Array.isArray(p))
      .map(([r, was, s]) => {
        const out = tool.decorEditPrice(r, was, s);
        return { r, was, s, out: enc(out), text: tool.decorEditText(out) };
      }),
  };
};

const lookCases = () => {
  const aims = [
    null,
    { kind: 'roomdoor' },
    { key: 'intdoor:3' },
    { key: 'base:m1:2', holds: true },
    { key: 'base:m1:2' },
    { key: 'container:1' },
    { key: 'exit:1', piece: null },
    { piece: { id: 'a' } },
    { piece: { id: 'a', item: { t: 1 } }, holds: true },
    { piece: { id: 'a', storage: true }, use: 'Who may use: Friends' },
    { piece: { id: 'a', station: 'alchemy' } },
    { piece: { id: 'a', door: true }, mayEdit: true, name: 'Door' },
    { piece: { id: 'a', roomDoor: true } },
    { piece: { id: 'a' }, mayEdit: false },
    { piece: { id: 'a' }, kind: 'structural' },
    { piece: 0, key: 'ladder:1' },
    { key: 5 },
    { key: 'act:3', name: 'Lever' },
  ];
  const named = [null, { title: 'Chest', subs: [1] }, { title: '' }, 'plain', { other: 1 }];
  return {
    aimKind: aims.map((a) => ({ in: a, out: look.decorAimKind(a?.key, a?.piece) })),
    offers: aims.map((a) => ({ in: a, out: look.decorLookOffers(a) })),
    plaque: aims.flatMap((a) => named.map((n) => ({ named: n, aim: a, out: J(look.decorPlaque(n, a)) }))),
    builtIn: [['Table', { baseKey: 'm1:2' }, true], ['', { baseKey: 'm1:2', items: [1] }, true], ['Table', { baseKey: 'm1:2' }, false], [null, null, true], ['T', {}, true]].map(([t, e, ed]) => ({ title: t, entry: e, editing: ed, out: J(look.decorBuiltInPlaque(t, e, ed)) })),
    labels: ['private', 'friends', 'party', 'guild', 'nope', null].map((m) => ({ m, use: look.decorUseLabel(m), rest: look.decorRestLabel(m), next: look.decorUseNext(m) })),
    hall: [3, 2, 1, 0, 7, '2', null].map((r) => ({ r, next: look.decorHallRankNext(r), label: look.decorHallUseLabel(r) })),
    circle: [
      { friends: [{ name: 'Ann' }, { name: '' }, { name: 5 }, null], party: [{ name: 'Me' }, { name: 'Bo' }], name: 'Me' },
      { friends: [], party: [{ name: 'X' }], name: null },
    ].map((s) => ({ in: s, out: look.decorUseCircle({ friends: new Map(s.friends.map((f, i) => [i, f])), party: { members: s.party }, name: s.name }) })),
    press: [
      { kind: 'actions', key: 'decor:a', rows: [1, 2, 3] },
      { kind: 'actions', key: 'decor:a', rows: [] },
      { kind: 'actions', key: 'chest:a', rows: [1] },
      { kind: 'actions', key: 'act:decor:z', rows: [{ id: 'move' }, 2], startUnlit: true },
      { kind: 'menu', key: 'bed:1', rows: [1] },
      { kind: 'actions', key: 'bed:1', rows: [7], extra: { a: 1 } },
      null,
    ].map((f) => ({ in: f, out: J(look.decorPressFrame(f)) })),
    verbKey: ['decor:x', 'shelf:', 'act:decor:1', 'act:2', 'x', 5].map((k) => ({ k, out: look.decorVerbKey(k) })),
  };
};

const geomCases = () => {
  const way = () => ({ center: [real(-10, 10), real(-1, 3), real(-10, 10)], normal: pick([[1, 0, 0], [0, 0, 1], [0, 0, -1], [-1, 0, 0], [Math.SQRT1_2, 0, Math.SQRT1_2]]), width: real(0.6, 3), height: real(1.8, 4) });
  return {
    free: Array.from({ length: 30 }, () => {
      const ws = Array.from({ length: int(0, 4) }, way);
      const ds = Array.from({ length: int(0, 4) }, () => (R() < 0.1 ? [1, 2] : R() < 0.5 && ws.length ? [ws[0].center[0] + real(-2, 2), ws[0].center[1] + real(-2, 2), ws[0].center[2] + real(-2, 2)] : [real(-10, 10), real(-1, 3), real(-10, 10)]));
      const free = doorways.decorDoorwaysFree(ws, ds);
      return { ways: ws, doors: ds, out: free.map((w) => ws.indexOf(w)) };
    }),
    aimed: Array.from({ length: 80 }, () => {
      const ws = Array.from({ length: int(1, 5) }, way);
      const eye = [real(-5, 5), 1.6, real(-5, 5)];
      const t = ws[0];
      const v = [t.center[0] - eye[0], t.center[1] + 1 - eye[1], t.center[2] - eye[2]];
      const l = Math.hypot(...v);
      const dir = R() < 0.6 ? v.map((x) => x / l + real(-0.05, 0.05)) : (() => { const yaw = real(-Math.PI, Math.PI); return [Math.sin(yaw), real(-0.2, 0.2), Math.cos(yaw)]; })();
      const reach = real(2, 15);
      const seenOn = R() < 0.3;
      const best = doorways.decorDoorwayAimed(ws, eye, dir, reach, seenOn ? (_m, d) => d < 6 : null);
      return { ways: ws, eye, dir, reach, seen: seenOn, out: best ? ws.indexOf(best) : null };
    }),
    fit: Array.from({ length: 60 }, () => {
      const w = way();
      const box = R() < 0.1 ? [0, 0, 0, 0, 0, 0] : R() < 0.5 ? [real(-1, 0), real(-0.1, 0), real(-0.2, 0), real(0, 1), real(1.5, 2.5), real(0, 0.2)] : [real(-0.2, 0), real(-0.1, 0), real(-1, 0), real(0, 0.2), real(1.5, 2.5), real(0, 1)];
      const flip = R() < 0.5;
      return { way: w, box, flip, out: enc(doorways.decorDoorFit(w, box, flip)) };
    }),
    quad: Array.from({ length: 10 }, () => {
      const w = way();
      return { way: w, out: enc(doorways.decorDoorwayQuad(w)) };
    }),
    isDoor: [9000, 9004, 9005, 8999, 9001.5, '9001', null].map((m) => ({ m, model: doorways.isDoorModel(m), piece: doorways.decorIsDoor({ model: m }), own: doorways.decorIsDoor({ model: m, item: {} }) })),
    nudge: Array.from({ length: 40 }, () => [pick([real(-7, 7), 0, NaN, Math.PI / 4, -Math.PI / 2]), pick(['left', 'right', 'forward', 'back']), pick([0.05, 0.01])]).map(([y, d, s]) => ({ y: enc(y), d, s, out: enc(placer.decorNudgeStep(y, d, s)) })),
    wall: [[0.3, false], [0, false], [-1, false], [0.06, false], [0.3, true], [NaN, false]].map(([r, d]) => ({ r: enc(r), door: d, out: enc(placer.decorWallOffset(r, { door: d })) })),
    wrap: [0, 180, -180, 190, -190, 540, 360, 359.5, -0, 1e10, NaN, 720.25, -540].map((d) => ({ d: enc(d), out: enc(placer.wrapTurn(d)) })),
    entries: [...pieces.slice(0, 80).map(J), { flat: [200, 3], kind: 'decor' }, { flat: [200, 3], kind: 'own' }, { flat: [200, 3], mount: true }, { flat: ['505', 1] }].map((e) => ({
      in: e,
      sized: placer.decorEntrySized(e),
      hangs: placer.decorHangs(e),
      yard: e && typeof e === 'object' && !Array.isArray(e) ? J(placer.decorYardEntry(e)) : null,
    })),
    hungFoot: Array.from({ length: 30 }, () => {
      const rot = R() < 0.2 ? [real(-180, 180), 90, 0] : [real(-180, 180), pick([0, real(-90, 90)]), real(-180, 180)];
      const size = R() < 0.6 ? { w: real(0.2, 2), h: real(0.2, 2) } : null;
      const radius = real(0, 1);
      const k = pick([1, real(0.25, 4)]);
      return { rot, size, radius, k, out: enc(placer.decorHungFoot({ rot }, size, radius, k)) };
    }),
  };
};

const miscCases = () => {
  const store = (raw) => ({ getItem: () => raw, setItem() {} });
  const saved = (fn, a) => {
    let text = null;
    fn(a, { getItem: () => null, setItem: (_k, v) => (text = v) });
    return text;
  };
  const hotRaw = [null, '', 'nope', '{}', '["m1","f210.3","x",null,"m1234567","f123456.1"]', JSON.stringify(Array.from({ length: 12 }, (_, i) => `m${i}`)), '["f1.1"]'];
  const favRaw = [null, '', '[', '["m1","m1","f2.3",4,"zz"]', '"m1"', '["f12345.12345","f123456.1"]'];
  const doorObjs = [
    { kind: 'door', key: 'door:1' },
    { kind: 'door', key: 'door:1', actionFlag: 0, loadID: null, nextKey: -1 },
    { kind: 'door', key: 'door:1', special: true },
    { kind: 'door', key: 'door:1', sealed: 1 },
    { kind: 'door', key: 'door:1', triggerFlag: 2 },
    { kind: 'door', key: 'door:1', nextKey: 3 },
    { kind: 'door', key: 'exit:1' },
    { kind: 'flat', key: 'door:1' },
    null,
  ];
  const classicOf = (p) => (p && typeof p === 'object' && p.model != null ? custom.classicModelIdOf(p.model) : null);
  const usePieces = [
    ...pieces.slice(0, 80).map(J).filter((p) => p && typeof p === 'object' && !Array.isArray(p)),
    { model: 41001 },
    { model: 41117, station: 'alchemy' },
    { flat: [210, 20] },
    { flat: [210, 1], storage: true },
    { station: 'cooking', storage: true },
    { station: 'cooking' },
  ];
  return {
    hotbar: hotRaw.map((raw) => ({ raw, out: hotbar.loadDecorHotbar(store(raw)) })),
    hotSave: [['m1', null, 'x', 'f2.3'], [], Array(12).fill('m9')].map((slots) => ({ slots, out: saved(hotbar.saveDecorHotbar, slots) })),
    hotId: ['m1', 'm1234567', 'f1.1', 'f1.', 'f.1', 'x', 5].map((k) => ({ k, out: hotbar.decorHotId(k) })),
    favs: favRaw.map((raw) => ({ raw, out: [...favs.loadDecorFavourites(store(raw))] })),
    favToggle: [['["m1","f2.3"]', 'm1'], ['["m1"]', 'f9.9'], ['[]', 'bad'], [null, 'm5']].map(([raw, key]) => {
      let text = raw;
      const st = { getItem: () => text, setItem: (_k, v) => (text = v) };
      const out = [...favs.toggleDecorFavourite(key, st)];
      return { raw, key, out, text: text === raw ? null : text };
    }),
    doorKeys: ['intdoor:0', 'intdoor:499', 'intdoor:500', 'intdoor:', 'intdoor: 7', 'intdoor:0x1f', 'intdoor:-0', 'intdoor:1.5', 'intdoor:abc', 'door:1', 5, null].map((k) => ({ k, index: enc(doors.interiorDoorIndex(k)) })),
    doorList: [['intdoor:1', 'intdoor:1', 'intdoor: 1', 'x', 'intdoor:3', 'intdoor:-0', 'intdoor:0'], 'intdoor:1', null, []].map((l) => ({ in: l, out: doors.interiorDoorKeys(l) })),
    removable: doorObjs.map((o) => ({ in: o, out: doors.isRemovableInteriorDoor(o) })),
    whatKind: [
      ...pieces.slice(0, 80).map(J),
      ...[41000, 41005, 41003, 41800, 41850, 9001, 62317, 42000, 43500, 43999, 44000, 99800, '41005', 41116].map((m) => ({ model: m })),
      ...[[204, 1], [100, 9], [100, 1], [190, 11], [190, 1], [213, 3], [301, 1], [999, 1], ['210', 1]].map((f) => ({ flat: f })),
      null,
    ].map((w) => ({ in: w, out: cat.decorWhatKind(w) })),
    modelKind: [41000, 41002, 41005, 41808, 41803, 41850, 9000, 1, null].map((m) => ({ m, out: cat.modelKind(m) })),
    flatKind: [204, 210, 216, 200, 999, '205'].map((a) => ({ a, out: cat.flatKind(a) })),
    key: [{ model: 41000 }, { model: null, flat: [210, 4] }, { flat: [1, 2] }].map((w) => ({ in: w, out: cat.decorKey(w) })),
    dungeon: [41000, 43999, 44000, 41409, 74229, 99800, 60000, 41000.5, '41000', null, 1, 446, 447, 41600, 41739].map((m) => ({ m, dungeon: cat.isDungeonFurnishing(m), street: cat.isStreetPiece(m) })),
    size: [0, 0.1, 0.5, 1.2499, 1.25, 10, -1, NaN].map((r) => ({ r: enc(r), out: cat.decorSize(r) })),
    from: Object.entries(cat.DECOR_FROM),
    kinds: Object.entries(cat.DECOR_KINDS),
    roomEntries: (() => {
      const E = [
        { key: 'm1', kind: 'furniture' },
        { key: 'm2', kind: 'door' },
        { key: 'm3', kind: 'furniture', hall: true },
        { key: 'm4', kind: 'furniture', guild: 3 },
        { key: 'f5', kind: 'people', nude: true },
        { key: 'f6', kind: 'outdoor', outside: true, inRoom: false },
        { key: 'f7', kind: 'outdoor', outside: true, inRoom: true },
        { key: 'f8', kind: 'nature', outside: true, nature: 502 },
        { key: 'f9', kind: 'nature', outside: true, nature: 504 },
        { key: 'm10', kind: 'mods', from: 'mod' },
        { key: 'm11', kind: 'mods', from: 'modstreet' },
      ];
      const rooms = [null, { hall: true }, { hall: true, yard: true }, { yard: true, natureBase: 502 }, { seat: true }, {}];
      return {
        entries: E,
        cases: rooms.flatMap((r) => [true, false].flatMap((show) => [null, ['m10']].map((mods) => ({ room: r, show, mods, out: cat.decorRoomEntries(E, r, show, mods ? new Set(mods) : null).map((e) => e.key) })))),
      };
    })(),
    filter: (() => {
      const E = Array.from({ length: 40 }, (_, i) => ({ key: `m${i}`, name: pick(['Bed', 'Bed 2', 'Bed 10', 'Chair', 'candle', 'Candle with base', 'Table 3', 'Round lamp']), kind: pick(['bed', 'furniture', 'light', 'decor', 'storage']), storage: R() < 0.3, light: R() < 0.3 ? { range: 3 } : null, r: R() < 0.2 ? null : real(0, 2) }));
      const opts = [{}, { kinds: ['bed', 'light'] }, { kinds: [] }, { text: 'bed' }, { text: '  CANDLE   with ' }, { text: 'lights' }, { size: 'small' }, { size: 'large', sort: 'price' }, { storage: true }, { light: false }, { favourite: ['m1', 'm3', 'm5'] }, { sort: 'name' }, { sort: 'price' }, { kinds: ['furniture'], sort: 'name', text: 'a' }];
      return { entries: E, cases: opts.map((o) => ({ opts: o, out: cat.filterDecor(E, { ...o, favourite: o.favourite ? new Set(o.favourite) : null, radiusOf: (e) => e.r }).map((e) => e.key) })) };
    })(),
    use: usePieces.map((p) => {
      let asked = 0;
      const camps = { usable: () => true, activate: () => {} };
      const yes = use.useDecorPiece(p, camps, () => 0, () => {}, () => (asked++, true));
      const no = use.useDecorPiece(p, camps, () => 0, () => {}, () => false);
      return { in: p, classic: classicOf(p), bed: use.decorBed(p), hearth: use.decorHearth(p), useYes: yes, useNo: no, asked };
    }),
    furnish: [...[217, 221, 233, 235, 245, 246, 696, 699, 700].map((t) => ({ group: 'Furniture', templateIndex: t })), { group: 'Books', templateIndex: 217 }, null].map((it) => ({
      in: it,
      is: furnish.isFurnishing(it),
      kinds: furnish.furnishingKinds(it),
      looks: furnish.furnishingLooks(it, [{ kind: 'bed', key: 'a' }, { kind: 'decor', key: 'b' }, { kind: 'furniture', key: 'c' }]).map((e) => e.key),
    })),
    furnitureGroup: [...furnish.FURNITURE_TEMPLATES],
    lines: [0, 1, 2, 1234].map((n) => ({ n, back: furnish.furnishingBackLine(n), own: items.decorOwnBackLine(n), stranded: stranded.strandedBackLine(n) })),
    delivered: [['Bed'], ['A', 'B'], []].map((names) => ({ names, out: furnish.furnishingDeliveredLine(names) })),
    ownBack: [[{ group: 'Furniture', templateIndex: 217 }, { group: 'Books' }], [], [{ group: 'Books' }, { group: 'Books' }]].map((list) => ({ items: list, out: furnish.ownBackLines(list, items.decorOwnBackLine) })),
    descriptor: [
      { templateIndex: 217, group: 'Furniture' },
      { templateIndex: 100, group: 'Weapons', material: 3, variant: 0, artifact: true, artifactIndexBitfield: 7 },
      { templateIndex: 100, group: 'Weapons', artifact: true, artifactIndexBitfield: 6 },
      { templateIndex: 50, group: 'Paintings', message: 1234 },
      { templateIndex: 601, group: 'UselessItems2', message: 12, variant: 2 },
      { templateIndex: 70, group: 'Books', message: 2.5 },
      { templateIndex: 300, group: 'Nope', provenance: '0123456789abcdef', marked: true, maker: '  Smith ' },
      { templateIndex: 300, group: 'Furniture', provenance: '0123456789abcdef', quality: 4, maker: 'Smith' },
      { templateIndex: 300, group: 'Furniture', provenance: '0123456789abcdef', quality: 3, maker: 'Smith' },
      { templateIndex: 10000, group: 'Furniture' },
      null,
    ].map((it) => ({ in: it, out: J(items.decorDescriptorOf(it)) })),
    neverGroups: [...items.DECOR_OWN_NEVER_GROUPS],
    roomKeys: [[1, 2, false], [-1, 4294967297, true], [3.7, 0, true]].map(([m, b, s]) => ({ m, b, s, out: room.decorListKey(m, b, s) })),
    idOfKey: ['decor:abc', 'decor:', 'base:x', 5].map((k) => ({ k, out: room.decorIdOfKey(k), key: typeof k === 'string' ? room.decorKeyOf(k) : null })),
    aimLine: tool.decorDoorAimLine(3),
  };
};

const grantsCases = async () => {
  const scripts = [
    { data: { storage: ['c1', 'c2', 5], station: ['s1'], bin: ['b1'], use: [{ id: 'c2' }, null, { id: 'zz' }], rest: true } },
    { data: { storage: ['c1'], rest: false } },
    { ok: false },
    { none: true },
  ];
  const out = [];
  for (const s of scripts) {
    const homeDecor = s.none ? null : { use: async () => (s.ok === false ? { ok: false } : { ok: true, data: s.data }) };
    let ask = 0;
    grants.bindDecorHouse({ say: () => {} });
    grants.noteDecorGrants(homeDecor, 7, 99, 'ch');
    const before = { shut: grants.decorStationShut('zz'), open: grants.openOwnChest('c1', false, () => ask++) };
    await new Promise((r) => setTimeout(r, 0));
    const ids = ['c1', 'c2', 'b1', 's1', 'zz', '5'];
    const q = Object.fromEntries(ids.map((id) => [id, { storage: grants.decorMayStorage(id), station: grants.decorMayStation(id), shut: grants.decorStationShut(id), shared: grants.decorIsShared(id) }]));
    const rest = [grants.decorMayRest(7, 99), grants.decorMayRest(7, 98)];
    const open = [grants.openOwnChest('c1', true, () => ask++), grants.openOwnChest('c1', false, () => ask++)];
    grants.noteDecorShared('c1', true);
    grants.noteDecorShared('c2', false);
    const after = { c1: grants.decorIsShared('c1'), c2: grants.decorIsShared('c2') };
    out.push({ script: s, before, q, rest, open, asked: ask, after });
  }
  return out;
};

export async function run() {
  return {
    law: lawCases(),
    draft: draftCases(),
    acts: actsCases(),
    look: lookCases(),
    geom: geomCases(),
    misc: miscCases(),
    grants: await grantsCases(),
  };
}
