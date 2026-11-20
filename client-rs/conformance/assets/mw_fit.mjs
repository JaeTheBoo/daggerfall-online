// The display-data fits and decoders of src/formats/morrowind (mwTexture, mwFaceMatch, mwGpuSkin, mwCloakFit) on
// inputs built here: the texture ladder over path/probe sets, TGA and BMP bytes made in code, the repo's fixture.dds,
// portraits and head textures from a seeded stream, and a cloaked body assembled by hand from the vendored retail
// skeleton, the port's own cloak and plate meshes, the vendored addon's scabbards and two fixture parts.
// crates/dfo-mw/tests/fit.rs builds the same inputs and matches these hashes.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { FIXTURES } from './mw.mjs';
import { fnv } from './_util.mjs';
import { canonHash } from './_canon.mjs';
import * as T from '../../../src/formats/morrowind/mwTexture.js';
import * as F from '../../../src/formats/morrowind/mwFaceMatch.js';
import * as G from '../../../src/formats/morrowind/mwGpuSkin.js';
import * as C from '../../../src/formats/morrowind/mwCloakFit.js';
import { parseNif } from '../../../src/formats/morrowind/mwNifFile.js';
import { buildSkeleton, poseSkeleton, skeletonSpaceMatrices, skinBatch, GRAPH_ROOT } from '../../../src/formats/morrowind/mwSkin.js';
import { bindPart, attachmentTransform } from '../../../src/formats/morrowind/mwCharacter.js';
import { hangAffine, placeAtBone, placeNormalsAtBone } from '../../../src/formats/morrowind/mwFirstPerson.js';

const REPO = join(FIXTURES, '../../..');
const disk = (p) => new Uint8Array(readFileSync(join(REPO, p)));
const fr = Math.fround;

/** A seeded stream in [0, 1): a 32-bit LCG, the same in fit.rs. */
export function rng(seed) {
  let h = seed >>> 0;
  return () => {
    h = (Math.imul(h, 1664525) + 1013904223) >>> 0;
    return h / 4294967296;
  };
}

const safe = (f) => {
  try {
    return f();
  } catch (e) {
    return { error: String(e.message ?? e) };
  }
};
const img = (d) => ({ width: d.width, height: d.height, mips: d.mips.map((m) => ({ width: m.width, height: m.height, rgba: fnv(m.rgba) })) });
const f64h = (a) => fnv(Float64Array.from(a));

// ---- texture -----------------------------------------------------------------------------------------------------

export const TEX_PATHS = [
  'Textures\\tx_hand.tga', 'D:\\Bethesda\\Data Files\\Textures\\tx_hand.tga', 'tx_a.tga', 'bookart/x.bmp', 'foo/textures',
  'textures', '//Textures//A//b.TGA', 'mytextures/a.tga', 'textures/sub/noext', 'a.b/c', 'bookart\\sub\\b.tga', '',
  '/textures/tx_a.tga', 'x/textures/textures/y.tga',
];
export const TEX_FILES = ['textures/tx_hand.tga', 'textures/tx_hand.dds', 'textures/a.dds', 'bookart/x.bmp', 'textures/b.tga', 'textures/noext'];
export const ACTOR_PATHS = ['meshes/base_anim_female.1st.nif', 'meshes\\xbase_anim.1st.nif', 'base.nif', 'meshes/a.kf', 'meshes/noext', 'm.x/y'];
export const ACTOR_FILES = ['meshes/xbase_anim_female.1st.kf', 'xbase.kf', 'meshes/xa.kf', 'meshes/xnoext', 'meshes/xxbase_anim.1st.kf'];
export const RES_FILES = ['meshes/tx_hand.nif', 'meshes/tx_a.tga', 'x/b.nif', 'meshes/b.tga'];
const subsets = (files) => Array.from({ length: 1 << files.length }, (_, m) => files.filter((_, i) => m & (1 << i)));

