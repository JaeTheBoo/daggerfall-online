// src/systems/wind/wind.js createWindModel, frontFactor and gustEnvelope against the Rust (crates/dfo-rulesl wind_model):
// fixtures/dfo-rulesl/a_wind.json. A run is a seed and a list of steps (tick, arrive, jump); after each step the
// model's reads are written.
const src = '../../../src/';
const { createWindModel, frontFactor, gustEnvelope } = await import(`${src}systems/wind/wind.js`);
const { ruleslCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleslCases();
const rng = mulberry32(61);
const pick = (a) => a[Math.floor(rng() * a.length)];

for (const lead of [180, 6, 1])
  for (let s = -400; s <= 400; s += 7.5) add('frontFactor', [s, lead], frontFactor(s, lead));
for (const st of [-1, 0, 0.13, 0.5, 0.99, 1, 2, NaN])
  for (let t = -30; t < 200; t += 3.3) add('gustEnvelope', [st, t], gustEnvelope(st, t));

const words = ['sunny', 'cloudy', 'overcast', 'fog', 'rain', 'snow', 'thunder', 'sandstorm', 'ashfall', 'odd'];
const reads = (m, tsec) => [m.strength(), m.frontProgress(), m.arrival(), m.inLead(), m.heading(), m.vector(), m.gust(tsec), m.leadMinutes()];
for (let run = 0; run < 60; run++) {
  const seed = pick([7, 1, 0, 12345, 2 ** 31, -3, 0.5]);
  const m = createWindModel({ seed });
  let t = Math.floor(rng() * 2000000);
  const steps = [];
  const out = [];
  for (let k = 0; k < 40; k++) {
    const r = rng();
    let step;
    if (r < 0.08) step = ['arrive'];
    else if (r < 0.13) step = ['jump'];
    else {
      t += pick([0, 1, 15, 60, 179, 200, 400, 1440, 3000]) + rng();
      step = ['tick', t, pick(words), rng() < 0.3 ? pick(words) : null, pick([0, 0, 0.4, 2, -1, NaN])];
    }
    steps.push(step);
    if (step[0] === 'arrive') m.arrive();
    else if (step[0] === 'jump') m.jump();
    else m.tick(step[1], step[2], step[3] ?? step[2], step[4]);
    out.push(reads(m, k * 1.7));
  }
  add('windRun', [seed, steps], out);
}
console.log(`a_wind: ${write('a_wind.json')} cases`);
