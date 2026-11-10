// A SAVE'S HOUSES IN A RETIRED TOWN LAYOUT, SOLD BACK AT LOAD.
//
// The host hands in the map, the blocks and the model reader; this reads a town as it stands now, prices its houses
// (systems/packHomes.js) and pays each sale into the bank of the house's region. A realm character's deeds are the
// free houses a realm gave, and the account service posts back what its homes cost: such a deed goes for nothing, and
// what stood in it comes back. The record's gold moves only by the service's witnessed acts, so none is paid here. Run at every load, before the layout pins are read: a deed a Legacy brings in later is sold
// back the load it arrives.
import { sellPackDeeds, townHousePrice, bookWithoutSold } from '../systems/packHomes.js';
import { layoutLocationKeyOfMapId } from '../systems/layoutPins.js';
import { locationBuildings } from '../systems/talk/talkTopics.js';
import { createSceneCache } from '../systems/sceneCache.js';
import { createBankAccounts, BANK_REGION_COUNT, goldRegion } from '../systems/banking.js';
import { addGold } from '../systems/court.js';
import { t } from '../systems/textManager.js';

/** The notebook's line for one house sold back. */
export const packSoldNote = (sale) =>
  t(
    'home.packSold.note',
    'The bank bought back your house in {town}, whose town layout is gone. It paid {gold} gold into your account. What stood in the house is in your pack.',
    { town: sale.town || t('home.packSold.town', 'a town'), gold: sale.price + sale.refund },
  );
/** Online, the notebook's line for a free house given up. */
export const packGoneNote = (sale) =>
  t(
    'home.packGone.note',
    'Your house in {town} stood in a town layout the game no longer has, and it is gone. What stood in it is in your pack.',
    { town: sale.town || t('home.packSold.town', 'a town') },
  );
/** Online, said once at the load that gave up any house. */
export const packGoneLine = () =>
  t(
    'home.packGone.line',
    'A house you held stood in a town layout the game no longer has, and it is gone. What stood in it is in your pack.',
  );
/** Said once at the load that sold any house back. */
export const packSoldLine = () =>
  t(
    'home.packSold.line',
    'A house you held stood in a town layout the game no longer has. The bank bought it back. Your notebook says more.',
  );

/** @param {{ player: () => any, maps: any, blocks: any, arch: any, giveOwn: (items: any[]) => void,
 *    note: (line: string) => void, say: (line: string) => void, online?: boolean }} host */
export function packHomesHost({ player, maps, blocks, arch, giveOwn, note, say, online = false }) {
  /** The town's talk and the notebook are made after the boot's first load: a line written before them is tried
   *  again shortly. */
  function whenReady(write, line, tries = 40) {
    try {
      write(line);
    } catch {
      if (tries > 0) setTimeout(() => whenReady(write, line, tries - 1), 500);
    }
  }
  /** A town's buildings as it stands now, by its map id - or null for a town the game cannot place. */
  function townBuildings(mapId) {
    const key = layoutLocationKeyOfMapId(mapId);
    if (key == null) return null;
    const loc = maps.getLocation(key % 100, Math.floor(key / 100));
    const exterior = loc?.exterior?.exteriorData;
    if (!exterior) return null;
    const list = [];
    for (let y = 0; y < exterior.height; y++)
      for (let x = 0; x < exterior.width; x++) {
        const dfBlock = blocks.getBlockByName(maps.getRmbBlockName(loc, x, y));
        if (dfBlock) list.push({ dfBlock, x, y });
      }
    return locationBuildings(loc.exterior.buildings ?? [], list, { locationIndex: loc.locationIndex ?? 0 });
  }
  function radiusOf(building) {
    const id = building?.modelIdNum;
    if (id == null) return 0;
    try {
      const rec = arch.getRecordIndex(id);
      return rec == null || rec < 0 ? 0 : (arch.getMesh(rec)?.radius ?? 0);
    } catch {
      return 0;
    }
  }
  function pay(entity, regionIndex, gold) {
    if (!(gold > 0)) return;
    entity.bankAccounts ??= createBankAccounts(BANK_REGION_COUNT);
    const account = entity.bankAccounts[goldRegion(entity.bankAccounts, regionIndex)] ?? null;
    if (account) account.accountGold = (Number.isFinite(account.accountGold) ? account.accountGold : 0) + gold;
    else addGold(entity, gold);
  }
  /** Sell back every house the save holds in a retired layout. Answers the sales. */
  function sellBack() {
    const entity = player();
    if (!entity?.houses) return [];
    try {
      const sales = sellPackDeeds(entity.houses, {
        scenes: (entity.sceneCache ??= createSceneCache()),
        priceOf: (deed) => {
          const buildings = townBuildings(deed.mapId);
          if (!buildings) return null; // a town the game cannot place: its deed's building never moved
          return online ? 0 : townHousePrice(buildings, radiusOf);
        },
      });
      if (!sales.length) return sales;
      for (const sale of sales) {
        // each sale its own step: the deed is gone already, so a failure here loses only its own words
        try {
          giveOwn([...sale.own, ...sale.goods]);
          if (!online) pay(entity, sale.regionIndex, sale.price + sale.refund);
        } catch (e) {
          console.warn(`[homes] house ${sale.mapId}:${sale.buildingKey}: what it held could not be given back:`, e?.message ?? e);
        }
        whenReady(note, online ? packGoneNote(sale) : packSoldNote(sale));
        console.log(`[homes] house ${sale.mapId}:${sale.buildingKey} in a retired layout sold back for ${online ? 0 : sale.price + sale.refund}`);
      }
      if (Array.isArray(entity.portalBook)) entity.portalBook = bookWithoutSold(entity.portalBook, sales);
      whenReady(say, online ? packGoneLine() : packSoldLine());
      return sales;
    } catch (e) {
      console.warn('[homes] the houses in a retired layout could not be sold back:', e?.message ?? e);
      return [];
    }
  }
  return { sellBack, townBuildings };
}
