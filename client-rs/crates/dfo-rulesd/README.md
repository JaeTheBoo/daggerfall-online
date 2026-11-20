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

Not reached:

- The enemy motor: characters/enemy/enemyMotor.js (EnemyAI), ai/enhancedMotor.js and the brain half of ai/tactics.js
  (tacticsStep, tacticsNow, breakWindup). About 4,100 lines of one stateful class over the collider; dfo-motor's
  `Collider` and dfo-actors' `nav::mesh` and `ai::tactics` types are ready for it. The brief for the port is
  `/home/user/wt/reports/brief-rulesd-motor.md`. The free disk fell under the 8 GB line before it could start.
- itemActs: its CRAFT_RULES are the judge's rules over reforge.js (hone, reforge, imbue, gems,
  salvage) and enchantmentCatalogue (primaryPickerList, primaryPick, pickEnchantment), which no crate ports. The
  Rust client sends the act and lays the answer through dfo-rulesc craft_book.

## CLIENT-DECIDES (the top-level ports; the server should own them)

- `src/combat/weapon/weaponRig.js:2663` envAttack: the swing's bash roll on a door is the page's. The server needs
  the door's state and the swing as an act.
- `src/systems/skills.js:312` skillUseGain: offline the page adds its own skill uses. Online the home weighs them again
  (`net::realm::own_uses`); offline nothing does.
- `src/systems/item/itemTransfer.js:583` applyTransfer (and the plans at `:295`, `:344`, `:416`): offline the page
  moves pieces and gold itself. The home's piece book must see each move.
- `src/systems/card/cardPackActs.js:36` packBuyRule: offline the page takes the price from its own purse. The judge
  runs the same rule online; the draw in `:45` packOpenRule is the act's seeded source, the same on both ends.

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
- `systems::service_acts` -> serviceActs.js (factionStanding, covenDraw, summonWay, tavernSeat, liveRooms).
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

- chargenSession.js applyCreationExtras and finishChargen: they run chargen.js applyCharacter,
  assignStartingSpells, startingGear.js, biography.js, factionRep.js and regionPower.js. No crate ports these yet.
  The loaders and the window are glue/DRAW.
- serviceActs.js SERVICE_RULES (summon, donate, rentRoom): they wait on actPlace.js actPlaceOf, court.js gold,
  journeyAct.js orderHomeRegion and guildActs.js donatedFavour.
- courtActs.js: waits on court.js (startCourt, plea, guildRescue).
- portalActs.js: waits on portalStone.js buyPortalStones and actPlace.js.
- stationFeeActs.js: waits on stationLaw.js feeSplit.
- seaLegsMend.js: waits on seaLanes.js subWay.
- smithItems.js mint, temper and reforge: they can now be built on this crate's `net::recipe_law`, `net::temper_law`,
  `net::product_record` and `net::master_law`, which landed beside them.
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
- `src/systems/chargenSession.js:197` applyCreationExtras: starting gear and biography rolls. The server needs the
  career and the answers.

DEAD? (exported, no caller outside tests):

- `src/systems/campEncounters.js:363` rollCampEncounterOnChunkLoad: only test/systems/camp1_groups.test.js. The host
  calls the plural rollCampEncountersOnChunkLoad.
- `src/systems/town/townSeats.js:220` seatTotals: only test/net/seat1a_client.test.js.
