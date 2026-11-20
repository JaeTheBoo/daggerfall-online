// item/possessedItems.js and item/itemIds.js against crates/dfo-rulesc/src/systems/item/{possessed_items,item_ids}.rs:
// fixtures/rulesc/a_possessed_items.json. Each list the JS hands back is found in the save by identity, so the case
// carries where it lives (a JSON pointer) or, for a list made fresh, where each of its pieces lives.
import { possessedItemLists, standingHolders } from '../../../src/systems/item/possessedItems.js';
import * as I from '../../../src/systems/item/itemIds.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();

function pointers(save) {
  const at = new Map();
  const esc = (k) => String(k).replace(/~/g, '~0').replace(/\//g, '~1');
  const walk = (v, p) => {
    if (!v || typeof v !== 'object' || at.has(v)) return;
    at.set(v, p);
    for (const k of Object.keys(v)) walk(v[k], `${p}/${esc(k)}`);
  };
  walk(save, '');
  return at;
}
const placed = (save, lists) => {
  const at = pointers(save);
  return lists.map((l) => (at.has(l) ? { list: at.get(l) } : { pieces: l.map((x) => at.get(x)) }));
};
const it = (n, extra = {}) => ({ name: `piece ${n}`, templateIndex: n, ...extra });
const interior = (m, k) => `DaggerfallInterior [MapID=${m}, BuildingKey=${k}]`;

const full = {
  items: [it(1, { rarity: 'rare', uid: '0123456789abcdef' }), it(2)],
  wagonItems: [it(3)],
  bagItems: 'nope',
  furnishings: [],
  otherItems: [it(4, { provenance: 'fedcba9876543210' })],
  ownedShip: 1,
  houses: [null, { mapId: 77, buildingKey: 5, more: [{ mapId: 78, buildingKey: 6, crossed: true }, { mapId: 79, buildingKey: 0 }] }, { mapId: 90, buildingKey: 3, crossed: 1 }],
  rentedRooms: [{ mapId: 500, buildingKey: 9 }, 7],
  world: { camps: [{ gear: it(10) }, { gear: [it(11)] }, { gear: null }], outerCamps: [{ gear: it(12) }], droppedTorches: [{ piece: it(13) }, { piece: 'x' }] },
  sceneCache: {
    scenes: [
      { sceneName: interior(2102157, 1 << 24), lootContainers: [{ items: [it(20)] }, { items: null }], decorOwn: { a: it(21), b: null, 'x/y~z': it(22) }, decorItems: { k: [it(23)], j: 5 } },
      { sceneName: interior(77, 5), lootContainers: [{ items: [it(24)] }] },
      { sceneName: interior(77, 5), lootContainers: [{ items: [it(25)] }] },
      { sceneName: interior(78, 6), lootContainers: [{ items: [it(26)] }] },
      { sceneName: interior(500, 9), lootContainers: [{ items: [it(27)] }], camps: [{ gear: it(28) }] },
      { sceneName: 'OnlineHome [x]', lootContainers: [{ items: [it(29)] }], decorOwn: [it(30), 4] },
      { sceneName: 'Caravan [1]', lootContainers: [{ items: [] }] },
      { sceneName: 'SailingCabin[2]', lootContainers: [{ items: [it(31)] }] },
      { sceneName: interior(90, 3), lootContainers: [{ items: [it(32)] }], droppedTorches: [{ piece: it(33) }] },
      { sceneName: 5 },
      null,
    ],
  },
  modData: {
    'come-sail-away': { placedBoats: [{ Items: [it(40)] }, { Items: {} }], packedCargoes: { 2: [it(41)], 1: [it(42)], z: 'no' } },
    NavalCombat: { party: { party: [{ items: [it(43)] }, {}] } },
    Revenant: { list: [{ sworn: true, companion: { items: [it(44)], gear: { head: it(45), hand: null, body: it(46) } } }, { sworn: true, defeated: true, companion: { items: [it(47)] } }, { sworn: 1 }, { companion: { items: [it(48)] } }] },
  },
  dragonKeep: { bags: [it(50)] },
};
const saves = [
  full,
  { ...full, ownedShip: 0, shipCrossed: true },
  { ...full, ownedShip: '1' },
  { ...full, ownedShip: -1, houses: 'x' },
  { ...full, ownedShip: null },
  {},
  { items: [it(1)], sceneCache: { scenes: 'no' }, modData: null },
];
for (const s of saves) for (const crossed of [false, true]) {
  const lists = possessedItemLists(s, { crossed });
  add('possessedItemLists', [s, crossed], { lists, at: placed(s, lists) });
}
add('standingHolders', [full], standingHolders(full).map(([rec, k]) => [pointers(full).get(rec), k]));

const pieces = [
  null, 5, 'x', [], {}, { rarity: 'rare' }, { rarity: 'common' }, { rarity: 'rare', bound: true }, { rarity: 'rare', questItem: true },
  { rarity: 'rare', bound: 1 }, { magic: true, stackCount: 2 }, { magic: true, stackCount: 1 }, { magic: true, stackCount: 2.5 },
  { templateIndex: 275 }, { templateIndex: 275, stackCount: 3 }, { artifact: true, uid: '0123456789abcdef' }, { magic: 1 },
  { provenance: 'x' }, { provenance: 'fedcba9876543210', uid: '0123456789abcdef' }, { provenance: 'FEDCBA9876543210', uid: '0123456789abcdef' },
  { rarity: 'legendary', uid: '0123456789abcdeg' }, { rarity: 'gilded', uid: 5 }, { rarity: 'aetheric', uid: '0123456789abcdef0' },
];
for (const p of pieces) {
  add('valuablePiece', [p], I.valuablePiece(p));
  add('ledgerKeyOf', [p], I.ledgerKeyOf(p));
}
const ent = { items: pieces.filter((p) => p && typeof p === 'object'), wagonItems: [{ rarity: 'rare', uid: '0123456789abcdef' }], bagItems: null };
add('carriedLedgerKeys', [ent], [...I.carriedLedgerKeys(ent)].sort());
for (const keys of [[], ['0123456789abcdef'], ['fedcba9876543210', 'nope', 'nope2'], ['0123456789abcdef', '0123456789abcdef']]) {
  const { pieces: got, unfound } = I.lockedPiecesOf(ent, keys);
  add('lockedPiecesOf', [ent, keys], [got, unfound]);
}
const r = mulberry32(4);
const bytes = [];
const rand = (b) => { for (let i = 0; i < b.length; i++) b[i] = Math.floor(r() * 256); bytes.push([...b]); return b; };
add('mintItemId', [[0, 1, 2, 255, 16, 15, 171, 205]], I.mintItemId((b) => { b.set([0, 1, 2, 255, 16, 15, 171, 205]); return b; }));
const stampMe = JSON.parse(JSON.stringify(ent));
stampMe.furnishings = [{ magic: true }, { magic: true, uid: 'abc' }];
const before = JSON.parse(JSON.stringify(stampMe));
const n = I.stampItemIds(stampMe, rand);
add('stampItemIds', [before, bytes], [n, stampMe]);
console.log(`a_possessed_items: ${write('a_possessed_items.json')} cases`);
