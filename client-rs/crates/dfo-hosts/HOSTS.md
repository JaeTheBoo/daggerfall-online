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
  indirect, fog, the lights in withPlayerLights' order), the sky index and frame, the window emission, and the
  carried mask (the candle and the hand's torch).
- `marks`: corpseMarker.js (the corpse picture), hitEffects.js (blood and sparkles), magicCandle.js (base, wobble,
  light), lootLines.js (the pick), droppedTorches.js (records and the light's place), droppedLoot.js (the pile's
  picture, my remains' mark), and `batch_flats`.
- `banners`: hallBanners.js and seatBanners.js anchors, with the wall test; each anchor's `dfo_render::Banner`,
  the hosts' phase picks and the cut to the nearest sixteen.
- `interior`: worldModes.js's building and dungeon arms with world/interior/interiorLights.js: the room's ambient,
  the oblique light, the fog, the clear colour, the window glass and the carried mask.
- `dungeon`: dungeonTextures.js's RandomDungeonTextures modes 1 to 4 (dfo-scene holds mode 0 and the swap).
- `doors`: world/actionSystem.js's door swing: its tween and its hinge matrix.
- `ambient`: ambientLifeHost.js and systems/ambientLife: who stands (ambientCast), the wildlife switch, the instance
  layout a creature pass reads.
- `ambient_motion`: systems/ambientLife's motion (ambientLife.js, ambientFlight.js, ambientGround.js): the birds'
  perches, flight and flocks, the runners, butterflies and fireflies, written as the bodies a creature pass draws.
- `windfall`: windfallHost.js, render/windfallSway.js and windfallEffects.js's picks: the sway uniforms, the anchor
  after an origin shift, the leaves' season and climate picks.
- `snowfall`: snowfallHost.js's switch, the snowless ground, the frame's flags and the pixel box.
- `npc_marks`: npcMarksHost.js and render/npcMarkPass.js: which mark a person wears, the bob, the nearest twelve
  over their crowns, the quad.
- `cart`: horseCartPool.js over horseCart.js: the horse flat (orientation, walk and idle frames) and the wheels'
  roll.
- `auras`: auraHost.js with render/auraRing.js and armoryPass.js picks: the look table, the clock and seed, the
  wearers in range, the cloth-over test, the sprite shifts, the armory layers.
- `living_indoors`: livingWorld/livingIndoors.js: a room sounded from its way in, its tables, a lodger by their bed,
  who comes and goes unseen, the tables' circles, one alone crossing the room, the words to the player. It reads
  dfo-society's `LivingTown` through `IndoorTown`; the bodies' pictures stay the sprites'.
- `wires`: livingWorld/deepRemains.js (the fallen of a dive laid and told), quest/questlineHost.js (a claim's purse),
  ui/pendingOffer.js (the GivePc latch) and world/playerGps.js (PlayerGPS's events).
- `sea::passage_berths`, `sea::lane_ships`, `sea::held_tasks`, `sea::naval_berth`: naval/passageBerths.js,
  laneShips.js, heldTasks.js and navalBerth.js over the naval host's rows; the acts and the launch stay the host's.
- `land::town_fabric_stand`, `land::town_yards`, `land::yard_map`, `stand_flats`: world/urban/townFabricStand.js
  (the planner handed in), merchantYards/townYards.js and merchantYardMap.js, world/standFlats.js.

`conformance/assets/hosts.mjs` and `tests/conformance.rs` check all of it against the JS. The part runs with
the ARENA2 parts (`node conformance/run-all.mjs`); without its fixture the tests skip. The street's own
composition and shared.js `outdoorFogColor` (restated in the part) are checked by unit tests and a copy only.
The second round's modules (`interior` to `auras`) are checked by unit tests pinned from Node runs of the JS, or by
hand where the JS holds only constants.

## Wiring list for dfo-app's next owner

Items 1 to 3 are wired in dfo-app now (`outdoor.rs`, `client.rs`, `world.rs add_window_masks`); the rest wait.

1. Add `dfo-hosts` to dfo-app's dependencies.
2. Exterior frames: build a `street::Street` and call `street::street_look(&view, &street)`. Pass `lighting` to
   `Renderer::render` in place of `places.rs exterior_lighting`. Pick the panorama with `sky_index` and `sky_frame`
   (`None` is the night IMG) for `Renderer::set_sky`. Use `fall` for the precip pass and `ambience` for dfo-audio's
   exterior ambience. Hand `window_emission` to `Renderer::set_window_emission` and `carried` to
   `Renderer::set_carried`. Give each texture `street::is_exterior_window` names its window mask (dfo-assets
   `get_window_colors32`) and mark it with `Renderer::set_window_texture(key, true)`: unmarked, its glass glows
   white.
3. `Street` reads `WorldView`'s `weather`, `season` and `weather_style`; `winter`, `climate` and `overworld` ride
   it too for the weather looks. The rest is local: the climate's sky base, the Land View Distance, the Night
   Brightness setting, the panorama's clear colour, the player's feet and the lanterns.
4. Inside frames: `interior::interior_look` (a building) or `interior::dungeon_look` (a dungeon, with
   `marks::candle`'s light) give the `Lighting`, the clear colour for `Renderer::set_inside`, the window emission
   and the carried mask. Dungeon textures: `dungeon::dungeon_texture_table` for the RandomDungeonTextures setting,
   fed to dfo-scene's swap.
5. Marks: corpses as `marks::corpse_flat(mobile_type, ground)`, splashes as `marks::splash_flat`, batched with
   `marks::batch_flats` (sizes from dfo-scene's `billboard_size`). Loot beams from `marks::pick_loot_lines`; the
   tier is dfo-items' answer.
6. Banners: `banners::hall_banner_anchors` and `seat_banner_anchors` give the cloth's top, right and out (in the
   pixel's frame: add its translation). `Anchor::banner(texture, phase)` with `hall_banner_phase` or
   `seat_banner_phase`, cut with `nearest_banners`, then `Renderer::set_banners(gpu, &list, seconds, wind)` each
   frame. The heraldry's picture is uploaded with `add_texture` under a key of the app's choosing.
7. Guards wear `MobileKind::Monster { mobile_type: 146 }` (Knight_CityWatch); dfo-mobiles already picks their
   picture.
8. Music: dfo-audio's `songs::Playlist` already holds the picks.
9. Doors: one `doors::Tween` a door; `step(dt)` each frame and draw it with `door_matrix`. The server's door state
   calls `play`.
10. NPC marks: `npc_marks::mark_kind` from the flags dfo-society, dfo-quest and dfo-arena answer, then
    `place_marks` each frame. The icon pass is not in dfo-render yet: draw `mark_quad` as a flat until it is.
11. Horses and carts: `cart::step_horse_walk` and `horse_flat` for the horse's billboard; `rolled_angles` for
    each wheel. The wagon's mesh parts are dfo-scene's (later).
12. Weather looks: `snowfall::snow_frame`, `windfall::windfall_uniforms` and `leaves_on`, `ambient::ambient_cast`
    every `AL_CAST_EVERY_S` and `ambient_motion::AmbientLife::step` each frame. Their passes (the snow surface,
    the leaves, the creatures) are not in dfo-render yet.

## Every entry

| Entry | Lines | What it does | Kind | Rust home |
|---|---:|---|---|---|
| `CLAUDE.md` | 13 | The folder's rules for agents (HOST-SPLIT). | tooling | none |
| `ambientLifeHost.js` | 186 | Runs the ambient creatures (birds, critters) round the player on the enhanced lane. | display | dfo-hosts::ambient (who stands, the bodies' layout), ::ambient_motion (their motion); the creature pass: dfo-render (later) |
| `arena/` | 3820 | The Arena: bouts, its gate, the online arena's client half. | both | dfo-arena (rules); dfo-hosts (look) |
| `arrestFlow.js` | 872 | Arrest and court flow: surrender, the court window, the sentence. | both | dfo-society (verdict); dfo-ui (court window) |
| `arrivalSetDown.js` | 78 | Sets down held items a restored room can no longer hold where the player arrives. | rule | dfo-items |
| `atlasHost.js` | 111 | Reads the world's places through the atlas as the stream builds them. | display | dfo-terrain / dfo-scene |
| `auraHost.js` | 283 | Draws cosmetic auras and armory pieces on bodies. | display | dfo-hosts::auras (picks); the pose rig, the cape swing and the look passes: later |
| `auroraHost.js` | 136 | Skyrim's aurora in the enhanced sky. | display | dfo-render (enhanced sky) |
| `aurumCacheHost.js` | 270 | Stands an Aurum coffer beside a dungeon treasure pile; pressing it claims a reward. | both | dfo-items (claim); dfo-hosts (placement look) |
| `blockAhead.js` | 135 | Readies a pixel's town blocks before its build reads them. | display | dfo-scene |
| `bodyLootHost.js` | 719 | Foe bodies of the outdoor encounter pool and their loot. | both | dfo-items (loot); dfo-hosts::marks (body look) |
| `bootStartHost.js` | 157 | Picks the start location at boot. | rule | dfo-net (server places the player) |
| `bountyDungeonPack.js` | 55 | Stands a bounty's pack inside a dungeon. | rule | dfo-combat (spawns) |
| `bountyFarms.js` | 381 | Stands farmhouses on a farm bounty's pixel. | both | dfo-quest (bounty); dfo-scene (props) |
| `bountyHost.js` | 613 | The bounty board in the world: ledger, packs, purse. | rule | dfo-quest |
| `brokerInsignia.js` | 36 | The Broker window's insignia rows and their wear (asks the service). | display | dfo-ui |
| `cabinLook.js` | 58 | Restains a ship cabin's textures (livery). | display | dfo-scene |
| `camps.js` | 862 | Survival camps: ground, sprite, mesh, light. | both | dfo-sheet (camp law); dfo-hosts (look) |
| `capitalPrebuild.js` | 226 | Tells the city worker what will be built next (Imperial City). | display | dfo-scene |
| `capitalSkyline.js` | 176 | The Imperial City's far skyline on the horizon. | display | dfo-scene / dfo-render |
| `captainPageHost.js` | 52 | The captain page's host half. | display | dfo-ui |
| `caravanHost.js` | 524 | The caravan's door and windows on the road. | both | dfo-travel (rules); dfo-ui |
| `caravanRoom.js` | 206 | The caravan's room through the interior door. | display | dfo-scene |
| `chapterBanners.js` | 102 | A patron's banners at its chapter halls. | display | dfo-hosts::banners |
| `chatSafetyHost.js` | 1078 | Chat safety: filters, reports, mutes on the page. | rule | dfo-net (server moderates); dfo-ui |
| `chestRecords.js` | 61 | Matches stored chests to their records so housing items are not lost. | rule | dfo-items |
| `cityGuards.js` | 2046 | City guards: crime response, spawning and their look (Knight_CityWatch 146). | both | dfo-society/dfo-combat (response); dfo-hosts::guards (look) |
| `combatFeelHost.js` | 103 | Measures how a fight feels (frame latencies) for testers. | tooling | dfo-app (debug) |
| `comeSailAway/` | 3818 | Sailing: aboard, peers' hulls, emblems, figureheads, livery paint, plaques. | both | dfo-travel (sailing law); dfo-scene (ship look) |
| `corpseMarker.js` | 632 | Mints a corpse marker on death: corpse sprite, fall sound, loot. | both | dfo-items (loot); dfo-hosts::marks (corpse look) |
| `corpsePrefabHost.js` | 157 | A mod's corpse prefab reach for the hosts. | display | dfo-hosts::marks |
| `courtHeld.js` | 150 | The court when the server holds legal standing; shows its answers. | both | dfo-society (server); dfo-ui |
| `craftWritHost.js` | 118 | Crafting writs on the work tab. | rule | dfo-quest |
| `crewAshore.js` | 341 | Crew as companions ashore that follow and fight. | both | dfo-combat (AI); dfo-mobiles (look) |
| `crewSignBook.js` | 84 | Signs a recruit through the account service. | rule | dfo-net |
| `csaAudio.js` | 66 | Sailing sounds while aboard. | display | dfo-audio |
| `csaMapHost.js` | 79 | The sailing map's host half. | display | dfo-ui |
| `dataPipeline.js` | 601 | Lazy texture and mesh caches for streamed scenes. | display | dfo-render / dfo-scene |
| `dataSource.js` | 1693 | ARENA2 data source: reads the player's game files at runtime. | data | dfo-assets |
| `deadlandsAir.js` | 232 | The Deadlands' sound and air under its sky. | display | dfo-hosts (later) / dfo-audio |
| `deckPlanDoor.js` | 42 | Opens a ship's deck plan window. | display | dfo-ui |
| `decor/` | 4151 | Housing decor: placing, paying, trophies. | both | dfo-society (housing law); dfo-scene (placed pieces) |
| `deepWater/` | 3287 | Deep Waters: decor, encounters, fish, loot, swimming. | both | dfo-combat/dfo-items (rules); dfo-scene (look) |
| `delve/` | 3009 | Delve dungeons: benches, bodies, labs, vault. | both | dfo-arena (rules); dfo-scene (look) |
| `doorBash.js` | 37 | Bashing a street door (DFU's roll). | rule | dfo-combat |
| `doorTokenHost.js` | 171 | Door tokens so partied players don't pop in and out. | rule | dfo-net |
| `dragonHost.js` | 494 | The world-boss dragon: telegraphs, attacks, flight. | both | dfo-combat (AI); dfo-mobiles (look) |
| `dragonKeepHost.js` | 467 | A tamed dragon as a mount. | both | dfo-sheet (ownership); dfo-mobiles |
| `dragonRewards.js` | 208 | A slain dragon's rewards. | rule | dfo-items |
| `dragonViewHost.js` | 116 | Third-person camera on a dragon. | display | dfo-hosts (later) / dfo-app camera |
| `droppedLoot.js` | 477 | Dropped loot piles: the pile flat, pickup. | both | dfo-items (contents); dfo-hosts::marks (pile look) |
| `droppedTorches.js` | 546 | Dropped and thrown torches, their lights, burning foes. | both | dfo-combat (burn); dfo-hosts::marks (torch look) |
| `dungeon.js` | 1223 | The standalone dungeon scene host: textures, lights, camera, crawl. | both | dfo-hosts::dungeon (texture tables), dfo-hosts::interior (light); dfo-combat (foes) |
| `dungeonContext.js` | 10836 | The shared dungeon build: layout, foes, loot, lights, actions. | both | dfo-scene (layout, swap); dfo-hosts::interior (light), ::dungeon (texture tables), ::doors (swing); dfo-combat/dfo-items (rules) |
| `dungeonDivers.js` | 536 | Living-world adventurer parties met inside dungeons. | both | dfo-combat (AI); dfo-mobiles |
| `dungeonIdentity.js` | 41 | A dungeon's identity key as the professions name it. | rule | dfo-sheet |
| `eliteGates/` | 10550 | Elite gates: arches, fights, orrery, lord's fall, looks. | both | dfo-arena (rules); dfo-hosts (looks) |
| `etherHost.js` | 192 | The etheric sea: procedural islands. | both | dfo-travel; dfo-terrain |
| `eventTheatres.js` | 103 | The ground past the Bay each world event stands on. | rule | dfo-quest |
| `exterior.js` | 6456 | The exterior location scene host: town on its blocks, sky, light, weather, audio, foes. | both | dfo-hosts::street (display); dfo-combat (foes) |
| `exteriorAutomapToggle.js` | 165 | The exterior automap toggle. | display | dfo-ui |
| `exteriorFoes.js` | 3468 | Outdoor encounter foes: spawn, AI, pursuit. | rule | dfo-combat |
| `fishHost.js` | 424 | Fishing with the net in the streamed world. | both | dfo-sheet (profession); dfo-hosts (look) |
| `fleetHost.js` | 403 | The fleet page's host half. | rule | dfo-travel |
| `floraSeat.js` | 141 | Seats flora rings on the ground (no floating plants). | display | dfo-terrain |
| `foeShaft.js` | 74 | A foe's arrow landing on the player (BowDamage). | rule | dfo-combat |
| `foeTraitsHost.js` | 98 | Boss traits on the foe pools. | rule | dfo-combat |
| `foragingWait.js` | 202 | Foraging's online wait. | rule | dfo-sheet |
| `frameKept.js` | 59 | Built pixels in map order, kept list scratch. | display | dfo-terrain |
| `gambitTableGame.js` | 1323 | King's Gambit table game on a seat. | both | dfo-society (game law); dfo-ui |
| `gate/` | 4109 | Oblivion gate events: arsenal, captive, court, flame, lanes, vanguard. | both | dfo-arena (rules); dfo-hosts (looks) |
| `gatherHost.js` | 1493 | Gathering professions' nodes in the world. | both | dfo-sheet (yields); dfo-hosts (node look) |
| `ghostfenceBuild.js` | 232 | The Ghostfence's pylons where it crosses a pixel. | display | dfo-scene |
| `glassPad.js` | 24 | A helper for the Old Coil's honour popup. | display | dfo-ui |
| `grahtHost.js` | 472 | Graht-oak trees in Vvardenfell. | display | dfo-terrain |
| `grantHost.js` | 775 | Spawn grants' host. | rule | dfo-net |
| `grantOwed.js` | 52 | A foe whose spawn grant is owed. | rule | dfo-net |
| `groundFrameHost.js` | 241 | The ground's per-frame work for the streamed world. | display | dfo-terrain |
| `groundSets.js` | 144 | Ground sets of the overworld stream (hitch fix). | display | dfo-terrain |
| `gsAllies.js` | 35 | A page's ally foe held by the game server. | rule | dfo-net |
| `gsBlowHost.js` | 215 | A blow's verdict from the game server. | rule | dfo-net / dfo-combat |
| `gsBodyHost.js` | 338 | A held foe's body and loot from the server. | rule | dfo-net / dfo-items |
| `gsCalm.js` | 34 | Calm foes from the server's language check. | rule | dfo-net |
| `gsDungeonLed.js` | 132 | Dungeon foes as a pool of the held-foe door. | rule | dfo-net |
| `gsEventTag.js` | 57 | The world event a held foe belongs to. | rule | dfo-net |
| `gsFileCheck.js` | 60 | Checks the game files against the server's. | rule | dfo-net |
| `gsFoeCasts.js` | 129 | Sends spells between held foes. | rule | dfo-net |
| `gsFoeMarks.js` | 45 | Champion and elite marks from the server. | both | dfo-net; dfo-hosts (mark look) |
| `gsFoesHost.js` | 227 | The server's dungeon foes as puppets. | both | dfo-net; dfo-mobiles (puppet look) |
| `gsLedHost.js` | 534 | A led foe the server holds. | rule | dfo-net |
| `gsLedWord.js` | 39 | What the server says of a held foe. | rule | dfo-net |
| `gsLootHost.js` | 53 | The server's dungeon loot claims. | rule | dfo-net / dfo-items |
| `gsMagicHost.js` | 282 | The server's spells. | rule | dfo-net / dfo-magic |
| `gsMarkTell.js` | 37 | Tells the server a Recall anchor. | rule | dfo-net |
| `gsMaulHost.js` | 96 | A held foe's blow at another. | rule | dfo-net |
| `gsPassAsk.js` | 50 | Asks the relay to reseal the game-server pass. | rule | dfo-net |
| `gsShadowHost.js` | 506 | Movement shadowed to the game server. | rule | dfo-net / dfo-motor |
| `gsShots.js` | 79 | The server's shots. | rule | dfo-net |
| `gsStaffPull.js` | 19 | A staff pull told to the server. | rule | dfo-net |
| `gsToldHost.js` | 76 | Damage resolved on a held foe, told to the server. | rule | dfo-net |
| `gsTripTell.js` | 71 | A journey named to the server. | rule | dfo-net / dfo-travel |
| `gsVitalsHost.js` | 223 | The server's count of the player's health. | rule | dfo-net |
| `gsWearHost.js` | 123 | What the player wears, told to the server. | rule | dfo-net / dfo-items |
| `guildHallPress.js` | 27 | A guild hall's board and banker pressed. | display | dfo-ui |
| `hallBanners.js` | 283 | A guild's banners at its hall's door: anchors beside the door, on the wall. | display | dfo-hosts::banners |
| `hallSaleDoor.js` | 98 | Selling a guild hall at its door. | rule | dfo-society |
| `harbourHost.js` | 96 | The harbour's host half. | both | dfo-travel; dfo-ui |
| `harbourOffice.js` | 600 | The harbour office: contracts, charts. | rule | dfo-quest |
| `herbHost.js` | 306 | Herb picking. | both | dfo-sheet; dfo-hosts (node look) |
| `hideouts.js` | 573 | Outlaw hideouts off the road. | rule | dfo-combat |
| `hitEffects.js` | 396 | Blood splashes and sparkles on a hit (EnemyBlood). | display | dfo-hosts::marks |
| `holdDoor.js` | 149 | Opening a ship's hold anywhere. | rule | dfo-items |
| `homeYards.js` | 1446 | Pieces outside a home on its lot. | both | dfo-society (lot law); dfo-scene |
| `homesBootHost.js` | 123 | The account's homes set right at boot. | rule | dfo-net |
| `horseCartPool.js` | 1852 | Draws the horse cart and wagon (model 41214 pieces). | display | dfo-hosts::cart (horse flat, wheel roll); dfo-scene (wagon parts, later) |
| `hostCombat.js` | 1030 | The combat and spawn laws shared by the hosts. | rule | dfo-combat |
| `hostEnchant.js` | 289 | The enchantment context every host mounts. | rule | dfo-magic |
| `hostMagic.js` | 2050 | The player-cast engine. | both | dfo-magic (rules); dfo-render::fx (look) |
| `huntHost.js` | 270 | Hunting. | both | dfo-sheet; dfo-mobiles |
| `huntersMark.js` | 401 | Hunter's rank and the week's named mark. | rule | dfo-quest |
| `iliacTableGame.js` | 802 | Iliac Hand card game at a tavern table. | both | dfo-society; dfo-ui |
| `instanceDoor.js` | 380 | Public or instanced dungeon door. | rule | dfo-net |
| `interior.js` | 418 | The standalone interior scene. | display | dfo-scene (interior) / dfo-app |
| `interiorContext.js` | 1037 | The shared interior build. | both | dfo-scene (layout); dfo-hosts::doors (swing); dfo-mobiles (NPCs); dfo-items (containers) |
| `interiorNav.js` | 520 | Indoor navigation for the watch and AI. | rule | dfo-combat |
| `journeyFares.js` | 81 | A journey's fare. | rule | dfo-travel |
| `jungleFloorHost.js` | 183 | The jungle floor's flora. | display | dfo-terrain |
| `jungleHost.js` | 238 | Bantha's jungle in the streamed world. | display | dfo-terrain |
| `ketch/` | 3400 | The Sky-Ketch: deck, fight, sky, stations. | both | dfo-arena; dfo-scene |
| `lairHost.js` | 160 | The Revenant lair's door. | rule | dfo-quest |
| `landPropsHost.js` | 501 | Landmarks past the Bay. | display | dfo-scene / dfo-terrain |
| `landformSitesHost.js` | 126 | Landform sites in the Bay. | display | dfo-terrain |
| `lefayMonumentHost.js` | 294 | The monuments' stones and colliders. | display | dfo-scene |
| `legacyHost.js` | 1661 | Project Legacy: family, ageing, inheritance. | rule | dfo-sheet |
| `legacyRemainsStand.js` | 90 | Stands a dead character's remains. | both | dfo-sheet; dfo-hosts::marks |
| `livingWorld/` | 2643 | Living-world parties, roads, trips, remains. | rule | dfo-society |
| `localeData.js` | 341 | Locale tables and the start language. | data | dfo-ui (text) |
| `lockpickHost.js` | 235 | The lockpicking minigame. | both | dfo-sheet (roll); dfo-ui |
| `lootLines.js` | 113 | Beams of light over Rare-or-better finds. | display | dfo-hosts::marks |
| `magicCandle.js` | 260 | The Light effect's candle: sprite, light, wobble. | display | dfo-hosts::marks |
| `mapPlacesHost.js` | 164 | Places on the map. | both | dfo-travel; dfo-ui |
| `marketPiecesHost.js` | 114 | Market stalls' pieces. | display | dfo-scene |
| `mentorHost.js` | 74 | Mentor mode in a party. | rule | dfo-sheet |
| `menu.js` | 516 | The main menu host. | display | dfo-ui / dfo-app |
| `merchantYardsHost.js` | 512 | A town's merchant yards' timber. | display | dfo-scene |
| `mineHost.js` | 552 | Mining and quarrying. | both | dfo-sheet; dfo-hosts (node look) |
| `modWorldData.js` | 306 | Loads a mod's WorldData json. | data | dfo-assets |
| `musicBoxPress.js` | 41 | A placed music box plays its list. | display | dfo-audio |
| `mwMagicFx.js` | 226 | Morrowind spell effects when its data is attached. | display | dfo-render::fx |
| `naval/` | 10075 | Naval: berths, crews, hauls, fleets, lanes, fights. | both | dfo-travel (rules); dfo-scene (ships) |
| `newEraHost.js` | 552 | The New Era event's show. | display | dfo-hosts (later) |
| `npcMarksHost.js` | 304 | Bobbing icons over Morrowind vendors and quest NPCs. | display | dfo-hosts::npc_marks; the icon pass: dfo-render (later) |
| `oceanHolesAbyss.js` | 499 | Ocean Holes' abyss dungeon. | both | dfo-scene; dfo-items |
| `oceanHolesHost.js` | 575 | Ocean Holes' tile work in the streamed world. | display | dfo-terrain |
| `oceanHolesPits.js` | 34 | Ocean pits' wiring. | display | dfo-terrain |
| `ohLootHost.js` | 27 | The abyss's loot upgrade. | rule | dfo-items |
| `orderHouseHost.js` | 58 | A knightly order's house. | rule | dfo-society |
| `overworldForecastHost.js` | 216 | The overworld forecast. | display | dfo-ui |
| `ownerCatchUp.js` | 206 | Foes keep their owner's pace. | rule | dfo-net |
| `panelPicture.js` | 104 | A picture made with the panel pass. | display | dfo-ui |
| `partyPingHost.js` | 562 | The party ping and its floor route. | display | dfo-ui |
| `physicalItemsLayer.js` | 869 | Items standing as themselves on the ground. | both | dfo-items; dfo-hosts::marks |
| `pixelBuild.js` | 1861 | Builds a streamed pixel: ground, town, flats. | display | dfo-terrain / dfo-scene |
| `placeHolds.js` | 186 | LRU of built places (GPU memory). | display | dfo-app |
| `poiEditorHost.js` | 969 | The POI editor in the world. | tooling | dfo-app (staff, later) |
| `poiEditorMount.js` | 259 | Mounts the POI editor. | tooling | dfo-app (staff, later) |
| `poiHost.js` | 600 | Approved POIs standing in the world. | display | dfo-scene |
| `portHost.js` | 628 | Shipyard and lighthouse look. | display | dfo-scene |
| `portalBookHost.js` | 91 | The portal book window. | display | dfo-ui |
| `portalCounter.js` | 116 | Bulk-buying portal shards. | rule | dfo-items |
| `portalFx.js` | 433 | The violet portal animation for companions. | display | dfo-render::fx |
| `portalGates.js` | 232 | Portals a host stands: vortex, step. | both | dfo-travel; dfo-render::fx |
| `portalSkins.js` | 248 | Portal skins from the storefront. | display | dfo-render::fx |
| `portalStoneHost.js` | 152 | Portal stone use. | rule | dfo-travel |
| `potionMakerHost.js` | 196 | Potion maker hooks. | rule | dfo-items |
| `professionsHost.js` | 419 | Professions' wiring. | rule | dfo-sheet |
| `puppetLead.js` | 106 | A puppet leads its owner's last word (desync fix). | display | dfo-mobiles |
| `pvpFlagHost.js` | 346 | PvP flags on this page. | both | dfo-society; dfo-ui |
| `pvpGuardsHost.js` | 98 | PvP guards' hunt. | rule | dfo-society |
| `pvpRulesHost.js` | 69 | PvP flag limits. | rule | dfo-society |
| `quayPool.js` | 317 | Quays the world host stands. | display | dfo-scene |
| `quest/` | 2688 | Quests: bridge, data, foes, sites, questlines. | rule | dfo-quest |
| `questWorld.js` | 475 | The quest machine's world half. | rule | dfo-quest |
| `raidAshore.js` | 134 | Pirate raid ashore. | rule | dfo-combat |
| `raidHost.js` | 72 | Raids' wiring. | rule | dfo-combat |
| `raidSitesHost.js` | 227 | A raided town's places and people. | both | dfo-combat; dfo-scene |
| `realmHoldHost.js` | 126 | The realm's holds said to the player. | rule | dfo-net |
| `realmHomeHost.js` | 242 | The door to a realm character's home. | rule | dfo-net |
| `regionChaseHost.js` | 61 | A region's chase words heard. | rule | dfo-travel |
| `riteHost.js` | 961 | The faithful's rite at a breach's circle. | both | dfo-arena; dfo-hosts (look) |
| `roadFights.js` | 284 | Fights on the road. | rule | dfo-combat |
| `roadStands.js` | 188 | Armed travellers beyond the walls. | rule | dfo-society |
| `roadsidePairs.js` | 85 | A pixel's roadside pairs. | display | dfo-terrain |
| `rocketHost.js` | 157 | The Rocket event's show. | display | dfo-hosts (later) |
| `rollNoticeHost.js` | 191 | Standing and seat notices. | display | dfo-ui |
| `roomBaseRoll.js` | 187 | A room container's base loot roll. | rule | dfo-items |
| `roomLootHost.js` | 868 | Room loot. | rule | dfo-items |
| `saddleHost.js` | 167 | The saddle panel. | display | dfo-ui |
| `sailingCabin.js` | 122 | A sailing cabin through the interior door. | display | dfo-scene |
| `seaBountyHost.js` | 215 | Sea bounties. | rule | dfo-quest |
| `seaHeld.js` | 91 | Harbour office acts held by the home. | rule | dfo-net |
| `seaSeasonHost.js` | 102 | Sea season. | rule | dfo-quest |
| `seaVenturesHost.js` | 291 | Sea ventures. | rule | dfo-quest |
| `seaWreckHost.js` | 271 | A ship wrecked and boarded. | rule | dfo-combat |
| `searchPartyHost.js` | 219 | Party searches. | rule | dfo-net |
| `searchRoom.js` | 152 | Searching tomb objects as a party. | rule | dfo-items |
| `seasonBookHost.js` | 219 | The season book window. | display | dfo-ui |
| `seasonHost.js` | 684 | The battle-pass season in the world. | both | dfo-quest; dfo-ui |
| `seatBanners.js` | 219 | A seat town's banners: palace door, castle, city gates. | display | dfo-hosts::banners |
| `seatFestival.js` | 99 | A festival's music, banners and lanterns. | display | dfo-hosts::banners / dfo-audio |
| `seatHallHost.js` | 68 | A seat's halls. | rule | dfo-society |
| `serpentHost.js` | 930 | The sea serpent world event. | both | dfo-combat; dfo-mobiles |
| `shared.js` | 2893 | Shared helpers: sky controller, fog colour, music director, rest, fall damage. | both | dfo-hosts::street (sky, fog); dfo-sheet/dfo-combat (rest, falls) |
| `shipBoardHost.js` | 65 | Boarding a ship. | rule | dfo-travel |
| `shipFlagHost.js` | 79 | Which boats fly which flags. | display | dfo-scene |
| `shipPortraits.js` | 109 | A ship's picture on the shipmaster's card. | display | dfo-ui |
| `shipyardHost.js` | 497 | The shipmaster's window host half. | rule | dfo-travel |
| `shopRows.js` | 35 | The shop popups' own rows. | display | dfo-ui |
| `siegeNpcs.js` | 303 | The relay's barracks guards and rebels on screen. | display | dfo-mobiles |
| `sigilBrokerPool.js` | 705 | The sigil broker vendor outside a gate. | both | dfo-items; dfo-mobiles |
| `snowCoverHost.js` | 689 | Snow cover on the ground, seamless between areas. | display | dfo-terrain / dfo-render |
| `snowGround.js` | 130 | Snow ground wiring. | display | dfo-terrain |
| `snowfallHost.js` | 631 | Snowfall on the enhanced lane. | display | dfo-hosts::snowfall (switch, flags, pixel box); the snowpack and its surface: dfo-terrain / dfo-render (later) |
| `soundscapeHost.js` | 375 | Ambience and music for sailing and horses. | display | dfo-audio |
| `spawnGroundHost.js` | 71 | Where spawns may stand. | rule | dfo-combat |
| `spawnStandHost.js` | 95 | Standing spawns. | rule | dfo-combat |
| `spoilsPool.js` | 730 | A boss's per-player loot spewed on the floor. | both | dfo-items; dfo-hosts::marks (glow) |
| `staffDragonHost.js` | 71 | Staff's dragon ride. | tooling | dfo-app (staff, later) |
| `staffFlatMapHost.js` | 176 | Staff flat map. | tooling | dfo-app (staff, later) |
| `staffFollowHost.js` | 297 | Staff invisible follow. | tooling | dfo-app (staff, later) |
| `staffFreezeHost.js` | 66 | Staff freeze and staff chat. | tooling | dfo-app (staff, later) |
| `staffPilotHost.js` | 82 | Staff play as boss. | tooling | dfo-app (staff, later) |
| `staffPullHost.js` | 58 | Staff pull a player. | tooling | dfo-app (staff, later) |
| `staffTp.js` | 43 | Staff /tp past the Bay. | tooling | dfo-app (staff, later) |
| `staffViewHost.js` | 589 | Staff overworld view. | tooling | dfo-app (staff, later) |
| `standingHost.js` | 178 | The watch's stop and the law's notices. | rule | dfo-society |
| `starfall/` | 1762 | Starfall event and rewards. | both | dfo-quest; dfo-render::fx |
| `startsHost.js` | 266 | Alternate starts. | rule | dfo-quest |
| `stationFeeHost.js` | 85 | A crafting station's fee. | rule | dfo-items |
| `summonAsk.js` | 99 | Daedra summoning's yes. | rule | dfo-magic |
| `superDungeon/` | 7985 | Super dungeon (Hollow): halls, remnant, spoils, fx. | both | dfo-arena; dfo-hosts (looks) |
| `swapBehind.js` | 149 | Swaps city parts out of view (pop-in fix). | display | dfo-scene |
| `tamrielPlacesHost.js` | 514 | Places past the Bay stood. | both | dfo-scene; dfo-combat (spawns) |
| `tamrielPortsHost.js` | 36 | Ports past the Bay. | display | dfo-scene |
| `tamrielRoadsHost.js` | 169 | Roads past the Bay. | display | dfo-terrain |
| `tamrielSweepsHost.js` | 135 | Sweeps of the places past the Bay. | display | dfo-scene |
| `testPresetHost.js` | 128 | Test presets. | tooling | none (JS tests) |
| `townEconHost.js` | 214 | The town economy. | rule | dfo-society |
| `townMeetsHost.js` | 77 | The towns a pixel's ground meets. | display | dfo-terrain |
| `townPanelHost.js` | 170 | The town notice panel from the compass. | display | dfo-ui |
| `townProbes.js` | 124 | Town probes for tests. | tooling | none (JS tests) |
| `townScratch.js` | 132 | The town loop's scratch buffers. | display | dfo-hosts (internal) |
| `townTalk.js` | 1703 | Town interaction: steal, info, talk. | both | dfo-society (talk law); dfo-ui |
| `townWalkHost.js` | 144 | Town paths in the overworld view. | display | dfo-travel (path) |
| `transitionGate.js` | 71 | Serial, cancellable mode transitions. | display | dfo-app |
| `translationStore.js` | 154 | Installed translation packs. | data | dfo-ui |
| `travelFareHost.js` | 94 | Travel fares. | rule | dfo-travel |
| `travelHorizon.js` | 89 | The overworld map's far horizon. | display | dfo-terrain |
| `travelView.js` | 939 | The travel view's host half. | display | dfo-ui / dfo-terrain |
| `travelViewDungeonModels.js` | 107 | Dungeon models in the travel view. | display | dfo-scene |
| `travelViewDungeonsHost.js` | 82 | Dungeons in the travel view. | both | dfo-travel; dfo-scene |
| `travelViewMarks.js` | 332 | Marks in the travel view. | display | dfo-ui |
| `treeHost.js` | 324 | Logging trees. | both | dfo-sheet; dfo-terrain |
| `treesHost.js` | 100 | Near 3D trees. | display | dfo-terrain |
| `vampireCrypt.js` | 32 | Where a new vampire wakes. | rule | dfo-sheet |
| `vendorHost.js` | 248 | Vendors' wiring. | rule | dfo-items |
| `wagon/` | 1245 | Wagon riders and the wagon warden. | both | dfo-travel; dfo-mobiles |
| `wardrobeCounter.js` | 67 | The wardrobe row at a shop counter. | display | dfo-ui |
| `wildDropHost.js` | 65 | Drops in the wild zone. | rule | dfo-items |
| `wildEscrowHost.js` | 163 | PvP two-phase item handoff. | rule | dfo-net |
| `wildSeizeHost.js` | 44 | Wild zone seizes. | rule | dfo-net |
| `windfallHost.js` | 265 | Falling leaves and debris on the wind. | display | dfo-hosts::windfall (sway, anchor, leaf picks); the gust model and particles: later |
| `windowWorld.js` | 35 | Keeps a shared dungeon's foes running while a window is open. | rule | dfo-net |
| `witchesHost.js` | 318 | The witches' vendor and candy objects. | both | dfo-items; dfo-mobiles |
| `world.js` | 33288 | The streaming world host (towns on terrain, every system wired): the town host. | both | dfo-hosts::street (display); rule crates (rules) |
| `worldModes.js` | 14181 | Interior/dungeon mode machine: swaps draws, light, fog, collider. | both | dfo-hosts::interior (building and dungeon light, clear, glass); dfo-app (mode switch) |
| `worldQuickSave.js` | 157 | Quick save. | rule | dfo-net |
| `worldShotHooks.js` | 1011 | Screenshot hooks for probes. | tooling | none (JS tests) |
| `worldShotProbes.js` | 204 | Screenshot probes. | tooling | none (JS tests) |
| `yardBlockMerge.js` | 218 | Strangers' yards merged a block at a time. | display | dfo-scene |
| `yardCellSync.js` | 262 | The yards a page holds, by block. | rule | dfo-net |
| `yardHeld.js` | 107 | The yard and exchange when the server holds the fleet. | rule | dfo-net |
| `yardNature.js` | 194 | A yard's trees and plants. | display | dfo-terrain |
| `zoneHallsHost.js` | 101 | The open zone's halls. | rule | dfo-society |
