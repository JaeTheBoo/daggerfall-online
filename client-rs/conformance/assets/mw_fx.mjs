// Morrowind particle systems, effect meshes and spell visual plans (mwParticles.js, mwVfx.js, mwSpellFx.js) and the
// character binds that carry particle systems (mwCharacter.js bindPart / bindCreatureModel). Runs on the repo's
// generated fixtures and on synthetic effect NIFs written here (their bytes ride in the output, so the Rust parses
// the same files). The particles' dice are a seeded mulberry32, the same sequence crates/dfo-mw/tests/fx.rs feeds.
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { FIXTURES } from './mw.mjs';
import { fnv } from './_util.mjs';
import { canonHash } from './_canon.mjs';
import { NifOut, WRITERS, NIF_HEADER_LINE, MW_NIF_VERSION } from '../../../tools/nifWrite.mjs';
import { parseNif } from '../../../src/formats/morrowind/mwNifFile.js';
import {
  particleSystemsOf,
  createParticleSystem,
  controllerTime,
  interpColorKey,
  shootDirection,
  planarCollide,
  sphericalCollide,
  packParticleQuads,
  affineInverse,
  affineOrthoNormalize,
  affineScale,
  affineApply,
  PARTICLE_FLOATS,
} from '../../../src/formats/morrowind/mwParticles.js';
import { vfxOf, createVfx, vfxTextures, vfxCapacity, billboardRotation, uvAt, flipIndex, visAt } from '../../../src/formats/morrowind/mwVfx.js';
import {
  mwEffectOf,
  mwEffectsOfSpell,
  mgefColour,
  areaVisualScale,
  actorFxTransform,
  spellFxPlan,
  boltAttitude,
  boltSpin,
} from '../../../src/formats/morrowind/mwSpellFx.js';
import { buildSkeleton } from '../../../src/formats/morrowind/mwSkin.js';
import { bindPart, bindCreatureModel } from '../../../src/formats/morrowind/mwCharacter.js';

/** mulberry32: a 32-bit seed to uniform [0, 1). */
export function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// ---- a writer for the effect records tools/nifWrite.mjs does not carry (mwNifFile.js's field order) ----
const I3 = [1, 0, 0, 0, 1, 0, 0, 0, 1];
const rotZ = (a) => [Math.cos(a), -Math.sin(a), 0, Math.sin(a), Math.cos(a), 0, 0, 0, 1];
const rotX = (a) => [1, 0, 0, 0, Math.cos(a), -Math.sin(a), 0, Math.sin(a), Math.cos(a)];
const net = (o, r) => o.string(r.name ?? '').ref(r.extra ?? -1).ref(r.controller ?? -1);
function av(o, r) {
  net(o, r);
  o.u16(r.flags ?? 0).vec3(r.translation ?? [0, 0, 0]).mat33(r.rotation ?? I3).f32(r.scale ?? 1).vec3([0, 0, 0]);
  o.refList(r.properties ?? []).bool(false);
}
const node = (o, r) => {
  av(o, r);
  o.refList(r.children ?? []).refList([]);
};
const shape = (o, r) => {
  av(o, r);
  o.ref(r.data).ref(r.skin ?? -1);
};
function geom(o, r) {
  const n = r.vertices ? r.vertices.length / 3 : (r.numVertices ?? 0);
  o.u16(n);
  if (r.vertices) o.bool(true).f32Array(r.vertices);
  else o.bool(false);
  o.bool(false).vec3([0, 0, 0]).f32(1);
  if (r.colors) o.bool(true).f32Array(r.colors);
  else o.bool(false);
  o.u16(r.uvs ? 1 : 0).bool(!!r.uvs);
  if (r.uvs) o.f32Array(r.uvs);
  return n;
}
const tc = (o, r) =>
  o
    .ref(r.next ?? -1)
    .u16(r.flags ?? 8)
    .f32(r.frequency ?? 1)
    .f32(r.phase ?? 0)
    .f32(r.startTime ?? 0)
    .f32(r.stopTime ?? 1)
    .ref(r.target ?? -1);
