# World 2.0 - the canon

What World 2.0 is, its data and the rules that hold it. Read this before changing anything under `src/world/gen2/`, the
seam in the ground's readers, `scenes/gen2Host.js`, `public/worldgen2/` or the World Editor. How it fits together, its
rules and what is open are `03-World/World-2-Arc.md`.

## The layers

Five, each over the one before, none writing into another:

1. **Canon** - the authored geography (`world/tamriel/tamrielGeography.js`: provinces, ranges, rivers) and the owner's
   relief, read through `world/gen2/canon.js`. Never the player's traced picture.
2. **Generated environment** - a region's bake: geology, climate, worked land, water, soil, biomes, resources.
3. **Authored overrides** - an editor document's layers (`world/gen2/edit/`), and the land rows of
   `world/land/landEdits.json`, which still win over any ground (they are asked last).
4. **Settlements and infrastructure** - settlement records with their buildings, roads and terrain operations.
5. **Persistent gameplay** - homes, decor, rentals, recall, quests: the account service's and the save's, never in a bake.

## Coordinates

A world pixel is 819.2 m, keyed by `worldPixelKey`, x east and y south, the Bay's (0, 0) at its north-west corner. A
point is a fraction of a pixel; pixel P covers [P, P + 1). The kernel's sample (x, y) of pixel (px, py) is the point
(px + x / 128, py + 1 - y / 128). A pixel's WOODS byte stands at its node, its south-east corner. A region's cell (i, j)
at `res` cells a pixel covers [x0 + i / res, x0 + (i + 1) / res). A facing is a unit vector, never an angle.

## Determinism

Every gameplay field - a bake, the sampler, a town, a plant, an edit - is built from `+ - * /`, `Math.sqrt`, `floor`,
`ceil`, `round`, `abs`, `sign`, `min`, `max`, `imul` and bit operations. `exact.js` `INEXACT_CALLS` lists what is
barred, and `EXACT_MATH` the members of `Math` a field may read. `wg2_foundation.test.js` sweeps `src/world/gen2/` and
the streamed towns' `src/world/settle2/` for a barred call, for `**` in any form, and for `Math` reached any other way
(by a string, destructured or handed on).
An angle a gameplay field needs comes from `atan2Exact`, the arctangent built of those operations alone. Sorting breaks
every tie by index. The priority
queue (`gridOps.js` `CellHeap`) pops equal keys lowest index first.

## The stages

`stageGraph.js` orders them: canon, geology, climate, erosion, hydrology, soil, biome, vegetation, resources,
suitability, settlements. A stage reads only those its `reads` names. A change marks the stages downstream of it stale
over its rectangle grown by each one's reach; hydrology's reach is the changed water's basin. A stage's law changes its
`version`; a change to any law that moves a bake raises `BAKE_GENERATOR` (`regionBake.js`).

## Data

