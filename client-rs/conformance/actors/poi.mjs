// The POI laws (src/poi/poiLaw.js, src/poi/poiDiff.js) over scripted and seeded documents, pixels past the Iliac Bay
// and bad input. A document is written with its keys sorted and read back, so the JS and the Rust read the same key
// order and the JS answers on what the service would parse. To stay small a case holds a document as its changes
// from one of the two bases (the first case): `[path, value]` sets, `[path]` deletes. tests/poi.rs replays them.
import { part, rng } from './enc.mjs';
import * as L from '../../../src/poi/poiLaw.js';
import { poiDiff, quatAngleDeg } from '../../../src/poi/poiDiff.js';
import { poiImageMetaOf } from '../../../src/poi/poiImage.js';
import { packAssetName, packRefusal, packRoot } from '../../../src/poi/poiPack.js';

const P = part('poi');
const R = rng(0x5017);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const sorted = (v) =>
  Array.isArray(v)
    ? v.map(sorted)
    : v && typeof v === 'object'
      ? Object.fromEntries(Object.keys(v).sort().map((k) => [k, sorted(v[k])]))
      : v;
const text = (doc) => JSON.stringify(sorted(doc));
const clone = (v) => JSON.parse(JSON.stringify(v));
const parsed = (doc) => JSON.parse(text(doc));
/** The changes that take `a` to `b`: a whole value where the shapes part, else key by key. */
function delta(a, b, path = [], out = []) {
  const arr = Array.isArray(a);
  if (a && b && typeof a === 'object' && typeof b === 'object' && arr === Array.isArray(b) && (!arr || a.length === b.length)) {
    for (const k of Object.keys(b))
      if (JSON.stringify(a[k]) !== JSON.stringify(b[k])) delta(a[k], b[k], [...path, arr ? Number(k) : k], out);
    if (!arr) for (const k of Object.keys(a)) if (!(k in b)) out.push([[...path, k]]);
  } else out.push([path, b]);
  return out;
}

const SHA = (c) => c.repeat(64);
const mat = (tex = null) => ({
  ...clone(L.DEFAULT_MATERIAL),
  texture: tex,
});
const base = () => ({
  v: 1,
  id: 'poi-0123456789ab',
  name: 'Old Tower',
  about: 'A tower.\nOn a hill.',
  tags: ['ruin', 'tower'],
  place: { px: 120, py: 340, x: 400.5, z: 12.25, y: 0, ground: 'snap', r: [0, 0.3826834, 0, 0.9238795], s: 1 },
  parts: [
    { key: 'base', name: 'Base', mesh: SHA('a'), t: [0, 0, 0], r: [0, 0, 0, 1], s: [1, 1, 1], collide: 'mesh', shadow: true, materials: [mat(SHA('c'))] },
    { key: 'roof', mesh: SHA('b'), t: [0, 12, 0], r: [0, 0, 0, 1], s: [2, 1, 2], collide: 'none', shadow: false, materials: [mat(), { ...mat(), emissive: SHA('d'), emissiveColor: [1, 0.5, 0] }] },
  ],
  lights: [{ t: [0, 3, 0], color: [1, 0.8, 0.6], radius: 8, intensity: 1.5, flicker: true }],
  marker: { show: true, label: 'Tower' },
});
const shelfBase = () => {
  const d = base();
  delete d.place;
  delete d.marker;
  d.id = 'lib-00ff00ff00ff';
  d.thumb = SHA('e');
  return d;
};

const BASES = { doc: parsed(base()), shelf: parsed(shelfBase()) };
P.put('bases', {}, BASES);
/** A document as the changes from the nearer base. */
const ref = (d) => {
  const ds = ['doc', 'shelf'].map((k) => delta(BASES[k], d));
  const k = JSON.stringify(ds[0]).length <= JSON.stringify(ds[1]).length ? 0 : 1;
  return { base: ['doc', 'shelf'][k], d: ds[k] };
};
const DEL = Symbol('del');
// a law that throws on a shape it was never meant to read: the case says so, and the Rust must only not panic
const tryOr = (f) => {
  try {
    return f();
  } catch (e) {
    return { throws: String(e.message) };
  }
};
function setPath(doc, path, val) {
  let o = doc;
  for (let i = 0; i < path.length - 1; i++) {
    o = o?.[path[i]];
    if (!o || typeof o !== 'object') return doc;
  }
  if (val === DEL) delete o[path.at(-1)];
  else o[path.at(-1)] = val;
  return doc;
}

