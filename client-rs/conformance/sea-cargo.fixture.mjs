// The exchange's goods and the shipwright's yard as the JS runs them (crates/dfo-sea `cargo` and `yard`): tradeGoods.js
// and navalYard.js. Each case is a seeded input and the JS's answer; the Rust tests must give the same answer, number
// for number. Numbers that JSON cannot hold (-0, NaN, Infinity) are written as strings by `enc`.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'sea-cargo');
const src = (p) => new URL(`../../src/${p}`, import.meta.url).href;

const goods = await import(src('systems/naval/tradeGoods.js'));
const yard = await import(src('systems/naval/navalYard.js'));
const { hashKey } = await import(src('systems/naval/harbourBoard.js'));

const enc = (x) => {
  if (typeof x !== 'number') return x;
  if (Number.isNaN(x)) return 'NaN';
  if (x === Infinity) return 'Inf';
  if (x === -Infinity) return '-Inf';
  if (Object.is(x, -0)) return '-0';
  return x;
};
const encAll = (v) =>
  Array.isArray(v)
    ? v.map(encAll)
    : v && typeof v === 'object'
      ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, encAll(x)]))
      : enc(v);

// mulberry32: the inputs' own draw
function rng(seed) {
  let a = seed >>> 0;
  const next = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  return {
    f: (lo, hi) => lo + (hi - lo) * next(),
    i: (lo, hi) => lo + Math.floor((hi - lo + 1) * next()),
    pick: (list) => list[Math.floor(next() * list.length)],
    p: (share) => next() < share,
  };
}
const R = rng(0xca760);
const IDS = [...goods.GOODS.map((g) => g.id), 'crew', 'nope'];

// ── the goods' rows, the hash ──────────────────────────────────────────────────────────────────────────────────────
const tables = {
  rows: goods.GOODS_ROWS,
  goods: goods.GOODS,
  storePrice: yard.STORE_PRICE,
  sailWork: yard.SAIL_WORK,
  yardPrice: yard.YARD_PRICE,
};
const hashes = ['', 'a', '12,34:trade', 'Daggerfall', 'é∑🌊', ...Array.from({ length: 40 }, () => `${R.i(-999, 9999)},${R.i(-999, 9999)}`)].map(
  (s) => [s, hashKey(s)],
);

// ── the exchange ───────────────────────────────────────────────────────────────────────────────────────────────────
const someNum = (lo, hi) => (R.p(0.08) ? R.pick([NaN, -0, lo - 3.5, hi + 7, 2 ** 31, -(2 ** 31) - 1]) : R.f(lo, hi));
function port() {
  const p = { key: R.p(0.03) ? '' : `${R.i(0, 5000)},${R.i(0, 3000)}` };
  const ether = R.p(0.3);
  if (ether) p.ether = true;
  else if (R.p(0.95)) p.crown = R.pick(['Daggerfall', 'Wayrest', 'Sentinel', 'Daggerfall', 'Wayrest', 'Sentinel', 'Orsinium']);
  return p;
}
const ports = [];
for (let i = 0; i < 200; i++) {
  const p = port();
  const [makes, wants] = Object.values(goods.portTrade(p));
  ports.push({
    port: p,
    makes,
    wants,
    crew: goods.crewStandOf(p),
    isle: goods.isleGood(p),
    stands: IDS.map((id) => goods.standOf(p, id)),
  });
}
const prices = [];
for (let i = 0; i < 300; i++) {
  const p = port();
  const id = R.pick(IDS);
  const day = R.p(0.1) ? R.pick([-1, 2 ** 31 - 1, 2 ** 32 + 3, 1.5, NaN]) : R.i(0, 4000);
  prices.push({ port: p, id, day: enc(day), price: encAll(goods.priceOf(p, id, day)) });
}
const boards = [];
for (let i = 0; i < 70; i++) {
  const p = port();
  const day = R.i(0, 4000);
  const dealt = {};
  for (const side of ['bought', 'sold'])
    if (R.p(0.6)) dealt[side] = Object.fromEntries(IDS.filter(() => R.p(0.3)).map((id) => [id, R.p(0.1) ? R.pick([1.7, -4, 99, true]) : R.i(0, 35)]));
  const edge = R.p(0.5) ? someNum(0, 1) : 0;
  const town = R.p(0.5) ? { ask: someNum(0.5, 1.6), pay: someNum(0.4, 1.4) } : null;
  const crew = R.p(0.5);
  boards.push({ port: p, day, dealt, edge: enc(edge), town: encAll(town), crew, rows: encAll(goods.exchangeOf(p, day, dealt, edge, town, crew)) });
}

