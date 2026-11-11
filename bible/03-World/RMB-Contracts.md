# Settlements - plans, the generator and the towns that grow

A settlement is a plan in metres, not a grid of RMB blocks. Its ground is flat pads at their own heights joined by
grade steps, stairs, ramps and bridges, and its buildings stand on those pads. A plan may mix sources: DFU's own
buildings from their RMB records, buildings the generator makes, and authored ones. Every city, town and village grows
outskirts out from its legacy core where its pixel leaves room, along the roads that reach it, and ten settlements of the generator's own stand past
the Bay, one in each province and a tenth in Skyrim.

The owner set the aim: settlements made procedurally, with heights, not block layouts, and free to hold new buildings.
The owner's rules: every town grows, and it grows along its roads, not in planned rings. Both are departures from DFU,
whose towns are flat RMB grids that end at their rect and have no stairs between levels.

The code is `src/world/settlement/`. Every module there is `@ts-check`, and all but `settlementOwed.js` (the loaded
world's carve under its records, below) are pure. The layout's modules are worker-safe (`world/` and `formats/` alone).

## Identity: a place and a building key

A building is still known by its place's map id and a building key. Sixteen account tables, the relay's interior rooms,
deeds, recall anchors and quest sites key on that pair, so a new building takes a key the old law already accepts.

| Band | Keys | Who mints |
|---|---|---|
| RMB | under `RMB_KEY_LIMIT` (`0x80000`), and `BUILDING_KEY_0` | `makeBuildingKey`, from a block and a record |
| Minted | `MINTED_KEY_MIN` (`0x800000`) to `MINTED_KEY_MAX` (`0xFFFFFF`) | the key ledger, for an anchor |
| Neither | the rest (the merchant yards' `YARD_KEY_BASE` among them) | refused as a building's key |

`keyBandOf` names a key's band. `rmbPartsOfKey` decodes an RMB key and answers null for a minted one, so no minted key
is ever read as a block cell. `RMB_KEY_LIMIT` is the same edge as `imperialHomes.js` `FABRIC_HOME_KEY_MIN`, and a pin
holds the two equal. The Imperial City fabric's plot keys are hashes that reach into the minted band, so the Imperial
City cannot mint until its homes take ledger keys.

### The key ledger

A new building's key is kept, never derived from its geometry: a generator change would otherwise give every building a
new key and orphan what players own. `settlementIds.js` `reconcileBuildingIds` gives a plan's new buildings their keys.
An anchor (the generator's stable name for a plot, such as `c1.4.p2`) keeps its key. A new anchor takes the ledger's
next key. An anchor that is gone retires its key, and the next key only goes up, so a retired key is never minted again.
Legacy buildings pass through untouched. `ledgerProblems` refuses a ledger that lies about what it minted.

The ledger's conflicts: `protected-removed` (a protected key would retire), `protected-moved` (a protected building's
pad, point, yaw, lift or footprint changed), `protected-retyped` (a protected home would become another kind of
building or lose its private access), `anchor-dup`, `keys-spent` and `ledger`.

A grown town ships no ledger. `anchorLedger` hashes each anchor with its place into the minted band, so every client
mints the same keys and a plot added or dropped moves no other key. Two anchors on one hash (about one town in 5,000)
probe forward in sorted order, so the later one's key depends on the earlier; `protectedGone` refuses a protected key
that changes hands.

## The plan

`settlementContract.js` holds the plan's shape and its check.

| Field | What it holds |
|---|---|
| `contract` | `SETTLEMENT_CONTRACT_VERSION` (1). A reader refuses another. |
| `place` | The registry's map id (`worldPlaces.js`): the settlement's identity in every province. |
| `source` | `legacy`, `procedural` or `authored`; each building carries its own as well. |
| `generator`, `revision` | The generator's id, version and seed (null for legacy and authored), and the published revision. |
| `origin` | A world pixel (bounded by `worldPixelOk`) and metres east and north of its south-west corner. |
| `footprint` | A ring of points in metres: any shape, not a grid. |
| `pads`, `links`, `gates` | The ground: flat pads at heights over the datum, the ways between them, and where the roads come in. |
| `streets`, `districts`, `plots` | Streets by rank (main, side, alley, path) on one pad each; districts by purpose; a building's ground or open land. |
| `features` | A closed set of kinds (`FEATURE_KINDS`: a well, a market, a tree, a garden, a wall, a dock and others), each on its pad or in the footprint. |
| `buildings` | Key, anchor, pad, point, yaw, lift, footprint, storeys, exterior and interior assets, doors, type, faction, quality, name seed, access. |

Heights are pads. A pad is flat and pads do not cross each other's rims, but one may stand wholly inside another (a
raised square, a keep's mound), and the smaller is the ground where it stands (`padAt`). A pad's `base` is `cut` (the
terrain is cut and filled to it) or `raised` (a deck on posts). A building stands on one pad with its whole footprint,
so it cannot float or sink. A sloped street is a ramp between pads, never a sloped pad. `groundAt` answers the pad and
height under a point; `floorOf` is a building's pad height plus its lift.

### What the check refuses

`validateSettlement` is pure, so the client and every tool run the same law. It answers every problem
at once, each with a code, what it names and a plain reason. A plan of another contract version is refused alone
(`contract`).

The frame and rings: `source`, `place`, `origin`, `poly`. Ids: `id-dup`. The ground: `pad` (an unknown
base), `pad-missing` (a link, plot or building on a pad the plan lacks), `pad-overlap`, `outside` (past the footprint),
`link`, `link-end` and `link-steep` (a grade step rises at most `STEP_MAX`, 0.4 m; stairs 0.75 and ramps and bridges
0.25 of their run), `gate` (a gate off its pad, or more than a step off the ground it names, its `y`: no way in). Streets: `street`, `street-off-pad`. Links also: `link-blocked` (its body over a building or a third pad).
Features: `feature`, and `feature-blocks`
(a feature's body over a building, a way between pads, its pad's rim or another pad; a tree's trunk; a wall's or a
dock's run, though a dock may leave a street).

Buildings: `transform` (no point, yaw or lift of 0 or more), `key-band` (a legacy building keeps its RMB key, a new one
is minted), `anchor`, `asset`, `access`, `off-pad`, `off-plot`, `overlap` (touching is not overlap: row houses share a
wall), `no-entrance`, `entrance` (a door with no point or facing), `entrance-off-wall`, `entrance-blocked` (no ground
within a step of the floor 0.8 m outside the door) and `unreachable` (no way from a gate to the door's pad). Geometry
is tested to 2 cm: a point and a line each rounded to the centimetre stand up to 1.4 cm apart. A legacy building with
no footprint is its record's, and its walls and doors are not read. `settlementPrint` (FNV-1a of the plan's canonical
form) is what two clients compare.

### DFU's towns as plans

`legacySettlement.js` `legacySettlementOf` turns an RMB layout and its `buildingSummaries` into a plan: one flat pad
over the grid, every building with the key the walk minted, at its block's origin plus `RMBLayout.GetBuildingData`'s
position, its record as its exterior and, where the record has a room, its interior. A house is private. `directoryOf`
reads the plan back as the game's building lists read it. On the player's own files the city of Daggerfall is 647
buildings over 64 blocks, 632 with rooms, and its clone under a Hammerfell town's id keeps every key.

## The generator

`settlementStyles.js` is the data. A style for every theatre (`THEATRE_KEYS`: the Bay and the nine provinces) gives its
storeys and roof, its walls', roof's and terraces' pictures (`ground`: sandstone in Hammerfell and Elsweyr, Nord stone in
Skyrim, moss stone in the Bay, flags in Cyrodiil), a plot's frontage and depth, the gap between neighbours (0 a terraced
row), its street and lane, its deck (Valenwood's 4 m platforms, Black Marsh's 1.4 m stilts, 0 elsewhere), its terrace
step and its temple's divine. An archetype gives its layout, centre, size, bands and sectors, gates, walls, keep, docks,
wealth, services and the feature at its heart: an oasis village, a mining settlement, a fortified mountain town, a river
trade settlement, a wetland village on decks, a plain village, a village of lanes (`lanes`), and the outskirts round a
town.

`settlementLayout.js` `layoutSettlement` lays out stages A to C from the ground (`env.heightAt`, `waterAt`). A, the
site: a fort on the highest point, an oasis round the lowest, a river town's quay on the shore. B, the cells: a ring
town wraps a square and a row town follows an arc round a hillside or along a shore, both cut in one polar frame, so one
set of cells, links and plots serves both; `auto` reads the ground (a hill a ring, a slope a row).

### The street tree

The third layout, `tree` (`settlementTree.js` `layoutStreetTree`, `dressTree`), is a branching street tree. A green at the
site's middle; a trunk street through it from gate to gate, bending a little at the green; a lane off each of the
green's two sides; lanes off the trunk, leaning forward and taking turns either side; and, with two `bands`, a narrower
lane (a twig, its style's lane wide) off some lanes. Every street is straight, with a pad down it: its paving in the
middle and a row of plots either side. A street is cut into terraces at most `CHUNK_MAX` (36 m) long, joined down its
middle.

A lane starts clear of its parent's pad, a gap as wide as its lean needs. Its link runs from its parent's street edge
across that gap to its own street. The parent keeps a window clear of plots there, and no terrace breaks inside it. A
lane is cut short where its next terrace would meet a pad, water or barred ground.

The trunk's way is published (`fix.bearing`, degrees). A new site takes a road's way, or else the slope's contour, so
the trunk stands nearly level and its lanes climb in terraces. A house's door faces its street. A gate stands at each
trunk end. The green's feature keeps clear of every way onto it (`greenSpot`). Services wanted near the square stand
beside the green, and those wanted near a gate stand on the trunk's last terrace. The outline is the hull of every pad.

C, the terraces: each cut cell's pad starts at the mean height of its dry ground, a deck at its highest ground and its style's deck, and
neighbours are pulled together until every step is climbable by its link, a step between cut terraces never past the
style's terrace. A deck never sinks within `DECK_CLEAR` (0.6 m) of its ground and moves four times as readily as cut
ground.

A link between two sectors' bands runs at the radius both streets share, as wide as their overlap less its chord's sag;
two streets that overlap less than `ALONG_LEAST` (1.5 m) take no link. A lane's link is set off the next sector at its
innermost. A grown town's first band is paved in to its core's edge, and a core's flight is short enough for its own
street.

A deck town's gate is a landing on its dry ground where at least half of it is dry, else a deck. A ring's size
scales its square and, with the ring's middle, its sectors; a keep always has room round its mound (`KEEP_ROOM`).

The layout stands what needs the ground. A fort's walls (`fortWalls`) run just outside the cells that stand, each
sector's run a hand past its outermost rim; round a taller sector they step out on the shorter side, where no cell
stands. A tower projects at every corner, its eave clear of the rim, and two flank each gate; beside a gate's lane the
step and its tower keep to the walled side, so the way out is clear. A run breaks over water
and a tower there is not built; each foot is the ground the carve leaves (`ground`, `y`), a stretch at a time where
the ground climbs past the wall. A river town's docks
(`docksOut`) run from a quay that stands out to the water and `DOCK_OUT` (8 m) past its edge; a dock that finds no
water within `DOCK_REACH` (40 m) is not built.

`settlementGen.js` `dressSettlement` dresses a layout with stages D to G: streets and lanes; plots, a frontage at a time,
each numbered by its split so a plot dropped renames none; a building on each plot big enough, its door to its street,
its storeys its own plot's draw; the services on the plots that suit them (the temple its style's divine, the fort's
keep its mound); and the features. Each district draws from its own seed (`districtSeeds`) and each plot by its cell and
number. `generateSettlement` is both parts at once. A layout passed as plain records dresses to the same plan.

The square's feature (`centreSpot`) stands at its preferred bearing and distance, else at the first spot that keeps its
body on the square, every bearing tried at each distance a metre further in and then further out, off the keep's mound and clear of every way onto it; a market's ring draws in on a small square.
A row town's heart (`rowSquare`) stands on the open plot nearest the middle of its arc, a nearer band's first, its
garden given up, its body within its plot and clear of every house and way.
A yard tree (`yardTrees`) keeps off its lane, a road through its cell (`ROAD_CLEAR`, 4 m) and every way between pads
(`TREE_CLEAR`, 1 m). None stands on a deck, nor in a walled town's outer band.

The generator reports its fit: the buildings it stood and its deepest cut. A site too wet or too steep for its archetype
answers `ok: false`. `rmbc2_gen.test.js` lays every archetype in every style on ground that suits it, and each plan
keeps the contract. `tools/settlementProbe.mjs` draws each archetype from
above, on synthetic ground or, with ARENA2, on a pixel of the Bay that suits it. Its pictures stay in `scratch/`.

The generator reads no `Math.sin`, `cos`, `atan2` or `hypot`, which may differ in their last bit between browsers.
`exactMath.js` builds them from `+`, `-`, `*`, `/` and `Math.sqrt`, which IEEE 754 rounds exactly, in a fixed order.
Golden prints in `rmbc3_exact.test.js` hold four plans bit for bit (a fort, a river town, a wetland and a street
tree); a change that moves one is a new `SETTLEMENT_GENERATOR_VERSION` (9).

## Every town grows

`townGrowth.js` `townGrowthJob` takes a city, town or village (MAPS types 0 to 2), on the Bay and past it, never a
capital over several pixels, nor a town made without RMB blocks (map id lane 0x342: a published settlement, or World
2.0's), which is whole on its own ground. `pixelBuild.js` hands it to the terrain worker as `growth`, with its theatre's style and
region (`townGrowthJob.js` `growthJobAt`); a Bay town in a desert climate takes Hammerfell's style, the Alik'r's
sandstone and flat roofs, not the Bay's thatch and timber.

The town's core keeps every block, building and key at its own height: it is
the layout's plaza, `legacy`, fixed at the town's ground, and the terrace solve never moves it. The core is the town's
own rectangle with a street round it (`coreHalf`, `CORE_CLEAR` 6 m), so a long town grows hard by its long sides. Each
link from the core starts a metre inside the town's edge that way, on its level ground.

The outskirts take the land the pixel leaves. A plot or a cell is dropped on barred ground (`growthBlocked`: the town's
ground mask, a water tile, a World of Daggerfall camp) or within `GROWTH_MARGIN` (40 m) of the pixel's edge, so the
carve meets no neighbour. A cell whose cut would pass `CUT_STEPS_MAX` terraces is dropped. A link the solve leaves too steep (a deck
held over its ground beside a core that never moves) loses its outer end. What then no longer reaches the core goes.
A city takes four bands, a town or village three, at 0.7 density with 40% of plots left open. A town whose own
ground fills its pixel, or leaves no open plot beside its roads, grows none: about one in a hundred of the Bay's.

A grown town's open plots are its gardens, but not all of them (`settlementGen.js` `openGround`). By each road in, its
innermost open plot with the room, on either side, takes a well or a wayside shrine facing its road, by its road's draw. The largest open plot left
that fits takes a small market, its stalls on a ring of 3 to 5 m. Only an open plot is taken, so no building, key or
street moves.

### Along its roads

A town grows along its roads, never round itself (`settlementRibbon.js` `layoutRibbon`). `roadsOut` reads the bearings
the town's roads leave by: each run of path tiles met past the core's edge all round is one road, at its middle. It
reads the roads as painted (`led`), so a way laid on into the town is never one more road.

`traceRoad` follows each road's own tiles out from the core's edge, a step at a time, to where it ends, leaves the
pixel or runs 300 m (`RIBBON.length`). Its line is smoothed, and each point's half width is its run of tiles read
square to that line: a lane's 3.2 m at least and a tile and a half, 9.6 m, at most (`RIBBON.halfMost`; most of the Bay's
roads are two tiles wide), so a run read along the town's edge or across a fork is never taken for the road. Houses
then stand along both its sides in slots, each slot's frontage its own draw, so a slot a barrier drops renames none
after it. A plot is laid by the road's half at its gate, so its gate meets the road and a wider stretch at one end lies
in its front yard.

Each plot fronts its road, its front a 1.5 m verge past the road's half width (its run's half and 0.4 m), with its own
gate on the road, and the road is its street: a grown town lays no street of its own to end in a field. A plot is kept
where it stands within the pixel, overlaps no pad, and its ground is open: no town ground, water or camp under its rim
(read every 1.5 m) or inside it (every 3 m), and no road under its back corners, its middle or its face past its
first 3 m (read every 1.5 m, and across its house's width every 0.25 m out to 4.5 m, the face's first row). That front
yard, its front corners in it, is where its own road's tile steps reach.

