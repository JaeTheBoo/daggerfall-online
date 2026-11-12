# Town Shapes

Towns away from perfect squares. Every town's ground follows an organic outline round its buildings, flattened to its
own land and eased back into the country, with the sea kept and each road meeting it on its own way in. Towns past the Bay take
unique block outlines; the Bay's towns keep every building. Walled cities are walled on their outline, their gates
where the roads come in. The Imperial City is round. The player sees it in the shape of every town, its walls and its
approach roads.

## How it works

- **The outline** (`src/world/townShape.js`). A block's town-map bytes mark its buildings' tiles (`townOccupancy`),
  plus each misc model's and flat's tile and the eight round it, and the fields a block's crops sow
  (`townFieldTiles`). The outline (`townShapeField`) is every tile within `TOWN_SHAPE.margin` (4.5 tiles, 29 m) of a
  building's, the margin wandering on value noise seeded with the town's map id, with every enclosed hole filled. A
  capital has its own plan and no outline.
- **The ground follows it.** Only the outline's tiles are stamped (`src/world/terrain/terrainTiles.js`
  `setLocationTiles`); the rect carries the outline (`shape`), so every reader has it. The town's ground is flattened to
  the mean of the land under it, then eased back to the land over up to 12 tiles or a grade limit, never past its share
  of the way to the pixel's edge, so a neighbour meets it. The sea is kept past the ease. The Deep Waters bake, the
  landforms' lift and the classic pass read the same outline.
- **Its edge marches into the land** (`src/world/terrain/townEdge.js` `townEdgeCorners`). Before the land round a town
  is marched, each corner a stamped tile beside the land owns takes the kind that tile wears there, so the land's tiles
  beside the town march into its dirt or stone through the transitions, and the ground's edge blend rounds them: no
  staircase of whole tiles where the outline cut a block's ground. Water is never written.
- **A lane leads somewhere** (`src/world/terrain/townLanes.js` `takeUpLanes`). A block's lane that ran on to its
  block's edge was left ending in the grass where the outline cut it. Before the land is marched, each lane that reaches
  the town's edge with no water beyond is walked in from its tip and taken up while it stays one lane. Its tiles go back
  to the land, whose march rounds the lane's new end.
- **Where a lane stops.** A layer short of a fork; where it opens into a yard (a lane shorter than `TOWN_LANE.long`, 4
  tiles, is the yard's corner and stays); within `TOWN_LANE.by` (2) of a house, a model, a flat or a field
  (`townWayBlocks`), so a lane to a door, round a house or between two fields stays. A lane's side is no tip, and a take
  that would part the lanes about it is refused, so a loop is never cut.
- **A town stands in its meadow** (`src/world/terrain/townMeadow.js` `townMeadowField`). The land's dirt and stone are
  patches of DFU's noise, and beside a town one read as a broken-off yard or a path to nowhere. Round a town's ground the
  noise's spreads close (`tileDataAt`'s `meadow`): no patch within `TOWN_MEADOW.near` (8 tiles), DFU's own past
  `TOWN_MEADOW.reach` (32), and between a patch shrinks on its own contour, never cut on a line. It fades to none over
  `TOWN_MEADOW.edge` (8) at the pixel's edge, so a neighbour meets it. The beach's dirt and the water stay the land's.
- **No ring road** (`src/world/road/roadPainter.js` `ring`). Basic Roads paves a ring round every town on a road. Here
  each road's arm crosses the town's margin to its own tiles, and no more of the margin is paved. A gate's road runs on
  to the nearest road within `GATE_ROAD.reach` (40). A gate's road in the world heads out the way the gate faces, to a
  road at least `GATE_ROAD.ahead` (8) tiles ahead of it, within `GATE_ROAD.reach` (40) or, failing that, `GATE_ROAD.far`
  (120); a tile within `GATE_ROAD.clear` (6) of the town's ground costs it `GATE_ROAD.hug` (4) times, so it leaves the
  wall square and never runs round it. A gate with no road ahead keeps its passage alone. The ring (`townRoadRing`: the
  dry tiles just off the outline) is painted on copies for the yards alone, which are placed on the paths with it.
