# dfo-rulesn

The fleet and the ports (rules8): the Fleet's ledger and its refits' price and stores, where a port town's shipyard
and lighthouse stand, the raid foes this session stood, the technique key's aim and swing, the collapse from exhaustion, and a POI material's baked pictures. `conformance/dfo-rulesn.fixture.mjs` runs each
`conformance/dfo-rulesn/<part>.mjs` against the real JS and writes `fixtures/dfo-rulesn/<part>.json` as
`[name, args, answer]` cases; `cargo test -p dfo-rulesn` holds every case to it. No ARENA2 data is read.

| Module | Ports | Conformance part |
|---|---|---|
| `fleet` | src/systems/fleet.js: upgradeCost, materialsFor (materialCount, takeMaterials, refitMetalOf, meltable, the take order), fleetShips, fleetShip, knowShip, forgetShip, fleetCrossed, restoreFleetSaveData's records | `a_fleet` |
| `port_sites` | src/world/portSites.js: townSeaOf, seaBearing, openSeaOf, portTownOnSea, seaField, portSpans, backMiddle, frontMiddle, portSite, portSitesOn, boardPortAt, siteToLocation | `b_ports` |
| `poi_bakes` | src/poi/poiRuntime.js: bakeAlbedo, bleedClearSteps (run whole), bakeEmission, emits | `d_poi` |
| `technique_run` | src/combat/techniques.js stepTechnique's aim (`run_aim`: the window's hold, the keys' edges, the aim held and let go, a press) and stepAct's swing (`run_swing`, with execute's swing begun: `begin_swing`) | `e_technique` |
| `out_cold` | src/systems/rest/rest.js exhaustionOutcome (spentDamage, the three arms) and src/systems/survival/needs.js markOutCold | `f_out_cold` |
| `raid_live` | src/systems/raidingParties.js `_live`: spawn's push (`stood`), raidFrame's adoption of my foes with tookStaffBoss (`adopt`), tallyDeaths' counted marks (`tally`), the sweep (`sweep`, `frame`), raidPoolCleared, staffPilotBoss | `c_raid_live` |

## Flag-backs landed

- fleet.js fleetShips, upgradeCost, materialsFor: `dfo_rulesn::fleet::{Fleet::fleet_ships, upgrade_cost, materials_for}`.
- portSites.js portSitesOn, portSite, townSeaOf, seaField, portTownOnSea, seaBearing:
  `dfo_rulesn::port_sites::{port_sites_on, port_site, town_sea_of, sea_field, port_town_on_sea, sea_bearing}`.
- raidingParties.js staffPilotBoss and its `_live` list: `dfo_rulesn::raid_live::RaidLive::{staff_pilot_boss, frame,
  adopt, tally, sweep, pool_cleared, stood}`.
- techniques.js runAim and runSwing: `dfo_rulesn::technique_run::TechRunner::{run_aim, run_swing, begin_swing}`.
- needs.js the out_cold collapse: `dfo_rulesn::out_cold::{mark_out_cold, exhaustion_outcome}`.
- The rest rule behind `Intent::Rest`: already in dfo-travel, `rest_session::{rest_decision, can_rest,
  RestSession}` (restSession.js restDecision, canRest, the session), with rest.js's rates in `rest`.
- ai/tactics.js's blow: already ported. dfo-rulesd `ai::tactics_brain` (the wind-up, landing and verdict machine,
  blowPool), dfo-actors `ai::foe_blows` and `ai::tells` (makeBlow, inBlow, the shapes), dfo-rulesm `tell_cues`
  (hostCombat's held-foe cues). No part lacks a port.

## JS files

- src/systems/fleet.js: DONE in part (`fleet`). PORTED ELSEWHERE: shipNameVerdict and the marks' doors (dfo-sea
  `marks`), the tiers' gold for resale (dfo-tail `yards::shipyard`), the line ids and numerals for the window
  (dfo-ui-world `fleet`). The ledger's setters (rename, colours, livery, cabin, fittings, plaque, figurehead, port,
  refits), loanOwed and settleCredit, the deeds' book items (titleDeed, mintDeed), crossFleetData and the save's
  writer are NOT REACHED: not in this item.
- src/world/portSites.js: DONE (`port_sites`), but portPlaceRows (the talk directory's rows, which need its place
  names) and PORT_PLACES_NEAR's layout match (the host's layout pins), NOT REACHED: not in this item.
- src/poi/poiRuntime.js: DONE for the bakes (`poi_bakes`). PORTED ELSEWHERE: the looks, samplers, book and matrices
  (dfo-actors `poi::runtime`). poiPartModels (the GPU models) is DRAWING.
- src/world/merchantYards/merchantYardSites.js yardMeasuresOf: PORTED ELSEWHERE, dfo-rulesj `town_yards_law::yard_measures`
  (the model boxes come in through its `MeasureHost` trait).
- src/combat/techniques.js: DONE for the aim and the swing (`technique_run`). PORTED ELSEWHERE: the words, refusal,
  cooldowns, chip (dfo-combat `technique::runner`), the aim and blow (`technique::aim`, `technique::blow`). The flight,
  shot and rain acts, execute's price and launches, the marks and the claimed shot are NOT REACHED: not in this item.
- src/systems/raidingParties.js: DONE for `_live` and staffPilotBoss (`raid_live`). PORTED ELSEWHERE: the mod's
  numbers, lines and the day's roll (dfo-events `raid::parties`). routRaid is reached only through a raid's end in
  the whole machine: the host sets `routed`. The rest of the file is NOT REACHED: not in this item.

- src/systems/rest/rest.js: DONE for exhaustionOutcome (`out_cold`). PORTED ELSEWHERE: the three rates and
  healingRateModifier (dfo-travel `rest`). The texts in the player's language are the host's.
- src/systems/survival/needs.js: DONE for markOutCold (`out_cold`). PORTED ELSEWHERE: the rest of the needs, with
  the marked hour walked as a rough sleep (dfo-travel `needs`, `survival`). setOutColdListener is WIRING.
- src/systems/rest/restSession.js: PORTED ELSEWHERE (dfo-travel `rest_session`).
- src/ai/tactics.js: PORTED ELSEWHERE (dfo-rulesd `ai::tactics_brain`, dfo-actors `ai::tactics`).

## CLIENT-DECIDES

- `fleet::materials_for` / `take_materials`: CLIENT-DECIDES: src/systems/fleet.js:327 - which stores pay a refit (and
  which pieces are melted down) is the client's.
- `port_sites::port_sites_on` / `port_site`: CLIENT-DECIDES: src/world/portSites.js:462 - every client stands the
  shipyard and lighthouse itself, off the layout alone.
- `raid_live::RaidLive::tally`: CLIENT-DECIDES: src/systems/raidingParties.js:843 - the deaths my machine counts toward
  a raid.

- `out_cold::exhaustion_outcome`: CLIENT-DECIDES: src/systems/rest/rest.js:132 - the health a collapse takes and the
  hour's rates.

## What stays the host's

- A foe is the host's: `raid_live` holds its id and asks whether it is dead and left a body. A counted death's effects
  on its raid (the kill, the boss down, the leader fallen, the cleanse) and tookStaffBoss's `bossUp` mark are the raid
  book's, from `tally`'s and `adopt`'s answers.
- A ship's marks and her deed item ride beside the ledger's record (see `fleet`'s module doc).
- `upgrade_cost` answers None on a fractional metal tier, where the JS throws.
