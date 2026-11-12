// HOUSES BOUGHT IN A RETIRED TOWN LAYOUT, SOLD BACK.
//
// Two town packs once laid out the Bay's towns again. They are gone, and a building key a save kept from one of their
// towns names another building, or none, in the town as it stands. So a house the save holds in one is sold back:
// the town's own house price, the catalogue's placed pieces paid back whole, and what stood in it given back. The
// price a save paid is kept nowhere, and the pack's building that set it is gone, so the town's middle price stands in.
import { stampVendors } from './layoutPins.js';
import { regionDeeds, dropDeed, housePrice } from './banking.js';
import { interiorSceneName } from './sceneCache.js';
import { takeHouseScene } from './houseScene.js';
import { BUILDING_TYPES, isResidence } from '../world/buildingNames.js';

/** Whether a record was made in a retired town pack's layout. A record of Daggerfall's own towns carries no stamp. */
export const packStamped = (stamp) => stampVendors(stamp).size > 0;

/** The middle price of the houses a town could sell (the bank's own price, its model's radius x 1280), or 0 for a
 *  town with none. `radiusOf(building)` reads a building's model radius, 0 for none. Pure. */
export function townHousePrice(buildings, radiusOf) {
  const prices = [];
  for (const b of buildings ?? []) {
    if (b?.buildingType !== BUILDING_TYPES.HouseForSale && !isResidence(b?.buildingType)) continue;
    const radius = Number(radiusOf(b)) || 0;
    if (radius > 0) prices.push(housePrice(radius));
  }
  if (!prices.length) return 0;
  prices.sort((a, b) => a - b);
  const mid = prices.length >> 1;
  return prices.length % 2 ? prices[mid] : Math.trunc((prices[mid - 1] + prices[mid]) / 2);
}

/**
 * Every deed in `houses` stamped with a retired pack's layout, sold back: its scene taken out of `scenes`, the deed
 * dropped from its region's slot. `priceOf(deed)` is its town's house price, or null (or a throw) for a town the game
 * cannot place, whose deed is left as it stands. Answers one sale for each: `{ regionIndex, mapId, buildingKey, town, price, refund,
 * own, goods }` - `refund` what its placed pieces cost, `own` the owner's own things, `goods` what its chests, storage
 * and floor held. Pure on the records handed in.
 */
export function sellPackDeeds(houses, { scenes, priceOf }) {
  const sales = [];
  if (!Array.isArray(houses)) return sales;
  for (let regionIndex = 0; regionIndex < houses.length; regionIndex++) {
    const kept = new Set(); // deeds whose town cannot be placed, left as they stand
    for (;;) {
      // read again after each sale: dropping a slot's first deed makes its next one the slot, a new record
      const deed = regionDeeds(houses, regionIndex).find(
        (held) => packStamped(held.layout) && held.mapId && !kept.has(`${held.mapId}:${held.buildingKey}`),
      );
      if (!deed) break;
      let price = null;
      try {
        price = priceOf(deed);
      } catch {
        price = null; // a town that cannot be read this load keeps its deed for the next
      }
      if (price == null) {
        kept.add(`${deed.mapId}:${deed.buildingKey}`);
        continue;
      }
      // the house's own visits were made in its pack's layout; one in Daggerfall's is a stranger's building at the key
      const taken = takeHouseScene(scenes, interiorSceneName(deed.mapId, deed.buildingKey), {
        owned: (entry) => packStamped(entry?.layout),
      });
      dropDeed(houses, regionIndex, deed);
      sales.push({
        regionIndex,
        mapId: deed.mapId,
        buildingKey: deed.buildingKey,
        town: typeof deed.location === 'string' ? deed.location : '',
        price: Math.max(0, Math.trunc(price)),
        refund: taken.refund,
        own: taken.own,
        goods: taken.goods,
      });
    }
  }
  return sales;
}

/** A Portal Book with the home doors of the sold houses taken out: their landings stand at the old towns' doors. */
export const bookWithoutSold = (book, sales) =>
  (Array.isArray(book) ? book : []).filter(
    (spot) => !(spot?.k === 'home' && sales.some((sale) => sale.mapId === spot.m && sale.buildingKey === spot.b)),
  );
