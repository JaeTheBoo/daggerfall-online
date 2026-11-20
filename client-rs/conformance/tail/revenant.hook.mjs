// Shared by the revenant fixture: a load hook that opens a private copy of a revenant module (`?tail-open=<names>`
// exports those of its private names, `&tail-stub=<names>` calls `globalThis.__tailStub` for them; `?tail-cap=1` keeps the rules it registers in `globalThis.__tailCap`), a
// seeded stream, and a `Math.random` stub that records its draws.
import { register } from 'node:module';
import { src } from './enc.mjs';

const HOOK = `export async function load(url, ctx, next) {
  const r = await next(url, ctx);
  if (/[?&]tail-cap=/.test(url)) {
    const s = String(r.source).replace(/register(BlowTakenMod|EntityFold|SilverDoubleVeto)\\('revenant', /g,
      (_, k) => '(globalThis.__tailCap ??= {}).' + k + ' = (0, ');
    return { ...r, shortCircuit: true, source: s };
  }
  const m = /[?&]tail-open=([A-Za-z0-9_,]+)/.exec(url);
  const st = /[?&]tail-stub=([A-Za-z0-9_,]+)/.exec(url);
  if (!m && !st) return r;
  let s = String(r.source);
  for (const name of st ? st[1].split(',') : []) {
    s = s.replace(new RegExp('(?<![\\\\w$]|(?<!\\\\.\\\\.)\\\\.|function )\\\\b' + name + '\\\\(', 'g'), 'globalThis.__tailStub.' + name + '(');
  }
  if (m) s += '\\nexport { ' + m[1].split(',').join(', ') + ' };';
  return { ...r, shortCircuit: true, source: s };
}`;
register('data:text/javascript,' + encodeURIComponent(HOOK));

/** A copy of `systems/revenant/<file>` that also exports `names`, and calls `globalThis.__tailStub[name]` in place
 *  of each of `stubs` (the network, storage and clocks it reads). Its module state is its own. */
export const opened = (file, names, stubs = []) =>
  import(src(`systems/revenant/${file}`) + `?tail-open=${names.join(',')}&tail-stub=${stubs.join(',')}`);
globalThis.__tailStub ??= {};

/** Mulberry32, as `idStream` and the client's seeded draws run it. */
export function mulberry(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** `draw(fn)`: runs `fn` with `Math.random` drawing off one seeded stream, and gives its answer and the draws. */
export function recorder(seed) {
  const next = mulberry(seed);
  return {
    draw(fn) {
      const real = Math.random;
      const d = [];
      Math.random = () => {
        const x = next();
        d.push(x);
        return x;
      };
      try {
        return { r: fn(), d };
      } finally {
        Math.random = real;
      }
    },
  };
}
