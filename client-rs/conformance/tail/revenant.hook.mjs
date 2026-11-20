// Shared by the revenant fixture: a load hook that opens a private copy of a revenant module (`?tail-open=<names>`
// exports those of its private names; `?tail-cap=1` keeps the rules it registers in `globalThis.__tailCap`), a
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
  if (!m) return r;
  return { ...r, shortCircuit: true, source: String(r.source) + '\\nexport { ' + m[1].split(',').join(', ') + ' };' };
}`;
register('data:text/javascript,' + encodeURIComponent(HOOK));

/** A copy of `systems/revenant/<file>` that also exports `names`. Its module state is its own. */
export const opened = (file, names) => import(src(`systems/revenant/${file}`) + `?tail-open=${names.join(',')}`);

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
