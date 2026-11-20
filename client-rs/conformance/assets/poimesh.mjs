// A POI's mesh (dfo_scene::poi_mesh) against src/poi/poiMesh.js: meshes encoded narrow and wide, and byte strings
// broken one way each (short, magic, version, flags, length, bounds, NaN, index range, runs), with what the decoder
// answers. Read by crates/dfo-scene/tests/poi_mesh.rs.
import { encodePoiMesh, decodePoiMesh, poiMeshError } from '../../../src/poi/poiMesh.js';

function mesh(n, wide, runs) {
  const positions = new Float32Array(n * 3).map((_, i) => Math.sin(i * 1.7) * 30 + i * 0.01);
  const normals = new Float32Array(n * 3).map((_, i) => Math.cos(i));
  const uvs = new Float32Array(n * 2).map((_, i) => (i % 7) / 7);
  const tri = runs.reduce((a, b) => a + b, 0);
  const idx = Array.from({ length: tri }, (_, i) => (i * 5 + 1) % n);
  const indices = wide ? Uint32Array.from(idx) : Uint16Array.from(idx);
  let at = 0;
  const submeshes = runs.map((c) => ({ start: (at += c) - c, count: c }));
  return { positions, normals, uvs, indices, submeshes };
}

const view = (m) => m && {
  positions: Array.from(m.positions), normals: Array.from(m.normals), uvs: Array.from(m.uvs),
  indices: Array.from(m.indices), wide: m.indices instanceof Uint32Array, submeshes: m.submeshes.map((s) => [s.start, s.count]),
  boundsMin: m.boundsMin, boundsMax: m.boundsMax,
};

export default function poimesh() {
  const good = [mesh(5, false, [3, 6]), mesh(4, true, [3]), mesh(9, false, [6, 3, 3])];
  const meshes = good.map((m) => ({ mesh: view(m), bytes: Array.from(encodePoiMesh(m)) }));
  const base = encodePoiMesh(good[0]);
  const broken = (f) => { const b = base.slice(); f(b, new DataView(b.buffer)); return b; };
  const cases = [
    base.slice(0, 40),
    broken((b, d) => d.setUint32(0, 1, true)),
    broken((b, d) => d.setUint16(4, 2, true)),
    broken((b, d) => d.setUint16(6, 6, true)),
    base.slice(0, base.length - 4),
    broken((b, d) => d.setFloat32(20, 99, true)),
    broken((b, d) => d.setFloat32(20, NaN, true)),
    broken((b, d) => d.setFloat32(44 + 16 + 8, NaN, true)),
    broken((b, d) => d.setUint16(base.length - 20, 77, true)),
    broken((b, d) => d.setUint32(48, 4, true)),
    broken((b, d) => d.setFloat32(44 + 16, 5000, true)),
    base,
  ].map((b) => {
    const r = decodePoiMesh(b);
    return { bytes: Array.from(b), error: r.error ?? null, mesh: view(r.mesh) };
  });
  const bad = mesh(4, false, [3]);
  bad.positions[2] = 3000;
  return { meshes, cases, errors: [[view(bad), poiMeshError(bad)]] };
}
