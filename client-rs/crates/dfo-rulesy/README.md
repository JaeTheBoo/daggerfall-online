# dfo-rulesy

The world's roll past the Bay that dfo-scene still reads from a JS bake (the countryside's places and the capitals'
pixels), and two more rules items. `conformance/dfo-rulesy.fixture.mjs` runs each `conformance/dfo-rulesy/<part>.mjs`
against the real JS and writes `fixtures/dfo-rulesy/<part>.json` as `[name, args, answer]` cases; `cargo test -p
dfo-rulesy` holds every case to it. No fixture reads ARENA2: the climates, heights and template lists are made off
hash32, and the traces are made from the authored province rings.

| Module | Ports | Conformance part |
|---|---|---|
| `country` | src/world/tamrielCountry.js: the ids (`countryOrdinal`, `countryPlaceId`, `countryPixelOfId`, `isCountryPlaceId`, `countryLocationIndex`, `countryNameSeed`, `LAIR_LANE`), the Bay's count (`countryCounts`, `bayLand`, `countryRates`), the roll (`countryRoll`, `countryPick`, `countryStandsAt`, `countryMayStandAt`) and `countryName` for every kind; src/world/buildingNames.js `tavernsA`, `tavernsB` (DFU's English) | `a_country` |
| `capital_pixels` | src/world/tamrielCapitals.js: `capitalPixel`, `capitalPixels`, `capitalOnPixel`, `capitalCentrePixel`, `capitalSpanPixels`, `imperialOutskirts`, `spanSideBytes`, `capitalDims` (the placing fields of CAPITALS); src/world/tamriel/tamrielLand.js `provinceKeyBeyondBay` with the canal cut out | `b_capitals` |

The pixels each part checks stand past the Bay: the countryside's roll on the continent's frame west, east, north and
south of the Bay and round the Ghostfence; the capitals on three traces (the whole continent, its east erased, a sea
cut south of the Imperial City so its Waterfront canal stands) under three fits.

## Each JS file's end

DONE
- src/world/tamrielCountry.js: everything above (`country`).

PARTLY DONE (the rest is not this item's)
- src/world/tamrielCapitals.js: the capitals' pixels (`capital_pixels`). The plans, blocks, slices' names, gates,
  harbour and canal word are PORTED ELSEWHERE: dfo-scene `places` (`CAPITALS`, `capital_grid`), dfo-scene
  `makers::capital_blocks`, dfo-ruleso `capital_carriages`, dfo-rulesn `capital_keep`, dfo-rulesr `tamriel_roads`.
- src/world/tamriel/tamrielLand.js: `provinceKeyBeyondBay` with the canal (`capital_pixels::ProvinceBeyond`). The
  land law is dfo-terrain `tamriel_land::LandLaw`; `waterfrontCanal` is dfo-terrain `deepwaters::rumare`.
- src/world/buildingNames.js: `tavernsA`, `tavernsB` (`country::TAVERNS_A`, `TAVERNS_B`), English only.

PORTED ELSEWHERE (used, not redone)
- src/world/tamrielCountry.js `countryTemplates`, `synthesizeCountryLocation`: dfo-scene `places::Templates` and
  `place_at` (the location's clone). `COUNTRY_GRID` is also dfo-rulesc `systems::travel::lairs`.
- src/world/tamriel/ghostfence.js `insideGhostfence`: dfo-rulesj `ghostfence::GhostfenceFrame::inside` (comes in as
  `CountryRoll::inside_ghostfence`).
- src/world/tamrielPlaces.js and tamrielGeography.js `CITIES`: dfo-rulest `places`.

WIRING (no rule)
- src/world/tamrielCountry.js `createCountryGround`: a per-pixel cache over spawnedDungeons.js `plateauDry`, which reads
  the terrain's woods (dfo-worldrules README: left to the terrain); it comes in as `CountryRoll::ground`. `COUNTRY_SOURCE`
  is the world registry's provider name.

## CLIENT-DECIDES

None: the roll and the capitals' pixels are pure functions of the trace, the fit and the player's files, the same on
every client and server.