const head = (o, r) => o.ref(r.next ?? -1).ref(-1);
function keys(o, g, dim) {
  const ks = g?.keys ?? [];
  o.u32(ks.length);
  if (!ks.length) return;
  o.u32(g.type ?? 1);
  const val = (v) => (dim === 1 ? o.f32(v) : o.f32Array(v));
  for (const k of ks) {
    o.f32(k.time);
    val(k.value);
    if (g.type === 2) {
      val(k.inTan);
      val(k.outTan);
    } else if (g.type === 3) o.f32Array(k.tbc);
  }
}
function particlesData(o, r) {
  const n = geom(o, r);
  o.u16(r.numParticles ?? 0).f32(r.radius ?? 1).u16(r.numActive ?? 0);
  if (r.sizes) o.bool(true).f32Array(r.sizes);
  else o.bool(false);
  return n;
}
function psys(o, r) {
  tc(o, r);
  o.f32(r.speed ?? 10).f32(r.speedVariation ?? 0).f32(r.declination ?? 0).f32(r.declinationVariation ?? 0);
  o.f32(r.planarAngle ?? 0).f32(r.planarAngleVariation ?? 0).vec3([0, 0, 1]).f32Array(r.initialColor ?? [1, 1, 1, 1]);
  o.f32(r.initialSize ?? 1).f32(r.emitStart ?? 0).f32(r.emitStop ?? 1e9).u8(0);
  o.f32(r.birthRate ?? 0).f32(r.lifetime ?? 1).f32(r.lifetimeVariation ?? 0).u8(r.useBirthRate ?? 0).u8(0);
  o.vec3(r.dims ?? [0, 0, 0]).ref(r.emitter ?? -1).u16(0).f32(0).u16(0).f32(0).f32(0);
  const ps = r.particles ?? [];
  o.u16(ps.length).u16(ps.length);
  for (const p of ps) {
    o.vec3(p.velocity ?? [0, 0, 0]).vec3([0, 0, 0]).f32(p.age ?? 0).f32(p.lifeSpan ?? 0).f32(0).u16(0).u16(p.code ?? 0);
  }
  o.ref(-1).ref(r.modifier ?? -1).ref(r.collider ?? -1).u8(0);
}
const W = {
  ...WRITERS,
  NiNode: node,
  NiBSParticleNode: node,
  NiBSAnimationNode: node,
  NiBillboardNode: node,
  NiSwitchNode: (o, r) => {
    node(o, r);
    o.u32(r.index ?? 0);
  },
  NiTriShape: shape,
  NiTriStrips: shape,
  NiParticles: shape,
  NiAutoNormalParticles: shape,
  NiRotatingParticles: shape,
  NiTriShapeData(o, r) {
    geom(o, r);
    o.u16(r.indices.length / 3).u32(r.indices.length).u16Array(r.indices).u16(0);
  },
  NiTriStripsData(o, r) {
    geom(o, r);
    o.u16(0).u16(r.strips.length).u16Array(r.strips.map((s) => s.length));
    for (const s of r.strips) o.u16Array(s);
  },
  NiParticlesData: particlesData,
  NiAutoNormalParticlesData: particlesData,
  NiRotatingParticlesData(o, r) {
    particlesData(o, r);
    o.bool(false);
  },
  NiParticleSystemController: psys,
  NiBSPArrayController: psys,
  NiGravity(o, r) {
    head(o, r);
    o.f32(r.decay).f32(r.force).u32(r.fieldType).vec3(r.position).vec3(r.direction);
  },
  NiParticleBomb(o, r) {
    head(o, r);
    o.f32(1).f32(2).f32(3).f32(4).u32(0).vec3([0, 0, 0]).vec3([0, 0, 1]);
  },
  NiParticleColorModifier(o, r) {
    head(o, r);
    o.ref(r.colorData);
  },
  NiParticleGrowFade(o, r) {
    head(o, r);
    o.f32(r.grow).f32(r.fade);
  },
  NiParticleRotation(o, r) {
    head(o, r);
    o.u8(0).vec3([0, 1, 0]).f32(1);
  },
  NiPlanarCollider(o, r) {
    head(o, r);
    o.f32(r.bounce).f32(r.height).f32(r.width).vec3(r.position).vec3(r.xVector).vec3(r.yVector);
    o.vec3(r.normal).f32(r.constant);
  },
  NiSphericalCollider(o, r) {
    head(o, r);
    o.f32(r.bounce).f32(r.radius).vec3(r.position);
  },
  NiColorData: (o, r) => keys(o, r.data, 4),
  NiFloatData: (o, r) => keys(o, r.data, 1),
  NiPosData: (o, r) => keys(o, r.data, 3),
  NiUVData: (o, r) => r.groups.forEach((g) => keys(o, g, 1)),
  NiVisData(o, r) {
    o.u32(r.keys.length);
    for (const k of r.keys) o.f32(k.time).u8(k.value);
  },
  NiAlphaController: (o, r) => tc(o, r).ref(r.data),
  NiMaterialColorController: (o, r) => tc(o, r).ref(r.data),
  NiVisController: (o, r) => tc(o, r).ref(r.data),
  NiUVController: (o, r) => tc(o, r).u16(0).ref(r.data),
  NiFlipController: (o, r) => tc(o, r).u32(0).f32(0).f32(r.delta).refList(r.sources),
  NiAlphaProperty: (o, r) => net(o, r).u16(r.flags).u8(r.threshold ?? 0),
  NiVertexColorProperty: (o, r) => net(o, r).u16(0).u32(r.vertexMode).u32(r.lightingMode),
  NiSourceTexture(o, r) {
    net(o, r);
    if (r.fileName === undefined) o.u8(0).u8(0);
    else o.u8(1).string(r.fileName);
    o.u32(5).u32(2).u32(3).u8(1);
  },
};
function writeNif(records, roots = [0]) {
  const o = new NifOut();
  o._push(Buffer.from(NIF_HEADER_LINE, 'latin1'));
  o.u32(MW_NIF_VERSION).u32(records.length);
  for (const rec of records) {
    o.string(rec.type);
    W[rec.type](o, rec);
  }
  o.u32(roots.length);
  for (const r of roots) o.ref(r);
  return new Uint8Array(o.toBuffer());
}

