// World Tooltips' namer ladder (crates/dfo-sysb/src/swb/world_tooltips.rs): worldTooltips.js's words. An item's long
// name is itemInfo.js's (ported in dfo-items): each item carries the JS's answer as `_n` for the Rust host to read.
import { register } from 'node:module';
register('data:text/javascript,' + encodeURIComponent(`export async function resolve(s, ctx, next) {
  if (s.endsWith('firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
  return next(s, ctx);
}`));
await import('../items/boot.mjs');
const w = await import('../../../src/systems/worldTooltips.js');
const { itemLongName } = await import('../../../src/systems/item/itemInfo.js');
const { sysbCases } = await import('./cases.mjs');

const c = sysbCases();
for (const [n, a, r] of [['Bob', -1, -1], ['', -1, -1], ['Bob', 175, 0], ['Bob', 175, 15], ['Bob', 175, 16], ['', 175, 99], ['X', 175, 2.5], ['X', 174, 3]])
  c.add('npcHoverName', [n, a, r], w.npcHoverName(n, { archive: a, record: r }));
for (const t of [0, 1, 2, 3, 5, 6, 8, 10]) for (const m of [74037, 61027, 61028, 74143, 62323, 72019, 1, 0]) for (const h of [false, true])
  c.add('actionName', [t, m, h], w.actionName(t, m, { hideInteract: h }));
for (const m of [41003, 41027, 41034, 41051, 41820, 41813, 41810, 1, 0, 41835]) c.add('houseContainerName', [m], w.houseContainerName(m));
for (const t of ['Chest', '']) for (const o of [false, true]) for (const s of [false, true]) c.add('houseContainerHover', [t, o, s], w.houseContainerHover(t, { owned: o, searched: s }));
const it = (o) => ({ ...o, _n: itemLongName(o) });
const piles = [null, [], [null], [it({ group: 'Weapons', templateIndex: 113, material: 0 })], [it({ group: 'Weapons', templateIndex: 113, material: 0, stackCount: 3 }), 0],
  [it({ group: 'Weapons', templateIndex: 131, stackCount: 20 })], [it({ group: 'Weapons', templateIndex: 113 }), it({ group: 'Armor', templateIndex: 102, material: 512 })],
  [it({ group: 'Gems', templateIndex: 125, stackCount: 1 })], [it({ group: 'Nope', templateIndex: -5 })]];
for (const p of piles) c.add('lootPileName', [p], w.lootPileName(p));
for (const n of ['Rat', '', null]) c.add('corpseName', [n], w.corpseName(n));
for (const n of ['Anna', '']) for (const h of [false, true]) c.add('mobileEntityName', [n, h], w.mobileEntityName(n, { hostile: h }));
for (const n of ['Anna', '']) c.add('mobilePersonName', [n], w.mobilePersonName(n));
for (const [i, a, r] of [[null, 211, 54], [null, 211, 53], [it({ group: 'Gems', templateIndex: 125 }), -1, -1], [null, -1, -1], [it({ group: 'Nope', templateIndex: -9 }), 0, 0]])
  c.add('questResourceName', [i, a, r], w.questResourceName(i, { archive: a, record: r }));
for (const l of [false, true]) for (const v of [0, 5, 2.5]) c.add('actionDoorName', [l, v], w.actionDoorName(l, v));
const objs = [null, { triggerFlag: 2, modelIdNum: 1, kind: 'door' }, { triggerFlag: 8, modelIdNum: 1, kind: 'door', currentLockValue: 7 },
  { triggerFlag: 0, modelIdNum: 1, kind: 'door', special: true }, { triggerFlag: 10, modelIdNum: 74143, kind: 'door' }, { triggerFlag: 10, modelIdNum: 1, kind: 'lever' },
  { triggerFlag: 2, modelIdNum: 74143, kind: 'other' }];
for (const o of objs) for (const h of [false, true]) c.add('actionObjectName', [o, h], w.actionObjectName(o, { hideInteract: h }));
const KINDS = ['building', 'buildingExit', 'dungeonEntrance', 'dungeonExit', 'nope'];
const DOORS = [
  {}, { displayName: 'The Inn', locationName: 'Daggerfall' }, { locationName: 'Daggerfall', buildingType: 23 }, { buildingType: 23 },
  { displayName: 'Shop', unlocked: false, quality: 13, buildingType: 9 }, { displayName: 'Guild', unlocked: false, quality: 7, buildingType: 11 },
  { displayName: 'Palace', unlocked: false, quality: 20, buildingType: 16 }, { displayName: 'House', unlocked: false, quality: 4, buildingType: 1 },
  { displayName: 'House', unlocked: false, quality: 4, buildingType: 17 }, { displayName: 'Temple', unlocked: false, quality: 9, buildingType: 14 },
  { regionName: 'Morrowind', inTown: false }, { regionName: 'Morrowind', locationName: 'Ebonheart', inTown: true },
  { locationName: 'The Brass Hollow', tier: 'super', size: 'Large' }, { locationName: 'Elite The Pit', tier: 'elite' },
  { locationName: 'Mournoth Keep', tier: 'regular', size: 'Small' }, { locationName: '', tier: 'elite' }, { locationName: 'Keep', tier: 'odd' },
];
for (const k of KINDS) for (const d of DOORS) c.add('staticDoorName', [k, d], w.staticDoorName(k, d));
const PIECES = [null, { item: true }, { storage: true, model: 3 }, { storage: true }, { station: true }, { storage: true, station: true, model: 1 }, {}];
const WORDS = [{}, { itemTitle: 'Sword' }, { boardTitle: 'Board' }, { catalogueName: 'Chest', stationName: 'Forge' }, { containerName: 'Box' }, { containerName: 'Box', stationName: 'Loom' }, { catalogueName: '', stationName: 'Loom' }];
for (const p of PIECES) for (const o of WORDS) c.add('indoorDecorHover', [p, o], w.indoorDecorHover(p, o));
console.log(`sysb swb_tooltips: ${c.write('swb_tooltips.json')} cases`);
