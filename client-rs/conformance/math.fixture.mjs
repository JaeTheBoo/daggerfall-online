// The math the player motor calls, as V8 answers it: a seeded stream of inputs per function and generator, recorded as
// one digest per block of outputs, and every edge input with its output in full. crates/dfo-motor/tests/math.rs draws
// the same inputs and must land on the same bits. Inputs come from xorshift128 so the Rust side can draw them too.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'math');

export const BLOCK = 1 << 16;
export const BLOCKS = 16; // a million draws per function and generator

const buf = new DataView(new ArrayBuffer(8));
const fromBits = (hi, lo) => (buf.setUint32(0, hi), buf.setUint32(4, lo), buf.getFloat64(0));
const hex = (x) => {
  buf.setFloat64(0, x);
  return buf.getUint32(0).toString(16).padStart(8, '0') + buf.getUint32(4).toString(16).padStart(8, '0');
};

/** xorshift128, 32-bit words; seeded per stream. */
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123 ^ Math.imul(seed, 0x9e3779b9);
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return d >>> 0;
  };
}

/** One input: a raw bit pattern (any exponent, subnormals, NaN, Infinity), or a number of [-r, r). */
const gens = {
  bits: (n) => fromBits(n(), n()),
  unit: (n) => (fromBits(0x3ff00000 | (n() & 0xfffff), n()) - 1.5) * 2,
  r8: (n) => (fromBits(0x3ff00000 | (n() & 0xfffff), n()) - 1.5) * 16,
  r1e3: (n) => (fromBits(0x3ff00000 | (n() & 0xfffff), n()) - 1.5) * 2000,
  r1e9: (n) => (fromBits(0x3ff00000 | (n() & 0xfffff), n()) - 1.5) * 2e9,
  // exponents of 2^-60 .. 2^60, either sign
  wide: (n) => { const e = n() % 121; const s = n() & 1 ? 0x80000000 : 0; return fromBits(s | ((e + 963) << 20) | (n() & 0xfffff), n()); },
};

const sq = (x) => x ** 2;
// the functions and how many arguments each takes
export const FNS = {
  sin: [1, Math.sin], cos: [1, Math.cos], tan: [1, Math.tan], exp: [1, Math.exp],
  atan2: [2, Math.atan2], sq: [1, sq],
  hypot2: [2, (a, b) => Math.hypot(a, b)], hypot3: [3, (a, b, c) => Math.hypot(a, b, c)],
  sqrt: [1, Math.sqrt], min: [2, (a, b) => Math.min(a, b)], max: [2, (a, b) => Math.max(a, b)], floor: [1, Math.floor], ceil: [1, Math.ceil],
  atan: [1, Math.atan], asin: [1, Math.asin],
};

const EDGE_HEX = [
  '0000000000000000', '8000000000000000', '0000000000000001', '8000000000000001', '000fffffffffffff', '800fffffffffffff',
  '0010000000000000', '8010000000000000', '7fefffffffffffff', 'ffefffffffffffff', '7ff0000000000000', 'fff0000000000000',
  '7ff8000000000000', '3ff0000000000000', 'bff0000000000000', '3fe0000000000000', '4000000000000000', '3ff921fb54442d18',
  '400921fb54442d18', '401921fb54442d18', 'c00921fb54442d18', '3fe921fb54442d18', '4415af1d78b58c40', '3e40000000000000',
  '3e50000000000000', '3cb0000000000000', '7fe0000000000000', '40862e42fefa39ef', '40862e42fefa39f0', 'c0874910d52d3051',
  'c0874910d52d3052', '3feffffffffffffe', '3ff0000000000001', '4120000000000000', '41d0000000000000', '432fffffffffffff',
  '4330000000000000', '3ff8000000000000', 'bfe0000000000000', '4024000000000000', '5fe0000000000000', '1ff0000000000000',
];
const edges = EDGE_HEX.map((h) => fromBits(parseInt(h.slice(0, 8), 16), parseInt(h.slice(8), 16)));

/** FNV-1a over an output's two words, twice with different primes: one block's digest. */
export function digest(values) {
  let h1 = 0x811c9dc5, h2 = 0x01000193;
  for (const v of values) {
    let hi, lo;
    if (Number.isNaN(v)) { hi = 0x7ff80000; lo = 0; } else { buf.setFloat64(0, v); hi = buf.getUint32(0); lo = buf.getUint32(4); }
    for (const w of [hi, lo]) {
      h1 = Math.imul(h1 ^ w, 0x01000193) >>> 0;
      h2 = Math.imul(h2 ^ w, 0x5bd1e995) >>> 0;
      h2 = (h2 ^ (h2 >>> 15)) >>> 0;
    }
  }
  return h1.toString(16).padStart(8, '0') + h2.toString(16).padStart(8, '0');
}

const blocks = {};
let seed = 1;
for (const [name, [arity, fn]] of Object.entries(FNS)) {
  blocks[name] = {};
  for (const [g, gen] of Object.entries(gens)) {
    const n = rng(seed++);
    const ds = [];
    const outs = new Array(BLOCK);
    for (let b = 0; b < BLOCKS; b++) {
      for (let i = 0; i < BLOCK; i++) {
        const x = gen(n);
        outs[i] = arity === 1 ? fn(x) : arity === 2 ? fn(x, gen(n)) : fn(x, gen(n), gen(n));
      }
      ds.push(digest(outs));
    }
    blocks[name][g] = ds;
  }
}

// every edge with every third edge for two arguments; three arguments take the edges as (e, e2, e3) rotated
const edgeOut = {};
for (const [name, [arity, fn]] of Object.entries(FNS)) {
  const rows = [];
  if (arity === 1) for (const x of edges) rows.push([hex(x), hex(fn(x))]);
  else if (arity === 2) for (const x of edges) for (let j = 0; j < edges.length; j += 3) rows.push([hex(x), hex(edges[j]), hex(fn(x, edges[j]))]);
  else for (let i = 0; i < edges.length; i++) for (let j = 0; j < edges.length; j += 3) {
    const x = edges[i], y = edges[j], z = edges[(i + j) % edges.length];
    rows.push([hex(x), hex(y), hex(z), hex(fn(x, y, z))]);
  }
  edgeOut[name] = rows;
}

mkdirSync(out, { recursive: true });
writeFileSync(join(out, 'math.json'), JSON.stringify({ block: BLOCK, blocks: BLOCKS, digests: blocks, edges: edgeOut }));
