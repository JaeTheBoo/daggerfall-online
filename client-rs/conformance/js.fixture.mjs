// The shared JS semantics (crates/dfo-js): Node's own answers for number printing, Math.round, ToInt32/ToUint32,
// Math.imul/max/min/acos, hash32, trim, string length and order, and Array.prototype.sort with a comparator.
// Writes fixtures/js/cases.json. Numbers travel as float64 bit patterns (hex), so -0 and NaN survive the JSON.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { hash32 } from '../../src/world/blockHash.js';

const out = join(dirname(fileURLToPath(import.meta.url)), 'fixtures', 'js');
mkdirSync(out, { recursive: true });

const f64 = new Float64Array(1);
const u64 = new BigUint64Array(f64.buffer);
const bits = (x) => ((f64[0] = x), u64[0].toString(16).padStart(16, '0'));
const fromBits = (h) => ((u64[0] = BigInt('0x' + h)), f64[0]);

function mulberry32(a) {
  return () => {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const rng = mulberry32(20261120);

const nums = [
  0, -0, NaN, Infinity, -Infinity, 1, -1, 0.5, -0.5, 1.5, 2.5, -2.5, -0.4, 0.49999999999999994, -0.49999999999999994,
  1e21, 1e-7, 1.5e-7, 1e-6, 123.456, 1 / 3, -1 / 3, 1e20, 123456789012345680000, 1.5e22, 5e-324, 1.7976931348623157e308,
  2 ** 31, 2 ** 31 - 1, -(2 ** 31), 2 ** 32, 2 ** 32 + 1, 4294967296.5, -4294967297, 2 ** 53, 2 ** 53 + 2, 4503599627370497,
  -4503599627370497, 0.1, 0.2, 0.1 + 0.2, 100, 1e300, -1e-300, 0.000001234, 12345.678e10, 1.25, -1.25,
];
// halfway cases: two shortest digit strings lie equally near (V8 takes the even one, Rust's `{:e}` the larger)
nums.push(8943942785263.0625, 81228434767872.625, 1069646572683264.25, 15699967737856.3125, 114706362662912.625);
for (let i = 0; i < 200; i++) nums.push(Math.floor(rng() * 2 ** (40 + (i % 12))) + Math.floor(rng() * 16) / 16);
for (let i = 0; i < 300; i++) {
  // a random double from random bits, and a random "game-sized" number
  const hi = Math.floor(rng() * 2 ** 32) >>> 0;
  const lo = Math.floor(rng() * 2 ** 32) >>> 0;
  nums.push(fromBits(hi.toString(16).padStart(8, '0') + lo.toString(16).padStart(8, '0')));
  nums.push((rng() - 0.5) * 10 ** Math.floor(rng() * 12 - 4));
  nums.push(Math.floor((rng() - 0.5) * 2000) / 2);
}
const acosIn = [-1, 1, 0, -0, 0.5, -0.5, 0.9999999, -0.9999999, 1.0000001, NaN, 1e-300, 0.25, -0.75];
for (let i = 0; i < 400; i++) acosIn.push(rng() * 2 - 1);
const pairs = [];
for (let i = 0; i < 400; i++) {
  const a = nums[Math.floor(rng() * nums.length)];
  const b = rng() < 0.2 ? a : rng() < 0.2 ? -a : nums[Math.floor(rng() * nums.length)];
  pairs.push([a, b]);
}
pairs.push([0, -0], [-0, 0], [NaN, 1], [1, NaN], [-0, -0]);

const numbers = nums.map((x) => ({ x: bits(x), str: String(x), round: bits(Math.round(x)), i32: x | 0, u32: x >>> 0 }));
const acos = acosIn.map((x) => [bits(x), bits(Math.acos(x))]);
const two = pairs.map(([a, b]) => ({
  a: bits(a),
  b: bits(b),
  max: bits(Math.max(a, b)),
  min: bits(Math.min(a, b)),
  imul: Math.imul(a, b),
}));
const hashes = [];
for (let i = 0; i < 200; i++) {
  const ns = Array.from({ length: Math.floor(rng() * 5) }, () => nums[Math.floor(rng() * nums.length)]);
  hashes.push({ ns: ns.map(bits), h: hash32(...ns) });
}

const strings = [
  '', ' ', 'a', ' a ', '\t\n\v\f\r a  ', '﻿x﻿', '\u0085y\u0085', ' z ', '　w ',
  '᠎q᠎', '​q', 'a b', '😀', 'a😀b', '￿', '｡', 'Z', 'z', 'é', 'é', '  ok  ',
];
const text = strings.map((s) => ({ s, trim: s.trim(), start: s.trimStart(), end: s.trimEnd(), len: s.length }));
const order = [];
for (const a of strings) for (const b of strings) order.push([a, b, a < b ? -1 : a > b ? 1 : 0]);

// The comparators, each a pure function of the two items' indices and keys, so Rust can run the same one.
const comparators = {
  sub: (k) => (a, b) => k[a] - k[b],
  lt: (k) => (a, b) => (k[a] < k[b] ? -1 : k[a] > k[b] ? 1 : 0),
  never0: (k) => (a, b) => (k[a] < k[b] ? -1 : 1),
  hash: () => (a, b) => ((a * 31 + b * 17) % 7) - 3,
  desc: (k) => (a, b) => k[b] - k[a],
};
const sorts = [];
const sizes = [0, 1, 2, 3, 5, 10, 22, 23, 31, 40, 63, 64, 65, 100, 129, 200, 500, 1000];
for (const n of sizes) {
  for (const shape of ['random', 'dups', 'nan', 'runs', 'sorted', 'reversed']) {
    const keys = Array.from({ length: n }, (_, i) => {
      if (shape === 'sorted') return i;
      if (shape === 'reversed') return n - i;
      if (shape === 'dups') return Math.floor(rng() * 5);
      if (shape === 'nan') return rng() < 0.15 ? NaN : Math.floor(rng() * 50);
      if (shape === 'runs') return Math.floor(i / 37) % 2 ? n - i + Math.floor(rng() * 3) : i + Math.floor(rng() * 3);
      return rng() * 1000;
    });
    const outs = {};
    for (const [name, make] of Object.entries(comparators)) {
      const ids = keys.map((_, i) => i);
      ids.sort(make(keys));
      outs[name] = ids;
    }
    // keys are finite (JSON numbers) or NaN (null)
    sorts.push({ keys, outs });
  }
}

writeFileSync(join(out, 'cases.json'), JSON.stringify({ numbers, acos, two, hashes, text, order, sorts }));
