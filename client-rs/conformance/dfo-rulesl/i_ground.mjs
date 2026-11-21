// src/world/spawnGroundPlace.js createSpawnGroundPlace (spawnAt, groundLocationAt) against the Rust (crates/dfo-rulesl
// ground_place): fixtures/dfo-rulesl/i_ground.json. The world's reads are made-up per pixel (each a bit of a hash of
// the pixel and the case), written beside the pixel; the roll and the Eltheric box are the real JS.
const src = '../../../src/';
const { createSpawnGroundPlace } = await import(`${src}world/spawnGroundPlace.js`);
const { spawnsDungeon, pathFreePixel, WORLD_SALT } = await import(`${src}world/spawnedDungeons.js`);
const { ETHER_BOX } = await import(`${src}world/ethericSea.js`);
const { ruleslCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleslCases();
const rng = mulberry32(69);
const pick = (a) => a[Math.floor(rng() * a.length)];

// pixels the roll stands a spawn on, in the Bay, past it and in the Eltheric box
const rolled = [];
for (let n = 0; rolled.length < 300 && n < 200000; n++) {
  const box = n % 3 === 0;
  const bay = n % 3 === 1;
  const px = box ? ETHER_BOX.x0 + Math.floor(rng() * (ETHER_BOX.x1 - ETHER_BOX.x0)) : bay ? Math.floor(rng() * 1000) : Math.floor(rng() * 4000) - 1500;
  const py = box ? ETHER_BOX.y0 + Math.floor(rng() * (ETHER_BOX.y1 - ETHER_BOX.y0)) : bay ? Math.floor(rng() * 500) : Math.floor(rng() * 3000) - 1000;
  if (spawnsDungeon(WORLD_SALT, px, py) || rng() < 0.05) rolled.push([px, py]);
}
for (const [px, py] of rolled) {
  const reads = {
    zone: false, // the open zone's mask is the host's read (a mask of no pixel here)
    climate: rng() < 0.1 ? 223 : pick([231, 226, 227]),
    dry: rng() < 0.9,
    gone: rng() < 0.2,
    roads: pick([null, true, true, false]),
    place: rng() < 0.2,
  };
  // the road network: none yet, or one whose arrays mark every pixel a path or none (past the Bay its own layer)
  const net = reads.roads === null ? null : new Proxy({}, { get: () => new Proxy({}, { get: () => (reads.roads ? 0 : 1) }) });
  reads.free = net ? pathFreePixel(net, px, py) : null;
  const ether = rng() < 0.7, online = rng() < 0.8, stood = rng() < 0.1;
  const g = createSpawnGroundPlace({
    maps: { getClimateIndex: () => reads.climate },
    online,
    etherSea: ether,
    plateauDry: () => reads.dry,
    terrainGen: { roads: () => net },
    cloneAt: (x, y) => ({ spawn: [x, y] }),
    spawnGone: () => reads.gone,
    zoneMask: () => null,
    placeAt: () => reads.place,
  });
  add('ground', [px, py, reads, ether, online, stood], {
    spawnAt: !!g.spawnAt(px, py),
    ground: ((l) => (l === null ? 'none' : l.stood ? 'stood' : 'spawn'))(g.groundLocationAt(px, py, stood ? { stood: true } : null)),
  });
}
console.log(`i_ground: ${write('i_ground.json')} cases`);