/** A TGA file: the 18-byte header, `id` bytes, the colour map, then `data`. */
export function tga({ type, w, h, depth, desc = 0, cmType = 0, mapStart = 0, mapLen = 0, mapDepth = 0, id = 0, pal = [], data = [] }) {
  const head = [id, cmType, type, mapStart & 255, mapStart >> 8, mapLen & 255, mapLen >> 8, mapDepth, 0, 0, 0, 0, w & 255, w >> 8, h & 255, h >> 8, depth, desc];
  return Uint8Array.from([...head, ...Array.from({ length: id }, (_, i) => i + 1), ...pal, ...data]);
}
/** A BMP file: the file header, a 40-byte info header, the palette quads, then `data` as given. */
export function bmp({ w, h, bpp, pal = [], data = [], compression = 0, magic = [0x42, 0x4d] }) {
  const dataOff = 54 + pal.length;
  const b = new Uint8Array(dataOff + data.length);
  const dv = new DataView(b.buffer);
  b[0] = magic[0];
  b[1] = magic[1];
  dv.setUint32(2, b.length, true);
  dv.setUint32(10, dataOff, true);
  dv.setUint32(14, 40, true);
  dv.setInt32(18, w, true);
  dv.setInt32(22, h, true);
  dv.setUint16(26, 1, true);
  dv.setUint16(28, bpp, true);
  dv.setUint32(30, compression, true);
  b.set(pal, 54);
  b.set(data, dataOff);
  return b;
}
const bytesOf = (seed, n) => {
  const r = rng(seed);
  return Array.from({ length: n }, () => Math.floor(r() * 256));
};

export function tgaCases() {
  return [
    tga({ type: 2, w: 3, h: 2, depth: 24, data: bytesOf(1, 18) }),
    tga({ type: 2, w: 3, h: 2, depth: 32, desc: 0x28, data: bytesOf(2, 24) }),
    tga({ type: 2, w: 4, h: 2, depth: 16, data: bytesOf(3, 16) }),
    tga({ type: 2, w: 4, h: 2, depth: 15, data: bytesOf(4, 16) }),
    tga({ type: 2, w: 2, h: 2, depth: 8, data: bytesOf(5, 4) }),
    tga({ type: 3, w: 3, h: 3, depth: 8, data: bytesOf(6, 9) }),
    tga({ type: 3, w: 3, h: 3, depth: 16, desc: 0x20, data: bytesOf(7, 18) }),
    tga({ type: 1, w: 4, h: 3, depth: 8, cmType: 1, mapStart: 2, mapLen: 4, mapDepth: 24, pal: bytesOf(8, 12), data: [2, 3, 4, 5, 0, 1, 6, 9, 2, 2, 5, 3] }),
    tga({ type: 1, w: 3, h: 2, depth: 16, cmType: 1, mapLen: 3, mapDepth: 15, pal: bytesOf(9, 6), data: [0, 0, 1, 0, 2, 0, 3, 0, 1, 1, 2, 0] }),
    tga({ type: 1, w: 2, h: 2, depth: 8, cmType: 1, mapLen: 2, mapDepth: 32, pal: bytesOf(10, 8), data: [1, 0, 1] }),
    tga({ type: 1, w: 2, h: 2, depth: 8, cmType: 1, mapStart: 1, mapLen: 2, mapDepth: 8, pal: [40, 90], data: [1, 2, 0] }),
    tga({ type: 10, w: 4, h: 3, depth: 24, data: [0x82, 10, 20, 30, 0x01, 1, 2, 3, 4, 5, 6, 0x85, 7, 8, 9, 0x00, 50, 60, 70] }),
    tga({ type: 10, w: 4, h: 3, depth: 32, desc: 0x20, data: [0x83, 1, 2, 3, 4, 0x02, 5, 6, 7, 8, 9, 10] }),
    tga({ type: 9, w: 3, h: 2, depth: 8, cmType: 1, mapLen: 3, mapDepth: 24, pal: bytesOf(11, 9), data: [0x81, 2, 0x03, 0, 1, 2, 1] }),
    tga({ type: 11, w: 3, h: 2, depth: 16, data: [0x85, 99, 128] }),
    tga({ type: 2, w: 3, h: 3, depth: 24, id: 3, data: bytesOf(12, 10) }),
    tga({ type: 1, w: 2, h: 2, depth: 8, data: [0, 1, 0, 1] }),
    tga({ type: 4, w: 2, h: 2, depth: 8, data: [0, 0, 0, 0] }),
    tga({ type: 2, w: 0, h: 2, depth: 24 }),
    new Uint8Array(10),
  ];
}