Its pad meets its road (`roadTop`). It stands no lower than the road's edge along its front, nor than any road within a
terrain cell of its rim, so no road rises over its yard. It stands within a step (`STEP_MAX`) of the road straight out
from its gate, and the gate names that ground (`y`). A plot is not laid where those roads climb more than a step past
its gate, nor where any corner of it stands further off its pad than its style's terrace step: a yard is one terrace.

A side looks up to 120 m along its road for its first open ground, takes about two plots a band (fewer by its draw),
and ends two slots past its last.

A plot is sized from its house (`plotFromHouse`), so every style's houses fit: its frontage the style's draw, never
less than a 5 m house and the gaps either side; its depth the house's set back (1.6 to 3.4 m), the house's depth (the
style's) and behind it the style's reserve, or room for a yard tree where one is drawn. Where its own road's tiles step
into its front yard, its house stands back past them, its wall 0.25 m clear (`RIBBON.wallClear`), so no wall stands on
a road tile. Its door faces the road, and a yard tree stands behind about half the houses. A town no road reaches (35
villages and hamlets of the Bay) keeps a thin, broken belt of sectors round its core (`coreEdge`, `roadReach`).

A house's prestige (its type, its storeys and its quality) is its own plot's: its slot against its town's planned slots
a side (`RIBBON.perBand` a band), so a plot dropped changes no other house. The first plot by the core on each side of a
road, and a plot on a corner where another road runs beside it, stand a larger house (House2), a storey taller.

A town grows only on a pixel built with its roads (`terrainGen.js`): one built before the network lands stands its core
alone, and the rebuild the network's landing makes stands its outskirts, so no plan laid without its roads ever stands
houses under keys its roads' plan gives others. Online, a grown town's house is sold only where this client's roads are
the room's, Basic Roads': a client left on the port's own network stands other outskirts (`townGrowth.js`
`isGrownBuilding`, the host's `homeTownsMissing`). A published settlement's plan reads no road, so its houses are never
held back.

Past the Bay a town's roads are the regions' layers, and they land one region at a time, after the Bay's network. A
town there grows only once every region that may lay a road on its pixel or a corner of it has landed; by the Bay's
edge it waits for the crossings' joins too (`townGrowthJob.js` `growthJobKnown`). A pixel built while it waited is built
again as they land (`growthReadyAt`, read by `tamrielSweepsHost.js`). The roads host marks a region laid before its
layer's own word goes out, so the pixels that word asks of read it as laid.

## The ground

The terrain's vertices are 6.4 m apart, coarser than a street, so a pad is drawn and walked as its own paving or deck,
and the terrain sits under it. `settlementGround.js` `carveSettlementGround` holds each vertex under every cut pad
its four quads meet (`PAD_HOLD`, a cell either way), so no triangle rises through a terrace. A pad none of them meets
leaves the vertex to the nearest terrace's carve, so ground beside an upper terrace is not cut down to a lower one's,
and no tall face stands open to the land. The carve eases back to the land over `GROUND_EASE` (28 m).

A raised pad and a legacy pad ask nothing of the ground. Off every pad the carve never raises ground the
generator calls water (under the sea's line and `SEA_SHORE`, 0.5 m, over it, the kernel's clamped sea floor among it, or a
river's channel or a lake), so a quay meets its harbour's or its river's water.

A grown town's carve keeps its core and its town's own ground (`townGrowth.js` `keep`): a sample is kept when any of
the four tiles round it is the town's. Past the core, a town sample an outskirts pad holds under its paving
(`padHoldsAt`) is carved to that pad like any other, so no town tile rises through a yard. A road's sample is kept
wherever no outskirts pad stands over it: its plots meet the road, so the carve never terraces it. A first band's apron meets
the core's edge, so the town's drop to it falls on the street inside that edge. The ground print reads every sample
one past the town's rect (`GrownRim`), so a change there moves `GROUND_LAW`.

The terrain worker lays the settlement out and the main thread dresses it. On a pixel no location holds and a published
settlement does, `settlementStand.js` `standSettlementGround` lays it out on the pixel's land with no road cut into it
(`bare`), so no network setting moves its plan, and carves it into the ground as it is. On a town's pixel
`standTownGrowth` does the same with the town's rect, its roads' tiles, camps and water. Each hands back its layout, its
trees' clearing and `moved`, what the carve moved each sample. `pixelBuild.js` puts it on the built entry. A grown
town's clearing (`townGrowth.js` `growthClearing`) is its rect and its outskirts' as one box, its shape the town's own
tiles and its pads' corners, so the woods, the herbs and the ore keep `NATURE_CLEARANCE` off what stands and grow in
between its roads.

Past the Bay, with the Landforms row on, the landforms carve Cyrodiil's rivers and lakes into the land
(`tamrielWaters.js`). The kernel hands a settlement its pixel's share of them (`settlementStand.js` `pixelWaters`, from
`carvedWaterAt`): the same water the tiles paint, the trace's sea left to the heights. The layout reads them as water
beside the sea, so a river town lines a bank and runs its docks out over the channel, and a town's outskirts keep off
one. The carve leaves a channel's bed off its pads. With the row off no river is carved, so none is water.

On the Bay the water is the tiles' (`settlementStand.js` `tileWaters`): the sea, a lake, and the rivers and streams
Basic Roads' painter lays. A grown town's carve keeps off them, and every corner of a water tile keeps its bed. On the
online ground, 57 grown Bay towns beside Basic Roads' rivers raise no water tile's corner.

Where a World 2.0 region holds the ground, its rivers and lakes are water too (`gen2Ground.js` `gen2WaterAt`, the law
its paint lays them by), so a settlement or a town's outskirts in a region keeps off them as off a carved river; the
landforms' own stand down where a region holds half the ground or more.

### No record carries the carve

A record's height is kept on the ground as it stood before any settlement's carve. The frame host takes the carve's
move under a record off as it writes it (`groundFrameHost.js` `groundFrameHeight`), and puts its pixel's build's move
back on as it re-stands it (`padsMovedAt`). The move differs between the Landforms rows, because each row lays its
town out on its own ground, so a save made with the row on reads right with it off, and the other way. The record
frame's law stays 5 (`terrainSampler.js` `GROUND_FRAME_LAW`): a save reads alike on a build without settlements, where
no carve stands.

The move is always its pixel's build's own `moved` (`settlementMovedAt`): no other thread can lay a town's outskirts as
the kernel lays them, with its roads, camps and tiles. A pixel streamed out keeps its last build's move, cropped to the
samples it moved (`settlementOwed.js` `keepCarve`), for the records still on it. A load keeps that only for a pixel
built through it (`padsOwedFrom`). A load inside the same dungeon stands no outdoors again, so it leaves the ledger and
the outdoors' records as they stand (`restorePlayer`'s `outdoors: false`).

