# dfo-rulest

The places past the Bay: TAMRIEL1's cities stood on the Tamriel trace, and each province's made towns and villages,
placed and named. `conformance/dfo-rulest.fixture.mjs` runs each `conformance/dfo-rulest/<part>.mjs` against the real
JS and writes `fixtures/dfo-rulest/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulest` holds every
case to it. The fixture's traces are made from the authored province rings (DFO's own data, no ARENA2): the whole
continent, and the same with its east erased so cities are lost and provinces have no cells. Every place it checks
stands past the Bay.

| Module | Ports | Conformance part |
|---|---|---|
| `places` | src/world/tamrielPlaces.js `makeTamrielPlaces`, `provinceLand`, `snapToProvince`, `provinceCells`, `madePoint`, `madeName` and the constants; src/world/tamriel/tamrielGeography.js `CITIES`; src/world/tamrielCountry.js `countryName` for a hamlet and a village; src/world/tamriel/tamrielFrame.js `bayPictureRect` at a fit | `places` |

## Each JS file's end

DONE
- src/world/tamrielPlaces.js: the whole file (`places`).

PARTLY DONE (the rest is not this item's)
- src/world/tamriel/tamrielGeography.js: `CITIES` (`places::CITIES`). The province rings are PORTED ELSEWHERE:
  dfo-ui-frame `tamriel_geography`, read through dfo-rulesg `biomes::authored_province_at`.
- src/world/tamrielCountry.js: `countryName` for `TownHamlet` and `TownVillage` (`places::town_name`), with its `stem`.
  The other kinds' frames (farms, temples, taverns, manors, shrines, hovels) and the country ground are not reached
  by this item.
- src/world/tamriel/tamrielFrame.js: `bayPictureRect` (`places::BayRect::of`). `bayToPicture` is PORTED ELSEWHERE:
  dfo-terrain `tamriel_land::Fit`.

PORTED ELSEWHERE (used, not redone)
- src/world/tamrielPeople.js `provinceNameBank`: dfo-rulesg `tamriel_people`.
- src/characters/nameHelper.js `firstName` and the game's banks: dfo-tail `revenant::record::first_name`,
  `revenant::data::NAME_BANKS`; `surname` is in `places` (a private helper, the game's banks only).
- src/world/blockHash.js `hash32`: dfo-js. src/formats/dfRandom.js: dfo-items `dfrandom`.
- src/world/arenaPlaces.js `standArenaPixels` (a place stood on a Bay pixel) and the capitals' pins: dfo-ruleso
  `arena_places` (branch rust-client-rules9), which takes this model's places as its input.

## CLIENT-DECIDES

None: the places are a pure function of the trace and the Bay's rectangle, the same on every client and server.
