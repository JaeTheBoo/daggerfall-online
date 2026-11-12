# Roads

Roads, tracks, rivers and streams across Tamriel. The network is our own everywhere, routed on the land and curved; on
the Bay it is painted by Hazelnut's **Basic Roads** painter (MIT), ported, under the mod's switch. Road edges blend into
the ground, bridges cross the wide rivers, and nothing of the wild stands over a road. The player meets roads everywhere
outdoors, on the travel map and in the Overworld.

## How it works

- **The Bay's network** (`src/world/roadsProducer.js` `buildRoadsFromArchives`), built in the terrain worker from the
  player's MAPS.BSA and WOODS.WLD and cached. The rivers and streams follow the land's drainage
  (`src/world/road/riverNetwork.js`). The roads and tracks follow the law the roads past the Bay take: the land's price
  (`src/world/road/roadLand.js`), a river crossed once as a ford is priced, a place on its own pixel's land, and the
  gap links (`src/world/road/roadGaps.js`). A road leaves each land every 100 pixels of an edge (`EDGE_GATE_SPACING`),
  where the crossings meet the provinces' roads. On the freeware it lays 14,965 road, 28,059 track, 1,549 river and
  3,036 stream pixels, no road on the sea.
- **The painter** (`src/world/road/roadPainter.js`). A port of the mod's painter: roads in whole tiles (paving record 46,
  diagonal flanks 47 and 55), tracks in Daggerfall's dirt-to-grass tiles, an arm running on to a town's own tiles. The
  mod paves a ring round every town on a road; here no town has one (`ring`, off), only one road per way in. It records
  which tiles it wrote, so later readers know a road tile from a town's paving. Rivers and streams paint when their
  switch is on.
- **A road runs on into its town** (`src/world/road/waysIn.js` `layWaysIn`). A painter stops a road at the first tile a
  place stamped, most often a block's grass short of its streets. So each road or track that reaches a place with
  stamped ground (any but a capital or a World 2.0 town) is laid on from its tip, by the cheapest way round its houses
  (`townWayBlocks`: a house or a wall never crossed), to a street: a patch of its stamped paving or dirt of
  `WAY_IN.street` (8) tiles or more, or a road already joined to one. A place with no such street takes its nearest
  patch.
- **Its cost.** A step on the town's ground costs 1, on its outline's open ground 2, the margin round it 3 and under a
  flat, a model or a field's crops 6, so a way runs through the town by its lanes, not round it or across a field,
  within `WAY_IN.reach` (60).
- **Joined through the town.** The town's road parts the roads came into are then joined, nearest first, within
  `WAY_IN.join` (120), so a road through the pixel runs through the town, a wide village's too. A part the first cannot
  reach starts the joining again, so any two that meet within that reach through the town are joined. A join never
  crosses bare ground outside the town's outline, so it never runs round the town's outside. A road's way is paved two tiles wide, its second lane
  on its arm's side and solid on a diagonal, and it runs a tile into a dirt street it meets; a track's is dirt. The
  yards, and a grown town's roads out, read the paths without these ways.
- **Where no street is in reach.** A temple's or a farm's ground is grass, and a city's ring of farms lies far from its
  streets. A road that reaches such ground joins the others through it, round its houses, in the same joining. So a
  road that comes by runs on past the place or into the town. A piece of the painted road left in a place's ground is
  joined with them.
- **To the door** (`src/world/placeDoors.js` `placeMainDoors`). A farm, a temple, a tavern, a manor or a shack whose
  ground has no street leads its roads to its main building's door: the place's own (its temple, its tavern, its manor
  house), else its largest house with a door. The doors are DFU's static doors, read off the place's blocks with exact
  arithmetic. Once the roads are joined (and each run on to its yard's patch, as ever), the nearest of them or of
  their ways runs on to the tile in front of the nearest door, within `WAY_IN.door` (60).
- **The door's front tile** (`doorTiles`) is the first open one along its normal within `WAY_DOOR.out` (4): past the
  tile under it, its house's lot (a big house's automap holds its own yard) and at most `WAY_DOOR.past` (1) tile of a
  flat or a model at the door (its steps, its lamp), never past a house after those. The way goes round the houses,
  never across a flat, a model or a field's crops, and never under the door: a road's paved two tiles wide, a track's
  one dirt tile. A place with no road keeps none.
