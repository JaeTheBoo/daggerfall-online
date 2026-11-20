# Rule parts found in src/scenes

Every entry of `src/scenes` that decides an outcome, grouped by the rule crate that should hold it. dfo-hosts ports
none of these. A "both" row also has a display part; `HOSTS.md` names its display home. The server decides each of
these; the client only shows the answer.

## dfo-net

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/bootStartHost.js` | 158 | Picks the start location at boot. | rule | dfo-net (server places the player) |
| `src/scenes/chatSafetyHost.js` | 1079 | Chat safety: filters, reports, mutes on the page. | rule | dfo-net (server moderates); dfo-ui |
| `src/scenes/crewSignBook.js` | 85 | Signs a recruit through the account service. | rule | dfo-net |
| `src/scenes/doorTokenHost.js` | 172 | Door tokens so partied players don't pop in and out. | rule | dfo-net |
| `src/scenes/grantHost.js` | 776 | Spawn grants' host. | rule | dfo-net |
| `src/scenes/grantOwed.js` | 53 | A foe whose spawn grant is owed. | rule | dfo-net |
| `src/scenes/gsAllies.js` | 36 | A page's ally foe held by the game server. | rule | dfo-net |
| `src/scenes/gsBlowHost.js` | 216 | A blow's verdict from the game server. | rule | dfo-net / dfo-combat |
| `src/scenes/gsBodyHost.js` | 339 | A held foe's body and loot from the server. | rule | dfo-net / dfo-items |
| `src/scenes/gsCalm.js` | 35 | Calm foes from the server's language check. | rule | dfo-net |
| `src/scenes/gsDungeonLed.js` | 133 | Dungeon foes as a pool of the held-foe door. | rule | dfo-net |
| `src/scenes/gsEventTag.js` | 58 | The world event a held foe belongs to. | rule | dfo-net |
| `src/scenes/gsFileCheck.js` | 61 | Checks the game files against the server's. | rule | dfo-net |
| `src/scenes/gsFoeCasts.js` | 130 | Sends spells between held foes. | rule | dfo-net |
| `src/scenes/gsFoeMarks.js` | 46 | Champion and elite marks from the server. | both | dfo-net; dfo-hosts (mark look) |
| `src/scenes/gsFoesHost.js` | 228 | The server's dungeon foes as puppets. | both | dfo-net; dfo-mobiles (puppet look) |
| `src/scenes/gsLedHost.js` | 535 | A led foe the server holds. | rule | dfo-net |
| `src/scenes/gsLedWord.js` | 40 | What the server says of a held foe. | rule | dfo-net |
| `src/scenes/gsLootHost.js` | 54 | The server's dungeon loot claims. | rule | dfo-net / dfo-items |
| `src/scenes/gsMagicHost.js` | 283 | The server's spells. | rule | dfo-net / dfo-magic |
| `src/scenes/gsMarkTell.js` | 38 | Tells the server a Recall anchor. | rule | dfo-net |
| `src/scenes/gsMaulHost.js` | 97 | A held foe's blow at another. | rule | dfo-net |
| `src/scenes/gsPassAsk.js` | 51 | Asks the relay to reseal the game-server pass. | rule | dfo-net |
| `src/scenes/gsShadowHost.js` | 507 | Movement shadowed to the game server. | rule | dfo-net / dfo-motor |
| `src/scenes/gsShots.js` | 80 | The server's shots. | rule | dfo-net |
| `src/scenes/gsStaffPull.js` | 20 | A staff pull told to the server. | rule | dfo-net |
| `src/scenes/gsToldHost.js` | 77 | Damage resolved on a held foe, told to the server. | rule | dfo-net |
| `src/scenes/gsTripTell.js` | 72 | A journey named to the server. | rule | dfo-net / dfo-travel |
| `src/scenes/gsVitalsHost.js` | 224 | The server's count of the player's health. | rule | dfo-net |
| `src/scenes/gsWearHost.js` | 124 | What the player wears, told to the server. | rule | dfo-net / dfo-items |
| `src/scenes/homesBootHost.js` | 124 | The account's homes set right at boot. | rule | dfo-net |
| `src/scenes/instanceDoor.js` | 381 | Public or instanced dungeon door. | rule | dfo-net |
| `src/scenes/ownerCatchUp.js` | 207 | Foes keep their owner's pace. | rule | dfo-net |
| `src/scenes/realmHoldHost.js` | 127 | The realm's holds said to the player. | rule | dfo-net |
| `src/scenes/realmHomeHost.js` | 243 | The door to a realm character's home. | rule | dfo-net |
| `src/scenes/seaHeld.js` | 92 | Harbour office acts held by the home. | rule | dfo-net |
| `src/scenes/searchPartyHost.js` | 220 | Party searches. | rule | dfo-net |
| `src/scenes/wildEscrowHost.js` | 164 | PvP two-phase item handoff. | rule | dfo-net |
| `src/scenes/wildSeizeHost.js` | 45 | Wild zone seizes. | rule | dfo-net |
| `src/scenes/windowWorld.js` | 36 | Keeps a shared dungeon's foes running while a window is open. | rule | dfo-net |
| `src/scenes/worldQuickSave.js` | 158 | Quick save. | rule | dfo-net |
| `src/scenes/yardCellSync.js` | 263 | The yards a page holds, by block. | rule | dfo-net |
| `src/scenes/yardHeld.js` | 108 | The yard and exchange when the server holds the fleet. | rule | dfo-net |

## dfo-items

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/arrivalSetDown.js` | 79 | Sets down held items a restored room can no longer hold where the player arrives. | rule | dfo-items |
| `src/scenes/aurumCacheHost.js` | 271 | Stands an Aurum coffer beside a dungeon treasure pile; pressing it claims a reward. | both | dfo-items (claim); dfo-hosts (placement look) |
| `src/scenes/bodyLootHost.js` | 720 | Foe bodies of the outdoor encounter pool and their loot. | both | dfo-items (loot); dfo-hosts::marks (body look) |
| `src/scenes/brokerInsignia.js` | 37 | The broker's insignia rows and their wear. | rule | dfo-items |
| `src/scenes/chestRecords.js` | 62 | Matches stored chests to their records so housing items are not lost. | rule | dfo-items |
| `src/scenes/corpseMarker.js` | 633 | Mints a corpse marker on death: corpse sprite, fall sound, loot. | both | dfo-items (loot); dfo-hosts::marks (corpse look) |
| `src/scenes/deepWater/` | 3295 | Deep Waters: decor, encounters, fish, loot, swimming. | both | dfo-combat/dfo-items (rules); dfo-scene (look) |
| `src/scenes/dragonRewards.js` | 209 | A slain dragon's rewards. | rule | dfo-items |
| `src/scenes/droppedLoot.js` | 478 | Dropped loot piles: the pile flat, pickup. | both | dfo-items (contents); dfo-hosts::marks (pile look) |
| `src/scenes/dungeonContext.js` | 10837 | The shared dungeon build: layout, foes, loot, lights, actions. | both | dfo-scene (layout); dfo-hosts (lights); dfo-combat/dfo-items (rules) |
| `src/scenes/holdDoor.js` | 150 | Opening a ship's hold anywhere. | rule | dfo-items |
| `src/scenes/interiorContext.js` | 1038 | The shared interior build. | both | dfo-scene (layout); dfo-mobiles (NPCs); dfo-items (containers) |
| `src/scenes/oceanHolesAbyss.js` | 500 | Ocean Holes' abyss dungeon. | both | dfo-scene; dfo-items |
| `src/scenes/ohLootHost.js` | 28 | The abyss's loot upgrade. | rule | dfo-items |
| `src/scenes/physicalItemsLayer.js` | 870 | Items standing as themselves on the ground. | both | dfo-items; dfo-hosts::marks |
| `src/scenes/portalCounter.js` | 117 | Bulk-buying portal shards. | rule | dfo-items |
| `src/scenes/potionMakerHost.js` | 197 | Potion maker hooks. | rule | dfo-items |
| `src/scenes/roomBaseRoll.js` | 188 | A room container's base loot roll. | rule | dfo-items |
| `src/scenes/roomLootHost.js` | 869 | Room loot. | rule | dfo-items |
| `src/scenes/searchRoom.js` | 153 | Searching tomb objects as a party. | rule | dfo-items |
| `src/scenes/sigilBrokerPool.js` | 706 | The sigil broker vendor outside a gate. | both | dfo-items; dfo-mobiles |
| `src/scenes/spoilsPool.js` | 731 | A boss's per-player loot spewed on the floor. | both | dfo-items; dfo-hosts::marks (glow) |
| `src/scenes/stationFeeHost.js` | 86 | A crafting station's fee. | rule | dfo-items |
| `src/scenes/vendorHost.js` | 249 | Vendors' wiring. | rule | dfo-items |
| `src/scenes/wildDropHost.js` | 66 | Drops in the wild zone. | rule | dfo-items |
| `src/scenes/witchesHost.js` | 319 | The witches' vendor and candy objects. | both | dfo-items; dfo-mobiles |

