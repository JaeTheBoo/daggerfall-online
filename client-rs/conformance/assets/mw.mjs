// Morrowind-format readers (src/formats/morrowind) on the repo's generated fixtures (test/fixtures/mw/, written by
// generate.py, ours and allowed in git) and, when MW_DATA_PATH names a Morrowind "Data Files" folder, on the
// player's own data. Writes names, counts and FNV-1a hashes of canonical JSON only; crates/dfo-mw/tests matches them.
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { fnv } from './_util.mjs';
import { canon, canonHash } from './_canon.mjs';
import { MwBsaFile } from '../../../src/formats/morrowind/mwBsaFile.js';
import { parseEsm } from '../../../src/formats/morrowind/mwEsmFile.js';
import { parseNif } from '../../../src/formats/morrowind/mwNifFile.js';
import { decodeDds } from '../../../src/formats/morrowind/mwDdsFile.js';
import { flattenNif } from '../../../src/formats/morrowind/mwNifMesh.js';
import {
  collectTextKeys,
  parseAnimGroups,
  extractTracks,
  sampleTrack,
  normalizeTextKeys,
  clipGroups,
  resetClip,
  advanceClip,
  isLoopingAnimation,
  getStartTime,
  animVelocity,
} from '../../../src/formats/morrowind/mwAnim.js';
import {
  buildSkeleton,
  poseSkeleton,
  skeletonSpaceMatrices,
  skinBatch,
  accumRootRef,
  GRAPH_ROOT,
} from '../../../src/formats/morrowind/mwSkin.js';
import { assembleNpc } from '../../../src/formats/morrowind/mwNpc.js';
import { bindPart, nodeTransformOf, boneOffsetOf } from '../../../src/formats/morrowind/mwCharacter.js';
import { transferSkin, sourceSkin, fitLift, liftBatch } from '../../../src/formats/morrowind/mwSkinTransfer.js';

const here = dirname(fileURLToPath(import.meta.url));
export const FIXTURES = join(here, '../../../test/fixtures/mw');
const bytes = (p) => new Uint8Array(readFileSync(p));
const sortedObj = (m) => Object.fromEntries([...m].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)));
const f32 = (a) => (a ? fnv(Float32Array.from(a)) : null);
const u16 = (a) => (a ? fnv(Uint16Array.from(a)) : null);
/** Sample times a track or a pose is checked at. */
export const TIMES = [-0.5, 0, 0.1, 0.25, 0.5, 0.75, 1, 1.7, 3];

export function esmCanon(esm) {
  return {
    header: esm.header,
    bodies: sortedObj(esm.bodies),
    races: sortedObj(esm.races),
    npcs: sortedObj(esm.npcs),
    creatures: sortedObj(esm.creatures),
    skipped: sortedObj(esm.skipped),
    recordCount: esm.recordCount,
  };
}

function batchCanon(nif, b) {
  return {
    name: b.name,
    shape: nif.records.indexOf(b.ref),
    chain: b.chain.map((r) => nif.records.indexOf(r)),
    animFlags: b.animFlags,
    skinned: b.skinned,
    skin: b.skin ? canonHash(b.skin) : null,
    positions: f32(b.positions),
    normals: f32(b.normals),
    uvs: f32(b.uvs),
    colors: f32(b.colors),
    indices: u16(b.indices),
    material: canonHash(b.material),
    parentRef: b.parentRef,
  };
}

function meshOf(nif) {
  const effects = [];
  const batches = flattenNif(nif, { effects }).map((b) => batchCanon(nif, b));
  return {
    batches,
    effects: effects.map((e) => ({
      shape: e.ref,
      world: canonHash(e.world),
      props: e.props.map((p) => nif.records.indexOf(p)),
      animFlags: e.animFlags,
      parentRef: e.parentRef,
    })),
  };
}

function clipOf(keys, group, opts) {
  const s = resetClip(keys, group, opts);
  if (!s.ok) return { error: s.reason };
  delete s.ok;
  const start = canonHash(s);
  const fired = [];
  for (let i = 0; i < 40; i++) advanceClip(s, keys, 0.07, (text, time, mine) => fired.push([text, time, mine]));
  delete s.ok;
  return { start, fired: canonHash(fired), end: canonHash(s) };
}