- **The map** draws the network as lines on the travel map.
- **Cut into the land.** With Landforms on, roads and rivers are graded and cut in (`Landforms.md`).
- **Clear roadsides** (`src/world/road/roadVerge.js`). Every placer of the wild's flats and trees asks whether the
  whole flat or tree, not just its root tile, would stand over a road, and keeps off.
- **Past the Bay** (`src/world/tamrielRoads.js`, `src/world/arenaRoads.js`). The Bay's network stays on the Bay. Roads
  between Arena's places are built by the same builder on windows over each region. Every route pays the land's law
  (`src/world/road/roadLand.js` `landStep`, `VOYAGER_DIALS`): grade squared on smoothed height, so a road goes round a
  steep rise and takes the valley or pass; water, shores and carved lakes refused. Roads are drawn as curves
  (`src/world/road/roadCurves.js`), with gentle bends at turns and junctions, and the Overworld walks them as roads.
  Cyrodiil's named roads follow a table of which road joins which cities (`src/world/road/cyrodiilRoads.js`
  `CYRODIIL_ROADS`). A crossing's join carries a Bay road straight out to its edge to meet them.
- **Rivers crossed** (`RIVER_FORD`). A step onto a carved river's channel costs more for its width, so a road crosses a
  river once, square to it, at its narrowest. Where a road's curve meets a carved river wider than a ford
  (`BRIDGE.fordMax`, 25.6 m), a bridge stands (`src/world/road/roadBridges.js`, `src/world/road/bridgeModels.js`): a
  road's of stone with arches and a parapet, a track's of timber on trestles. Narrower rivers are fords.
- **The edge blend** (`src/world/road/roadEdge.js`, GLSL twin `src/render/roadEdgeGlsl.js`). The paving's hard tile
  line is blended into the ground beside it.
- **Roads drawn by their own line** (`src/world/road/roadLine.js`). A road's tiles make a staircase: a
  curve steps, a gate road is a run of squares, a junction is a star. So the terrain worker rasterises what each painted
  tile draws, half a tile at a time: the paving, half a flank, and a track's or a worn way's dirt corners. It takes each
  shape's signed distance and smooths the paving's by 0.7 of a tile and the dirt's by a quarter. The pixel's tilemap
  texture carries it beside each tile's byte, with the ground the road was laid on (`RGBA32UI`, its red the byte as
  ever). The tile bytes never move: the Bay's stay Basic Roads' to the byte.
- **A strip's end is kept.** On an end tile (one painted side of its own kind) the smoothing takes no more than
  `ROAD_LINE.keep` (0.1) of a tile, so a lane's end is rounded, never lost. A two-wide road ends in a round cap.
- **A thin strip is one line** (`stampSkeleton`). The smoothing alone leaves a one-wide street or a diagonal track as
  beads. So each paved tile's middle, each worn dirt tile's, and each corner a track's dirt was laid through, is joined
  to every neighbour of its kind by a capsule (`ROAD_LINE.skeleton`: 0.5 of a tile for paving, 0.4 for a track),
  wherever the strip is thin; a pair inside a whole 2 x 2 is left to the smoothing.
- **Packed earth.** A track's dirt is drawn at `ROAD_LINE.packed` (0.8) of its picture: a desert's or the south's dirt
  is its sand's colour, and a track would not show on it.
- **In the snow.** The ground's winter picture has the road's line drawn on it again in the winter set
  (`roadEdgeIn`), so a road under snow keeps its shape, never its tiles'. A track's dirt sheds `ROAD_LINE.trod` (0.55)
  of the snow (`roadTrod`): the winter set's dirt is snow, and a trodden way shows.