A record that re-stands on a settlement's pixel never built stands without the move, and its pixel is owed (a published
settlement's pixel, or a town's that grows). A save never owes: whatever stands without the move is written without it.
A pixel's first build pays the debt: `pixelBuild.js` rides every record on the pixel by the build's own move, through
`rideGround` (the piles, torches, camps and bodies; the living walk on the ground as it is). A rebuild within one load
pays without riding, its own ride carrying what lies there; ground kept from a build before a load is no record's, and
rides nothing (`owedEpoch`). The move is read as the ground is drawn, the two triangles of each quad. Every height a
save, an anchor, a ship's deck or a cached scene carries is stood again, the row off too.

## Standing in the world

`settlementModels.js` makes a dressed settlement into models. `groundModel` paves each cut pad at its height in its
style's ground, with a retaining wall down its rim, paves each street's band over it, and decks each raised pad on a
post at every third corner, down past its lowest ground. A yard (a pad whose top is its land) stands a wall only where
its `rim` is `wall`, more than a metre off its land: a graded yard's edge is the land's own.

A link is drawn where it is walked: from its higher pad's rim, where it leaves that pad, back onto its lower pad by its
rise at its kind's pitch (`flightOf`, `flightRun`), so it tops out level with the terrace and no ledge stands at the
edge. A stair is drawn as its steps (`flight`), each riser at most `FLIGHT_STEP` (0.18 m), well under the walker's 0.5 m
step; a ramp and a grade are paved slopes and a bridge a planked one across its canal, each skirted down its sides.

