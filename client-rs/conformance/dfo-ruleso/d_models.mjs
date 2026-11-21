// src/poi/poiRuntime.js poiPartModels against the Rust (crates/dfo-ruleso poi_models): made meshes, every alpha mode,
// UV transforms, two-sided (and no twoSided at all), scaled and mirrored parts.
const src = '../../../src/';
const { poiPartModels } = await import(`${src}poi/poiRuntime.js`);
const { rulesoCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesoCases();
const rng = mulberry32(5);
const rint = (a, b) => a + Math.floor(rng() * (b - a + 1));
const pick = (a) => a[rint(0, a.length - 1)];

function material() {
  const m = {};
  if (rng() < 0.7) m.color = Array.from({ length: 4 }, () => pick([1, 0, 0.5, rng(), 1.3, -0.2]));
  if (rng() < 0.8) m.alpha = pick(['opaque', 'cutout', 'blend']);
  if (rng() < 0.5) m.cutoff = pick([0.5, 0, 1, rng(), 1.2]);
  if (rng() < 0.3) m.emissive = pick(['glow.png', '', null]);
  if (rng() < 0.4) m.emissiveColor = Array.from({ length: 3 }, () => pick([0, 1, rng(), 2, -1]));
  if (rng() < 0.4) m.twoSided = rng() < 0.6;
  if (rng() < 0.5) m.uv = { rotation: pick([0, 0, rng() * 6, -1.2]), offset: [pick([0, rng()]), pick([0, -rng()])], scale: [pick([1, 2, rng() * 3]), pick([1, 0.5])] };
  return m;
}

const f32 = (n, f) => Float32Array.from({ length: n }, f);
for (let i = 0; i < 70; i++) {
  const V = rint(3, 20), subs = rint(1, 4);
  const mesh = {
    positions: f32(V * 3, () => (rng() - 0.5) * 20),
    normals: f32(V * 3, () => rng() - 0.5),
    uvs: f32(V * 2, () => rng() * 2 - 0.5),
    indices: Uint32Array.from({ length: subs * 3 * rint(1, 5) }, () => rint(0, V - 1)),
    submeshes: [],
  };
  const per = mesh.indices.length / subs;
  for (let s = 0; s < subs; s++) mesh.submeshes.push({ start: s * per, count: per });
  const mats = mesh.submeshes.map(material);
  const opts = pick([{}, { scale: [1, 1, 1] }, { scale: [2, 0.5, 3] }, { scale: [-1, 1, 1] }, { scale: [-1, -2, 0.25] }, { mirrored: true }, { scale: [2, 2, -2], mirrored: false }]);
  const records = new Map();
  const recordOf = (m) => { const k = JSON.stringify(m); if (!records.has(k)) records.set(k, records.size); return records.get(k); };
  const out = poiPartModels(mesh, mats, recordOf, opts);
  const model = (x) => x && { positions: [...x.positions], normals: [...x.normals], uvs: [...x.uvs], indices: [...x.indices], subMeshes: x.subMeshes };
  add('poiPartModels', [{ positions: [...mesh.positions], normals: [...mesh.normals], uvs: [...mesh.uvs], indices: [...mesh.indices], submeshes: mesh.submeshes }, mats, opts], { opaque: model(out.opaque), translucent: model(out.translucent) });
}
console.log(`d_models: ${write('d_models.json')} cases`);
