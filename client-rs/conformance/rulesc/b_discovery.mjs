// What the player has found (systems/discovery.js) against the Rust port: scripts of operations both sides replay,
// each answer recorded with a snapshot after it.
import * as D from '../../../src/systems/discovery.js';
import { configureLayoutPins, layoutStampOfTown, _resetLayoutPins } from '../../../src/systems/layoutPins.js';
import { rulescCases, recorder } from './cases.mjs';

const { add, write } = rulescCases();

let vendor = false;
let quests = { names: {}, owned: [] };
const towns = (id) => (/^\d+:Out/.test(id) ? null : -1);
const setup = () => {
  _resetLayoutPins?.();
  configureLayoutPins({ vendorOn: (v) => vendor && v === 'beautiful-villages', locationKeyOfTown: (r, n) => (n.startsWith('Out') ? null : -1) });
};
setup();
vendor = true;
const stampOn = layoutStampOfTown('1:A');
vendor = false;
const stampOff = layoutStampOfTown('1:A');
const qs = () => ({
  currentMapID: () => 7,
  isBuildingQuestResource: (mapId, key) => (key in quests.names ? { isQuestResource: true, pcLearnedAboutExistence: quests.names[key] !== null, overrideBuildingName: quests.names[key] ?? undefined } : null),
  ownsHouse: (key) => quests.owned.includes(key),
});