const quad = { vertices: [-1, 0, -1, 1, 0, -1, 1, 0, 1, -1, 0, 1], uvs: [0, 1, 1, 1, 1, 0, 0, 0], indices: [0, 1, 2, 0, 2, 3] };
const lin = (pairs) => ({ type: 1, keys: pairs.map(([time, value]) => ({ time, value })) });

/** A LocalSpace flame: every modifier, both colliders, a keyframed emitter, the property ramps. */
const torch = () => [
  { type: 'NiNode', name: 'Root', children: [1, 12] },
  { type: 'NiBSParticleNode', name: 'Fire', flags: 0xa0, translation: [0, 0, 10], rotation: rotZ(0.5), scale: 1.5, children: [2] },
  { type: 'NiAutoNormalParticles', name: 'Flame', properties: [5, 6, 7, 13], data: 3, controller: 4 },
  { type: 'NiAutoNormalParticlesData', vertices: [0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1], numParticles: 6, radius: 1.5, numActive: 4, sizes: [1, 0.5, 2, 0.75] },
  {
    type: 'NiParticleSystemController', frequency: 1.25, phase: 0.1, stopTime: 3, target: 2,
    speed: 10, speedVariation: 3, declination: 0.3, declinationVariation: 0.2, planarAngle: 1.1, planarAngleVariation: 0.7,
    initialColor: [1, 0.5, 0.2, 0.9], initialSize: 4, emitStart: 0.05, emitStop: 2.5, birthRate: 5, lifetime: 1.2,
    lifetimeVariation: 0.4, dims: [2, 1, 0.5], emitter: 12, modifier: 8, collider: 10,
    particles: [
      { velocity: [1, 0, 0], age: 0.2, lifeSpan: 1, code: 0 },
      { lifeSpan: 0, code: 1 },
      { velocity: [0, 0, 3], age: -0.1, lifeSpan: 2, code: 3 },
      { lifeSpan: 1, code: 9 },
      { velocity: [0, 1, 0], age: 0.5, lifeSpan: 0.6, code: 2 },
      { lifeSpan: 1, code: 1 },
    ],
  },
  { type: 'NiAlphaProperty', flags: 1 | (6 << 1) },
  { type: 'NiTexturingProperty', textures: [{ source: 11 }], controller: 14 },
  { type: 'NiVertexColorProperty', vertexMode: 1, lightingMode: 0 },
  { type: 'NiGravity', next: 9, decay: 0.5, force: 2, fieldType: 0, position: [1, 0, 0], direction: [0, 0.3, -1] },
  { type: 'NiParticleGrowFade', next: 15, grow: 0.2, fade: 0.3 },
  { type: 'NiPlanarCollider', next: 16, bounce: 0.5, height: 4, width: 6, position: [0, 0, -1], xVector: [1, 0, 0], yVector: [0, 1, 0], normal: [0, 0, 1], constant: 1 },
  { type: 'NiSourceTexture', fileName: 'textures\\tx_fire.dds' },
  { type: 'NiNode', name: 'Emitter', translation: [0.5, 0, 2], rotation: rotX(0.4), scale: 2, controller: 17 },
  { type: 'NiMaterialProperty', controller: 18, emissive: [0.2, 0.1, 0], alpha: 0.8 },
  { type: 'NiFlipController', target: 6, delta: 0.3, stopTime: 2, sources: [11, 19] },
  { type: 'NiParticleColorModifier', next: 20, colorData: 21 },
  { type: 'NiSphericalCollider', bounce: 0.8, radius: 3, position: [0, 0, 0] },
  { type: 'NiKeyframeController', target: 12, data: 22, stopTime: 2 },
  { type: 'NiAlphaController', flags: 8 | 2, stopTime: 1.5, data: 23 },
  { type: 'NiSourceTexture', fileName: 'textures\\tx_fire2.dds' },
  { type: 'NiParticleRotation', next: 24 },
  { type: 'NiColorData', data: lin([[0, [1, 1, 0.5, 0]], [0.5, [1, 0.5, 0.2, 1]], [1, [0.3, 0.1, 0, 0]]]) },
  {
    type: 'NiKeyframeData',
    rotationKeys: [{ time: 0, value: [1, 0, 0, 0] }, { time: 2, value: [0.7071, 0, 0, 0.7071] }],
    translations: lin([[0, [0.5, 0, 2]], [2, [0, 1, 3]]]),
    scales: { keys: [] },
  },
  { type: 'NiFloatData', data: lin([[0, 1], [0.75, 0.2], [1.5, 0.9]]) },
  { type: 'NiParticleBomb' },
];

