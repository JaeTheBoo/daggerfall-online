# dfo-rulesu

The last parity audit's (d) rule gaps: a guild's own powers table, the watch's ask in a town raid, the start menu's
hand-off, the Imperial City's prebuild posts, the deep's bakes as the host composes them, and the deep's fog column.
`conformance/dfo-rulesu.fixture.mjs` runs each `conformance/dfo-rulesu/<part>.mjs` against the real JS and writes
`fixtures/dfo-rulesu/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulesu` holds every case to it.
Where a rule sits inline in a host (raidHost.js, main.js, world.js, deepWatersHost.js, deepWatersClient.js), the part
reads its text out of the source and runs it as written, so a change to the JS breaks the fixture.

| Module | Ports | Conformance part |
|---|---|---|
| `guild_powers` | src/net/guild/guildLaw.js `guildMay` over the view's JSON `powers`; src/ui/guild/guildShopPage.js `guildWareWhy`'s facts and its master-only test; src/ui/guild/guildLogoPage.js the logo card's facts and `may`; src/scenes/seatHallHost.js `here`'s keeper | `a_guild` |
| `raid_watch` | src/scenes/raidHost.js `defendersAllowed` | `b_raid` |
| `start_menu` | src/scenes/menu.js `runMenu`'s press flow, `runSaveLoadWindow`'s and `runClassicLoad`'s ends as the menu takes them, `classicSaveSlot`, `collectClassicSaveFiles`; src/main.js's boot-params law | `c_start` |
| `capital_prebuild` | src/scenes/capitalPrebuild.js `createCapitalPrebuild` (`sweep`, `drop`, `readyToBuild`, `firstReady`, the looks), `slicePieceKeys`; src/world/imperialPrebuild.js `sliceWork`'s keys; src/world/imperialCity.js `imperialFarPartId` | `d_prebuild` |
| `deep_bakes` | src/world/etherWatersBake.js `waterFrameOf` with the continent's frame, `DeepWatersBakes.of` and `adoptPlanes`' routing, `worldBakes`; src/world/deepWater/deepWatersClient.js `deepWatersLocationRects`; src/world/deepWater/deepWatersBakeCache.js `rectsLookup`, `rectsFingerprint`; src/world/deepWater/deepWatersPixel.js `terrainLocalY`, `nearbyLocalYReader`; src/scenes/deepWater/deepWatersHost.js `jobFor`'s neighbours | `e_bakes` |
| `fog_column` | src/scenes/world.js `dwLocate`; src/scenes/deepWater/deepWatersPlayer.js `rawColumnAt` as `fogPresentation` reads it | `f_fog` |

## CLIENT-DECIDES

None. Every rule here is what the client shows or asks: the guild's refusals are the service's again, the watch is
stood by the host, the menu's choice is the player's, and the bakes and the fog are drawing inputs.

## Named departures

- `start_menu`: Exit quits the application, as DaggerfallStartWindow.cs:60 does. The browser build cannot close its
  tab, so it says "exit is not available in a browser" and stays on the menu. The test maps one to the other.
- `deep_bakes::location_rect_rows` skips a location off the Bay (`in_bay`). The JS reads MAPS.BSA's classic locations
  only, all on the Bay, so the rows are the same; the row key `py * 1000 + px` is the Bay's own (BAY-OWN).
