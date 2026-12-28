// @ts-check
// The held map's ink warmed once a world stands: its painting cut and the Bay's lines made on the map worker, and its
// places' names read, while the player is still arriving - so the first press of the map key finds them. The continent's
// own lines are asked for as its trace lands (ui/tamrielInk.js).
import { MAP_WIDTH, MAP_HEIGHT } from '../formats/woodsFile.js';
import { heldMapChosen } from '../ui/map/mapSkin.js';
import { heldPaintingUrl } from '../ui/heldMap.js';
import { warmHeldParts } from '../ui/map/heldHands.js';
import { keptPlaceName } from '../ui/map/keptPlaceNames.js';
import { baySourceOf } from '../ui/ink/bayGrids.js';
import { warmBayChains } from '../ui/ink/bayChainsKeep.js';
import { idleTurn } from '../render/idleTurn.js';

/** How long between two looks for the world's roads, ms, and how many looks: they are a file of their own, and online it
 *  is asked for again for a while where it fails. */
const ROADS_LOOK_MS = 500;
const ROADS_LOOKS = 240;

/** The places' names read a region an idle moment: the first open names every mark. @param {any} maps */
async function warmPlaceNames(maps) {
  // BAY-OWN: MAPS.BSA's own regions, the ones whose names are read off its records
  for (let region = 0; region < maps.regionCount; region++) {
    await idleTurn();
    keptPlaceName(maps, region, 0);
  }
}

/**
 * Warm the map of a world. The Bay's lines hold its roads, so they wait for the network. Nothing for a player whose map
 * is the classic one, and nothing the first open would not make itself.
 * @param {{ woods: any, maps: any, roads: () => any }} world `roads` the network once it stands, else null
 */
export async function warmWorldMap({ woods, maps, roads }) {
  if (!heldMapChosen()) return;
  warmHeldParts(heldPaintingUrl());
  warmPlaceNames(maps);
  for (let looks = 0; !roads() && looks < ROADS_LOOKS; looks++)
    await new Promise((resolve) => setTimeout(resolve, ROADS_LOOK_MS));
  // BAY-OWN: the Bay's own data, on its own frame
  await warmBayChains(
    baySourceOf({
      width: MAP_WIDTH,
      height: MAP_HEIGHT,
      heightBytes: woods.heightMapBuffer,
      climateAt: (x, y) => maps.getClimateIndex(x, y),
      maps,
      roads: roads() ?? null,
    }),
  );
}