/** A world-frame burst (BSP AtNode, birth rate, point gravity, TBC colour), an inactive system, and an AtVertex one. */
const sparks = () => [
  { type: 'NiNode', name: 'Root', children: [1, 9, 13] },
  { type: 'NiBSParticleNode', name: 'Burst', flags: 0x20, translation: [0, 0, 10], rotation: rotX(0.3), children: [2] },
  { type: 'NiAutoNormalParticles', name: 'Sparks', properties: [5], data: 3, controller: 4 },
  { type: 'NiAutoNormalParticlesData', vertices: new Array(24).fill(0), numParticles: 8 },
  {
    type: 'NiBSPArrayController', flags: 8 | 4, stopTime: 4, speed: 10, speedVariation: 2, declination: 0.5,
    declinationVariation: 0.5, planarAngleVariation: 3.14, initialSize: 2, emitStop: 3, birthRate: 12, lifetime: 0.8,
    lifetimeVariation: 0.2, useBirthRate: 1, emitter: 1, modifier: 6, particles: new Array(8).fill({}),
  },
  { type: 'NiTexturingProperty', textures: [{ source: 8 }] },
  { type: 'NiGravity', next: 7, decay: 0.1, force: 5, fieldType: 1, position: [0, 0, 5], direction: [0, 0, 1] },
  { type: 'NiParticleColorModifier', colorData: 12 },
  { type: 'NiSourceTexture', fileName: 'textures\\vfx_spark.dds' },
  { type: 'NiParticles', name: 'Idle', data: 10, controller: 11 },
  { type: 'NiParticlesData', vertices: null, numParticles: 0 },
  { type: 'NiParticleSystemController', flags: 0 },
  {
    type: 'NiColorData',
    data: {
      type: 3,
      keys: [
        { time: 0, value: [1, 1, 1, 1], tbc: [0.2, -0.3, 0.5] },
        { time: 0.4, value: [1, 0.6, 0.1, 0.8], tbc: [0, 0, 0] },
        { time: 1, value: [0.2, 0, 0, 0], tbc: [-0.5, 0.4, 0.1] },
      ],
    },
  },
  { type: 'NiBSParticleNode', name: 'Vtx', flags: 0xa0, children: [14] },
  { type: 'NiRotatingParticles', name: 'Vertex', data: 15, controller: 16 },
  { type: 'NiRotatingParticlesData', vertices: [0, 0, 0, 0, 0, 1], numParticles: 0, numActive: 2 },
  { type: 'NiBSPArrayController', flags: 8 | 0x10, lifetime: 0, particles: [{ lifeSpan: 1 }, { lifeSpan: 1, code: 1 }, {}] },
];

/** An effect graph: billboards in three modes, visibility, hidden and cut subtrees, a switch, ramps, UV and flip. */
const effect = () => [
  { type: 'NiNode', name: 'Root', properties: [1], children: [2, 5, 7, 8, 10, 11, 13, 15, 17], extra: 30 },
  { type: 'NiTexturingProperty', textures: [{ source: 3 }] },
  { type: 'NiBillboardNode', name: 'Face', translation: [0, 0, 5], scale: 2, properties: [1], children: [4] },
  { type: 'NiSourceTexture', fileName: 'textures\\root.dds' },
  { type: 'NiTriShape', name: 'Quad', data: 20, properties: [21, 22] },
  { type: 'NiBillboardNode', name: 'UpOnly', flags: 1 << 5, rotation: rotZ(0.7), translation: [3, 0, 0], children: [6] },
  { type: 'NiTriShape', name: 'Q2', data: 20, controller: 23 },
  { type: 'NiTriShape', name: 'Tri EditorMarker', data: 20 },
  { type: 'NiBillboardNode', name: 'Rigid', flags: 2 << 5, translation: [0, 4, 0], rotation: rotX(0.2), children: [9] },
  { type: 'NiTriStrips', name: 'Strip', data: 24, properties: [25] },
  { type: 'NiTriShape', name: 'Tri Shadow 1', data: 20 },
  { type: 'NiNode', name: 'Blink', flags: 1, controller: 26, children: [12] },
  { type: 'NiTriShape', name: 'Inner', data: 31, properties: [32] },
  { type: 'NiNode', name: 'Hidden', flags: 1, children: [14] },
  { type: 'NiTriShape', name: 'Gone', data: 20 },
  { type: 'NiNode', name: 'Bounding Box', children: [16] },
  { type: 'NiTriShape', name: 'bb', data: 20 },
  { type: 'NiSwitchNode', name: 'Sw', index: 1, children: [18, 27] },
  { type: 'NiTriShape', name: 'NotShown', data: 20 },
  { type: 'NiNode', name: 'Unused' },
  { type: 'NiTriShapeData', ...quad },
  { type: 'NiMaterialProperty', controller: 33, emissive: [0.1, 0.2, 0.3], ambient: [0.5, 0.5, 0.5], alpha: 0.7 },
  { type: 'NiAlphaProperty', flags: 1 | (6 << 1) | (7 << 5) | 0x200, threshold: 128 },
  { type: 'NiUVController', data: 34, stopTime: 3 },
  { type: 'NiTriStripsData', vertices: quad.vertices, uvs: quad.uvs, strips: [[0, 1, 3, 2], [0, 0, 1], [1, 2]] },
  { type: 'NiTexturingProperty', textures: [{ source: 3, clampMode: 1 }], controller: 35 },
  { type: 'NiVisController', data: 38, stopTime: 1.2 },
  { type: 'NiNode', name: 'Spin', controller: 28, children: [29] },
  { type: 'NiKeyframeController', data: 39, stopTime: 2, flags: 8 | 4 },
  { type: 'NiTriShape', name: 'Spun', data: 31, properties: [32], translation: [0, 0, 1] },
  { type: 'NiStringExtraData', string: 'MRK' },
  { type: 'NiTriShapeData', ...quad, colors: [1, 0, 0, 1, 0, 1, 0, 0.5, 0, 0, 1, 0.25, 1, 1, 1, 1] },
  { type: 'NiVertexColorProperty', vertexMode: 2, lightingMode: 1 },
  { type: 'NiMaterialColorController', flags: 8 | (3 << 4), data: 40, stopTime: 2.5 },
  { type: 'NiUVData', groups: [lin([[0, 0], [3, 1.5]]), lin([[0, 0.25], [1, -0.5]]), lin([[0, 1], [2, 2]]), { keys: [] }] },
  { type: 'NiFlipController', delta: 0.25, stopTime: 1, sources: [3, 36, 37] },
  { type: 'NiSourceTexture' },
  { type: 'NiSourceTexture', fileName: 'textures\\flip2.dds' },
  { type: 'NiVisData', keys: [{ time: 0, value: 1 }, { time: 0.5, value: 0 }, { time: 1, value: 1 }] },
  {
    type: 'NiKeyframeData',
    rotationKeys: [{ time: 0, value: [1, 0, 0, 0] }, { time: 1, value: [0.9239, 0.3827, 0, 0] }, { time: 2, value: [0.7071, 0, 0.7071, 0] }],
    translations: { type: 2, keys: [{ time: 0, value: [0, 0, 0], inTan: [0, 0, 1], outTan: [1, 0, 0] }, { time: 2, value: [0, 0, 4], inTan: [0, 1, 0], outTan: [0, 0, 0] }] },
    scales: lin([[0, 1], [2, 3]]),
  },
  { type: 'NiPosData', data: lin([[0, [1, 0, 0]], [1, [0, 1, 0]], [2.5, [0, 0, 1]]]) },
];

