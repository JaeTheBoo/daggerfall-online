# dfo-ruleso

The world places the world hosts wait on (pkg-worldhosts): an omen's site and the season's fissures over the theatres
past the Bay, a place's summary and its carriage, a POI part's models, and where the Arena places stand.
`conformance/dfo-ruleso.fixture.mjs` runs each `conformance/dfo-ruleso/<part>.mjs` against the real JS and writes
`fixtures/dfo-ruleso/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-ruleso` holds every case to it.
Every case past the Bay is keyed by world pixel (TAMRIEL-WIDE): the dragon's cells past the Bay and across its edge,
Skyrim's and Morrowind's theatres, the places past the Bay, the Arena places on made traces.

| Module | Ports | Conformance part |
|---|---|---|
| `dragon_sites` | src/systems/dragon/dragonSite.js: the Bay scan's and a theatre's square's ground as `dragonSiteOf` reads them (`bay_ground`, `theatre_ground`), `createDragonSites` (`DragonSites`: kept once found, a miss asked again after `retry_ms`) | `a_dragon` |
| `event_theatres` | src/scenes/eventTheatres.js `createEventTheatres` (`scanOf`, `ready`, `warmLanes`, the idle drain), `PROVINCE_EVENT_LANES` | `b_lanes` |
| `lane_sites` | src/scenes/seasonHost.js `laneSites` (a theatre's fissures an area at a time as the roads past the Bay are laid), `SEASON_LANES_ASK_MS`, `SEASON_LANE_DRAW_MS` | `b_lanes` (through the host's `fissureClears`) |
| `capital_carriages` | src/world/capitalCarriages.js `capitalGatePoints`, `capitalCarriageSlices`, `isCarriageTown`; src/world/capitalApproaches.js `capitalGateSlice`, `capitalArrival` | `c_places` |
| `map_places` | src/scenes/mapPlacesHost.js `tvPlaceSummary` (with `knownByKind`, `pendingSummary`'s fields), `carriageTown`, `townOfKey`; src/net/wire.js `spawnedHallMapId` | `c_places` |
| `poi_models` | src/poi/poiRuntime.js `poiPartModels` / `poiPartModelSteps` | `d_models` |
| `arena_places` | src/world/arenaPlaces.js `standArenaPixels`, `pastBayLakeAt`, `pictureSea`; src/world/arenaLocations.js `isArenaPlaceId`, `arenaTemplateOf`'s pick, `arenaRoadTowns`, `ARENA_TEMPLATE_KINDS` | `e_arena` |

## Flag-backs landed

- src/world/merchantYards/merchantYardSites.js `yardMeasuresOf` (model boxes as an input trait): already ported,
  `dfo_rulesj::town_yards_law::yard_measures` over `MeasureHost` (`box_of`, `field_of`, `mill_box`), proved by
  dfo-rulesj `g_yards`. Nothing new here.
- src/systems/dragon/dragonSite.js theatre scans: `dfo_ruleso::dragon_sites::{bay_ground, theatre_ground,
  DragonSites}` over dfo-events `dragon::site::dragon_site_of`; the square's scan is dfo-rulese `scenes::ground_in`.
- src/scenes/seasonHost.js `laneSites` theatre scans: `dfo_ruleso::event_theatres::EventTheatres` (`warm_lanes`,
  `drain`) and `dfo_ruleso::lane_sites::LaneSites::sites` over dfo-trades `pass::world::theatre_fissures`.
- src/scenes/mapPlacesHost.js `tvPlaceSummary` and `carriageTown`: `dfo_ruleso::map_places::{tv_place_summary,
  CarriageTowns::carriage_town, town_of_key}` over a `MapPlacesHost`; `dfo_ruleso::capital_carriages::{
  capital_gate_points, capital_carriage_slices, is_carriage_town}`.
- src/poi/poiRuntime.js bakes: the pictures (`bakeAlbedo`, `bleedClearSteps`, `bakeEmission`) are dfo-rulesn
  `poi_bakes` (rules8). The part models were in no crate: `dfo_ruleso::poi_models::poi_part_models`.
- The capitals' dungeons and Arena places: `dfo_ruleso::arena_places::{stand_arena_pixels, past_bay_lake_at,
  is_arena_place_id, arena_template_pick, arena_road_towns}`. The capitals' castles are dfo-scene `castles`.

## Each JS file's end

DONE
- src/systems/dragon/dragonSite.js (`dragon_sites`; `dragonSiteOf` itself is dfo-events `dragon::site`).
- src/scenes/eventTheatres.js (`event_theatres`).
- src/world/capitalCarriages.js: `capitalGatePoints`, `capitalCarriageSlices`, `isCarriageTown`
  (`capital_carriages`). DRAWING: `capitalCarriages`, `carriageRecordsIn`, `carriageCellOf`, `capitalGateThings`
  (the carriages' models and records, where they stand on the ground).
- src/scenes/mapPlacesHost.js: `tvPlaceSummary`, `carriageTown` (`map_places`). PORTED ELSEWHERE: `junctionPlaceAt`
  (dfo-app `junction`). WIRING: `tvKnownGen`, `knownPastBayIn`, `tvFarSettlements` (the host's lists over
  dfo-rulesc `systems::travel::far_places`), `setPastBayPlaceLaw`. The ether branch (`tvEtherPlace`, `tvEtherKnown`)
  is the ether host's answer through `MapPlacesHost::ether`; the fixture asks no pixel past the Veil.
- src/world/arenaPlaces.js: `standArenaPixels`, `pastBayLakeAt`, `pictureSea` (`arena_places`). WIRING:
  `arenaPlaces`, `arenaPixels`, `arenaPlaceOnPixel`, `setArenaStanding`, `arenaStanding` (module state over
  world/tamrielPlaces.js's model); `continentDry` is the host's `dry` (the continent's ground, dfo-terrain).
- src/world/arenaLocations.js: `isArenaPlaceId`, `arenaTemplateOf`, `arenaRoadTowns`, `ARENA_TEMPLATE_KINDS`
  (`arena_places`). PORTED ELSEWHERE: `arenaPlaceId`, `arenaLocationIndex` (dfo-rulesg `past_bay_rows`,
  dfo-scene `places`); `arenaTemplates` and `synthesizeArenaLocation` are the scene's location records (dfo-scene
  `places`: `Templates::arena_template`, the clone onto its pixel).

PORTED ELSEWHERE
- src/world/merchantYards/merchantYardSites.js: dfo-rulesj `town_yards_law` and dfo-worldrules `yards`.
- src/world/capitalCastles.js `capitalCastleBlocks`, `CASTLE_SEATS`: dfo-scene `castles`, dfo-worldrules
  `castle_seats`. `capitalCastleDungeon` is its record's wrapper for the dungeon loader (the scene's).
- src/poi/poiRuntime.js: the looks, samplers and matrices dfo-actors `poi::runtime`; the picture bakes dfo-rulesn
  `poi_bakes`; `poiPartModels` here (`poi_models`).

src/scenes/seasonHost.js: `laneSites` DONE (`lane_sites`). The rest of the host was not this item's (dfo-trades
`pass::host` holds its rule parts).

## CLIENT-DECIDES

None: every rule here is what the client shows or predicts (a site, a place, a carriage's wheel, a model); no die
roll or outcome the server takes from the client.

## Found while porting

- poiRuntime.js `poiPartModelSteps`: `backFirst = m.twoSided && m.alpha === 'blend'` is `undefined` for a material
  with no `twoSided`, and `undefined !== mirrored` always holds - so such a part's faces are wound `a, c, b`, the
  mirrored way, whether the part mirrors or not. Ported as the JS does it (`poi_models`); a material with
  `twoSided: false` winds `a, b, c`.