// ── the goods in a hold ────────────────────────────────────────────────────────────────────────────────────────────
const holds = [];
for (let i = 0; i < 70; i++) {
  const items = Array.from({ length: R.i(0, 7) }, () => {
    if (R.p(0.2)) return { group: 'Weapons', templateIndex: R.i(100, 130), stackCount: R.i(1, 3) };
    const it = goods.mintGood(R.pick(IDS.slice(0, 11)), R.i(-2, 40));
    if (R.p(0.1)) delete it.stackCount;
    return it;
  });
  const id = R.pick(IDS);
  const n = R.p(0.1) ? R.pick([-3, 2.7, NaN]) : R.i(0, 60);
  const before = JSON.parse(JSON.stringify(items));
  const have = goods.goodIn(items, id);
  const weight = goods.goodsWeight(items);
  const took = goods.takeGood(items, id, n);
  holds.push({ items: before, id, n: enc(n), have, weight, took, after: items });
}
const mints = IDS.flatMap((id) => [1, 5, 0, -3, 2.9].map((n) => ({ id, n, item: id === 'crew' || id === 'nope' ? null : goods.mintGood(id, n) })));

// ── the yard ───────────────────────────────────────────────────────────────────────────────────────────────────────
function damage() {
  const maxHull = R.p(0.05) ? 0 : R.i(40, 3000);
  const maxSail = R.p(0.15) ? 0 : R.i(20, 900);
  const maxCrew = R.i(0, 60);
  const part = (whole) => (R.p(0.15) ? whole : R.p(0.1) ? 0 : R.f(0, whole));
  return { hull: part(maxHull), maxHull, sail: part(maxSail), maxSail, crew: R.p(0.5) ? R.i(0, maxCrew) : part(maxCrew), maxCrew };
}
const yards = [];
for (let i = 0; i < 150; i++) {
  const d = damage();
  const barrels = R.p(0.1) ? R.pick([-2, 9, 2.5]) : R.i(0, 4);
  const gold = R.p(0.1) ? R.pick([NaN, -5, 0.9, 1e7]) : R.i(0, 30000);
  const discount = R.p(0.5) ? someNum(0, 0.7) : 0;
  const dt = R.p(0.1) ? R.pick([-1, 0, 1e9]) : R.f(0, 30);
  const crewed = R.p(0.6);
  const crewShare = someNum(0, 1.2);
  const scale = R.p(0.5) ? 1 : someNum(0, 2);
  const budget = R.p(0.4) ? Infinity : someNum(0, 400);
  const free = R.p(0.7);
  const prov = {
    stores: R.p(0.1) ? R.pick([-1, 3.5]) : R.i(0, 20),
    stock: R.p(0.3) ? undefined : R.i(0, 30),
    morale: R.p(0.3) ? null : R.p(0.2) ? 100 : R.f(0, 100),
    crew: d.crew,
    crewed,
    gold,
    grogToday: R.p(0.3),
  };
  yards.push(
    encAll({
      d,
      barrels,
      gold,
      discount,
      dt,
      crewed,
      crewShare,
      scale,
      budget,
      free,
      prov: { ...prov, stock: prov.stock ?? null },
      offer: yard.yardOffer(d, barrels, gold, { discount }),
      all: yard.yardAll(d, barrels, gold, { discount }),
      mend: yard.fieldMend(d, dt, { crewed, crewShare, scale }),
      repair: yard.seaRepair(d, dt, { crewed, crewShare, scale, budget }),
      paid: yard.paidDamage(d, { free }),
      wants: yard.wantsRepair(d),
      work: yard.workToWhole(d),
      stores: yard.storesToWhole(d),
      grog: yard.grogPrice(d.crew),
      provisions: yard.provisionOffer(prov),
    }),
  );
}

mkdirSync(out, { recursive: true });
const write = (file, body) => writeFileSync(join(out, file), JSON.stringify(body));
write('tables.json', tables);
write('exchange.json', { hashes, ports, prices, boards });
write('hold.json', { holds, mints });
write('yard.json', yards);
console.log(
  `sea-cargo: ${hashes.length} hashes, ${ports.length} ports, ${prices.length} prices, ${boards.length} boards, ${holds.length} holds, ${mints.length} mints, ${yards.length} yards`,
);
