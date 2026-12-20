// One list of a place's stock, rolled on a judge's thread (actWorker.js) with the game's own code: a shop's shelf or a
// house's container, as an online page stocks it, on dice seeded by the list's name. The building's type is the
// files' own where the judge can read it (judgePlaces.js), else the one the page named. Luck is the room's 50, as a
// dungeon's shared roll reads it. A potion seller's potions are brewed at its grade (sellerPlaces.js).
import { stockShopShelf, stockHouseContainer, isEndlessStock, endlessArrowsAt, calculateCost, calculateTradePrice, ONLINE_HAGGLE_MAX, stockSoulGems, stockGuildMagicItems, isShop } from '../../src/systems/shopStock.js';
import { stockPlaceOf } from './stockPlaces.js';
import { potionSellerAt, sellsPotions } from './sellerPlaces.js';
import { staplePotions } from '../../src/systems/potionShelves.js';
import { yardStock, yardBuysItem, YARD_QUALITY } from '../../src/systems/merchantYards.js';
import { horseCareRules } from '../../src/systems/upkeep/upkeepSwitch.js';
import { getMagicItemTemplates } from '../../src/systems/loot/loot.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { raiseContainerLootSpawned } from '../../src/systems/containerLoot.js';
import { LOOT_CONTAINER_TYPES } from '../../src/systems/sceneCache.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { seededRolls } from '../../src/systems/seededRolls.js';
import { COUNTER_INDEX_MID, COUNTER_QUALITY_MID } from '../../src/systems/counterPrice.js';
import { actPlaceOf } from '../../src/systems/actPlace.js';
import { rollSearchOutcome, mintSearchFind, SEARCH_KINDS, SEARCH_LOOT_MAX } from '../../src/systems/searchables.js';
import { dungeonRarityTier, dungeonFamily } from '../../src/systems/loot/lootRarity.js';
import { stockSourceOk, STOCK_LIST_MAX, STOCK_ROLL_KIND } from '../../src/net/realm/stockBook.js';
import { asOnlinePage } from './lootRolls.js';
import { treasurePileItems, campPileItems, treasureHall } from '../../src/systems/loot/pileRolls.js';
import { riteChestItems } from '../../src/systems/riteChest.js';
import { isCellRoom } from '../../src/net/wire.js';
import { worldRegionPrice } from '../../src/systems/worldTick.js';

const STOCK_LUCK = 50;
const GRAVEYARD_TYPE = 18;
/** The least a shelf's piece costs: this share of what the best haggler pays for it at the shop's quality, with no
 *  other price read. The page's own price is never under it, whatever the region, the day or the piece. */
export const STOCK_FLOOR_SHARE = 0.15;
/** The least one of `it` costs at a shop of `quality`. @param {any} it @param {number} quality */
export function shelfFloor(it, quality) {
  const value = Number.isFinite(it?.value) && it.value > 0 ? it.value : 0;
  const best = { mercantile: ONLINE_HAGGLE_MAX, personality: ONLINE_HAGGLE_MAX };
  return Math.floor(calculateTradePrice(calculateCost(value, quality), quality, best, false, { online: true }) * STOCK_FLOOR_SHARE);
}
/** A shop's quality is the stock's own word: the middle on most days, and one day in STOCK_QUALITY_ODD_DAYS a
 *  better or a poorer day, within STOCK_QUALITY_SPREAD of it. Every shelf of a shop reads the same day. */
