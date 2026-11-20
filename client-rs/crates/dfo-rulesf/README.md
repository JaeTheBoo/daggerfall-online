# dfo-rulesf

The rules-side JS files that no crate named by full path (`left-rules.txt`: 312 files, about 60k lines in `src/net`,
`src/systems`, `src/combat`, `src/player` and `src/characters`). Each file is in one list below, by its full path.
`conformance/rulesf.fixture.mjs` runs each `conformance/rulesf/<part>.mjs` against the real JS and writes
`fixtures/rulesf/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulesf` holds every case to it.

How a file was sorted: its basename and its exported names were looked up in every crate. A file whose exports a
crate already ports is PORTED, and that module's doc now names the file by its full path. A file that draws or
plays sound is DRAWING, for the drawing track. A file with no rule (a registry, a door, a cache key, a frame budget)
is WIRING. The rest is ported here (DONE) or listed as NOT REACHED.

## PORTED (already in a crate)

The module named holds the file's exports; the drawing track's crates are cited here, not in their docs.

- `src/net/eliteGates/egAscent.js`: dfo-loot `left::eg_hall::ascent`
- `src/net/firmament/firmamentTree.js`: dfo-powers `firmament::tree`
- `src/combat/weapon/weaponWidget.js`: dfo-fpview `widget`
- `src/systems/survival/needs.js`: dfo-travel `needs`
- `src/combat/blood/bloodDecals.js`: dfo-combat `blood`
- `src/systems/revenant/revenantCompanions.js`: dfo-tail `revenant::companions`
- `src/systems/revenant/revenantArts.js`: dfo-tail `revenant::arts`
- `src/net/firmament/firmamentLaw.js`: dfo-powers `firmament::law`
- `src/systems/ambientLife/ambientFlight.js`: dfo-hosts `ambient_motion`
- `src/systems/quest/questShare.js`: dfo-quest `share`
- `src/systems/questlines/qlLineRunner.js`: dfo-quest `questlines::layer`
- `src/net/marksBook.js`: dfo-netrest `side::marks_book`
- `src/systems/soundscape/worldAir.js`: dfo-audio `scape` (drawing track crate)
- `src/net/wedSession.js`: dfo-netrest `laws::wed`
- `src/net/townEconLaw.js`: dfo-netrest `laws::town_econ`
- `src/systems/map/mapWaypoints.js`: dfo-rulesc `systems::map::waypoints`
- `src/net/shopLaw.js`: dfo-netrest `laws::shop`
- `src/net/noticeBook.js`: dfo-netrest `laws::books`
- `src/net/townEconBook.js`: dfo-netrest `laws::books`
- `src/net/renownTracker.js`: dfo-netrest `laws::renown_tracker`
- `src/systems/questlines/qlLines.js`: dfo-quest `questlines::lines`
- `src/systems/travel/townWalk.js`: dfo-rulesc `systems::travel::town_walk`
- `src/characters/equipRules.js`: dfo-items `equip`
- `src/systems/revenant/revenantFate.js`: dfo-tail `revenant::fate`
- `src/net/firmament/firmamentBook.js`: dfo-powers `firmament::book`
- `src/net/writBook.js`: dfo-netrest `laws::books`
- `src/systems/firmamentPowers.js`: dfo-powers `firmament::powers`
- `src/net/motherlodeBook.js`: dfo-netrest `laws::books`
- `src/player/travelCamera.js`: dfo-motor `camera::travel`
- `src/systems/travel/landPieces.js`: dfo-rulesc `systems::travel::land_pieces`
- `src/systems/quest/task.js`: dfo-quest `parser`
- `src/systems/levelClimb.js`: dfo-sheet `level`
- `src/systems/travel/travelViewFilters.js`: dfo-rulesc `systems::travel::view_filters`
- `src/systems/seasonsIliacBayAssets.js`: dfo-hosts `seasons`
- `src/systems/quest/questResource.js`: dfo-quest `resource`
- `src/systems/travel/travelDungeons.js`: dfo-rulesc `systems::travel::dungeons`
- `src/systems/comeSailAway/comeSailAwayItems.js`: dfo-rulesd `systems::come_sail_away::items`
- `src/systems/settings/settingsText.js`: dfo-rulesc `systems::settings::text`
- `src/systems/ambientLife/ambientGround.js`: dfo-hosts `ambient_motion`
- `src/combat/blood/bloodBleed.js`: dfo-combat `blood`
- `src/systems/settings/settingsDefaults.js`: dfo-realm `settings`
- `src/combat/blood/bloodGibs.js`: dfo-combat `blood`
- `src/net/journalPage.js`: dfo-netrest `side::journal_page`
- `src/systems/travel/travelGovernor.js`: dfo-rulesc `systems::travel::governor`
- `src/combat/gun/pistolStrip.js`: dfo-fpview `gun_art`
- `src/systems/travel/travelPorts.js`: dfo-rulesc `systems::travel::ports`
- `src/net/npcHallBook.js`: dfo-netrest `laws::books`
- `src/systems/deepWater/deepWatersFishItems.js`: dfo-worldrules `fish`
- `src/net/herald/heraldCard.js`: dfo-netrest `side::herald_card`
- `src/systems/soundscape/soundJobs.js`: dfo-audio `beds` (drawing track crate)
- `src/net/stationLaw.js`: dfo-netrest `laws::station`
- `src/systems/quest/questGuidance.js`: dfo-rulesc `systems::quest::guidance`
- `src/systems/introTheme.js`: dfo-audio `midi_out` (drawing track crate)
- `src/systems/quest/localizedQuest.js`: dfo-rulesc `systems::quest::localized`
- `src/net/chapterSheet.js`: dfo-netrest `side::chapter_sheet`
- `src/systems/quest/questPatches.js`: dfo-rulesc `systems::quest::patches`
- `src/net/royalLink.js`: dfo-netrest `laws::royal`
- `src/systems/firmamentLive.js`: dfo-powers `firmament::live`
- `src/net/tideLaw.js`: dfo-netrest `laws::tide`
- `src/net/motherlodeLaw.js`: dfo-netrest `laws::motherlode`
- `src/combat/gun/pistolLane.js`: dfo-fpview `gun`
- `src/systems/quest/shareActions.js`: dfo-quest `share`
- `src/systems/travel/travelPathMode.js`: dfo-rulesc `systems::travel::path_mode`
- `src/systems/roleplayRealism/rrRidingHost.js`: dfo-realm `realism::riding`
- `src/player/lockOn.js`: dfo-motor `camera::lock_on`
- `src/systems/enemyExpansion/dexSprites.js`: dfo-realm `dex::art`
- `src/net/oneSeat.js`: dfo-netrest `laws::one_seat`
- `src/net/refereeUses.js`: dfo-netrest `laws::referee`
- `src/systems/item/possessedItems.js`: dfo-rulesc `systems::item::possessed_items`
- `src/systems/livingWorld/regardClock.js`: dfo-society `lw_relations_full`
- `src/systems/naval/navalSounds.js`: dfo-audio `ears` (drawing track crate)
- `src/combat/blood/bloodSwitch.js`: dfo-combat `blood`
- `src/systems/travel/travelLairs.js`: dfo-rulesc `systems::travel::lairs`
- `src/systems/travel/seaMark.js`: dfo-rulesc `systems::travel::sea_mark`
- `src/systems/questlines/qlState.js`: dfo-quest `questlines::state`
- `src/systems/quest/castMarkers.js`: dfo-rulesc `systems::quest::cast_markers`
- `src/systems/soundscape/clipInstall.js`: dfo-audio `scape` (drawing track crate)
- `src/net/realm/standingReps.js`: dfo-rulesc `net::realm::guild_reps`
- `src/systems/questlines/qlPatches.js`: dfo-quest `questlines::sheets`
- `src/systems/ambientLife/ambientBody.js`: dfo-hosts `ambient_motion`
- `src/systems/quest/mainSpine.js`: dfo-quest `lifecycle`
- `src/combat/diverseWeapons/diverseWeaponsIcons.js`: dfo-actors `combat::diverse`
- `src/net/postLaw.js`: dfo-netrest `laws::post`
- `src/systems/dynamicSkies/dynamicSkiesAssets.js`: dfo-travel `skies`
- `src/systems/travel/regionChase.js`: dfo-rulesc `systems::travel::region_chase`
- `src/combat/twoHands/mixedArm.js`: dfo-combat `hands`
- `src/systems/weather/wetness.js`: dfo-travel `weather_front`
- `src/systems/travel/travelFarPlaces.js`: dfo-rulesc `systems::travel::far_places`
- `src/systems/upkeep/upkeepItemRows.js`: dfo-trades `upkeep`
- `src/systems/starts/startSite.js`: dfo-realm `starts`
- `src/systems/questlines/qlSheets.js`: dfo-quest `questlines::sheets`
- `src/systems/guild/guildNpcServices.js`: dfo-society `guild_services`
- `src/systems/arena/arenaKit.js`: dfo-arena `arena::small`
- `src/net/provinceNodes.js`: dfo-netrest `laws::province`
- `src/systems/rest/restItemRows.js`: dfo-travel `rest_items`
- `src/net/realm/spoilKills.js`: dfo-rulesc `net::realm::spoil_book`
- `src/net/profileCard.js`: dfo-netrest `laws::profile_card`
- `src/systems/online/onlineCheckpointClock.js`: dfo-realm `online::checkpoint`
- `src/systems/quest/onlineGuard.js`: dfo-rulesc `systems::quest::online_guard`
- `src/systems/travel/freePull.js`: dfo-rulesc `systems::travel::free_pull`
- `src/net/eliteGates/egCallSig.js`: dfo-netrest `elite::receipt`
- `src/systems/item/knownItemsOnly.js`: dfo-rulesc `systems::item::known_only`
- `src/systems/travel/pastBayTravel.js`: dfo-rulesc `systems::travel::journey_bits`
- `src/systems/quest/symbol.js`: dfo-quest `text`
- `src/systems/questlines/sheets/mainQuest.json`: dfo-quest `questlines::sheets`
- `src/systems/festival/festivalFoes.js`: dfo-trades `festival`
- `src/systems/questlines/sheets/questlines.json`: dfo-quest `questlines::sheets`
- `src/systems/levelEven.js`: dfo-sheet `level`
- `src/systems/item/itemJunk.js`: dfo-rulesc `systems::item::marks`
- `src/systems/spell/identifyRefund.js`: dfo-rulesc `systems::spell::identify_refund`
- `src/systems/eliteGates/spireOrrery.js`: dfo-events `elite::spire`
- `src/combat/friendlyFire.js`: dfo-combat `damage::rules`
- `src/combat/pvpDeclare.js`: dfo-combat `damage::pvp`
- `src/systems/levelCap.js`: dfo-sheet `level`
- `src/systems/animalAmbience.js`: dfo-audio `ears` (drawing track crate)
- `src/combat/gun/gunPlacement.js`: dfo-combat `gun::sheet`
- `src/systems/item/itemKinds.js`: dfo-rulesc `systems::item::marks`
- `src/systems/festival/festivalRows.js`: dfo-trades `festival`
- `src/systems/wagon/yardMend.js`: dfo-trades `wagon::mend`
- `src/systems/questlines/sheets/nobility.json`: dfo-quest `questlines::sheets`
- `src/systems/travel/journeyLine.js`: dfo-rulesc `systems::travel::journey_bits`
- `src/combat/pvpBuffs.js`: dfo-combat `damage::pvp`
- `src/systems/questlines/sheets/holyOrders.json`: dfo-quest `questlines::sheets`
- `src/systems/eliteGates/weirKeyRow.js`: dfo-events `elite::spire`
- `src/net/gsAddress.js`: dfo-wire `gs::pure`
- `src/systems/questlines/sheets/fightersGuild.json`: dfo-quest `questlines::sheets`
- `src/systems/questlines/sheets/commoners.json`: dfo-quest `questlines::sheets`
- `src/systems/quest/onlineRepute.js`: dfo-quest `share`
- `src/systems/lockpick/lockpickRow.js`: dfo-trades `lockpick::item`
- `src/net/mightLaw.js`: dfo-netrest `laws::might`
- `src/systems/travel/seaAsk.js`: dfo-rulesc `systems::travel::journey_bits`
- `src/systems/questlines/sheets/magesGuild.json`: dfo-quest `questlines::sheets`
- `src/systems/legalBands.js`: dfo-quest `macros`
- `src/player/cameraView.js`: dfo-motor `camera::view`
- `src/systems/questlines/sheets/knightlyOrders.json`: dfo-quest `questlines::sheets`
- `src/systems/item/armorVariant.js`: dfo-sysa `create_item`
- `src/systems/homeWords.js`: dfo-seats `home_rent`
- `src/systems/starfall/starglassRow.js`: dfo-events `starfall::spoils`
- `src/systems/questlines/sheets/daedra.json`: dfo-quest `questlines::sheets`
- `src/systems/questlines/sheets/thievesGuild.json`: dfo-quest `questlines::sheets`
- `src/combat/gun/gunHold.js`: dfo-combat `hands`
- `src/systems/questlines/sheets/darkBrotherhood.json`: dfo-quest `questlines::sheets`
- `src/systems/soundscape/townBeds.js`: dfo-audio `beds` (drawing track crate)
- `src/systems/questlines/sheets/vampires.json`: dfo-quest `questlines::sheets`
- `src/systems/questlines/sheets/merchants.json`: dfo-quest `questlines::sheets`
- `src/characters/areaNameBank.js`: dfo-society `lw_census`
- `src/net/serpent/serpentHoardLaw.js`: dfo-events `serpent::law`
- `src/systems/starts/startPlaces.js`: dfo-realm `starts`
- `src/systems/questlines/sheets/witches.json`: dfo-quest `questlines::sheets`
- `src/systems/questlines/patches/knightlyOrders.json`: dfo-quest `questlines::sheets`
- `src/systems/questlines/sheets/mods.json`: dfo-quest `questlines::sheets`
- `src/combat/pvpTriangle.js`: dfo-combat `damage::pvp`
- `src/systems/questlines/patches/commoners.json`: dfo-quest `questlines::sheets`
- `src/systems/questlines/patches/vampires.json`: dfo-quest `questlines::sheets`
- `src/systems/questlines/patches/nobility.json`: dfo-quest `questlines::sheets`
- `src/systems/questlines/patches/fightersGuild.json`: dfo-quest `questlines::sheets`
- `src/systems/questlines/patches/darkBrotherhood.json`: dfo-quest `questlines::sheets`
- `src/systems/questlines/patches/merchants.json`: dfo-quest `questlines::sheets`
- `src/systems/questlines/patches/witches.json`: dfo-quest `questlines::sheets`
- `src/systems/questlines/patches/magesGuild.json`: dfo-quest `questlines::sheets`
- `src/systems/questlines/patches/holyOrders.json`: dfo-quest `questlines::sheets`
- `src/systems/questlines/patches/thievesGuild.json`: dfo-quest `questlines::sheets`

