// The scene cache's cases (crates/dfo-sysb/src/sw/scene_cache.rs): sceneCache.js, as scripts over one cache.
import * as sc from '../../../src/systems/sceneCache.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const snap = (cache) => sc.snapshotSceneCache(cache);
for (const [m, b] of [[5, 7], [187853213, 'k'], [null, null]]) c.add('interiorSceneName', [m, b], sc.interiorSceneName(m, b));
for (const [x, y] of [[109, 158], [1500, 700], [-1, 0.5]]) c.add('worldSceneName', [x, y], sc.worldSceneName(x, y));
for (const l of ['', 'v2', null, 'classic']) c.add('layoutSceneName', ['A', l], sc.layoutSceneName('A', l));

const entries = [
  {}, { lootContainers: [{ containerType: 2, id: 1 }, { containerType: 1, id: 2 }], actionDoors: [{ id: 3, open: true }] },
  { droppedPiles: [{ pos: [1, 2, 3], items: [{ t: 1 }] }, { pos: [0, 0, 0] }], droppedTorches: [{ position: [1, 1, 1] }, {}], camps: [{ pos: [4, 5, 6] }] },
  { decor: [{ id: 1, pos: [1, 2, 3], rot: [0, 1, 0], flat: [3, 4], light: { color: [1, 0, 0], r: 5 } }, { id: '1' }], decorItems: { 1: [{ a: 1 }], 2: null }, decorOwn: { 9: { b: 2 } } },
  { hiddenBase: ['a', 3, 'b'], guildShelves: { s1: { day: 4, items: [{ x: 1 }] }, s2: { day: 'x', items: [] }, s3: null, s4: { day: 2 } }, frame: 3, terrainScale: 0, groundFrame: null, layout: 'v2' },
  { layout: '', frame: undefined },
];
for (const e of entries) {
  const cache = sc.createSceneCache();
  sc.cacheScene(cache, 'S', e);
  c.add('cacheScene', [e], snap(cache));
}
// one script over a cache: every member, the snapshot after each step
{
  const steps = [
    ['cache', 'A', 1], ['cache', 'A|v2', 3], ['cache', 'A|v3', 2], ['cache', 'B', 4], ['perm', 'A'], ['perm', 'A|v2'], ['perm', 'B'],
    ['contains', 'A'], ['fold', 'A'], ['fold', 'C'], ['decor', 'A'], ['decor', 'Z'], ['hidden', 'B'], ['own', 'A'], ['restore', 'B'],
    ['cache', 'B', 1], ['clear', false], ['removePerm', 'A'], ['contains', 'A'], ['perm', 'A|x'], ['removePerm', 'A'],
    ['graft', 'A'], ['graft', 'Q'], ['clear', true], ['cache', 'D', 3], ['decor', 'D'], ['decor', 'D'],
  ];
  const graftSnap = { scenes: [{ sceneName: 'A', ...entries[1] }, { sceneName: 'A|v9', ...entries[3] }, { sceneName: 'AB', ...entries[2] }, { sceneName: 5 }, null] };
  const cache = sc.createSceneCache();
  const out = [];
  for (const [k, a, b] of steps) {
    let r = null;
    if (k === 'cache') sc.cacheScene(cache, a, entries[b]);
    else if (k === 'perm') sc.addPermanentScene(cache, a);
    else if (k === 'removePerm') sc.removePermanentScene(cache, a);
    else if (k === 'contains') r = sc.containsPermanentScene(cache, a);
    else if (k === 'fold') r = sc.foldLayoutCopies(cache, a);
    else if (k === 'decor') r = sc.takeSceneDecor(cache, a);
    else if (k === 'hidden') r = sc.clearSceneHidden(cache, a);
    else if (k === 'own') r = sc.takeSceneOwn(cache, a);
    else if (k === 'restore') r = sc.restoreCachedScene(cache, a);
    else if (k === 'clear') sc.clearSceneCache(cache, { start: a });
    else if (k === 'graft') r = sc.graftPermanentScene(cache, graftSnap, a);
    out.push([r, snap(cache)]);
  }
  c.add('sceneScript', [steps, entries, graftSnap], out);
}
for (const s of [null, {}, { scenes: [{ sceneName: 'X', ...entries[2] }], permanentScenes: ['X', 'Y'] }])
  c.add('restoreSceneCache', [s], snap(sc.restoreSceneCache(sc.createSceneCache(), s)));
console.log(`sysb sw_scene: ${c.write('sw_scene.json')} cases`);
