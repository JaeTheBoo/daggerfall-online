# World 2.0

World 2.0 makes the world from connected environmental rules - geology, water, climate, soil and living cover - builds
towns from that ground without RMB blocks, and gives a World Editor that changes both and publishes the change safely.
Regions are baked offline and shipped; a client reads a bake and never generates at run time. Nothing is published: the
prototypes stand behind `?wg2=<id>`. The laws every slice reads are in `03-World/World-2-Canon.md`.

## How it works

### The foundation (`src/world/gen2/`)

The exact kit (`exact.js`), raster fields (`field.js`), the grid's operations (`gridOps.js`), the stages and their
invalidation (`stageGraph.js`), the versioned manifest (`manifest.js`, `worldManifest.json`), the canon (`canon.js`)
and the tables (`tables.js` over `data/*.json`: rocks, soils, biomes, plants and a profile for each of the ten
theatres). `tools/wg2Measure.mjs` takes the terrain pipeline's baselines.

### The terrain generator

Geology from a world-wide terrane lattice with the canon's spines raised as warped, branched ridges; climate with lapse,
latitude, orographic rain and rain shadow; stream-power erosion with sediment laid in fans and lakes; a priority-flood
drainage where a lake is a node of the network and a filled flat falls to its spill with a grain; rivers with monotone
surfaces, falls, rapids, flood plains, wetlands, springs and the water table; soils, biomes, dunes across the wind,
oases and resources. The continent's drainage (`continent.js`) brings inflow past a region's edge and scopes an edit's
stale hydrology to its own river. A province bakes as tiles on one lattice, crossfaded (`tiling.js`), and publishes
lean: height, biome and lakes.

### The seam

`tools/wg2Bake.mjs` runs the stages; the bake ships gzipped under `public/worldgen2/`. A region answers the ground's own
reads - `tamrielGround.js`'s byte and climate, `landforms.js`'s shaper, `terrainGen.js`'s water paint - before their
laws, installed on every thread through the `tamriel` message (`scenes/gen2Host.js`). Rivers are vectors: the bake keeps
each river's cells and the client carves the channel from the course.

### Settlements (`src/world/gen2/settle/`, `src/world/settle2/`)

The building record; the generator's stages; terrain adaptation (plinths, terraces with pads and retaining walls,
stilts and platforms); a validator. The RMB adapter and site selection by type are built and pinned, but wired into
nothing yet (Open). Towns are made offline on the bake's own
ground and ship in their region's bake, refused whole on any problem. In the streamed world they stand with doors,
interiors, walls, gates, yards, paths, terraces, stairs, wells, stalls, docks, bridges and stilt platforms, their ways
worn into the ground, crops on their fields and their culture's props about them. A door is judged on the ground the stream draws (`padLaw.js` `drawnAt`). A town's plan is a ring, a spine or a
waterfront. Five prototype towns: Tava Wells, Hollowstone, Sentry Hold, Reedford and Hist Shallows.

### The World Editor

`worldeditor.html` over `src/tools/worldEditor.js` and the model in `src/world/gen2/edit/`: brushes, biome paint, roads
and rivers by hand, settlements placed and generated, a district made again, buildings removed, named layers, undo and
redo, the checks, draft to published with rollback, packages, and the pixel in 3D through the game's renderer. A bake
takes a document as its authored overrides (`tools/wg2Bake.mjs --doc`).

### The town layout editor

`play/?wg2=<region>&layout=<town id>`: a town laid out by hand in the game itself, the way a strategy game lays out a base,
over the game's own town on its own ground (`src/scenes/townLayoutEditor.js`, `townLayoutLive.js`, `townLayoutMount.js`,
`src/ui/townLayout/townLayoutPanel.js`). The World Editor links to it for the region in hand. World-2-Canon.md, "A town
laid out by hand", has its laws.

### The hosts

`scenes/world.js` wires `gen2Bakes()` through `terrainGen.setTamriel`; the towns come through modules it already builds
(`tamrielPlacesHost.js` constructs `settle2Host.js`, `spawnStandHost.js` asks it first past the Bay, `pixelBuild.js`
stands its ground). `scenes/exterior.js` streams no ground past the Bay. `scenes/worldModes.js` takes a town's door as a
static door and its interior as the subrecord's. `scenes/dungeonContext.js` has nothing to do: a mine is a building.

## Rules

- Do it correctly, with no band aids (the owner).
- A layer under the world's own readers, not a second pipeline: the kernel, its workers, the rings and the collision
  stay. A region is bounded by what those reads carry; the classic skin sees its bytes, not its grain.
- Exact arithmetic for every gameplay field: no sine, exponent, `**`, `Math.hypot`, random or clock. A sweep holds
  `src/world/gen2/` and `src/world/settle2/`, `Math` read only by its exact members' names.
- The canon is the repository's own: the authored geography, the owner's relief and the tables, never the player's
  traced picture. So a published region stays inland.
- The published set's print is recorded under the online `GROUND_LAW`. Publishing is the owner's call; the Bay's
  ground, its seam band and the coast are refused to a region without the owner's word.
- Resources say where and how rich, never what they pay: the economy stays the server's.
- A building is a record; an RMB block is one source of it. Legacy ids keep the key and the layout stamp; new ids take a
  settlement's sequence in the upper half of map id lane 0x342 (from 0x40000), never reused; the lower half is the
  published settlements'.

## Daggerfall Unity

DFU reads WOODS.WLD and CLIMATE.PAK and lays every town from RMB blocks. The generator, the bakes, the seam,
settlements without RMB and the editor are ours. DFU dresses a town with its blocks' own models and flats, the same
sets in every province; a World 2.0 town's props are ours, chosen by its culture from the lore (Canon, "A town's
dressing").