export function bmpCases() {
  const quads = bytesOf(20, 16);
  return [
    bmp({ w: 5, h: 3, bpp: 8, pal: quads, data: [0, 1, 2, 3, 3, 0, 0, 0, 2, 2, 1, 0, 3, 7, 1, 0, 0, 1, 2, 3, 0, 0, 0, 0] }),
    bmp({ w: 3, h: 3, bpp: 24, data: bytesOf(21, 36) }),
    bmp({ w: 2, h: -3, bpp: 32, data: bytesOf(22, 24) }),
    bmp({ w: 3, h: 2, bpp: 24, data: bytesOf(23, 13) }),
    bmp({ w: 2, h: 2, bpp: 24, compression: 1, data: bytesOf(24, 16) }),
    bmp({ w: 2, h: 2, bpp: 16, data: bytesOf(25, 16) }),
    bmp({ w: 2, h: 2, bpp: 24, magic: [0x42, 0x41], data: bytesOf(26, 16) }),
    bmp({ w: -2, h: 2, bpp: 24, data: bytesOf(27, 16) }),
    new Uint8Array(30),
  ];
}

function texturePart() {
  const out = {};
  out.normalize = TEX_PATHS.map((p) => T.normalizeVfsPath(p));
  out.find = TEX_PATHS.map((p) => [T.findDirectory(T.normalizeVfsPath(p), 'textures'), T.findDirectory(T.normalizeVfsPath(p), 'bookart')]);
  out.ext = TEX_PATHS.map((p) => T.changeExtension(T.normalizeVfsPath(p), 'dds'));
  out.correct = subsets(TEX_FILES).map((files) => TEX_PATHS.map((p) => T.correctTexturePath(p, (q) => files.includes(q))));
  out.actor = subsets(ACTOR_FILES).map((files) => ACTOR_PATHS.map((p) => T.correctActorModelPath(p, (q) => files.includes(q))));
  out.resource = subsets(RES_FILES).map((files) => TEX_PATHS.map((p) => T.correctResourcePath(['meshes', 'x'], p, (q) => files.includes(q), 'nif')));
  out.wrap = [-1, 0, 1, 2, 3, 4, 7].map((c) => T.wrapModes(c));
  out.consts = { top: T.TEXTURE_TOP_LEVEL, ext: T.TEXTURE_EXT, repeat: T.GL_REPEAT, clamp: T.GL_CLAMP_TO_EDGE };
  out.warning = img(T.warningImage());
  out.tga = tgaCases().map((b) => safe(() => img(T.decodeTga(b))));
  out.bmp = bmpCases().map((b) => safe(() => img(T.decodeBmp(b))));
  const dds = new Uint8Array(readFileSync(join(FIXTURES, 'fixture.dds')));
  const t0 = tgaCases()[0];
  const b0 = bmpCases()[1];
  out.decode = [
    ['a.DDS', dds, undefined], ['a.dds', dds, 1], ['x.TGA', t0, undefined], ['dir.v2/x.targa', t0, undefined], ['x.bmp', b0, undefined],
    ['x.png', t0, undefined], ['noext', t0, undefined], ['a.dds', t0, undefined], ['a.tga', b0, undefined],
  ].map(([p, b, levels]) => safe(() => img(T.decodeTextureImage(p, b, levels === undefined ? {} : { levels }))));
  return out;
}

// ---- face --------------------------------------------------------------------------------------------------------

export const facePalette = (i) => ({ r: (i * 53 + 7) & 255, g: (i * 97 + 3) & 255, b: (i * 31 + 11) & 255 });

/** An indexed portrait: a zero frame, hair on top, skin below, a beard band at the chin's centre. */
export function portraitBitmap(w, h, seed, { frame = 2, hair = 10, skin = 40, beard = 10 } = {}) {
  const r = rng(seed);
  const data = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      let v;
      if (x < frame || x >= w - frame || y < frame) v = 0;
      else if (y < h * 0.3) v = hair + Math.floor(r() * 3);
      else if (y > h * 0.8 && x > w * 0.35 && x < w * 0.65) v = beard + Math.floor(r() * 3);
      else if (y > h * 0.6 && (x < w * 0.25 || x > w * 0.75)) v = hair + Math.floor(r() * 3);
      else v = skin + Math.floor(r() * 3);
      data[y * w + x] = v;
    }
  }
  return { width: w, height: h, data };
}
export const texture = (n, seed) => Uint8Array.from(bytesOf(seed, n));
/** A head's shapes: positions in [-5, 5) and UVs in [-1, 2) off the stream. */
export function headShape(n, seed) {
  const r = rng(seed);
  const positions = Float32Array.from({ length: n * 3 }, () => r() * 10 - 5);
  const uvs = Float32Array.from({ length: n * 2 }, () => r() * 3 - 1);
  return { positions, uvs };
}