- `guild_powers::guild_may_in`: a `powers` row that is neither an array nor null reads as none (the JS would search a
  string's text). The service never sends one.

## Each JS file's end

DONE
- src/net/guild/guildLaw.js `guildMay` over a JSON table: `guild_powers::guild_may_in`. The typed table and the rest
  of the law: PORTED ELSEWHERE, dfo-society `guild_law`.
- src/ui/guild/guildShopPage.js: the facts `guildWareWhy` reads (`shop_facts`, `ware_facts`, `master_only`). Its words
  and rows (`guildWareUseText`, `guildWareWhy`, `guildWareState`, `wareRow`): PORTED ELSEWHERE, dfo-ui-cards `guild`.
  The wares' heraldry pictures and the page's nodes: DRAWING.
- src/ui/guild/guildLogoPage.js: the logo card's facts (`logo_facts`). Its lines and buttons (`logo_view`) and the
  picked logo's cut (`pick_guild_logo`): PORTED ELSEWHERE, dfo-ui-cards `guild`. The preview and the file input: DRAWING.
- src/scenes/seatHallHost.js `here`'s keeper: `seat_keeper`. `here`, `crown` and `castleAt`: PORTED ELSEWHERE,
  dfo-app `hosts::combat::social` (`seat_hall_here`, `castle_at`), which reads the powers as none today; it can call
  `seat_keeper`.
- src/scenes/raidHost.js `defendersAllowed`: `raid_watch::raid_defenders_allowed`. The rest of the file is WIRING (the
  host's deps: the watch, the parties, the camera); the raid's law is PORTED ELSEWHERE, dfo-events `raid`.
- src/scenes/menu.js: `start_menu` (`press`, `save_window_done`, `classic_done`, `classic_save_slot`,
  `collect_classic_save_files`). `runTitle`, the frames and the picker's DOM, zip and drop walk: DRAWING and WIRING.
- src/main.js, the boot-params law after `runMenu`: `start_menu::boot_params`. The rest of main.js: WIRING.
- src/scenes/capitalPrebuild.js: `capital_prebuild` (`CapitalPrebuild`, `slice_piece_keys`). `prebuildWanted`,
  `NEED_AHEAD`, `PREBUILD_REACH`: PORTED ELSEWHERE, dfo-hosts `land::town`. `pageHasPiece`: WIRING (the page's caches).
- src/world/imperialPrebuild.js `sliceWork`'s pieces as keys: `capital_prebuild::slice_piece_keys`. The pieces'
  making (`imperialBlockJson`, `imperialModelBuild`) and the registry: PORTED ELSEWHERE, dfo-scene `makers::imperial*`.
- src/world/etherWatersBake.js `waterFrameOf`, `DeepWatersBakes` routing, `worldBakes`: `deep_bakes`. The Eltheric
  bake: PORTED ELSEWHERE, dfo-terrain `deepwaters::ether_bake`.
- src/world/deepWater/deepWatersClient.js `deepWatersLocationRects`: `deep_bakes::location_rect_rows`. `openDeepWaters`
  and the worker: WIRING (dfo-app `world::deep`, which takes no rects today; it can pass `rects_lookup`'s).
- src/world/deepWater/deepWatersBakeCache.js `rectsLookup`, `rectsFingerprint`: `deep_bakes`. `bakeCacheKey` and the
  store: PORTED ELSEWHERE, dfo-terrain `deepwaters::cache`.
- src/world/deepWater/deepWatersPixel.js `terrainLocalY`, `nearbyLocalYReader`: `deep_bakes`. `buildDeepWatersPixel`:
  PORTED ELSEWHERE, dfo-app `world::deep::bake_pixel` over dfo-terrain (it passes no neighbours today; it can pass
  `nearby_local_y` as dfo-terrain `seafloor::NearbyLocalY`).
- src/scenes/deepWater/deepWatersPlayer.js `rawColumnAt`: `fog_column::fog_column_at`. `fogPresentation`: PORTED
  ELSEWHERE, dfo-hosts `sea::deep::fog_presentation`.
- src/scenes/world.js `dwLocate`: `fog_column::dw_locate`.

PORTED ELSEWHERE
- src/ui/startWindow.js: dfo-ui `menu` (`START_BUTTONS`, `StartWindow::click` as `hitNative`), held to the JS's
  `hitNative` in `c_start`. The art load and the draw: DRAWING.
- src/scenes/capitalSkyline.js: dfo-hosts `land::skyline` (`Skyline::sweep`, `city_ground`, `lowest_around`,
  `lifted`, SKYLINE_REACH), checked by reading it against the JS.
- src/world/tamrielWatersBake.js: dfo-terrain `deepwaters::tamriel_bake` (`tamriel_water_frame`, the bake).
- src/scenes/deepWater/deepWatersHost.js, its other rules: dfo-rulesh `deep_columns`, dfo-scenerules
  `scenes::deep_water`, dfo-hosts `sea::deep_host`.

WIRING
- src/scenes/tamrielSweepsHost.js: it stands capitalSkyline and capitalPrebuild and calls their sweeps; no rule of its
  own beyond those ported in dfo-hosts `land::sweeps`.
