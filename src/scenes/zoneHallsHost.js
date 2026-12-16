// @ts-check
// CYRODIIL'S ELITE HALLS IN THE STREAMING WORLD: where a hall may stand (the ground test the halls and the giants share),
// the day's halls over the tiers' mask, and a hall stood in the index. The halls must be the same on every client, so a
// hall asks the CONTINENT'S OWN ground whatever the player's land switch (groundWoods, the province's climate). A place's
// pixel and its neighbours are never a hall's: the world's registry answers them (world/worldWide/worldPlaces.js at), and
// the countryside's and the lairs' rolls past the Bay (standsToo).
import { wildHallPicks, wildHallAt, wildHallTemplateOk } from '../systems/wild/wildDungeons.js';
import { plateauDry, spawnTemplates, pickTemplate, synthesizeDungeonLocation } from '../world/spawnedDungeons.js';
import { wildInside } from '../systems/wild/wildMask.js';
import { groundWoods, tamrielClimateAt } from '../world/tamriel/tamrielGround.js';
import { inBay } from '../world/tamriel/tamrielFrame.js';
import { theatreAt, worldPixelKey } from '../world/worldWide/worldGrid.js';
import { CLIMATES, REGION_NAMES, regionOfTheatre } from '../formats/mapsTables.js';
import { getWorldClimateSettings } from '../formats/mapsFile.js';
import { WDUN_SALT, spawnedHallMapId } from '../net/wire.js';

/**
 * The tiers' halls, built once a session.
 * @param {{ maps: any, woods: any, places: { at: (x: number, y: number) => any, generation?: () => number }, locationIndex: Map<string, any>,
 *   isMainStory: (mapId?: number) => boolean, dayNow: () => number, indexMoved: () => void }} deps
 */
export function createZoneHalls({ maps, woods, places, locationIndex, isMainStory, dayNow, indexMoved }) {
  const land = woods?.isTamrielGround ? woods : groundWoods(woods);   // the continent's ground, whatever the land switch
  // dry ground under the plateau, kept a pixel a session - plateauDry gives the spawns' own answer, read only until it is
  // certain either way, since the day's picks read about a thousand pixels
  const dry = new Map();
  const ground = (/** @type {number} */ x, /** @type {number} */ y) => {
    const key = worldPixelKey(x, y);
    let isDry = dry.get(key);
    if (isDry === undefined) dry.set(key, isDry = plateauDry(land, x, y));
    return isDry;
  };
  const climateAt = (x, y) => (inBay(x, y) ? maps.getClimateIndex(x, y) : tamrielClimateAt(x, y));
  const regionAt = (x, y) => (inBay(x, y) ? maps.getRegionIndexAt(x, y) : regionOfTheatre(theatreAt(x, y)));
  /** The places a pixel stands that no list holds - the countryside's and the lairs' rolls past the Bay
   *  (scenes/tamrielPlacesHost.js hands them, standsToo), and how many times they were handed (a pick kept by it). */
  let rolled = /** @type {((x: number, y: number) => boolean)|null} */ (null), rolledGeneration = 0;
  /** May a hall stand on world map pixel (x, y): never on a place nor beside one, never the sea, never wet ground. */
  const free = (x, y) => {
    for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) if (places.at(x + dx, y + dy) || rolled?.(x + dx, y + dy)) return false;
    return climateAt(x, y) !== CLIMATES.Ocean && ground(x, y);
  };
  let cache = /** @type {{ day: number, mask: any, generation: number, rolledGeneration: number, active: any[] }|null} */ (null);
  /** The day's halls `[{ x, y, ring, key }]` over the tiers' `mask` (null where there are no tiers) - picked again when
   *  the places move under them (the registry's generation), so no hall picked before stands on a town that came after. */
  const activeOf = (mask) => {
    if (!mask) return null;
    const day = dayNow(), generation = places.generation?.() ?? 0;
    if (cache?.day === day && cache.mask === mask && cache.generation === generation && cache.rolledGeneration === rolledGeneration) return cache.active;
    cache = { day, mask, generation, rolledGeneration, active: wildHallPicks(mask, free, day) };
    return cache.active;
  };
  let templates = /** @type {any[]|null} */ (null);
  /** The pixels a hall stands on in the index - taken off by the host when the day moves on. */
  const stood = new Set();
  /** The hall on this pixel today over the tiers' `mask`, stood in the index (a clone of a real dungeon - never a
   *  graveyard's - on the halls' own lane of map ids, net/wire.js spawnedHallMapId, always elite, its tier on it), or null. */
  const standOf = (mask, px, py) => {
    const hall = wildHallAt(activeOf(mask), px, py);
    if (!hall) return null;
    const key = `${px},${py}`, day = dayNow();
    const had = locationIndex.get(key);
    if (had?.wildHallDay === day) return had;
    if (had && !had.wildHall) return null;   // never over a place it did not make
    templates ??= spawnTemplates(locationIndex.values(), isMainStory).filter(wildHallTemplateOk);
    const template = pickTemplate(templates, WDUN_SALT, px, py);
    if (!template) return null;
    const regionIndex = regionAt(px, py);
    const loc = synthesizeDungeonLocation(template, { salt: WDUN_SALT, px, py, elite: true, mapId: spawnedHallMapId(px, py), where: {
      regionIndex, regionName: REGION_NAMES[regionIndex], politic: inBay(px, py) ? maps.getPoliticIndex(px, py) : 128 + regionIndex, climate: getWorldClimateSettings(climateAt(px, py)),
    } });
    loc.wildHall = { ring: hall.ring, key };
    loc.wildHallDay = day;
    loc.name = `Elite ${template.name} (${px},${py})`;
    locationIndex.set(key, loc);
    stood.add(key);
    indexMoved();
    return loc;
  };
  /** The height map's byte on world map pixel (x, y), the continent's - the giants' low ground
   *  (systems/wild/wildGiants.js), the same on every client as the halls' ground is (one function, kept: their cache's key). */
  const heightAt = (x, y) => land.getHeightMapValue(x, y);
  /** The hall the build stands on a pixel - today's over the tiers' `mask` where the pixel lies in it, else none. The
   *  world host's _locationToBuild asks it before the places past the Bay. @param {any} mask */
  const standIn = (mask, px, py) => (mask && wildInside(mask, px, py) ? standOf(mask, px, py) : null);
  /** The rolls a hall keeps off besides the registry's places. @param {(x: number, y: number) => boolean} fn */
  const standsToo = (fn) => { rolled = fn; rolledGeneration += 1; };
  return { free, activeOf, standOf, standIn, standsToo, heightAt, keys: stood };
}