function facePart() {
  const pal = { get: facePalette };
  const portraits = [
    portraitBitmap(40, 50, 1),
    portraitBitmap(40, 50, 2, { hair: 40, beard: 40 }),
    portraitBitmap(31, 47, 3, { frame: 5, hair: 0x70, skin: 0x20, beard: 0x20 }),
    { width: 4, height: 4, data: new Uint8Array(16) },
    { width: 0, height: 0, data: new Uint8Array(0) },
    { width: 1, height: 1, data: Uint8Array.from([9]) },
  ].map((b) => F.portraitFeatures(b, pal));
  const tex = texture(16 * 16 * 4, 30);
  const shapes = [headShape(60, 31), headShape(25, 32)];
  const flat = { positions: Float32Array.from({ length: 30 }, (_, i) => (i % 3 === 1 ? 2 : i)), uvs: Float32Array.from({ length: 20 }, (_, i) => i / 20) };
  const heads = [
    F.headFeatures(tex, 16, 16, shapes),
    F.headFeatures(tex, 16, 16, [{ positions: shapes[0].positions, uvs: shapes[1].uvs }]),
    F.headFeatures(tex, 16, 16, null),
    F.headFeatures(tex, 16, 16, [flat]),
    F.headFeatures(texture(8 * 12 * 4, 33), 8, 12, [headShape(40, 34)]),
    F.headFeatures(tex, 0, 16, shapes),
    F.headFeatures(null, 16, 16, shapes),
  ];
  const alpha = texture(8 * 8 * 4, 35);
  const hairs = [
    F.hairFeatures(alpha, 8, 8, 3),
    F.hairFeatures(texture(8 * 8 * 4, 36), 8, 8, 7),
    F.hairFeatures(alpha, 8, 8, NaN),
    F.hairFeatures(alpha, 8, 8, Infinity),
    F.hairFeatures(texture(6 * 4 * 4, 37), 6, 4, 3),
    F.hairFeatures(Uint8Array.from({ length: 64 }, (_, i) => (i % 4 === 3 ? 10 : 200)), 4, 4, 5),
    F.hairFeatures(alpha, 0, 8, 1),
  ];
  const headPool = [{ id: 'h0', f: heads[0] }, { id: 'h1', f: null }, { id: 'h2', f: heads[2] }, { id: 'h3', f: heads[4] }, { id: 'h4', f: heads[3] }];
  const hairPool = [{ id: 'r0', f: hairs[0] }, { id: 'r1', f: hairs[1] }, { id: 'r2', f: null }, { id: 'r3', f: hairs[4] }, { id: 'r4', f: hairs[2] }];
  const matches = [
    F.matchFace(portraits[0], headPool, hairPool),
    F.matchFace(portraits[0], headPool, hairPool, { female: true }),
    F.matchFace(portraits[1], headPool, hairPool),
    F.matchFace(portraits[2], headPool.slice(2), hairPool.slice(3)),
    F.matchFace(portraits[5], [], []),
    F.matchFace(null, headPool, hairPool),
    F.matchFace(portraits[0], [{ id: '', f: heads[0] }], [{ id: 'only', f: hairs[1] }]),
  ];
  return { portraits, heads, hairs, matches, version: F.FACE_MATCH_VERSION };
}

// ---- the body ----------------------------------------------------------------------------------------------------

export const RETAIL_SKELETON = 'vendor/weapon-sheathing/Data Files/Animations/xbase_anim/xbase_anim_sh.nif';
export const MESHES = 'src/assets/mw/meshes/';
export const SHEATH = 'vendor/weapon-sheathing/Data Files/Meshes/w/';
/** [slot, file, attach bone, mirrored, hang] - in assembly order. */
export const BODY_PARTS = [
  ['cloak', MESHES + 'cloak_red.nif', null, false, null],
  ['cuirass', MESHES + 'steel_plate_cuirass.nif', null, false, null],
  ['pauldron', MESHES + 'steel_plate_pauldron_left.nif', null, false, null],
  ['sheath', SHEATH + 'w_claymore_daedric_sh.nif', 'Bip01 LongBladeTwoClose', false, null],
  ['sheath', SHEATH + 'w_iron_longsword_sh.nif', 'Bip01 LongBladeOneHand', false, null],
  ['cuff', 'test/fixtures/mw/boneoffset.nif', 'Bip01 L Forearm', true, null],
  ['lantern', 'test/fixtures/mw/weapon.nif', 'Bip01 Pelvis', false, { hookLocal: [1, 2, 3], anchor: [0.5, 0.25, -1], rot: [0, -1, 0, 1, 0, 0, 0, 0, 1].map(fr), size: 1.5 }],
];
export const isCloak = (p) => p.slot === 'cloak';
export const isGear = (p) => p.slot === 'sheath';
export const isUnder = (p) => !isCloak(p) && !isGear(p);

