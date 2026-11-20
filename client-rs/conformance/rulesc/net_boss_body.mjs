// The body counted (net/bossBody.js) against crates/dfo-rulesc/src/net/boss_body.rs: fixtures/rulesc/net_boss_body.json.
// Each script is a seeded run of strikes, words, heals, lives, tellings and censuses on one fight's records; the
// case holds the ops and every answer and record after each.
import * as B from '../../../src/net/bossBody.js';
import { rulescCases, mulberry32 } from './cases.mjs';
import { netCases } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);

for (const raw of [null, '', 'nope', '{"enforce":true}', '{"enforce":1}', '{"body":{"depth":2,"perS":0.1}}', '{"body":{"depth":11,"perS":0}}', '{"hull":{"depth":0.5}}', '[1]', { enforce: true, hull: { depth: 0, perS: 10 } }, 5, '{"body":null}'])
  add('bodyConfig', [raw], B.bodyConfig(raw));

const r = (x) => Math.round(x * 1000) / 1000;
for (let seed = 1; seed <= 60; seed++) {
  const rnd = mulberry32(seed);
  const line = seed % 3 ? B.BODY_DEFAULT.body : B.BODY_DEFAULT.hull;
  const enforce = seed % 2 === 0;
  const f = { players: { a: { stoodMs: 1200, dealt: 30 }, b: {}, c: null } };
  const ops = [];
  let now = 1000;
  for (let i = 0; i < 40; i++) {
    now += Math.floor(rnd() * 3000);
    const who = ['a', 'b'][Math.floor(rnd() * 2)];
    const p = f.players[who];
    const k = Math.floor(rnd() * 7);
    let out;
    let op;
    if (k === 0) { const s = r(rnd() * 0.6); op = ['struck', who, s, now]; out = B.bodyStruck(p, s, now, line); }
    else if (k === 1) { const c = r(rnd() * 1.2 - 0.1); const o = { enforce, up: r(rnd() * 0.3), hull: seed % 3 === 0 }; op = ['said', who, c, now, o]; out = B.bodySaid(p, c, now, line, o); }
    else if (k === 2) { const s = r(rnd() * 0.5); const o = { enforce, up: 0.1 }; op = ['healed', who, s, now, o]; out = B.bodyHealed(p, s, now, line, o); }
    else if (k === 3) { op = ['life', who, now]; out = B.bodyLife(p, now, line); }
    else if (k === 4) { op = ['tell', who, now, enforce]; out = B.bodyTellOwed(p, now, enforce); }
    else if (k === 5) {
      const bodies = [{ sub: 'a', dead: rnd() < 0.3 }, { sub: 'b', dead: rnd() < 0.3 }, { sub: 'c', dead: false }, { sub: 'z', dead: true }];
      const lives = seed % 5 !== 0;
      op = ['census', bodies, now, enforce, lives]; out = B.bodyCensus(f, bodies, now, line, enforce, { lives });
    } else { op = ['measure', who]; out = B.bodyMeasure(p, (q) => (q.stoodMs ?? 0) >= 1000); }
    ops.push([op, out === undefined ? null : out, JSON.parse(JSON.stringify(f))]);
  }
  add('script', [line, ops], null);
}
add('bodyStruck', [null, 0.5], B.bodyStruck(null, 0.5, 1, B.BODY_DEFAULT.body));
add('bodySaid', ['NaN'], B.bodySaid({}, NaN, 1, B.BODY_DEFAULT.body));
for (const m of [[1, 2, 3, 4, 1, 6], [1, 2, 3, 4, 2, 6], [1, 2, 3, 4, 0], [0, 0, 0, 0, 0, 999999], [0, 0, 0, 0, 0, 1000000], [1.5, 0, 0, 0, 0, 0], null, 'x'])
  add('bodyMeasureValid', [m], B.bodyMeasureValid(m));
const circle = (rad) => (x, z) => x * x + z * z <= rad * rad;
for (const rad of [1, 1.5, 3, 4]) for (const [x, z] of [[0, 0], [1, 1], [2.4, 0], [0, 2.5], [1.06, 1.06], [Infinity, 0]]) for (const m of [1.5, 0.5])
  add('deepIn', [rad, x, z, m], B.deepIn(circle(rad), x, z, m));
for (let seed = 1; seed <= 10; seed++) {
  const rnd = mulberry32(seed + 100);
  const sent = [];
  const say = B.bodySayer((v) => { const ok = rnd() < 0.85; sent.push([v, ok]); return ok; });
  const steps = [];
  let t = 0;
  for (let i = 0; i < 60; i++) {
    t += Math.floor(rnd() * 400);
    const s = rnd() < 0.5 ? r(rnd()) : steps.length ? steps.at(-1)[0] : 0.5;
    steps.push([s, t, say(s, t)]);
  }
  add('sayer', [seed + 100, steps, sent.map((s) => s[1])], sent);
}
console.log(`net_boss_body: ${write('net_boss_body.json')} cases`);
