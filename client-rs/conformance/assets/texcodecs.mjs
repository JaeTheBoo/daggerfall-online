// The Unity texture codecs against the JS: src/formats/dxt.js, bc7.js, crunch.js and resample.js, over synthetic
// inputs only (seeded random blocks, small random pictures, and crunch streams written here with flat-length Huffman
// codes, as no crunched texture ships with the repo). Inputs are kept as hex (they are made here, not game data);
// outputs are FNV hashes. Read by crates/dfo-assets/tests/texcodecs.rs.
import { fnv } from './_util.mjs';

const { dxtDecode } = await import('../../../src/formats/dxt.js');
const { bc7Decode } = await import('../../../src/formats/bc7.js');
const { unpackUnityCrunch } = await import('../../../src/formats/crunch.js');
const { resampleRgba, mipFitSize } = await import('../../../src/formats/resample.js');

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const bytes = (r, n) => Uint8Array.from({ length: n }, () => Math.floor(r() * 256));
const hex = (b) => Buffer.from(b).toString('hex');

// ---- crunch: a writer for the streams the decoder reads ----
const MPC = [17, 18, 19, 20, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15, 16];
class W {
  constructor() {
    this.out = [];
    this.acc = 0;
    this.n = 0;
  }
  put(v, k) {
    for (let i = k - 1; i >= 0; i--) {
      this.acc = (this.acc << 1) | (Math.floor(v / 2 ** i) & 1);
      if (++this.n === 8) {
        this.out.push(this.acc);
        this.acc = 0;
        this.n = 0;
      }
    }
  }
  bytes() {
    const o = [...this.out];
    if (this.n) o.push(this.acc << (8 - this.n));
    return o;
  }
}
// A model of 2^L symbols, every code L bits long: the code-length codec holds one 1-bit code, for L.
function model(w, L) {
  const total = 1 << L;
  const nCodes = MPC.indexOf(L) + 1;
  w.put(total, 14);
  w.put(nCodes, 5);
  for (let i = 0; i < nCodes; i++) w.put(MPC[i] === L ? 1 : 0, 3);
  for (let i = 0; i < total; i++) w.put(0, 1);
}
function crunchStream(seed, { dxt5, width, height, levels, faces, nColor, nSel, nAlpha, nASel }) {
  const r = rng(seed);
  const pick = (L) => Math.floor(r() * (1 << L));
  const lg = (n) => Math.floor(Math.log2(n));
  const L = { ref: 8, cd: lg(nColor), cs: lg(nSel), ad: dxt5 ? lg(nAlpha) : 0, as: dxt5 ? lg(nASel) : 0 };
  const tables = new W();
  model(tables, L.ref);
  model(tables, L.cd);
  model(tables, L.cs);
  if (dxt5) {
    model(tables, L.ad);
    model(tables, L.as);
  }
  const ce = new W();
  model(ce, 5);
  model(ce, 6);
  for (let i = 0; i < nColor; i++) for (const k of [5, 6, 5, 5, 6, 5]) ce.put(pick(k), k);
  const cs = new W();
  model(cs, 4);
  for (let i = 0; i < nSel * 8; i++) cs.put(pick(4), 4);
  const ae = new W(),
    as = new W();
  if (dxt5) {
    model(ae, 8);
    for (let i = 0; i < nAlpha * 2; i++) ae.put(pick(8), 8);
    model(as, 6);
    for (let i = 0; i < nASel * 8; i++) as.put(pick(6), 6);
  }
  const lv = [];
  for (let l = 0; l < levels; l++) {
    const w = new W();
    const bx = (Math.max(1, width >> l) + 3) >> 2,
      by = (Math.max(1, height >> l) + 3) >> 2;
    const Wd = (bx + 1) & ~1,
      H = (by + 1) & ~1;
    for (let f = 0; f < faces; f++) {
      let group = 0;
      for (let y = 0; y < H; y++)
        for (let x = 0; x < Wd; x++) {
          if (!(y & 1) && !(x & 1)) {
            group = pick(8);
            w.put(group, 8);
          }
          // the writer does not track the refs: every block sends its deltas only when the decoder will read them
          let ref;
          if (y & 1) ref = rowRef[x];
          else {
            ref = group & 3;
            group >>= 2;
            rowRef[x] = group & 3;
            group >>= 2;
          }
          if (ref === 0) {
            w.put(pick(L.cd), L.cd);
            if (dxt5) w.put(pick(L.ad), L.ad);
          }
          w.put(pick(L.cs), L.cs);
          if (dxt5) w.put(pick(L.as), L.as);
        }
    }
    lv.push(w.bytes());
  }
  const head = 70 + levels * 4;
  const parts = [tables.bytes(), ce.bytes(), cs.bytes(), ae.bytes(), as.bytes(), ...lv];
  const ofs = [];
  let at = head;
  for (const p of parts) {
    ofs.push(at);
    at += p.length;
  }
  const b = new Uint8Array(at);
  const be = (o, n, v) => {
    for (let i = n - 1; i >= 0; i--) {
      b[o + i] = v & 255;
      v = Math.floor(v / 256);
    }
  };
  be(0, 2, 0x4878);
  be(2, 2, head);
  be(6, 4, at);
  be(12, 2, width);
  be(14, 2, height);
  b[16] = levels;
  b[17] = faces;
  b[18] = dxt5 ? 2 : 0;
  const pal = (o, i, num) => {
    be(o, 3, ofs[i]);
    be(o + 3, 3, parts[i].length);
    be(o + 6, 2, num);
  };
  pal(33, 1, nColor);
  pal(41, 2, nSel);
  pal(49, 3, dxt5 ? nAlpha : 0);
  pal(57, 4, dxt5 ? nASel : 0);
  be(65, 2, parts[0].length);
  be(67, 3, ofs[0]);
  for (let l = 0; l < levels; l++) be(70 + l * 4, 4, ofs[5 + l]);
  parts.forEach((p, i) => b.set(p, ofs[i]));
  return b;
}
const rowRef = new Uint8Array(64);