/** The hand-built skinned piece: two live bones with weights that do not sum to one, six influences, a missing bone,
 *  a zero weight alone, an untouched vertex, and a zero normal. */
export function casesPiece(sk, negative) {
  const r = rng(negative ? 41 : 40);
  const refs = [...sk.nodes.keys()];
  const m3 = () => Array.from({ length: 9 }, () => fr(r() * 2 - 1));
  const tr = () => ({ rotation: [0.36, 0.48, -0.8, -0.8, 0.6, 0, 0.48, 0.64, 0.6].map(fr), translation: [r() * 3, r() * 3, r() * 3].map(fr), scale: fr(1.1) });
  const positions = Float32Array.from({ length: 7 * 3 }, () => r() * 10 - 5);
  const normals = Float32Array.from({ length: 7 * 3 }, (_, i) => (i >= 18 ? 0 : r() * 4 - 2));
  const uvs = Float32Array.from({ length: 7 * 2 }, () => r());
  const bone = (ref, indices, weights) => ({ ref, name: ref == null ? 'missing' : sk.nodes.get(ref).name.toLowerCase(), invBind: { a: m3(), t: [r(), r(), r()].map(fr) }, indices: Uint16Array.from(indices), weights: Float32Array.from(weights) });
  const bones = negative
    ? [bone(refs[3], [0, 1, 2], [0.7, -0.4, 1]), bone(refs[8], [0, 1, 3], [0.5, 1.2, 1])]
    : [
        bone(refs[1], [0, 1, 2], [0.61, 0.13, 0.2]), bone(refs[2], [0, 1], [0.27, 0.1]), bone(refs[3], [1, 6], [0.1, 0.3]),
        bone(null, [2, 3], [0.5, 0.9]), bone(refs[4], [1, 4, 6], [0.2, 0, 1.1]), bone(refs[5], [1], [0.15]), bone(refs[6], [1], [0.12]),
      ];
  const batch = { positions, normals, uvs, colors: null, material: { textureFile: negative ? null : 'tx_cases.dds' }, indices: Uint16Array.from([0, 1, 2, 3, 4, 5, 6, 0, 1]), skin: { transform: tr(), shapeTransform: tr(), skeletonRoot: -1, rootBone: -1, bones } };
  return { slot: negative ? 'negative' : 'cases', bone: null, kind: 'skinned', mirrored: false, batch, source: null, attachRef: null, uvs, material: batch.material, positions: new Float32Array(21), normals: new Float32Array(21), indices: batch.indices };
}

/** The body: every part bound onto the retail skeleton, skinned batches as skinned pieces, the rest rigid. */
export function body({ cases = false } = {}) {
  const skeleton = buildSkeleton(parseNif(disk(RETAIL_SKELETON)));
  const pieces = [];
  for (const [slot, file, bone, mirrored, hang] of BODY_PARTS) {
    const bound = bindPart(skeleton, parseNif(disk(file)), { attachBone: bone ?? undefined });
    for (const batch of bound.skinned) {
      pieces.push({ slot, bone, kind: 'skinned', mirrored: false, batch, source: null, attachRef: null, uvs: batch.uvs, material: batch.material, positions: new Float32Array(batch.positions.length), normals: batch.normals ? new Float32Array(batch.normals.length) : null, indices: batch.indices });
    }
    for (const batch of bound.attached) {
      pieces.push({ slot, bone, kind: 'rigid', mirrored, hang, batch: null, source: batch.positions, sourceNormals: batch.normals, attachRef: bound.attachRef, boneOffset: bound.boneOffset, uvs: batch.uvs, material: batch.material, positions: new Float32Array(batch.positions.length), normals: batch.normals ? new Float32Array(batch.normals.length) : null, indices: batch.indices });
    }
  }
  if (cases) pieces.push(casesPiece(skeleton, false), casesPiece(skeleton, true));
  return { skeleton, pieces, fns: { poseSkeleton, skelMats: skeletonSpaceMatrices, skinBatch, attachmentTransform } };
}

