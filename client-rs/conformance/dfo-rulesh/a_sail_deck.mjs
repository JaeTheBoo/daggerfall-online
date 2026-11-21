// comeSailAwayPool.js deckOf against the Rust (crates/dfo-rulesh sail_deck). The closure needs the boat models to stand
// its probe; the cases hand the same colliders it walks to the same calls it makes, in its order: the mesh node's
// inverse, each live collider's triangles carried into her frame, the extent off hullBuild, and buildDeck.
const src = '../../../src/';
const { buildDeck } = await import(`${src}systems/naval/navalDeck.js`);
const { boxColliderTriangles, invertAffine, BUILTIN_COLLIDER_MESHES } = await import(`${src}world/prefabColliders.js`);
const { multiply } = await import(`${src}world/mat4.js`);
const { hullBuild } = await import(`${src}systems/naval/navalShips.js`);
const { rulesCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesCases();
const rng = mulberry32(4011);

// the same body as deckOf's, over handed colliders
function deckOf(hull, meshWorld, colliders) {
  const meshes = [];
  const frame = invertAffine(meshWorld);
  for (const c of colliders) {
    if (c.isTrigger || c.enabled === false) continue;
    const m = frame ? multiply(frame, c.world, new Float32Array(16)) : c.world;
    const g = c.box ? boxColliderTriangles(c.box) : c.mesh ? c.mesh : c.builtin ? BUILTIN_COLLIDER_MESHES[c.builtin] ?? null : null;
    if (!g) continue;
    const p = g.positions, out = new Float64Array(p.length);
    for (let i = 0; i < p.length; i += 3) {
      const x = p[i], y = p[i + 1], z = p[i + 2];
      out[i] = m[0] * x + m[4] * y + m[8] * z + m[12];
      out[i + 1] = m[1] * x + m[5] * y + m[9] * z + m[13];
      out[i + 2] = m[2] * x + m[6] * y + m[10] * z + m[14];
    }
    meshes.push({ positions: out, indices: g.indices, moves: !!c.opens });
  }
  const b = hullBuild(hull);
  const extent = { minX: -b.halfWidth - 1, maxX: b.halfWidth + 1, minZ: b.aftZ - 1, maxZ: b.bowZ + 1 };
  const deck = buildDeck(meshes, extent);
  return { meshes, extent, deck };
}

const pose = (yaw, pitch, t) => {
  const cy = Math.cos(yaw), sy = Math.sin(yaw), cp = Math.cos(pitch), sp = Math.sin(pitch);
  // yaw about y, then pitch about x
  return [cy, 0, -sy, 0, sy * sp, cp, cy * sp, 0, sy * cp, -sp, cy * cp, 0, t[0], t[1], t[2], 1];
};
const r = (a, b) => a + (b - a) * rng();
for (let n = 0; n < 30; n++) {
  const hull = n % 5;
  const b = hullBuild(hull);
  const far = n % 3 === 0 ? [r(-9e5, 9e5), r(-5, 5), r(-9e5, 9e5)] : [r(-50, 50), r(-2, 2), r(-50, 50)];
  const meshWorld = n === 7 ? [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 3, 1] : pose(r(-3, 3), r(-0.05, 0.05), far);
  const colliders = [];
  // her deck: a box as wide as she is
  colliders.push({ world: meshWorld, box: { m_Center: { x: 0, y: r(0.5, 3), z: (b.bowZ + b.aftZ) / 2 }, m_Size: { x: b.halfWidth * 1.6, y: 0.4, z: (b.bowZ - b.aftZ) * 0.8 } } });
  for (let k = 0; k < 4; k++) {
    const kind = Math.floor(rng() * 6);
    const local = pose(r(-0.3, 0.3), r(-0.2, 0.2), [r(-b.halfWidth, b.halfWidth) / 2, r(0, 4), r(b.aftZ, b.bowZ) / 2]);
    const world = Array.from(multiply(meshWorld, local, new Float64Array(16)));
    const c = { world, isTrigger: kind === 5 && rng() < 0.5, enabled: rng() < 0.9 ? undefined : false, opens: rng() < 0.3 };
    if (kind === 0) c.box = { m_Center: { x: r(-1, 1), y: r(0, 1), z: r(-2, 2) }, m_Size: { x: r(-4, 4), y: r(0.1, 1), z: r(1, 6) } };
    else if (kind === 1) c.builtin = rng() < 0.5 ? 'Plane' : 'Cube';
    else if (kind === 2) c.builtin = 'Sphere';
    else if (kind === 3) c.mesh = { positions: [0, 0, 0, 2, 0, 0, 0, 0, 2, 2, 0.2, 2].map((v) => v * r(0.5, 2)), indices: [0, 2, 1, 1, 2, 3] };
    else c.box = { m_Center: { x: 0, y: 0, z: 0 }, m_Size: { x: 1, y: 1, z: 1 } };
    colliders.push(c);
  }
  const { meshes, extent, deck } = deckOf(hull, meshWorld, colliders);
  add('deck', [hull, meshWorld, colliders], {
    extent,
    meshes: meshes.map((m) => ({ positions: Array.from(m.positions), indices: Array.from(m.indices), moves: m.moves })),
    nx: deck.nx, nz: deck.nz, count: deck.count, y: Array.from(deck.y, (v) => (Number.isNaN(v) ? null : v)).filter((_, j) => j % 13 === 0),
  });
}
console.log(`a_sail_deck: ${write('a_sail_deck.json')} cases`);
