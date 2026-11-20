// The classic save's readers (src/formats/save/saveVarsFile.js, saveTreeFile.js, saveGames.js readMapSaveDiscovery)
// over seeded and built files, cut short and broken. A seeded file is `{ seed, n, patch }`: n bytes of rng(seed),
// each `floor(r() * 256)`, then each `[offset, bytes]` written over them. A long byte answer is its length and FNV-1a.
// tests/formats_save.rs replays the cases.
import { part, rng } from './enc.mjs';
import { fnv1a } from '../../../src/formats/fnv1a.js';
import { SaveVars } from '../../../src/formats/save/saveVarsFile.js';
import { SaveTree } from '../../../src/formats/save/saveTreeFile.js';
import { readMapSaveDiscovery } from '../../../src/formats/save/saveGames.js';

const P = part('formats_save');
const R = rng(0x5a7e);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const hex = (b) => Buffer.from(b).toString('hex');
const gen = ({ seed, n, alpha }) => {
  const r = rng(seed);
  return Uint8Array.from({ length: n }, () => Math.floor(r() * alpha));
};
const sum = (b) => (b.length <= 64 ? { hex: hex(b) } : { n: b.length, fnv: fnv1a(b) });

// ---- SAVEVARS.DAT: seeded bytes, some fields set, every length that matters ---------------------------------------
// `{ seed, n, patch }`: n seeded bytes, then each `[offset, bytes]` written over them
const varsBytes = ({ seed, n, patch }) => {
  const b = gen({ seed, n, alpha: 256 });
  for (const [o, xs] of patch) xs.forEach((x, k) => o + k < n && (b[o + k] = x));
  return b;
};
const le32 = (v) => [v & 255, (v >>> 8) & 255, (v >>> 16) & 255, (v >>> 24) & 255];
const objectOf = (o) => JSON.parse(JSON.stringify(o, (k, v) => (ArrayBuffer.isView(v) ? Array.from(v) : v === undefined ? null : v)));
const VARS_N = [0, 100, 0x179d, 0x179e, 0x17a4, 0x17a8, 0x17d0, 0x17d0 + 91, 0x17d0 + 92, 0x17d0 + 92 * 5 + 7];
for (let i = 0; i < 24; i++) {
  const n = i < VARS_N.length ? VARS_N[i] : 0x17d0 + Math.floor(R() * 2000);
  const patch = [
    [0x7c, [Math.floor(R() * 8)]],
    [0x1750, le32(pick([25600000, 51200000, 0, 25600001]))],
    [0x391, [pick([0, 1, 2])]],
    [0x3a6, [pick([0, 1, 255])]],
    [0x3d9, [pick([0, 1])]],
  ];
  if (R() < 0.5) patch.push([0x17d0 + 3, [...Buffer.from('Dark Brotherhood'), 0, 65, 0, 0]]);
  const spec = { seed: 900 + i, n, patch };
  let r;
  try {
    const v = new SaveVars();
    v.load(varsBytes(spec));
    r = objectOf(v);
    // the 62 region records once in a few cases: the rest would carry the same shape past the size bound
    if (i % 6 !== 3) r.regionData = 'skip';
  } catch (e) {
    r = { err: e.constructor.name };
  }
  P.put('saveVars', spec, r);
}

