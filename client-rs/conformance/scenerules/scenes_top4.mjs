// A dungeon's identity, a kept copy's key, a vault as spoils, the arrival's set-down and the room base's place,
// factors and piles (dungeon_identity.rs, super_dungeon.rs, delve_vault_served.rs, arrival_set_down.rs,
// room_base_roll.rs).
import { dungeonIdOf, dungeonIdentity } from '../../../src/scenes/dungeonIdentity.js';
import { worldLaneMapId, ABYSS_WORLD_LANE, SPAWN_WORLD_LANE } from '../../../src/world/worldWide/worldLanes.js';
import { sdCopyKeyOf } from '../../../src/scenes/superDungeon/sdCopy.js';
import { vaultAsSpoils } from '../../../src/scenes/delve/delveVaultServed.js';
import { createArrivalSetDown } from '../../../src/scenes/arrivalSetDown.js';
import { lootPlace, eliteLootOptions, lootPileMarkers } from '../../../src/scenes/roomBaseRoll.js';
import { ROOM_TAKEN_TEXT, ROOM_LAPSED_TEXT, LOOT_SKEW_TEXT, ROOM_CLAIM_TIMEOUT_MS, ROOM_PUT_RESAY_MS } from '../../../src/systems/roomLoot.js';
import { CLAIM_KEEP_MS, CLAIMS_KEPT_MAX } from '../../../src/systems/loot/claimLedger.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();

// ── dungeonIdentity: the Bay's ids masked, the port's whole, an abyss past the Bay its pit's ground ──
const abyssPast = worldLaneMapId(ABYSS_WORLD_LANE, -3000, 2500);
const abyssFar = worldLaneMapId(ABYSS_WORLD_LANE, 5000, -6000);
const spawnPast = worldLaneMapId(SPAWN_WORLD_LANE, 1200, 900);
const ids = [0, 123456, 499999, 500000, 0x12345 | 0x100000, 0x7ffff | 0x600 << 20, abyssPast, abyssFar, spawnPast, 4294967295, -5, 1.5, NaN];
for (const id of ids) c.add('dungeonIdOf', [id], dungeonIdOf(id));
const ground = (x, y) => (x === 5000 ? null : { climate: (x * 7 + y) % 13, region: Math.abs(y) % 71 });
for (const id of ids)
  for (const loc of [{ climate: { worldClimate: 226 }, regionIndex: 17 }, {}, { climate: null, regionIndex: 0 }]) {
    const l = { ...loc, mapTableData: { mapId: id } };
    c.add('dungeonIdentity', [l], dungeonIdentity(l, ground));
  }

// ── sdCopyKeyOf: one kept copy a lane, the Bay's lane the old key ──
for (const s of [1, 9_999_999, 10_000_000, 10_000_001, 80_000_005, 0, -1, NaN]) c.add('sdCopyKeyOf', [s], sdCopyKeyOf(s));

// ── vaultAsSpoils ──
const gold = (n) => ({ group: 'Currency', templateIndex: 276, ...(n === undefined ? {} : { stackCount: n }) });
c.add('vaultAsSpoils', [[gold(40), gold(), { group: 'Weapons', templateIndex: 3 }, { group: 'Currency', templateIndex: 277 }, { group: 'Currency', templateIndex: '276' }, gold(null)]],
  vaultAsSpoils([gold(40), gold(), { group: 'Weapons', templateIndex: 3 }, { group: 'Currency', templateIndex: 277 }, { group: 'Currency', templateIndex: '276' }, gold(null)]));

