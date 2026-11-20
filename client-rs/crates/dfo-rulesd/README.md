# dfo-rulesd

The rule files dfo-rulesc did not reach: the 131 files of the rulesc triage
(`/mnt/project-files/rust-client/rulesc-triage.md`) marked RULE that no crate named, and the JS dfo-rulesc waited on
(its README, "Waiting on JS").

`conformance/rulesd.fixture.mjs` runs each `conformance/rulesd/<part>.mjs` against the real JS and writes
`fixtures/rulesd/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulesd` holds every case to it.

## net (src/net)

Tests are `tests/net_*.rs`; parts are `conformance/rulesd/net_*.mjs`.

Ported:

- `net::recipe_law` (recipeLaw.js: RECIPES as `src/net/recipes.json`, generated from the JS and held to it, and its
  reads), `net::temper_law` (temperLaw.js), `net::master_law` (masterLaw.js), `net::product_record` (productRecord.js:
  the record's shape and reads; minting and verifying the Ed25519 signature are the service's).
- `net::patron_law` (patronLaw.js: the draws, odds, caps, worth, an hour's buys and the hours to reckon).
- `net::realm::own_uses` (ownUses.js and ownedFields.js applyOwn, which dfo-rulesc waited on).
- `net::realm::quest_book` (questBook.js's reads: the book's sanitizer, keys, rooms, steps, gold left) and
  `net::realm::quest_kept` (questKept.js).
- `net::caravan_visit_link` (caravanVisitLink.js: caravanStands and caravanRecordOf; the link itself is glue).

Skipped, the server's alone (the client imports only what is already ported): overworldLaw's ledger (owLedgerOf,
owFold*, owPrune, toWelcome, the id lives: imported by server/src/index.js and cellHandover.js; the page's
owIdInCell, owRowInCell and owRowSane are dfo-net relay laws); madeGrant (server/src/homeMade.js, characterHome.js,
game-server, server-account; the page reads only MADE_PER_ENTRY, in dfo-sysa made_words).

Skipped, already in a crate: egAscent (dfo-loot), questlineClaims (dfo-quest), backoff (dfo-net), deathToll (dfo-sysa
death_penalty), spoilBook (dfo-rulesc).

Skipped, glue: royalSession, sailingCabinLink, wildInsureBook, wildInsureSlot (sessions, retries, a module slot).
worldDataPatch is a world-data format over BLOCKS.BSA (worldDataJson is not ported); it is no rule.

## systems, combat, characters

- `systems::skills` (skills.js skillUseGain with skillSoftcap.js's real-use and movement weights).
- `systems::bounty::bounty_quarry` (bountyQuarry.js: a climate's land wild, past the Bay too).
- `systems::item::item_transfer` (itemTransfer.js: the take, store and gold-drop plans, the split box, the quest twin
  and refusal, the move; inventory.js splitStack is the host's closure, the quest machine's answer the host's).
- `combat::weapon_rig` (weaponRig.js's host wiring: envAttack, the empty quiver's sheathe, the sheathe flip and its
  draw sound, the owed pellets, the muzzle ray, the climb's lowering; the drawn parts are dfo-fpview's).
- `characters::thunderlock_ids` (thunderlockIds.js: templates, archives, span, orb archive; the orb's colour is
  drawing).

Skipped, already in a crate: equipRules (dfo-items equip), pvpDeclare and pvpPotions (dfo-combat damage::pvp),
moveScanner (dfo-motor), dwarvenDragonId (dfo-actors enemy::dragon).

- `systems::decor::pack` (decor/decorPack.js decorPackTake and decorPackGive, which dfo-rulesc waited on).
- `systems::card::card_pack_acts` (cardPackActs.js: a pack bought at a tavern's seat and opened off a list; the purse
  is the host's closure, the haggle the host's skills).

- `systems::reforge` (reforge.js: the salvage, the Reforge's, the hone's and the Imbue's prices and refusals, the
  sockets' setting, unsetting and extraction, the Imbue, and the presses made on a payer's pack and purse; court.js
  totalGoldAmount and deductGold on `Payer`). The shard stack's mint is the host's closure. The Imbue's law check is
  dfo-items' item law (`itemFindings`, which loot.js registers as `itemLawFindings`).
- `systems::enchant_catalogue` (enchantmentCatalogue.js's pickers: settings, forced rows, exclusions, primaryPickerList,
  primaryPick, pickEnchantment, removeEnchantment). The names a secondary list sorts by are the caller's.
- `systems::item::item_acts` (itemActs.js CRAFT_RULES: hone, reforge, imbue, gemSet, gemUnset, gemExtract, curseLift,
  imprint, salvage, fletch, potionMix and cook; inventory.js removeOne). The fletch uses dfo-sysa's arrow mint with
  its own yield, the mix dfo-rulesc's cauldron and the cook dfo-travel's cookFood. The Rust client sends the act and
  lays the answer through dfo-rulesc craft_book.
- `systems::smith_mint` (smithItems.js mintPiece with every kind, mintMarketPiece, asMinted, pieceOfRecipe,
  temperItem, essenceReforgeRefusal, reforgeItem; foragingInstall.js createForagingItem's tool rows; cookItems.js
  mintDish). A host sets `recipe_hook()` on its ladder so a Masterwork's mark names it.

Not reached:

- itemActs.js CRAFT_RULES enchant (enchantRule): it needs enchanting.js applyEnchantments, whose doEnchantedPayloads,
  equip.js unequipItem and classicEnchantmentType have no Rust port. Grepped by JS name and snake_case across
  client-rs/crates: none. makerKeepsName is only in dfo-ui-enhanced.

Found while porting: dfo-sysa `fletching::fletch_yield` reads the Arrow's Roleplay & Realism-patched weight (0.1 kg);
the JS reads the classic row (0.25 kg), so with the mod on dfo-sysa makes 2.5 times the arrows. `item_acts` keeps its
own yield until dfo-sysa reads the classic row.

## CLIENT-DECIDES (the top-level ports; the server should own them)

- `src/combat/weapon/weaponRig.js:2663` envAttack: the swing's bash roll on a door is the page's. The server needs
  the door's state and the swing as an act.
- `src/systems/skills.js:312` skillUseGain: offline the page adds its own skill uses. Online the home weighs them again
  (`net::realm::own_uses`); offline nothing does.
- `src/systems/item/itemTransfer.js:583` applyTransfer (and the plans at `:295`, `:344`, `:416`): offline the page
  moves pieces and gold itself. The home's piece book must see each move.
- `src/systems/card/cardPackActs.js:36` packBuyRule: offline the page takes the price from its own purse. The judge
  runs the same rule online; the draw in `:45` packOpenRule is the act's seeded source, the same on both ends.
- `src/systems/reforge.js:119` salvagePiece, `:132` salvageMany, `:252` honePiece, `:431` setGemPiece, `:457`
  unsetGemPiece, `:478` extractGemPiece and `:502` reforgePiece: offline (no craft door served) the page breaks,
  rolls, sets and pays itself (ui/enhanced/enhancedInventory.js, scenes/worldModes.js). The judge runs the same press
  through CRAFT_RULES online; offline nothing referees the shards, the gold or the roll.
- `src/systems/reforge.js:320` imbuePiece: offline the Reforge door (ui/reforgeDoor.js) rolls and pays itself. Online
  the judge runs CRAFT_RULES imbue.
- `src/scenes/camps.js:658` cookFood and `src/ui/potionMakerWindow.js:293` mixCauldron: offline the page cooks and
  mixes on its own pack. Online the judge runs CRAFT_RULES cook and potionMix; offline nothing referees the spend.
- `src/systems/smithItems.js:461` temperItem and `:522` reforgeItem: the page lays the service's answer on its own copy
  of the piece. The service already decides the quality and the seed; the home must lay the piece itself.
- `src/systems/loot/lootCurse.js:58` liftCurse (`systems::item::item_acts` curseLift): offline the page lifts the
  curse and takes the gold from its own purse. Online the judge runs CRAFT_RULES curseLift; offline nothing referees it.
- `src/systems/loot/lootImprint.js:65` imprintPieceOf (`item_acts` imprint): offline the page spends its own shards
  and gold and lays the record. Online the judge runs CRAFT_RULES imprint with the codex it holds.
- `src/systems/fletching.js:26` fletchYield and `:35` fletch (`item_acts` fletch, dfo-sysa fletching): offline the
  page takes the wood and adds the arrows it counts. Online the judge runs CRAFT_RULES fletch.

## quest and questlines (src/systems/quest, src/systems/questlines, topicTree)

Each module below has a test, `tests/quest_*.rs`, that holds it to the JS. The tests read
`conformance/fixtures/rulesd/quest_*.json`, which `conformance/rulesd/quest_*.mjs` writes. The parts share
`quest_kit.mjs` and `tests/quest_kit/`, which parse the vendored quests headless.

Ported (Rust module -> JS file):

- `systems/topic_tree.rs` -> `systems/topicTree.js` (the talk window's topic lists, the quest topics, the save).
- `quest/clock_rules.rs` -> `quest/clock.js`, the parts dfo-quest does not have: clockCounts, waveIsAwaited, the
  online charge (raisedSince, charge, live, tick, days) and travelTimeSeconds (it uses dfo-travel's trip).
- `quest/quest_lists.rs` -> `quest/questLists.js`: the list tables, the guild and social pools, findQuestMeta, the
  draw and the one-time record.
- `quest/offer_flow.rs` -> `quest/offerFlow.js`: the social, named, coven and guild doors, the picker's prune (C#'s
  index bug kept) and the answer. The quest and the machine come in through `OfferHost`.
- `quest/foe_line.rs` -> `quest/questFoeLine.js`, with questTitleOf from `ui/quest/questRail.js`.
- `quest/stamps.rs` -> `quest/questStamps.js`: the `'legacy'` shift, markOwnClock and questBlockOnOwnClock.
- `quest/qae.rs` -> `quest/questActionsExtension.js`: the parse of all four actions, RaiseTime's seconds, the fatigue
  that is left, and possesses and handsover over the host's pack and wagon.
- `quest/no_asks_again.rs` -> `quest/noAsksAgain.js`: namesOf, the three No laws, sheetReadTasks and the askAgain
  plan. Task.clear is pub(crate) in dfo-quest, so the machine applies the plan.
- `quest/resource_behaviour.rs` -> `quest/resourceBehaviour.js`: the tick and click law, which returns effects for
  the host to apply.
- `questlines/ladders.rs` -> `questlines/qlLadders.js` (it uses dfo-society's guilds and dfo-quest's sheets).

Skipped, already in a crate (dfo-quest):

- `task` -> parser and quest.
- `questResource` -> resource.
- `symbol` -> text.
- `shareActions` -> share.
- `onlineRepute` -> `share::repute_gated`.
- `questRepute` -> `quest::QUEST_SUCCESS_REP`.
- `mainSpine` -> lifecycle.
- `qlState` -> `questlines::state`.
- `qlFamilies` QL_FAMILY_NAMES -> `questlines::sheets`.
- `qlEliteFoe` eliteFoeSlainIn -> `questlines::acts`.
- `qlLaw` -> `questlines::law`.
- `qlLines` (all but opensWords) -> `questlines::lines`.
- `qlLineRunner`'s core, letterOnItsWay included -> `questlines::layer`.
- `questStamps` shiftQuestStamps (own true or false) -> save; questDataOnThisClock -> share.

Skipped, glue:

- videoQueue: an async promise chain.
- qlEliteFoe hearEliteFoesIn: a kill listener.
- qlLaw questlinesOn and startStamp: a prefs read.

Not reached in the first run, ported in the second (below): sceneMount, markerCuration, questRepair, and qlLineRunner's
rows and waitingWords and qlLines' opensWords.

CLIENT-DECIDES (ported; the server should own them):

- `src/systems/quest/questLists.js:273`: selectQuest's draw. The server needs to roll it.
- `src/systems/quest/offerFlow.js:364`: the client starts the accepted quest. The server needs the offer and the
  answer.
- `src/systems/quest/resourceBehaviour.js:222` and `:225`: a death trigger zeroes the foe, and the kill counts. The
  server needs to judge the kill.
- `src/systems/quest/resourceBehaviour.js:358`: a clicked quest item goes to the pack. The server needs to see the
  transfer.
- `src/systems/quest/questActionsExtension.js:151`: RaiseTime raises the character's clock.
- `src/systems/quest/questActionsExtension.js:195`: the fatigue is written.
- `src/systems/quest/questActionsExtension.js:265`: handsover takes the items. The server needs it as an act.
- `src/systems/quest/noAsksAgain.js:285-286`: the client re-arms a prompt's task.

DEAD? (src imports nothing of these; only tools and tests use them):

- qlFamilies LIST_GROUP_FAMILY and UNLISTED_FAMILY: used in tools/qlCheck.mjs, tools/qlSheetDraft.mjs and the
  ql1_sheets and start1_bay tests.
- qlLaw BINDING_KINDS and bindingSymbols: used only in tools/qlSheetLaw.mjs.

## quest and questlines, second run (sceneMount, questRepair, markerCuration, the questlines rows)

Each module below has a test, `tests/quest_*.rs`, that holds it to the JS. The tests read
`conformance/fixtures/rulesd/quest_*.json`, which `conformance/rulesd/quest_*.mjs` writes. The walk, repair and
curation parts parse the vendored quests on both sides (`quest_kit.mjs`, `tests/quest_kit/`) and give them the same
seeded state; the world's answers (rays, packs, dungeon builds, the map) are recorded stand-ins that the Rust side
replays.

Ported (Rust module -> JS file):

- `quest/scene_mount.rs` -> `quest/sceneMount.js`: the mount's walk over the site links (`MountHost` stands each
  target; a load stands no foe; a foe stands while kills < spawns; the per-link snapshot quirk kept), the billboard
  pick, the marker's scene position, `sceneMarkerOf`, the stand box and activation targets, the backstop, crowd-clear
  and beside spots, `freeQuestStand` and PlaceFoeFreely's ring. The double-stand guard compares quest uid and symbol
  name: after the JS's relink, the same symbol object means exactly that.
- `quest/quest_repair.rs` -> `quest/questRepair.js`: the put-back plan (targeted names, gone on purpose, placement
  intents), the links, the reveals, the topics, the mount, the online, moved-layout and built-dungeon re-lays, and the
  repair's line. dfo-quest's `assign_quest_resource` and `create_site_link` are crate-private, so the pin and the
  link come in through `RepairHost`, with the map, topics, pack and dungeon reads.
- `quest/marker_curation.rs` -> `quest/markerCuration.js`: the curated-marker table, `curatedMarkerSpot`,
  `curateSiteMarkers` (the old position kept as `curatedFrom` in the marker's saved fields) and `mendedFoeSpot`. The
  pack registry's answer comes in as `carries(pack, file)`.
- `questlines/line_rows.rs` -> `questlines/qlLineRunner.js` rows and waitingWords, and `questlines/qlLines.js`
  opensWords. It reads dfo-quest's layer records; the step quests and the refusals come in as closures. The lines'
  leads and givers are a table here, because dfo-quest's `Line` has no lead or giver.

Skipped (glue or DRAW):

- sceneMount `sceneMarkerMover` and `rideSceneMarker`: they read the ActionSystem's live object and write the stand's
  draw batch.
- freeLodgedFeet (characters/foeSpacing.js) is not ported: it reads which side of a face a ray met, and dfo-motor's
  `RayHit` does not carry that. `free_quest_stand` takes it as a closure.

Departures (named in the modules):

- The JS's dangling-quest throw in the walk has no Rust case: dfo-quest keeps each link in its own quest.
- The repair matches an item given to a foe by its symbol, because dfo-quest queues symbols, not world items.
- `site_marker_spots` sorts a NaN distance last. The JS's order for that case depends on the engine.
- The repair and relay functions take `impl IntoIterator<Item = &mut Quest>`. dfo-quest's `Machine` has no
  `iter_mut`, so a host that holds a Machine calls the one-quest functions through `quest_mut`.

CLIENT-DECIDES (ported; the server should own them):

- `src/systems/quest/questRepair.js:133`: the repair pins a quest's resource to a marker again. The server needs to
  re-place it and send the placement.
- `src/systems/quest/questRepair.js:363`: the repair makes a site link. The server needs to own the quest's links.
- `src/systems/quest/sceneMount.js:534`: PlaceFoeFreely rolls a quest foe's spawn spot on the client's dice. The
  server needs to roll it, or check the spot.

DEAD?: none. Each export is read in src, or in its own file by an export that src reads.

## systems (the other src/systems files)

Each module names its JS file. The tests are `tests/sys_*.rs` and the parts are `conformance/rulesd/sys_*.mjs`.

Ported (Rust module -> JS file):

- `systems::naval::deck` -> naval/navalDeck.js (the whole deck: build, heights, pieces, keep, nearest, land, rail,
  spots, A* path; also dfo-sea's crew `Deck`).
- `systems::naval::director` -> naval/navalDirector.js (class draws, weights, clocks, waters, seed base, the director).
- `systems::naval::shot_kinds` -> naval/shotKinds.js (FIRE_MOST, shotCode, the fire chance, the rig's fire, nextShot).
- `systems::naval::harbour_book` -> naval/harbourBook.js (portRingReach, HARBOUR_TOWN_ORDER, harbourReady).
- `systems::camp_encounters` -> campEncounters.js (factions, anchor spot, window, rolls, group composition).
- `systems::ayleid_stones` -> ayleidStones.js (useWelkyndStone, varlaMends, useVarlaStone).
- `systems::town::seats` -> town/townSeats.js (seats of a location, the book, the Tamriel seats, replaceSeats,
  lookups, totals).
- `systems::wild::remains_waypoint` -> wildRemainsWaypoint.js (the mark: read, text, due, mine kept/forgotten).
- `systems::smith_items` -> smithItems.js (the repair kits: reach, mends, ceiling, targets, use, the field kit; the
  crafted and stored lines).
- `systems::thunderlock` -> thunderlock.js (pelletCount, spendPellet, pelletFindStack and the find's constants).
- `systems::come_sail_away::items` -> comeSailAway/comeSailAwayItems.js (boatItemName, boatItemMessage,
  repairPartsWeights, mintShelfBoatUids, assignVariantsToShopItems).
- `systems::come_sail_away::leaves` -> comeSailAwayHulls.js VARIANT_NAMES and peaceWay.js peaceWayOf.
- `systems::front_words` -> frontWords.js frontCardLine.
- `systems::player_death` -> playerDeath.js (the cries, PlayerDeathSequence).
- `systems::service_acts` -> serviceActs.js (factionStanding, covenDraw, summonWay, tavernSeat, liveRooms and the
  three SERVICE_RULES: summon, donate, rentRoom). The clock, the weather's word, the haggle and the knightly order are
  the host's (`ServiceWorld`). The donation's favour (guildActs.js donatedFavour) is the judge's alone.
- `systems::act_place` -> actPlace.js (actSeated, actPlaceOf with the judge's reader or none) and court.js's purse
  (totalGoldAmount, deductGold).
- `systems::station_fee_acts` -> stationFeeActs.js (stationFeeRefusal, STATION_RULES) and stationLaw.js feeSplit.
- `systems::portal_acts` -> portalActs.js (PORTAL_RULES portalBuy) and portalStone.js buyPortalStones. The stone's
  mint (gateSpoils.js portalStones) is the host's.
- `systems::court_acts` -> courtActs.js as the client runs it: PLEAS, COURT_RELEASE_MINUTES, the court's answer
  (`CourtTold`), and both rules, which refuse on the client (it sets no place reader, so no court has a region).
- `systems::chargen_apply` -> chargenSession.js applyCreationExtras and finishChargen, on the JS entity as a Value:
  chargen.js applyCharacter, startingSpells and healOtherSpell, customClass.js customSpellSetIndex, factionRep.js
  createFactionRep and attachFactionRep, biography.js applyBiographyEffects (the list, over dfo-sysa's one effect,
  with the IT items minted through dfo-loot), and rriSpells.js assignSkillSpellbook as the RRI assigner (dfo-realm
  picks). The region walk is dfo-realm `bootstrap_region_power` on the page's die and the DFRandom stream.
- `systems::sea_legs_mend` -> travel/seaLegsMend.js (mendSeaLegs, MEND_PAD) and naval/seaLanes.js subWay. The kernel's
  sea and the planner's water are closures. `pixelOf` keeps the JS's `499 - row` as it stands.
- `systems::decor::stranded` -> decor/homeStranded.js (keepStrandedHomes, bringStrandedHome, dropGhosts).

Skipped, already in a crate:

- revenant/revenantCompanions.js, revenantArts.js, revenantFate.js: dfo-tail `revenant::{companions, arts, fate}`.
- survival/switch.js: dfo-rulesc `systems::survival::switch`.
- arenaKit.js: dfo-arena `arena::small` (the refusals). onTheSand, strip and restore change live entities (glue).
- arenaQuiver.js: dfo-arena `arena::small` (mark_quiver, quiver_owed).
- decorFavourites.js: dfo-tail `decor::store`. The rest is storage.
- decorItems.js decorDescriptorOf and decorOwnBackLine, homeStranded.js strandedBackLine: dfo-tail `decor::furnish`.
- egLordArms.js: dfo-loot `spoils::elite`.
- restItemRows.js: dfo-travel `rest_items`.
- errandList.js: dfo-tail. errandServed.js is glue, and its errandHaulNow is in dfo-tail `revenant::errands`.
- legalBands.js: dfo-quest `macros`.
- legacy/settings.js, facePose.js, houseName.js: dfo-tail `legacy::leaf`.
- upkeepSwitch.js: dfo-trades `upkeep`. yardMend.js: dfo-trades `wagon::mend`.
- starglassRow.js: dfo-events `starfall::spoils`. ladenRest.js: dfo-sea `boat`.
- comeSailAwayHulls.js (except VARIANT_NAMES): dfo-sea `boat` and `tables`. peaceWay.js PEACE_WAY and peaceShare:
  dfo-sea `boat`.
- shotKinds.js (the rest): dfo-sea `gunnery` and `captain`.
- frontWords.js frontTimerRows, frontDayAt and frontDayStartMs: dfo-events `board::timers`.
- guildNpcServices.js: dfo-society `guild_services`.
- thunderlock.js and pistolet.js createThunderlock, createPistolet and createPellets: dfo-loot `spoils::kit`.
- town/townEcon.js: the law is townEconLaw.js, in dfo-netrest `laws::town_econ`. createTownEcon is the host's facade
  over it (glue).
- deepWatersFishItems.js fishSpeciesOfItem: dfo-worldrules `fish` (species_of_template, is_fish_template_index).

Skipped, glue or DRAW (why):

- tongueDoor.js and courtRulesDoor.js: listener doors.
- containerLoot.js and realmActRules.js: registries and dispatchers.
- ownGlyphs.js, appStorage.js, shipBuildsKept.js, landPiecesKept.js: storage and cache keys.
- homeDecorCap.js: async session state.
- deepWatersFishRows.js: vendored data rows.
- spireKit.js: registered host callbacks. Its clamps are the callbacks' guards.
- trainAct.js: async realm acts. The judge rules the session.
- spoilHome.js: the home session's ask and retry loop. The server rolls the spoils.
- packWatch.js: the pack's sync with the home's piece book. The book's shape is dfo-rulesc `piece_book_shape`.
- planSlices.js: a per-frame budget scheduler.
- serverFields.js: writes the server's fields into the page entity and wakes page systems. The field list is
  dfo-rulesc `save_owners` (serverFieldsOf).
- testRoom.js: dev presets, URL parameters and save-slot reads.
- foragingInstall.js: template registration, hooks, console command and use dispatch. The law is dfo-travel
  `forage_loot` and `foraging`.
- rriIndex.js: sprite geometry (DRAW).
- thunderlock.js and pistolet.js: pictures, icons, sounds, URLs, the muzzle light (DRAW).
- decorItems.js decorItemFlat, decorStandOf, decorMountOf, decorMountDye, decorMountItem, decorMountDyeTarget,
  decorOwnEntry: picture, dye and panel-row choice (DRAW/UI).
- harbourBook.js book and findHarbour: they read the terrain sampler and shipLife.js findHarbour, which no crate ports.

Not reached (why):

- chargenSession.js's host pieces, which `ChargenHost` hands in: startingGear.js assignStartingEquipment (the kit;
  dfo-sysb `starting_gear` holds the rolls, not the pack and equip writes), provinceFactions.js
  provinceFactionRecords and factionFile.js customFactions (the records, as Values), characterId.js mintCharacterId,
  ui/chargen.js handHeroGenderToGrammar (DRAW) and clearWorldDataVariants (page state). The loaders and the window
  are glue/DRAW.
- courtActs.js on the judge (a place reader set): court.js startCourt, pleas, guildRescue and the standing book
  (standing.js, lawActs.js bookOnSheet). The server holds the legal standing; the client's run refuses.
- serviceActs.js knightFree's journeyAct.js orderHomeRegion: the host hands it in (`Knight::home`); no crate ports the
  ground's order regions.
- comeSailAwayItems.js mintBoatItem, mintDeed, mintParts: no crate's item table holds template rows 1320 and 1321.
- deepWatersFishItems.js createFishItem and normalizeFishItems: no item table holds the fish templates (9001-9007).
- decorItems.js decorItemName: waits on recipeLaw.js markedName and the MAGIC.DEF artifact names. trophyItemName is
  in dfo-trades.

CLIENT-DECIDES (ported; the server should own them):

- `src/systems/naval/navalDirector.js:350` step: which ships spawn (traffic, encounters, relief, legends) and which
  despawn. The server needs the waters, every player's place, the open-water test and the notoriety.
- `src/systems/campEncounters.js:262` rollGroupComposition (and the timer and chunk-load rolls): which foes come and
  how many. The server needs the encounter table, the place and the sky's minute.
- `src/systems/ayleidStones.js:99` useWelkyndStone and `:119` useVarlaStone: the magicka restored and the pieces
  mended. The server needs the worn pieces and the stone's use as an act.
- `src/systems/smithItems.js:574` useRepairKit and `:679` maybeAddFieldKit: a piece's condition change and a field
  kit's drop. The server needs the kit, the target and the pack.
- `src/systems/thunderlock.js:225` spendPellet and `:439` pelletFindStack: ammunition spent and a find's size. The
  server needs the shot and the find's roll.
- `src/systems/foraging/foragingInstall.js:256` useForagingTool (offline yields on the page's die): the server needs
  the climate, the stats and the tool's use.
- `src/systems/chargenSession.js:264` finishChargen and `:197` applyCreationExtras: character creation on the page's
  die. The rolls are the biography's (biography.js:128, the IT items' quality and the r/rf changes), the starting
  kit's (startingGear.js:85), and the region power walk's (regionPower.js:643, 24 passes of Math.random and DFRandom
  over every faction). The server should roll and build the character from the career and the answers.
- `src/systems/serviceActs.js:166` summonRule, `:210` donateRule and `:267` rentRoomRule, offline (the page's own run):
  the gold paid, the summoning's roll, the favour's roll (`:217`) and the bed (`:304`). Online the judge's answer
  stands. The server needs the act, the seat and its seed, as it has now.
- `src/systems/portalActs.js:18` portalBuyRule, offline: the shards spent and the stones minted. The server needs the
  pack and the act.
- `src/systems/stationFeeActs.js:18` stationFee, offline: the fee taken off the coin and the letters. The server needs
  the station and the save's gold.

DEAD? (exported, no caller outside tests):

- `src/systems/campEncounters.js:363` rollCampEncounterOnChunkLoad: only test/systems/camp1_groups.test.js. The host
  calls the plural rollCampEncountersOnChunkLoad.
- `src/systems/town/townSeats.js:220` seatTotals: only test/net/seat1a_client.test.js.

## ai: the enemy motor, its brain and its routes (src/ai)

Under `src/ai`, each module names its JS file. Tests are `tests/ai_*.rs` (shared kit `tests/ai_kit`); parts are
`conformance/rulesd/ai_*.mjs`, all on one level (`ai_level.mjs`: a floor, a wall with an action door, a 2 m ledge, a
ramp, a pillar, a 7 m tower) built on collider.js and on dfo-motor's real `Collider` alike. The dice are recorded
mulberry32 rolls, replayed per frame.

Ported:

- `ai::enemy_motor` (characters/enemy/enemyMotor.js): the whole `EnemyAI` class (senses, stealth and the illusion
  re-roll, the target machine hook, the classic tick and destination, the detour sweep, fall and obstacle checks, door
  opening, knockback, gravity, water and flight, flee, walkTo, follow and its crumb trail, seat, puppet resume, origin
  offset, HeightAdjust) and every exported law (stealthChance, stealthMinute, wouldBeSpawnedInClassic,
  blockedByIllusionEffect, withinYaw, turnTowards, yawOf, enemyMoveSpeed, foeFrameDt, rotY, openDoorsStep,
  canSeeTarget, canHearTarget). Hosts answer through `MotorHost`; the brain through `Brain`; a subclass through
  `Seam` + `StepTail`. Held on 1444 law cases and 20 scripted runs, one far past the Iliac Bay on a sloped terrain.
- `ai::tactics_brain` (ai/tactics.js, the brain half): `TacticsBrain` holds the module state (the clock, the token
  boards, the noted player, the live marks, `Math.random` as its die): tacticsStep, breakWindup, windupStruck,
  beginRoar, the ring, kiting, backoff, the wind-up, chain, charge, leap and landing machine, overreach and stagger,
  aimed shots, the token boards (tokensOut, boardsHeld, onTacticsBoards, release, reset, offset), windupHolds,
  overreachOpen, poiseTrack, foeGlint, staggeredNow, overreachedNow and their blow-taken mods (`tell_taken_mult`),
  blowPool, signatureReaches, gapCloses, aimsShots. Uses dfo-actors `ai::tactics`, `ai::tells`, `ai::foe_blows`.
  Held on 784 cases and six scripted fights (3 400 frames, Enhanced AI on): every foe's motor and brain state, the
  dice, the boards, the poise track and the glint, each frame.
- `ai::enhanced_motor` (ai/enhancedMotor.js): `EnhancedEnemyAi` holds an `EnemyAi` and its `Route` and steps it
  through the seam (the route's destination, the follower's route, the step tail's repath and stuck watch with its
  fall-checked nudge, the off-mesh goal hook), standAt, resumeLive, `nav_walkable` (walkmask or spans), `NavWorld`
  (makeNavWorld). The bake is dfo-actors `nav::bake` (`bake_here`, `hydrate_here`) on the run's recorded soup.
  Held on 600 navWalkable cases and ten runs (fresh and hydrated bakes, a starved budget, an epoch bump, a late bake,
  a follower, an off-mesh goal, an island, two stuck foes, one run far past the Iliac Bay).

Skipped, already in a crate: isBackFacing (dfo-combat technique::aim), FALL_CHECK_DROP (dfo-actors enemy::spacing;
re-declared as a constant beside the fall check), the tactics numbers, BrainState, poise_track, foe_glint,
poise_meter, is_coward and COWARD_CLASSES (dfo-actors ai::tactics), the tell law and blow shapes (dfo-actors
ai::tells), the live blow board (dfo-actors ai::foe_blows), findPath and the bake (dfo-actors nav).

Skipped, glue: `withTacticsScope` and the scope WeakMap (tactics.js:160): the server's per-seat board swap; a server
holds one `TacticsBrain` a seat instead. `tacticsSwitchOn` reads a UI pref: it is `TacticsBrain::switch_on`.
`registerBlowTakenMod` is a registry: the two mods are the plain function `tell_taken_mult`. enhancedMotor's
`navBroken` latch catches a JS throw; the Rust route code cannot throw, so it is not kept. The `console.warn`s.

Not reached: none. Two limits, marked `shortcut:` in the code:

- HeightAdjust's trigger (`collidedSides`, enemyMotor.js `_move`, and enhancedMotor's nudge) reads collider.js
  move's `sides`, which dfo-motor's `MoveOut` does not carry: the door crouch never starts in Rust. The parts strip
  `sides` on the JS side too; `height_adjust_crouches_and_stands` holds the law on its own.
- The follow trail's crumb is compared by value, where the JS compares array identity (enemyMotor.js `_trailGoal`).

CLIENT-DECIDES (ported; the server should own them):

- `src/ai/tactics.js:497` tacticsStep: who of a room's foes strikes, shoots, waits, kites or winds up. The server
  needs the room's foes, each one's target and its feet, stepped on one clock with one die.
- `src/ai/tactics.js:1090` resolveLanding: whether a telegraphed blow hit, and its verdict and multiplier. The server
  needs the target's feet at the landing and the blow's shape.
- `src/ai/tactics.js:316` windupStruck: the stagger or break a blow buys on a wind-up. The server needs the blow's
  weight and the foe's poise.
- `src/characters/enemy/enemyMotor.js:1622` update (where a foe walks and whom it hunts), `:912` the stealth roll,
  `:685` the illusion re-roll, `:1179`/`:1200` the detour's dice. The server needs the level's
  collider and every seat's feet.
- `src/ai/enhancedMotor.js:184` `_repathToward` and `:224` `_stuckWatch`: the route a foe walks. The server needs
  the room's bake and the frame's path budget.

DEAD? (exported, no caller outside its file and the tests):

- `src/ai/tactics.js:149` resetTactics, `:183` boardsHeld, `:451` tokensOut, `:455` onTacticsBoards: test-only
  readers (36, 1, 7 and 1 test files; grep of src/, server/, game-server/, server-account/ finds no other caller).
- enemyMotor.js's and enhancedMotor.js's exported constants (FOLLOW_*, KNOCKBACK_*, DETOUR_*, REPATH_INT, STUCK_T,
  WP_REACH, and so on): read inside their own file and by the tests only. They are exported for the tests.
