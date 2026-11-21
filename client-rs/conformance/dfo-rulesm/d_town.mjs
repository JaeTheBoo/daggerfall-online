// src/systems/town/townEcon.js createTownEcon (prosperityOf, bandOf, exchangeOf, shopFactor) against the Rust
// (crates/dfo-rulesm town_econ). Each case is one host: its towns, seats, raids, shares, lanes and regions, and a
// clock; the real createTownEcon answers every question the case asks of it.
const src = '../../../src/';
const { createTownEcon } = await import(`${src}systems/town/townEcon.js`);
const { rulesmCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesmCases();
const rng = mulberry32(44);
const pick = (a) => a[Math.floor(rng() * a.length)];

const EDICTS = ['market-day', 'festival', 'open-gates', 'levy', 'curfew', 'toString', 'none'];
const seatOf = () => pick([
  null,
  { holder: null },
  { holder: { standing: Math.floor(rng() * 101), edict: pick(EDICTS) } },
  { holder: { standing: pick([NaN, 50, 99.5, -20]), edict: pick(EDICTS) } },
  { holder: { edict: 7 } },
]);
const IDS = [0, 1, 17, 500, 4096, 65535, 0x7fffffff, 4294967295];
const MODES = ['Buy', 'Repair', 'Sell', 'SellMagic', 'Steal', ''];
const QUERIES = [0, 1, 17, 500, 4096, 65535, 2147483647, 4294967295, 4294967296 + 17, -1, -4294967279, 17.9, '17', ' 500 ', null, undefined, NaN, Infinity, 'x', true, [17]];

for (let n = 0; n < 160; n++) {
  const online = rng() < 0.85;
  const towns = {};
  for (const id of IDS) {
    if (rng() < 0.15) continue;
    towns[id] = {
      name: `T${id}`,
      // past the Bay as well: pixels to the width of Tamriel's map, and negative ones
      px: pick([Math.floor(rng() * 1000), Math.floor(rng() * 8192), -Math.floor(rng() * 50)]),
      py: pick([Math.floor(rng() * 500), Math.floor(rng() * 8192), -3]),
      region: Math.floor(rng() * 71),
      type: pick([0, 1, 2, 2, 3, 5, 8, 1.5]),
      seat: seatOf(),
      raided: rng() < 0.2 ? pick([true, 1, 'yes']) : false,
      players: rng() < 0.5 ? pick([0, 3, 12, 31, 100, -4, Infinity, NaN, 7.5]) : undefined,
      lanes: rng() < 0.5 ? pick([0, 1, 2, 3, 4, 9, -1, 1.5]) : undefined,
    };
  }
  const regional = rng() < 0.6 ? Object.fromEntries(Array.from({ length: 71 }, (_, r) => [r, Math.floor(rng() * 101) - 10])) : null;
  const now = pick([0, 1, 86_399_999, 86_400_000, 1.7e12 + Math.floor(rng() * 4e10), 1.8e12 + rng() * 1e9]);
  const byPx = (px, py) => Object.values(towns).find((t) => t.px === px && t.py === py);
  const host = {
    online: () => online,
    townOf: (id) => towns[id] ?? null,
    seatAt: (id) => towns[id]?.seat ?? null,
    seats: () => null,
    raidedAt: (px, py) => byPx(px, py)?.raided ?? false,
    nowMs: () => now,
    players: (id) => towns[id]?.players ?? 0,
    lanesAt: (px, py) => byPx(px, py)?.lanes ?? 0,
  };
  if (regional) host.regional = (r) => regional[r] ?? 0;
  const te = createTownEcon(host);
  const answers = [];
  for (const q of QUERIES) {
    const mode = pick(MODES), sf = pick([1, 0.8, 1.2, 0.5, NaN]);
    answers.push([q === undefined ? null : q, te.prosperityOf(q), te.bandOf(q), te.exchangeOf(q), mode, sf, te.shopFactor({ townMapId: q }, mode, sf)]);
  }
  add('townEcon', [online, towns, regional, now], answers);
}
console.log(`d_town: ${write('d_town.json')} cases`);