## dfo-sheet

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/camps.js` | 863 | Survival camps: ground, sprite, mesh, light. | both | dfo-sheet (camp law); dfo-hosts (look) |
| `src/scenes/dragonKeepHost.js` | 468 | A tamed dragon as a mount. | both | dfo-sheet (ownership); dfo-mobiles |
| `src/scenes/dungeonIdentity.js` | 42 | A dungeon's identity key as the professions name it. | rule | dfo-sheet |
| `src/scenes/fishHost.js` | 425 | Fishing with the net in the streamed world. | both | dfo-sheet (profession); dfo-hosts (look) |
| `src/scenes/foragingWait.js` | 203 | Foraging's online wait. | rule | dfo-sheet |
| `src/scenes/gatherHost.js` | 1494 | Gathering professions' nodes in the world. | both | dfo-sheet (yields); dfo-hosts (node look) |
| `src/scenes/herbHost.js` | 307 | Herb picking. | both | dfo-sheet; dfo-hosts (node look) |
| `src/scenes/huntHost.js` | 271 | Hunting. | both | dfo-sheet; dfo-mobiles |
| `src/scenes/legacyHost.js` | 1662 | Project Legacy: family, ageing, inheritance. | rule | dfo-sheet |
| `src/scenes/legacyRemainsStand.js` | 91 | Stands a dead character's remains. | both | dfo-sheet; dfo-hosts::marks |
| `src/scenes/lockpickHost.js` | 236 | The lockpicking minigame. | both | dfo-sheet (roll); dfo-ui |
| `src/scenes/mentorHost.js` | 75 | Mentor mode in a party. | rule | dfo-sheet |
| `src/scenes/mineHost.js` | 553 | Mining and quarrying. | both | dfo-sheet; dfo-hosts (node look) |
| `src/scenes/professionsHost.js` | 420 | Professions' wiring. | rule | dfo-sheet |
| `src/scenes/shared.js` | 2894 | Shared helpers: sky controller, fog colour, music director, rest, fall damage. | both | dfo-hosts::street (sky, fog); dfo-sheet/dfo-combat (rest, falls) |
| `src/scenes/treeHost.js` | 325 | Logging trees. | both | dfo-sheet; dfo-terrain |
| `src/scenes/vampireCrypt.js` | 33 | Where a new vampire wakes. | rule | dfo-sheet |

## dfo-quest

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/bountyFarms.js` | 382 | Stands farmhouses on a farm bounty's pixel. | both | dfo-quest (bounty); dfo-scene (props) |
| `src/scenes/bountyHost.js` | 614 | The bounty board in the world: ledger, packs, purse. | rule | dfo-quest |
| `src/scenes/craftWritHost.js` | 119 | Crafting writs on the work tab. | rule | dfo-quest |
| `src/scenes/eventTheatres.js` | 104 | The ground past the Bay each world event stands on. | rule | dfo-quest |
| `src/scenes/harbourOffice.js` | 601 | The harbour office: contracts, charts. | rule | dfo-quest |
| `src/scenes/huntersMark.js` | 402 | Hunter's rank and the week's named mark. | rule | dfo-quest |
| `src/scenes/lairHost.js` | 161 | The Revenant lair's door. | rule | dfo-quest |
| `src/scenes/quest/` | 2696 | Quests: bridge, data, foes, sites, questlines. | rule | dfo-quest |
| `src/scenes/questWorld.js` | 476 | The quest machine's world half. | rule | dfo-quest |
| `src/scenes/seaBountyHost.js` | 216 | Sea bounties. | rule | dfo-quest |
| `src/scenes/seaSeasonHost.js` | 103 | Sea season. | rule | dfo-quest |
| `src/scenes/seaVenturesHost.js` | 292 | Sea ventures. | rule | dfo-quest |
| `src/scenes/seasonHost.js` | 685 | The battle-pass season in the world. | both | dfo-quest; dfo-ui |
| `src/scenes/starfall/` | 1764 | Starfall event and rewards. | both | dfo-quest; dfo-render::fx |
| `src/scenes/startsHost.js` | 267 | Alternate starts. | rule | dfo-quest |

