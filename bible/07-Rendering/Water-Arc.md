# Enhanced Water

Enhanced water replaces Daggerfall's flat, painted water tile with translucent water on the enhanced skin: a moving sheet
with weather-driven swell, a carved bed under it, depth that swallows light, Fresnel reflection of the sky, foam on the
shore, ripples from swimmers and boats, and a sea that reaches the horizon. The player sees it in rivers, ponds, moats
and the sea. The classic skin keeps DFU's flat tile. Where the water is for gameplay (feet, swimming, fishing, paths,
boats) does not change.

## How it works

### What Daggerfall draws

Water is record 0 of the terrain tileset, written by every producer of the 128x128 tilemap: the ocean by height
(`src/world/terrain/terrainTiles.js` `generateTileData`), shores by marching squares, rivers by the road painter, and a
town's ponds and moats by the RMB's ground tiles. The terrain pass draws it opaque and unmoving.

### The enhanced water (`src/render/waterSurface.js`)

- **The level** (`src/world/water/waterLevel.js`, `src/world/water/streamLevels.js`). The tiles only mark where water
  is: each grid vertex gets the share of the tiles meeting it that call that corner water (`waterVotes`, the draw's
  table; a tile Deep Waters' cap clipped is the open sea, water at every corner). A marked vertex takes its body's level: World 2.0's surface, Cyrodiil's river or lake level, the sea's 34
  where the ground stands at its clamp, else its uncarved ground (a town's pond, a Bay river). A dry vertex beside the
  water borrows its neighbours' mean, never above its own ground. The sheet is its own mesh at that level
  (`waterSheet`), four triangles about each quad's centre, so water one tile wide keeps a middle. It is built with the
  bed on the terrain worker. No water tile art is drawn.
- **The bed** (`src/world/water/waterBed.js`). A grid vertex is wet when every tile meeting it calls that corner water.
  Its distance to the bank (a 3-4 chamfer) sets its depth, a smoothstep to `BED_DEPTH` (4) over `BED_RAMP` (19.2). The
  ground is carved only past one cell from the bank (`SHELF_CHAMFER`), to min(ground, level - carve): never raised, and
  World 2.0's deeper floors are left alone. The bed is drawn only; `heightAt` and the feet read the uncarved samples.
  Water with no bed under it (no vertex deeper than its ground, none by the clip) shades at `NO_BED_DEPTH` (1.2), a
  pond's tint rather than a film of foam.
- **The bed's face** (`src/render/waterBedGlsl.js`). Under the enhanced water a ground water texel takes the climate's
  dirt darkened to silt, on the sheet's own smoothed line (below): a dry tile the line calls wet is silted, a whole water
  tile's art is silt whole, and a shore transition's two kinds meet on the same line (`groundEdgeGlsl.js` `shoreGlsl`).
  A shore record's painted water outside the sheet goes under the silt too, and the fringe beyond is wet mud
  (`src/world/puddleMask.js` `shoreWaterColours`, `SHORE_DRY_RATIO`).
- **The swell.** Three wave trains about the wind, at deep water's speed, their height the wind's from `SWELL_CALM`
  (0.05) to `SWELL_GALE` (0.34). The heave grows with the depth over the ground alone, so a trough never dips under
  it; the slope grows over Deep Waters' clip too. Over the clip, where the ground is uncarved at the sea and the cap
  keeps some of it, and on the mod's open sea, the swell is slope only. `swellAt` is the same sum on the CPU.
- **The body.** Beer-Lambert absorption (`WATER_ABSORB` 0.55, 0.30, 0.22 a unit), replaced by the water's own colour
  (the climate's water texel's mean) lit by the ground's light. On the lighting lane the frame's colour and depth are
  copied once a frame before the first water draw (`AirPass.snapshotUnderWater`), so the water refracts what lies under
  it. Only the part of the frame the water can read is copied (`waterRowsReach`, `Performance-Exterior.md`). On the
  classic lane the blend does the same sum. Schlick Fresnel over the sky (capped at 0.85), glints of sun,
  moon and lamps, the fog.
- **The shore is a curve, never a tile's edge.** Where the plane runs on over ground no higher than it, a cut field from
  the votes ends it, with the coast's wander. The field is smoothed (`shoreMap`): laid on a lattice of half tiles,
  blurred by `SHORE_SIGMA` (0.6 tile) and held within `SHORE_HOLD` (0.7) of itself, so a stream or a pool a tile wide
  keeps its heart. Where the blur would take a tile, it is held: a dry tile the plane runs on over (a causeway) stays
  dry at its centre, away from the cap's coast, and a channel the cap clipped a tile wide stays sea down its spine. A
  near sheet carries its fields as an RGBA8 texture read bilinear (`WATER_SHORE_UNIT`): the cut, the bed's own water,
  the clip's share spread a tile (`OPEN_SIGMA`), and the bank's rise.
- **A law's water ends on its own edge** (`streamShoreAt`, `lawShore`). Cyrodiil's rivers and lakes and World 2.0's
  stand on banks flat at their level, so the tiles' votes drew their shore as a staircase. Where a law's water reaches,
  the cut and the bed's own water are the distance from its edge instead - a channel's half width, a lake's ring, a
  region's lake by its ground under the level over the slope - so the shore is the law's curve. A tile the paint left
  dry inside it (a ford, a town's rect) keeps its votes. The ground is not moved: the feet and the drawn ground agree.
- **A bank is rounded.** Where a plane meets rising ground the depth test would cut the sheet on the ground's own
  triangles, kinked on their diagonal. The bank's rise - how far the drawn ground stands over the plane, smoothed by
  `RISE_SIGMA` (0.35 tile) - fades the water out over `RISE_FADE` (0.025 to 0.065), short of `WATER_LIFT`, so it ends
  on that curve a fraction of a tile inside the triangles' line. Finer drawn ground would part from the walked one
  (`heightAt`). The water also fades in over `SHORE_MEET` (0.06) of depth behind it.
- **Foam and breakers.** Foam lies over the shallow band (`FOAM_DEPTH` 0.22), its edge riding the swell up the bank
  (`FOAM_RUNUP`), cut into lace by drifting noise; steep crests whiten in a strong wind. Come Sail Away's sprite breakers
  stand down under the enhanced water.
- **The ripples** (`src/world/water/waterRipples.js`). A damped wave equation (`RIPPLE_DAMPING` 0.975) on a 96-cell grid
  48 units round the camera at 30 Hz, stirred by the player and every boat afloat. Uploaded only when it moved.
- **The open sea.** A coastal pixel's sea is its near sheet's, to the coast. Over Deep Waters' clip the sheet swells
  whole. With the frame's copy it reads the mod's floor through the water as the mod's own sheet does; without one it
  stands at the open sea's depth (`OPEN_PATH`), faded in by the clip's smoothed share just short of where the ground is
  cut (`OFFSHORE_RAMP`), so the coast's shallows keep their sand and foam. The water at the sea's level
  wears the mod's Top Color, as Iliac Puddle No More's own sheets and the far ring's sea do. Those sheets are drawn by
  the same program from above where no near sheet stands (a hidden pure-ocean pixel), at the near sheets' height
  (`WATER_LIFT` over the sea), so their seams meet; from under the sea, the mod's underside, and the near sheet over the
  clip stands down.
- **The cap's coast is a curve** (`COAST_EDGE`). By the clip, at the sea's level, the sea ends where the clip's
  smoothed share stands at a half, not on the votes. The ground the cap cuts is cut where that share passes
  `COAST_CUT.share` (0.75, with the wander) and the sea stands whole over it (`COAST_CUT.deep`, and no bank's rise
  fading it). The drop to the mod's floor is a curve too, and between it and the sea's edge lies a shallow band, where
  the foam laces. The line rounds over a tile the cap kept or clipped alone; a strait one or two tiles wide keeps its
  water over kept ground. A kept point with no kept tile beside it wears the nearest two out.
- **The horizon.** One haze law for every surface past the streamed grid's fog (`src/render/horizonHaze.js`
  `HORIZON_HAZE_GLSL`): the world fog's ramp capped at the far ring's hold. The streamed sea holds it too, and the far
  ring's sea shares the water's own look (`SEA_LOOK_GLSL`), so the sea runs on continuously to the horizon. Ring cells
  inside the streamed rect fill the sea past the world's far plane, only those the eye can see.
- **The coast** (`src/world/terrain/groundEdge.js`, `src/render/groundEdgeGlsl.js`). A transition tile draws its two
  kinds' base records at a share moved by a three-octave wander, so shores have no straight tile edges; Deep Waters' sea
  is cut on a wandering line instead of whole tiles, on the water's own line where the sheet stands.
  `?coastedges=off` restores the tile edges.
- **A block's puddles and ponds are dry** (`src/world/puddleDry.js`). Each patch of a block's water (its 4-connected
  wet tiles, a pond's shore ring with it) takes one ground: the byte most of its border stands on, the land's own
  whole ground first (a path crossing a marsh never paves it), the paving with none, then an edge's art. A pond ringed
  by edges alone takes its shores' land. It runs where a block is served
  (`src/formats/blocksFile.js` `getBlock`), so every reader of the ground sees one ground, on both skins.
- **Moats, the sea and waterways stay.** A castle's block (`CAST`, `CARN`), a ruined castle's (`RUIN`), Castle
  Daggerfall's (`CUSTAA05`) and a ship's (`SHIP`) keep their ponds (`keepsWater`); its garden's (`CUSTAA04`) dries. In any block, water
  whose open heart reaches the block's edge runs on past it, a canal or a harbour (Sentinel's, Wayrest's streams),
  and stays. A puddle dries even so. On BLOCKS.BSA, 1,130 of 1,246 patches dry and 116 stay.
- **Places stand where they stood** (`groundAsPlaced`). A dried block keeps the ground it was served before its ponds
  dried: its ponds there, its puddles each its dry neighbours' most common byte. The merchant yards, the ports, the
  town fabric's plan, a wall's streets, the capitals' choice of blocks and the LeFay monument read it, so a dried pond
  moves none of them. A port's sea is the served ground's, so a pond is never read as its sea.

## Rules

- Real translucent water with proper waves and shoreline interaction, replacing the old water (Mac). The waves are
  modest and the weather's: calm lakes and rivers, a sea swell that grows in a storm.
- The new water is the enhanced skin's; the classic skin draws DFU's tile.
- Drawn only: every reader of water as play keeps DFU's line (`WATER_MASK_TABLE`): the feet, swimming, fishing,
  climbing, the townsfolk's paths, Deep Waters' swim, the boats' `WaterLevel`.
- No block ponds: a block's puddles and ponds are removed, on both skins; moats and the ships' sea stay (Mac).
- Shores blend on both edges, the water's and the beach's (the owner).
- A look is judged on shots of the real game (`tools/waterLookProbe.mjs`, `tools/waterLevelProbe.mjs`), not the lab.
- Switches: **Enhanced water** (`enhancedWater`, on by default, the player's own online; `?water=off`), takes effect
  when the world next loads; **Water quality** (`waterQuality`): Full, or Simple, which takes no frame copy and keeps no
  ripple field.

## Daggerfall Unity

DFU draws water as an opaque terrain tile, and classic palette-cycled it. Departures, enhanced skin only: the moving
sheet, bed, body and shore above; the coast's wandering blend (DFU's tiles have straight edges); and, on both skins, dry
block puddles and ponds. From Iliac Puddle No More, enhanced skin only: its top is not drawn over a coastal pixel seen
from above (the near sheet carries that sea, reading the mod's floor as its own sheet does), its Top Color tints the
near sheet's sea, and its coast is the clip's smoothed share, not the clip's tiles.

## Code and tests

- `src/render/waterSurface.js` - the water program, swell, body, foam, open sea
- `src/world/water/waterLevel.js`, `src/world/water/streamLevels.js` - the level and the sheet
- `src/world/water/waterBed.js`, `src/render/waterBedGlsl.js` - the bed and its face
- `src/world/water/waterRipples.js` - the ripple field
- `src/world/water/waterCorners.js` - the draw's corner table and `WATER_MASK_TABLE`
- `src/render/horizonHaze.js`, `src/render/farRing.js` - the horizon and the ring's sea
- `src/world/terrain/groundEdge.js`, `src/render/groundEdgeGlsl.js` - the coast
- `src/world/puddleDry.js`, `src/world/puddleMask.js` - dry puddles and ponds, shore water colours
- `test/render/waternext.test.js`, `test/world/terrain/waterbed.test.js`, `test/world/water/waterripples.test.js` - the
  surface, bed and ripples
- `test/world/water/waterlevel.test.js` - the level, the votes and the sheet
- `test/world/water/lawshore.test.js` - a law's water drawn to its own edge (Cyrodiil's with ARENA2, World 2.0's)
- `test/world/water/watershore.test.js` - the shore's smoothed fields, the bank's rise, the coast as the eye reads it
  (on the Bay and past it), the programs and the renderer
- `test/render/farsea1.test.js`, `test/world/shoresilt.test.js`, `test/world/water/bankflush.test.js`,
  `test/render/coastlook.test.js`, `test/world/puddledry.test.js`

## Open

- Past 0.85 of the fog's end the sea holds at the ring's haze while streamed land goes to solid fog, so far land can
  read as a pale flat shape against the sea. A sea that reads farther would want its own hold; that is Mac's call.
- A small pond is shallow by the bed's law and reads clear over its silt.
- World 2.0's water is drawn at its surface, but the feet and the swim still stand on its bed: moving them is a change to
  play.
- On the far ring (stride 4) a river or pond narrower than a cell gets no sheet and shows as silt.
- Where the ground rises through a plane, the water ends short of where it meets the ground (the bank's rise fades it):
  on World 2.0's steeper shores a few tenths of a tile off the law's line. A stream a tile wide reads a little narrower
  than its tiles. On the far ring (stride 4) a law's shore keeps its tiles' votes.
- A shore's smoothing holds each pixel's own edge, so a shore crossing a seam can step a fraction of a tile there.
- The far ring (stride 4) keeps its vertices' cut: its shores are a cell's polyline, seen only far off.
- With the mod's Spawn Surfaces off, the near sheet still covers the clip.
- By the cap's clip the drawn sea ends on the clip's smoothed share: a sliver of land the cap kept at the sea's height
  can lie under the water's edge, and the corner of a clipped tile poking into the land can show as sand. The swim keeps
  the mod's line.
- The lane's terrain program reads sixteen samplers with the shore's, the least every WebGL2 offers.
- The cost on a real GPU is not measured here.
