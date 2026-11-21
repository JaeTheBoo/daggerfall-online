# dfo-rulesg

The 27 rule files the drawing trace handed back (`/mnt/project-files/rust-client/trace-render.md`, "Rules, flagged
back"). `conformance/rulesg.fixture.mjs` runs each `conformance/rulesg/<part>.mjs` against the real JS and writes
`fixtures/rulesg/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulesg` holds every case to it. The
cases sit on the Bay and past it: negative and far pixels, the seven capitals, ships at far coordinates.

| Module | Ports | Conformance part |
|---|---|---|
| `camp_shared` | world/campShared.js: camp kinds, campTagsOf, validCampTags, groupCamps, campLabel | `a_world` |
| `wod_shared` | world/worldOfDaggerfall/wodShared.js: the site ids and tests, validSites, validSiteTags, yieldsTo | `a_world` |
| `foe_handover` | world/foeHandover.js foeHandoverFrames | `a_world` |
| `haul_species` | world/haulSpecies.js keyRng, speciesOfHaul (pickSpecies is dfo-worldrules') | `a_world` |
| `tamriel_people` | world/tamrielPeople.js provinceNameBank | `a_world` |
| `town_table` | world/worldWide/townTable.js createTownTable | `a_world` |
| `bay_places` | world/worldWide/bayPlaces.js bayPlaceRows | `a_world` |
| `past_bay_rows` | world/pastBayRows.js pastBayPlaceRows, pastBaySites | `a_world` |
| `world_ports` | world/worldWide/worldPorts.js portIdOf, portIdOfLocation, beyondPorts, createWorldPorts | `a_world` |
| `living_watch` | scenes/livingWorld/livingWatch.js watchStep | `b_living` |
| `road_strike` | scenes/livingWorld/roadStrike.js strikeRoad (with townTalk.js nearestPerson) | `b_living` |
| `trouble_foes` | scenes/livingWorld/troubleFoes.js troubleFoesOf | `b_living` |
| `remains_goods` | scenes/livingWorld/remainsGoods.js: the goods (`own`), and `remains_served_goods` (them under the home) | `b_living` |
| `site_served` | scenes/livingWorld/siteServed.js: chestServed, remainsServed, served, laid (the home is the caller's `SpoilHome`) | `e_site_pack` |
| `quest_pack` | scenes/quest/questData.js loadQuestPack: the pack off disk from a root, getQuestSourceLines, readListTable | `e_site_pack` |
| `forage_fix` | systems/foraging/foragingLaw.js FORAGE_FIX_PATCHES, applyForageFix (questData.js's need; no crate had it) | `e_site_pack` |
| `naval_rams` | scenes/naval/navalRams.js: helm, galleys, peer, clear | `c_naval` (rams in `c_naval_rams`) |
| `ship_damage` | systems/naval/navalDamage.js createShipDamage: `apply` and `settle`, the states (what a ram lays) | `c_naval` (in `c_naval_rams`) |
| `naval_pvp` | scenes/naval/navalPvp.js: helm, struck, wreck, takeHold, captainNear | `c_naval` |
| `peer_hulls` | scenes/comeSailAway/peerHulls.js: hullPlan, hullsPassing, hullsStood, deckPressed, peerHullSweep | `c_naval` |
| `eg_hero_frags` | net/eliteGates/egHeroFrags.js egHeroFragLaws over dfo-loot's registry of the eleven egfrags law halves | `d_hero` |
| `grant_law` (now in dfo-net, `dfo_net::grant_law`: it reads dfo-net's cover and relay version, and dfo-net reads this crate) | net/grantLaw.js, the reader's half: grantBytes, verifyGrant, grantRefusal, grantMarksAllow, grantElite, grantRng, grantDice, wireGrant, grantPixelReadBack, grantKindOf, relaySupportsGrant*, the reader's numbers | `f_grant` |
| `maul_claim` | scenes/seasonHost.js claimMaul (as asks and answers), the proof's hearer, tendMaul's re-asks | `f_grant` |
| `lands` | world/tamriel/tamrielLands.js: LANDS (`tools/lands_table.mjs` writes `lands/table.rs`), forestQuantile, DEAD_TREES, landOf, landKeyAt, landsNine, landGroundSet; tamrielGround.js climateNeighbourIn | `f_lands_jungle` |
| `jungle_nature` | world/terrain/jungleNature.js: JUNGLE, JUNGLE_PALMS, JUNGLE_COVER, jungleStandNoise, canopySite, jungleWhole, pick, fromPool, canopySpecies, gladeField, pairTile, and jungleLayout's tile pass (`jungle_tiles`) | `f_lands_jungle` |
| `biomes` | world/tamriel/tamrielBiomes.js: BIOMES (`conformance/tamriel-biomes.gen.mjs` writes `biomes/table.rs`), BIOME_BY_KEY, ASH_COUNTRY, wanderPoint, heartsAnchor, standSeeds, biomeAtPicture, biomeStamp, the cache, tamrielBiomeAt; tamrielGeography.js provinceAt, rangeLiftBy, spineDistance; segment.js segmentDistance | `g_biomes` |
| `gs_foe_casts` | net/gsWire.js hitHand (`hit_hand`); scenes/gsFoeCasts.js: COMPANION_ASKED_MS, SELF_CAST_TAKEN_MS, ownCompanion, companionNumber, centimetres, stockIndex, createGsFoeCasts (`GsFoeCasts`: spell, self, absorbed, turned, companion, asked; the queue is `flush`), and the `ally` frame gsToldHost.js `tell` also builds (`ally_frame`) | `h_gs_casts` |

## What stays the host's (display and wiring)

- The ports decide and answer; the host applies: my helm's ram (strike, then my recoil, before `galleys` runs), a PvP
  word's damage, the watch's deeds on the town, the
  road's blood, crime tally and civilian hit. The JS calls those directly.
- worldPorts.js `withBay` (the Bay's array joined to the list, kept by identity) is plumbing over the host's own lists.
- tamrielCapitals.js (where each capital stands on the live fit, its slices' names, harbour and canal) and
  worldGrid.js theatreAt are not ported here: the host hands them in (`CapitalIn`, `capital_at`, `theatre_at`).
- peerHulls.js reads a boat's box from its collider meshes (prefabColliders.js): the host hands the posed points and
  the root's inverse in. The zone's word (wildZone.js wildHere) comes in as `meet`.
- navalPvp.js `attach`, `open`, `shot` and `peerAt` hand through to the guns' module (seaBroadsides.js).
- remainsGoods.js: the corpse picture and the class's loot key (travellerSprites.js classLookOf, dfo-mobiles) and the
  dungeon's laying.
- siteServed.js: the home's half (spoilHome.js `spoilsServed`, `spoilsNow`: asking the session, keeping its answers)
  is the caller's `SpoilHome`; a coin's claim (coinOrigin.js `coinMarked`) comes back as `LaidPiece::coin` for the
  host to register.
- questData.js: the pack's lines are the quest machine's input (dfo-quest); the patched entry's words in the player's
  language come in as `sham_trail`, and the questlines' switch as `questlines`.

- The galleys' rams are the exception: `galleys` lays each hurt and recoil itself, in the JS order, because the next
  galley reads them. The host does the rest of its strike (provoking, the state change's words) from the answers.
- The helm's stem reads the mod's own build while it stands (`MyBoat.mod_build`, the models' `setShipStanding`).
- `peer_hulls` takes a boat outside both lists in `others`, with its own peer key.

## The stream hosts' lands and jungle

- landPropsHost and groundSets: `lands::land_of(key)` gives a zone's `Land` (its `props` for landSites' owners, its
  `ground` for the dress); `lands_nine(zone_at, frame, px, py)` the pixel's 3x3; `land_ground_set(...)` a climate
  set's `GroundSet` (format `Lands { zone, archive }` with dfo-hosts' `ground_set_key`). `LandProp.kind` and `.looks`
  are names: map them with dfo-scene's `LAND_KINDS` and `look_index`. `PropWhere` mirrors dfo-scene's `Where`.
- grahtHost's stand: `jungle_nature::jungle_tiles(&JungleIn { .. })`, then dfo-scene `graht_sites` with
  `grows_on`/`steep_at` from the tiles, as `tests/f_lands_jungle.rs` `tile_case` wires it. The trails' gate is
  `tiles.whole || dfo_terrain::jungle::trails::trails_reach(&nine)`.
- The zone under a pixel: `biomes::Biomes::new(land)`, then `&|x, y| biomes.zone_key(x, y)` as the `ZoneAt`, and
  `biomes.jungle_at(px, py)` for gatherHost.js withJungleWord's `jungle: true`. `land` is `AuthoredLand` (no trace)
  or the host's `BiomeLand` over dfo-terrain's `LandLaw` and `Relief` plus the Waterfront canal (tests/g_biomes.rs).
  Regenerate `biomes/table.rs` with `node client-rs/conformance/tamriel-biomes.gen.mjs` when the JS table changes.
- Gaps (not ported anywhere yet): tamrielFrame.js tamrielFrameInBay (a `Frame`), terrainNature.js placesPull and natureCleared (closures in
  `JungleIn`), jungleLayout's flats (canopy, understorey, floor) and jungleRoadside.js standPairs. dfo-terrain's
  `eco_noise` is `pub(crate)`, so `jungle_nature` keeps its own copy; it could be made `pub` there.

## Could move to dfo-sea

- `ship_damage` (createShipDamage's apply and settle), and the mod builds' stems in `naval_rams` (`MOD_BOW_Z`).

## CLIENT-DECIDES

- src/scenes/livingWorld/livingWatch.js:39 `watchStep`: a converted resident's end (slain, killed, back) is judged on
  the page. Server: the town's residents and the guard's killing blow.
- src/scenes/livingWorld/roadStrike.js:46 `strikeRoad`: the swing at a traveller is judged on the page. Server: the
  road's travellers and the swing's ray.
- src/scenes/naval/navalRams.js:92 `helm`, :157 `onMine`, :183 `onShip`: the rammer's client deals the blow and rolls
  the men. Server: both hulls and the contact.
- src/scenes/livingWorld/remainsGoods.js:31 `own`: the remains' goods are rolled on the page's dice. Server: roll them
  from the resident and the key. Under a home that holds the rules the home's roll is laid instead (siteServed.js).
- src/scenes/livingWorld/siteServed.js:33 `served`: with no home that holds the rules (or a home that answers `off`),
  a hideout's chest and a resident's remains lay the page's own roll. Under the home the server rolls them.
- src/scenes/livingWorld/troubleFoes.js:26 `troubleFoesOf`: the trouble's foes are rolled on the page. Server: roll
  them from the trouble's place.
- src/world/haulSpecies.js:24 `speciesOfHaul`: the page names the fish; the judge mints the trophy by the same law.
- src/scenes/seasonHost.js:473 `claimMaul`: on the account service's yes the page mints the Resonant Maul itself
  (`mintResonantMaul`). Server: the service's answer carries the piece.