function quat(m) {
  const tr = m[0] + m[4] + m[8];
  if (tr > 0) { const s = Math.sqrt(tr + 1) * 2; return [s / 4, (m[7] - m[5]) / s, (m[2] - m[6]) / s, (m[3] - m[1]) / s]; }
  if (m[0] > m[4] && m[0] > m[8]) { const s = Math.sqrt(1 + m[0] - m[4] - m[8]) * 2; return [(m[7] - m[5]) / s, s / 4, (m[1] + m[3]) / s, (m[2] + m[6]) / s]; }
  if (m[4] > m[8]) { const s = Math.sqrt(1 + m[4] - m[0] - m[8]) * 2; return [(m[2] - m[6]) / s, (m[1] + m[3]) / s, s / 4, (m[5] + m[7]) / s]; }
  const s = Math.sqrt(1 + m[8] - m[0] - m[4]) * 2;
  return [(m[3] - m[1]) / s, (m[2] + m[6]) / s, (m[5] + m[7]) / s, s / 4];
}
/** mwCloakFit's own pose of turns over the rest. */
export function turnedPose(sk, turns) {
  const rots = new Map();
  for (const [name, [axis, deg]] of Object.entries(turns)) {
    const node = sk.nodes.get(sk.byName.get(name));
    if (!node) continue;
    const rest = node.rest.rotation;
    const a = (deg * Math.PI) / 180, c = Math.cos(a), s = Math.sin(a);
    const r = axis === 'x' ? [1, 0, 0, 0, c, -s, 0, s, c] : axis === 'y' ? [c, 0, s, 0, 1, 0, -s, 0, c] : [c, -s, 0, s, c, 0, 0, 0, 1];
    const m = [0, 1, 2].flatMap((i) => [0, 1, 2].map((j) => rest[i * 3] * r[j] + rest[i * 3 + 1] * r[3 + j] + rest[i * 3 + 2] * r[6 + j]));
    rots.set(name, quat(m));
  }
  return poseSkeleton(sk, new Map([...rots.keys()].map((k) => [k, k])), (k) => ({ rotation: rots.get(k) }), 0, { accumRoot: null });
}
export const POSES = {
  rest: {},
  leanBack10: { 'bip01 spine2': ['z', -10] },
  strideL: { 'bip01 r thigh': ['z', 35], 'bip01 l thigh': ['z', -30], 'bip01 l calf': ['z', 45] },
  walkR: { 'bip01 l thigh': ['z', 22], 'bip01 r thigh': ['z', -20], 'bip01 r calf': ['z', 30] },
  armL: { 'bip01 l upperarm': ['x', 20], 'bip01 l forearm': ['y', -35] },
};

/** poseAssembly's two paths, as the harness takes them: the CPU skins and places every piece, the GPU none. */
export function poseBody(asm, turns, gpu = false) {
  const sk = asm.skeleton;
  const pose = turnedPose(sk, turns);
  const mats = skeletonSpaceMatrices(sk, pose, GRAPH_ROOT);
  asm.cpuSkinned = !gpu;
  if (!gpu) {
    for (const p of asm.pieces) {
      if (p.kind === 'skinned') skinBatch(p.batch, sk, pose, mats, p.positions, p.normals ?? null);
      else {
        const at = attachmentTransform(mats, p.attachRef);
        const placed = p.hang ? hangAffine(at, p.hang) : at;
        placeAtBone(p.source, placed, p.mirrored, p.positions, p.boneOffset);
        if (p.normals && p.sourceNormals) placeNormalsAtBone(p.sourceNormals, placed, p.mirrored, p.normals);
      }
    }
  }
  asm.pose = pose;
  asm.mats = mats;
  if (asm.afterPose) asm.afterPose(asm);
}

/** A piece's eight static floats a corner. */
export function lanesOf(p) {
  const corners = Math.floor(p.indices.length / 3) * 3;
  return Float32Array.from({ length: corners * 8 }, (_, i) => ((i * 7 + p.slot.length) % 13) / 8);
}