const POOL = [
  null, true, false, 0, -1, 1, 0.5, 2.5, 819.2, 819.1999, 4000, 4001, 8191, 8192, -8191, -8192, -3000, 5000, 1e9, 1.5,
  1e-5, 0.0001, 0.001, 0.01, 100, 101, 1000, 2000, 2001, 16, 17, '', ' x', 'x', 'x ', '﻿x', 'a‮b', 'a\u0085b',
  'line\nbreak', 'tab\there', 'x'.repeat(24), 'x'.repeat(25), 'x'.repeat(48), 'x'.repeat(49), 'x'.repeat(64),
  'x'.repeat(65), 'é'.repeat(30), '😀'.repeat(20), 'poi-0123456789ab', 'poi-0123456789AB', 'lib-0123456789ab',
  SHA('a'), SHA('f'), 'A'.repeat(64), 'snap', 'absolute', 'mesh', 'none', 'opaque', 'cutout', 'blend', 'repeat',
  'mirror', 'nearest', 'base', 'roof', 'Key', '_k', 'a'.repeat(32), 'a'.repeat(33), [], [0], [0, 0, 0], [0, 0, 0, 1],
  [0, 0, 0, 1.0005], [0, 0, 0, 1.002], [1, 1, 1], [1, 1, 1, 1], [2, 0, 0], [0.0005, 1, 1], ['repeat', 'clamp'],
  ['repeat'], ['tower'], [1, 2], {}, { a: 1 }, { offset: [0, 0], scale: [1, 1], rotation: 0 },
  { offset: [0, 0], scale: [0, 1], rotation: 0 }, { offset: [2e4, 0], scale: [1, 1], rotation: 0, q: 1 },
  { show: false }, { show: 1 }, { show: true, label: 'x', z: 0 }, DEL, DEL, DEL,
];
const PATHS = [
  ['v'], ['id'], ['name'], ['about'], ['tags'], ['tags', 0], ['tags', 1], ['place'], ['place', 'px'], ['place', 'py'],
  ['place', 'x'], ['place', 'z'], ['place', 'y'], ['place', 'ground'], ['place', 'r'], ['place', 's'],
  ['place', 'zz'], ['parts'], ['parts', 0], ['parts', 1], ['parts', 2], ['parts', 0, 'key'], ['parts', 1, 'key'],
  ['parts', 0, 'name'], ['parts', 0, 'mesh'], ['parts', 0, 't'], ['parts', 0, 'r'], ['parts', 0, 's'],
  ['parts', 0, 'collide'], ['parts', 1, 'shadow'], ['parts', 0, 'materials'], ['parts', 1, 'materials', 0],
  ['parts', 0, 'extra'], ['parts', 0, 'materials', 0, 'texture'], ['parts', 1, 'materials', 1, 'emissive'],
  ['parts', 0, 'materials', 0, 'color'], ['parts', 0, 'materials', 0, 'emissiveColor'],
  ['parts', 0, 'materials', 0, 'alpha'], ['parts', 0, 'materials', 0, 'cutoff'],
  ['parts', 0, 'materials', 0, 'twoSided'], ['parts', 0, 'materials', 0, 'wrap'],
  ['parts', 0, 'materials', 0, 'filter'], ['parts', 0, 'materials', 0, 'uv'], ['parts', 0, 'materials', 0, 'uv', 'scale'],
  ['parts', 0, 'materials', 0, 'uv', 'rotation'], ['parts', 0, 'materials', 0, 'uv', 'w'],
  ['parts', 0, 'materials', 0, 'shine'], ['lights'], ['lights', 0], ['lights', 1], ['lights', 0, 't'],
  ['lights', 0, 'color'], ['lights', 0, 'radius'], ['lights', 0, 'intensity'], ['lights', 0, 'flicker'],
  ['lights', 0, 'k'], ['marker'], ['marker', 'show'], ['marker', 'label'], ['marker', 'k'], ['thumb'], ['zz'], ['0'],
];
const pickVal = () => {
  const v = pick(POOL);
  return v === DEL ? DEL : clone(v);
};