## DRAWING (for the drawing track)

Pictures, meshes, bodies, animation, glows, sounds and asset installs. A crate that already holds part of one is named.

- `src/systems/eliteGates/egScore.js`: part in dfo-events `elite::spire`
- `src/player/eyeOfTheBeholder/eotbBody.js`
- `src/player/eyeOfTheBeholder/layeredArmor.js`: part in dfo-fpview `eotb::sprite`
- `src/combat/climbHands.js`
- `src/characters/bodyMotion/carry.js`: part in dfo-mobiles `motion::body_motion`
- `src/systems/lowPolyTreesAssets.js`: part in dfo-scene `jungle::trees_assets`
- `src/characters/bodyMotion/bodySolve.js`: part in dfo-mobiles `motion::body_motion`
- `src/systems/snowfall/snowBuildClient.js`: part in dfo-terrain `snow`
- `src/systems/wagon/wagon41214.js`: part in dfo-trades `horse::cart`
- `src/characters/npcBodies.js`
- `src/systems/shotGallery.js`: part in dfo-ui-frame `loading`
- `src/combat/gun/pistolStance.js`: part in dfo-fpview `gun`
- `src/player/eyeOfTheBeholder/eotbWagon.js`
- `src/systems/roleplayRealismItems/rriIndex.js`
- `src/characters/residentWalker.js`
- `src/systems/snowfall/snowBuildKernel.js`
- `src/player/eyeOfTheBeholder/layeredShield.js`
- `src/systems/weaponGlow.js`: part in dfo-powers `staff::glow`
- `src/systems/improvedInteriorLighting.js`: part in dfo-realm `vanilla`
- `src/systems/snowfall/snowBuildVerify.js`: part in dfo-terrain `snow`
- `src/systems/overhauls.js`
- `src/characters/peopleBodies.js`
- `src/systems/soundClips.js`: part in dfo-hosts `foes::cues`
- `src/combat/gun/pistolViewmodel.js`
- `src/systems/combatVisuals.js`
- `src/characters/headPortraits.js`: part in dfo-ui-frame `face`
- `src/combat/weapon/weaponWidgetAssets.js`
- `src/characters/rosterBodies.js`
- `src/characters/creatureBodies.js`
- `src/combat/shieldWidgetAssets.js`
- `src/player/eyeOfTheBeholder/eotbGlow.js`
- `src/systems/lockpick/lockpickSounds.js`: part in dfo-audio `ears`
- `src/player/eyeOfTheBeholder/eotbQuiver.js`
- `src/combat/twoHands/spellHandArm.js`
- `src/player/eyeOfTheBeholder/layeredSpell.js`
- `src/player/eyeOfTheBeholder/eotbHolsterFlail.js`
- `src/systems/ownMwAssets.js`
- `src/systems/soundscape/soundscapeSfx.js`: part in dfo-audio `scape`
- `src/systems/item/itemLook.js`: part in dfo-ui-intro `pack_picker`
- `src/systems/weaponSheathingAssets.js`: part in dfo-fpview `sheathing`
- `src/player/eyeOfTheBeholder/layeredWarm.js`
- `src/systems/monsterVolume.js`: part in dfo-audio `ears`
- `src/systems/horse/mountLook.js`
- `src/systems/animalVolume.js`: part in dfo-audio `ears`

