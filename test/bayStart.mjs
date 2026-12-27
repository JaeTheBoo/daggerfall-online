// @ts-check
// A synthetic Bay for the start quests' tests, in the port's own shapes (test/fb1004dTowns.mjs): Privateer's Hold with
// its item and spawn markers where the game's block holds them, the city of Daggerfall, a town with a tavern where Lady
// Brisienna can take a room, and a farm anywhere else in the region.
import { BUILDING_TYPES } from '../src/world/buildingNames.js';
import { FACTION_TYPES } from '../src/formats/factionFile.js';
import { PRIVATEERS_HOLD_MAP_ID } from '../src/world/dungeon/dungeonTextures.js';
import { packMachine, loadTables } from './qlSources.mjs';
import { town, dungeon, rmbBlock, worldOf, SPAWN, ITEM } from './fb1004dTowns.mjs';

/** A day, in the machine's seconds. */
export const DAY = 86400;
/** The Hold's quest item marker (199.18), at its place in S0000999.RDB. */
export const HOLD_ITEM_MARKER = Object.freeze([1428, -1824, 1699]);

/** An editor flat of `record` at a block position. */
const editorFlat = (record, x, y, z) => ({
  type: 3,
  position: record,
  xPos: x,
  yPos: y,
  zPos: z,
  resources: { flatResource: { textureArchive: 199, textureRecord: record } },
});
const HOLD_BLOCK = {
  position: 0,
  rdbBlock: {
    objectRootList: [{ rdbObjects: [editorFlat(ITEM, ...HOLD_ITEM_MARKER), editorFlat(SPAWN, 645, -41, 1585)] }],
  },
};
const BAY_BLOCKS = new Map([
  ['S0000999.RDB', HOLD_BLOCK],
  ['CITY.RMB', rmbBlock('CITY.RMB', [{ type: BUILDING_TYPES.Palace }])],
  ['INN.RMB', rmbBlock('INN.RMB', [{ type: BUILDING_TYPES.Tavern }])],
  ['FARM.RMB', rmbBlock('FARM.RMB', [{ type: BUILDING_TYPES.House1 }])],
]);

/** The Bay's four places: the Hold, Daggerfall (DaggerfallCity1's location id), Woodcroft Hall and a farm. */
function bayLocations() {
  const hold = dungeon({
    name: "Privateer's Hold",
    locationIndex: 0,
    mapId: PRIVATEERS_HOLD_MAP_ID,
    dungeonType: 0,
    block: 'S0000999.RDB',
  });
  hold.exterior.exteriorData.locationId = 0xc381;
  const city = town({ name: 'Daggerfall', locationIndex: 1, mapId: 1291010263, grid: ['CITY.RMB'] });
  city.exterior.exteriorData.locationId = 0xc36a;
  const inn = town({ name: 'Woodcroft Hall', locationIndex: 2, mapId: 5002, grid: ['INN.RMB'] });
  // the directory the remote pre-check reads
  inn.exterior.buildings.push({ buildingType: BUILDING_TYPES.Tavern, factionId: 0, nameSeed: 100, quality: 10 });
  const farm = town({ name: 'Ashwick Farm', locationIndex: 3, mapId: 5003, grid: ['FARM.RMB'] });
  return [hold, city, inn, farm];
}

/**
 * The machine as a host builds it, over the synthetic Bay. `at` moves the player (`hold` inside the Hold, `city` out in
 * Daggerfall's streets, `wilds` at the farm); `pack` holds the quest items the player carries by symbol name; `said` is
 * every popup and `given` every item handed to the player.
 * @param {{ now?: { s: number } }} [options]
 */
export function bay({ now = { s: 1e6 } } = {}) {
  loadTables();
  const locations = bayLocations();
  const [hold, city, , farm] = locations;
  const where = { loc: hold, inside: { dungeon: true } };
  const said = [],
    pack = new Set(),
    discovered = [],
    removed = [],
    given = [];
  const base = worldOf({ locations, blocks: BAY_BLOCKS });
  const world = {
    ...base,
    // the main quest's people are FACTION.TXT's individuals: Lady Brisienna (352), Prince Lhotun (382) and the other
    // royals S0000999 waits on (`Person ladyBrisienna ... named`, `when npc ... is available`)
    getFactionData: (id) => ({ ...base.getFactionData(id), type: FACTION_TYPES.Individual }),
    currentLocation: () => where.loc,
    playerInside: () => where.inside,
    isPlayerInLocationRect: () => !where.inside,
    currentLocationIndex: () => locations.indexOf(where.loc),
    discoverLocation: (_region, locationName) => discovered.push(locationName),
    mountCurrentSiteQuestResources: () => {},
  };
  const deps = {
    nowSeconds: () => now.s,
    skySeconds: () => 100 * DAY + 12 * 3600,
    world,
    showPopup: (quest, tokens) =>
      said.push({
        quest: quest.questName,
        text: (tokens ?? [])
          .map((token) => token.text)
          .join(' ')
          .replace(/\s+/g, ' ')
          .trim(),
      }),
    isPlayerInTown: () => !where.inside,
    giveItemToPlayer: (item) => given.push(item),
    removeItemFromPlayer: (item) => removed.push(item),
    carriesQuestItem: (resource) => pack.has(resource.symbol.name),
  };
  const m = packMachine(deps);
  const at = (place) => {
    where.loc = place === 'hold' ? hold : place === 'city' ? city : farm;
    where.inside = place === 'hold' ? { dungeon: true } : null;
  };
  const tick = (n = 1, step = 60) => {
    for (let i = 0; i < n; i++) {
      now.s += step;
      m.tick();
    }
  };
  const live = () => [...m.quests.values()].filter((quest) => !quest.questTombstoned).map((quest) => quest.questName);
  const quest = (name) =>
    [...m.quests.values()].find((running) => running.questName === name && !running.questTombstoned) ?? null;
  return { m, at, tick, live, quest, said, pack, discovered, removed, given, now, world, deps };
}

/** A quest's journal as [step, message id] pairs. */
export const logOf = (quest) => [...quest.activeLogMessages.values()].map((entry) => [entry.stepID, entry.messageID]);

/** A quest message's text, its tokens joined and its spaces folded. */
export const textOf = (quest, id) =>
  quest
    .getMessage(id)
    .getTextTokens(-1, () => 0)
    .map((token) => token.text)
    .join(' ')
    .replace(/\s+/g, ' ')
    .trim();
