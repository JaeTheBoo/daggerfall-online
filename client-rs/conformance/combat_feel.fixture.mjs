// What a player feels of a fight (src/net/combatFeel.js) with the puppet's lead (src/scenes/puppetLead.js): a scripted
// fight on a fake clock - welcomes, foes frames with moving, wounded and winding-up foes, blows, shots, casts and takes
// sent, harms, loot verdicts, fixes, vitals and round trips heard - with every snapshot and sample set recorded, and the
// lead on its own over owner clocks that wrap. crates/dfo-combat/tests/feel.rs replays the script.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createCombatFeel, spreadOf } from '../../src/net/combatFeel.js';
import { puppetLead } from '../../src/scenes/puppetLead.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'combat', 'feel');
mkdirSync(out, { recursive: true });

function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}

const runs = [];
for (let run = 0; run < 6; run++) {
  const r = rng(100 + run);
  const pick = (xs) => xs[Math.floor(r() * xs.length)];
  let clock = 1000 + run * 7.25;
  let rid = run % 3 === 0 ? null : 'me';
  let pos = run % 2 === 0 ? null : [1, 2, 3];
  const windowMs = run === 5 ? 4000 : 60_000;
  const max = run === 4 ? 16 : 2048;
  const feel = createCombatFeel({ now: () => clock, rid: () => rid, pos: () => pos, windowMs, max });
  const foes = Array.from({ length: 6 }, (_, i) => ({ i, h: 100, f: [i * 2, 0, i], moving: false, wn: 0 }));
  let tm = Math.floor(r() * 16_777_216);
  const steps = [];
  for (let k = 0; k < 500; k++) {
    // the even runs fight close: small steps, so a drop chooses among blows a round trip apart
    clock += run % 2 === 0 ? pick([0, 1, 7, 16.6, 25, 33, 41]) : pick([0, 1, 16.6, 33, 50, 120, 250, 700, 1600, 5200]);
    if (r() < 0.02) rid = pick([null, 'me', 'other']);
    if (r() < 0.02) pos = pick([null, [0, 0, 0], [5, 1, -2]]);
    const roll = r();
    let call;
    if (roll < 0.03) call = ['heard', { t: 'welcome', foes: r() < 0.6, rt: pick([1, 0, undefined]) }];
    else if (roll < 0.3) {
      tm = (tm + Math.floor(r() * 400)) % 16_777_216;
      const recs = [];
      for (const f of foes) {
        if (r() < 0.4) continue;
        if (r() < 0.3) f.moving = !f.moving;
        if (f.moving) f.f = [f.f[0] + (r() - 0.3) * 2, f.f[1], f.f[2] + (r() - 0.5) * 2];
        if (r() < 0.05) f.f = [f.f[0] + 6, f.f[1], f.f[2]];
        if (r() < 0.3) f.h = Math.max(0, f.h - Math.floor(r() * 30));
        const rec = { i: f.i, f: [...f.f] };
        if (r() < 0.8) rec.h = f.h;
        if (f.moving) rec.m = 1;
        if (f.h === 0 && r() < 0.5) rec.d = 1;
        if (r() < 0.4) rec.g = pick(['me', 'other']);
        if (r() < 0.25) { rec.wk = pick([0, 1, 32, 33]); rec.wl = pick([200, 450, NaN]); rec.wn = r() < 0.5 ? f.wn : ++f.wn; }
        if (r() < 0.02) rec.f = [1, 'x', 2];
        recs.push(rec);
      }
      const data = { f: recs.filter((x) => x.i < 4), x: recs.filter((x) => x.i >= 4).map((x) => ({ ...x, i: x.i - 4 })) };
      if (r() < 0.7) data.tm = tm;
      call = r() < 0.5 ? ['heard', { t: 'foes', data }] : ['foesFrame', data];
    } else if (roll < 0.42) call = ['said', { t: 'hit', i: Math.floor(r() * 4), ...(r() < 0.3 ? { xs: 1 } : {}) }];
    else if (roll < 0.47) call = ['said', { t: pick(['shot', 'cast']), n: k }];
    else if (roll < 0.52) call = ['said', { t: 'claim', w: { q: [{ id: `c${Math.floor(r() * 20)}` }], ...(r() < 0.3 ? { bq: [{ id: `b${k}` }, { id: 3 }] } : {}) } }];
    else if (roll < 0.58) call = ['blowLanded', Math.floor(r() * 4), r() < 0.3, pick(['melee', 'arrow', 'spell'])];
    else if (roll < 0.66) call = ['heard', { t: 'harm', i: Math.floor(r() * 4), ...(r() < 0.3 ? { xs: 1 } : {}), ...(r() < 0.2 ? { k: 'arrow' } : {}), ...(r() < 0.1 ? { sp: 3 } : {}) }];
    else if (roll < 0.71) call = ['heard', { t: 'loot', l: [{ y: [[`c${Math.floor(r() * 20)}`, pick([1, 0, -1])], [`b${k - 1}`, 2]] }] }];
    else if (roll < 0.74) call = ['heard', { t: 'fix', p: [r() * 4, 0, r() * 4] }];
    else if (roll < 0.78) call = ['heard', { t: 'vit', c: pick([0, 5, 12.5]), ...(r() < 0.1 ? { d: 1 } : {}) }];
    else if (roll < 0.82) call = ['due'];
    else if (roll < 0.86) call = ['heard', { t: 'rt', n: pick([1, 2, 3, 4, 5]) }];
    else if (roll < 0.88) call = ['roundTrip', pick([20, 85.5, 300])];
    else if (roll < 0.95) call = ['frame', pick([0, 8, 16.7, 999, 1000, 1200])];
    else if (roll < 0.97) call = ['samples'];
    else if (roll < 0.98) call = ['reset'];
    else call = ['snapshot'];
    const [name, ...args] = call;
    const res = feel[name](...args);
    steps.push({ at: clock, rid, pos, call, res: res ?? null, served: feel.served, fighting: feel.fighting(), counts: k % 5 === 0 ? feel.counts : null });
  }
  runs.push({ start: 1000 + run * 7.25, windowMs, max, steps, end: feel.snapshot() });
}