## WIRING (no rule to port)

- `src/systems/packWatch.js`: the pack's sync with the home's piece book; the book's shape is dfo-rulesc piece_book_shape.
- `src/systems/decor/decorMods.js`: the mod rooms' data tables and flat naming (dfo-tail notes/decor.md).
- `src/systems/testRoom.js`: dev presets, URL parameters and save-slot reads.
- `src/systems/questlines/qlLayer.js`: createQuestlines wires the layer; dfo-quest questlines::layer has its rules.
- `src/systems/stockLists.js`: the realm stock session; the server rolls the stock.
- `src/systems/serverFields.js`: writes the server's fields into the page entity; the field list is dfo-rulesc save_owners.
- `src/systems/decor/decorScan.js`: a scanner over the scene's blocks.
- `src/systems/vanillaEnhanced/vanillaEnhancedPack.js`: texture pack install (DRAW).
- `src/systems/buildBreather.js`: a per-frame build budget.
- `src/systems/town/townEcon.js`: the host's facade over townEconLaw.js (dfo-netrest laws::town_econ).
- `src/systems/travel/planSlices.js`: a per-frame budget scheduler.
- `src/systems/vanillaEnhanced/vanillaEnhanced.js`: texture pack choices (DRAW).
- `src/systems/trainAct.js`: async realm acts; the judge rules the session.
- `src/systems/eliteGates/spireKit.js`: registered host callbacks.
- `src/systems/ledDoor.js`: the pools' doors to the server-held foes (registries).
- `src/systems/ownGlyphs.js`: storage and cache keys.
- `src/systems/realmActRules.js`: a registry and dispatcher.
- `src/systems/appRoot.js`: the page's URL root.
- `src/systems/containerLoot.js`: a registry and dispatcher.
- `src/systems/spell/curseBookAsk.js`: an async ask and its door.
- `src/systems/urlArchive.js`: a fetched archive wrapper.
- `src/systems/travel/landPiecesKept.js`: storage and cache keys.
- `src/systems/quest/videoQueue.js`: a promise chain for the quest videos.
- `src/systems/servedCasts.js`: setters for the served casts.
- `src/systems/decor/homeDecorCap.js`: async session state.
- `src/systems/tongueDoor.js`: a listener door.
- `src/systems/item/craftDoor.js`: a listener door.
- `src/systems/standingOwed.js`: a setter and reader of host state.
- `src/systems/comeSailAway/shipBuildsKept.js`: a mesh cache key.
- `src/systems/deepWater/deepWatersFishRows.js`: vendored data rows and an icon archive.
- `src/systems/spell/curseBookDoor.js`: a listener door.
- `src/systems/classicLootFrame.js`: a setter for the loot frame host.
- `src/net/wild/wildInsureSlot.js`: a setter for the book's slot.
- `src/systems/courtRulesDoor.js`: a listener door.