// ---- SAVETREE.DAT: built record by record, then broken --------------------------------------------------------------
const TYPES = [0x02, 0x02, 0x0a, 0x1d, 0x0b, 0x14, 0x34, 0x34, 0x07, 0x01, 0x12, 0x20, 0x00];
function treeBytes(r) {
  const b = [...le32(0x126), ...le32(Math.floor(r() * 1e6)), ...le32(-5), ...le32(77), Math.floor(r() * 256), 1, 1 + Math.floor(r() * 3)];
  const nb = Math.floor(r() * 4);
  b.push(...le32(r() < 0.2 ? -26 : nb * 26 + (r() < 0.3 ? 5 : 0)));
  for (let i = 0; i < nb * 26 + (b.at(-4) % 26 === 5 ? 0 : 0); i++) b.push(Math.floor(r() * 256));
  const k = Math.floor(r() * 12);
  for (let i = 0; i < k; i++) {
    const t = TYPES[Math.floor(r() * TYPES.length)];
    const roll = r();
    if (roll < 0.07) {
      b.push(...le32(pick([0, -3])));
      continue;
    }
    let dataLen = { 2: 107, 0x0a: 13, 0x1d: 13, 0x0b: 47, 0x14: 1, 0x34: 1 + Math.floor(r() * 4) }[t] ?? Math.floor(r() * 30);
    if (roll < 0.15) dataLen = -71 + Math.floor(r() * 60); // shorter than its root
    let len = 71 + dataLen, stream = len;
    if (t === 0x07) {
      len = 2 + Math.floor(r() * 3);
      stream = len * 39;
    }
    b.push(...le32(len));
    const rec = Array.from({ length: stream }, () => Math.floor(r() * 256));
    rec[0] = t;
    if (stream >= 71) {
      rec.splice(27, 2, pick([4, 0, 9]), 0);
      rec.splice(31, 4, ...le32(1 + Math.floor(r() * 8)));
      rec.splice(39, 4, ...le32(Math.floor(r() * 9)));
      if (t === 2) rec.splice(71 + Math.floor(r() * 30), 1, 0);
    }
    b.push(...rec);
  }
  b.push(...(r() < 0.8 ? [0, 0, 0, 0] : r() < 0.5 ? le32(0x7f7f7f7f) : []));
  return Uint8Array.from(b);
}
/** Whether the walk reaches a character or spell record: their parses are outside the Rust module, so skipped. */
function foreign(b) {
  const v = new DataView(b.buffer, b.byteOffset, b.byteLength);
  if (b.length < 23) return false;
  let pos = 23 + Math.max(0, Math.trunc(v.getInt32(19, true) / 26)) * 26;
  while (pos + 4 <= b.length) {
    const len = v.getInt32(pos, true);
    pos += 4;
    if (len <= 0) continue;
    if (pos + len >= b.length) break;
    if (b[pos] === 3 || b[pos] === 9) return true;
    pos += b[pos] === 7 ? len * 39 : len;
  }
  return false;
}
function treeAnswer(b) {
  let t;
  try {
    t = new SaveTree();
    t.load(b);
  } catch (e) {
    return { err: e instanceof RangeError ? 'range' : e.message };
  }
  const recs = [...t.recordDictionary.values()];
  const at = new Map(recs.map((x, i) => [x, i]));
  const { rawData, version, characterPosition, mapId, environment } = t.header;
  return objectOf({
    header: { rawData, version, position: characterPosition.position, mapId, environment },
    buildings: t.buildingRecords,
    records: recs.map((x) => ({
      type: x.recordType, pos: x.streamPosition, len: x.streamLength, failed: x.failedRecord, root: x.recordRoot,
      data: sum(x.recordData ?? new Uint8Array(0)), parsed: x.parsedData, parent: x.parent ? at.get(x.parent) : null,
      children: x.children.map((c) => at.get(c)),
    })),
    rootChildren: t.rootRecord.children.map((c) => at.get(c)),
    dup: t.duplicateKeysFound,
    items: t.findRecords(2).map((c) => at.get(c)),
    containers: t.findRecords(0x34).map((c) => at.get(c)),
    // from a root child: a record in a parent loop walks for ever in the JS (the Rust walks it once)
    underFirst: t.rootRecord.children.length ? t.findRecords(0x34, t.rootRecord.children[0]).map((c) => at.get(c)) : [],
    firstUnder: t.rootRecord.children.length ? at.get(t.rootRecord.children[0]) : null,
    itemsInContainers: t.filterRecordsByParentType(t.findRecords(2), 0x34).map((c) => at.get(c)),
  });
}
let trees = 0;
for (let i = 0; trees < 70 && i < 400; i++) {
  let b = treeBytes(R);
  if (i % 3 === 1) b = b.subarray(0, Math.floor(R() * b.length));
  if (i % 3 === 2) {
    b = Uint8Array.from(b);
    for (let k = 0; k < 3; k++) b[19 + Math.floor(R() * (b.length - 19))] = Math.floor(R() * 256);
  }
  if (foreign(b) || b.length > 4000) continue;
  trees++;
  P.put('saveTree', { hex: hex(b) }, treeAnswer(b));
}
for (const h of ['', '26010000', '25010000' + '00'.repeat(30), '26010000' + '00'.repeat(15), '26010000' + '00'.repeat(18), '26010000' + '00'.repeat(19), '26010000' + '00'.repeat(19) + '000000'])
  P.put('saveTree', { hex: h }, treeAnswer(Uint8Array.from(Buffer.from(h, 'hex'))));

// ---- MAPSAVE discovery ---------------------------------------------------------------------------------------------
const bsaOf = (recs) => ({
  getRecordIndex: (name) => recs.findIndex(([n]) => n === name),
  getRecordBytes: (i) => recs[i][1],
});
for (let i = 0; i < 8; i++) {
  const recs = Array.from({ length: 62 }, (_, k) => [`MAPSAVE.${String(k).padStart(3, '0')}`, Uint8Array.from({ length: Math.floor(R() * 12) }, () => pick([0, 0x40, 0x41, 0xff, 0x3f]))]);
  if (i === 3) recs.splice(40, 1);
  const counts = Array.from({ length: i === 5 ? 30 : 62 }, () => pick([0, 3, 8, 20, -2, 4.7]));
  P.put('mapSave', { recs: recs.map(([n, b]) => [n, hex(b)]), counts }, readMapSaveDiscovery(bsaOf(recs), counts));
}

console.log(`actors/formats_save: ${P.done()} cases`);