export default function () {
  const dxt = [];
  for (const [seed, w, h, d5] of [
    [1, 8, 8, false],
    [2, 8, 8, true],
    [3, 13, 9, false],
    [4, 13, 9, true],
    [5, 3, 2, true],
    [6, 32, 16, false],
  ]) {
    const n = Math.ceil(w / 4) * Math.ceil(h / 4) * (d5 ? 16 : 8);
    const src = bytes(rng(seed), n);
    dxt.push({ w, h, dxt5: d5, src: hex(src), out: fnv(dxtDecode(src, w, h, d5)) });
  }
  const bc7 = [];
  for (const [seed, w, h] of [
    [11, 4, 4],
    [12, 16, 16],
    [13, 13, 9],
    [14, 64, 32],
  ]) {
    const src = bytes(rng(seed), Math.ceil(w / 4) * Math.ceil(h / 4) * 16);
    // every mode at least once: block i's first byte set to mode (i mod 9) (9 = reserved, all zero)
    for (let i = 0; i * 16 < src.length; i++) src[i * 16] = i % 9 === 8 ? 0 : (src[i * 16] & ~((2 << (i % 9)) - 1)) | (1 << (i % 9));
    bc7.push({ w, h, src: hex(src), out: fnv(bc7Decode(src, w, h)) });
  }
  const crunch = [];
  for (const [seed, o] of [
    [21, { dxt5: false, width: 16, height: 16, levels: 1, faces: 1, nColor: 16, nSel: 8 }],
    [22, { dxt5: true, width: 13, height: 9, levels: 2, faces: 1, nColor: 8, nSel: 4, nAlpha: 8, nASel: 16 }],
    [23, { dxt5: false, width: 40, height: 20, levels: 3, faces: 2, nColor: 32, nSel: 16 }],
    [24, { dxt5: true, width: 64, height: 64, levels: 1, faces: 1, nColor: 64, nSel: 32, nAlpha: 16, nASel: 8 }],
  ]) {
    const s = crunchStream(seed, o);
    for (let l = 0; l < o.levels; l++) {
      const u = unpackUnityCrunch(s, l);
      crunch.push({ src: hex(s), level: l, format: u.format, w: u.width, h: u.height, out: fnv(u.blocks) });
    }
  }
  const resample = [];
  for (const [seed, sw, sh, w, h] of [
    [31, 8, 8, 4, 4],
    [32, 13, 7, 5, 3],
    [33, 5, 5, 11, 9],
    [34, 16, 16, 16, 16],
    [35, 10, 6, 3.4, 2.5],
    [36, 9, 9, 0.2, 1],
  ]) {
    const r = rng(seed);
    const data = bytes(r, sw * sh * 4);
    // some clear and some half-clear texels, so the alpha weighting and the cut-offs are read
    for (let i = 3; i < data.length; i += 4) if (r() < 0.3) data[i] = r() < 0.5 ? 0 : 5;
    const o = resampleRgba({ width: sw, height: sh, data }, w, h);
    resample.push({ sw, sh, w, h, src: hex(data), ow: o.width, oh: o.height, out: fnv(o.data) });
  }
  const mips = [
    [512, 256, 128],
    [100, 3, 10],
    [7, 7, Infinity],
    [1, 1, 0],
    [4096, 64, 1],
  ].map(([w, h, m]) => ({ w, h, max: m === Infinity ? null : m, out: mipFitSize(w, h, m) }));
  // a stream that is not CRN is refused
  let refused = false;
  try {
    unpackUnityCrunch(new Uint8Array(80));
  } catch {
    refused = true;
  }
  return { dxt, bc7, crunch, resample, mips, refused };
}
