# src/scenes in the Rust client

`src/scenes` holds 284 entries (about 155,000 lines): the three main hosts and the modules they wire. The hosts are
`exterior.js` (a town on its blocks), `world.js` (the streaming world, the town host the game runs) and `dungeon.js`
with `dungeonContext.js`. Each row below says what an entry does, whether it shows something or decides something,
and where it lives in Rust.

Kinds:

- **display**: it draws, lights, plays or shows. Its Rust home is a display crate.
- **rule**: it decides an outcome (damage, loot, prices, spawns, AI, quest state, fees). The server decides these;
  the rule crates (dfo-net, dfo-motor, dfo-items, dfo-sheet, dfo-quest, dfo-combat, dfo-magic, dfo-travel,
  dfo-society, dfo-arena) hold the shared laws. Rule parts are listed in `RULES-FOUND.md`.
- **both**: one file does both. The row names both homes.
- **tooling**: tests, probes, staff tools. **data**: reads files or text packs.

A home marked "(later)" is a display duty this crate will take but does not hold yet. "dfo-hosts::x" means the
module `x` of this crate holds it now.

## What dfo-hosts holds now

- `clock`: world/worldClock.js, the street's light by the clock: daylight curve, sun direction, exterior ambient,
  key and indirect scales, city-light hours, sky frame, window style, viewOutLight.
- `weather`: world/weather.js and systems/ambientEffects.js: fog by weather word, sun scale, flags, what falls,
  the ambience preset, fog factor, and shared.js outdoorFogColor.