## WIRING, found while porting

- `src/systems/staleChunk.js`: the web build's chunk-reload guard; a native client loads no chunks.
- `src/systems/proofTold.js`: a registry of told proofs (identity state).
- `src/systems/coinOrigin.js`: a registry of coin origins; coinMarked is dfo-society.
- `src/systems/serviceAsk.js`: async asks; lineBox and paidOf are dfo-sysb `sw::skill_acts`.
- `src/systems/characterId.js`: id mint and adopt (storage); the prefixes are dfo-realm `save::slots`.
- `src/net/npcRollTracker.js`: the Roll's session (async io, retries, store writes); its law is dfo-netrest.
- `src/net/playClock.js`: a timer.
- `src/net/privateServer.js`: URL parameters and fetches.
- `src/player/walkMode.js`: a stored flag and its key binding.

## SERVER-ONLY (no client importer; the server referees)

- `src/net/overworldLaw.js`: the cell ledger. The client's three checks are dfo-net `relay::laws`.
- `src/net/eliteGates/egHerald.js`: the relay hub's Discord posts.
- `src/net/realm/mendLaw.js`, `src/net/realm/deathToll.js`, `src/net/pageBuild.js`.

## DONE (ported here, proved against the JS)

Each module's doc names its file. Each part is `conformance/rulesf/<part>.mjs`, each test `tests/<part>.rs`.

