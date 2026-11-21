# Rule parts found in src/scenes

Every entry of `src/scenes` that decides an outcome, grouped by the rule crate that should hold it. dfo-hosts ports
none of these. A "both" row also has a display part; `HOSTS.md` names its display home. The server decides each of
these; the client only shows the answer.

## dfo-net

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/bootStartHost.js` | 157 | Picks the start location at boot. | rule | dfo-net (server places the player) |
| `src/scenes/chatSafetyHost.js` | 1078 | Chat safety: filters, reports, mutes on the page. | rule | dfo-net (server moderates); dfo-ui |
| `src/scenes/crewSignBook.js` | 84 | Signs a recruit through the account service. | rule | dfo-net |
| `src/scenes/doorTokenHost.js` | 171 | Door tokens so partied players don't pop in and out. | rule | dfo-net |
| `src/scenes/grantHost.js` | 775 | Spawn grants' host. | rule | dfo-net |
| `src/scenes/grantOwed.js` | 52 | A foe whose spawn grant is owed. | rule | dfo-net |
| `src/scenes/gsAllies.js` | 35 | A page's ally foe held by the game server. | rule | dfo-net |
| `src/scenes/gsBlowHost.js` | 215 | A blow's verdict from the game server. | rule | dfo-net / dfo-combat |
| `src/scenes/gsBodyHost.js` | 338 | A held foe's body and loot from the server. | rule | dfo-net / dfo-items |
| `src/scenes/gsCalm.js` | 34 | Calm foes from the server's language check. | rule | dfo-net |
| `src/scenes/gsDungeonLed.js` | 132 | Dungeon foes as a pool of the held-foe door. | rule | dfo-net |
| `src/scenes/gsEventTag.js` | 57 | The world event a held foe belongs to. | rule | dfo-net; dfo-events::board::kill_law (the tag and its bounds) |
| `src/scenes/gsFileCheck.js` | 60 | Checks the game files against the server's. | rule | dfo-net |
| `src/scenes/gsFoeCasts.js` | 129 | Sends spells between held foes. | rule | dfo-net |
| `src/scenes/gsFoeMarks.js` | 45 | Champion and elite marks from the server. | both | dfo-net; dfo-hosts (mark look) |
| `src/scenes/gsFoesHost.js` | 227 | The server's dungeon foes as puppets. | both | dfo-net; dfo-mobiles (puppet look) |
| `src/scenes/gsLedHost.js` | 534 | A led foe the server holds. | rule | dfo-net |
| `src/scenes/gsLedWord.js` | 39 | What the server says of a held foe. | rule | dfo-net |
| `src/scenes/gsLootHost.js` | 53 | The server's dungeon loot claims. | rule | dfo-net / dfo-items |
| `src/scenes/gsMagicHost.js` | 282 | The server's spells. | rule | dfo-net / dfo-magic |
| `src/scenes/gsMarkTell.js` | 37 | Tells the server a Recall anchor. | rule | dfo-net |
| `src/scenes/gsMaulHost.js` | 96 | A held foe's blow at another. | rule | dfo-net |
| `src/scenes/gsPassAsk.js` | 50 | Asks the relay to reseal the game-server pass. | rule | dfo-net |
| `src/scenes/gsShadowHost.js` | 506 | Movement shadowed to the game server. | rule | dfo-net / dfo-motor |
| `src/scenes/gsShots.js` | 79 | The server's shots. | rule | dfo-net |
| `src/scenes/gsStaffPull.js` | 19 | A staff pull told to the server. | rule | dfo-net |
| `src/scenes/gsToldHost.js` | 76 | Damage resolved on a held foe, told to the server. | rule | dfo-net |
| `src/scenes/gsTripTell.js` | 71 | A journey named to the server. | rule | dfo-net / dfo-travel |
| `src/scenes/gsVitalsHost.js` | 223 | The server's count of the player's health. | rule | dfo-net |
| `src/scenes/gsWearHost.js` | 123 | What the player wears, told to the server. | rule | dfo-net / dfo-items |
| `src/scenes/homesBootHost.js` | 123 | The account's homes set right at boot. | rule | dfo-net |
| `src/scenes/instanceDoor.js` | 380 | Public or instanced dungeon door. | rule | dfo-net |
| `src/scenes/ownerCatchUp.js` | 206 | Foes keep their owner's pace. | rule | dfo-net |
| `src/scenes/realmHoldHost.js` | 126 | The realm's holds said to the player. | rule | dfo-net |
| `src/scenes/realmHomeHost.js` | 242 | The door to a realm character's home. | rule | dfo-net |
| `src/scenes/seaHeld.js` | 91 | Harbour office acts held by the home. | rule | dfo-net |
| `src/scenes/searchPartyHost.js` | 219 | Party searches. | rule | dfo-net |
| `src/scenes/wildEscrowHost.js` | 163 | PvP two-phase item handoff. | rule | dfo-net |
| `src/scenes/wildSeizeHost.js` | 44 | Wild zone seizes. | rule | dfo-net |
| `src/scenes/windowWorld.js` | 35 | Keeps a shared dungeon's foes running while a window is open. | rule | dfo-net |
| `src/scenes/worldQuickSave.js` | 157 | Quick save. | rule | dfo-net |
| `src/scenes/yardCellSync.js` | 262 | The yards a page holds, by block. | rule | dfo-net |
| `src/scenes/yardHeld.js` | 107 | The yard and exchange when the server holds the fleet. | rule | dfo-net |

## dfo-items

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/arrivalSetDown.js` | 78 | Sets down held items a restored room can no longer hold where the player arrives. | rule | dfo-items |
| `src/scenes/aurumCacheHost.js` | 270 | Stands an Aurum coffer beside a dungeon treasure pile; pressing it claims a reward. | both | dfo-items (claim); dfo-hosts (placement look) |
| `src/scenes/bodyLootHost.js` | 719 | Foe bodies of the outdoor encounter pool and their loot. | both | dfo-items (loot); dfo-hosts::marks (body look) |
| `src/scenes/chestRecords.js` | 61 | Matches stored chests to their records so housing items are not lost. | rule | dfo-items |
| `src/scenes/corpseMarker.js` | 632 | Mints a corpse marker on death: corpse sprite, fall sound, loot. | both | dfo-items (loot); dfo-hosts::marks (corpse look) |
| `src/scenes/deepWater/` | 3287 | Deep Waters: decor, encounters, fish, loot, swimming. | both | dfo-combat/dfo-items (rules); dfo-scene (look) |
| `src/scenes/dragonRewards.js` | 208 | A slain dragon's rewards. | rule | dfo-events::dragon (receipt, claims, mount, words, spoils' gold); dfo-items (the gear roll) |
| `src/scenes/droppedLoot.js` | 477 | Dropped loot piles: the pile flat, pickup. | both | dfo-items (contents); dfo-hosts::marks (pile look) |
| `src/scenes/dungeonContext.js` | 10836 | The shared dungeon build: layout, foes, loot, lights, actions. | both | dfo-scene (layout); dfo-hosts (lights); dfo-combat/dfo-items (rules) |
| `src/scenes/holdDoor.js` | 149 | Opening a ship's hold anywhere. | rule | dfo-items |
| `src/scenes/interiorContext.js` | 1037 | The shared interior build. | both | dfo-scene (layout); dfo-mobiles (NPCs); dfo-items (containers) |
| `src/scenes/oceanHolesAbyss.js` | 499 | Ocean Holes' abyss dungeon. | both | dfo-scene; dfo-items |
| `src/scenes/ohLootHost.js` | 27 | The abyss's loot upgrade. | rule | dfo-items |
| `src/scenes/physicalItemsLayer.js` | 869 | Items standing as themselves on the ground. | both | dfo-items; dfo-hosts::marks |
| `src/scenes/portalCounter.js` | 116 | Bulk-buying portal shards. | rule | dfo-items |
| `src/scenes/potionMakerHost.js` | 196 | Potion maker hooks. | rule | dfo-items |
| `src/scenes/roomBaseRoll.js` | 187 | A room container's base loot roll. | rule | dfo-items |
| `src/scenes/roomLootHost.js` | 868 | Room loot. | rule | dfo-items |
| `src/scenes/searchRoom.js` | 152 | Searching tomb objects as a party. | rule | dfo-items |
| `src/scenes/sigilBrokerPool.js` | 705 | The sigil broker vendor outside a gate. | both | dfo-items; dfo-mobiles |
| `src/scenes/spoilsPool.js` | 730 | A boss's per-player loot spewed on the floor. | both | dfo-items; dfo-hosts::marks (glow) |
| `src/scenes/stationFeeHost.js` | 85 | A crafting station's fee. | rule | dfo-items |
| `src/scenes/vendorHost.js` | 248 | Vendors' wiring. | rule | dfo-items |
| `src/scenes/wildDropHost.js` | 65 | Drops in the wild zone. | rule | dfo-items |
| `src/scenes/witchesHost.js` | 318 | The witches' vendor and candy objects. | both | dfo-items; dfo-mobiles |

