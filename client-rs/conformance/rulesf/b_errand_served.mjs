// errandServed.js's booking against the Rust (crates/dfo-rulesf systems::revenant::errand_served): the real errandBook
// over a made home session, each errand's answers in turn (at most one wait, 2 s), the asks and the adoption logged.
import { setSpoilHome } from '../../../src/systems/spoilHome.js';
import { errandBook, errandCall } from '../../../src/systems/revenant/errandServed.js';
import { rulesfCases } from './cases.mjs';

const { add, write } = rulesfCases();
const scripts = {
  a: [{ ok: true, s: 'seed1', due: 1440, pl: 'daggerfall', v: 2 }],
  b: [{ why: 'off' }],
  c: [{ why: 'shape' }],
  d: ['none', { ok: true, s: 'x', due: 5 }],
  e: [{ ok: true, s: 3, due: 5 }, { why: 'hello' }],
  f: [{ ok: true, s: 's', due: 5.5 }, { ok: 'yes' }, { why: 'busy' }],
  g: [{ ok: true, s: 's', due: '7' }, { ok: true, s: '', due: -3, v: null }],
  h: ['boom', { ok: true, s: 'q', due: 0, pl: { x: 1200, y: 40 } }],
};
const log = Object.fromEntries(Object.keys(scripts).map((k) => [k, []]));
setSpoilHome({ spoil: () => null,
  errand: async (ask) => {
    const k = ask.r;
    log[k].push(['ask', ask]);
    const next = scripts[k].shift();
    if (next === 'boom') throw new Error('x');
    if (next === 'none') return null;
    return next ?? { why: 'hello' };
  },
});
const answers = Object.fromEntries(Object.keys(scripts).map((k) => [k, structuredClone(scripts[k])]));
for (const k of Object.keys(scripts))
  errandBook(k, { place: k === 'b' ? undefined : `p${k}`, venture: k === 'c' ? undefined : 1 }, (s, due, pl, v) => log[k].push(['adopt', s, due, pl ?? null, v ?? null]));
await new Promise((r) => setTimeout(r, 4500));
for (const k of Object.keys(answers)) add('book', [k, k === 'b' ? null : `p${k}`, k === 'c' ? null : 1, answers[k].map((x) => (x === 'boom' || x === 'none' ? null : x))], log[k]);
const calls = [];
setSpoilHome({ spoil: () => null, errand: (ask) => { calls.push(ask); return Promise.resolve(); } });
errandCall('z9');
add('call', ['z9'], calls);
console.log(`b_errand_served: ${write('b_errand_served.json')} cases`);
setSpoilHome(null);
