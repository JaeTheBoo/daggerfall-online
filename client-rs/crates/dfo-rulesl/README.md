# dfo-rulesl

The rules the scene hosts handed back in the hosts3 round. `conformance/dfo-rulesl.fixture.mjs` runs each
`conformance/dfo-rulesl/<part>.mjs` against the real JS and writes `fixtures/dfo-rulesl/<part>.json` as
`[name, args, answer]` cases; `cargo test -p dfo-rulesl` holds every case to it.

## DONE

| Module | Ports | Conformance part |
|---|---|---|
| `wind_model` | src/systems/wind/wind.js createWindModel, frontFactor, gustEnvelope, VIOLENCE: the sky's wind and gust that `wind_drive` takes | `a_wind` |
| `rite_site` | src/scenes/riteHost.js createRiteHost: the heart in the scene (`enter`, `placeHeart`), the faithful's spots (`stand`), the feet `RiteHost::frame` must take; src/scenes/gate/gateLanes.js `nearCurrent`'s Bay fallback | `b_rite` (the real host driven) |
| `snow_read` | src/scenes/snowCoverHost.js createSnowCover `readNow`: a window point's target and build lines | `c_snow` (readNow's two lines over the exports it calls: it is a closure) |
| `caravan` | src/scenes/caravanHost.js createCaravanHost `offers` (the door's choices), `nextStop`, `travel`'s contract minute; src/scenes/world.js `travelWith` (the offline journey's clock and set-down) | `d_caravan` (the real host driven); `travel_with` unit tests (a world.js closure) |
| `lefay` | src/world/lefayMonument.js LEFAY_TEXT, STEWART_TEXT, LEFAY_ROWS, the keys, isLefayTown, isStewartSlice, discCells, lefaySpot, northEntrance, lefaySpotOf (over the built walk grid), STEWART_AT, stewartSpot, monumentSpotOf, carveLefay | `e_lefay` (grids laid by the real CityNavigation) |
| `raid_sites` | src/scenes/raidSitesHost.js gridStreets, streetCellAt, streetEdgeCell, createRaidSites `reachable` | `f_raid` (`reachable` on the real host) |
| `route_ahead` | src/scenes/overworldForecastHost.js wayAhead, `begin`'s stretch minutes, `changeAt`, the route pass of `line` | `g_forecast` (wayAhead); unit tests for the pass, `changeAt` and the stretch minutes (closures of the host) |
| `landform_beyond` | src/world/landforms.js landformSitesBeyond (with terrainTiles.js locationFootprintRect's rect) | `h_landform` |
| `ground_place` | src/world/spawnGroundPlace.js spawnAt, groundLocationAt: the place town meets read (src/scenes/townMeetsHost.js `groundLocationAt`, via src/scenes/spawnGroundHost.js `_liftLocationAt`, whose Bay-or-build choice is `lift_location_at`) | `i_ground` (the real createSpawnGroundPlace; the open zone's mask the host's read) |
| `saddle_read` | src/scenes/saddleHost.js createSaddleHost `read` (the panel's read over the upkeep's base saddle) and `motion` (the eased pace, the gait) | `j_saddle` (the real host driven; the wagon's word by dfo-travel's `active_wagon_item`, `wagon_word`) |
| `sd_shapes` | src/scenes/superDungeon/sdRemnantBlows.js sdTelegraphShapes, sdPoolShapes, SD_BLOW_STYLE, SD_ELEMENT_STYLE; src/scenes/superDungeon/sdArenaRead.js sdGroundModel: the floor's warning of a blow and the brass, the crosshair's words | `k_sd` |
| `roads_client` | src/world/tamrielRoadsClient.js roadsWorkerCount, LAND_BUDGET_MS, WORKER_DEATHS, `near`'s order | `l_roads` (`near` recomposed: a closure over the queue) |

## PORTED ELSEWHERE

- src/systems/wind/windDrive.js windDrive: `dfo_hosts::wind_drive::wind_drive` (its fixture conformance/assets/winddrive.mjs).
  What the app lacked was its input, the sky's wind: `wind_model::WindModel::vector` and `gust`.
- src/scenes/riteHost.js createRiteHost's words, stand law, tend and pass: `dfo_scenerules::scenes::top::rite_host`
  (`RiteHost`, `RiteCircle`, `RiteWords`). Its `frame` compared scene feet with the pixel-local circle: the input it
  needs is `rite_site::feet_in_pixel`.
- The omen's site (src/scenes/gate/gateLanes.js createGateLanes `nearCurrent`): `dfo_scenerules::scenes::gate::gate_lanes::nearest_lane`
  over each lane's `dfo_events` gate omen; the circle's roster and spot are `dfo_events::gate::rite`.

- SnowpackLattice (src/systems/weather/snowpack.js): `dfo_travel::snowpack::SnowpackLattice` (`point`, `advance`,
  `pack_now`). The window, the eased lines and their texture (src/scenes/snowCoverHost.js): `dfo_hosts::land::snow_cover`.

- src/systems/livingWorld/caravanDoor.js (counterOf, keepsCounter, reportAt, yields, escortOffer, escortPay,
  escortNear): `dfo_society::lw_caravan_door`, CLIENT-DECIDES marked there. The door's words and rows:
  `dfo_ui_world::caravan` (`caravan_rows`, CARAVAN_LINES).

- src/world/lefayMonument.js's stone and flowers: the pictures `dfo_scene::lefay`; the boxes, steps and the flowers'
  rest (tossRest, flowerPlace, tossPoint) `dfo_hosts::land::monument`.

- src/systems/weather/owForecast.js (samples, minutes along, the verdict and its lines, the pace meter):
  `dfo_travel::ow_forecast`; src/systems/travel/travelRoute.js wayStillToWalk: `dfo_travel::route::way_still_to_walk`.

- The rest of src/world/landforms.js (the kernel's lift, the hills, the cuts, the sites' levels): dfo-terrain
  (`midring`, `town_before`, `tamriel_ranges`, `tamriel_waters`); the rebuild when the table moves:
  `dfo_hosts::land::landform_sites`.

- src/scenes/tamrielSweepsHost.js (the Arena, capital, near/far and roads sweeps): `dfo_hosts::land::sweeps`
  (`arena_again`, `capital_again`, `capital_near`, `capital_lod`, `roads_stale`).
- src/scenes/capitalPrebuild.js prebuildWanted, the pieces' keys and the first ready build: `dfo_hosts::land::town`
  (`prebuild_wanted`, `piece_key`, `first_ready`; fixture conformance/assets/scb_land.mjs). Its worker client
  (`createImperialPrebuild`, the `want` posts) is WIRING.

- src/scenes/townMeetsHost.js createTownMeets (meetsTown, the outlines kept, the towns about a pixel) and
  src/scenes/blockAhead.js's picks (owedOf, townsAbout): `dfo_hosts::land::town` (`meets_town`, `TownMeets`,
  `towns_about`, `owed_of`, `neighbour_towns`). blockAhead's worker asks and waits are WIRING.

- src/net/superDungeon/sdStrike.js sdVolleyPools (the pools the Volley leaves, which sdRemnantBlows.js lays):
  `dfo_events::super_dungeon::strike::sd_volley_pools`. The rest of src/scenes/superDungeon/sdArenaRead.js (sdPerilAt,
  sdWayOut, the beats, the colours): `dfo_hosts::halls::sd_arena_read`.
- src/scenes/superDungeon/sdSteps.js sdBreathBand: `dfo_rulesi::sd_steps_ride::sd_breath_band`. The rest of the file is
  the steps' stage (their art, the ghosts' pass, the chunks' matrices): drawing.

## DRAWING

- src/scenes/capitalSkyline.js createCapitalSkyline: which of the Imperial City's slice landmarks the far ring draws
  (within SKYLINE_REACH of its centre, nearest first, a budget a frame) and their meshes lifted onto the ring's ground
  (`cityGround`, `lowestAround`, `lifted`). It decides nothing a player does or is told: it is the far ring's picture,
  the drawing thread's (dfo-render's far ring).
- src/scenes/saddleHost.js's panel (the rows, the bars, the presses' buttons): dfo-ui-enhanced's `play::saddle`.
  The read it draws is `saddle_read`.