export const STOCK_QUALITY_MID = COUNTER_QUALITY_MID;
export const STOCK_QUALITY_SPREAD = 5;
export const STOCK_QUALITY_ODD_DAYS = 4;
/** One model record for each of a house container's five loot tables (shopStock.js stockHouseContainer). */
export const CUPBOARD_RECORDS = Object.freeze([0, 2, 4, 11, 15]);
/** The table of cupboard `i` in the building at `seat`: the stock's own pick, the same every day. @param {string} seat @param {number} i */
export function cupboardRecord(seat, i) {
  return CUPBOARD_RECORDS[Math.floor(seededRolls(`stock|table|${seat}|${i}`)() * CUPBOARD_RECORDS.length)];
}
/** The quality of the shop at `seat` on the stock's day `day`. @param {string} seat @param {number} day */
export function shopQuality(seat, day) {
  const rolls = seededRolls(`stock|quality|${seat}|${day}`);
  if (Math.floor(rolls() * STOCK_QUALITY_ODD_DAYS) !== 0) return STOCK_QUALITY_MID;
  return STOCK_QUALITY_MID - STOCK_QUALITY_SPREAD + Math.floor(rolls() * (2 * STOCK_QUALITY_SPREAD + 1));
}
/** The classic minutes of the stock's day. */
const DAY_MINUTES = 1440;
const SHAPE = Object.freeze({ ok: false, why: 'shape' });
const FAILED = Object.freeze({ ok: false, why: 'error' });

/** `fn` run with every stray draw on `rolls`, so a list's roll is its name's alone. */
function withDice(rolls, fn) {
  const was = Math.random;
  Math.random = rolls;
  try {
    return fn();
  } finally {
    Math.random = was;
  }
}

/** Whether a shelf's piece never sells out: the bag, the kits, rations and picks, and a General Store's arrows. */
const neverOut = (type, s) => (it) => isEndlessStock(it) || (s.k === 'shelf' && s.i === 0 && endlessArrowsAt(type) && it?.group === 'Weapons' && it.templateIndex === ARROW_TEMPLATE);

/** A guild's shelf, on the day's own dice as the page's is: soul gems, the seller's staples, magic items, magic items with gems. */
function guildShelf(m, quality, sheet, seller) {
  const day = { quality, gameMinutes: m.day * 1440 };
  const soulPointsOf = (/** @type {number} */ t) => ENEMY_BASICS[t]?.soulPts ?? 0;
  if (m.s.i === 0) return stockSoulGems(day, { soulPointsOf });
  if (m.s.i === 1) return staplePotions(seller);
  return stockGuildMagicItems({ ...day, sellsSoulGems: m.s.i === 3 }, { magicItemTemplates: getMagicItemTemplates(), playerLevel: sheet.level, gender: sheet.gender, soulPointsOf });
}
/**
 * A town's yard as the page mints it, by the town's map id and the day: the stable, or the wagon yard. A page whose
 * player turned horse care the other way prices the same horses the other way, so the stable holds each at both.
 */
function townYard(m) {
  const town = /^town:m(\d{1,10})/.exec(m.seat);
  const kind = m.s.i === 0 ? 'stable' : 'transport';
  const cared = !!horseCareRules();
  const of = (/** @type {boolean} */ priced) => yardStock(kind, { mapId: town ? Number(town[1]) : 0, day: m.day, online: true, priced });
  return [...of(cared), ...(kind === 'stable' ? of(!cared).filter((/** @type {any} */ it) => yardBuysItem(kind, it)) : [])];
}

/**
 * What a search of the thing `m.s` names turns up, rolled as a page's own search rolls it: the outcome, and on a
 * find its pieces, at the dungeon's own tier where the files name the place. Luck is the room's 50.
 * @param {any} m @param {() => number} rolls @param {{ level: number, gender: string }} sheet @param {any} place
 */
function searchFind(m, rolls, sheet, place) {
  // a graveyard's stone is a Cemetery's (DFRegion.DungeonTypes 18), as the page rolls it
  const dt = m.s.gy === 1 ? GRAVEYARD_TYPE : place && place.kind === 'dungeon' ? (place.dungeonType ?? undefined) : undefined;
  const o = rollSearchOutcome({ graveyard: m.s.gy === 1, rolls });
  const found = o !== 'loot' ? [] : mintSearchFind(m.s.sk, { ...sheet, tier: dungeonRarityTier(dt), family: dungeonFamily(dt), luck: STOCK_LUCK, rolls });
  return { items: found.slice(0, SEARCH_LOOT_MAX), o };
}

/**
 * The pieces of a container the page lays as a scene's own, by the chain the page rolls it with (pileRolls.js,
 * riteChest.js) on the list's dice, or null for another kind. A treasure pile reads the location's type from the
 * files, where they name the place. @param {any} m @param {{ level: number, gender: string }} sheet @param {any} place
 * @param {() => number} rolls
 */