function animOf(nif) {
  const textKeys = collectTextKeys(nif);
  const groups = [...parseAnimGroups(textKeys)].map(([n, g]) => [n, { ...g, markers: [...g.markers] }]);
  const tracks = {};
  for (const [name, t] of [...extractTracks(nif)].sort()) {
    const lo = t.startTime;
    const hi = t.stopTime;
    const times = [...TIMES, lo, hi, (lo + hi) / 2, lo + (hi - lo) / 3];
    tracks[name] = { track: canonHash(t), samples: canonHash(times.map((tm) => sampleTrack(t, tm))) };
  }
  const keys = normalizeTextKeys(textKeys);
  const clips = {};
  for (const g of clipGroups(keys)) {
    clips[g] = {
      once: clipOf(keys, g, {}),
      loop: clipOf(keys, g, { loopFallback: true, startPoint: 0.25, loopCount: 2 }),
      fromLoopStart: clipOf(keys, g, { start: 'loop start', stop: 'loop stop' }),
      looping: isLoopingAnimation(keys, g),
      startTime: getStartTime(keys, g),
      velocity: animVelocity(keys, extractTracks(nif).get('bip01') ?? null, g),
    };
  }
  return { textKeys: canonHash(textKeys), groups: canonHash(groups), normalized: canonHash(keys), tracks, clips };
}

function nifEntry(buf) {
  let nif;
  try {
    nif = parseNif(buf);
  } catch (e) {
    return { error: String(e.message) };
  }
  const out = { records: nif.records.map((r) => canonHash(r)), roots: nif.roots };
  try {
    out.mesh = meshOf(nif);
  } catch (e) {
    out.mesh = { error: String(e.message) };
  }
  try {
    out.anim = animOf(nif);
  } catch (e) {
    out.anim = { error: String(e.message) };
  }
  const bo = boneOffsetOf(nif);
  out.boneOffset = bo;
  out.arrowBone = nodeTransformOf(nif, 'ArrowBone') ? canonHash(nodeTransformOf(nif, 'ArrowBone')) : null;
  return out;
}

/** Pose and CPU-skin every skinned batch of `nif` on its own skeleton, driven by `kf`'s tracks (or its own). */
function skinRun(nif, kf) {
  const tracks = extractTracks(kf ?? nif);
  const sk = buildSkeleton(nif);
  const accumRoot = accumRootRef(sk, tracks);
  const batches = flattenNif(nif).filter((b) => b.skinned);
  const out = [];
  for (const t of TIMES) {
    const pose = poseSkeleton(sk, tracks, sampleTrack, t, { accumRoot });
    for (const b of batches) {
      const mats = skeletonSpaceMatrices(sk, pose, b.skin.skeletonRoot);
      const pos = new Float32Array(b.positions.length);
      const nrm = b.normals ? new Float32Array(b.normals.length) : null;
      skinBatch(b, sk, pose, mats, pos, nrm);
      out.push([t, b.name, fnv(pos), nrm ? fnv(nrm) : null]);
    }
  }
  return { accumRoot, poses: canonHash(out) };
}

/** A part bound onto a base skeleton, posed in graph space by `kf` (or rest). */
function bindRun(base, part, kf) {
  const sk = buildSkeleton(base);
  let bound;
  try {
    bound = bindPart(sk, part);
  } catch (e) {
    return { error: String(e.message) };
  }
  const tracks = kf ? extractTracks(kf) : new Map();
  const accumRoot = accumRootRef(sk, tracks);
  const out = [];
  for (const t of [0, 0.5]) {
    const pose = poseSkeleton(sk, tracks, sampleTrack, t, { accumRoot });
    const mats = skeletonSpaceMatrices(sk, pose, GRAPH_ROOT);
    for (const b of bound.skinned) {
      const pos = new Float32Array(b.positions.length);
      skinBatch(b, sk, pose, mats, pos, null);
      out.push([t, b.name, fnv(pos)]);
    }
    for (const b of bound.attached) out.push([t, b.name, canonHash(mats.get(bound.attachRef) ?? null)]);
  }
  return {
    attachRef: bound.attachRef,
    boneOffset: bound.boneOffset,
    missingBones: bound.missingBones,
    skinned: bound.skinned.length,
    attached: bound.attached.length,
    poses: canonHash(out),
  };
}

/** Garments skinned from a body (skinned.nif's own parts plus part.nif's rigid ones as one-bone skins). */
export const GARMENTS = ['armcuff.nif', 'mesh.nif', 'plain.nif', 'weapon.nif', 'part.nif'];
function transferRun(base, part, garmentNif, kf) {
  const sk = buildSkeleton(base);
  const bound = bindPart(sk, base);
  const rigid = bindPart(sk, part);
  const sources = [...bound.skinned, ...rigid.attached.map((b, i) => sourceSkin(b, { attachRef: rigid.attachRef, mirrored: i % 2 === 1, boneOffset: rigid.boneOffset }))];
  const tracks = kf ? extractTracks(kf) : new Map();
  const ctxAt = (t) => {
    const pose = poseSkeleton(sk, tracks, sampleTrack, t, {});
    return { skeleton: sk, pose, mats: skeletonSpaceMatrices(sk, pose, GRAPH_ROOT), skinBatch };
  };
  const ctx = ctxAt(0);
  const garments = flattenNif(garmentNif).filter((b) => !b.skinned);
  const lift = fitLift(garments, sources, ctx);
  const out = [];
  for (const g of garments) {
    const lifted = lift ? liftBatch(g, lift.lift) : g;
    for (const b of transferSkin(lifted, sources, ctx)) {
      const moved = ctxAt(0.5);
      const pos = new Float32Array(b.positions.length);
      skinBatch(b, sk, moved.pose, moved.mats, pos, null);
      out.push([b.name, f32(b.positions), f32(b.normals), f32(b.uvs), u16(b.indices), canonHash(b.skin), fnv(pos)]);
    }
  }
  return { lift, out: canonHash(out), count: out.length };
}

