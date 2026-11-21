// src/systems/online/onlineHomes.js homesGoneFrom over made scene caches (homes held, sold, in the arena's cell, bought
// while the list was read, visits in another layout, other scenes) against the Rust (crates/dfo-ruleso home_sweep).
import '../../../test/modsOff.js';
const src = '../../../src/';
const { homesGoneFrom } = await import(`${src}systems/online/onlineHomes.js`);
const { homeSceneName } = await import(`${src}net/homeScene.js`);
const { HOME_ARENA_MAP_ID } = await import(`${src}net/homeLaw.js`);
const { createSceneCache, cacheScene, addPermanentScene, interiorSceneName, layoutSceneName } = await import(
  `${src}systems/sceneCache.js`
);
const { rulesoCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesoCases();
const rng = mulberry32(61);
const rint = (a, b) => a + Math.floor(rng() * (b - a + 1));
const pick = (a) => a[rint(0, a.length - 1)];

const arenaKey = () => (4 << 16) | (3 << 8) | rint(1, 200);
for (let run = 0; run < 80; run++) {
  const homes = [];
  for (let i = rint(0, 6); i > 0; i--) {
    const mapId = pick([rint(1, 5), rint(1000, 99999), HOME_ARENA_MAP_ID, 0xffffffff, 0]);
    const key = pick([rint(1, 9000), mapId === HOME_ARENA_MAP_ID ? arenaKey() : rint(1, 50), 0, 2 ** 53]);
    homes.push([mapId, key]);
  }
  const scenes = [];
  const perm = [];
  for (const [m, k] of homes) {
    const base = homeSceneName(m, k);
    for (const name of [base, ...(rng() < 0.4 ? [layoutSceneName(base, pick(['classic', 'grand', '']))] : [])]) {
      const own = {};
      for (let j = rint(0, 3); j > 0; j--) own[`d${j}`] = { id: `d${j}`, item: rint(1, 999) };
      if (rng() < 0.85) scenes.push([name, { decorOwn: own, decor: [] }]);
      if (rng() < 0.6) perm.push(name);
    }
  }
  for (let i = rint(0, 3); i > 0; i--) {
    const name = pick([interiorSceneName(rint(1, 99), rint(1, 99)), 'OnlineHome [MapID=12, BuildingKey=x]', 'OnlineHome [MapID=7, BuildingKey=3]|']);
    scenes.push([name, { decorOwn: { d1: { id: 'd1' } } }]);
    if (rng() < 0.5) perm.push(name);
  }
  const held = rng() < 0.1
    ? pick([null, 'x', {}])
    : homes.filter(() => rng() < 0.4).map(([m, k]) => pick([{ mapId: m, buildingKey: k }, { mapId: String(m), buildingKey: String(k) }, { mapId: m + 2 ** 32, buildingKey: k }, { mapId: m }, null]));
  const ownNow = homes.filter(() => rng() < 0.15).map(([m, k]) => `${m >>> 0}:${k}`);
  const cache = createSceneCache();
  for (const [n, e] of scenes) cacheScene(cache, n, e);
  for (const n of perm) addPermanentScene(cache, n);
  const r = homesGoneFrom(cache, held, { ownNow: (m, k) => ownNow.includes(`${m}:${k}`) });
  add('homesGoneFrom', [scenes, perm, held, ownNow], {
    own: r.own,
    gone: r.gone,
    names: [...cache.scenes.keys()],
    permanent: [...cache.permanent],
  });
}
console.log(`dfo-ruleso f_homes: ${write('f_homes.json')} cases`);
