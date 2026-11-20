// The byte formats (src/formats/lz4.js, src/formats/rawDeflate.js) over seeded inputs, node's own deflate streams
// (stored, fixed and dynamic blocks) and broken ones. Bytes are hex; a long answer is its length and FNV-1a 32.
// A seeded input is `{ seed, n, alpha }`: `n` bytes, each `floor(r() * alpha)` of rng(seed); tests/formats.rs
// draws the same. A JS error is `{ err: message }`.
import { deflateRawSync } from 'node:zlib';
import { part, rng } from './enc.mjs';
import { lz4BlockDecompress } from '../../../src/formats/lz4.js';
import { deflateRaw, inflateRaw } from '../../../src/formats/rawDeflate.js';
import { fnv1a } from '../../../src/formats/fnv1a.js';

const P = part('formats');
const R = rng(0xf0f0);
const hex = (b) => Buffer.from(b).toString('hex');
const gen = ({ seed, n, alpha }) => {
  const r = rng(seed);
  return Uint8Array.from({ length: n }, () => Math.floor(r() * alpha));
};
const sum = (b) => (b.length <= 64 ? { hex: hex(b) } : { n: b.length, fnv: fnv1a(b) });
const run = (f) => {
  try {
    return sum(f());
  } catch (e) {
    return { err: e.message };
  }
};

// ---- raw deflate: the writer, then the reader on its own and node's streams -----------------------------------------
const SPECS = [
  { seed: 1, n: 0, alpha: 1 },
  { seed: 2, n: 1, alpha: 256 },
  { seed: 3, n: 3, alpha: 1 },
  { seed: 4, n: 40, alpha: 2 },
  { seed: 5, n: 300, alpha: 1 },
  { seed: 6, n: 1000, alpha: 256 },
  { seed: 7, n: 5000, alpha: 4 },
  { seed: 8, n: 20000, alpha: 16 },
  { seed: 9, n: 70000, alpha: 3 },
  { seed: 10, n: 40000, alpha: 256 },
];
for (let i = 0; i < 30; i++) SPECS.push({ seed: 100 + i, n: Math.floor(R() * 3000), alpha: 1 + Math.floor(R() * 40) });
for (const s of SPECS) {
  const input = gen(s);
  const packed = deflateRaw(input);
  P.put('deflate', s, sum(packed));
  P.put('inflate', { hex: packed.length <= 4096 ? hex(packed) : null, spec: s }, run(() => inflateRaw(packed)));
  for (const level of [0, 1, 9]) {
    const z = deflateRawSync(input, { level });
    if (z.length <= 6000) P.put('inflate', { hex: hex(z) }, run(() => inflateRaw(z)));
  }
}
// broken streams: cut short, bits flipped, noise, reserved type
const good = deflateRawSync(gen({ seed: 77, n: 600, alpha: 8 }), { level: 9 });
const fixedGood = deflateRaw(gen({ seed: 78, n: 200, alpha: 5 }));
for (const src of [good, fixedGood]) {
  for (let cut = 0; cut < src.length; cut += Math.max(1, Math.floor(src.length / 25))) {
    const b = src.subarray(0, cut);
    P.put('inflate', { hex: hex(b) }, run(() => inflateRaw(b)));
  }
  for (let i = 0; i < 60; i++) {
    const b = Uint8Array.from(src);
    b[Math.floor(R() * b.length)] ^= 1 << Math.floor(R() * 8);
    P.put('inflate', { hex: hex(b) }, run(() => inflateRaw(b)));
  }
}
for (let i = 0; i < 80; i++) {
  const b = Uint8Array.from({ length: 1 + Math.floor(R() * 40) }, () => Math.floor(R() * 256));
  P.put('inflate', { hex: hex(b) }, run(() => inflateRaw(b)));
}
for (const h of ['07', '01', '0100', '010000ffff', '010300fcff616263', '010300fdff616263', '00', '0500', 'ff', '0300'])
  P.put('inflate', { hex: h }, run(() => inflateRaw(Buffer.from(h, 'hex'))));

// ---- LZ4 blocks: built sequence by sequence, then broken ------------------------------------------------------------
/** A valid block and what it decodes to: literals then matches (some overlapping), the last sequence literals only. */
function lz4Block(r, seqs) {
  const src = [], out = [];
  const len = (v) => {
    for (; v >= 255; v -= 255) src.push(255);
    src.push(v);
  };
  for (let s = 0; s <= seqs; s++) {
    const lit = r() < 0.2 ? 15 + Math.floor(r() * 600) : Math.floor(r() * 20) + (s === 0 ? 1 : 0);
    const last = s === seqs;
    const mlen = 4 + (r() < 0.2 ? 15 + Math.floor(r() * 600) : Math.floor(r() * 18));
    const tok = (Math.min(lit, 15) << 4) | (last ? 0 : Math.min(mlen - 4, 15));
    src.push(tok);
    if (lit >= 15) len(lit - 15);
    for (let i = 0; i < lit; i++) {
      const b = Math.floor(r() * 256);
      src.push(b);
      out.push(b);
    }
    if (last) break;
    const off = 1 + Math.floor(r() * Math.min(out.length, 65535));
    src.push(off & 255, off >> 8);
    if (mlen - 4 >= 15) len(mlen - 4 - 15);
    for (let i = 0; i < mlen; i++) out.push(out[out.length - off]);
  }
  return [Uint8Array.from(src), Uint8Array.from(out)];
}
for (let i = 0; i < 50; i++) {
  const [src, out] = lz4Block(R, Math.floor(R() * 8));
  const h = src.length <= 3000 ? hex(src) : null;
  if (!h) continue;
  P.put('lz4', { hex: h, size: out.length }, run(() => lz4BlockDecompress(src, out.length)));
  for (const size of [out.length - 1, out.length + 1, 0])
    if (size >= 0) P.put('lz4', { hex: h, size }, run(() => lz4BlockDecompress(src, size)));
  for (let k = 0; k < 4; k++) {
    const b = Uint8Array.from(src);
    b[Math.floor(R() * b.length)] = Math.floor(R() * 256);
    P.put('lz4', { hex: hex(b), size: out.length }, run(() => lz4BlockDecompress(b, out.length)));
    const cut = b.subarray(0, Math.floor(R() * b.length));
    P.put('lz4', { hex: hex(cut), size: out.length }, run(() => lz4BlockDecompress(cut, out.length)));
  }
}
for (const [h, size] of [['', 0], ['', 1], ['00', 0], ['10', 1], ['1041', 1], ['f0', 15], ['f0ff', 300], ['11410000', 5],
  ['11410100', 5], ['114101', 5], ['1f4101000f', 24], ['1f410100ff', 24], ['1f4101', 9], ['104110', 1]])
  P.put('lz4', { hex: h, size }, run(() => lz4BlockDecompress(Buffer.from(h, 'hex'), size)));

console.log(`actors/formats: ${P.done()} cases`);