/** A skeleton creature: rigid pieces under bones, a "Tri Bip" debug shape, a particle system on a bone. */
const creature = () => [
  { type: 'NiNode', name: 'Root', children: [1] },
  { type: 'NiNode', name: 'Bip01', translation: [0, 0, 50], children: [2, 5, 7] },
  { type: 'NiNode', name: 'Bip01 Head', translation: [0, 0, 20], rotation: rotZ(0.25), children: [3, 4] },
  { type: 'NiTriShape', name: 'Skull', data: 9 },
  { type: 'NiTriShape', name: 'Tri Bip01 Head', data: 9 },
  { type: 'NiNode', name: 'Bip01 Arm', translation: [10, 0, 0], scale: 1.2, rotation: rotX(-0.6), children: [6] },
  { type: 'NiAutoNormalParticles', name: 'Glow', data: 10, controller: 11, properties: [12] },
  { type: 'NiTriShape', name: 'Body', data: 9 },
  { type: 'NiNode', name: 'Loose' },
  { type: 'NiTriShapeData', ...quad },
  { type: 'NiAutoNormalParticlesData', vertices: [0, 0, 0], numParticles: 4, sizes: [0.5] },
  { type: 'NiParticleSystemController', emitter: 2, birthRate: 3, lifetime: 2, particles: [{}, {}] },
  { type: 'NiAlphaProperty', flags: 1 },
];

const SYNTHETIC = { 'torch.nif': torch(), 'sparks.nif': sparks(), 'effect.nif': effect(), 'creature.nif': creature() };

// ---- runs ----
const hex = (b) => Buffer.from(b).toString('hex');
const aff = (a, t) => ({ a: Float32Array.from(a), t });
const scaled = (m, s) => m.map((v) => v * s);
const F = aff(scaled(rotZ(0.9), 1.5), [3, -2, 7]);
const E = aff(scaled(rotX(-0.35), 2), [0.25, 1, -0.5]);
const BASES = [Float32Array.from(I3), Float32Array.from(rotZ(0.6)), Float32Array.from(rotX(1.2))];
const PLACE = aff(scaled(rotZ(0.3), 2), [100, -40, 5]);
const VIEW = aff(scaled(rotX(-Math.PI / 2), 0.5), [-1, 2, 3]);
const STEPS = [
  [0.1, 0, null, null],
  [0.1, 0.1, null, null],
  [0.2, 0.3, null, null],
  [0.05, null, null, null],
  [0.25, 0.55, F, null],
  [0.25, 0.8, F, E],
  [0.5, 1.3, F, E],
  [0.5, 2.6, null, null],
  [0.7, 7, null, null],
  [0.3, -1, null, null],
];
const guard = (fn) => {
  try {
    return fn();
  } catch (e) {
    return { error: String(e.message) };
  }
};