// a close fight scripted outright: blows on one foe every 10 ms, a round trip of 300 ms, a drop every 90 ms - each
// drop answers the newest blow sent more than 0.8 of a round trip before it
{
  let clock = 50;
  const feel = createCombatFeel({ now: () => clock, rid: () => 'me', pos: () => null });
  const steps = [];
  const go = (call) => {
    const [name, ...args] = call;
    const res = feel[name](...args);
    steps.push({ at: clock, rid: 'me', pos: null, call, res: res ?? null, served: feel.served, fighting: feel.fighting(), counts: feel.counts });
  };
  go(['heard', { t: 'welcome', foes: true, rt: 1 }]);
  go(['roundTrip', 300]);
  let h = 1000;
  for (let k = 0; k < 120; k++) {
    clock += 10;
    go(['said', { t: 'hit', i: 0 }]);
    if (k % 9 === 8) go(['heard', { t: 'foes', data: { f: [{ i: 0, h: (h -= 7) }] } }]);
    if (k % 40 === 39) go(['roundTrip', 300 + k]);
  }
  go(['snapshot']);
  runs.push({ start: 50, windowMs: 60_000, max: 2048, steps, end: feel.snapshot() });
}

// the lead alone, over owner clocks that wrap and stand still
const leads = [];
for (let n = 0; n < 40; n++) {
  const r = rng(500 + n);
  const p = { moving: false, tm: null };
  let t = [r() * 10, r(), r() * 10], now = r() * 5, tm = n % 2 ? 16_777_000 : null;
  const steps = [];
  for (let k = 0; k < 120; k++) {
    now += [0, 0.016, 0.05, 0.2, 0.4, 1.5][Math.floor(r() * 6)];
    if (r() < 0.6) t = [t[0] + (r() - 0.4) * 3, t[1] + (r() < 0.1 ? 1 : 0), t[2] + (r() - 0.5) * 3];
    if (r() < 0.2) p.moving = !p.moving;
    if (tm != null && r() < 0.8) tm = (tm + Math.floor(r() * 500)) % 16_777_216;
    p.tm = r() < 0.1 ? null : tm;
    const led = puppetLead(p, t, now);
    steps.push({ t: [...t], now, moving: p.moving, tm: p.tm, led: [...led] });
  }
  leads.push(steps);
}

const spreads = [[], [5], [3, 1, 2], [-0.005, -0.015, 0.004999, 1e-9], Array.from({ length: 101 }, (_, i) => (i * 37) % 101 - 50.125)].map((v) => ({ v, out: spreadOf(v) }));

const exact = (_k, v) => (typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? (Object.is(v, -0) ? '-0' : String(v)) : v);
writeFileSync(join(out, 'feel.json'), JSON.stringify({ runs, leads, spreads }, exact));
