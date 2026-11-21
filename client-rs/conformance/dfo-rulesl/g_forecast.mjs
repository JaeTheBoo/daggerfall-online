// src/scenes/overworldForecastHost.js wayAhead against the Rust (crates/dfo-rulesl route_ahead): fixtures/dfo-rulesl/
// g_forecast.json. Made-up routes (a town's street, a rejoin, legs with road curves), each stretch's pace by what it is
// (`of`: a street, the join, a leg), some at sea, some with none.
const src = '../../../src/';
const { wayAhead } = await import(`${src}scenes/overworldForecastHost.js`);
const { ruleslCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleslCases();
const rng = mulberry32(67);
const pick = (a) => a[Math.floor(rng() * a.length)];
const pt = () => [Math.round(rng() * 1e6) / 8, Math.round(rng() * 1e6) / 8];

for (let k = 0; k < 200; k++) {
  const me = { x: pt()[0], z: pt()[1] };
  const route = rng() < 0.05 ? null : {
    street: rng() < 0.5 ? { pts: Array.from({ length: Math.floor(rng() * 4) }, () => ({ x: pt()[0], z: pt()[1] })) } : null,
    join: rng() < 0.5 ? { x: pt()[0], z: pt()[1] } : null,
    legs: rng() < 0.8 ? Array.from({ length: 1 + Math.floor(rng() * 4) }, () => ({})) : undefined,
    i: rng() < 0.8 ? Math.floor(rng() * 3) - 1 : undefined,
  };
  const natives = Array.from({ length: Math.floor(rng() * 5) }, () => {
    const p = pt();
    if (rng() < 0.4) p.via = Array.from({ length: 1 + Math.floor(rng() * 2) }, pt);
    return p;
  });
  const seg = pick([0, 1, 2, -1, 1.7]);
  // a pace for each `of`: a street, the join, a leg's number
  const paces = {};
  for (const key of ['street', 'join', '-1', '0', '1', '2', '3'])
    paces[key] = rng() < 0.15 ? null : { fwd: pick([3, 5.5, 12]), rate: pick([1, 2, 48]), sea: rng() < 0.15 };
  const sea = rng() < 0.2;
  const trip = { natives, plan: { summary: { name: 'Daggerfall' } } };
  add('wayAhead', [me, route, seg, natives.map((n) => ({ p: [n[0], n[1]], via: n.via ?? null })), paces, sea], wayAhead(me, trip, route, seg, (of) => paces[String(of)] ?? null, sea));
}
console.log(`g_forecast: ${write('g_forecast.json')} cases`);
