// The Captain page's contracts and charts, against the Rust (crates/dfo-rulesn office_page): the real harbour office's
// pageContracts and pageCharts over a ledger that holds random contracts (every kind, terms out and running, purses
// whole and broken) and random charts, at a random clock.
await import('../../../test/modsOff.js');
const { createHarbourOffice } = await import('../../../src/scenes/harbourOffice.js');
const { rulesnCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesnCases();
const rng = mulberry32(8813);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const int = (a, b) => a + Math.floor(rng() * (b - a + 1));
const maybe = (o, k, p, v) => {
  if (rng() < p) o[k] = v;
};

function contract() {
  const c = { id: `c${int(0, 9)}`, kind: pick(['bounty', 'hunt', 'delivery', 'salvage', 'survey', 'raid']), title: pick(['Hunt the Maw', 'Carry wine', 7]) };
  maybe(c, 'words', 0.8, 'Words.');
  maybe(c, 'until', 0.95, pick([int(0, 20000), 1440 * 3, 1440 * 2 + 60, 59.5, 1500]));
  maybe(c, 'pay', 0.9, pick([100, 1250.5, 0, -0.4, 1234567, 99.5]));
  maybe(c, 'need', 0.8, int(1, 5));
  maybe(c, 'done', 0.6, pick([0, 1, 2, 2.7, '3']));
  maybe(c, 'to', 0.5, pick([{ name: 'Wayrest' }, { key: 'x' }, null]));
  maybe(c, 'where', 0.5, pick(['off Wayrest', null, 4]));
  return c;
}
const chart = () => ({ id: pick(['chart:12', 'chart:', 'cache:3', 'x']), words: rng() < 0.9 ? pick(['off the Isle', 'near Daggerfall']) : undefined });

for (let k = 0; k < 400; k++) {
  const contracts = Array.from({ length: int(0, 4) }, contract);
  const charts = Array.from({ length: int(0, 3) }, chart);
  const clock = pick([0, 100, 1440, 5000.7, 20000, NaN, -30, '77']);
  const ledger = { contracts: () => contracts, charts: () => charts };
  const office = createHarbourOffice({ ledger, now: () => clock });
  add('page', [contracts, charts, clock], [office.pageContracts(), office.pageCharts()]);
}
console.log(`dfo-rulesn m_office: ${write('m_office.json')} cases`);
