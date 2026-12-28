# Tamriel

The whole continent round the Iliac Bay, on the Bay's own grid and scale, joined to its coast. Its heights are the
lore's, from Transbot9's All Tamriel Heightmap, bent onto the coasts of ESO's 2023 map. It is drawn on the held map,
streamed as land the player walks, and shaped with its own landforms. The player meets it zooming the held map out
past the Bay and walking or sailing past the Bay's edge. Its zones are `Tamriel-Biomes.md`; its places `World-Wide.md`
and `Arena-Provinces.md`.

## How it works

- **The frame** (`src/world/tamriel/tamrielFrame.js`). A Tamriel pixel is 819.2 m, the Bay's own. The continent is
  320 x 256 map squares of 15.46 pixels, `TAMRIEL_W` x `TAMRIEL_H` (about 4947 x 3957) pixels, with the Bay at
  `BAY_ORIGIN` (map square 65.125, 79.375). `bayToTamriel` and `tamrielToBay` are the one offset; `inBay` is the Bay's
  own data's ground. Coordinates the game keeps stay what they were.
- **The lore land** (`src/world/tamriel/loreLand.js`, data `loreLandData.js`, baked by `tools/loreTamriel/`). The
  heightmap reduced to 8 cells a map square (about 1.6 km), each a height in WOODS.WLD's bytes, 0 at sea.
- **The bend** (`tools/loreTamriel/bendLoreLand.mjs`, `bendField.mjs`, `esoCoast.mjs`, `newGround.mjs`). The bake bends
  the heightmap onto the coasts of ESO's 2023 map past the Bay. `esoCoast.mjs` reads the map's land from its colours,
  its inked coast and its pale zones, and cuts the ties it draws shut (`ESO_STRAITS`). Two demons registrations follow.
  The first moves ESO's land onto the heightmap's near the Bay, since ESO sets the Bay's lands apart from Daggerfall's.
  The second bends the heightmap onto that coast. It is held inside the Bay's rectangle, pinned at the Imperial City's
  isle and Red Mountain, and never folds. The bake reads the master through the field and keeps Lake Rumare and the
  Niben. It fills other inland water and grows ground where ESO has land the heightmap lacks. It drops two isles off the
  Bay's west that twin its land (`BAY_TWINS`). The map and fields lie beside the master, outside the repository.
- **The trace** (`src/world/tamriel/loreTrace.js`). At boot the lore land is seamed to the player's own Bay
  (`loreSeam.js`): inside the Bay's rectangle the cells are the Bay's own land and heights, and over a band 8 map squares
  wide a membrane bends the lore's coast and heights to meet them. The provinces flood between border lines
  (`loreBorders.js`), and an island joins the province nearest it by sea within 12 squares. Land no province reaches
  is sea. Inside the rectangle a land cell takes its region's province: Breton regions are High Rock, Redguard ones
  Hammerfell. The game server makes the
  same trace from the same files. `?tamrieltrace=off` keeps the authored shape (`tamrielGeography.js`), offline only.
- **The authored tables** (`src/world/tamriel/tamrielGeography.js`). The cities, ranges, rivers, lakes and seas sit on
  the lore grid, placed from the lore maps: 117 cities, at most 16 a province, the Imperial City at map square (167.58,
  130.66). A lore place too small for a city (`kind`) is built as a town or a village is. The provinces' rings are the
  lore land's coast cut by the border lines, baked into `loreRingsData.js` by `tools/loreTamriel/bakeLoreRings.mjs`; a
  test holds the module to a fresh bake. Cyrodiil meets Valenwood along the Strid and Hammerfell along the Brena;
  Elsweyr's border runs two or three squares west of the Niben. The zones' seeds are on the same grid
  (`Tamriel-Biomes.md`).