- **How the line is drawn** (`src/render/roadEdgeGlsl.js` `rlField`). The enhanced terrain programs read the distance
  off the four samples about a point: the lesser of their bilinear and their lower bound, so a narrow track's middle
  stays inside it. They draw the road there, its edge soft and wandering, over the land under it. A diagonal is straight
  to a hundredth of a tile, a whole-tile staircase to a quarter tile, a one-tile track whole. The classic skin draws its
  tiles.
- **A World 2.0 town's ways by their shapes** (`roadLine.js` `stampWays`). Its ways wear the corners at least 0.9 of a
  tile wide, so their tiles would draw them twice as wide as laid out. The tiles they wore are left out of the raster,
  and the line stamps each way's exact distance instead: a street or a lane a capsule at its half width (at least
  `WAY_HALF_LEAST`), a field its quad, both dirt, and the plaza a disc of paving (a town's) or of earth (a village's). The land under those tiles is its own.
- **Grass to the road's edge.** Where a pixel has lines, a blade stands on the land under a painted tile and keeps off
  the road's line, not its tiles, its root the land's colour. A tile a painter marked that no line draws, a river's, stays
  bare.

## Rules

- The network is our own (OWN-WORK, the owner); Hazelnut's MIT painter is ported, its notice in `LICENSE`.
- One switch, `Enabled` (on), with `SmoothRoads` (on) and `RiversAndStreams` (off), as the mod ships them
  (`src/systems/modSettings.js` `roads-hazelnut`). Off, the roads stay without rivers, and the maps and journeys do
  not read them. Online the lane forces it, since roads level ground and clear the wild.
- Objects like trees avoid roads and paths (Mac).
- Roads past the Bay follow the landscape, round rivers, shores and tall mountains, with natural curves, and behave as
  roads for the Overworld's pathfinding (KPbICA's spec, forwarded by the owner).
- Road edges are blended and wide rivers bridged, no band aids (the owner).
- A change past the Bay touches no Bay pixel except a crossing's join.

## Daggerfall Unity

Basic Roads is a DFU mod; its painter is ported 1:1. Departures: our own network on the Bay and past it (land law,
drainage, curves, named roads in Cyrodiil), clear roadsides, fords and bridges over carved rivers, the blended edge, the
road drawn by its line in the enhanced skin, no ring road round a town (the owner: fewer roads, one per way in), each
road laid on into the place it reaches, and a farm's or a temple's road laid on to its door. DFU lays no road to a door;
the door is DFU's own, where `DaggerfallStaticDoors.GetDoorPosition` and `GetDoorNormal` put it from
`GameObjectHelper.GetStaticDoors`. The parity test asks for the ring, so the mod's own painter is still checked byte
for byte.

## Code and tests

- `src/world/roadsProducer.js`, `src/world/road/` - loader, network, painter, verge, curves, land law, bridges, edge
- `src/world/tamrielRoads.js`, `src/world/arenaRoads.js` - the roads past the Bay
- `test/world/road/roads.test.js`, `roadsParity.test.js`, `roadsReal.test.js` - the network, the painter's parity
- `test/world/road/ownwork2_bayroads.test.js` - the Bay's own network
- `test/world/road/verge1.test.js`, `lptfit.test.js`, `fb1020c_trunkfit.test.js` - clear roadsides
- `test/world/road/voyager1_land.test.js`, `voyager2_curves.test.js`, `voyager_cyrodiil.test.js` - past the Bay
- `test/world/road/river_fords.test.js`, `test/world/road/roadlook.test.js` - fords, bridges, the edge blend
- `test/world/road/roadline.test.js` - the road drawn by its line, its grass, a settlement's streets, a World 2.0 town's ways
- `test/world/road/waysin.test.js` - a road on into its town's streets
- `src/world/placeDoors.js`, `test/world/road/waysin_doors.test.js` - a farm's or a temple's road to its door

## Open

- No ferry crosses the Niben.
- Places can still be rolled inside carved lakes.
- A bridge is a pixel's static, so the far ring past the built pixels does not draw it.
