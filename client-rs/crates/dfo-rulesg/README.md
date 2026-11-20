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
| `remains_goods` | scenes/livingWorld/remainsGoods.js: the goods (`own`) | `b_living` |
| `naval_rams` | scenes/naval/navalRams.js: helm, galleys, peer, clear | `c_naval` (rams in `c_naval_rams`) |
| `ship_damage` | systems/naval/navalDamage.js createShipDamage: `apply` and `settle`, the states (what a ram lays) | `c_naval` (in `c_naval_rams`) |
| `naval_pvp` | scenes/naval/navalPvp.js: helm, struck, wreck, takeHold, captainNear | `c_naval` |
| `peer_hulls` | scenes/comeSailAway/peerHulls.js: hullPlan, hullsPassing, hullsStood, deckPressed, peerHullSweep | `c_naval` |
| `eg_hero_frags` | net/eliteGates/egHeroFrags.js egHeroFragLaws over dfo-loot's registry of the eleven egfrags law halves | `d_hero` |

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
- remainsGoods.js: the corpse picture and the class's loot key (travellerSprites.js classLookOf, dfo-mobiles), the
  home's served roll (siteServed.js) and the dungeon's laying.

- The galleys' rams are the exception: `galleys` lays each hurt and recoil itself, in the JS order, because the next
  galley reads them. The host does the rest of its strike (provoking, the state change's words) from the answers.
- The helm's stem reads the mod's own build while it stands (`MyBoat.mod_build`, the models' `setShipStanding`).
- `peer_hulls` takes a boat outside both lists in `others`, with its own peer key.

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
  from the resident and the key.
- src/scenes/livingWorld/troubleFoes.js:26 `troubleFoesOf`: the trouble's foes are rolled on the page. Server: roll
  them from the trouble's place.
- src/world/haulSpecies.js:24 `speciesOfHaul`: the page names the fish; the judge mints the trophy by the same law.
