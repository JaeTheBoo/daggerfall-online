# revenant

The revenant system (`src/systems/revenant/*.js`) in `dfo-tail::revenant`. There is one submodule for each JS
file. The fixture is `conformance/tail/revenant.mjs`, with its helpers `revenant.more.mjs`, `revenant.state.mjs`,
`revenant.hook.mjs` and `revenant.gen.mjs`. The test is `tests/revenant.rs`. It runs about 5,000 cases, and each
one matches the JS exactly. Where the JS reads its network, storage, clocks or module state, the fixture opens a
private copy of the module with those calls stubbed (`?tail-stub=`), and the Rust test's closures do what the
stubs do. `src/revenant/data.rs` is generated from the JS by `node conformance/tail/revenant.gen.mjs`, and the
`data` case checks that it still matches.

## Ported

| Module | JS | What |
|---|---|---|
| `feud` | revenantFeud.js | Scars, weaknesses, signatures, kin and band, loyalty, deserter split, lairs, lessons and edge, the foe-record wire fields (`nm`/`ad`/`wq`/`p2`/`rb`, from `net/wire.js`), feud fields read back |
| `personality` | revenantPersonality.js | Personalities, voice lines, the line picker, beast bodies |
| `kinds` | mobileTypes / enemyBasics / mobileFactions | The kinds the rules name, factions, display names, portraits |
| `mark` | unquietMark.js | `unquietId`, `isEventFoe`, `isUnquiet`, and the mark decision with the gate and id passed in |
| `stars` | revenantStars.js | XP, levels, the star sky, holding a star, taking it back, the way to it, stats, loyalty move, rest, errand sky |
| `sheet` | revenantSheet.js | Stand terms, stamp, `wearRevenant` body numbers, the `rv` ask, ask terms, stand shares, and the three rules `serveRevenantRules` registers |
| `gear` | revenantGear.js | Gear slots, refusals, sanitize, worn gear, gear power (on `dfo_items::ItemRules`) |
| `unquiet` | revenantUnquiet.js | Deeds, the flight crafts (as a state machine), wounds, ambitions, the Dread, training, trails, and their words |
| `trophy` | revenantTrophy.js | Kind weapons, nouns, carried template, name, rarity, kind words; `revenantTrophy` with the mint passed in |
| `errands` | revenantErrands.js, errandRoad.js, errandList.js, errandServed.js | Places, ventures, power, odds, new and sanitized errands, the clock, hauls as spoils lists, the home's book answers and frames |
| `record` | revenant.js (records) | Constants, names (DFRandom name banks), epithets, sanitize, merge, save data, portrait, killer |
| `events` | revenant.js (cards) | Event cards, voice parts, taunt moment, flee, cornered, escape, slain and rise lines, rumor, hunt and map words |
| `lair` | src/scenes/lairHost.js | `blocksPlaceEntrance`; the door's `nearest` search (Tamriel-wide `worldPixelOk`, tested past the Bay and at the 8192 bound) |
| `registry` | revenant.js (module state) | `Registry`: the list and tombs, caps and trimming, deeds, a foe's deed (`revenantDeed`: born, ranked, ascended, wounded, scarred, taught, housed), slain, yielded, executed, spared, released, takes and hand-back, the daily loop (`revenantFester`), desertion and betrayal, last stand, flinch, omen, notices; beside it the candidate test, the flee roll and health, the return clock, the loot and the pick of what a killer takes |
| `js` | (none) | The JS value rules the records are read by, the FNV hash, `idStream`, and the English `t()` with plurals |

Not held by fixture cases of their own: the `errandServed.js` frames and answers (`errand_go_frame`,
`errand_call_frame`, `book_answer`, `book_next_wait`, `errand_haul_now`), `rumor_words`, and `Registry::takes`
(the JS's `_lastSlew` cannot be set from outside its module). `lair_after` with an `enterable` test is held.

## CLIENT-DECIDES

The JS client decides these outcomes with its own `Math.random`, or with a draw seeded from the record. They are
ported so the Rust client can predict the same result. To stop trusting the client, the server would have to make
each draw and send the outcome.

- `revenantTrophy.js:156` `revenantTrophy`, and `:144` `trophyRarity`: the weapon a beaten revenant drops and its
  rarity. A Dread's trophy is always legendary. The server would need the record (rank, dread, id, carried items)
  and the player's level, and would have to mint the item itself.
- `revenantErrands.js:360` `errandHaul`, and `:411` `deliverHaul`: what an errand brings home. The draws come from
  `idStream(id, errand:<seed>)`, so they are deterministic, but the client picks the seed in `newErrand` (`:236`).
  `errandServed.js` already asks the home for the haul when the home holds the errand
  (`server/src/homeErrand.js`, `game-server/src/errandRolls.js`). The page's own haul is the fallback. The server
  would need to own the seed and the tiered-gear roll.
- `revenant.js:1066` `revenantLoot`, and `:1080` `grantRevenantLoot`: the gold and gear a revenant drops
  (`registry::revenant_loot`, `hoard_mult`). Its level gate (LOOT-GATE) is read through the caller's closures,
  as the JS reads it; its numbers are not copied. The server would need the level, rank and hoard, and would roll
  the gear and gold itself.
- `revenant.js:725` `rollRevenantFlee`: whether a hurt foe flees (`registry::roll_flee`). The server would need
  the foe's health and stamp, and would roll it.
- `revenant.js:946` `pickTaken`, and `:956` `revenantTakes`: which of the player's items a killer takes
  (`registry::pick_taken`, `Registry::takes`). It is seeded by the id and kills, but the client removes the item
  from its own inventory. The server would need the player's inventory and would move the item.
- `revenant.js:1422` `revenantFester`, `:1496` `revenantDeserts`, `:1533` `revenantBetrays`: the daily loop's
  rank-ups and desertion rolls, and a sworn one leaving with the player's gear (`Registry::fester`, `deserts`,
  `betrays`). The server would need the list and the day clock, and would own the desertion roll and the split.