// ── the arrival's set-down: a fake collider whose hits read off the ray's numbers ──
const collider = {
  raycastHit(from, dir) {
    const h = Math.abs(Math.round(from[0] * 7 + from[1] * 11 + from[2] * 3 + dir[0] * 13 + dir[1] * 17 + dir[2] * 19)) % 6;
    if (h === 0) return null;
    return { dist: h === 5 && from[0] < 0 ? Infinity : 1, back: h !== 1 };
  },
};
const pile = (x, z, items, container) => ({ pos: [x, 0, z], items, ...(container ? { container: true } : {}) });
const it = (n) => ({ name: `p${n}`, stackCount: n });
const piles = [];
for (let x = -3; x <= 3; x++) for (let z = -2; z <= 2; z++) piles.push(pile(x * 0.7, z * 1.3, [it(x + 4), it(z + 9)], x === 0 && z === 1));
piles.push(pile(1, 1, []), pile(2, 2, null));
const scripts = [
  [['land', [0, 0, 0]]],
  [['hold', [it(1)], false], ['hold', [], false], ['land', [1, 2, 3]], ['land', [1, 2, 3]]],
  [['hold', [it(2), 5], true], ['unburied', piles, true], ['land', [4, 0, 4]]],
  [['hold', [it(3)], false], ['unburied', piles, false], ['reset'], ['hold', [it(4)], true], ['land', [0, 1, 0]]],
  [['unburied', piles, true], ['hold', [it(6)], false], ['land', [-1, 0, -1]]],
];
for (const script of scripts) {
  const out = [];
  const drops = [];
  const says = [];
  const a = createArrivalSetDown({ dropPile: (items, feet) => drops.push([items, feet]), say: (t) => says.push(t) });
  for (const [op, x, y] of script) {
    if (op === 'reset') out.push(a.reset() ?? null);
    else if (op === 'hold') out.push(a.hold(x, { crate: y }) ?? null);
    else if (op === 'unburied') out.push(a.unburied(x, y ? collider : null));
    else {
      drops.length = 0;
      says.length = 0;
      const n = a.land(x);
      out.push({ n, drops: [...drops], says: [...says] });
    }
  }
  c.add('arrivalSetDown', [script], out);
}

// ── lootPlace / eliteLootOptions / lootPileMarkers ──
const locs = [
  { mapTableData: { dungeonType: 0 } },
  { mapTableData: { dungeonType: 9 }, elite: true },
  { mapTableData: { dungeonType: 18 } },
  { mapTableData: { dungeonType: '5' } },
  { mapTableData: { dungeonType: '05' } },
  { mapTableData: { dungeonType: 99 } },
  { mapTableData: { dungeonType: 2.5 } },
  { mapTableData: {} },
  null,
];
for (const location of locs)
  for (const [superTier, wild, ring] of [[false, false, 0], [true, false, 0], [false, true, 0], [false, true, 2], [true, true, 1]]) {
    const p = lootPlace({ location, superTier, wild, ring });
    c.add('lootPlace', [location, superTier, wild, ring], { lootKey: p.lootKey, superTier: p.superTier, elite: p.elite, wild: p.wild, ring: p.ring });
    for (const rec of [null, { superTier: true }, { elite: true }, { elite: true, superTier: 0 }, {}])
      c.add('eliteLootOptions', [rec, { lootKey: p.lootKey, superTier: p.superTier, elite: p.elite, wild: p.wild, ring: p.ring }], eliteLootOptions(rec, p));
  }
const blocks = [
  { originX: 10, originZ: -20, layout: { markers: [
    { record: 19, x: 1, y: 2, z: 3, position: 7 },
    { archive: 216, record: 3, x: -1, y: 0.5, z: 4, position: 8 },
    { archive: 210, record: 19, x: 0, y: 0, z: 0, position: 9 },
    { record: 18, x: 0, y: 0, z: 0, position: 10 },
    { archive: 0, record: 19, x: 5, y: 5, z: 5, position: 11 },
  ] } },
  { originX: -2.5, originZ: 0, layout: { markers: [] } },
  { originX: 0, originZ: 100, layout: { markers: [{ archive: 216, x: 2, y: 2, z: 2, position: 1 }, { record: 19, x: 0.25, y: 1, z: -3 }] } },
];
c.add('lootPileMarkers', [blocks], lootPileMarkers(blocks).map((p) => ({ pos: p.pos, isFixed: p.isFixed, stopKey: p.stopKey, position: p.marker.position ?? null })));

// ── room loot's words and clocks ──
c.add('roomLootWords', [], [ROOM_TAKEN_TEXT, ROOM_LAPSED_TEXT(), LOOT_SKEW_TEXT(), ROOM_CLAIM_TIMEOUT_MS, ROOM_PUT_RESAY_MS, CLAIM_KEEP_MS, CLAIMS_KEPT_MAX]);

console.log('scenes_top4', c.write('scenes_top4.json'));
