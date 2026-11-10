// @ts-check
// THE ONLINE GROUND IN NODE: a pixel's terrain job as the world host posts it online (scenes/pixelBuild.js), on the
// player's own ARENA2. The room's switches stand (systems/online/onlineLane.js): Basic Roads with its rivers and its
// smoothing, both town packs, the jungle. The boot's repairs stand (scenes/world.js): the coastal climates and the steep
// towns' ground. The kernel runs on this thread, as the game's own fallback does (world/terrain/terrainGenClient.js),
// holding the network, the landforms' tables and the sites past the Bay. The places host lays the roads past the Bay
// through its own roads host, and a town past the Bay is laid once its regions have landed.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { loadWorldAtlas } from '../atlasMeasure.mjs';
import { WoodsFile } from '../../src/formats/woodsFile.js';
import { getWorldClimateSettings, longitudeLatitudeToMapPixel } from '../../src/formats/mapsFile.js';
import { buildMapDict } from '../../src/systems/map/mapDirectory.js';
import { dilateCoastalClimate, smoothLocationNeighbourhood } from '../../src/world/terrain/terrainHelper.js';
import { TerrainGenClient } from '../../src/world/terrain/terrainGenClient.js';
import { setLocationTiles } from '../../src/world/terrain/terrainTiles.js';
import { shapeBefore } from '../../src/world/terrain/townBlendBefore.js';
import { townGateRoads, townWayBlocks } from '../../src/world/townGates.js';
import { placeMainDoors } from '../../src/world/placeDoors.js';
import { Arch3dFile } from '../../src/formats/arch3dFile.js';
import { setTownWallPaths, townWallPathsReader } from '../../src/world/townWalls.js';
import { loadModRoads, MOD_ROADS, WATER_BYTE } from '../../src/world/roadsProducer.js';
import { landformSites, landformClimates, landformSitesBeyond } from '../../src/world/landforms.js';
import { pastBaySites } from '../../src/world/pastBayRows.js';
import { arenaPixels } from '../../src/world/arenaPlaces.js';
import { arenaTemplates, arenaTemplateOf } from '../../src/world/arenaLocations.js';
import { isMainStoryDungeon } from '../../src/world/dungeon/dungeonTextures.js';
import { jungleField, jungleNine } from '../../src/world/jungle/jungleRegion.js';
import { tamrielBiomeAt } from '../../src/world/tamriel/tamrielBiomes.js';
import { inBay, tamrielFit } from '../../src/world/tamriel/tamrielFrame.js';
import { fitBayToPicture, tamrielTrace } from '../../src/world/tamriel/tamrielLand.js';
import { MAP_W, MAP_H } from '../../src/world/road/roadNetwork.js';
import { isWaterPixel } from '../../src/ui/overworldModel.js';
import { createTownMeets, meetsTown } from '../../src/scenes/townMeetsHost.js';
import { FOREST_HIDDEN_LOCATION_TYPES } from '../../src/scenes/shared.js';
import { growthJobAt, growthJobKnown, growthRoadsKnown } from '../../src/world/settlement/townGrowthJob.js';
import { ONLINE_ROOM_MOD_KEYS } from '../../src/systems/online/onlineLane.js';

/**
 * Every field the world host posts in a pixel's job, and what this ground does with it: `'composed'` as the host
 * makes it, else why it is not a grown town's or a published settlement's to read (test/tooling/onlineground.test.js
 * holds this list to scenes/pixelBuild.js's own, so a new field is answered here before it can drift).
 */
export const ONLINE_JOB_FIELDS = Object.freeze({
  px: 'composed',
  py: 'composed',
  stride: 'composed',
  tilemap: 'composed',
  locationRect: 'composed',
  hasLocation: 'composed',
  climateType: 'composed',
  natureArchive: 'composed',
  jungle: 'composed',
  landform: 'composed',
  about: 'composed',
  growth: 'composed',
  flattenAt: 'a capital or a World 2.0 town, and neither grows; a settlement has no location',
  bed: "the water's bed, carved into the grid after the plan",
  wod: "World of Daggerfall's lists hold type-2 sites alone, which a location's pixel skips, and none past the Bay",
  forests: 'the woods, laid after the plan',
  lands: "the lands' flats, laid after the plan",
  ecotone: "the border's nature, laid after the plan",
});