## dfo-combat

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/bountyDungeonPack.js` | 56 | Stands a bounty's pack inside a dungeon. | rule | dfo-combat (spawns) |
| `src/scenes/cityGuards.js` | 2047 | City guards: crime response, spawning and their look (Knight_CityWatch 146). | both | dfo-society/dfo-combat (response); dfo-hosts::guards (look) |
| `src/scenes/crewAshore.js` | 342 | Crew as companions ashore that follow and fight. | both | dfo-combat (AI); dfo-mobiles (look) |
| `src/scenes/doorBash.js` | 38 | Bashing a street door (DFU's roll). | rule | dfo-combat |
| `src/scenes/dragonHost.js` | 495 | The world-boss dragon: telegraphs, attacks, flight. | both | dfo-combat (AI); dfo-mobiles (look) |
| `src/scenes/droppedTorches.js` | 547 | Dropped and thrown torches, their lights, burning foes. | both | dfo-combat (burn); dfo-hosts::marks (torch look) |
| `src/scenes/dungeon.js` | 1224 | The standalone dungeon scene host: textures, lights, camera, crawl. | both | dfo-hosts::dungeon (display); dfo-combat (foes) |
| `src/scenes/dungeonDivers.js` | 537 | Living-world adventurer parties met inside dungeons. | both | dfo-combat (AI); dfo-mobiles |
| `src/scenes/exterior.js` | 6457 | The exterior location scene host: town on its blocks, sky, light, weather, audio, foes. | both | dfo-hosts::street (display); dfo-combat (foes) |
| `src/scenes/exteriorFoes.js` | 3469 | Outdoor encounter foes: spawn, AI, pursuit. | rule | dfo-combat |
| `src/scenes/foeShaft.js` | 75 | A foe's arrow landing on the player (BowDamage). | rule | dfo-combat |
| `src/scenes/foeTraitsHost.js` | 99 | Boss traits on the foe pools. | rule | dfo-combat |
| `src/scenes/hideouts.js` | 574 | Outlaw hideouts off the road. | rule | dfo-combat |
| `src/scenes/hostCombat.js` | 1031 | The combat and spawn laws shared by the hosts. | rule | dfo-combat |
| `src/scenes/interiorNav.js` | 521 | Indoor navigation for the watch and AI. | rule | dfo-combat |
| `src/scenes/raidAshore.js` | 135 | Pirate raid ashore. | rule | dfo-combat |
| `src/scenes/raidHost.js` | 73 | Raids' wiring. | rule | dfo-combat |
| `src/scenes/raidSitesHost.js` | 228 | A raided town's places and people. | both | dfo-combat; dfo-scene |
| `src/scenes/roadFights.js` | 285 | Fights on the road. | rule | dfo-combat |
| `src/scenes/seaWreckHost.js` | 272 | A ship wrecked and boarded. | rule | dfo-combat |
| `src/scenes/serpentHost.js` | 931 | The sea serpent world event. | both | dfo-combat; dfo-mobiles |
| `src/scenes/spawnGroundHost.js` | 72 | Where spawns may stand. | rule | dfo-combat |
| `src/scenes/spawnStandHost.js` | 96 | Standing spawns. | rule | dfo-combat |
| `src/scenes/tamrielPlacesHost.js` | 515 | Places past the Bay stood. | both | dfo-scene; dfo-combat (spawns) |

## dfo-magic

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/hostEnchant.js` | 290 | The enchantment context every host mounts. | rule | dfo-magic |
| `src/scenes/hostMagic.js` | 2051 | The player-cast engine. | both | dfo-magic (rules); dfo-render::fx (look) |
| `src/scenes/summonAsk.js` | 100 | Daedra summoning's yes. | rule | dfo-magic |