- **The land law** (`src/world/tamriel/fineLandLaw.js`, read through `tamrielLand.js` `landLaw`). One law answers land,
  sea and province for every point past the Bay: signed distances from the cells' labels, made a 64-cell tile at a time
  as reads need them and read bilinear, so each cell keeps its label and coasts and borders run straight across
  diagonals. Every map line is its edge (`tamrielLines.js`). A trace with no cell labels (a test's small grid) takes
  the picture law in `tamrielLand.js`.
- **The ground** (`src/world/tamriel/tamrielGround.js`). It answers the terrain kernel's WOODS.WLD and CLIMATE.PAK
  reads for any pixel: the Bay's own on the Bay, the continent's past it. The stream builds past the Bay as on it.
- **The relief** (`src/world/tamriel/tamrielRelief.js`). The trace's seamed cells are its heights. The land rises from
  the shore over `LORE_COAST_REACH`, never under `RELIEF_FLOOR` inland. Each province's peaks are its highest land.
- **Landforms past the Bay** (`src/world/tamriel/tamrielLandforms.js`, `src/world/landforms.js` `continentLift`). The
  lift goes on past the Bay's 7-bit top under the world's ceiling. The large map stands at the Bay's own ratio, so the
  same byte stands as high either side. Oriented landform families add ridges, foothills, drumlins and gullies under
  the heightmap's grain, easing to a fixed frame where direction is weak. The ranges stand as mountains on a ridged
  field (`src/world/tamriel/tamrielRanges.js`), and Red Mountain is a cone (`Red-Mountain.md`). The far views stand the
  same ground.
- **Waters** (`src/world/tamriel/tamrielWaters.js`). Rivers and lakes across Tamriel are carved into the land. A river's
  source and mouth are where the lore maps put them; its course between is the cheapest path over the lore land's
  heights, so it runs down a valley. A river out of a lake leaves at the lake's level, and no made town stands within a
  square of a lake. Lake Rumare and the Niben are the sea's own water. The city's lake is reached through a mouth in the
  far shore (`src/world/imperialCity.js` `IMPERIAL.mouth`). Past the Bay's east end the Bjoulsae comes down from where
  High Rock, Hammerfell and Skyrim meet, in the valley beside their border, into the Bay's own channel, so that water
  runs on past the Bay's edge. A river is carved, painted and answered from the seam on; the trace's sea is named only
  past the seam's blend.
- **Places off the water.** The painted water of a lake or a river is answered by the law alone (`paintsWaterAt`), so
  a pixel's water bed reads it across the seam and a lake's bed runs on unbroken. No spawned ruin stands in a lake, or
  within half a pixel of one or of a river's channel (`carvedWaterNear`).
- **The Niben** (`src/world/tamriel/loreNiben.js`). The heightmap draws the river thinner than a cell, so the trace
  carves it to sea along `LORE_NIBEN`: a channel four cells wide, about a voyage's coarse cell, from the lake below
  the city to the Niben Bay and from the bay down to the Topal Bay. The course runs through the centres of its map
  squares, each of them sea on the trace's square grid, so the sea lanes find the river too. `LORE_WATERFRONT_ARM`
  carves an arm from under the city's south edge to the river, so the Waterfront canal is short. Ships sail up the
  Niben to the Waterfront, and its packet runs to Leyawiin. A lake is water the open sea cannot reach through
  the trace's fine cells, so a strait narrower than a square still joins the sea.
- **The causeway** (`src/world/tamriel/loreCauseway.js`). Talos Bridge crosses the city's own lake due west and lands
  at the span's edge. Past the span the heightmap draws a channel, an islet and Lake Rumare's west arm, which alone
  would leave the city's isle with no way out by land. So the trace raises the bridge's line on west to the lake's west
  shore along `LORE_CAUSEWAY`: two cells wide, at the shore's height, after the Niben's carve (`loreTrace.js`
  `loreCells`, both traces). Walks and roads from the city leave over it, then turn north round the lake for Bruma.
- **The isles** (`src/world/tamriel/loreIsles.js`). The trace raises four isles the lore names and the heightmap
  lacks: Bleakrock off Skyrim, Artaeum off Summerset, and Tempest and Horseshoe in the Strid's estuary. Each is a low
  dome as tall as the heightmap's small isles, on sea cells alone. Its province's own seed (`loreBorders.js`) floods
  only where the isle is raised, as the rings bake the land without the isles.
- **Landmarks** (`src/world/tamriel/tamrielLandmarks.js`). Named isles, peaks, the Moesring, the Spellscar, the Scar
  and the Pale Pass. A peak's name stands on its province's highest cell within `PEAK_SEEK` of its point. The seas'
  names include the Southern Sea, the Sea of Pearls, the Auridon Strait and Zafirbel Bay.
- **Harbours** (`src/world/tamriel/tamrielLand.js` `harbourWaterAt`, `src/world/tamriel/traceWater.js`). Harbour water is
  the trace's water a ship reaches from the open sea. The flood passes only fine cells of an all-water two-by-two block, four ways
  round, so a channel must be two cells wide; the water beside what it reaches is the harbour's too. A port stands
  beside harbour water (`src/world/arenaPlaces.js` `harbourSea`), and a shore capital's harbour faces it
  (`src/world/tamrielCapitals.js`). A pond, or an inlet behind a one-cell mouth, has no port: Caemwatch, Kibus, Moorham
  and Nightlake stand as towns. Alinor's lore point heads a fjord no hull can sail, so the city stands at its mouth.
- **The held map** (`src/ui/heldMap.js`, `src/ui/tamrielInk.js`). The enhanced world sheet zooms out past the Bay onto
  the continent; a hover names the province, capital or sea. In to the Bay's own scale the map letters the landmarks,
  lakes and rivers, and a hover on one names it (`src/ui/tamrielLandmarkInk.js`, read off the static tables). A place is
  inked on the pixel the world stands it on (`arenaInkCities`), so its mark, the pointer a press puts down and the
  journey agree. A port's own point can lie far out at sea or along the coast. Painted only when the view reaches past
  the Bay. When a trace lands, its lines are made in idle time (`startTracedJob`): at most `TRACED_SLICE_STEPS` steps a
  slice, and a slice ends sooner when its idle period is spent.
- **Saves from an older land** (`src/world/tamriel/landCarry.js`, `landLaw.js`, wired by
  `src/scenes/landCarryHost.js`). A save carries the land past the Bay it was made on (`land`, `LAND_LAW`); one
  with none was made on Daggerfall's traced map. Such a save is carried once, as it loads, before the character reads
  it (`carryPastLand`), so the character never holds a record the land moved. A dungeon's own load hands such a save
  to the world's load. Once the save's quests are restored, a player who stood past the Bay wakes in a town, told so
  (`carriedTown`): the Arena or lore place or capital the save names, where it still stands, else the town nearest
  the spot the save stood on, carried onto the lore land by how the cities near it moved (`PICTURE_CITIES`). The
  landing is the "landed elsewhere" one: the helm is let go and the horse and wagon called.
- **What a carried save lets go.** Past the Bay the Recall mark and the boarding spot are cleared, a waiting dragon
  goes away until called, a parked wagon or loose horse goes to the stable, and the scene cache's towns are dropped.
  The Portal Book keeps its spots: each follows its town when the book opens (`bible/06-Systems/Portal-Stone.md`,
  "A spot follows its town"). A world save names the place it stands in (`world.place`), where that place keeps
  its id, so a later land carries it there. The countryside's, the lairs' and the spawned dungeons' ids are made from
  their pixel, so they carry nothing. A countryside home is given back instead (`bible/06-Systems/Online-Arc.md`,
  "A home on moved ground").
- **Boats past the Bay.** A carried save lays up each boat that stands past the Bay, as the Fleet page sends one away
  (`bible/03-World/Holdings.md`). Her hold is kept under her number and her title goes in the Fleet's book, with no
  port named, so Summon stands her at any port. A booked passage's ship stays, and its voyage ends when its passenger
  is off her. A boat with no number stays, and so does one the Fleet's ledger cannot keep.
- **Quests past the Bay** (`src/scenes/landCarryHost.js`). The save's quests are restored before the carry. Each
  unfinished quest with a site on a countryside place or a lair (`siteOnMovedGround`) then ends as an error ends one:
  no standing lost, no journal entry, and its items leave the pack. The player is told once. A capital's and an Arena
  place's sites keep their ids, so their quests run on. The world's own quests, and a quest already ending, are left.
- **What the witnesses said past the Bay** (`src/net/landWitnessLaw.js`). A report of a hall, town, seat, seat of
  power or market hub in a province's region counts only where it names today's land, and so does a board's name
  past the Bay's own map. The service let go what was said on the older land
  (`server-account/migrations/0240_land_witness.sql`): every such town, seat, seat of power, hub and board name,
  and a countryside place's or a lair's halls, trade and strikes. A capital's and an Arena place's halls stand, since
  those places keep their ids and buildings. Players say the rest again as they walk in.

## Rules

- Build the entirety of Tamriel connected accurately to Daggerfall; detailed; performance unaffected (Mac).
- Past the Bay the land is the lore's: Transbot9's All Tamriel Heightmap at the Bay's own scale, bent onto the coasts
  of ESO's 2023 map (the owner). Its derived data ships, credited to Transbot9 and ZeniMax Online Studios in `LICENSE`
  and the page's credits. Neither map is in the repository.
- Borders and the cities past the Bay follow Lady Nerevar's map of Tamriel's nations, fitted to these coasts, and
  Oblivion's codex map (3E 433) where the Third Era differs: Solstheim is Skyrim's (the owner). Near the Bay that map's
  west misses Daggerfall's land, so western Skyrim's and Hammerfell's cities keep the codex's places. The map is
  credited to Lady Nerevar in `LICENSE` and the page's credits, and is not in the repository.
- Raven Rock does not stand: it was founded in 3E 427, after Daggerfall's 3E 405 (the owner). Solstheim stays Skyrim's.
- The lore's towns, isles, peaks, lakes and rivers past the Bay stand where Lady Nerevar's map, ESO's zone maps or
  the lore set them, on our coasts and relief (the owner).
- The heightmap's isles past the nine provinces are sea, so the map, the ground and the lanes agree (the owner).
- The Imperial City's lake and the Niben are part of the sea, sailable by AI and player ships (the owner).
- Landscapes follow the heightmap and are diverse below its grain; mountains stand as mountains (KPbICA's spec,
  forwarded by the owner). Coasts and borders are smoothed to the most detail (the owner).
- Daggerfall's Tamriel: nine provinces, SUMURSET spelled the game's way, the Imperial Province at the heart.
- The Bay is seamed into the lore land on the player's machine; no render of game data enters the repository.
- `tamriel-map` (Features) shows the continent on the held map, on by default; `?tamriel=off` the kill door.
- The Bay keeps its own data to the bit.

## Daggerfall Unity

DFU's map ends at the Bay's edges. The continent, its trace, heights, landforms and waters are the port's own departure
(TAMRIEL).

## Code and tests

- `src/world/tamriel/` - frame, lore land, trace, seam, borders, land laws, ground, relief, landforms, ranges, waters
- `src/ui/tamrielInk.js` - the map's ink; `src/ui/tamrielLandmarkInk.js` - the landmarks' names
- `test/world/lorebend.test.js` - ESO's coast from its colours, the bend's fields, its new ground
- `test/world/loreland.test.js`, `test/world/loretrace.test.js`, `test/world/loreseam.test.js`,
  `test/world/loreborders.test.js`, `test/world/finelandlaw.test.js` - the lore land, its seam, provinces and law
- `test/ui/tamriel.test.js`, `test/ui/tamriel4.test.js` - the frame, the ink, the edge run
- `test/world/tamriel2.test.js`, `test/world/tamriel3.test.js` - the streamed land, the land and ground on a trace
- `test/world/landcarry.test.js` - a save from an older land carried, and the leap book's land
- `test/world/loreniben.test.js` - the Niben carved, the lake joined to the Topal Bay, its squares sea
- `test/world/lorerings.test.js` - the rings' bake
- `test/world/tamrielrelief.test.js` - the relief's height, peaks and wiring
- `test/world/nibensea.test.js`, `test/world/rumarewater.test.js` - the Waterfront canal, the city's harbour and lake
- `test/world/harbourwater.test.js` - harbour water, the ports and Alinor beside it, the way out of an inlet
- `test/systems/naval/lanemend.test.js` - a lane's leg sailed round a cape a pixel at a time, the way pulled taut
- `test/world/breathtaker.test.js`, `test/world/smoothland.test.js`, `test/world/reliefpeaks.test.js` - landforms,
  the land law, the ranges
- `test/world/bjoulsae.test.js` - the Bjoulsae into the Bay's water, and the waters by the Bay
- `test/world/lorelandmarks.test.js` - the lore's towns, the raised isles, the waters past Cyrodiil, the landmarks
- `test/world/water/carvedlakes.test.js` - painted water across a seam, and no spawned ruin in or by it
