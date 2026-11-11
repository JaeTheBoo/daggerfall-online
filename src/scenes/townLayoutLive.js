// @ts-check
// A TOWN LAID OUT BY HAND, STOOD IN THE LIVE WORLD for the town layout editor (scenes/townLayoutEditor.js). The generator
// lays the layout by its own laws on the region's bare ground and mints its ids from the town's book. The region's bake
// takes the town in place of the one of its id (bakeCodec.js withTowns) and is installed again on the threads the
// ground is built on. The town's blocks are let go and its pixel built again behind its view. So the editor shows the
// game's own town on the game's own ground: the town the saved package would bake.
import { bakeHeader, decodeBake, withTowns } from '../world/gen2/bakeCodec.js';
import { regionSampler } from '../world/gen2/regionSampler.js';
import { gen2Shipped } from '../world/gen2/gen2Ground.js';
import { generateBakedTown } from '../world/gen2/settle/settlementGen.js';
import { settlementProblems } from '../world/gen2/settle/settlementValidate.js';
import { mintIds, settlementMapId } from '../world/gen2/settle/buildingRecord.js';
import { layoutSpec } from '../world/gen2/edit/layoutModel.js';
import { settle2BlockOf } from '../world/settle2/settle2Towns.js';
import { forgetPortBlocks } from '../formats/worldData/worldDataReplacement.js';
import TOWN_LEDGER from '../world/gen2/data/townBooks.json' with { type: 'json' };

/**
 * @param {{ install: (bakes: Uint8Array[]) => void, rebuild: (pixels: { px: number, py: number }[]) => void,
 *   shipped?: () => Uint8Array[], forget?: (match: (name: string) => boolean) => number, now?: () => number }} deps
 *   `install` the regions' bakes on every thread (terrainGenClient.js setWg2); `rebuild` pixels built again behind their
 *   view (scenes/swapBehind.js); `shipped` the bakes installed now (copies)
 */
export function createTownLayoutLive({ install, rebuild, shipped = gen2Shipped, forget = forgetPortBlocks, now = () => globalThis.performance?.now?.() ?? Date.now() }) {
  /** Each region as the world first installed it: its bytes, its print, its bare ground, its towns and the ones laid here. */
  const regions = new Map();
  /** Each town's book, minted again at each laying: an id once given stays its building's while it stands. */
  const books = /** @type {Map<string, any>} */ (new Map(Object.entries(TOWN_LEDGER.towns ?? {}).map(([id, row]) => [id, row.book])));

  /** A region installed in the world, or null. @param {string} id */
  function regionOf(id) {
    if (regions.has(id)) return regions.get(id);
    for (const bytes of shipped()) {
      const header = bakeHeader(bytes);
      if (header.id !== id) continue;
      const decoded = decodeBake(bytes);
      const region = { id, served: bytes, print: decoded.print, header, bare: regionSampler(decoded, { bare: true }), laid: new Map() };
      regions.set(id, region);
      return region;
    }
    return null;
  }
  /** The region's bake with its laid towns in, installed; the pixels of `towns` let go and built again. */
  function push(region, /** @type {any[]} */ moved) {
    const towns = (region.header.towns ?? []).map((town) => region.laid.get(town.id) ?? town);
    for (const [id, town] of region.laid) if (!towns.some((one) => one.id === id)) towns.push(town);
    const bytes = region.laid.size ? withTowns(region.served, towns) : region.served;
    install(shipped().map((one) => (bakeHeader(one).id === region.id ? bytes : one)));
    const ordinals = new Set(moved.map((town) => town.ordinal));
    forget((name) => ordinals.has(settle2BlockOf(name)?.ordinal ?? -1));
    rebuild(moved.map((town) => ({ px: Math.floor(town.centre.x), py: Math.floor(town.centre.y) })));
  }

  return {
    regionOf,
    /** The served town of an id in a region (the bake's own), or null. @param {string} region @param {string} id */
    served: (region, id) => regionOf(region)?.header.towns?.find((town) => town.id === id) ?? null,
    /**
     * A spec's town laid as its layout says and stood in the world. Answers the town, the validator's problems (a
     * building by its plot's key, `built:<key>`) and the ms the laws took; null where its region is not installed.
     * @param {any} spec with its `region` @param {any} layout
     */
    stand(spec, layout) {
      const region = regionOf(spec.region);
      if (!region) return null;
      const started = now(), made = generateBakedTown(region.bare, layoutSpec(spec, layout)), problems = settlementProblems(region.bare, made);
      const mapId = settlementMapId(spec.ordinal), minted = mintIds(made.id, mapId, made.buildings, books.get(spec.id));
      books.set(spec.id, minted.book);
      const { keep, ...town } = /** @type {any} */ ({ ...made, mapId, ordinal: spec.ordinal, buildings: minted.buildings });   // a district's kept roads are no bake's
      region.laid.set(spec.id, town);
      const took = now() - started;
      push(region, [town]);
      return { town, problems, ms: took };
    },
    /** A town put back as the bake serves it (or taken away, one the bake has none of). @param {string} region @param {string} id */
    restore(region, id) {
      const at = regionOf(region), was = at?.laid.get(id);
      if (!at || !was) return;
      at.laid.delete(id);
      push(at, [was]);
    },
    /** The print of a region's bake as served: a package's base. @param {string} region */
    basePrint: (region) => regionOf(region)?.print ?? null,
  };
}