## dfo-travel

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/caravanHost.js` | 525 | The caravan's door and windows on the road. | both | dfo-travel (rules); dfo-ui |
| `src/scenes/comeSailAway/` | 3828 | Sailing: aboard, peers' hulls, emblems, figureheads, livery paint, plaques. | both | dfo-travel (sailing law); dfo-scene (ship look) |
| `src/scenes/etherHost.js` | 193 | The etheric sea: procedural islands. | both | dfo-travel; dfo-terrain |
| `src/scenes/fleetHost.js` | 404 | The fleet page's host half. | rule | dfo-travel |
| `src/scenes/harbourHost.js` | 97 | The harbour's host half. | both | dfo-travel; dfo-ui |
| `src/scenes/journeyFares.js` | 82 | A journey's fare. | rule | dfo-travel |
| `src/scenes/mapPlacesHost.js` | 165 | Places on the map. | both | dfo-travel; dfo-ui |
| `src/scenes/naval/` | 10103 | Naval: berths, crews, hauls, fleets, lanes, fights. | both | dfo-travel (rules); dfo-scene (ships) |
| `src/scenes/portalGates.js` | 233 | Portals a host stands: vortex, step. | both | dfo-travel; dfo-render::fx |
| `src/scenes/portalStoneHost.js` | 153 | Portal stone use. | rule | dfo-travel |
| `src/scenes/regionChaseHost.js` | 62 | A region's chase words heard. | rule | dfo-travel |
| `src/scenes/shipBoardHost.js` | 66 | Boarding a ship. | rule | dfo-travel |
| `src/scenes/shipyardHost.js` | 498 | The shipmaster's window host half. | rule | dfo-travel |
| `src/scenes/travelFareHost.js` | 95 | Travel fares. | rule | dfo-travel |
| `src/scenes/travelViewDungeonsHost.js` | 83 | Dungeons in the travel view. | both | dfo-travel; dfo-scene |
| `src/scenes/wagon/` | 1248 | Wagon riders and the wagon warden. | both | dfo-travel; dfo-mobiles |

## dfo-society

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/arrestFlow.js` | 873 | Arrest and court flow: surrender, the court window, the sentence. | both | dfo-society (verdict); dfo-ui (court window) |
| `src/scenes/courtHeld.js` | 151 | The court when the server holds legal standing; shows its answers. | both | dfo-society (server); dfo-ui |
| `src/scenes/decor/` | 4156 | Housing decor: placing, paying, trophies. | both | dfo-society (housing law); dfo-scene (placed pieces) |
| `src/scenes/gambitTableGame.js` | 1324 | King's Gambit table game on a seat. | both | dfo-society (game law); dfo-ui |
| `src/scenes/hallSaleDoor.js` | 99 | Selling a guild hall at its door. | rule | dfo-society |
| `src/scenes/homeYards.js` | 1447 | Pieces outside a home on its lot. | both | dfo-society (lot law); dfo-scene |
| `src/scenes/iliacTableGame.js` | 803 | Iliac Hand card game at a tavern table. | both | dfo-society; dfo-ui |
| `src/scenes/livingWorld/` | 2656 | Living-world parties, roads, trips, remains. | rule | dfo-society |
| `src/scenes/orderHouseHost.js` | 59 | A knightly order's house. | rule | dfo-society |
| `src/scenes/pvpFlagHost.js` | 347 | PvP flags on this page. | both | dfo-society; dfo-ui |
| `src/scenes/pvpGuardsHost.js` | 99 | PvP guards' hunt. | rule | dfo-society |
| `src/scenes/pvpRulesHost.js` | 70 | PvP flag limits. | rule | dfo-society |
| `src/scenes/roadStands.js` | 189 | Armed travellers beyond the walls. | rule | dfo-society |
| `src/scenes/seatHallHost.js` | 69 | A seat's halls. | rule | dfo-society |
| `src/scenes/standingHost.js` | 179 | The watch's stop and the law's notices. | rule | dfo-society |
| `src/scenes/townEconHost.js` | 215 | The town economy. | rule | dfo-society |
| `src/scenes/townTalk.js` | 1704 | Town interaction: steal, info, talk. | both | dfo-society (talk law); dfo-ui |
| `src/scenes/zoneHallsHost.js` | 102 | The open zone's halls. | rule | dfo-society |

