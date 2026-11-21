# dfo-rulesn

The fleet and the ports (rules8): the Fleet's ledger and its refits' price and stores, where a port town's shipyard
and lighthouse stand, the raid foes this session stood, the technique key's aim and swing, the collapse from exhaustion, and a POI material's baked pictures. `conformance/dfo-rulesn.fixture.mjs` runs each
`conformance/dfo-rulesn/<part>.mjs` against the real JS and writes `fixtures/dfo-rulesn/<part>.json` as
`[name, args, answer]` cases; `cargo test -p dfo-rulesn` holds every case to it. No ARENA2 data is read.

| Module | Ports | Conformance part |
|---|---|---|
| `capital_keep` | src/systems/naval/harbourKeep.js harbourKeep, CAPITAL_KEEPS, capitalKeep (with src/world/solitudeRelief.js onSolitudeRock, solitudeHeight and the relief they read) | `n_keep` |
| `fleet` | src/systems/fleet.js: upgradeCost, materialsFor (materialCount, takeMaterials, refitMetalOf, meltable, the take order), fleetShips, fleetShip, knowShip, forgetShip, fleetCrossed, restoreFleetSaveData's records | `a_fleet` |
| `port_sites` | src/world/portSites.js: townSeaOf, seaBearing, openSeaOf, portTownOnSea, seaField, portSpans, backMiddle, frontMiddle, portSite, portSitesOn, boardPortAt, siteToLocation | `b_ports` |
| `poi_bakes` | src/poi/poiRuntime.js: bakeAlbedo, bleedClearSteps (run whole), bakeEmission, emits | `d_poi` |
| `technique_run` | src/combat/techniques.js stepTechnique's aim (`run_aim`: the window's hold, the keys' edges, the aim held and let go, a press) and stepAct's swing (`run_swing`, with execute's swing begun: `begin_swing`) | `e_technique` |
| `out_cold` | src/systems/rest/rest.js exhaustionOutcome (spentDamage, the three arms) and src/systems/survival/needs.js markOutCold | `f_out_cold` |
| `shop_bundle` | src/ui/enhanced/enhancedShop.js shopBundleRows, shopHeldAny | `g_shop_bundle` |
| `set_cast` | src/systems/sigil/sigilSetPowers.js setCastCost (Mora's Waters of Oblivion, a calculateCastCost port modifier) | `h_set_cast` |
| `pass_folio` | src/ui/enhanced/enhancedPass.js passShownSeason, passItemsIn, passCannot, passItemState, passUnlockState | `i_pass_folio` |
| `guard_sight` | src/scenes/cityGuards.js guardSeesPlayer (angleDeg) | `j_guard_sight` |
| `ketch_palette` | src/scenes/ketch/ketchDeckHost.js ketchPaletteRgb's read | `k_ketch_palette` |
| `ledger` | src/systems/naval/captainLedger.js createCaptainLedger (every door: deed, regard, note, sailed, deepest, prize, the marque, the contracts, the charts, the dealing, the Eltheric record, the sky, the save's three); src/systems/naval/harbourBoard.js advance, expired, restoreContract | `l_ledger` |
| `office_page` | src/scenes/harbourOffice.js pageContracts, pageCharts; src/systems/naval/harbourBoard.js contractLine | `m_office` |
| `yard_pages` | src/scenes/shipyardHost.js model's fleet, yard, refits and crew pages (saleOf, saleWhy, serving, the crew hall's room, prices and whys) | `o_yard` |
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
- enhancedShop.js shopBundleRows: `dfo_rulesn::shop_bundle::{shop_bundle_rows, shop_held_any}`.
- enhancedPass.js the folios' states: `dfo_rulesn::pass_folio::{pass_item_state, pass_unlock_state, pass_items_in,
  pass_shown_season, pass_cannot}`.
- calculateCastCost's port modifiers: the runner is dfo-magic `cost::apply_player_cost_mods`; the modifiers are
  dfo-combat `damage::pvp::pvp_armour_cast_cost`, dfo-loot `powers::cast_cost`, dfo-powers
  `firmament::powers::firmament_cast_cost`, dfo-events `elite::spire` (Focus, Spellweave), dfo-sysa
  `arcane_powers` `cast_cost`, and the one that lacked a port, `dfo_rulesn::set_cast::set_cast_cost`.
- wareArt.js: already ported, dfo-ui-marks `ware_art` (the one export, wareArtNode, draws a ware's picture).
- cityGuards.js guardSeesPlayer: `dfo_rulesn::guard_sight::guard_sees_player`.
- ketchDeckHost.js ketchPaletteRgb: `dfo_rulesn::ketch_palette::ketch_palette_rgb`.
- captainLedger.js createCaptainLedger: `dfo_rulesn::ledger::CaptainLedger` (with harbourBoard.js `advance`,
  `expired`, `restore_contract`).
- navalOffice (harbourOffice.js) pageContracts and pageCharts: `dfo_rulesn::office_page::{page_contracts,
  page_charts, contract_line}`.
- harbourKeep.js the keep's choice: `dfo_rulesn::capital_keep::{harbour_keep, capital_law, HarbourKeep::kept}`.
- fleetHost/navalHost yard pages (the shipmaster's window's fleet, yard, refits and crew pages, shipyardHost.js model):
  `dfo_rulesn::yard_pages::{yard_page, serving}`. The pages' reads (the Fleet's rows, whereIs, the sea fight's hands,
  yardModelOf, the refits' offer) stay the hosts'.
- Already ported, the audit's (d) list: pvpFlagHost.js pvpFightLeft (dfo-arena `pvp::flag` `fight_left`),
  navalShips.js batteriesOf (dfo-sysb `naval::ship_knowledge`), firmamentLive.js firmActMult (dfo-powers
  `firmament::live`), gatheredLog.js noteGathered (dfo-trades `hunt::trophies`), ethericSea.js islesNear and
  isleByKey (dfo-arena `wild::ether`, dfo-ui-world `etherchart`), harbourBook.js createHarbourBook and harbourOf
  (dfo-rulesh `harbour_book`), gsWire.js hitHand and gsFoeCasts ownCompanion (dfo-wire `gs::read`, dfo-rulesg
  `gs_foe_casts`), resolveKetchArt (dfo-scene `ketch::art`), harbourKeep.js's raster (dfo-sysb `naval::harbour_keep`),
  comeSailAway's map overlay (dfo-rulesc `come_sail_away::map`). These lack only their host's wiring.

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
- src/ui/enhanced/enhancedShop.js: DONE for shopBundleRows and shopHeldAny (`shop_bundle`). PORTED ELSEWHERE: the
  window and its pure words (dfo-ui-enhanced `goods::shop`), the wares and closure (dfo-netrest `laws::shop`). A
  ware's name (shopWareName) and a kind's word are the host's text: `shop_bundle_rows` takes them in. The rest is
  NOT REACHED: not in this item.
- src/ui/enhanced/enhancedPass.js: DONE for the folios' states (`pass_folio`). PORTED ELSEWHERE: passCannot's
  window form and passLandingPage (dfo-ui-enhanced `menu::enhanced_pass`). The covers, lock and PASS_CSS are DRAWING.
- src/systems/sigil/sigilSetPowers.js: DONE for setCastCost (`set_cast`). PORTED ELSEWHERE: awakeTiersOf and
  setFold (dfo-tail `sigil::sets`). The rest is NOT REACHED: not in this item.
- src/systems/spellcost.js: PORTED ELSEWHERE (dfo-magic `cost`, with the modifiers listed above).
- src/ui/wareArt.js: PORTED ELSEWHERE (dfo-ui-marks `ware_art`); DRAWING.
- src/scenes/cityGuards.js: DONE for guardSeesPlayer (`guard_sight`). The rest is NOT REACHED: not in this item.
- src/scenes/ketch/ketchDeckHost.js: DONE for ketchPaletteRgb's read (`ketch_palette`). PORTED ELSEWHERE: the deck
  (dfo-hosts `ketch::deck`). The texture uploads are DRAWING.
- src/systems/naval/captainLedger.js: DONE (`ledger` for createCaptainLedger). PORTED ELSEWHERE: the ranks, perks,
  standingFor, newLog, newEther, wayOutOf, the restores, leagueWords and logLines (dfo-sysb `naval::captain_ledger`).
- src/systems/naval/harbourBoard.js: DONE for advance, expired and restoreContract (`ledger`) and contractLine
  (`office_page`). PORTED ELSEWHERE:
  compassWords and leaguesWords (dfo-sysb `naval::treasure_charts`). The board's offers (boardFor, takeContract,
  contractSites, marqueOffer, admiraltyOffer) are NOT REACHED: not in this item.
- src/systems/naval/harbourKeep.js: DONE (`capital_keep`: harbourKeep, CAPITAL_KEEPS, CAPITAL_WALLS' values,
  capitalKeep). PORTED ELSEWHERE: inCapitalWalls, townKeepField and townKeep's ask (dfo-sysb `naval::harbour_keep`).
  townWallOf, the walled town's line, is the host's (dfo-scene `makers::townwall`).
- src/world/solitudeRelief.js: DONE for onSolitudeRock and solitudeHeight (`capital_keep`). PORTED ELSEWHERE: the
  relief inside dfo-scene `makers::solitude` (crate-private). The rest is NOT REACHED: not in this item.
- src/scenes/shipyardHost.js: DONE for model's fleet, yard, refits and crew pages (`yard_pages`). PORTED ELSEWHERE:
  the ships page and SHIPYARD_PAGES (dfo-app `hosts::combat::sea`, dfo-tail `yards::shipyard`). The acts (buy, sell,
  summon, rename, refit, hire, payoff, role) are NOT REACHED: not in this item.
- src/scenes/harbourOffice.js: DONE for pageContracts and pageCharts (`office_page`). The office's acts (event,
  take, abandon, the marque and carrack, the exchange, the charts' reading) are NOT REACHED: not in this item.
- src/scenes/pvpFlagHost.js pvpFightLeft: PORTED ELSEWHERE (dfo-arena `pvp::flag`); its caller is WIRING.

## CLIENT-DECIDES

- `fleet::materials_for` / `take_materials`: CLIENT-DECIDES: src/systems/fleet.js:327 - which stores pay a refit (and
  which pieces are melted down) is the client's.
- `port_sites::port_sites_on` / `port_site`: CLIENT-DECIDES: src/world/portSites.js:462 - every client stands the
  shipyard and lighthouse itself, off the layout alone.
- `raid_live::RaidLive::tally`: CLIENT-DECIDES: src/systems/raidingParties.js:843 - the deaths my machine counts toward
  a raid.

- `out_cold::exhaustion_outcome`: CLIENT-DECIDES: src/systems/rest/rest.js:132 - the health a collapse takes and the
  hour's rates.
- `set_cast::set_cast_cost`: CLIENT-DECIDES: src/systems/sigil/sigilSetPowers.js:1139 - what Mora's set takes off a
  spell's magicka.
- `ledger::CaptainLedger::deed`: CLIENT-DECIDES: src/systems/naval/captainLedger.js:311 - a crown's regard moved by the
  client's own fights.
- `ledger::CaptainLedger::{contract_event, expire_contracts}`: CLIENT-DECIDES: src/systems/naval/captainLedger.js:396,
  :427 - a harbour contract ended and its purse logged.
- `yard_pages::yard_page`: CLIENT-DECIDES: src/scenes/shipyardHost.js:211, :278 - the shipmaster's offer for a ship and
  a recruit's price.
- `guard_sight::guard_sees_player`: CLIENT-DECIDES: src/scenes/cityGuards.js:704 - whether a guard sees a known
  criminal, and so stops them.

## What stays the host's

- A foe is the host's: `raid_live` holds its id and asks whether it is dead and left a body. A counted death's effects
  on its raid (the kill, the boss down, the leader fallen, the cleanse) and tookStaffBoss's `bossUp` mark are the raid
  book's, from `tally`'s and `adopt`'s answers.
- A ship's marks and her deed item ride beside the ledger's record (see `fleet`'s module doc).
- `upgrade_cost` answers None on a fractional metal tier, where the JS throws.