Designers change the world through `src/world/gen2/data/`: `rocks.json`, `soils.json`, `biomes.json` (each with its
Daggerfall climate byte), `species.json` (each plant's needs), `provinces.json` (one profile a theatre, 0 to 9),
`styles.json`, `settlementTypes.json` and `prefabs.json`. `tables.js` `tableProblems` names a broken reference.

## The bake

`tools/wg2Bake.mjs <id|all>` writes `public/worldgen2/<id>.wg2.gz`; `--doc <package>` bakes an editor's document in as
the authored overrides, `--province <Key>` a province's tiles, `--lean` the runtime cut. The file (`bakeCodec.js`) is `WG2B`, a header
length, a JSON header (spec, versions, canon print, rivers as their cells, lakes, falls, springs, resources) and planes
quantised to fixed steps, then a byte and a climate a pixel. Its print is FNV-1a of the bytes. A bake is remade from its
spec on any machine to the same print (`wg2_bakes.test.js`): a law that moves one re-bakes and commits both.

The header also holds the region's towns (`regionBake.js` `bakeTowns`): made offline on the bake's own ground, minted,
and refused whole on any validator problem, so every client stands the same records. A lean bake (`bakeCodec.js`
`RUNTIME`) carries height, biome and lakes alone - the same ground at about a third of the bytes.

## Tiles

A province too large for one bake is cut on one lattice over the world (`tiling.js`, 128-pixel tiles anchored at the
Bay's corner) into the tiles that hold its land, each baked over its core grown by its overlap. Where tiles overlap,
the seam crossfades them: `regionSampler.js` `weight` is a product of the axes' eases, a partition of unity, and
`gen2Ground.js` lays every region's share over the world's ground. Tiles of one tiling stand over each other's bands;
anything else overlapping is refused, at install and in the manifest. All nine provinces make 628 tiles: about 11 s
and 0.59 MB gzipped each, a third of that lean. Each province's tiles are a tiling of its own, so two provinces' tiles
that overlap along their border are refused together: no two neighbouring provinces stand at once (Arc, Open).

## The seam

`gen2Ground.js` holds the installed bakes, fetched under the app's root (`scenes/gen2Host.js` `bakeUrl`).
`tamrielHeightByte` asks `gen2Byte` before the land rows, `tamrielClimateAt` asks `gen2Climate` after them, the shaper's
`landAt` takes `gen2Units`, and `terrainGen.js` paints `paintGen2Waters` by `gen2WaterAt`, the water a settlement keeps
off as well (`settlement/settlementStand.js` `pixelWaters`). The bakes ride the `tamriel` message to the terrain, roads
and deep-water workers. A bake made on another fit is refused. With none installed every hook answers nothing: undefined,
`gen2WaterAt` false and `gen2Share` 0. The kept roads past the Bay are keyed by `gen2Stamp`. The installed regions are
filed by the 32-pixel cells their rectangles reach, so a hook asked at a point walks only the regions filed there, in
the order they were installed: the same sums as a walk over them all.

A region eases into the world's ground over `REGION_BLEND_PX` (8) inside its edge, once. A pixel's byte is that ease at
its node, the share there laid over the world's own byte in the far views' metres (`gen2Ground.js` `BYTE_METRES`, held
to `geology.js` `byteMetres`). The shaper eases the region in over the world's own ground: where a region's bytes reach
a pixel's reads, it reads them under the regions (`gen2Beneath`, `tamrielGround.js` `groundUnderRegions`), with no
region's byte or climate. So the near ground and the far view's byte agree across the band.

## The manifest

`world/gen2/worldManifest.json`: `worldId`, `schemaVersion`, the five versions, `worldSeed`, `fit`, `groundLaw`,
`published` and `groundPrints`. A published region names its rectangle, bake file, print, generator and revision.
`manifestProblems` refuses one on the Bay or its 14-pixel seam band without a dated `migration` quote, two that
overlap, and a generator this build cannot read. Publishing changes `groundPrint`; record it under a raised
`GROUND_LAW` (`net/wire.js`), with a moved field for saved heights (`terrainSampler.js` `GROUND_FRAME_LAW`).

A client installs a published bake only when its bytes are its row's `print` (`scenes/gen2Host.js` `bakeMismatch`):
a stale or cached file is left out and said. A room never stands a `?wg2=` prototype. The relay checks the ground law
alone, so a client that left a published region out, or whose fit refused it, still meets the room.

## Water

Rivers carry discharge from runoff (`hydrology.js` `runoff`, Budyko's shape), lose water in a dry land, and need
`RIVER_KM2` of drainage. A course's surface never rises; its bed is under it by `riverDepth`. A closed hollow holds
water to where evaporation meets inflow: brimful and spilling, a terminal lake, or a salt flat. A spring's pool reaches
`POOL_PX` from it (its radius, some 150 m). Channels are carved by the sampler from the courses. The sampler reads the
ground between cells: a lake's shore is where the ground meets its level, and a dune field fades out - never a step or a
straight shore at a cell's edge (`regionSampler.js` `waterAt`).

The drawn water ends on that same line: `shoreDistance` is a point's metres from the water's edge (a channel's half
width; a lake's or a spring's ground under its level over the slope), the nearest where a river runs into a lake, and
the sheet's shore takes it in place of the tiles (`world/water/streamLevels.js` `streamShoreAt`). It is under 0
exactly where `waterAt` finds water. It is drawn only: no bake, no ground and no `GROUND_LAW` move.

Inside a closed hollow the water runs down the real ground to its floor, and the lake is one node of the network
(`hydrology.js` `basinNet`, Kahn's order): no river crosses the flood's flat in a straight line. A flat the geology
filled falls gently to its spill with a grain of its own (`geology.js` `FLAT_RISE`, `FLAT_GRAIN`).

`continent.js` runs Tamriel's rain to the sea at the relief's grain. `regionInflow` lays the rivers that enter a region
one cell inside its edge, and `downstreamOf` is the stages' hydrology reach: a change reaches its river to the mouth,
never upstream.

The landforms' own rivers and lakes (`tamrielWaters.js`) are the world's ground's: where the regions hold half of it or
more (`gen2Share`, `REGION_HOLDS`), the region's ground stands instead and those waters stand down - unpainted, and none
to `waterAt`, `carvedWaterAt` or the shore - so no lake of Cyrodiil's lies on a region's hills. A region's own water is
drawn where the regions hold the whole ground, so none is drawn across its edge band (Arc, Open).

## Plants

`vegetation.js` `plantsIn` grows each species of the biomes present on its own jittered lattice, thinned by its grove
field, never past a need (`speciesProblems`); trees keep their spacing. The same box grows the same plants. Nothing
ships it yet: a lean bake carries no plant planes.

## Buildings and settlements

A building (`settle/buildingRecord.js`) has an id, a role and the Daggerfall type the game reads, services, access, a
place, a footprint, doors on the street side, an interior and, for a house, a home key. Legacy:
`rmb:<mapId>:<key>@<layout>` from `rmbAdapter.js`, nothing moved. New: `<settlement>/b<seq>`; `mintIds` keeps an id
across a regeneration when the same plot stands on the same ground, and never gives a retired one again. Each building
keeps a block slot [bx, by, record] in its pixel's location, and a house's home key is the game's building key for it
(`talkTopics.js` `makeBuildingKey`). A settlement's map id lane is 0x342, its ordinals counted from `WG2_ORDINAL_BASE`
(0x40000): the lane's lower half is the published settlements', so no two share an id. A town's ordinal is 1 or more
(`isTownOrdinal`): a streamed town's blocks count from 1, so the editor's check and the validator refuse 0.

Each town's book is kept in the ledger (`data/townBooks.json`, its ordinal beside it): the bake mints from it and writes
back what it minted, so a re-bake keeps every id, slot and home key. A town takes its ordinal when it is placed, the
next past the prototypes', the ledger's and the document's, and `settlementMapId` refuses one the lane's upper half
cannot hold. The bake (`regionBake.js` `bakeTowns`) refuses two towns under one ordinal or id and a town on a published
settlement's pixel, and the validator a town whose pixel is in its region's blend band. Two regions whose towns share a
map id never install together.

A town stands within one map pixel, and a terrace's pad (`padLaw.js`) is one law for the generator and the streamed
ground. A door is judged on the ground the stream draws (`drawnAt`, the kernel's two triangles over each 6.4 m quad,
which a pad narrower than one is not): its floor is never under it, and no later pad raises it over an earlier door.
`settlementGen.js` makes a town in stages A to G; `settlementValidate.js` must answer nothing before it is saved.

A town's type names its plan (`data/settlementTypes.json` `plan`). A ring grows round its plaza. A spine runs along the
land's contour, 1.3 of its radius along its axis and 0.55 across (`SPINE_PLAN`), with its ways in at its ends. A waterfront
is a spine along its nearest shore, or a spine where no shore is near. No way in leaves by a ray the water stopped.

A plot is refused where any way comes within its half-width and 0.2 m of the plot, measured exactly (`wayGap`: two convex
shapes meet nearest at a corner of one), and the validator names a building a way runs through. A building stands
forward in its plot until its door is within 4.5 m of its street (`DOOR_STREET_M`), never past the plot's front; the
ground it leaves behind is its yard.

A service takes the best plot its own building fits; else the best of the next eight (`SERVICE_TRIES`) is grown to that
building, its front kept on its street, and the plots behind it give way. A house stands for a service only where no
plot can be grown. A district's own trade past the town's services (a commercial district's shops, an industrial one's
smithies) stands only in its own building: where none fits its plot, the plot is a house.

A market stall stands on the plaza's ring at 0.7 of its radius, facing the well, an eighth of a turn from the next. None
stands where a way comes within its half-width and 0.2 m of the stall's ground (`STALL_FOOT`, the cells the streamed
town shuts under it).

A wall rounds what is built: the convex hull of the town's buildings, their yards, its streets inside the footprint and
its plaza, grown 8 m round (`wallHull`, `WALL_MARGIN`), then dug in where it spans empty ground (`wallRing`, `WALL_DIG`).
An edge longer than 24 m is cut in to the nearest grown point inside, within half the edge's length, where the new edges
cross no other, cut nothing built off and keep the grown margin's clearance from every house, yard, street, way in and
the plaza. Then each notch of less than 600 m² is filled again, the least first, so the wall runs past the gaps between
houses. So a bent town's wall follows its bend.

The wall is laid in pieces of at most 24 m (`WALL_PIECE`), each at its ground, so it steps with the land, and the ring's corners are kept, so no piece cuts inside it. Where it would stand on
the water, or face it within 30 m, it is left open, so a waterfront opens to its docks. A run left shorter than a
piece between two openings is not built. A gate stands where each road
from a gate meets the wall as built, square to the wall there, so its towers meet the wall on both sides; a road that
starts inside goes straight on out to its gate as a short street. A walled town's track leaves by its gate.

Once every pad is laid, each door is held to the drawn ground where its stair would land: from its sill, or past a
terrace's pad, one tread a step. Where that ground, or the ground at the sill's foot, is more than a step from the floor,
the door has a stair (`STAIR_M`: 0.3 m a step, 0.32 m a tread). Where its street stands near, its treads are drawn in,
never under 0.22 m (`STAIR_TREAD_LEAST_M`), so its foot ends short of the way. Its model is its record's: the same count
of treads, the same start and run, so the stair's foot is where its path begins.

A terrace's door too near its street for a stair past the pad is drawn flush. Its pad's front ends at the building's face
(`flush`, `padLaw.js` `groundOnPad`), its retaining ring is open there, and its stair runs from the sill: a stoop onto
the street.

A track leaves by each way in, 8 m at a time out to 0.7 of the radius and 8 m more, and stops at water, the region's
edge, the town's pixel's edge or a slope over 1 in 4. Its fields are strips beside it of seeded size, on dry ground no
steeper than 0.08, fertile (0.15) or within `FIELD_WATER_M` (160 m) of water, outside the town, whole on its pixel and
clear of one another. The validator refuses a field past the pixel, since a plant there is never drawn, and one that a
building, well, stall, gate or dock stands in.

A door's path runs from its stair's foot, else its sill, to its street's edge, from its level there to the drawn ground
at its end. A home whose plot leaves 1.5 m round it has a yard (`YARD`): a wall 1.1 m high round its plot, in pieces of
at most 4 m that step with the land, open 3 m at its door. A yard whose line meets the water or a way is not walled.

A district made again (the editor's click on one of its buildings) keeps the town's seed. Its shape, plaza, main roads
and districts stay the seed's, so the streets kept round it still meet it. Its plots and buildings are drawn again by
the spec's `variant`, which each click moves on by one. A service a kept building holds stays there, so no remade
district stands a second tavern. A drawing the validator refuses is not baked; the next click draws another.

In the streamed world (`world/settle2/`, `scenes/settle2Host.js`) a baked town is a location on its pixel: an 8 x 8 grid
of its own blocks (a port block family), each building a shell model (ids from 10,000,000, past the settlements' runs,
one a shape) with a door, and an interior from a donor of its role's pool.

A shell's roof is a form of `SHELL_ROOFS`: flat, gable, hip, steep, spire, dome or an open court. Its style's look (`settle2Blocks.js` `STYLE_LOOK`) names the
forms and roof pictures its houses wear, one each by the house's key, and a wall a quarter of them wear instead. A
prefab's own roof wins: the temple's spire, the court house's court. A tavern and a temple wear their own walls.

A town's wall, gates, yards, paths, retaining walls, stairs, wells, stalls, docks, bridges, platforms and props are models of the same lane (`settle2Features.js`), each a pure
function of its shape. Its location index is -(42,000,000 + ordinal). It stands on the region's ground, nothing blended,
its models laid from its plaza's plane. A place listed before it on its pixel keeps the pixel (the published settlements
are listed before it: a pixel both claim stays the settlement's, whose homes players own), and a town stands only where
the near grid streams its region's ground (Landforms on).

Its blocks lay no ground (`CAPITAL_NO_GROUND`). The kernel wears its ways into the tile corners before the marching
squares run (`world/road/townWays.js`), so each edge is the squares' own blend. A street is worn to dirt at least 0.9 of
a tile from its line and a lane 0.75, a field to ploughed earth, and a town's plaza to stone, a village's to earth
(`settle2LocationType`, `cobbledIn`); water keeps its corners. The enhanced skin draws each way by its own shape at its
own width, a town's plaza as paving (`Roads.md`). The
location's rect is its outline, ways and fields grown by two tiles, and no road's curve paves over it. A path is a
model, not a way: a tile's corners are 6.4 m apart, so a way worn for it would take the whole yard. A yard's wall shuts
the walkers' grid along its line.

A field is sown on a square lattice in its own frame (`settle2Crops.js` `townPlants`): a plant every 4 m, each nudged up
to 0.5 m by a hash of its town, field and place, a bare edge of 1.5 m kept, and none on water or within 1.5 m of a
road's edge. Each plant is a flat of the block whose cell holds it, its foot on the region's ground. The flat is a marker
(`flatFields.js` `SOWN_RECORD`). The climate and the season pick its plant when the block's flats are read
(`sownPlant`), as a crop batch's are (`cropRecordsFor`): the climate's crop in summer, the stubble in winter. Each is
marked a crop (`rmbFlats.js` `crop`), so the mountain's winter stubble, which shares the snowed nature archive, stands
where its field sowed it and is never lifted again as the climate's scenery.

A departure from DFU: an arrival at a town lands at its nearest way in, as a city's does - its grid is its whole pixel,
so a village's edge landing would be the next pixel. Each start marker stands clear of the town's buildings, walls,
gates, wells, stalls and props, so the arrival's ray meets the ground and never a lintel.

### A town's dressing

Each culture stands props of its own about its towns, so a town reads as its province at a glance (`settle2Dressing.js`
`STYLE_DRESS`; the models are `settle2DressModels.js`). They are made when the town streams, from its record alone: each
choice a hash of its ordinal and the spot, each test sums, products and square roots. No bake carries them, so none
moves. A culture has five to eight kinds, and no kind is two cultures'.

- A centrepiece stands beside the well, never on it, its front out to the plaza; a second across the well where the
  culture has one.
- Props stand round the plaza's rim, between its stalls and its edge, facing the well: one for each 2.5 m of its radius,
  four to ten.
- The culture's lamp stands along each way, 18 m apart on a main way, 22 m on a street and 28 m on a lane, either side in
  turn, and none on the plaza.
- A door is dressed by its building's role: a shop, a tavern, a temple on both sides, a workshop, a hall, and six houses
  in ten. A stilt house's prop stands on its deck; a Nord shield or antlers hang on the wall beside the door.
- A few stand inside each gate, at each way in, by each dock's root and on each field's side toward its track.

A prop keeps 0.4 m off every way's running width and 0.5 m off every other prop, and stands 2 m inside the town's pixel.
It keeps off a door's front (2.8 m across and 3.2 m out), the buildings, the fields and the water, and off every
feature: a stair, a path, a wall, a gate and its way through, a yard, a terrace's ring, a platform and its stair, the
well, a stall, a dock and a bridge. A building on a terrace with a ring has no door dressing.

A prop stands at the highest of the ground the stream draws under its footprint, and its footing reaches 0.1 m under the
lowest (`drawnSpan`, exact: its corners, where its edges cross the quads' sides and diagonals, and the nodes inside it).
A spot whose drawn ground falls more than 1 m across it is refused. A stilt house's prop stands on its deck at its floor;
a hung one on its building's face, its back to the wall.

Each prop is a model of the shells' lane, the prop kind's third sub (`settle2Features.js` `dressId`): its code holds its
kind, its footing in tenths of a metre and a variant (a Nord shield's paint, a Breton town's house). Below a body's head
it stays inside its footprint. It is solid; its footprint and the cell it stands in are shut to the walkers. Its pictures
are Daggerfall's own: the family's stone and roofs, swapped by climate, and its planks; the interiors' cloth, woods,
barrels, wheels and banners; the lit lantern and the fire pit, which light themselves at night; and TEXTURE.000 and
.001's solid colours. A town's well wears its culture's roof and its stalls its culture's cloth (`STYLE_FEATURE_LOOK`).

The cultures' sets, from the lore:

- **Redguard**: a Yokudan obelisk with a gilt cap; a courtyard fountain tiled blue and teal, since water is worth most in
  the Alik'r; date palms in planters, for the oases; tall water jars; braziers on sandstone pillars for its lamps;
  striped bazaar awnings at its shops.
- **Nord**: a runestone carved in knotwork on the plaza and at each way in, as Skyrim's standing stones; a fire pit with a
  cauldron on an iron tripod; mead barrels at taverns and shops; woodpiles under lean-tos for the long winter; round
  shields and a stag's antlers on house walls, a longhouse's trophies; iron lanterns on timber posts.
- **Dunmer**: a Tribunal shrine, three steles for Almalexia, Sotha Sil and Vivec round a censer; Velothi paper lanterns;
  basalt guar troughs; ancestor wards at house doors, since the Dunmer keep their dead as guardians; baskets of saltrice;
  netch leather drying on racks.
- **Bosmer**: Y'ffre's shrine of living root over a mossy stone; totems of bone and hide; lanterns of amber resin hung from
  bone crooks; a hunter's stall of meat, hide and bone; hides drying in bone hoops; clay jars of rotmeth. No prop is cut
  wood, by the Green Pact, and the stall sells no fruit or gourds: the Meat Mandate forbids a Bosmer to eat plants.
- **Argonian**: a Hist sapling in a ring of standing stones, amber sap on its bark; fish drying on A-framed racks; reed
  creels; woven eel traps; carved glyph posts with fire bowls for its lamps; dugout canoes drawn up by the docks.
- **Breton**: a market cross under the eight-rayed star of the Divines; lords' banners in Daggerfall's own heraldry, one
  house a town; flower boxes at doors; wayshrines of the Eight at temples and ways in; hay carts by the fields; lamp posts
  under little tiled roofs.
- **Altmer**: a reflecting pool in a marble kerb, a crystal on each corner; crystal lamp pylons banded in gold; ancestors
  in marble on plinths; white banners with Auri-El's gold sun; topiary in marble urns; marble benches.
- **Khajiit**: a shrine of the twin moons, Masser and Secunda, with moon sugar laid at its foot; carpets for sale on
  lines; spice tables of saffron, pepper and moon sugar; covered caravan wagons; strings of lanterns along its ways;
  heaps of rolled rugs.
- **Imperial**: a bronze dragon rearing on a marble plinth, Akatosh's, and a two-tiered marble fountain; crimson and gold
  banners; Legion standards at its gates and halls; milestones at its ways in; amphorae of Colovian wine; lamps on
  fluted columns.

## Editing and publishing

An editor document is frozen data: layers of operations (`editLayers.js` `opProblems` names a bad one). A road eases the
ground to its smoothed level across its width and shoulder; a hand-drawn river cuts a channel under a surface that never
rises, and a bake with the document stands it as a river whatever it carries. Its ground changes are patches filed by
16-pixel tile. History is a stack of documents. Packages carry a print and the bake they edit.

The editor and the bake make a region's towns through one door (`madeTowns`, over `regionTowns` and `docTowns`): its
prototypes and the settlements a document's visible layers place, one of a prototype's id in its place, on the ground
without the shipped towns' pads, the buildings the document removes taken out. Each is minted from its book in the
ledger, never from one a view minted, so the ids, slots and home keys the editor shows are the ones the bake gives.

A revision goes draft, review, staging, published (`revisions.js`); each gate is in `advanceRevision`. A revision
publishes only over the publication it was drafted from, and a publication retires the last; a rollback publishes the
one published before the live one, in the order they were published. The editor checks the revision it advances, not
the open document; staging passes only when it is recorded against the revision's print; and publishing waits on the
protected records, imported from a file.

`propertyGuard.js` judges the change from the live publication (none: the bake as it ships) to the one it makes, and a
rollback's the same way. A conflict is ground an operation lays or takes away over a protected point (a layer shown or
hidden counts), brushes over it laid in another order, a building it names removed or moved, or a building that stood
and stands no more (`retiredBy`). A building's records are judged by their building, so a town drawn again round one it
keeps is none. A change never checked does not pass.

### A town laid out by hand

A settlement spec may carry a `layout` (`edit/layoutModel.js`): its square, its roads, streets and lanes, its buildings
by prefab with each door's facing, its walls, stalls and well, its fields and its docks. The generator lays it by its own
laws (`settlementGen.js` `authoredLayout`): each building a plot of its own, its street measured out from its door, its
stairs, yards, pads, walls and gates as for any town. The validator names an unminted building by its plot's key
(`built:<key>`). A prototype laid out again as its own layout (`layoutOfTown`) stands every building where it stood.

The town layout editor works inside the game: `play/?wg2=<region>&layout=<town id>` (never online). It holds the host's
in-world editor slot, as the POI editor does, and flies an RTS camera over the streamed town. The palette's building is a
ghost, green where it stands and red where not (`ghostProblems`), drawn up to its street (`streetSnap`). Each edit
re-lays the town (`scenes/townLayoutLive.js`): the region's bake takes the town (`bakeCodec.js` `withTowns`), is
installed again on the terrain thread (`terrainGenClient.js` `setWg2`), the town's blocks are let go and its pixel is
built again behind its view. The editor saves a layout file, or a package of every town laid out in the region, for
`tools/wg2Bake.mjs --doc`. `tools/townLayoutProbe.mjs` lays a tavern in the real game and checks that it stands.

## Compatibility rules

- The Bay's ground, its towns, its blocks, homes, keys and layout pins are untouched by any of this.
- No region is published by default; the prototypes stand behind `?wg2=<id>` off the room (`scenes/gen2Host.js`).
- A bake ships no ARENA2 data and no raster of the player's picture; an `arch3d` prefab is named, never shipped.
- New work answers for every province (TAMRIEL-WIDE): profiles exist for all ten theatres, and pins hold a case past
  the Bay.