function scenePile(m, sheet, place, rolls) {
  const who = { ...sheet, luck: STOCK_LUCK, rolls };
  if (m.s.k === 'treasure') return asOnlinePage(() => withDice(rolls, () => treasurePileItems(place?.locationType ?? m.s.lt ?? -1, who)));
  if (m.s.k === 'camp') return asOnlinePage(() => withDice(rolls, () => campPileItems({ ...who, bounty: m.s.b === 1 })));
  if (m.s.k === 'rite') return asOnlinePage(() => withDice(rolls, () => riteChestItems(sheet.level, rolls)));
  return null;
}

/**
 * The list `m` names: `{ key, seat, day, s, lv, g }`, the source `s` as the page named it, the character's level and
 * gender as its home holds them. Answers the pieces, which of them never sell out, and the least each costs.
 * @param {any} m
 */
export function rollStock(m) {
  const rolls = seededRolls(`stock|${m.key}`);
  // dice of the roll's own, handed in: a shelf rolled on the page's default dice is one the page asks the server for
  const dice = () => rolls();
  const place = actPlaceOf({ at: m.seat });
  const type = (place ? place.building?.type : null) ?? m.s.bt;
  const quality = shopQuality(m.seat, m.day);
  const seller = sellsPotions(m.s, type) ? potionSellerAt(m.seat, place) : null;
  const sheet = { level: Number.isSafeInteger(m.lv) && m.lv >= 1 ? m.lv : 1, gender: m.g === 'female' ? 'female' : 'male' };
  // a list the place does not hold is an empty one, kept as any list is: it is never rolled again that day. The
  // files' type rides beside why, for the log to set against the page's
  const no = stockNowhere(m.seat, m.s, place);
  const filesType = place?.building?.type;
  if (no) return { items: [], endless: [], floors: [], no, ...(Number.isSafeInteger(filesType) ? { ft: filesType } : {}) };
  // a scene's own container: a treasure pile, a camp's pile, a rite's chest, each taken for nothing
  const pile = scenePile(m, sheet, place, dice);
  if (pile) return { items: pile.slice(0, STOCK_LIST_MAX), endless: pile.map(() => false), floors: pile.map(() => 0) };
  if (m.s.k === 'search') {
    // a kind the game does not search is no list; a find is taken, never bought, and its outcome rides beside it
    if (!Object.hasOwn(SEARCH_KINDS, m.s.sk)) throw new RangeError('search kind');
    const found = asOnlinePage(() => withDice(rolls, () => searchFind(m, dice, sheet, place)));
    return { items: found.items, endless: found.items.map(() => false), floors: found.items.map(() => 0), o: found.o };
  }
  const items = asOnlinePage(() =>
    withDice(rolls, () => {
      if (m.s.k === 'guild') return guildShelf(m, quality, sheet, seller);
      if (m.s.k === 'yard') return townYard(m);
      const shelf = m.s.k === 'shelf';
      const region = Number.isSafeInteger(place?.regionIndex) ? place.regionIndex : null;
      const made = shelf
        ? stockShopShelf({ buildingType: type, quality }, sheet, { rolls: dice, shelfIndex: m.s.i, region, seller })
        : stockHouseContainer({ buildingType: type, record: cupboardRecord(m.seat, m.s.i) }, sheet, { rolls: dice, contRand: () => Math.floor(rolls() * 0x7fff) });
      const containerType = shelf ? LOOT_CONTAINER_TYPES.ShopShelves : LOOT_CONTAINER_TYPES.HouseContainers;
      return raiseContainerLootSpawned({ containerType, items: made, buildingType: type, quality, luck: STOCK_LUCK, rolls });
    }),
  );
  const list = items.slice(0, STOCK_LIST_MAX);
  // a cupboard's piece is taken, never bought; a yard prices at its own quality and never sells out
  const yard = m.s.k === 'yard';
  const floors = list.map((it) => (m.s.k === 'house' ? 0 : shelfFloor(it, yard ? YARD_QUALITY : quality)));
  return { items: list, endless: yard ? list.map(() => true) : list.map(neverOut(type, m.s)), floors, ...counterTerms(m, quality, place) };
}