function ddsEntry(buf, levels) {
  try {
    const d = decodeDds(buf, levels ? { levels } : undefined);
    return { width: d.width, height: d.height, mips: d.mips.map((m) => ({ width: m.width, height: m.height, hash: fnv(m.rgba) })) };
  } catch (e) {
    return { error: String(e.message) };
  }
}

function esmEntry(buf) {
  try {
    const esm = parseEsm(buf);
    const npcs = {};
    for (const id of [...esm.npcs.keys()].sort()) {
      try {
        npcs[id] = canonHash(assembleNpc(esm, id));
      } catch (e) {
        npcs[id] = { error: String(e.message) };
      }
    }
    return { hash: canonHash(esmCanon(esm)), npcs };
  } catch (e) {
    return { error: String(e.message) };
  }
}

function bsaEntry(buf, perFile) {
  const a = new MwBsaFile(buf);
  const entries = a.list().map((name) => ({ name, hash: fnv(a.get(name)) }));
  const files = {};
  for (const name of a.list()) {
    const f = perFile(name, a.get(name));
    if (f) files[name] = f;
  }
  return { fileCount: a.fileCount, entries, files };
}

function fileEntry(name, buf) {
  const n = name.toLowerCase();
  if (n.endsWith('.nif') || n.endsWith('.kf')) return { nif: nifEntry(buf) };
  if (n.endsWith('.dds')) return { dds: ddsEntry(buf) };
  if (n.endsWith('.esm') || n.endsWith('.esp')) return { esm: esmEntry(buf) };
  return null;
}

export default function () {
  const out = { fixtures: {}, bsa: {}, skins: {}, binds: {} };
  const loose = readdirSync(FIXTURES).sort();
  const nifs = {};
  for (const name of loose) {
    if (name.endsWith('.bsa')) {
      out.bsa[name] = bsaEntry(bytes(join(FIXTURES, name)), fileEntry);
      continue;
    }
    const e = fileEntry(name, bytes(join(FIXTURES, name)));
    if (!e) continue;
    out.fixtures[name] = e;
    if (e.nif && !e.nif.error) nifs[name] = parseNif(bytes(join(FIXTURES, name)));
  }
  const kfs = Object.keys(nifs).filter((n) => n.endsWith('.kf'));
  const flat = (n) => {
    try {
      return flattenNif(nifs[n]);
    } catch {
      return [];
    }
  };
  const skinned = Object.keys(nifs).filter((n) => flat(n).some((b) => b.skinned));
  for (const s of skinned) {
    for (const k of [null, ...kfs]) out.skins[`${s}|${k ?? ''}`] = skinRun(nifs[s], k && nifs[k]);
  }
  const bases = Object.keys(nifs).filter((n) => /skel|^skinned|^armfp\.nif$/.test(n));
  for (const b of bases) {
    for (const p of Object.keys(nifs).filter((n) => !out.fixtures[n].nif.mesh.error)) {
      for (const k of [null, ...kfs]) out.binds[`${b}|${p}|${k ?? ''}`] = bindRun(nifs[b], nifs[p], k && nifs[k]);
    }
  }
  out.transfers = {};
  for (const g of GARMENTS) {
    for (const k of [null, ...kfs]) {
      out.transfers[`${g}|${k ?? ''}`] = transferRun(nifs['skinned.nif'], nifs['part.nif'], nifs[g], k && nifs[k]);
    }
  }
  // The player's own Morrowind data, when named: archives, records and texture tops, hashes only.
  const data = process.env.MW_DATA_PATH;
  if (data && existsSync(data)) {
    out.mwData = {};
    for (const name of readdirSync(data).sort()) {
      const lower = name.toLowerCase();
      const buf = () => bytes(join(data, name));
      if (lower.endsWith('.bsa')) {
        out.mwData[name] = bsaEntry(buf(), (n, b) => {
          if (n.endsWith('.nif') || n.endsWith('.kf')) {
            try {
              return { records: parseNif(b).records.map((r) => canonHash(r)) };
            } catch (e) {
              return { error: String(e.message) };
            }
          }
          if (n.endsWith('.dds')) return { dds: ddsEntry(b, 1) };
          return null;
        });
      } else if (lower.endsWith('.esm') || lower.endsWith('.esp')) out.mwData[name] = { esm: esmEntry(buf()) };
    }
  }
  return out;
}

export { canon };