// ---- pixels: the Bay's ids, the world's past it --------------------------------------------------------------------
const AX = [-8192, -8191, -4000, -1, 0, 1, 499, 500, 999, 1000, 1001, 3000, 8191, 8192, 0.5];
for (const px of AX) for (const py of AX) P.put('pixelKey', { px, py }, L.poiPixelKey(px, py));
for (let i = 0; i < 60; i++) {
  const px = Math.floor((R() - 0.5) * 16384), py = Math.floor((R() - 0.5) * 16384);
  P.put('pixelKey', { px, py }, L.poiPixelKey(px, py));
}
for (const v of [0, 1, -1, 8191, -8191, 8192, -8192, 1.5, 1e9, '5', null, true, [], {}])
  P.put('pixelOk', { v: JSON.stringify(v) }, L.poiPixelOk(JSON.parse(JSON.stringify(v))));

// ---- ids, quaternions ----------------------------------------------------------------------------------------------
for (let i = 0; i < 6; i++) {
  const b = Array.from({ length: 6 }, () => Math.floor(R() * 256));
  P.put('mint', { b }, [L.mintPoiId(() => Uint8Array.from(b)), L.mintShelfId(() => Uint8Array.from(b))]);
}
for (let i = 0; i < 80; i++) {
  const q = Array.from({ length: 4 }, () => R() - 0.5);
  const n = Math.hypot(...q) * (R() < 0.5 ? 1 : 1 + (R() - 0.5) * 0.004);
  const qq = R() < 0.1 ? [1, 2, 3] : q.map((c) => c / n);
  P.put('unitQuat', { q: JSON.stringify(qq) }, L.unitQuat(qq));
  const b = Array.from({ length: 4 }, () => R() - 0.5);
  P.put('angle', { a: q, b }, quatAngleDeg(q, b));
}

// ---- the document's law --------------------------------------------------------------------------------------------
const law = (doc, shelf) => {
  const d = parsed(doc);
  P.put(shelf ? 'shelf' : 'doc', ref(d), (shelf ? L.poiShelfProblems : L.poiDocProblems)(d));
};
law(base(), false);
law(shelfBase(), true);
law(base(), true);
law(shelfBase(), false);
for (const raw of [null, 0, 'poi', [], [base()], true]) P.put('doc', ref(raw), L.poiDocProblems(raw));
// scripted: every path to every few values
for (const path of PATHS) for (const v of [null, DEL, 'x', [0, 0, 0], {}]) law(setPath(base(), path, v === DEL ? DEL : clone(v)), false);
for (const px of [-8191, -3000, 999, 1000, 5000, 8191, 8192]) law(setPath(base(), ['place', 'px'], px), false);
for (const py of [-8191, -1, 499, 500, 8191, -8192]) law(setPath(base(), ['place', 'py'], py), false);
// at the limits
const many = base();
many.parts = Array.from({ length: 129 }, (_, i) => ({ ...clone(many.parts[1]), key: `p${i}` }));
law(many, false);
many.parts.length = 128;
many.parts[5].key = 'p4';
law(many, false);
const lights = base();
lights.lights = Array.from({ length: 33 }, () => clone(base().lights[0]));
law(lights, false);
const big = base();
big.about = 'x'.repeat(2000);
big.zpad = 'y'.repeat(96 * 1024);
law(big, false);
const twoHundred = base();
twoHundred.parts = Array.from({ length: 70 }, (_, i) => ({ key: `k${i}`, junk: 1 }));
law(twoHundred, false);
// seeded: one to three changes at once
for (let i = 0; i < 260; i++) {
  const shelf = R() < 0.2;
  const doc = shelf ? shelfBase() : base();
  const k = 1 + Math.floor(R() * 3);
  for (let j = 0; j < k; j++) setPath(doc, pick(PATHS), pickVal());
  law(doc, shelf);
}