## dfo-arena

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/arena/` | 3823 | The Arena: bouts, its gate, the online arena's client half. | both | dfo-arena (rules); dfo-hosts (look) |
| `src/scenes/delve/` | 3019 | Delve dungeons: benches, bodies, labs, vault. | both | dfo-arena (rules); dfo-scene (look) |
| `src/scenes/eliteGates/` | 10565 | Elite gates: arches, fights, orrery, lord's fall, looks. | both | dfo-arena (rules); dfo-hosts (looks) |
| `src/scenes/gate/` | 4122 | Oblivion gate events: arsenal, captive, court, flame, lanes, vanguard. | both | dfo-arena (rules); dfo-hosts (looks) |
| `src/scenes/ketch/` | 3407 | The Sky-Ketch: deck, fight, sky, stations. | both | dfo-arena; dfo-scene |
| `src/scenes/riteHost.js` | 962 | The faithful's rite at a breach's circle. | both | dfo-arena; dfo-hosts (look) |
| `src/scenes/superDungeon/` | 8003 | Super dungeon (Hollow): halls, remnant, spoils, fx. | both | dfo-arena; dfo-hosts (looks) |

## unsorted

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/world.js` | 33289 | The streaming world host (towns on terrain, every system wired): the town host. | both | dfo-hosts::street (display); rule crates (rules) |
| `src/scenes/worldModes.js` | 14182 | Interior/dungeon mode machine: swaps draws, light, fog, collider. | both | dfo-hosts (mode light); dfo-app (mode switch) |