## WIRING

- src/world/tamrielRoadsClient.js createTamrielRoadsClient's plumbing: the worker pool and its replacement, the cache's
  asks and puts (regionKey, idbStore), the landing a budget at a time, the page thread's fallback. Its numbers and
  order are `roads_client`; the region build itself (src/world/tamrielRoadsWorker.js) is outside this crate.

## CLIENT-DECIDES

None of the ported rules decide an outcome. The spots below stay deciders on the client today; they are not ported as
deciders here. Each names what the server would need.

- src/scenes/delve/delveHost.js:720 `takeFoes` and :751 `kindFrame`: the machine named for a site's foes stands the
  rest of a wave or its captain, and runs the pours, the drift and the plates. The server would need the site's foe
  state (each wave's size and kills, the springs' health, the plates) and would stand and pour them itself.
- src/scenes/delve/delveHost.js:590 and :702 (the act and the site word, `sendDelveWord`): the client says its count
  (`kn`, `kw`, `wc`) and offers to keep the foes (`o`, :698). The server would need the kills it saw and would name the
  keeper and the act's outcome itself.
- src/scenes/gate/gateHost.js:254 `hostVerdict`: the client judges a host blow against its own feet and lands the
  damage. The server would need each fighter's feet at the landing (it has the blow) to judge the hit.
- src/scenes/superDungeon/sdRemnantBlows.js:413 `blow`, :450 `owedBlows`, :471 `burn`: the client judges the Hour's
  blows and the brass on its own feet and takes the damage. The server would need the fighters' feet over the blow's
  span (and whether they stood over a pillar) to judge `sdBlowVerdict` and `sdPoolUnder`.
- src/scenes/quest/questFoeHost.js:500 `creditKeptKills`: a party member's pose rows credit the injury and the kill on
  my quest copy. The server would need the quest foe's kills from the room that saw them and credit each member.
- src/scenes/dungeonDivers.js:164 `meet`, :305 `leadOn`, :321 `join`, :269 `slain`: whether a company meets, follows,
  joins or turns hostile is decided on the client. The server would need the trip, the player's place and their
  standing with the company to decide each and say it to the client.