// ---- assets: what a document names, and their facts against the budgets -------------------------------------------
const meshMeta = (o = {}) => ({ kind: 'mesh', submeshes: 1, vertices: 100, triangles: 50, min: [-1, 0, -1], max: [1, 2, 1], bytes: 4000, ...o });
const texMeta = (o = {}) => ({ kind: 'texture', w: 256, h: 256, bytes: 9000, ...o });
const META = () => ({ [SHA('a')]: meshMeta(), [SHA('b')]: meshMeta({ submeshes: 2 }), [SHA('c')]: texMeta(), [SHA('d')]: texMeta({ w: 64, h: 32 }), [SHA('e')]: texMeta() });
const assets = (doc, meta) => {
  const d = parsed(doc);
  const metaOf = (sha) => (typeof sha === 'string' ? (meta[sha] ?? null) : null);
  const of = tryOr(() => {
    const { meshes, textures } = L.poiAssetsOf(d);
    return { meshes, textures };
  });
  P.put('assets', { ...ref(d), meta }, { of, problems: tryOr(() => L.poiAssetProblems(d, metaOf)), id: d.place ? L.poiPixelId(d) : null });
};
assets(base(), META());
assets(shelfBase(), META());
assets(shelfBase(), { ...META(), [SHA('e')]: meshMeta() });
assets(base(), {});
assets(base(), { ...META(), [SHA('a')]: texMeta(), [SHA('c')]: meshMeta() });
assets(base(), { ...META(), [SHA('b')]: meshMeta({ submeshes: 3 }) });
assets(base(), { ...META(), [SHA('b')]: meshMeta({ submeshes: '2' }) });
assets(base(), { ...META(), [SHA('a')]: meshMeta({ triangles: 1_048_576, vertices: '1048577' }) });
assets(base(), { ...META(), [SHA('a')]: meshMeta({ bytes: 64 * 1024 * 1024, triangles: ' 0x10 ', vertices: [7] }) });
assets(base(), { ...META(), [SHA('c')]: texMeta({ w: 4096, h: 4096 }), [SHA('d')]: texMeta({ w: 4096, h: 4097 }) });
assets(base(), { ...META(), [SHA('a')]: meshMeta({ min: [-1000, -1000, -1000], max: [1000, 1000, 1000] }) });
assets(setPath(base(), ['place', 's'], 3), { ...META(), [SHA('a')]: meshMeta({ max: [700, 1, 1] }) });
assets(setPath(base(), ['place', 'px'], -5000), { ...META(), [SHA('a')]: meshMeta({ triangles: 'abc', bytes: true, min: 'x' }) });
assets(setPath(base(), ['parts', 0, 'materials'], 'ab'), META());
assets(setPath(base(), ['parts', 1, 'mesh'], SHA('a')), META());
for (let i = 0; i < 40; i++) {
  const doc = base();
  for (let j = 0; j < 2; j++) setPath(doc, pick(PATHS.filter((p) => p[0] === 'parts' || p[0] === 'place' || p[0] === 'thumb')), pickVal());
  const meta = META();
  for (const k of Object.keys(meta)) if (R() < 0.3) meta[k] = pick([null, meshMeta({ triangles: R() * 2e6 }), texMeta({ w: Math.floor(R() * 9000), h: 4096 }), { kind: 'x' }]);
  assets(doc, meta);
}

// ---- what a submission changes -------------------------------------------------------------------------------------
const diff = (before, after) => {
  const b = before && parsed(before), a = after && parsed(after);
  P.put('diff', { b: b && ref(b), a: a && ref(a) }, tryOr(() => poiDiff(b, a)));
};
diff(null, base());
diff(base(), null);
diff(base(), base());
diff(null, { name: 'x', parts: 'abc' });
const CHANGES = [
  (d) => (d.name = 'New Tower'),
  (d) => delete d.name,
  (d) => (d.about = 'Other.'),
  (d) => delete d.about,
  (d) => (d.tags = ['ruin']),
  (d) => delete d.tags,
  (d) => (d.place.x += R() * 10 - 5),
  (d) => (d.place.x += 0.003),
  (d) => (d.place.px += pick([1, -1, 900, -4000])),
  (d) => (d.place.py = pick([499, 500, -2000, 7000])),
  (d) => (d.place.y += R() * 3),
  (d) => (d.place.ground = 'absolute'),
  (d) => (d.place.r = [0, Math.sin(R()), 0, Math.cos(R())]),
  (d) => (d.place.r = d.place.r.map((c) => c * 1.0005)),
  (d) => (d.place.r = d.place.r.map((c) => -c)),
  (d) => (d.place.s = pick([1.00005, 2, 0.5, 100])),
  (d) => (d.parts[0].mesh = SHA('f')),
  (d) => (d.parts[0].t = [R() * 0.01, 0, 0]),
  (d) => (d.parts[1].r = [0, 0, Math.sin(0.3), Math.cos(0.3)]),
  (d) => (d.parts[1].s = [2.001, 1, 2]),
  (d) => (d.parts[0].materials[0].cutoff = 0.25),
  (d) => (d.parts[0].collide = 'none'),
  (d) => (d.parts[1].shadow = true),
  (d) => (d.parts[1].name = 'Roof'),
  (d) => (d.parts[0].name = ''),
  (d) => (d.parts[0].key = 'plinth'),
  (d) => d.parts.push({ ...clone(d.parts[1]), key: 'spire', name: 'Spire' }),
  (d) => d.parts.shift(),
  (d) => d.parts.push({ ...clone(d.parts[0]), name: 'Twin' }),
  (d) => (d.lights = []),
  (d) => delete d.lights,
  (d) => (d.lights[0].radius = 9),
  (d) => (d.marker = { show: false }),
  (d) => delete d.marker,
  (d) => (d.marker.label = 'Spire'),
  (d) => (d.marker = { show: true }),
];
for (const c of CHANGES) {
  const a = base();
  c(a);
  diff(base(), a);
  diff(a, base());
}
for (let i = 0; i < 120; i++) {
  const b = base(), a = base();
  for (let j = 0, k = 1 + Math.floor(R() * 4); j < k; j++) tryOr(() => pick(CHANGES)(R() < 0.7 ? a : b));
  diff(b, a);
}
const marked = base();
delete marked.marker;
const shown = base();
shown.marker = { show: false };
diff(marked, shown);

