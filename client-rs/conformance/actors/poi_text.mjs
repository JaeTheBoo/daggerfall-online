// The POI sentences (src/poi/poiText.js) in the text core's base language: every code of every table with numbers
// that turn on grouping, rounding and plurals, unknown codes, and where a problem is. tests/poi_text.rs replays them.
import { part } from './enc.mjs';
import * as T from '../../../src/poi/poiText.js';
import { formatNumber } from '../../../src/systems/textManager.js';
import { poiDocProblems, poiAssetProblems } from '../../../src/poi/poiLaw.js';
import { poiDiff } from '../../../src/poi/poiDiff.js';

const P = part('poi_text');
const NUMS = [0, 1, 2, 12.5, 819.2, 1000, 1048576, 1048577, 0.0625, 0.0005, 2.0005, 1.0625, 1234.5678, 1e21, 123456789.987, -1, -0.0001, 1e-7, 67108864, 33554433];
for (const n of NUMS) P.put('number', { n }, formatNumber(n));
const ARGS = [{}, { max: 64, min: 0.01, bytes: 98305, key: 'roof', name: 'Old Tower', have: 3, want: 1 }, { max: 4000, min: -8191, have: 1, want: 2 }, { have: 67108865, max: 67108864, want: 0 }, { have: 33554433, max: 33554432 }, { max: 'ten', have: 'x' }];
const CODES = ['not-object', 'not-json', 'too-large', 'version', 'id', 'name', 'about', 'tags', 'tag', 'missing', 'px', 'py', 'in-pixel', 'height', 'ground', 'quat', 'size', 'parts-none', 'parts-many', 'key', 'key-twice', 'part-name', 'mesh-ref', 'offset', 'scale', 'collide', 'bool', 'materials', 'texture-ref', 'color4', 'color3', 'emissive-color', 'alpha', 'cutoff', 'wrap', 'filter', 'uv', 'unknown', 'lights', 'radius', 'intensity', 'label', 'not-uploaded', 'not-a-mesh', 'not-a-texture', 'material-count', 'budget-triangles', 'budget-vertices', 'budget-bytes', 'budget-pixels', 'budget-reach', 'pack-not-a-pack', 'pack-version', 'pack-too-large', 'pack-bad-poi', 'pack-bad-entry', 'pack-asset-hash', 'pack-asset-bad', 'pack-missing-asset', 'pack-poi-twice', 'pack-entry-twice', 'no-such-code'];
for (const code of CODES) for (const a of ARGS) P.put('problem', { p: { ...a, code } }, T.problemText({ ...a, code }));
for (const p of poiDocProblems({ v: 2, id: 'x', name: '', tags: 'a', place: { px: 9000, x: -1, r: [1], s: 0, q: 1 }, parts: [{ key: 'A', s: [0, 1, 1], materials: [] }], zz: 1 }))
  P.put('problem', { p }, T.problemText(p));
for (const p of poiAssetProblems({ parts: [{ mesh: 'a', materials: [] }] }, () => ({ kind: 'mesh', submeshes: 1, triangles: 2e6, vertices: 1, bytes: 1e8 })))
  P.put('problem', { p }, T.problemText(p));
const GLTF = ['not-gltf', 'not-gltf2', 'glb-chunk', 'glb-no-json', 'glb-no-bin', 'data-uri', 'compressed', 'extension', 'file-missing', 'missing', 'past-end', 'node-cycle', 'accessor-type', 'too-large', 'node-parents', 'too-many-parts', 'malformed', 'odd'];
const GARGS = [{}, { ext: 'KHR_draco_mesh_compression', uri: 'a.bin', what: 'accessor', n: 1500, max: 128 }, { what: 'bufferView', n: 1 }, { what: 'skin' }, { what: 'zebra' }];
for (const c of GLTF) for (const a of GARGS) P.put('gltf', { c, a }, T.gltfErrorText(c, a));
const WARN = ['points-lines', 'no-positions', 'vertex-colours', 'maps', 'skin', 'animation', 'camera-light', 'no-uvs', 'emission-uv-set', 'image-format', 'emission-transform', 'instancing', 'extension-ignored', 'odd'];
for (const c of WARN) for (const a of [{}, { ext: 'EXT_x' }]) P.put('warn', { c, a }, T.gltfWarningText(c, a));
for (const c of ['too-many-vertices', 'too-many-indices', 'too-many-submeshes', 'too-large', 'too-many-bytes', 'not-finite', 'index-range', 'odd']) P.put('mesh', { c }, T.meshErrorText(c));
for (const c of ['not-an-image', 'size', 'too-large', 'too-many-bytes', 'jpeg', 'webp', 'odd']) P.put('image', { c }, T.imageErrorText(c));
const DIFFS = [
  { code: 'new', parts: 1, lights: 0 }, { code: 'new', parts: 2, lights: 1 }, { code: 'retire' }, { code: 'name', from: 'A', to: 'B' },
  { code: 'name', to: 'B' }, { code: 'about' }, { code: 'tags', tags: [] }, { code: 'tags', tags: ['ruin'] }, { code: 'tags', tags: ['a', 'b', 'c'] },
  { code: 'moved', m: 1234.56 }, { code: 'moved', m: 0.01 }, { code: 'ground', to: 'snap' }, { code: 'ground', to: 'absolute' },
  { code: 'turned', deg: 12.3 }, { code: 'sized', from: 1, to: 2.5 }, { code: 'part-added', name: 'Roof' }, { code: 'part-removed', name: 'base' },
  { code: 'part-changed', name: 'Roof', what: ['model', 'moved', 'turned', 'sized', 'materials', 'solidity', 'name'] },
  { code: 'part-changed', name: 'x', what: ['odd'] }, { code: 'lights', from: 1, to: 3 }, { code: 'marker', show: false, label: 'x' },
  { code: 'marker', show: true, label: 'Tower' }, { code: 'marker', show: true, label: '' }, { code: 'odd' },
];
for (const c of DIFFS) P.put('diff', { c }, T.diffText(c));
for (const c of poiDiff({ name: 'a', place: { px: 0, py: 0, x: 0, y: 0, z: 0, r: [0, 0, 0, 1], s: 1, ground: 'snap' }, parts: [] }, { name: 'b', place: { px: 1, py: -2, x: 3.333, y: 0, z: 0, r: [0, 0.5, 0, 0.8660254], s: 2, ground: 'absolute' }, parts: [], marker: { show: true } }))
  P.put('diff', { c }, T.diffText(c));
for (const r of [{ code: 'pack-bad-poi', name: 'Shrine' }, { code: 'pack-poi-twice', name: 'X', id: 'poi-1' }, { code: 'pack-too-large' }, { code: 'pack-missing-asset', sha: 'a' }, { code: 'odd' }])
  P.put('pack', { r }, T.packErrorText(r));
const DOC = { parts: [{ name: 'Roof', key: 'roof' }, { key: 'base' }, { name: '', key: '' }], lights: [] };
for (const path of ['doc', 'name', 'parts[0].mesh', 'parts[1].materials[3].uv', 'parts[2].key', 'parts[7]', 'lights[4].radius', 'tags[0]', 'thumb', 'place.px', 'xparts[0]', 'parts[x]', 'parts[0].materials[]'])
  for (const doc of [DOC, null]) P.put('where', { path, doc }, T.problemWhere(path, doc));
console.log(`actors/poi_text: ${P.done()} cases`);
