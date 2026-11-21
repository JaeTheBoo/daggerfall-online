// The jungle's trees as the JS reads them (src/world/jungle/jungleModels.js): the owner's five OBJ/MTL files under
// src/assets/jungle/source/ read, meshed, measured off their pictures and packed (with the roadside pine files as a
// many-material run), and a sweep of the closed canopy's light (src/world/jungle/jungleCanopy.js). Hashes only.
import './_worldpins.mjs';
import { readFileSync } from 'node:fs';
import { inflateSync } from 'node:zlib';
import { fnv } from './_util.mjs';

const jm = await import('../../../src/world/jungle/jungleModels.js');
const cn = await import('../../../src/world/jungle/jungleCanopy.js');
const SRC = new URL('../../../src/assets/jungle/source/', import.meta.url);
const text = (n) => readFileSync(new URL(n, SRC), 'utf8');
const f64 = (v) => fnv(Float64Array.from(v));
const f32 = (v) => fnv(Float32Array.from(v));

/** An 8-bit RGBA, non-interlaced PNG (the owner's pictures), decoded top-down. */
export function decodePng(bytes) {
  const dv = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let at = 8,
    width = 0,
    height = 0;
  const idat = [];
  while (at < bytes.length) {
    const len = dv.getUint32(at),
      type = String.fromCharCode(...bytes.subarray(at + 4, at + 8));
    if (type === 'IHDR') {
      width = dv.getUint32(at + 8);
      height = dv.getUint32(at + 12);
      if (bytes[at + 16] !== 8 || bytes[at + 17] !== 6 || bytes[at + 20] !== 0) throw new Error('png: RGBA8 only');
    } else if (type === 'IDAT') idat.push(bytes.subarray(at + 8, at + 8 + len));
    at += 12 + len;
  }
  const raw = inflateSync(Buffer.concat(idat)),
    stride = width * 4,
    data = new Uint8Array(stride * height);
  for (let y = 0; y < height; y++) {
    const f = raw[y * (stride + 1)];
    for (let x = 0; x < stride; x++) {
      const v = raw[y * (stride + 1) + 1 + x];
      const a = x >= 4 ? data[y * stride + x - 4] : 0,
        b = y ? data[(y - 1) * stride + x] : 0,
        c = x >= 4 && y ? data[(y - 1) * stride + x - 4] : 0;
      const p = a + b - c,
        pa = Math.abs(p - a),
        pb = Math.abs(p - b),
        pc = Math.abs(p - c);
      const pred = [0, a, b, (a + b) >> 1, pa <= pb && pa <= pc ? a : pb <= pc ? b : c][f];
      data[y * stride + x] = (v + pred) & 255;
    }
  }
  return { width, height, data };
}

const meshRow = (m) => ({
  vertexCount: m.vertices.length / 8,
  vertices: fnv(m.vertices),
  indices: fnv(m.indices),
  subs: m.subs?.map((s) => [s.material, s.at, s.count]) ?? null,
  box: f64([...m.min, ...m.max]),
});

export default async function () {
  const sources = jm.JUNGLE_SPECIES.map((s) => ({ obj: text(`${s.file}.obj`), mtl: text(`${s.file}.mtl`) }));
  const species = jm.readJungleSpecies(sources);
  const trees = species.meshes.map((m, k) => {
    const pic = decodePng(new Uint8Array(readFileSync(new URL(species.pictures[k], SRC))));
    const ms = jm.measureTree(m, pic);
    let n = 0;
    const pts = [];
    jm.eachDrawn(m, pic, 0.25, (x, y, z) => n++ < 4000 && pts.push(x, y, z));
    return {
      ...meshRow(m),
      root: f64(m.root),
      material: m.material,
      picture: species.pictures[k],
      measures: f64([ms.foot, ms.crown, ms.crownFrom, ms.trunk, ms.height]),
      drawn: { count: n, first: f64(pts) },
      cover: f64(jm.jungleCover([0, 0, 0], k, 1.3).flatMap((c) => [c.r, c.h, c.lift])),
    };
  });
  const pines = ['pine', 'pine-1', 'pine2'].map((f) => {
    const o = jm.parseObj(text(`${f}.obj`));
    return { ...meshRow(jm.objMesh(o, 3.25, -1.5)), mtl: [...jm.parseMtl(text(`${f}.mtl`))].map(([k, v]) => [k, v.mapKd, v.mapD]) };
  });
  // a pair's half: the first pine's mesh, its runs wearing the trees' pictures in turn
  const pm = jm.objMesh(jm.parseObj(text('pine.obj')), 0, 0);
  const pair = { record: 'pair-test', mesh: { ...pm, subs: pm.subs.map((s, i) => ({ ...s, picture: species.pictures[i % 5] })) } };
  const p = jm.packJungleTrees(species, [pair]);
  const pack = {
    vertexBytes: p.json.vertexBytes,
    bin: fnv(p.treesBin),
    meshes: p.meshes.map((m) => [m.name, m.vertex, m.vertices, m.index, m.subs, f64([...m.min, ...m.max])]),
    atlases: Object.entries(p.atlases).map(([k, a]) => [k, a.picture]),
    protos: [...p.protos.values()].map((q) => [q.key, q.record, q.species ?? null, q.mesh, !!q.nearOnly, q.subs.map((s) => s.atlas), f64([q.size.w, q.size.h])]),
  };
  const mtlOdd = [...jm.parseMtl('newmtl a b\nmap_Kd -o 0 0 0 -clamp on bark tree.png\nmap_d -bm 1 x.png\n# c\nnewmtl c\n')].map(([k, v]) => [k, v.mapKd, v.mapD]);
  const objOdd = jm.parseObj('v 1 2 3\nv 4 5 6 # c\nv 7 8 9\nvt 0.5\nvn 0 1 0\nf 1/1/1 2//1 -1 # tail\nf 1 2\n');
  // the canopy
  const sweep = [];
  for (const d of [-50, 0, 120, 300, 599, 600, 900]) sweep.push(cn.canopyShare(d));
  for (const h of [NaN, -5, 0, 80, 100, 135, 190, 400]) sweep.push(cn.canopyUnder(h));
  for (const w of [0, 0.25, 0.6, 1, 1.4]) {
    sweep.push(cn.canopyKey(w), ...cn.canopyLight([0.9, 0.7, 0.5], w), ...cn.canopyFog([0.4, 0.5, 0.6], w), ...cn.canopyLeaves(w, [0.4, 0.5, 0.6]));
    const m = cn.canopyMoon({ scale: 0.8, dir: [0, 1, 0], color: [0.6, 0.7, 0.9] }, w);
    sweep.push(m.scale, ...m.color);
    const sky = cn.canopyWaterSky({ zenith: [0.2, 0.4, 0.8], horizon: [0.6, 0.7, 0.8] }, cn.canopyLeaves(w, [0.4, 0.5, 0.6]));
    sweep.push(...sky.zenith, ...sky.horizon);
  }
  const s = cn.createCanopyState();
  const steps = [];
  for (const [dt, eye, target] of [[0.016, [0, 0, 0], 0.8], [0.5, [3, 0, 4], 1], [1, [10, 5, 10], 0.2], [0.1, [400, 0, 0], 0.6], [2, [401, 0, 0], 0], [30, [401, 0, 0], 0]]) {
    cn.stepCanopy(s, { dt, eye, target });
    steps.push(s.w);
  }
  return { trees, pines, pack, mtlOdd, objOdd: { positions: objOdd.positions, uvs: objOdd.uvs, faces: objOdd.faces }, canopy: f64(sweep), steps: f64(steps) };
}