/** Basic Roads' arrays from the tree's own vendored copy, as the page fetches them, with the room's switches. */
async function basicRoads() {
  const read = async (/** @type {string} */ url) => {
    const bytes = readFileSync(fileURLToPath(url));
    return {
      ok: true,
      arrayBuffer: async () => bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength),
    };
  };
  const net = await loadModRoads(/** @type {any} */ (read), MOD_ROADS);
  const room = ONLINE_ROOM_MOD_KEYS['roads-hazelnut'];
  return net && { ...net, water: !!room.RiversAndStreams, smooth: room.SmoothRoads !== false };
}

/**
 * The online ground over an ARENA2 folder. Answers the world (tools/atlasMeasure.mjs, the packs on), the terrain client,
 * `locationAt(px, py)` a Bay pixel's town, and `ground(loc, px, py)` a pixel's build (a town's, or none's), each after
 * its roads have landed. Throws where the vendored roads are missing: no other network is the room's.
 * @param {string} arena2 @param {{ waitMs?: number }} [o]
 */
export async function loadOnlineGround(arena2, { waitMs = 600000 } = {}) {
  const roads = await basicRoads();
  if (!roads) throw new Error("onlineGround: Basic Roads' arrays did not load (vendor/roads-hazelnut)");
  /** @type {any} */ let terrainGen = null;
  /** @type {any} */ let woodsReader = null;
  const hook = {
    woodsBytes: /** @type {?Uint8Array} */ (null),
    /** the boot's repairs, as scenes/world.js makes them before anything streams */
    woodsFile(/** @type {(n: string) => Uint8Array} */ bytes, /** @type {any} */ maps) {
      const raw = bytes('WOODS.WLD'),
        file = new WoodsFile();
      if (!file.load(raw)) throw new Error('onlineGround: WOODS.WLD failed to load');
      dilateCoastalClimate(maps, 2);
      smoothLocationNeighbourhood(buildMapDict(maps), file);
      file.syncHeightMapBytes();
      hook.woodsBytes = raw;
      return file;
    },
    terrainGen(/** @type {any} */ woods) {
      woodsReader = woods;
      terrainGen = new TerrainGenClient({ woods });
      terrainGen.setRoadsData(roads);
      return terrainGen;
    },
    /** a crossing's land, as scenes/tamrielSweepsHost.js arenaJoinLand reads it */
    joinLand:
      (/** @type {any} */ woods, /** @type {any} */ maps) => (/** @type {number} */ x, /** @type {number} */ y) =>
        inBay(x, y)
          ? !isWaterPixel(maps.getClimateIndex(x, y), woods.getHeightMapValue(x, y))
          : woods.getHeightMapValue(x, y) > WATER_BYTE,
  };
  const log = console.log;
  console.log = () => {};
  /** @type {any} */ let world;
  try {
    world = await loadWorldAtlas(arena2, { packs: true, ground: hook });
  } finally {
    console.log = log;
  }
  const { maps, blocks } = world;
  // the models' doors as the world host's data pipeline reads them (scenes/dataPipeline.js classicMeshOf)
  const arch = new Arch3dFile();
  arch.load(new Uint8Array(readFileSync(join(arena2, 'ARCH3D.BSA'))));
  const meshOf = (/** @type {number} */ id) => {
    const index = arch.getRecordIndex(id);
    return index === -1 ? null : arch.getMesh(index);
  };
  // the Bay fitted to the player's picture as the world host fits it (world.js keptBayFit), held to the atlas's own fit
  const fit = fitBayToPicture({
      bayLand: (x, y) => !isWaterPixel(maps.getClimateIndex(x, y), woodsReader.getHeightMapValue(x, y)),
      trace: tamrielTrace(),
    }),
    held = tamrielFit();
  if (!fit || !held || fit.ox * fit.ppu !== held.ox || fit.oy * fit.ppu !== held.oy || fit.ppu !== held.ppu) {
    throw new Error(
      `onlineGround: this picture fits the Bay at ${fit ? `${fit.ox * fit.ppu}, ${fit.oy * fit.ppu}, ${fit.ppu}` : 'nothing'}, not the atlas's ${held?.ox}, ${held?.oy}, ${held?.ppu}`,
    );
  }
  // the landforms' tables: the game's own rows as MAPS.BSA holds them (world.js classicRow), every pixel's climate, and
  // the sites past the Bay (scenes/landformSitesHost.js)
  const rows = [];
  for (let r = 0; r < maps.regionCount; r++) {
    if (!maps.getRegion(r)) continue;
    for (let l = 0; l < maps.baseLocationCount(r); l++) {
      const loc = maps.getLocation(r, l);
      if (!loc?.exterior?.exteriorData) continue;
      const row = maps.locationReplaced(r, l) ? maps.readClassicLocation(r, l) : loc;
      if (row) rows.push(row);
    }
  }
  terrainGen.setLandformTables({
    sites: landformSites(
      rows.map((loc) => {
        const p = longitudeLatitudeToMapPixel(loc.mapTableData.longitude, loc.mapTableData.latitude);
        return { px: p.x, py: p.y, loc };
      }),
    ),
    climates: landformClimates((x, y) => maps.getClimateIndex(x, y)),
  });
  const arena = arenaTemplates(rows, isMainStoryDungeon);
  terrainGen.setLandformBeyond(
    landformSitesBeyond(
      pastBaySites({ pixels: arenaPixels(), templateOf: (p) => arenaTemplateOf(arena, p), capitals: true }),
    ),
  );
  const roadsHost = world.tamriel?._tamrielRoads ?? null;
  setTownWallPaths(
    townWallPathsReader({
      bay: () => terrainGen.roads(),
      landedIn: roadsHost ? (x0, y0, x1, y1) => roadsHost.landedIn(x0, y0, x1, y1) : null,
    }),
  );
  // a Bay pixel's town, the game's own rows first (the town meets and the build read the place a pixel stands for)
  const byPixel = new Map();
  for (let r = 0; r < maps.regionCount; r++) {
    if (!maps.getRegion(r)) continue;
    for (let l = 0; l < maps.getRegion(r).locationCount; l++) {
      const loc = maps.getLocation(r, l),
        t = loc?.mapTableData;
      if (!t) continue;
      const p = longitudeLatitudeToMapPixel(t.longitude, t.latitude),
        k = `${p.x},${p.y}`;
      if (!byPixel.has(k)) byPixel.set(k, loc);
    }
  }
  const locationAt = (/** @type {number} */ px, /** @type {number} */ py) =>
    inBay(px, py) ? (byPixel.get(`${px},${py}`) ?? null) : null;
  const meets = createTownMeets({ groundLocationAt: locationAt, maps, blocks });
  // the jungle's field as scenes/jungleHost.js makes it, its zones past the Bay the biomes'
  const jungle = jungleField({
    width: MAP_W,
    height: MAP_H,
    insideAt: undefined,
    beyond: (x, y) => !!tamrielBiomeAt(x, y)?.jungle,
  });
  /** The roads past the Bay laid about (px, py), driven as the host drives them each frame. Answers whether they landed. */
  async function roadsAbout(/** @type {number} */ px, /** @type {number} */ py) {
    const t0 = Date.now();
    while (!growthRoadsKnown(px, py)) {
      if (!roadsHost || Date.now() - t0 > waitMs) return false;
      roadsHost.frame({ x: px, y: py });
      await new Promise((go) => setTimeout(go, 20));
    }
    return true;
  }
  /**
   * A pixel's build as the host posts it: `loc` its town (null for a settlement's pixel). Throws where its roads did not
   * land in time: a town laid before them is another town.
   * @param {any} loc @param {number} px @param {number} py
   */
  async function ground(loc, px, py) {
    if (loc && growthJobAt(loc, px, py) && !(await roadsAbout(px, py)))
      throw new Error(`onlineGround: the roads about ${px},${py} did not land`);
    const tilemap = new Uint8Array(128 * 128);
    const rect = loc ? setLocationTiles(loc, maps, blocks, tilemap) : null;
    if (rect) rect.gateRoads = townGateRoads(loc, maps, blocks);
    if (rect && !rect.own) rect.wayBlocks = townWayBlocks(loc, maps, blocks); // as the pixel's build hands the kernel
    if (rect && !rect.own) rect.doors = placeMainDoors(loc, maps, blocks, meshOf);
    if (rect?.shape) rect.shapeWas = shapeBefore(rect.shape, (loc.mapTableData?.mapId ?? 0) >>> 0);
    const climate = getWorldClimateSettings(maps.getClimateIndex(px, py));
    const hidden = FOREST_HIDDEN_LOCATION_TYPES.has(loc?.mapTableData?.locationType);
    const nine = jungleNine(jungle, px, py);
    return terrainGen.generate({
      px,
      py,
      stride: 1,
      tilemap,
      locationRect: rect,
      hasLocation: !!loc,
      climateType: climate.climateType,
      natureArchive: climate.natureArchive,
      jungle: nine ? { nine, hidden, canopy: null } : null,
      landform: true,
      about: meets.about(px, py, meetsTown(loc) ? (rect?.shape ?? null) : null) ?? null,
      growth: loc ? growthJobKnown(loc, px, py) : null,
    });
  }
  return { world, maps, blocks, woods: woodsReader, terrainGen, roadsHost, locationAt, ground, meshOf, jungle };
}