- `street`: the classic lane of exterior.js and world.js `frame`: a whole `dfo_render::Lighting` (sun, ambient,
  indirect, fog, the lights in withPlayerLights' order), the sky index and frame, the window emission.
- `marks`: corpseMarker.js (the corpse picture), hitEffects.js (blood and sparkles), magicCandle.js (base, wobble,
  light), lootLines.js (the pick), droppedTorches.js (records and the light's place), droppedLoot.js (the pile's
  picture, my remains' mark), and `batch_flats`.
- `banners`: hallBanners.js and seatBanners.js anchors, with the wall test.

All of it matches the JS by `conformance/assets/hosts.mjs` and `tests/conformance.rs`.

## Wiring list for dfo-app's next owner

dfo-app is not changed by this crate. To use it:

1. Add `dfo-hosts` to dfo-app's dependencies.
2. Exterior frames: build a `street::Street` and call `street::street_look(&view, &street)`. Pass `lighting` to
   `Renderer::render` in place of `places.rs exterior_lighting`. Pick the panorama with `sky_index` and `sky_frame`
   (`None` is the night IMG) for `Renderer::set_sky`. Use `fall` for the precip pass and `ambience` for dfo-audio's
   exterior ambience. `window_emission` waits for a window-glass uniform: dfo-render has none yet.
3. `Street` needs what `WorldView` does not carry yet: the weather word, winter, the season, the climate's sky base,
   the sky's weather style, the Night Brightness setting, the panorama's clear colour, the player's feet, the
   lanterns. dfo-intent should grow `weather` and `season` from the server's frames; the rest is local.
4. Dungeon frames: keep `dfo_render::lights::dungeon_lighting`; put `marks::candle`'s light first in its player
   lights, then the torch.
5. Marks: corpses as `marks::corpse_flat(mobile_type, ground)`, splashes as `marks::splash_flat`, batched with
   `marks::batch_flats` (sizes from dfo-scene's `billboard_size`). Loot beams from `marks::pick_loot_lines`; the
   tier is dfo-items' answer.
6. Banners: `banners::hall_banner_anchors` and `seat_banner_anchors` give the cloth's top, right and out. dfo-render
   has no banner pass yet: that pass is the next display task.
7. Guards wear `MobileKind::Monster { mobile_type: 146 }` (Knight_CityWatch); dfo-mobiles already picks their
   picture.
8. Music: dfo-audio's `songs::Playlist` already holds the picks.

## Every entry

| Entry | Lines | What it does | Kind | Rust home |
|---|---:|---|---|---|
| `CLAUDE.md` | 14 | The folder's rules for agents (HOST-SPLIT). | tooling | none |
| `ambientLifeHost.js` | 187 | Runs the ambient creatures (birds, critters) round the player on the enhanced lane. | display | dfo-hosts (later) |
| `arena/` | 3823 | The Arena: bouts, its gate, the online arena's client half. | both | dfo-arena (rules); dfo-hosts (look) |
| `arrestFlow.js` | 873 | Arrest and court flow: surrender, the court window, the sentence. | both | dfo-society (verdict); dfo-ui (court window) |
| `arrivalSetDown.js` | 79 | Sets down held items a restored room can no longer hold where the player arrives. | rule | dfo-items |
| `atlasHost.js` | 112 | Reads the world's places through the atlas as the stream builds them. | display | dfo-terrain / dfo-scene |
| `auraHost.js` | 284 | Draws cosmetic auras and armory pieces on bodies. | display | dfo-hosts (later) |
| `auroraHost.js` | 137 | Skyrim's aurora in the enhanced sky. | display | dfo-render (enhanced sky) |
| `aurumCacheHost.js` | 271 | Stands an Aurum coffer beside a dungeon treasure pile; pressing it claims a reward. | both | dfo-items (claim); dfo-hosts (placement look) |
| `blockAhead.js` | 136 | Readies a pixel's town blocks before its build reads them. | display | dfo-scene |
| `bodyLootHost.js` | 720 | Foe bodies of the outdoor encounter pool and their loot. | both | dfo-items (loot); dfo-hosts::marks (body look) |
| `bootStartHost.js` | 158 | Picks the start location at boot. | rule | dfo-net (server places the player) |
| `bountyDungeonPack.js` | 56 | Stands a bounty's pack inside a dungeon. | rule | dfo-combat (spawns) |
| `bountyFarms.js` | 382 | Stands farmhouses on a farm bounty's pixel. | both | dfo-quest (bounty); dfo-scene (props) |
| `bountyHost.js` | 614 | The bounty board in the world: ledger, packs, purse. | rule | dfo-quest |
| `brokerInsignia.js` | 37 | The broker's insignia rows and their wear. | rule | dfo-items |
| `cabinLook.js` | 59 | Restains a ship cabin's textures (livery). | display | dfo-scene |
| `camps.js` | 863 | Survival camps: ground, sprite, mesh, light. | both | dfo-sheet (camp law); dfo-hosts (look) |
| `capitalPrebuild.js` | 227 | Tells the city worker what will be built next (Imperial City). | display | dfo-scene |
| `capitalSkyline.js` | 177 | The Imperial City's far skyline on the horizon. | display | dfo-scene / dfo-render |
| `captainPageHost.js` | 53 | The captain page's host half. | display | dfo-ui |
| `caravanHost.js` | 525 | The caravan's door and windows on the road. | both | dfo-travel (rules); dfo-ui |
| `caravanRoom.js` | 207 | The caravan's room through the interior door. | display | dfo-scene |
| `chapterBanners.js` | 103 | A patron's banners at its chapter halls. | display | dfo-hosts::banners |
| `chatSafetyHost.js` | 1079 | Chat safety: filters, reports, mutes on the page. | rule | dfo-net (server moderates); dfo-ui |
| `chestRecords.js` | 62 | Matches stored chests to their records so housing items are not lost. | rule | dfo-items |
| `cityGuards.js` | 2047 | City guards: crime response, spawning and their look (Knight_CityWatch 146). | both | dfo-society/dfo-combat (response); dfo-hosts::guards (look) |
| `combatFeelHost.js` | 104 | Measures how a fight feels (frame latencies) for testers. | tooling | dfo-app (debug) |
| `comeSailAway/` | 3828 | Sailing: aboard, peers' hulls, emblems, figureheads, livery paint, plaques. | both | dfo-travel (sailing law); dfo-scene (ship look) |
| `corpseMarker.js` | 633 | Mints a corpse marker on death: corpse sprite, fall sound, loot. | both | dfo-items (loot); dfo-hosts::marks (corpse look) |
| `corpsePrefabHost.js` | 158 | A mod's corpse prefab reach for the hosts. | display | dfo-hosts::marks |
| `courtHeld.js` | 151 | The court when the server holds legal standing; shows its answers. | both | dfo-society (server); dfo-ui |
| `craftWritHost.js` | 119 | Crafting writs on the work tab. | rule | dfo-quest |
| `crewAshore.js` | 342 | Crew as companions ashore that follow and fight. | both | dfo-combat (AI); dfo-mobiles (look) |
| `crewSignBook.js` | 85 | Signs a recruit through the account service. | rule | dfo-net |
| `csaAudio.js` | 67 | Sailing sounds while aboard. | display | dfo-audio |
| `csaMapHost.js` | 80 | The sailing map's host half. | display | dfo-ui |
| `dataPipeline.js` | 602 | Lazy texture and mesh caches for streamed scenes. | display | dfo-render / dfo-scene |
| `dataSource.js` | 1694 | ARENA2 data source: reads the player's game files at runtime. | data | dfo-assets |
| `deadlandsAir.js` | 233 | The Deadlands' sound and air under its sky. | display | dfo-hosts (later) / dfo-audio |
| `deckPlanDoor.js` | 43 | Opens a ship's deck plan window. | display | dfo-ui |
| `decor/` | 4156 | Housing decor: placing, paying, trophies. | both | dfo-society (housing law); dfo-scene (placed pieces) |
| `deepWater/` | 3295 | Deep Waters: decor, encounters, fish, loot, swimming. | both | dfo-combat/dfo-items (rules); dfo-scene (look) |
| `delve/` | 3019 | Delve dungeons: benches, bodies, labs, vault. | both | dfo-arena (rules); dfo-scene (look) |
| `doorBash.js` | 38 | Bashing a street door (DFU's roll). | rule | dfo-combat |
| `doorTokenHost.js` | 172 | Door tokens so partied players don't pop in and out. | rule | dfo-net |
| `dragonHost.js` | 495 | The world-boss dragon: telegraphs, attacks, flight. | both | dfo-combat (AI); dfo-mobiles (look) |
| `dragonKeepHost.js` | 468 | A tamed dragon as a mount. | both | dfo-sheet (ownership); dfo-mobiles |
| `dragonRewards.js` | 209 | A slain dragon's rewards. | rule | dfo-items |
| `dragonViewHost.js` | 117 | Third-person camera on a dragon. | display | dfo-hosts (later) / dfo-app camera |
| `droppedLoot.js` | 478 | Dropped loot piles: the pile flat, pickup. | both | dfo-items (contents); dfo-hosts::marks (pile look) |
| `droppedTorches.js` | 547 | Dropped and thrown torches, their lights, burning foes. | both | dfo-combat (burn); dfo-hosts::marks (torch look) |
| `dungeon.js` | 1224 | The standalone dungeon scene host: textures, lights, camera, crawl. | both | dfo-hosts::dungeon (display); dfo-combat (foes) |
| `dungeonContext.js` | 10837 | The shared dungeon build: layout, foes, loot, lights, actions. | both | dfo-scene (layout); dfo-hosts (lights); dfo-combat/dfo-items (rules) |
| `dungeonDivers.js` | 537 | Living-world adventurer parties met inside dungeons. | both | dfo-combat (AI); dfo-mobiles |
| `dungeonIdentity.js` | 42 | A dungeon's identity key as the professions name it. | rule | dfo-sheet |
| `eliteGates/` | 10565 | Elite gates: arches, fights, orrery, lord's fall, looks. | both | dfo-arena (rules); dfo-hosts (looks) |
| `etherHost.js` | 193 | The etheric sea: procedural islands. | both | dfo-travel; dfo-terrain |
| `eventTheatres.js` | 104 | The ground past the Bay each world event stands on. | rule | dfo-quest |
| `exterior.js` | 6457 | The exterior location scene host: town on its blocks, sky, light, weather, audio, foes. | both | dfo-hosts::street (display); dfo-combat (foes) |
| `exteriorAutomapToggle.js` | 166 | The exterior automap toggle. | display | dfo-ui |
| `exteriorFoes.js` | 3469 | Outdoor encounter foes: spawn, AI, pursuit. | rule | dfo-combat |
| `fishHost.js` | 425 | Fishing with the net in the streamed world. | both | dfo-sheet (profession); dfo-hosts (look) |
| `fleetHost.js` | 404 | The fleet page's host half. | rule | dfo-travel |
| `floraSeat.js` | 142 | Seats flora rings on the ground (no floating plants). | display | dfo-terrain |
| `foeShaft.js` | 75 | A foe's arrow landing on the player (BowDamage). | rule | dfo-combat |
| `foeTraitsHost.js` | 99 | Boss traits on the foe pools. | rule | dfo-combat |
| `foragingWait.js` | 203 | Foraging's online wait. | rule | dfo-sheet |
| `frameKept.js` | 60 | Built pixels in map order, kept list scratch. | display | dfo-terrain |
| `gambitTableGame.js` | 1324 | King's Gambit table game on a seat. | both | dfo-society (game law); dfo-ui |
| `gate/` | 4122 | Oblivion gate events: arsenal, captive, court, flame, lanes, vanguard. | both | dfo-arena (rules); dfo-hosts (looks) |
| `gatherHost.js` | 1494 | Gathering professions' nodes in the world. | both | dfo-sheet (yields); dfo-hosts (node look) |
| `ghostfenceBuild.js` | 233 | The Ghostfence's pylons where it crosses a pixel. | display | dfo-scene |
| `glassPad.js` | 25 | A helper for the Old Coil's honour popup. | display | dfo-ui |
| `grahtHost.js` | 473 | Graht-oak trees in Vvardenfell. | display | dfo-terrain |
| `grantHost.js` | 776 | Spawn grants' host. | rule | dfo-net |
| `grantOwed.js` | 53 | A foe whose spawn grant is owed. | rule | dfo-net |
| `groundFrameHost.js` | 242 | The ground's per-frame work for the streamed world. | display | dfo-terrain |
| `groundSets.js` | 145 | Ground sets of the overworld stream (hitch fix). | display | dfo-terrain |
| `gsAllies.js` | 36 | A page's ally foe held by the game server. | rule | dfo-net |
| `gsBlowHost.js` | 216 | A blow's verdict from the game server. | rule | dfo-net / dfo-combat |
| `gsBodyHost.js` | 339 | A held foe's body and loot from the server. | rule | dfo-net / dfo-items |
| `gsCalm.js` | 35 | Calm foes from the server's language check. | rule | dfo-net |
| `gsDungeonLed.js` | 133 | Dungeon foes as a pool of the held-foe door. | rule | dfo-net |
| `gsEventTag.js` | 58 | The world event a held foe belongs to. | rule | dfo-net |
| `gsFileCheck.js` | 61 | Checks the game files against the server's. | rule | dfo-net |
| `gsFoeCasts.js` | 130 | Sends spells between held foes. | rule | dfo-net |
| `gsFoeMarks.js` | 46 | Champion and elite marks from the server. | both | dfo-net; dfo-hosts (mark look) |
| `gsFoesHost.js` | 228 | The server's dungeon foes as puppets. | both | dfo-net; dfo-mobiles (puppet look) |
| `gsLedHost.js` | 535 | A led foe the server holds. | rule | dfo-net |
| `gsLedWord.js` | 40 | What the server says of a held foe. | rule | dfo-net |
| `gsLootHost.js` | 54 | The server's dungeon loot claims. | rule | dfo-net / dfo-items |
| `gsMagicHost.js` | 283 | The server's spells. | rule | dfo-net / dfo-magic |
| `gsMarkTell.js` | 38 | Tells the server a Recall anchor. | rule | dfo-net |
| `gsMaulHost.js` | 97 | A held foe's blow at another. | rule | dfo-net |
| `gsPassAsk.js` | 51 | Asks the relay to reseal the game-server pass. | rule | dfo-net |
| `gsShadowHost.js` | 507 | Movement shadowed to the game server. | rule | dfo-net / dfo-motor |
| `gsShots.js` | 80 | The server's shots. | rule | dfo-net |
| `gsStaffPull.js` | 20 | A staff pull told to the server. | rule | dfo-net |
| `gsToldHost.js` | 77 | Damage resolved on a held foe, told to the server. | rule | dfo-net |
| `gsTripTell.js` | 72 | A journey named to the server. | rule | dfo-net / dfo-travel |
| `gsVitalsHost.js` | 224 | The server's count of the player's health. | rule | dfo-net |
| `gsWearHost.js` | 124 | What the player wears, told to the server. | rule | dfo-net / dfo-items |
| `guildHallPress.js` | 28 | A guild hall's board and banker pressed. | display | dfo-ui |
| `hallBanners.js` | 284 | A guild's banners at its hall's door: anchors beside the door, on the wall. | display | dfo-hosts::banners |
| `hallSaleDoor.js` | 99 | Selling a guild hall at its door. | rule | dfo-society |
| `harbourHost.js` | 97 | The harbour's host half. | both | dfo-travel; dfo-ui |
| `harbourOffice.js` | 601 | The harbour office: contracts, charts. | rule | dfo-quest |
| `herbHost.js` | 307 | Herb picking. | both | dfo-sheet; dfo-hosts (node look) |
| `hideouts.js` | 574 | Outlaw hideouts off the road. | rule | dfo-combat |
| `hitEffects.js` | 397 | Blood splashes and sparkles on a hit (EnemyBlood). | display | dfo-hosts::marks |
| `holdDoor.js` | 150 | Opening a ship's hold anywhere. | rule | dfo-items |
| `homeYards.js` | 1447 | Pieces outside a home on its lot. | both | dfo-society (lot law); dfo-scene |
| `homesBootHost.js` | 124 | The account's homes set right at boot. | rule | dfo-net |
| `horseCartPool.js` | 1853 | Draws the horse cart and wagon (model 41214 pieces). | display | dfo-hosts (later) / dfo-scene |
| `hostCombat.js` | 1031 | The combat and spawn laws shared by the hosts. | rule | dfo-combat |
| `hostEnchant.js` | 290 | The enchantment context every host mounts. | rule | dfo-magic |
| `hostMagic.js` | 2051 | The player-cast engine. | both | dfo-magic (rules); dfo-render::fx (look) |
| `huntHost.js` | 271 | Hunting. | both | dfo-sheet; dfo-mobiles |
| `huntersMark.js` | 402 | Hunter's rank and the week's named mark. | rule | dfo-quest |
| `iliacTableGame.js` | 803 | Iliac Hand card game at a tavern table. | both | dfo-society; dfo-ui |
| `instanceDoor.js` | 381 | Public or instanced dungeon door. | rule | dfo-net |
| `interior.js` | 419 | The standalone interior scene. | display | dfo-scene (interior) / dfo-app |
| `interiorContext.js` | 1038 | The shared interior build. | both | dfo-scene (layout); dfo-mobiles (NPCs); dfo-items (containers) |
| `interiorNav.js` | 521 | Indoor navigation for the watch and AI. | rule | dfo-combat |
| `journeyFares.js` | 82 | A journey's fare. | rule | dfo-travel |
| `jungleFloorHost.js` | 184 | The jungle floor's flora. | display | dfo-terrain |
| `jungleHost.js` | 239 | Bantha's jungle in the streamed world. | display | dfo-terrain |
| `ketch/` | 3407 | The Sky-Ketch: deck, fight, sky, stations. | both | dfo-arena; dfo-scene |
| `lairHost.js` | 161 | The Revenant lair's door. | rule | dfo-quest |
| `landPropsHost.js` | 502 | Landmarks past the Bay. | display | dfo-scene / dfo-terrain |
| `landformSitesHost.js` | 127 | Landform sites in the Bay. | display | dfo-terrain |
| `lefayMonumentHost.js` | 295 | The monuments' stones and colliders. | display | dfo-scene |
| `legacyHost.js` | 1662 | Project Legacy: family, ageing, inheritance. | rule | dfo-sheet |
| `legacyRemainsStand.js` | 91 | Stands a dead character's remains. | both | dfo-sheet; dfo-hosts::marks |
| `livingWorld/` | 2656 | Living-world parties, roads, trips, remains. | rule | dfo-society |
| `localeData.js` | 342 | Locale tables and the start language. | data | dfo-ui (text) |
| `lockpickHost.js` | 236 | The lockpicking minigame. | both | dfo-sheet (roll); dfo-ui |
| `lootLines.js` | 114 | Beams of light over Rare-or-better finds. | display | dfo-hosts::marks |
| `magicCandle.js` | 261 | The Light effect's candle: sprite, light, wobble. | display | dfo-hosts::marks |
| `mapPlacesHost.js` | 165 | Places on the map. | both | dfo-travel; dfo-ui |
| `marketPiecesHost.js` | 115 | Market stalls' pieces. | display | dfo-scene |
| `mentorHost.js` | 75 | Mentor mode in a party. | rule | dfo-sheet |
| `menu.js` | 517 | The main menu host. | display | dfo-ui / dfo-app |
| `merchantYardsHost.js` | 513 | A town's merchant yards' timber. | display | dfo-scene |
| `mineHost.js` | 553 | Mining and quarrying. | both | dfo-sheet; dfo-hosts (node look) |
| `modWorldData.js` | 307 | Loads a mod's WorldData json. | data | dfo-assets |
| `musicBoxPress.js` | 42 | A placed music box plays its list. | display | dfo-audio |
| `mwMagicFx.js` | 227 | Morrowind spell effects when its data is attached. | display | dfo-render::fx |
| `naval/` | 10103 | Naval: berths, crews, hauls, fleets, lanes, fights. | both | dfo-travel (rules); dfo-scene (ships) |
| `newEraHost.js` | 553 | The New Era event's show. | display | dfo-hosts (later) |
| `npcMarksHost.js` | 305 | Bobbing icons over Morrowind vendors and quest NPCs. | display | dfo-hosts (later) |
| `oceanHolesAbyss.js` | 500 | Ocean Holes' abyss dungeon. | both | dfo-scene; dfo-items |
| `oceanHolesHost.js` | 576 | Ocean Holes' tile work in the streamed world. | display | dfo-terrain |
| `oceanHolesPits.js` | 35 | Ocean pits' wiring. | display | dfo-terrain |
| `ohLootHost.js` | 28 | The abyss's loot upgrade. | rule | dfo-items |
| `orderHouseHost.js` | 59 | A knightly order's house. | rule | dfo-society |
| `overworldForecastHost.js` | 217 | The overworld forecast. | display | dfo-ui |
| `ownerCatchUp.js` | 207 | Foes keep their owner's pace. | rule | dfo-net |
| `panelPicture.js` | 105 | A picture made with the panel pass. | display | dfo-ui |
| `partyPingHost.js` | 563 | The party ping and its floor route. | display | dfo-ui |
| `physicalItemsLayer.js` | 870 | Items standing as themselves on the ground. | both | dfo-items; dfo-hosts::marks |
| `pixelBuild.js` | 1862 | Builds a streamed pixel: ground, town, flats. | display | dfo-terrain / dfo-scene |
| `placeHolds.js` | 187 | LRU of built places (GPU memory). | display | dfo-app |
| `poiEditorHost.js` | 970 | The POI editor in the world. | tooling | dfo-app (staff, later) |
| `poiEditorMount.js` | 260 | Mounts the POI editor. | tooling | dfo-app (staff, later) |
| `poiHost.js` | 601 | Approved POIs standing in the world. | display | dfo-scene |
| `portHost.js` | 629 | Shipyard and lighthouse look. | display | dfo-scene |
| `portalBookHost.js` | 92 | The portal book window. | display | dfo-ui |
| `portalCounter.js` | 117 | Bulk-buying portal shards. | rule | dfo-items |
| `portalFx.js` | 434 | The violet portal animation for companions. | display | dfo-render::fx |
| `portalGates.js` | 233 | Portals a host stands: vortex, step. | both | dfo-travel; dfo-render::fx |
| `portalSkins.js` | 249 | Portal skins from the storefront. | display | dfo-render::fx |
| `portalStoneHost.js` | 153 | Portal stone use. | rule | dfo-travel |
| `potionMakerHost.js` | 197 | Potion maker hooks. | rule | dfo-items |
| `professionsHost.js` | 420 | Professions' wiring. | rule | dfo-sheet |
| `puppetLead.js` | 107 | A puppet leads its owner's last word (desync fix). | display | dfo-mobiles |
| `pvpFlagHost.js` | 347 | PvP flags on this page. | both | dfo-society; dfo-ui |
| `pvpGuardsHost.js` | 99 | PvP guards' hunt. | rule | dfo-society |
| `pvpRulesHost.js` | 70 | PvP flag limits. | rule | dfo-society |
| `quayPool.js` | 318 | Quays the world host stands. | display | dfo-scene |
| `quest/` | 2696 | Quests: bridge, data, foes, sites, questlines. | rule | dfo-quest |
| `questWorld.js` | 476 | The quest machine's world half. | rule | dfo-quest |
| `raidAshore.js` | 135 | Pirate raid ashore. | rule | dfo-combat |
| `raidHost.js` | 73 | Raids' wiring. | rule | dfo-combat |
| `raidSitesHost.js` | 228 | A raided town's places and people. | both | dfo-combat; dfo-scene |
| `realmHoldHost.js` | 127 | The realm's holds said to the player. | rule | dfo-net |
| `realmHomeHost.js` | 243 | The door to a realm character's home. | rule | dfo-net |
| `regionChaseHost.js` | 62 | A region's chase words heard. | rule | dfo-travel |
| `riteHost.js` | 962 | The faithful's rite at a breach's circle. | both | dfo-arena; dfo-hosts (look) |
| `roadFights.js` | 285 | Fights on the road. | rule | dfo-combat |
| `roadStands.js` | 189 | Armed travellers beyond the walls. | rule | dfo-society |
| `roadsidePairs.js` | 86 | A pixel's roadside pairs. | display | dfo-terrain |
| `rocketHost.js` | 158 | The Rocket event's show. | display | dfo-hosts (later) |
| `rollNoticeHost.js` | 192 | Standing and seat notices. | display | dfo-ui |
| `roomBaseRoll.js` | 188 | A room container's base loot roll. | rule | dfo-items |
| `roomLootHost.js` | 869 | Room loot. | rule | dfo-items |
| `saddleHost.js` | 168 | The saddle panel. | display | dfo-ui |
| `sailingCabin.js` | 123 | A sailing cabin through the interior door. | display | dfo-scene |
| `seaBountyHost.js` | 216 | Sea bounties. | rule | dfo-quest |
| `seaHeld.js` | 92 | Harbour office acts held by the home. | rule | dfo-net |
| `seaSeasonHost.js` | 103 | Sea season. | rule | dfo-quest |
| `seaVenturesHost.js` | 292 | Sea ventures. | rule | dfo-quest |
| `seaWreckHost.js` | 272 | A ship wrecked and boarded. | rule | dfo-combat |
| `searchPartyHost.js` | 220 | Party searches. | rule | dfo-net |
| `searchRoom.js` | 153 | Searching tomb objects as a party. | rule | dfo-items |
| `seasonBookHost.js` | 220 | The season book window. | display | dfo-ui |
| `seasonHost.js` | 685 | The battle-pass season in the world. | both | dfo-quest; dfo-ui |
| `seatBanners.js` | 220 | A seat town's banners: palace door, castle, city gates. | display | dfo-hosts::banners |
| `seatFestival.js` | 100 | A festival's music, banners and lanterns. | display | dfo-hosts::banners / dfo-audio |
| `seatHallHost.js` | 69 | A seat's halls. | rule | dfo-society |
| `serpentHost.js` | 931 | The sea serpent world event. | both | dfo-combat; dfo-mobiles |
| `shared.js` | 2894 | Shared helpers: sky controller, fog colour, music director, rest, fall damage. | both | dfo-hosts::street (sky, fog); dfo-sheet/dfo-combat (rest, falls) |
| `shipBoardHost.js` | 66 | Boarding a ship. | rule | dfo-travel |
| `shipFlagHost.js` | 80 | Which boats fly which flags. | display | dfo-scene |
| `shipPortraits.js` | 110 | A ship's picture on the shipmaster's card. | display | dfo-ui |
| `shipyardHost.js` | 498 | The shipmaster's window host half. | rule | dfo-travel |
| `shopRows.js` | 36 | The shop popups' own rows. | display | dfo-ui |
| `siegeNpcs.js` | 304 | The relay's barracks guards and rebels on screen. | display | dfo-mobiles |
| `sigilBrokerPool.js` | 706 | The sigil broker vendor outside a gate. | both | dfo-items; dfo-mobiles |
| `snowCoverHost.js` | 690 | Snow cover on the ground, seamless between areas. | display | dfo-terrain / dfo-render |
| `snowGround.js` | 131 | Snow ground wiring. | display | dfo-terrain |
| `snowfallHost.js` | 632 | Snowfall on the enhanced lane. | display | dfo-render::precip |
| `soundscapeHost.js` | 376 | Ambience and music for sailing and horses. | display | dfo-audio |
| `spawnGroundHost.js` | 72 | Where spawns may stand. | rule | dfo-combat |
| `spawnStandHost.js` | 96 | Standing spawns. | rule | dfo-combat |
| `spoilsPool.js` | 731 | A boss's per-player loot spewed on the floor. | both | dfo-items; dfo-hosts::marks (glow) |
| `staffDragonHost.js` | 72 | Staff's dragon ride. | tooling | dfo-app (staff, later) |
| `staffFlatMapHost.js` | 177 | Staff flat map. | tooling | dfo-app (staff, later) |
| `staffFollowHost.js` | 298 | Staff invisible follow. | tooling | dfo-app (staff, later) |
| `staffFreezeHost.js` | 67 | Staff freeze and staff chat. | tooling | dfo-app (staff, later) |
| `staffPilotHost.js` | 83 | Staff play as boss. | tooling | dfo-app (staff, later) |
| `staffPullHost.js` | 59 | Staff pull a player. | tooling | dfo-app (staff, later) |
| `staffTp.js` | 44 | Staff /tp past the Bay. | tooling | dfo-app (staff, later) |
| `staffViewHost.js` | 590 | Staff overworld view. | tooling | dfo-app (staff, later) |
| `standingHost.js` | 179 | The watch's stop and the law's notices. | rule | dfo-society |
| `starfall/` | 1764 | Starfall event and rewards. | both | dfo-quest; dfo-render::fx |
| `startsHost.js` | 267 | Alternate starts. | rule | dfo-quest |
| `stationFeeHost.js` | 86 | A crafting station's fee. | rule | dfo-items |
| `summonAsk.js` | 100 | Daedra summoning's yes. | rule | dfo-magic |
| `superDungeon/` | 8003 | Super dungeon (Hollow): halls, remnant, spoils, fx. | both | dfo-arena; dfo-hosts (looks) |
| `swapBehind.js` | 150 | Swaps city parts out of view (pop-in fix). | display | dfo-scene |
| `tamrielPlacesHost.js` | 515 | Places past the Bay stood. | both | dfo-scene; dfo-combat (spawns) |
| `tamrielPortsHost.js` | 37 | Ports past the Bay. | display | dfo-scene |
| `tamrielRoadsHost.js` | 170 | Roads past the Bay. | display | dfo-terrain |
| `tamrielSweepsHost.js` | 136 | Sweeps of the places past the Bay. | display | dfo-scene |
| `testPresetHost.js` | 129 | Test presets. | tooling | none (JS tests) |
| `townEconHost.js` | 215 | The town economy. | rule | dfo-society |
| `townMeetsHost.js` | 78 | The towns a pixel's ground meets. | display | dfo-terrain |
| `townPanelHost.js` | 171 | The town notice panel from the compass. | display | dfo-ui |
| `townProbes.js` | 125 | Town probes for tests. | tooling | none (JS tests) |
| `townScratch.js` | 133 | The town loop's scratch buffers. | display | dfo-hosts (internal) |
| `townTalk.js` | 1704 | Town interaction: steal, info, talk. | both | dfo-society (talk law); dfo-ui |
| `townWalkHost.js` | 145 | Town paths in the overworld view. | display | dfo-travel (path) |
| `transitionGate.js` | 72 | Serial, cancellable mode transitions. | display | dfo-app |
| `translationStore.js` | 155 | Installed translation packs. | data | dfo-ui |
| `travelFareHost.js` | 95 | Travel fares. | rule | dfo-travel |
| `travelHorizon.js` | 90 | The overworld map's far horizon. | display | dfo-terrain |
| `travelView.js` | 940 | The travel view's host half. | display | dfo-ui / dfo-terrain |
| `travelViewDungeonModels.js` | 108 | Dungeon models in the travel view. | display | dfo-scene |
| `travelViewDungeonsHost.js` | 83 | Dungeons in the travel view. | both | dfo-travel; dfo-scene |
| `travelViewMarks.js` | 333 | Marks in the travel view. | display | dfo-ui |
| `treeHost.js` | 325 | Logging trees. | both | dfo-sheet; dfo-terrain |
| `treesHost.js` | 101 | Near 3D trees. | display | dfo-terrain |
| `vampireCrypt.js` | 33 | Where a new vampire wakes. | rule | dfo-sheet |
| `vendorHost.js` | 249 | Vendors' wiring. | rule | dfo-items |
| `wagon/` | 1248 | Wagon riders and the wagon warden. | both | dfo-travel; dfo-mobiles |
| `wardrobeCounter.js` | 68 | The wardrobe row at a shop counter. | display | dfo-ui |
| `wildDropHost.js` | 66 | Drops in the wild zone. | rule | dfo-items |
| `wildEscrowHost.js` | 164 | PvP two-phase item handoff. | rule | dfo-net |
| `wildSeizeHost.js` | 45 | Wild zone seizes. | rule | dfo-net |
| `windfallHost.js` | 266 | Falling leaves and debris on the wind. | display | dfo-render (later) |
| `windowWorld.js` | 36 | Keeps a shared dungeon's foes running while a window is open. | rule | dfo-net |
| `witchesHost.js` | 319 | The witches' vendor and candy objects. | both | dfo-items; dfo-mobiles |
| `world.js` | 33289 | The streaming world host (towns on terrain, every system wired): the town host. | both | dfo-hosts::street (display); rule crates (rules) |
| `worldModes.js` | 14182 | Interior/dungeon mode machine: swaps draws, light, fog, collider. | both | dfo-hosts (mode light); dfo-app (mode switch) |
| `worldQuickSave.js` | 158 | Quick save. | rule | dfo-net |
| `worldShotHooks.js` | 1012 | Screenshot hooks for probes. | tooling | none (JS tests) |
| `worldShotProbes.js` | 205 | Screenshot probes. | tooling | none (JS tests) |
| `yardBlockMerge.js` | 219 | Strangers' yards merged a block at a time. | display | dfo-scene |
| `yardCellSync.js` | 263 | The yards a page holds, by block. | rule | dfo-net |
| `yardHeld.js` | 108 | The yard and exchange when the server holds the fleet. | rule | dfo-net |
| `yardNature.js` | 195 | A yard's trees and plants. | display | dfo-terrain |
| `zoneHallsHost.js` | 102 | The open zone's halls. | rule | dfo-society |