/**
 * The terms a shop's counter trades at on the list's day, for a shelf's list: its quality and the region's price
 * index on the world's walk (worldTick.js worldRegionPrice), which the page's trade window takes as its own. None
 * for a cupboard or a yard, which a yard's own index prices. @param {any} m @param {number} quality @param {any} place
 */
export function counterTerms(m, quality, place) {
  if (m.s.k !== 'shelf' && m.s.k !== 'guild') return {};
  const region = Number.isSafeInteger(place?.regionIndex) ? place.regionIndex : null;
  // the region whose calendar names the day's holiday, and a guild's shelf its hall's guild, for the price's halving
  const hall = m.s.k === 'guild' && Number.isSafeInteger(place?.building?.factionId) && place.building.factionId > 0 ? { gf: place.building.factionId } : {};
  return { qy: quality, pa: region == null ? COUNTER_INDEX_MID : worldRegionPrice(region, m.day * DAY_MINUTES), ...(region == null ? {} : { rg: region }), ...hall };
}

/**
 * Why list `s` stands nowhere at `seat` by the game's files, or null where it may stand: a building's list under a
 * type the files contradict, a shelf where the files stand no shop, a place past the building's own shelves or
 * cupboards, and a search of a thing the dungeon does not hold there. A graveyard's search is of a stone. Where the
 * files say nothing, the page's index stands within its kind's most (stockBook.js STOCK_KINDS).
 * @param {string} seat @param {any} s @param {any} place the seat's place (actPlace.js)
 */
export function stockNowhere(seat, s, place) {
  const holds = stockPlaceOf(seat);
  // a building's type is the files' word only where they hold its block as the page stands it (stockPlaces.js)
  const type = holds && Number.isSafeInteger(holds.shelves) ? (place?.building?.type ?? null) : null;
  if ((s.k === 'shelf' || s.k === 'house' || s.k === 'guild' || s.k === 'treasure') && type != null) {
    if (s.bt !== type) return 'type';
    if (s.k === 'shelf' && !isShop(type)) return 'shop';
  }
  // a treasure pile stands in a tavern or a hall of the two guilds, at a marker the building's files hold
  if (s.k === 'treasure') {
    if (!seat.startsWith('interior:')) return 'seat';
    if (!treasureHall(type ?? s.bt, s.f)) return 'hall';
    if (Number.isSafeInteger(holds?.treasures) && s.i >= holds.treasures) return 'index';
  }
  // a camp's pile and a rite's chest stand on the road
  if ((s.k === 'camp' || s.k === 'rite') && !isCellRoom(seat)) return 'seat';
  if (s.k === 'search') {
    if (s.gy === 1) return s.sk === 'tombstone' ? null : 'kind';
    // the game searches nothing above ground but a graveyard's stones
    if (!seat.startsWith('dungeon:')) return 'seat';
  }
  if (s.k === 'shelf' && Number.isSafeInteger(holds?.shelves) && s.i >= holds.shelves) return 'index';
  if (s.k === 'house' && Number.isSafeInteger(holds?.cupboards) && s.i >= holds.cupboards) return 'index';
  if (s.k === 'search' && Array.isArray(holds?.finds) && holds.finds[s.i] !== s.sk) return 'index';
  return null;
}

/** The answer to a roll's body, as a judge's thread answers an act's. @param {any} m */
export function stockRolledBody(m) {
  const said = { k: STOCK_ROLL_KIND, id: '-' };
  if (typeof m?.key !== 'string' || typeof m.seat !== 'string' || !Number.isSafeInteger(m.day) || !stockSourceOk(m.s)) return { status: 400, body: SHAPE, ...said };
  try {
    return { status: 200, body: { ok: true, ...rollStock(m) }, ...said };
  } catch (e) {
    return { status: 500, body: FAILED, ...said, note: e?.name ?? 'Error' };
  }
}