function particleRun(desc, seed) {
  const sys = createParticleSystem(desc, { rolls: mulberry32(seed) });
  const out = {
    start: canonHash({ quota: sys.quota, rate: sys.rate, emitterToPs: sys.emitterToPs, unsupported: sys.unsupported, frozen: sys.frozen }),
    steps: [],
  };
  for (const [dt, clock, frame, em] of STEPS) {
    sys.update(dt, clock, frame, em);
    out.steps.push(canonHash({ frozen: sys.frozen, enabled: sys.enabled, quads: sys.quads() }));
  }
  const packed = packParticleQuads(sys.quads(), null, { place: (x, y, z) => affineApply(F, x, y, z), sizeScale: affineScale(F) });
  out.packed = fnv(packed.packed.subarray(0, packed.count * PARTICLE_FLOATS));
  return out;
}

const streamCanon = (r) => ({
  time: r.time,
  done: r.done,
  streams: r.streams.map((s) => ({
    key: s.key,
    count: s.count,
    packed: fnv(s.packed.subarray(0, s.count * PARTICLE_FLOATS)),
    drawState: canonHash(s.drawState),
    texture: s.texture,
  })),
});

function vfxRun(nif, seed) {
  const desc = vfxOf(nif);
  const out = {
    nodes: canonHash([...desc.nodes.values()]),
    shapes: canonHash(desc.shapes),
    particles: canonHash(desc.particles),
    length: desc.length,
    textures: vfxTextures(desc),
    capacity: [...vfxCapacity(desc).entries()],
  };
  const rolls = mulberry32(seed);
  const a = createVfx(desc, { rolls });
  out.plain = [];
  for (const dt of [0.1, 0.1, 0.3, 0.5, 1, 2]) out.plain.push(streamCanon(a.update(dt)));
  const b = createVfx({ ...desc, length: Math.max(desc.length, 1) }, { rolls, loop: true, textureOverride: 'textures\\ptex.dds' });
  out.looped = [];
  const place = PLACE;
  const view = VIEW;
  const eye = { position: [10, -60, 30], look: [0, 1, -0.2], up: [0, 0, 1] };
  for (let i = 0; i < 8; i++) {
    const opts = i % 3 === 0 ? { place } : i % 3 === 1 ? { place, view, eye } : { view, eye: { ...eye, position: [0, 0, 0] } };
    out.looped.push(streamCanon(b.update(0.17 * (i + 1), opts)));
  }
  return out;
}

function nifRuns(nif, seed) {
  const out = {};
  out.systems = guard(() => particleSystemsOf(nif).map((d) => canonHash(d)));
  out.hidden = guard(() => {
    const all = particleSystemsOf(nif, { includeHidden: true });
    return { descs: all.map((d) => canonHash(d)), runs: all.map((d, i) => particleRun(d, seed + i)) };
  });
  out.vfx = guard(() => vfxRun(nif, seed + 100));
  const sk = buildSkeleton(nif);
  out.self = guard(() => {
    const b = bindPart(sk, nif);
    return b.effects.map((d) => canonHash(d));
  });
  out.creature = guard(() => {
    const c = bindCreatureModel(sk, nif);
    return {
      skinned: c.skinned.map((b) => b.name),
      rigid: c.rigid.map((r) => [r.batch.name, r.attachRef, canonHash(r.pre)]),
      effects: c.effects.map((e) => [canonHash(e.desc), e.attachRef, canonHash(e.pre)]),
      missingBones: c.missingBones,
      dropped: c.dropped,
    };
  });
  return out;
}