## dfo-sheet

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/camps.js` | 862 | Survival camps: ground, sprite, mesh, light. | both | dfo-sheet (camp law); dfo-hosts (look) |
| `src/scenes/dragonKeepHost.js` | 467 | A tamed dragon as a mount. | both | dfo-events::dragon (keep, keep wire, mount); dfo-sheet (ownership); dfo-mobiles |
| `src/scenes/dungeonIdentity.js` | 41 | A dungeon's identity key as the professions name it. | rule | dfo-sheet |
| `src/scenes/fishHost.js` | 424 | Fishing with the net in the streamed world. | both | dfo-sheet (profession); dfo-hosts (look) |
| `src/scenes/foragingWait.js` | 202 | Foraging's online wait. | rule | dfo-sheet |
| `src/scenes/gatherHost.js` | 1493 | Gathering professions' nodes in the world. | both | dfo-sheet (yields); dfo-hosts (node look) |
| `src/scenes/herbHost.js` | 306 | Herb picking. | both | dfo-sheet; dfo-hosts (node look) |
| `src/scenes/huntHost.js` | 270 | Hunting. | both | dfo-sheet; dfo-mobiles |
| `src/scenes/legacyHost.js` | 1661 | Project Legacy: family, ageing, inheritance. | rule | dfo-sheet |
| `src/scenes/legacyRemainsStand.js` | 90 | Stands a dead character's remains. | both | dfo-sheet; dfo-hosts::marks |
| `src/scenes/lockpickHost.js` | 235 | The lockpicking minigame. | both | dfo-sheet (roll); dfo-ui |
| `src/scenes/mentorHost.js` | 74 | Mentor mode in a party. | rule | dfo-sheet |
| `src/scenes/mineHost.js` | 552 | Mining and quarrying. | both | dfo-sheet; dfo-hosts (node look) |
| `src/scenes/professionsHost.js` | 419 | Professions' wiring. | rule | dfo-sheet |
| `src/scenes/shared.js` | 2893 | Shared helpers: sky controller, fog colour, music director, rest, fall damage. | both | dfo-hosts::street (sky, fog); dfo-sheet/dfo-combat (rest, falls) |
| `src/scenes/treeHost.js` | 324 | Logging trees. | both | dfo-sheet; dfo-terrain |
| `src/scenes/vampireCrypt.js` | 32 | Where a new vampire wakes. | rule | dfo-sheet |

## dfo-quest

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/bountyFarms.js` | 381 | Stands farmhouses on a farm bounty's pixel. | both | dfo-quest (bounty); dfo-scene (props) |
| `src/scenes/bountyHost.js` | 613 | The bounty board in the world: ledger, packs, purse. | rule | dfo-quest |
| `src/scenes/craftWritHost.js` | 118 | Crafting writs on the work tab. | rule | dfo-quest |
| `src/scenes/eventTheatres.js` | 103 | The ground past the Bay each world event stands on. | rule | dfo-quest |
| `src/scenes/harbourOffice.js` | 600 | The harbour office: contracts, charts. | rule | dfo-quest |
| `src/scenes/huntersMark.js` | 401 | Hunter's rank and the week's named mark. | rule | dfo-quest |
| `src/scenes/lairHost.js` | 160 | The Revenant lair's door. | rule | dfo-quest |
| `src/scenes/quest/` | 2688 | Quests: bridge, data, foes, sites, questlines. | rule | dfo-quest |
| `src/scenes/questWorld.js` | 475 | The quest machine's world half. | rule | dfo-quest |
| `src/scenes/seaBountyHost.js` | 215 | Sea bounties. | rule | dfo-quest |
| `src/scenes/seaSeasonHost.js` | 102 | Sea season. | rule | dfo-quest |
| `src/scenes/seaVenturesHost.js` | 291 | Sea ventures. | rule | dfo-quest |
| `src/scenes/seasonHost.js` | 684 | The battle-pass season in the world. | both | dfo-quest; dfo-ui |
| `src/scenes/starfall/` | 1762 | Starfall event and rewards. | both | dfo-events::starfall (festival, nights, covens, sites, timer rows, words, receipt, claims, spoils' gold and glass); dfo-render::fx |
| `src/scenes/startsHost.js` | 266 | Alternate starts. | rule | dfo-quest |

## dfo-combat

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/bountyDungeonPack.js` | 55 | Stands a bounty's pack inside a dungeon. | rule | dfo-combat (spawns) |
| `src/scenes/cityGuards.js` | 2046 | City guards: crime response, spawning and their look (Knight_CityWatch 146). | both | dfo-society/dfo-combat (response); dfo-hosts::guards (look) |
| `src/scenes/crewAshore.js` | 341 | Crew as companions ashore that follow and fight. | both | dfo-combat (AI); dfo-mobiles (look) |
| `src/scenes/doorBash.js` | 37 | Bashing a street door (DFU's roll). | rule | dfo-combat |
| `src/scenes/dragonHost.js` | 494 | The world-boss dragon: telegraphs, attacks, flight. | both | dfo-events::dragon (law, body, brain's blows, words, site, link fold); dfo-combat (AI loop); dfo-mobiles (look) |
| `src/scenes/droppedTorches.js` | 546 | Dropped and thrown torches, their lights, burning foes. | both | dfo-combat (burn); dfo-hosts::marks (torch look) |
| `src/scenes/dungeon.js` | 1223 | The standalone dungeon scene host: textures, lights, camera, crawl. | both | dfo-hosts::dungeon (display); dfo-combat (foes) |
| `src/scenes/dungeonDivers.js` | 536 | Living-world adventurer parties met inside dungeons. | both | dfo-combat (AI); dfo-mobiles |
| `src/scenes/exterior.js` | 6456 | The exterior location scene host: town on its blocks, sky, light, weather, audio, foes. | both | dfo-hosts::street (display); dfo-combat (foes) |
| `src/scenes/exteriorFoes.js` | 3468 | Outdoor encounter foes: spawn, AI, pursuit. | rule | dfo-combat |
| `src/scenes/foeShaft.js` | 74 | A foe's arrow landing on the player (BowDamage). | rule | dfo-combat |
| `src/scenes/foeTraitsHost.js` | 98 | Boss traits on the foe pools. | rule | dfo-combat |
| `src/scenes/hideouts.js` | 573 | Outlaw hideouts off the road. | rule | dfo-combat |
| `src/scenes/hostCombat.js` | 1030 | The combat and spawn laws shared by the hosts. | rule | dfo-combat |
| `src/scenes/interiorNav.js` | 520 | Indoor navigation for the watch and AI. | rule | dfo-combat |
| `src/scenes/raidAshore.js` | 134 | Pirate raid ashore. | rule | dfo-combat |
| `src/scenes/raidHost.js` | 72 | Raids' wiring. | rule | dfo-events::raid::parties, dfo-events::staff::spoils; dfo-combat |
| `src/scenes/raidSitesHost.js` | 227 | A raided town's places and people. | both | dfo-events::raid::kinds; dfo-combat; dfo-scene |
| `src/scenes/roadFights.js` | 284 | Fights on the road. | rule | dfo-combat |
| `src/scenes/seaWreckHost.js` | 271 | A ship wrecked and boarded. | rule | dfo-combat |
| `src/scenes/serpentHost.js` | 930 | The sea serpent world event. | both | dfo-events::serpent (clock, site, omen, body, blows, receipt, claims, hoard's gold, link fold); dfo-mobiles |
| `src/scenes/spawnGroundHost.js` | 71 | Where spawns may stand. | rule | dfo-combat |
| `src/scenes/spawnStandHost.js` | 95 | Standing spawns. | rule | dfo-combat |
| `src/scenes/tamrielPlacesHost.js` | 514 | Places past the Bay stood. | both | dfo-scene; dfo-combat (spawns) |

## dfo-magic

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/hostEnchant.js` | 289 | The enchantment context every host mounts. | rule | dfo-magic |
| `src/scenes/hostMagic.js` | 2050 | The player-cast engine. | both | dfo-magic (rules); dfo-render::fx (look) |
| `src/scenes/summonAsk.js` | 99 | Daedra summoning's yes. | rule | dfo-magic |

## dfo-travel

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/caravanHost.js` | 524 | The caravan's door and windows on the road. | both | dfo-travel (rules); dfo-ui |
| `src/scenes/comeSailAway/` | 3818 | Sailing: aboard, peers' hulls, emblems, figureheads, livery paint, plaques. | both | dfo-travel (sailing law); dfo-scene (ship look) |
| `src/scenes/etherHost.js` | 192 | The etheric sea: procedural islands. | both | dfo-travel; dfo-terrain |
| `src/scenes/fleetHost.js` | 403 | The fleet page's host half. | rule | dfo-travel |
| `src/scenes/harbourHost.js` | 96 | The harbour's host half. | both | dfo-travel; dfo-ui |
| `src/scenes/journeyFares.js` | 81 | A journey's fare. | rule | dfo-travel |
| `src/scenes/mapPlacesHost.js` | 164 | Places on the map. | both | dfo-travel; dfo-ui |
| `src/scenes/naval/` | 10075 | Naval: berths, crews, hauls, fleets, lanes, fights. | both | dfo-travel (rules); dfo-scene (ships) |
| `src/scenes/portalGates.js` | 232 | Portals a host stands: vortex, step. | both | dfo-travel; dfo-render::fx |
| `src/scenes/portalStoneHost.js` | 152 | Portal stone use. | rule | dfo-travel |
| `src/scenes/regionChaseHost.js` | 61 | A region's chase words heard. | rule | dfo-travel |
| `src/scenes/shipBoardHost.js` | 65 | Boarding a ship. | rule | dfo-travel |
| `src/scenes/shipyardHost.js` | 497 | The shipmaster's window host half. | rule | dfo-travel |
| `src/scenes/travelFareHost.js` | 94 | Travel fares. | rule | dfo-travel |
| `src/scenes/travelViewDungeonsHost.js` | 82 | Dungeons in the travel view. | both | dfo-travel; dfo-scene |
| `src/scenes/wagon/` | 1245 | Wagon riders and the wagon warden. | both | dfo-travel; dfo-mobiles |

## dfo-society

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/arrestFlow.js` | 872 | Arrest and court flow: surrender, the court window, the sentence. | both | dfo-society (verdict); dfo-ui (court window) |
| `src/scenes/courtHeld.js` | 150 | The court when the server holds legal standing; shows its answers. | both | dfo-society (server); dfo-ui |
| `src/scenes/decor/` | 4151 | Housing decor: placing, paying, trophies. | both | dfo-society (housing law); dfo-scene (placed pieces) |
| `src/scenes/gambitTableGame.js` | 1323 | King's Gambit table game on a seat. | both | dfo-society (game law); dfo-ui |
| `src/scenes/hallSaleDoor.js` | 98 | Selling a guild hall at its door. | rule | dfo-society |
| `src/scenes/homeYards.js` | 1446 | Pieces outside a home on its lot. | both | dfo-society (lot law); dfo-scene |
| `src/scenes/iliacTableGame.js` | 802 | Iliac Hand card game at a tavern table. | both | dfo-society; dfo-ui |
| `src/scenes/livingWorld/` | 2643 | Living-world parties, roads, trips, remains. | rule | dfo-society |
| `src/scenes/orderHouseHost.js` | 58 | A knightly order's house. | rule | dfo-society |
| `src/scenes/pvpFlagHost.js` | 346 | PvP flags on this page. | both | dfo-society; dfo-ui |
| `src/scenes/pvpGuardsHost.js` | 98 | PvP guards' hunt. | rule | dfo-society |
| `src/scenes/pvpRulesHost.js` | 69 | PvP flag limits. | rule | dfo-society |
| `src/scenes/roadStands.js` | 188 | Armed travellers beyond the walls. | rule | dfo-society |
| `src/scenes/seatHallHost.js` | 68 | A seat's halls. | rule | dfo-society |
| `src/scenes/standingHost.js` | 178 | The watch's stop and the law's notices. | rule | dfo-society |
| `src/scenes/townEconHost.js` | 214 | The town economy. | rule | dfo-society |
| `src/scenes/townTalk.js` | 1703 | Town interaction: steal, info, talk. | both | dfo-society (talk law); dfo-ui |
| `src/scenes/zoneHallsHost.js` | 101 | The open zone's halls. | rule | dfo-society |

## dfo-arena

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/arena/` | 3820 | The Arena: bouts, its gate, the online arena's client half. | both | dfo-arena (rules); dfo-hosts (look) |
| `src/scenes/delve/` | 3009 | Delve dungeons: benches, bodies, labs, vault. | both | dfo-events::delve (site law, ledger, kill tags, words; the client folds are not ported yet); dfo-scene (look) |
| `src/scenes/eliteGates/` | 10550 | Elite gates: arches, fights, orrery, lord's fall, looks. | both | dfo-events::elite (law, shape, floor, span, frags, lords, vestige, pay, link, clock, spire); dfo-hosts (looks) |
| `src/scenes/gate/` | 4109 | Oblivion gate events: arsenal, captive, court, flame, lanes, vanguard. | both | dfo-events::gate (law, strike verdicts, floors, profiles, host, rite, crowd, score); dfo-hosts (looks) |
| `src/scenes/ketch/` | 3400 | The Sky-Ketch: deck, fight, sky, stations. | both | dfo-events::ketch (voyage, stations, deck, constructs, Warden's blows, waves, receipt, claims, link fold); dfo-scene |
| `src/scenes/riteHost.js` | 961 | The faithful's rite at a breach's circle. | both | dfo-arena; dfo-hosts (look) |
| `src/scenes/superDungeon/` | 7985 | Super dungeon (Hollow): halls, remnant, spoils, fx. | both | dfo-events::super_dungeon (law, marks, Orrery, Remnant, fight fold, strikes, omens, score, slots, receipts); dfo-hosts (looks) |

## unsorted

| Entry | Lines | The rule part | Kind | Split |
|---|---:|---|---|---|
| `src/scenes/world.js` | 33288 | The streaming world host (towns on terrain, every system wired): the town host. | both | dfo-hosts::street (display); rule crates (rules) |
| `src/scenes/worldModes.js` | 14181 | Interior/dungeon mode machine: swaps draws, light, fog, collider. | both | dfo-hosts::interior (mode light); dfo-app (mode switch) |

## Met while porting the display rows

Rule parts the second round of dfo-hosts met outside src/scenes. Each feeds a display input; none is ported here.

| Source | The rule part | Rule home | What dfo-hosts takes instead |
|---|---|---|---|
| `src/world/actionSystem.js` | A door's toggle refusal while it moves, its lock value, bashing and lockpicking. | dfo-combat / dfo-sheet | `doors::Tween::play` on the server's door state |
| `src/systems/guild/guildServiceFlow.js` | staticNpcRoute and the route's mark: which service a person offers. | dfo-society | `npc_marks::MarkAsk::route` |
| `src/systems/quest/quest.js` | questMarked (isShelved): whether a person is a live quest's. | dfo-quest | `MarkAsk::quest` |
| `src/world/arena/arenaCity.js` | arenaGatePersonOf: the arena's gate officers. | dfo-arena | `MarkAsk::arena_officer` |
| `src/scenes/npcMarksHost.js` | clickable (npcTargets): whether a person can be reached. | dfo-society | `MarkAsk::unreachable` |
| `src/systems/horse/horseFollow.js` | hitchAxle, bogieAxle and steerToward: where a team pulls its wagon. | dfo-travel | the wagon's pose, as an input to `cart::wheel_contacts` |
| `src/systems/horse/horseCart.js` | The parked wagon's box collider and the runtime's ground probes. | dfo-travel | none (collision) |
