// homeStranded.js against crates/dfo-rulesd systems::decor::stranded: homes kept, goods brought home, ghosts dropped.
import { keepStrandedHomes, bringStrandedHome, dropGhosts } from '../../../src/systems/decor/homeStranded.js';
import { interiorSceneName } from '../../../src/systems/sceneCache.js';
import { rulesdCases } from './cases.mjs';

const c = rulesdCases();
const S = interiorSceneName;
const big = 3000000000;
const scenesOf = () => [
  [S(5, 7), { decor: [{ id: 'p1' }], decorItems: { p1: [{ uid: 'a' }], p2: [{ uid: 'b' }, { uid: 'c' }, { name: 'nouid' }], 10: [{ uid: 'd' }], 2: [{ uid: 'e' }], p3: [] } }],
  [S(big >>> 0, 1), { decorItems: { q: [{ uid: 'f' }, { uid: 9 }] } }],
  [S(big | 0, 1), { decorItems: { q: [{ uid: 'g' }, { uid: 'f' }] }, decorOwn: { x: { uid: 'h' } } }],
  [S(8, 8), { decorItems: { z: [{ uid: 'c' }] }, decorOwn: { y: { uid: 'g' } } }],
  [S(9, 9), { decor: [], decorItems: { w: [{ uid: 'w1' }] }, other: { k: 1 } }],
];
const out = (cache) => ({ scenes: [...cache.scenes], permanent: [...cache.permanent].sort() });
const fresh = (perm = []) => ({ scenes: new Map(structuredClone(scenesOf())), permanent: new Set(perm) });
for (const held of [[], [{ mapId: 5, buildingKey: 7 }, { mapId: big, buildingKey: 1 }, { mapId: 9, buildingKey: 9 }], [{ mapId: '5', buildingKey: '7' }, null], 'x']) {
  for (const perm of [[], [S(5, 7)]]) {
    const cache = fresh(perm);
    const kept = keepStrandedHomes(cache, held);
    c.add('keep', [scenesOf(), perm, held], { kept, cache: out(cache) });
  }
}
const rooms = [
  [5, 7, ['p2', '10', '2'], [], {}, []],
  [5, 7, ['p2', '10'], ['10'], { p2: [{ uid: 'c' }] }, [{ uid: 'b' }]],
  [big, 1, ['q'], [], {}, []],
  [9, 9, ['w'], [], { w: [{ uid: 'w0' }] }, []],
  [9, 9, [], [], {}, []],
  [1, 1, ['q'], [], {}, []],
];
for (const [mapId, buildingKey, storage, shared, chests, carried] of rooms) {
  const cache = fresh();
  const ch = structuredClone(chests);
  const moved = bringStrandedHome(cache, { mapId, buildingKey }, { storage, shared: new Set(shared), itemsOf: (id) => (ch[id] ??= []), carried });
  c.add('bring', [scenesOf(), mapId, buildingKey, storage, shared, chests, carried], { moved, chests: Object.entries(ch), cache: out(cache) });
}
for (const [id, uids] of [['q', null], ['q', ['f']], ['p2', ['b', 'c']], ['none', null], ['z', ['zz']]]) {
  const cache = fresh();
  dropGhosts(cache, id, uids && new Set(uids));
  c.add('ghosts', [scenesOf(), id, uids], out(cache));
}
console.log(`sys_home_stranded: ${c.write('sys_home_stranded.json')} cases`);