function unitRuns() {
  const rolls = mulberry32(99);
  const timings = [0, 2, 4, 6].flatMap((extrapolation) => [
    { frequency: 1.5, phase: 0.25, startTime: 0.5, stopTime: 2, extrapolation },
    { frequency: 1, phase: 0, startTime: 1, stopTime: 1, extrapolation },
  ]);
  const values = [-3.3, -1, 0, 0.4, 1, 2.5, 7.77, 100.1];
  const ct = timings.map((c) => values.map((v) => controllerTime(c, v)));
  const shots = [];
  for (let i = 0; i < 40; i++) shots.push(shootDirection((rolls() - 0.5) * 8, (rolls() - 0.5) * 8));
  const planar = { bounce: 0.5, height: 4, width: 6, position: [0, 0, -1], xVector: [1, 0, 0], yVector: [0, 1, 0], normal: [0, 0.5, 0.75], constant: 1 };
  const sphere = { bounce: 0.75, radius: 3, position: [0.5, 0, 0] };
  const collide = [];
  for (let i = 0; i < 60; i++) {
    const pos = [(rolls() - 0.5) * 8, (rolls() - 0.5) * 8, (rolls() - 0.5) * 8];
    const vel = [(rolls() - 0.5) * 20, (rolls() - 0.5) * 20, (rolls() - 0.5) * 20];
    collide.push([planarCollide(planar, pos, vel, 0.5), sphericalCollide(sphere, pos, vel, 0.5)]);
  }
  collide.push([sphericalCollide(sphere, [0, 0, 0], [0, 0, 0], 1)]);
  const colourKeys = [
    { time: 0, value: [1, 0, 0, 1], inTan: [0, 0, 0, 0], outTan: [1, 1, 0, 0], tbc: null },
    { time: 0.5, value: [0, 1, 0, 0.5], inTan: [0, 1, 1, 0], outTan: [0, 0, 0, 0], tbc: null },
    { time: 1, value: [0, 0, 1, 0], inTan: [0, 0, 0, 1], outTan: [0, 0, 0, 0], tbc: null },
  ];
  const colours = [1, 2, 5].map((type) => [-0.5, 0, 0.2, 0.5, 0.75, 1, 2].map((t) => interpColorKey(colourKeys, t, type)));
  colours.push([interpColorKey([], 0.5)]);
  const affs = [F, E, aff([0, 0, 0, 0, 0, 0, 0, 0, 0], [1, 2, 3])].map((m) => [affineInverse(m), affineOrthoNormalize(m), affineScale(m)]);
  const bill = [];
  for (const mode of [0, 1, 2, 3])
    for (const base of BASES)
      bill.push(
        billboardRotation(mode, base, [1, 2, 3], [5, -10, 4], [0, 1, 0], [0, 0, 1]),
        billboardRotation(mode, base, [1, 2, 3], [1, 2, 3], [0, 0, 1], [0, 0, 1]),
      );
  const uv = [uvAt(0.25, 0.75, {}), uvAt(0.1, 0.9, { uTrans: 0.5, vTrans: -0.25, uScale: 2, vScale: 0.5 })];
  const flips = [];
  for (const [t, d, n] of [[0.3, 0.1, 4], [-0.35, 0.1, 4], [1, 0, 3], [5, 0.25, 0], [0.99, 0.33, 3]]) flips.push(flipIndex(t, d, n));
  const visKeys = [{ time: 0, value: 1 }, { time: 0.5, value: 0 }, { time: 1, value: 1 }];
  const vis = [-1, 0, 0.25, 0.5, 0.75, 1, 3].map((t) => visAt(visKeys, t)).concat([visAt([], 1)]);
  return canonHash({ ct, shots, collide, colours, affs, bill, uv, flips, vis });
}

/** Math.sin, cos, exp, atan2 and asin over the ranges the effects feed them, and their edges. */
function mathRuns() {
  const rolls = mulberry32(7);
  const xs = [0, -0, 1, -1, 0.5, Math.PI / 4, Math.PI / 2, Math.PI, 3 * Math.PI / 4, 1e-9, 1e-300, 709, -745, 800, -800, Infinity, -Infinity, NaN];
  for (const scale of [1, 4, 30, 1000, 1e6]) for (let i = 0; i < 400; i++) xs.push((rolls() - 0.5) * 2 * scale);
  const unit = xs.filter((x) => !(Math.abs(x) > 1));
  for (let i = 0; i < 400; i++) unit.push((rolls() - 0.5) * 2);
  return canonHash({
    sin: xs.map(Math.sin),
    cos: xs.map(Math.cos),
    exp: xs.map(Math.exp),
    asin: unit.map(Math.asin),
    atan2: xs.map((y, i) => Math.atan2(y, xs[(i * 7 + 3) % xs.length])),
  });
}

