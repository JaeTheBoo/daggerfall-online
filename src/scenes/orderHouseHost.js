// @ts-check
// A Knightly Order's house, held by the account service (scenes/worldModes.js wires it into the Seneschal's grant).
// ReceiveHouse writes Daggerfall's deed into the save; online the service holds the building from anyone else's claim.
// With no home the page's flag is given at once and the host holds the deed once the checkpoint carrying it landed
// (scenes/world.js holdGrantedDeed). Through a character's home the record is the server's, so the hold writes the deed
// into the lent record and the order's flag waits for it: a refused grant leaves the flag clear.
import { regionDeeds, dropDeed } from '../systems/banking.js';
import { claimHouse, HOUSE_FLAG_MASK } from '../systems/knightlyGifts.js';
import { interiorSceneName, removePermanentScene } from '../systems/sceneCache.js';
import { undiscoverBuilding } from '../systems/discovery.js';
import { accountRefusalText } from '../net/accountClient.js';
import { realmDeedAt } from '../systems/online/onlineHomes.js';
import { actThroughHome } from '../systems/realmActs.js';
import { t } from '../systems/textManager.js';

/**
 * The bank's offer for `deed` of region `region`, when it is a deed the realm holds and a home keeps the record: none,
 * with the words the bank says instead (bankWindow.js passes an offer with `crossed` words by). The deed was a gift, so
 * it never sells for gold. Null for any other deed. @param {any} houses @param {number} region @param {any} deed
 */
export function heldDeedOffer(houses, region, deed) {
  if (!actThroughHome() || !deed || !realmDeedAt(houses, region, deed.mapId, deed.buildingKey)) return null;
  return { price: 0, crossed: [t('bank.deed.held', 'The realm holds this deed. It sells for nothing.')] };
}

/**
 * The grant's hold. A refusal because the building is another player's now, or its town keeps another layout, gives the
 * gift back to the order: the deed, its name, its scene and the order's flag, so the Seneschal gives another. The deed's
 * note stays, as Daggerfall's SellHouse leaves it. With no home any other refusal keeps the deed, held at the next boot;
 * through a home every refusal gives it back, since the record holds no deed. A lost answer ends the session.
 * @param {{ host: any, player: () => any, sceneCache: () => any, locationId: () => any, say: (text: string) => void }} deps
 */
export function createOrderHouseHold({ host, player, sceneCache, locationId, say }) {
  /** @param {number} region @param {any} membership @param {{ mapId: number, buildingKey: number }} slot @param {string} [location] */
  return function holdGrantedHouse(region, membership, slot, location = '') {
    const mapId = Number(slot.mapId) >>> 0, key = slot.buildingKey;
    const lent = !!host.deedLent?.();
    if (!lent) claimHouse(membership);
    return Promise.resolve(host.holdRealmDeed({ region, mapId, buildingKey: key, location })).then((r) => {
      if (r?.ok && lent) {
        claimHouse(membership);   // the record holds the deed: the order's gift is given
        host.saveSoon?.();
      }
      if (r?.ok || r?.unknown || (!lent && r?.error !== 'home-taken' && r?.error !== 'home-layout')) return;
      // the deed given, among the region's three; none when it moved on meanwhile
      const now = regionDeeds(player().houses, region).find((d) => d.buildingKey === key && (Number(d.mapId) >>> 0) === mapId);
      if (!now) return;
      dropDeed(player().houses, region, now);
      membership.flags = (membership.flags ?? 0) & ~HOUSE_FLAG_MASK;
      removePermanentScene(sceneCache(), interiorSceneName(now.mapId, key));
      const locId = locationId();
      if (locId) undiscoverBuilding(locId, key);
      say(accountRefusalText(r.error));
      if (r.error === 'home-layout') host.hearHomeLayouts?.();
      host.saveSoon?.();
    }).catch((e) => console.error(e));
  };
}
