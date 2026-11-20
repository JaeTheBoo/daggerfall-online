// src/poi/gltfExport.js, src/poi/poiTransfer.js and src/world/chairSeat.js: a small POI's .glb (hashed, and its JSON),
// file names, copy ids, a pack's import into a made store, and chair seats over made probes.
import { write, fnv } from './common.mjs';
import { writeGlb, mirrorQuatX } from '../../../src/poi/gltfExport.js';
import { fileNameOf, copyIdOf, importPack } from '../../../src/poi/poiTransfer.js';
import { chairSeatOf, isChairModel, CHAIR_KIND, chairProbeOver } from '../../../src/world/chairSeat.js';

const mesh = (n, shift) => {
  const positions = [], normals = [], uvs = [], indices = [];
  for (let v = 0; v < n; v++) {
    positions.push(v * 0.5 - shift, (v % 3) * 0.25, -v * 0.125);
    normals.push(v % 2 ? 0 : -0, 1, 0);
    uvs.push(v / n, 1 - v / n);
  }
  for (let i = 0; i + 2 < n; i++) indices.push(i, i + 1, i + 2);
  return { positions: new Float32Array(positions), normals: new Float32Array(normals), uvs: new Float32Array(uvs), indices, submeshes: [{ start: 0, count: 6 }, { start: 6, count: indices.length - 6 }] };
};
const mat = (o) => ({ color: [0.8, 0.5, 0.2, 1], twoSided: false, emissiveColor: [0, 0, 0], alpha: 'opaque', cutoff: 0.5, wrap: ['repeat', 'clamp'], filter: 'linear', uv: { offset: [0, 0], scale: [1, 1], rotation: 0 }, ...o });
const parts = [
  { name: 'Wall', key: 'p1', mesh: mesh(7, 0), t: [1.5, 0, -2], r: [0, 0.3826834, 0, 0.9238795], s: [1, 2, 1],
    materials: [mat({ texture: 'aa'.repeat(32), uv: { offset: [0.25, 0], scale: [2, 1], rotation: 0.5 } }), mat({ emissiveColor: [2, 1, 0.5], emissive: 'bb'.repeat(32), alpha: 'cutout', twoSided: true })] },
  { key: 'p2', mesh: mesh(5, 1), t: [0, 1, 0], r: [0, 0, 0, 1], s: [0.5, 0.5, 0.5],
    materials: [mat({ texture: 'cc'.repeat(32), filter: 'nearest', alpha: 'blend', emissiveColor: [0.4, 0.2, 0] }), mat({ texture: 'dd'.repeat(32) })] },
];
const pictures = new Map([
  ['aa'.repeat(32), { bytes: new Uint8Array([1, 2, 3, 4, 5]), format: 'png' }],
  ['bb'.repeat(32), { bytes: new Uint8Array([9, 8, 7]), format: 'webp' }],
  ['cc'.repeat(32), { bytes: new Uint8Array([6, 6]), format: 'jpeg' }],
]);
const lights = [{ t: [2, 3, -1], color: [1, 0.8, 0.6], radius: 6, intensity: 1.5, flicker: true }, { t: [-0, 1, 0], color: [0.1, 0.2, 0.9], radius: 3, intensity: 0.4 }];
const glb = writeGlb({ name: 'Tower', parts, lights, pictures });
const bare = writeGlb({ name: 'Empty', parts: [] });
const jsonOf = (b) => new TextDecoder().decode(b.subarray(20, 20 + new DataView(b.buffer).getUint32(12, true))).trimEnd();

const names = ['  My Tower: été!  2 ', '???', 'a'.repeat(80), 'x_y-z  w', null, 'Ωmega 7 ✨'].map((n) => fileNameOf(n, 'glb'));
const entry = { id: 'lib-0123456789ab', name: 'Bench', parts: [{ b: 2, a: 1 }], 10: 'ten', 2: 'two' };
const copies = await Promise.all([0, 3, 7].map((k) => copyIdOf(entry, k)));

// a made store: one entry on the shelf under the entry's id with other content, the first copy id taken off the shelf
const shelf = new Map([[entry.id, { ...entry, name: 'Other' }]]);
const gone = new Set([copies[0]]);
const store = {
  putAsset: async (bytes) => ({ ok: true, data: { existed: bytes[0] === 1 } }),
  history: async (id) => (id === 'poi-a' ? { ok: true, data: { liveRev: 2, revs: [{ rev: 1, doc: { v: 1 } }, { rev: 2, doc: { v: 2 } }] } } : id === 'poi-b' ? { ok: true, data: { liveRev: null, revs: [] } } : { ok: false, error: 'not-found' }),
  shelfEntry: async (id) => (gone.has(id) ? { ok: false, error: 'poi-gone' } : shelf.has(id) ? { ok: true, data: { item: shelf.get(id) } } : { ok: false, error: 'not-found' }),
  shelve: async (item) => { shelf.set(item.id, item); return { ok: true, data: {} }; },
  rand: (b) => b.fill(7),
};
const steps = [];
const pack = { pois: [{ id: 'poi-a', name: 'A' }, { id: 'poi-b', name: 'B' }, { id: 'poi-c', name: 'C' }], shelf: [entry, { id: 'lib-ffffffffffff', name: 'New' }, entry], assets: new Map([['s1', { kind: 'mesh', bytes: new Uint8Array([1]) }], ['s2', { kind: 'texture', bytes: new Uint8Array([2]) }]]) };
const imported = await importPack(pack, { ...store, progress: (d, o) => steps.push([d, o]) });
const refused = await importPack({ pois: [], shelf: [], assets: new Map([['s9', { kind: 'mesh', bytes: new Uint8Array([3]) }]]) }, { ...store, putAsset: async () => ({ ok: false, error: 'too-big', problems: [{ k: 1 }] }) });

const box = { min: [1, 0, 2], max: [1.6, 1.1, 2.5] };
const turned = [0, 0, -1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1];
const probes = {
  back: (x, z, from) => (z > 2.4 ? Math.min(from, 1.05) : 0.47),
  table: (x, z, from) => (from > 1 ? 1.08 : 0.5),
  none: () => null,
  low: () => 0.1,
};
const seats = [];
for (const [k, p] of Object.entries(probes))
  for (const m of [null, turned]) for (const from of [null, [5, 0, 2.2], [1.3, 0, -4]]) seats.push([k, !!m, from, chairSeatOf(box, m, p, from)]);
const ray = (o, d, max) => (o[0] > 1.2 ? 0.6 : Infinity);
const over = chairProbeOver({ raycast: ray }, box);
write('actors', {
  glb: { n: glb.length, hash: fnv(glb), json: jsonOf(glb), bin: fnv(glb.subarray(20 + new DataView(glb.buffer).getUint32(12, true))) },
  bare: { n: bare.length, hash: fnv(bare) },
  quat: [mirrorQuatX([0.1, 0.2, -0.3, 0.9]), mirrorQuatX([0, 0, 0, 1]).map((v) => Object.is(v, -0))],
  names, copies, imported, refused, steps,
  seats, probe: [over(1.5, 2.2, 1.0), over(1.0, 2.2, 1.0)],
  chairs: [41100, 41105, 41101, 43307].map((m) => [isChairModel(m), CHAIR_KIND[m] ?? null]),
});