function run(ops) {
  D.restoreDiscovery(null);
  vendor = false;
  quests = { names: {}, owned: [] };
  const out = [];
  for (const [op, ...a] of ops) {
    let r;
    switch (op) {
      case 'vendor': vendor = a[0]; break;
      case 'quests': quests = a[0]; break;
      case 'discoverBuilding': r = D.discoverBuilding(a[0], a[1], a[2], a[3] ? qs() : null); break;
      case 'restamp': r = D.restampQuestNames(a[0], a[1] ? qs() : null); break;
      case 'custom': r = D.setDiscoveredBuildingCustomName(a[0], a[1], a[2]); break;
      case 'lockGet': r = D.getLastLockpickAttempt(a[0], a[1]); break;
      case 'lockSet': D.setLastLockpickAttempt(a[0], a[1], a[2]); break;
      case 'has': r = D.hasDiscoveredBuilding(a[0], a[1]); break;
      case 'get': r = D.getDiscoveredBuilding(a[0], a[1]); break;
      case 'undiscover': D.undiscoverBuilding(a[0], a[1], a[2], a[3]); break;
      case 'list': r = D.discoveredBuildings(a[0]); break;
      case 'loc': r = D.discoverLocation(a[0], a[1]); break;
      case 'hasLoc': r = D.hasDiscoveredLocationId(a[0]); break;
      case 'made': r = D.foundMadePlaces(); break;
      case 'random': { const rr = recorder(a[1]); r = [D.discoverRandomLocation(a[0], rr.roll), rr.rolls]; break; }
      case 'restore': D.restoreDiscovery(a[0], { houses: a[1] }); break;
      case 'prune': r = D.pruneDiscoveryLayouts(); break;
      default: throw new Error(op);
    }
    out.push([r === undefined ? null : r, D.snapshotDiscovery()]);
  }
  return out;
}
const bld = (key, name, extra = {}) => ({ buildingKey: key, name, factionId: 0, quality: 5, buildingType: 17, ...extra });
const SCRIPTS = [
  [
    ['discoverBuilding', '5:Daggerfall', bld(1, 'House A'), null, false],
    ['discoverBuilding', '5:Daggerfall', bld(1, 'House A2'), null, false],
    ['discoverBuilding', '5:Daggerfall', bld(2, 'Bank', { buildingType: 3 }), 'My Bank', false],
    ['discoverBuilding', '5:Daggerfall', bld(2, 'Bank', { buildingType: 3 }), 'Bank', false],
    ['discoverBuilding', '5:Daggerfall', null, null, false],
    ['discoverBuilding', '5:Daggerfall', { name: 'nokey' }, null, false],
    ['discoverBuilding', '5:Daggerfall', { buildingKey: 9 }, null, false],
    ['quests', { names: { 1: 'Quest House', 3: 'Q3', 4: null, 5: '' }, owned: [3] }],
    ['discoverBuilding', '5:Daggerfall', bld(3, 'Owned'), null, true],
    ['discoverBuilding', '5:Daggerfall', bld(4, 'Unlearned'), null, true],
    ['discoverBuilding', '5:Daggerfall', bld(5, 'Empty'), null, true],
    ['discoverBuilding', '5:Daggerfall', bld(6, 'TG', { factionId: 42 }), null, true],
    ['restamp', '5:Daggerfall', true],
    ['discoverBuilding', '5:Daggerfall', bld(1, 'House A'), null, true],
    ['quests', { names: { 1: 'Quest House 2', 6: 'TG2' }, owned: [] }],
    ['restamp', '5:Daggerfall', true],
    ['restamp', '5:Daggerfall', false],
    ['restamp', 'nowhere', true],
    ['custom', '5:Daggerfall', 1, '  Home  '],
    ['custom', '5:Daggerfall', 99, 'x'],
    ['custom', '5:Daggerfall', 2, null],
    ['lockSet', '5:Daggerfall', 1, 45],
    ['lockGet', '5:Daggerfall', 1],
    ['lockGet', '5:Daggerfall', 77],
    ['has', '5:Daggerfall', 1], ['has', '5:Daggerfall', 77], ['get', '5:Daggerfall', 2], ['get', 'x', 2],
    ['undiscover', '5:Daggerfall', 6, false, null],
    ['undiscover', '5:Daggerfall', 2, true, null],
    ['undiscover', '5:Daggerfall', 2, false, 'Wrong'],
    ['undiscover', '5:Daggerfall', 2, false, 'Bank'],
    ['undiscover', '5:Daggerfall', 1, true, null],
    ['list', '5:Daggerfall'], ['list', 'none'],
  ],
  [
    ['loc', 1234, { regionName: 'Daggerfall', locationName: 'Town' }],
    ['loc', 1234 + 1048576 * 3, { regionName: 'Again' }],
    ['loc', 0xf0000005, { regionName: 'Hall' }],
    ['loc', 700 * 1000 + 1400 + 1048576 * 2, { regionName: 'Skyrim', locationName: 'Past' }],
    ['loc', 550000, {}],
    ['loc', 0xe7 * 1048576 + 500003, { regionName: 'Ether', locationName: 'Isle' }],
    ['hasLoc', 1234], ['hasLoc', 1234 + 1048576], ['hasLoc', 0xf0000005], ['hasLoc', 99],
    ['made'],
    ['random', [{ mapId: 1234, name: 'Town', regionName: 'R' }, { mapId: 5, name: 'Five', regionName: 'R' }, { mapId: 6, name: 'Six', discovered: true }, { mapId: 7, name: 'Seven', regionName: 'R' }], 3],
    ['random', [{ mapId: 1234, name: 'Town' }], 4],
    ['random', [], 5],
  ],
  [
    ['vendor', true],
    ['discoverBuilding', '5:Daggerfall', bld(1, 'House A'), null, false],
    ['discoverBuilding', '5:OutTown', bld(1, 'House A'), null, false],
    ['vendor', false],
    ['discoverBuilding', '6:Wayrest', bld(1, 'House W'), null, false],
    ['prune'],
    ['vendor', true],
    ['discoverBuilding', '6:Wayrest', bld(2, 'House W2'), null, false],
    ['prune'],
    ['vendor', false],
    ['prune'],
  ],
  [
    ['restore', { buildings: { '5:Daggerfall': { 1: { buildingKey: 1, displayName: 'Old' }, 2: { buildingKey: 2, displayName: 'B', isOverrideName: true } },
      '63:Whiterun': { 7: { buildingKey: 7, displayName: 'Deed House' }, 8: { buildingKey: 8, displayName: 'Other' } },
      '63:Whiterun#9': { 3: { buildingKey: 3, displayName: 'kept' } }, 'bad': null },
      locations: { 1234: { regionName: 'R', locationName: 'L' }, 500100: { regionName: 'gone' }, 2000000: { regionName: 'big' } },
      layouts: { '5:Daggerfall': 'beautiful-villages@?', '63:Whiterun': 'x', 'e': '' } },
      [{ buildingKey: 7, mapId: 9 + 1048576 * 0 + 500000 + 1048576, location: 'Whiterun' }, { buildingKey: 8, mapId: 12, location: 'Whiterun' }, null, { buildingKey: 0, mapId: 600000, location: 'Whiterun' }]],
    ['list', '5:Daggerfall'],
    ['restore', { '5:Daggerfall': { 4: { buildingKey: 4, displayName: 'Legacy' } } }, null],
    ['restore', null, null],
    ['restore', { buildings: { '63:Whiterun': { 7: { buildingKey: 7, displayName: 'Deed' } } } }, [{ buildingKey: 7, mapId: 1048576 * 5 + 600001, location: 'Whiterun' }, { buildingKey: 7, mapId: 1048576 * 6 + 600002, location: 'Whiterun' }]],
  ],
];
SCRIPTS.forEach((ops, i) => add('script', [i, stampOn, stampOff, ops], run(ops)));
for (const loc of [null, {}, { regionIndex: 5, name: 'Daggerfall', mapTableData: { mapId: 1234 } }, { regionIndex: 63, name: 'Whiterun', mapTableData: { mapId: 1048576 + 600000 } },
  { regionIndex: 63, name: 'W', mapTableData: { mapId: -5 } }, { regionIndex: 2, name: 'X', mapTableData: { mapId: 'abc' } }])
  add('townBookOf', [loc], D.townBookOf(loc));
for (const id of [0, 1234, 499999, 500000, 1048575, 1048576 + 7, -1, 0xffffffff, 2 ** 33 + 5, 1.5]) add('discoveryKeyOf', [id], D.discoveryKeyOf(id));
for (const [rec, live] of [[null, 'x'], [{ displayName: 'A', buildingType: 3 }, 'Live'], [{ displayName: 'A', buildingType: 3, isOverrideName: true }, 'Live'], [{ displayName: 'A', buildingType: 3 }, ''], [{ buildingType: 4 }, 'Live']])
  add('shownBuildingName', [rec, live], D.shownBuildingName(rec, live));
add('bakedKnownTypes', [], [...D.BAKED_KNOWN_TYPES]);
console.log('b_discovery', write('b_discovery.json'));