- **Through the farmland.** A gate's road in the world walks the town's own streets and lanes on its ground (a
  field's border, a farm track) at `GATE_ROAD.lane` (0.5) a step, and is laid over them in the kind of the road it meets,
  as a way in is: a road's paved, a track's one dirt tile wide. So a walled city's gates meet their road along its
  fields' lanes, the lane become the road, never a second road beside it.
- **Past the Bay** (TS3). Every clone town past the Bay (Arena's places, the countryside's towns; never a capital or a
  lair) lays only the blocks of a unique outline; edge blocks are left out.
- **Walls** (`src/world/townWalls.js`, `src/world/townOutline.js`). A walled city past the Bay is walled on its outline
  instead of Daggerfall's rectangular WALLAA ring, and every Bay city is too (`wallBayCity`), online as off, on
  Daggerfall's own blocks. A bend's tower is the corner tower's body alone. What stood at Daggerfall's gates (yards,
  carriages, boards) stands at the new gates.
- **Gates on roads** (`src/world/townGates.js`). Every walled town's gates are placed where its roads come in, every
  gate on its road and opening onto a street, never into a building; a capital's road runs on to its gate. Wall lengths
  keep clear of their towers, and no town fabric stands where the wall stands.
- **The road under the arch** (`src/world/wallModels.js`, `src/world/road/gateRoads.js`). Daggerfall's gate floors its
  opening with a slab of the wall's own picture: dark stone, white in winter, between the road's cobbles either side.
  The gate is drawn without that face, open (446) or shut (447). Every tile under it is paved across the whole opening
  (`GATE_ROAD.floor`, its 4.8 m either side of the wall's middle), the gate's own towers' tiles beside it too, so the
  road runs on under the arch. A gate no road reaches keeps its passage and its mouth, paved in to the town's street.
  A gate whose outside is blocked (a moat, a cliff) still paves its floor and its way in. The things outside a gate keep
  off its floor's tiles; one with no clear place stands off them at least, a painted road allowed.
- **The Imperial City** is round, its lake round inside its outline, and its outskirts' towns round
  (`Arena-Provinces.md` for its plan and scale).
- **Followers.** Nature keeps off the outline by true distance (`src/world/terrain/terrainNature.js` `natureCleared`);
  the walkers' navgrid and the town map follow the outline; no yard stands on a painted road.

## Rules

- The Imperial City round; other towns unique shapes; move away from perfect squares; nobody's home removed (the
  owner). The mixed way: towns past the Bay take unique block outlines, the Bay's towns keep every building and take
  organic ground, walls and shores (the owner).
- City gates line up with roads and with the town's streets (the owner). No band aids.
- No block is dropped and no building moves on the Bay: a home is its town's map id and building key
  (`src/net/homeLaw.js`).
- Edge blocks are left out past the Bay only in the same release that lets homes be bought there, so no home's block is
  ever left out.
- Tamriel: every town on the Bay and past it takes an outline; capitals keep their own plans.

## Daggerfall Unity

DFU's `TerrainHelper.SetLocationTiles` stamps the whole grid and `BlendLocationTerrainJob` flattens a rectangle;
`DefaultTerrainNature.LayoutNature` and `CityNavigation.SetRMBData` read the whole grid; every TownCity is walled by
the twelve WALLAA blocks in a rectangle; `GenerateTileDataJob` lays the noise's dirt and stone up to a town's tiles.
DFU draws the gate (ARCH3D 446, shut 447) whole, its floor face over the ground under it. Departures (TOWN-SHAPES): the outline, its ground and ease, its edge marched into the land, its lanes to nowhere taken
up, its meadow, outlines of blocks past the Bay, walls on the outline, gates on the roads, and the gate drawn without its
floor, the road under its arch.

## Code and tests

- `src/world/townShape.js` - outline and field
- `src/world/terrain/terrainTiles.js` - stamp and ease
- `src/world/terrain/townEdge.js`, `src/world/terrain/townLanes.js`, `src/world/terrain/townMeadow.js` - its edge, its
  lanes and its meadow
- `src/world/townWalls.js`, `src/world/townOutline.js`, `src/world/townGates.js` - walls and gates
- `src/world/wallModels.js` - the wall pieces, and the gate without its floor
- `test/world/townoutline.test.js`, `test/world/townwalls.test.js`, `test/world/townbends.test.js`,
  `test/world/townfollow.test.js`, `test/world/townpaths.test.js` - outline, walls, bends, followers, paths
- `test/world/baywalls.test.js`, `test/world/gateroads.test.js` - the Bay's walls and gates on roads
- `test/world/terrain/townedge.test.js`, `test/world/terrain/townlanes.test.js`, `test/world/terrain/townmeadow.test.js` -
  its edge, its lanes and its meadow
- `test/world/fb1028_yards_past.test.js` - the yards of the walled templates past the Bay

## Open

- Past the Bay, 20 of the 1,221 yards the 407 walled city templates stand (a road every way) lie off the cells an
  earlier sweep of the yards' law gave them, on Daggerfall's own blocks. The three read keep that sweep's wall, roads
  and paths, with a town fabric that lays 158 to 524 cells fewer; why it moves them is not known, as for template
  297's stable. The pin holds nine templates' every yard on its cells.