- `revenant.js:537` `revenantDeed` (`Registry::deed_of`): the epithet draws and the return clock (`dueFrom`).
  The server would need the deed and the foe, and would draw both.
- `revenantFate.js:112` `beginLastStand`: the roar and phase-two draws. Not ported.
- `revenantArts.js:146` `drawArt`: seeded by the id, so deterministic. Not ported.

## DEAD?

None. `errandRoad.js` is live: `server/src/homeErrand.js:14` imports `ERRAND_MAX`, `isErrandPlace`,
`isErrandVenture` and `errandRoadMinutes`, and `test/server/errand_played.test.js` uses it. It is ported inside
`errands`. `grep -rln errandRoad src server game-server server-account test` finds `homeErrand.js`,
`errand_played.test.js` and `relayversion.test.js`.

## Skipped

- `revenantArts.js` (734 lines): arts, their numbers and words, the ward and might bundles, and the sworn art step.
  Not ported. Its pure part (`drawArt`, `taughtArt`, `artOf`, `swornArtNumbers`, `artMagnitude`, `artSpell`,
  `artWords`, `wardEdge`) is the next piece to port. `revenantArtFrame` and `swornArtStep` drive combat AI, so
  they stay in the runtime.
- `revenantFate.js` (385 lines): yield, execution, spare, the tear-away, and the fate model. Not ported. The steps
  are timers on the live entity (`yieldStep`, `executionStep`, `roarStep`). The numbers they use are already here
  (`last_stand_health`, `stand_health`, `phase_two`).
- `revenantCompanions.js` (807 lines): the retinue, calling and sending, errand charge clocks, gear and star
  books, and the sworn fight step. Not ported. Its refusals and loyalty moves sit on ported rules (`gear_refusal`,
  `loyalty_move`, `moved_loyalty`, the `errands` clock).
- `revenant.js` parts still in the runtime: `revenantFleeStep` (it drives the foe's AI and craft each frame; its
  rules are `roll_flee`, `flee_health` and the `unquiet` craft machine), `revenantRumor` (it reads the session's
  rumor state; `rumor_words` is ported), `revenantRoutable`/`revenantRoutSweep` (harm-fight timers; a rout is
  `deed_of` with `routed`), `revenantForLair`/`releaseRevenantStand` (live claims), `ensureMirror`/`persist`
  (storage), `inheritRevenant`, the blow and hurt listeners, and `revenantSpawnOptions`/`applyRevenant`.
- `revenantVoice.js`: a presenter hook (`setRevenantPresenter`, `revenantSay`). There is no rule in it.
- `applySwornGear`'s armour values, persistence (`appStorage`, mirrors), and the registration listeners.
- `src/net`: `gsWire.js` `readGsRevenant`, the `rv` ask and the Fate/Named frames are already in `dfo-wire`
  (`gs/read.rs`, `gs/up.rs`), and `REVENANT_NAME_MAX` is in its relay limits. The led-host parts are in `dfo-net`
  (`gs_hosts/led.rs`). `foeBounds.js` revenant stages belong to the foe bounds group. `errandBook.js` and
  `spoilBookShape.js` errand rows are the home's books (server-side).

## RULES-FOUND rows

- `src/scenes/lairHost.js` (marked for dfo-quest) is about revenants: it is the door of a revenant's lair, and no
  other crate held it. Its rule part is ported here as `revenant::lair` (`blocks_place_entrance`,
  `nearest_lair_door`, `LAIR_MEND_PX`, a Tamriel-wide `world_pixel_ok`). `createLairDoor`'s caches, and its
  reading of the layout, arch meshes and bounty dungeons, belong to the host and are left to the caller as
  closures. The row in `dfo-hosts/RULES-FOUND.md` (not this group's file) can point here.