const boxOf = (b) => (b ? [b.minX, b.minY, b.minZ, b.maxX, b.maxY, b.maxZ] : null);

function layoutCanon(L) {
  if (!L.ok) return { error: L.reason };
  return {
    entries: L.entries, pairs: L.pairs, most: L.most, width: L.width, height: L.height,
    pieces: L.pieces.length,
    rows: L.rows.map((r) => ({
      kind: r.kind, n: r.n, entry: r.kind === 'skinned' ? r.post : r.entry, boneEntry: r.boneEntry ? Array.from(r.boneEntry) : [],
      pos: fnv(Float32Array.from(r.pos)), nrm: r.nrm ? fnv(r.nrm) : null, infE: fnv(r.infE), infW: fnv(r.infW), postE: fnv(r.postE),
      boxes: [...r.boxes].sort((a, b) => a[0] - b[0]).map(([e, b]) => [e, boxOf(b)]), untouched: boxOf(r.untouched),
      collapse: r.collapse, negative: r.negative, wMin: r.wMin, wMax: r.wMax, corner0: r.corner0,
    })),
  };
}

/** Every piece's every vertex and normal by the shader's law, and every stream corner both ways. */
function shaderLaw(L, asm, packed) {
  const pts = [];
  const nrm = [];
  for (const p of L.pieces) {
    const r = L.byPiece.get(p);
    for (let v = 0; v < r.n; v++) {
      pts.push(...G.skinnedVertex(L, p, v));
      nrm.push(...G.skinnedNormal(L, p, v));
    }
  }
  const corners = [];
  const cn = [];
  const count = packed.stream.length / packed.floats;
  for (let c = 0; c < count; c++) {
    corners.push(...G.skinStreamCorner(packed.stream, packed.floats, L.pairs, c, L.palette));
    cn.push(...G.skinStreamCorner(packed.stream, packed.floats, L.pairs, c, L.palette, undefined, { normal: true }));
  }
  return { vertices: f64h(pts), normals: f64h(nrm), corners: f64h(corners), cornerNormals: f64h(cn) };
}

function gpuPart() {
  const asm = body({ cases: true });
  const L = G.skinLayout(asm.pieces);
  const layout = layoutCanon(L);
  const packed = G.packSkinStream(L, lanesOf);
  const stream = { stream: fnv(packed.stream), floats: packed.floats, ranges: packed.ranges.map((r) => ({ first: r.first, count: r.count, slot: r.slot, piece: asm.pieces.indexOf(r.piece), textureFile: r.textureFile })) };
  const poses = {};
  for (const [name, turns] of Object.entries(POSES)) {
    poseBody(asm, turns, true);
    G.writeSkinPalette(L, asm);
    poses[name] = { palette: fnv(L.palette), bounds: boxOf(asm.bounds), boxes: canonHash(asm.pieces.map((p) => boxOf(p.box))), ...shaderLaw(L, asm, packed) };
  }
  // the CPU pose writes the palette and keeps its own bounds
  poseBody(asm, POSES.strideL);
  asm.bounds = null;
  G.writeSkinPalette(L, asm);
  const cpu = { palette: fnv(L.palette), bounds: asm.bounds };
  const same = [G.skinSamePieces(L, asm.pieces), G.skinSamePieces(L, asm.pieces.slice(1))];
  const sk = asm.skeleton;
  const tooMany = casesPiece(sk, false);
  const refs = [...sk.nodes.keys()];
  tooMany.batch.skin.bones = refs.slice(1, 10).map((ref, i) => ({ ref, name: 'b', invBind: { a: Float32Array.from([1, 0, 0, 0, 1, 0, 0, 0, 1]), t: [0, 0, 0] }, indices: Uint16Array.from([2]), weights: Float32Array.from([0.1 + i / 100]) }));
  const noSkin = { ...casesPiece(sk, false), batch: { positions: new Float32Array(3) } };
  const noSource = { ...asm.pieces.find((p) => p.kind === 'rigid'), source: null };
  const refusals = [[tooMany], [noSkin], [noSource], []].map((ps) => layoutCanon(G.skinLayout(ps)));
  return { layout, stream, poses, cpu, same, refusals, row: G.SKIN_PAL_ROW, max: G.SKIN_MAX_INFLUENCES, staticFloats: G.SKIN_STATIC_FLOATS, floats: [1, 2].map(G.skinStreamFloats) };
}

// ---- the cloak ---------------------------------------------------------------------------------------------------