// ---- a texture's header -------------------------------------------------------------------------------------------
const hex = (b) => Buffer.from(b).toString('hex');
const u32be = (v) => [(v >>> 24) & 255, (v >>> 16) & 255, (v >>> 8) & 255, v & 255];
const png = (w, h, n = 33) => {
  const b = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, 0x49, 0x48, 0x44, 0x52, ...u32be(w), ...u32be(h), 8, 6, 0, 0, 0];
  while (b.length < n) b.push(0);
  return b.slice(0, n);
};
const seg = (m, body) => [0xff, m, ((body.length + 2) >> 8) & 255, (body.length + 2) & 255, ...body];
const sof = (m, w, h) => seg(m, [8, h >> 8, h & 255, w >> 8, w & 255, 3, 1, 0x22, 0, 2, 0x11, 1, 3, 0x11, 1]);
const jpeg = (...parts) => [0xff, 0xd8, ...parts.flat()];
const riff = (chunk, body) => {
  const b = [...Buffer.from('RIFF'), 0, 0, 0, 0, ...Buffer.from('WEBP'), ...Buffer.from(chunk), 0, 0, 0, 0, ...body];
  while (b.length < 30) b.push(0);
  return b;
};
const vp8 = (w, h) => riff('VP8 ', [0, 0, 0, 0, 0, 0, 0, 0x9d, 0x01, 0x2a, w & 255, (w >> 8) & 255, h & 255, (h >> 8) & 255]);
const vp8l = (w, h, magic = 0x2f) => {
  const bits = ((w - 1) & 0x3fff) | (((h - 1) & 0x3fff) << 14);
  return riff('VP8L', [magic, bits & 255, (bits >>> 8) & 255, (bits >>> 16) & 255, (bits >>> 24) & 255]);
};
const vp8x = (w, h) => riff('VP8X', [0, 0, 0, 0, (w - 1) & 255, ((w - 1) >> 8) & 255, ((w - 1) >> 16) & 255, (h - 1) & 255, ((h - 1) >> 8) & 255, ((h - 1) >> 16) & 255]);
const IMAGES = [
  [], [0xff], [0xff, 0xd8], [0xff, 0xd8, 0xff, 0xc0], png(64, 32), png(64, 32, 32), png(0, 5), png(4096, 4096), png(4097, 1),
  png(0xffffffff, 1), png(1, 0x80000000), [...png(8, 8, 12), 0x49, 0x48, 0x44, 0x53, ...new Array(17).fill(0)],
  jpeg(seg(0xe0, new Array(14).fill(0)), sof(0xc0, 640, 480), new Array(4).fill(0)),
  jpeg([0xff, 0xff, 0xff], sof(0xc2, 100, 50), [0, 0, 0]),
  jpeg([0xff, 0xd0, 0xff, 0x01], seg(0xc4, [1, 2, 3, 4]), sof(0xc1, 4096, 1), [0, 0]),
  jpeg(seg(0xc8, [0, 0, 0, 0, 0, 0, 0, 0]), seg(0xcc, [0, 0, 0, 0, 0, 0, 0]), sof(0xcf, 5000, 10), [0]),
  jpeg(seg(0xda, new Array(12).fill(0)), sof(0xc0, 8, 8)),
  jpeg(seg(0xd9, new Array(12).fill(0))),
  jpeg([0xff, 0xe1, 0, 1], new Array(20).fill(0)),
  jpeg([0x00, 0xe1, 0, 4], new Array(20).fill(0)),
  jpeg(seg(0xe0, new Array(30).fill(0))),
  jpeg(sof(0xc0, 0, 10), [0, 0]),
  jpeg(seg(0xe0, new Array(2).fill(0)), [0xff, 0xc0, 0, 17, 8, 0, 4]),
  vp8(320, 200), vp8(0x7fff, 10), vp8(4096, 0), vp8l(4096, 4096), vp8l(1, 1, 0x2e), vp8l(16384, 2), vp8x(4096, 300),
  vp8x(1 << 24, 3), riff('VP8Q', []), [...riff('VP8 ', []).slice(0, 23), 0x9d, 0x01, 0x2b, 0, 0, 0, 0],
  [...Buffer.from('RIFF'), 0, 0, 0, 0, ...Buffer.from('WEBP')],
];
for (const b of IMAGES) P.put('image', { hex: hex(b) }, poiImageMetaOf(Uint8Array.from(b)));
for (let i = 0; i < 120; i++) {
  const b = Uint8Array.from(pick(IMAGES.filter((x) => x.length > 8)));
  for (let k = 0; k < 1 + Math.floor(R() * 2); k++) b[Math.floor(R() * b.length)] = pick([0, 0xff, 0xc0, 0xd8, 0xda, 1, Math.floor(R() * 256)]);
  P.put('image', { hex: hex(b) }, poiImageMetaOf(b));
}
P.put('image', { big: 16 * 1024 * 1024 + 1 }, poiImageMetaOf(new Uint8Array(16 * 1024 * 1024 + 1)));
P.put('image', { big: 16 * 1024 * 1024 }, poiImageMetaOf(new Uint8Array(16 * 1024 * 1024)));
for (const b of [png(16, 16), jpeg(sof(0xc0, 8, 8), [0, 0]), vp8x(9, 9), [1, 2, 3]])
  P.put('assetName', { sha: SHA('9'), hex: hex(b) }, packAssetName(SHA('9'), Uint8Array.from(b)));