function spellRuns() {
  const grid = [];
  for (let type = 0; type < 48; type++)
    for (const subType of [undefined, 0, 1, 2, 3, 4, 8, 9, 255, 300])
      for (const element of [-1, 0, 1, 2, 3, 4])
        for (const school of [22, 23, 24, 25, 26, 27, 5]) grid.push(mwEffectOf({ type, subType }, element, school));
  grid.push(mwEffectOf(null), mwEffectOf(undefined, 2));
  const spells = [
    {},
    { element: 0 },
    { element: 7, effects: [] },
    { element: 1, effects: [{ type: 1, subType: 0 }, null, { type: 10, subType: 8 }], rangeType: 2 },
    { element: 4, effects: [{ type: 1, subType: 0 }], rangeType: 4 },
    { element: 2, effects: [{ type: 14 }, { type: 99, subType: 3 }, { type: 15 }], rangeType: 0 },
    { element: 3, effects: [{ type: 1, subType: 0 }, { type: 1, subType: 1 }], rangeType: 2 },
    { effects: [{ type: 50 }, { type: 51 }, { type: 52 }], rangeType: 4 },
  ];
  const schoolOf = (e) => (e.type % 2 ? 23 : 25);
  const ofSpells = spells.map((sp) => [mwEffectsOfSpell(sp), mwEffectsOfSpell(sp, schoolOf)]);
  const mgefs = new Map([
    [14, { casting: 'VFX_DestructCast', bolt: 'VFX_DestructBolt', hit: 'VFX_DestructHit', area: 'VFX_DestructArea', particle: 'vfx_firealpha.tga', color: [255, 64, 0], flags: 0 }],
    [16, { casting: 'VFX_FrostCast', bolt: '', hit: 'vfx_frosthit', area: 'VFX_DestructArea', particle: 'vfx_frost.tga', color: [0, 128, 255], flags: 0x800 }],
    [75, { casting: 'VFX_RestoreCast', bolt: 'VFX_RestoreBolt', hit: '', area: 'vfx_missing', particle: '', color: [10, 200, 10], flags: 0x20 }],
    [23, { casting: 'VFX_DestructCast', bolt: 'VFX_DestructBolt', hit: 'VFX_DestructHit', area: 'VFX_DestructArea', particle: 'vfx_firealpha.tga', flags: 0 }],
    [10, { casting: 'VFX_AltCast', particle: 'vfx_alt.tga', color: [50, 60, 70] }],
  ]);
  const MODELS = new Map([
    ['vfx_destructcast', 'meshes/e/cast_dst.nif'],
    ['vfx_destructbolt', 'meshes/e/bolt_dst.nif'],
    ['vfx_destructhit', 'meshes/e/hit_dst.nif'],
    ['vfx_destructarea', 'meshes/e/area_dst.nif'],
    ['vfx_frostcast', 'meshes/e/cast_dst.nif'],
    ['vfx_frosthit', 'meshes/e/hit_frost.nif'],
    ['vfx_restorecast', 'meshes/e/cast_rst.nif'],
    ['vfx_restorebolt', ''],
    ['vfx_defaultbolt', 'meshes/e/bolt_default.nif'],
    ['vfx_defaulthit', 'meshes/e/hit_default.nif'],
    ['vfx_defaultcast', 'meshes/e/cast_default.nif'],
    ['vfx_hands', 'meshes/e/hands.nif'],
  ]);
  const modelOf = (id) => MODELS.get(id) ?? null;
  const noHands = (id) => (id === 'vfx_hands' ? null : modelOf(id));
  const plans = spells.flatMap((sp) => [
    spellFxPlan(sp, mgefs, modelOf),
    spellFxPlan(sp, mgefs, noHands, { schoolOf }),
    spellFxPlan(sp, null, modelOf),
  ]);
  const colours = [null, { color: [255, 0, 128] }, { color: [10, 20, 30], flags: 0x800 }, { flags: 0x820 }].map(mgefColour);
  const area = [[0, 64], [1, 64], [3.5, 70], [12, 69.99125109]].map(([r, u]) => areaVisualScale(r, u));
  const actors = [[1.8, 0.4], [0.5, 0.3], [3, 2.4], [1.2, 1.5], [2, 0.1]].map(([h, r]) => actorFxTransform(h, r, 69.99125109));
  const dirs = [[0, 1, 0], [1, 0, 0], [0, 0, 1], [0, 0, -2], [0.3, -0.8, 0.5], [0, 0, 0], [-1, -1, 0.1]];
  const bolts = dirs.map(boltAttitude);
  const spins = [0, 0.1, 0.25, 0.5, 1.3, -0.7].map(boltSpin);
  return canonHash({ grid, ofSpells, plans, colours, area, actors, bolts, spins });
}

export default function () {
  const files = {};
  for (const name of readdirSync(FIXTURES).sort()) {
    if (name.endsWith('.nif') || name.endsWith('.kf')) files[name] = new Uint8Array(readFileSync(join(FIXTURES, name)));
  }
  const synthetic = {};
  for (const [name, recs] of Object.entries(SYNTHETIC)) {
    synthetic[name] = writeNif(recs);
    files[name] = synthetic[name];
  }
  const nifs = {};
  let seed = 1;
  for (const [name, bytes] of Object.entries(files)) {
    let nif;
    try {
      nif = parseNif(bytes);
    } catch {
      continue;
    }
    nifs[name] = nifRuns(nif, seed);
    seed += 1000;
  }
  // a part's particle systems bound onto other skeletons
  const binds = {};
  for (const base of ['armskel.nif', 'creature.nif', 'skinned.nif']) {
    const sk = buildSkeleton(parseNif(files[base]));
    for (const part of Object.keys(SYNTHETIC)) {
      binds[`${base}|${part}`] = guard(() => bindPart(sk, parseNif(files[part])).effects.map((d) => canonHash(d)));
    }
  }
  return {
    synthetic: Object.fromEntries(Object.entries(synthetic).map(([n, b]) => [n, hex(b)])),
    nifs,
    binds,
    // the affines and bases the runs use, so the Rust takes the same floats whatever its own cos and sin
    consts: {
      ...Object.fromEntries(Object.entries({ F, E, PLACE, VIEW }).map(([k, m]) => [k, { a: [...m.a], t: m.t }])),
      BASES: BASES.map((b) => [...b]),
    },
    units: unitRuns(),
    maths: mathRuns(),
    spells: spellRuns(),
  };
}