const groupCanon = (g, asm) => ({
  ref: g.ref, pieces: g.pieces.map((p) => asm.pieces.indexOf(p)), slide: g.slide, contacts: g.contacts,
  tri: fnv(g.tri), w: fnv(g.w), g: fnv(g.g), s: fnv(g.s), need: fnv(g.need),
});

function cloakPart() {
  const asm = body();
  const cloak = asm.pieces.find(isCloak);
  const samples = [C.surfaceSamples(cloak.batch.positions, cloak.indices), C.surfaceSamples(cloak.batch.positions, cloak.indices, 2.5)].map(fnv);
  const sheet = [...C.cloakSheet(cloak.batch.positions, cloak.indices)].sort((a, b) => a[0] - b[0]).map(([k, c]) => [k, c.front, c.frontTri, c.back, c.backTri]);
  const keys = [[0.5, -0.5], [-2.5, 2.4999], [0.49999999999999994, -1.5], [100.2, -7.7]].map(([x, z]) => C.sheetCellKey(x, z));
  poseBody(asm, POSES.rest);
  const L = G.skinLayout(asm.pieces);
  const packed = G.packSkinStream(L, lanesOf);
  const over = C.fitCloakOver(asm, { isCloak, isUnder });
  const fitted = { positions: fnv(cloak.batch.positions), normals: cloak.batch.normals ? fnv(cloak.batch.normals) : null, live: fnv(cloak.positions), liveNormals: cloak.normals ? fnv(cloak.normals) : null };
  const restOnly = C.fitCloakOver(body(), { isCloak, isUnder, poses: [{}], clearance: 2, radius: 5 });
  const same = G.skinSamePieces(L, asm.pieces);
  const gear = C.fitStowedGear(asm, { isCloak, isGear });
  const sources = asm.pieces.filter(isGear).map((p) => [fnv(p.source), p.sourceGen ?? 0, fnv(p.positions)]);
  const moved = G.restreamMovedRows(L, lanesOf).map((m) => [m.offset, fnv(m.data)]);
  const follow = C.followCloak(asm, { isCloak, isGear });
  const groups = follow ? follow.groups.map((g) => groupCanon(g, asm)) : null;
  const poses = {};
  for (const [name, turns] of Object.entries(POSES)) {
    poseBody(asm, turns);
    poses[name] = {
      turns: follow.groups.map((g) => [...g.R, ...g.tr]),
      gear: asm.pieces.filter(isGear).map((p) => fnv(p.positions)),
      cloak: fnv(cloak.positions),
    };
  }
  poseBody(asm, POSES.leanBack10, true);
  G.writeSkinPalette(L, asm);
  const gpu = { palette: fnv(L.palette), bounds: boxOf(asm.bounds), followAt: asm.pieces.map((p) => (p.followAt ? [...p.followAt.a, ...p.followAt.t] : null)), cloak: fnv(cloak.positions) };
  const none = [
    C.fitCloakOver({ ...body(), pieces: body().pieces.filter((p) => !isCloak(p)) }, { isCloak, isUnder }),
    C.fitStowedGear({ ...body(), pieces: body().pieces.filter((p) => !isCloak(p)) }, { isCloak, isGear }),
    C.followCloak({ ...body(), pieces: body().pieces.filter((p) => !isCloak(p)) }, { isCloak, isGear }),
    C.followCloak(body(), { isCloak, isGear: () => false }),
  ];
  const consts = {
    clearance: C.CLOAK_CLEARANCE, push: C.CLOAK_PUSH_LIMIT, ease: C.CLOAK_EASE_RADIUS, hip: C.HIP_PITCH_LIMIT, slung: C.SLUNG_PITCH_LIMIT,
    move: C.SLUNG_MOVE_LIMIT, step: C.SAMPLE_STEP, under: C.SLUNG_UNDER, follow: C.FOLLOW,
    poses: C.CLOAK_FIT_POSES.map((t) => Object.entries(t).map(([name, [axis, deg]]) => [name, axis, deg])),
  };
  return { consts, samples, sheet: canonHash(sheet), cells: sheet.length, keys, stream: fnv(packed.stream), over, restOnly, fitted, same, gear, sources, moved, groups, poses, gpu, none };
}

export default function () {
  return { texture: texturePart(), face: facePart(), gpu: gpuPart(), cloak: cloakPart() };
}