// ---- a pack's own rules --------------------------------------------------------------------------------------------
const pack = (pois, shelf) => {
  const ps = pois.map(parsed), ss = shelf.map(parsed);
  P.put('pack', { pois: ps.map(ref), shelf: ss.map(ref) }, packRefusal({ pois: ps, shelf: ss }));
};
const named = (id, name) => Object.assign(base(), { id, name });
const shelved = (id, name) => Object.assign(shelfBase(), { id, name });
pack([], []);
pack([base()], [shelfBase()]);
pack([base(), setPath(base(), ['place', 'px'], 9000)], []);
pack([base()], [shelfBase(), setPath(shelfBase(), ['name'], 7)]);
pack([shelfBase()], []);
pack([], [setPath(shelfBase(), ['name'], DEL)]);
pack([named('poi-000000000001', 'A'), named('poi-000000000002', 'B'), named('poi-000000000001', 'C')], []);
pack([named('poi-000000000001', 'A')], [shelved('lib-000000000001', 'X'), shelved('lib-000000000001', 'Y')]);
pack([named('poi-000000000001', 'A'), named('poi-000000000001', 'B')], [shelved('lib-000000000001', 'X'), shelved('lib-000000000001', 'Y')]);
for (const [np, ns] of [[501, 0], [500, 2001], [0, 2001]])
  P.put('packMany', { pois: np, shelf: ns }, packRefusal({ pois: new Array(np).fill(null), shelf: new Array(ns).fill(null) }));
for (const names of [
  [], ['pack.json'], ['a/pack.json', 'a/assets/x.mesh'], ['a/pack.json', 'b/x'], ['__MACOSX/a', 'Shrine/pack.json', 'Shrine/assets/y.png'],
  ['Shrine/assets/y.png', 'Shrine/pack.json'], ['Shrine/assets/y.png'], ['/pack.json'], ['x', 'pack.json'], ['a/b/pack.json', 'a/b/c'],
  ['a/b/pack.json'], ['__MACOSX/pack.json'], ['a//pack.json', 'a//x'],
])
  P.put('packRoot', { names }, packRoot(names));

console.log(`actors/poi: ${P.done()} cases`);