## Code and tests

- `test/world/gen2/wg2_foundation.test.js` - the sweep, the noise, the tables, the manifest and its ground law, the
  stages
- `test/world/gen2/wg2_terrain.test.js` - determinism, water's laws, the readers' bytes, seams, in Hammerfell and Skyrim
- `test/world/gen2/wg2_bakes.test.js` - the shipped bakes reproduce; plants meet their needs
- `test/world/gen2/wg2_seam.test.js` - the seam with none and one region, the fit's refusal, the paint
- `test/world/gen2/wg2_settlements.test.js` - the towns sound, culture's geometry, sites, regeneration, legacy ids, sills
- `test/world/gen2/wg2_editor.test.js` - layers, undo, stale stages, publishing's gates, property, packages, roads and
  rivers, the override bake
- `test/world/gen2/wg2_continent.test.js`, `wg2_tiles.test.js` - the continent's drainage, province tiles, the lean cut
- `test/world/settle2/wg2towns.test.js`, `wg2towns_freeware.test.js`, `wg2towns_features.test.js` - the towns standing
- `test/world/settle2/wg2crops.test.js` - a town's fields sown, the plant of the climate and the season, none on water or
  a road (mutants `tools/mutants/wg2crops.json`)
- `test/world/settle2/wg2dressing.test.js` - each culture's props: its own kinds, their models, every kind standing,
  none on a way, a door, a stair or a feature, on the drawn ground, the same every time, in the blocks (mutants
  `tools/mutants/wg2dressing.json`)
- `test/world/gen2/wg2_townplans.test.js` - a town's plan, its wall and gates, its stairs, its yards and paths, and its
  ways worn into the ground
- `test/world/gen2/wg2_identity.test.js` - a town's ordinal and map id, the document's towns, the ledger's books, the
  bake's refusals, the blend band, colliding regions, publishing's parent and order (mutants `tools/mutants/wg2identity.json`)
- `test/world/settlement/rmbc_wg2_together.test.js` - the towns beside the published settlements: model lanes, map id
  lane 0x342, the registry's order, a region's water (mutants `tools/mutants/rmbcwg2.json`)
- `tools/mutants/wg2.json`, `tools/mutants/wg2towns.json` - the mutants; `tools/wg2TownProbe.mjs` - a town in the game;
  `tools/wg2Bench.mjs` - frame times with and without a region

## Open

- NPC navigation over a published region.
- A pixel's build in a region costs about twice the Bay's in the browser bench (`tools/wg2Bench.mjs`); not yet profiled.
- Publishing a region (the owner's call).
- A province's memory. One lean tile installed holds 1.91 MB on each thread that installs it (0.52 MB of bytes kept,
  0.65 MB of planes, 0.74 MB of the sampler's grain and dune fields). The 628 tiles of all nine provinces would hold
  1.2 GB a thread, 4.8 GB across the main thread and the terrain, roads and deep-water workers. Installing only the
  tiles about the player is not built.
- Two tiles' rivers may not meet exactly in a province's overlap; the canon and the continent's inflow keep them close.
- A terrace's floor may stand over its pad's middle, so its door is never under the drawn ground.
- The water in a region's edge band. A region's own water is drawn only where the regions hold the whole ground (a share
  of 0.999: `gen2WaterAt`, `gen2ShoreAt` and `world/water/streamLevels.js` `paintedLevel`), and the landforms' waters
  stand down where they hold half or more. So across the whole band a region's channels, carved into the eased ground,
  run dry, and its lakes' cells there are dry ground: Hammerfell's 65.3 km of channel, Black Marsh's 152.2 km and 399
  lake cells of 56 lakes (lake 176's own ground 1.7 m under its level at a share of 0.93). Drawing it needs a level for
  water over ground that is partly the world's own: the region's surface stands over the eased banks wherever the
  world's ground lies lower, as Hammerfell's does by some 1,100 m.
- Two provinces' tiles together. Each province is cut on the one lattice, but its tiles are a tiling of its own, and
  only one tiling's tiles may overlap (`gen2Ground.js` `gen2Install`, `manifest.js` `manifestProblems`). 72 lattice
  cells hold land of two provinces and are a tile of each, and 758 pairs of two provinces' tiles overlap, so no two
  neighbouring provinces can be published together. Across a border their shares would need to sum to one, as one
  tiling's do.
- The roads to a World 2.0 town past the Bay. The roads past the Bay run between Arena's places alone
  (`world/arenaLocations.js` `arenaRoadTowns`, `scenes/tamrielPlacesHost.js`), so none is laid to a region's town; its
  tracks end 0.7 of its radius and 8 m out. The sites that pull the ground past the Bay are Arena's places and the
  capitals (`scenes/landformSitesHost.js`), and a town's pixel takes the shaped ground as it stands: an Arena site within
  a site's reach would pull the region's ground under the pads its town was baked on. How many stand that near the
  prototypes is not measured: it needs the player's Arena files.
- Modules built and pinned but wired into nothing (`tools/unreachedBaseline.json`). `edit/prefabCheck.js`, an artist's
  prefab and glTF checked, waits for the World Editor's checks panel to call it; `settle/rmbAdapter.js`, a Daggerfall
  block's buildings read as records, for a town that mixes RMB blocks with generated ones; `settle/siteSelect.js`, a
  site's worth by type, for towns placed by it (the prototypes' centres are written by hand); `vegetation.js`, the
  plants, for a bake that ships plant planes (a lean bake carries none).