- characters: `enemy::enemy_entity`, `enemy::enemy_casting`.
- combat: `pvp_potions`, `pvp_guard`, `pvp_armour_casting`, `pvp_evade`.
- net: `watch_receipt`, `maul_proof`, `gs_wear`, `gs_trip_law`, `legal_law`, `gs_bash_law`, `gs_place_uses`,
  `private_interior`, `sea::sea_prize_law`.
- player: `interaction_mode`, `social_pick`, `move_scanner`.
- systems: `arcane_paths`, `searchables`, `immersive_travel`, `wear_law`, `racial_live`, `boss_traits`,
  `custom_class` (with specialAdvantages.js's window gates), `crime_guilds`, `passive_specials`, `infection`,
  `ally_cast`, `level_up_act`, `herb_act`, `mine_act`.
- systems folders: `spell::spell_effects`, `faction::province_factions`, `questlines::ql_law`,
  `town::town_population`, `survival::difficulty`, `online::realm_unsaved_notice`, `travel::travel_threat`,
  `map::map_directory`, `revenant::errand_served`, `elite_gates::eg_find` (with weirKey.js).

## NOT REACHED

- `src/systems/wearLaw.js` layWorn's equip act: the host makes the moves `lay_worn_moves` answers.
- `src/systems/searchables.js` searchMinters and mintSearchFind: the loot minters; the host hands `mint` in.
- `src/systems/arcanePaths.js` words in other tongues: English only (the text layer has the rest).
- `src/systems/levelUpAct.js` realmLevelAtLoad: it needs realmCustoms.js crossLeveling, not ported.
- `src/systems/infection.js` deployInfection, setRacialCurseDeployer, setInfectionHost, runInfections: host wiring.
- `src/systems/customClass.js` tickDaggerTrails: drawing.
- `src/systems/questlines/qlActions.js` QL_PLACE_ROWS: ported, but dfo-quest's tables do not lay it yet.
- The host setters of bossTraits, crimeGuilds and passiveSpecials: wiring; the caller hands each value in.

## CLIENT-DECIDES (the page decides; the server should own these)

Line numbers are of the JS function's `export` line.

- `src/characters/enemy/enemyEntity.js:102` and `:160`: a page-hosted foe's level and health roll.
- `src/characters/enemy/enemyCasting.js:280`: a page-hosted foe's cast, its cost and where it lands.
- `src/net/gsBashLaw.js:51`: with no seat on the door, the page rolls the lock and the crime notice.
- `src/systems/searchables.js:144` rollSearchOutcome, `:170` pickSearchUndead, `:178` pickRosterFoe and `:219`
  rollSearchLoot: offline, the page rolls a search's outcome, its foe and its find.
- `src/systems/immersiveTravel.js:229` carriageTripCost and `:310` seafarerTripCost: the page prices the fare.
- `src/systems/bossTraits.js:210` bossStrike and `:234` bossTake: the pages decide resistances, thorns, curb, ward.
- `src/systems/bossTraits.js:263` bossWrathDue, `:274` bossTraitsTick: the owner's page times the wrath.
- `src/systems/bossTraits.js:387` eliteTraits: with no seed, the owner's page picks the elite's trait.
- `src/systems/crimeGuilds.js:83` and `:160`: the page counts thefts and murders and starts the initiation quest.
- `src/systems/passiveSpecials.js:114`: the page applies career regeneration, sun and holy burns, magery penalty.
- `src/systems/customClass.js:113` and `:324`: the page checks an imported class and builds its career.
- `src/systems/levelUpAct.js:126` and `:155`: the page splices the Oghma book from its own pack.
- `src/systems/allyCast.js:170`: the receiver decides which effects of a cast land.
- `src/systems/infection.js:433`: the cemetery pick uses the page's die.
- `src/systems/infection.js:195` startInfection (called at `src/systems/diseases.js:425`, `:440`, `:458`), `:235`
  infectionStep and `:390` runInfections: the page starts vampirism and lycanthropy from a monster's hit and times
  the dream and the turn on its own day clock.
- `src/combat/pvpGuard.js:30` pvpWardKept, `:41` pvpReflectChance, `:43` pvpAbsorbChance, `:51` pvpShielded (and
  dfo-combat's pvpArmorKept, pvpShieldShare): the page reports its guard to the relay referee
  (`src/net/siege/refereeHealthMirror.js:239-242`), which reads the page's figure.
- `src/combat/pvpArmourCasting.js:34` pvpArmourCastSpeed and `src/combat/pvpPotions.js:130` pvpPotionBundle: only
  the page slows its casts in armour and lands a bundle's first effect alone in a fight.
- `src/systems/herbAct.js`, `src/systems/mineAct.js`: the page rolls the glint, spot and window dice.
- `src/systems/town/townPopulation.js:150` and `:176`: the street's walkers (sight only).

## DEAD?

- `src/systems/questlines/qlFamilies.js` LIST_GROUP_FAMILY and UNLISTED_FAMILY: only tools/ read them.
- `src/systems/customClass.js` REP_BAR_MIDDLE: exported, read by no other module.