A cut pad's yard is the land's own ground. `yardMesh` lays each dry cut pad at its own height, and the ground model
draws no paving under it (`bare`), so nothing lies coplanar with it. Its street is paved 6 cm over it (`STREET_LIFT`).
The host draws the yards in the ground's pass, right after their pixel, with that pixel's tile array, tilemap, ecotone
and snow (`settlementHost.js` `drawYards`). So a yard wears the climate, the land's dress, the season and a ground mod
as the land round the town does. A pad on its pixel's water keeps its paving, a quay's. The collider files the yards as
the pads' floor.

Where the enhanced ground draws roads by their lines (`Roads.md`), a settlement's streets on its dry cut
pads are stamped into its pixel's lines (`roadLine.js` `stampStreets`): each stretch a capsule at its width, a street of
4 m or more the paving's and a narrower lane the dirt's, drawn no narrower than 3.6 m. A village has no cobbles
(`settlementStyles.js` `cobbledIn`: a city or a town paves; a village and smaller do not): its streets are the dirt's,
and in the classic skin its street quads are packed earth (`CAPITAL_ART.earth`). The terrain draws them on the
yards with their own soft edge, and the ground model lays no street quad. The classic skin keeps the quads. The pixel's
texture takes the streets on the yards' first draw.

A lift parts two surfaces only while the depth buffer's step is finer than it: 6 cm holds to about 450 m, and a town is
drawn out to the far plane. So the ground model is drawn four depth steps toward the eye and the yards two
(`GROUND_DEPTH_STEPS`, `YARD_DEPTH_STEPS`, polygon offset), and a street wins over its yard and a yard over the carved
ground at every range. A settlement's pixel draws its ground at full resolution however far it stands
(`fullResGround`, read by the world's `strideFor`): the far ring's every-fourth-sample grid would stand up to 3 m over
its pads.

A street's band reaches past a bend no further than the stretch it meets, so it ends on its pad. A link between pads of one level is paved a street's lift
over them; between two decks it is planks on posts.

`buildingPiece` stands a building with the Imperial City fabric's mesher (`buildPlot`), its door the fabric's door
model turned to its street.

A building's look is its own within its style's (`buildingLook`, drawn from its key): its wall and roof
from the style's palette (its own on 60 of a hundred, `LOOK_OWN`), its pitch between the style's bounds, a hipped roof
on the style's share, and on an upper storey a ledge and a balcony or two. The look moves no plan, key or door. `buildingInterior` is its rooms
(`fabricBuildingInterior`, cached under its place, key, kind and footprint: `interiorCacheKey`). `buildingRecord` is what its
door hands the game. Model ids run from `SETTLEMENT_MODEL_BASE` (7,600,000), 4,096 a run. Every settlement standing takes
a run from a free list of `SETTLEMENT_SLOTS` (512) (`takeSlot`), and gives it back when taken down (`releaseSlot`). The
last run ends under World 2.0's lane (`SETTLE2_SHELL_MODEL`, 10,000,000): both are model families, and the first
registered would own an id both claimed.

`settlementFeatures.js` `featuresModel` stands every feature but a tree as one model in its style's stone and timber,
each on the ground under it: a well (a kerb round water, two posts and a little roof), a fountain, a bronze statue on
its plinth facing its own way (`yaw`, a wayside shrine's toward its road) or else the way in, a market's five stalls round its heart, a fort's walls (sunk 3 m and crenellated) and
round towers, a river town's docks, and a garden's fence round its plot with planted beds. An authored plan may add a
field's rows and a fence's rails. The host draws it with the ground and files it in the same collider bucket. Its id is
the run's last (`featuresModelId`). `settlementLimits.js` holds every feature's reach, which the generator keeps clear
and the contract checks.

A settlement's yard trees are the pixel's own nature. `settlementTreeFlats` hands the kernel a tree at each of the
dressing's points (`yardTrees`), on its pad's top, of a species the pixel already grows (`liveTreesOf`: the live trees
the kernel laid there, a zone's with its archive, never a dead one; none laid, the climate's live trees, else
`YARD_TREE_FALLBACK`). So the seasons, the wind, the low-poly trees and the axe treat it as they treat the woods
around it.

`scenes/settlementHost.js` is the streaming world's pool, on the yards' shape. It dresses each built pixel's layout,
asks the pipeline for the meshes through a place hold, draws them at the pixel's translation, files the ground, the
features and the buildings in one collider bucket, and hands each door to the modes with its
record and its rooms (a `dfBlock` of its own, never a BLOCKS.BSA record). A pixel built again in place swaps its entry
with no frame between: the same plan files its yards on the new entry and stamps its streets into the new entry's road
lines, its texture written again on its next draw; another plan is taken down and stood again.
Taking a settlement down lets go of its models, the model family's kept copies too (`forgetFamilyModel`), so a run's
ids come back built from the new plan.

Each model is drawn through its built pixel's climate table (`askSeason`), asked once a table, so its roofs and the
faces turned up wear the snow in winter (`world/portWinter.js`). Its ground and features are built with tops (the mesh
builder's `tops`, `facePicture`): a ground's stone on a face turned up in its top record, its rims and risers in their
own.

The host stands at most one settlement a frame (`STANDS_PER_FRAME`). The limit counts towns, not their size: a stand
(the dressing and every building's mesh) is one frame's work on the main thread, about 40 ms for a grown town of 30
houses and over 100 ms for one of 50 (synthetic towns in Node, `standSettlement`). So a big town's arrival can hitch a
frame. Its collider and its doors need every piece the frame it stands, so its meshes are not yet spread over frames.

It files a collider once, riding the floating
frame as a pixel's own buckets do, and holds it back while feet stand inside a building or a solid feature
(`featureSolids`). Each piece is culled on its own box by the street's view test. It moves its doors' generation
(`doorsGen`) as a settlement stands or goes, so the street's door picks see it at once; a plan whose stand throws
gives its run back and is not tried again. It dresses unchecked: a published
plan is held to the contract when it is published, and a grown town by `rmbc6_organic.test.js`'s corpus.

A generated house is a home as a block's is: `homeCandidate` and `homePurchasable` take its record, `homeOnlinePrice`
prices it by its own ground and its town's size (`townBlocks`), and its door asks its town's homes when hovered. The
host files each house's yard frame on its pixel's `homeFrames` (`fileHomeFrames`). `pixelBuild.js` names a settlement
pixel's homes by its place and its province's region (`settlementHomeTown`, `settlementHomeRegion`). A listing's cell, a
yard's cell and the arena's all take a minted key without decoding a block from it. No quest stands in a generated
house.

The spawn law (`spawnGroundPlace.js` `spawnAt`) keeps a published settlement's pixel from the online dungeon roll, and
the build asks no rolled place there (the countryside, a lair, a spawn: `spawnStandHost.js` `_locationToBuild`, the
places host's `standAt`), whatever a region's ground would roll, so the Overworld and the ground never shape it for a
dungeon that does not stand. `buildingDataForDoor` answers a door with no location pixel by a copy of the record it
carries. `tools/settlementWorldProbe.mjs` waits for the picture's trace to fit the Bay, jumps to a published settlement
in the running game, shoots it and walks through a door; `tools/townGrowthProbe.mjs` shoots a grown town.

## The published settlements

`settlements.json` publishes ten settlements, one in each province past the Bay and a tenth: Corvel Keep (High Rock, a fort), Sahr
Waters (Hammerfell, an oasis), Kolvar's Cut (Skyrim, a mine), Velas Rest (Morrowind), Aleth Quay (the Summerset Isles, a river town),
Thorn Canopy (Valenwood, on decks), Tasha's Bend (Elsweyr), Hatchwater (Black Marsh, on stilts), Corrol Ford
(Cyrodiil, a river town on the White Rose) and Hrolfsfork (Skyrim, a village of lanes, the street tree's own). `tools/settlementSites.mjs` searched each on the player's own files: the
province's land, no Arena town, capital, countryside place or lair on its pixel or beside it, and a fit that is `ok`. A
river town searches a river's bank where its province has carved rivers, and a coast elsewhere. `--only` lays some rows
again and keeps every other as written.

A target's `frame` lays it on that frame. Velas Rest, Thorn Canopy, Tasha's Bend and Hatchwater stand on a street
tree's trunk, so only the fort and the oasis stand round a ring, and the river towns and the mine stand in rows.

A row publishes its inputs alone, never its heights: the ground past the Bay is traced from the player's own map
picture, so each client lays the settlement out on its own ground. A row fixes the structure its ground chose (layout,
centre, the way its shore lies) and its key ledger, so every client lays the same cells. A published shore keeps its way
and reads its distance from the ground. `settlementPlaces.js` sets each row's pixel from its picture point under the fit
now; none stands on the Bay, and a location on the pixel always wins.

Their map ids are their own lane, `SETTLEMENT_LANE` (`0x342`), its lower half: an ordinal stays under
`SETTLEMENT_ORDINAL_LIMIT` (0x40000), and World 2.0's towns take the upper half, so no two share an id.
`tamrielPlacesHost.js` registers them after the places past the Bay and before World 2.0's towns, so on a pixel both
claim the settlement stands and the town does not.

## Publication and protected property

A door's room is keyed by its place and building key, so the plans ride the ground's law: `tools/groundPrint.mjs` reads
Sahr Waters' dressed plan and a grown village's (`Plans`), on a pixel the synthetic network's road crosses, and a change
that moves a door's key fails `fb1017f_groundgate.test.js` until `GROUND_LAW` moves. `GROUND_LAW` is 6 and the relay
`world309`: the relay refuses a ground room's hello from the old ground while `groundGate` is on, so the site deploys
before the relay.

Protected property blocks a plan. `settlementPublish.js` `protectedOfTown` reads a town's protected keys from the
account service's `/v1/homes/town` answer (every home's and hall's key). `revisionConflicts` checks a published row's
revision through its ledger. `protectedGone` names a grown town's protected minted key that its new plan no longer
holds, or holds for another anchor, kind, access or stand. `tools/settlementRevise.mjs` lays every published row and
every grown town a protected key names on the player's ground and exits 1 on a refusal or a row that no longer fits;
`--dump` and `--published` carry the plans across a generator change, and `--write` records the published ledgers.

The tool stands those plans on the ground the room stands online (`tools/lib/onlineGround.mjs`). That ground has Basic
Roads with its rivers and smoothing, both town packs, the jungle, the boot's repairs to the files, and the landforms'
tables. The places host lays the roads past the Bay, and a town there waits for its regions as in the game. Every field
the world host posts in a pixel's job is answered in `ONLINE_JOB_FIELDS`, so a new kernel input fails
`onlineground.test.js` until the ground takes it. `tools/onlineGroundProbe.mjs` compares the tool's plans with the
browser's, building by building.

## The editor's seam

`settlementEditor.js` is what the world editor asks. `editSettlementRow` changes a row's controls within `PARAM_BOUNDS`
(size, density, bands, sectors and the share left open) and fixes its structure (`ring` or `row`, a centre, a shore, or
`tree` on its trunk's bearing, degrees in [0, 360)), or refuses the patch whole. `regenerateDistrict` dresses one district from a seed of its own, and every other district keeps
its buildings, keys, kinds, access and heights. A service keeps the plot it was published on while that plot stands;
one whose plot is gone takes a plot drawn afresh (a new anchor, or one in a district drawn again) before another
district's house. `planDiff` names what was added, removed, moved and retyped.

## THE FOUR HOSTS

`scenes/world.js` WIRED: the host built, framed, drawn and dropped, its doors in `doorTargets`, its records answered by
`buildingDataForDoor`, and its purchase gate `homeTownsMissing` (`townGrowth.js` `grownHomeWaits`). `scenes/worldModes.js`
WIRED through those seams: a settlement's door opens its rooms as a block's door does, and each home bought hands its
building to the gate. `scenes/exterior.js` FLAGGED: the fixed-city bench streams no pixel, so it stands no settlement.
`scenes/dungeonContext.js` FLAGGED: a dungeon stands no street (a player restored there is restored indoors).

## The whole of Tamriel

A plan is keyed by its place's map id from the registry, and its origin is bounded by `worldPixelOk`. A grown town
reads its own location's MAPS row (`townGrowthJob`); a published settlement reads none. The generator has a style for every theatre. Every city, town and village grows where its pixel leaves it room, the Bay's and every
province's alike. The published settlements stand one in each province; the Bay's ground is left to DFU's places.
The pins hold cases past the Bay: Hammerfell's in the contract, the stand, the ledger, the publication and the editor;
Hammerfell and Valenwood towns on a pixel past the Bay in the growth, and towns in High Rock's and Skyrim's styles
on the Bay's; Daggerfall's city cloned under a
Hammerfell id in the corpus.

## Pins

`test/world/settlement/`: `rmbc1_contract.test.js`, `rmbc1_ids.test.js`, `rmbc1_legacy.test.js`,
`rmbc1_legacy_corpus.test.js` (on ARENA2), `rmbc2_contract.test.js`, `rmbc2_gen.test.js`, `rmbc2_tree.test.js`,
`rmbc3_exact.test.js`, `rmbc3_ground.test.js`, `rmbc3_owed.test.js`, `rmbc3_rivers.test.js`, `rmbc4_features.test.js`, `rmbc4_stand.test.js`, `rmbc6_growth.test.js`, `rmbc6_organic.test.js`, `rmbc7_publish.test.js`,
`rmbc8_homes.test.js` and `rmbc9_editor.test.js`; the spawn guard in `spawnworld.test.js`. `rmbc_wg2_together.test.js`
holds them beside World 2.0's towns: the model lanes, map id lane 0x342, the registry's order and a region's water.
Their mutants are in `tools/mutants/rmbc*.json` (nine lists); `node tools/mutate.mjs tools/mutants/rmbc*.json` runs them.
