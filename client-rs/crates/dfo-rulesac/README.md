# dfo-rulesac

A dish eaten from the pack (cookItems.js `dishUse`), and the Overworld's band and raider chases the world host
keeps inline in src/scenes/world.js: what is pruned, spent, heard, said, yielded and forgotten.
`conformance/dfo-rulesac.fixture.mjs` runs each `conformance/dfo-rulesac/<part>.mjs` against the real JS and writes
`fixtures/dfo-rulesac/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulesac` holds every case to
it. The world.js parts read each function's text out of world.js and run it over a fake host (the timers fixture's
way), with the real travelBands.js, seaRaiders.js and wildAlert.js under it.

| Module | Ports | Conformance part |
|---|---|---|
| `dish_use` | src/systems/cookItems.js `dishUse`; src/net/recipeLaw.js `dishSpell`, `DISH_LEVEL` | `a_dish` |
| `band_chase` | src/scenes/world.js the band book (`travelViewBands`, `bandPrune`, `bandMake`'s keep, `bandPlace`, `bandDrop`, `bandPeerChase`, `bandSpend`, `bandHear`, `bandWord`, `bandFrame`, the load's reset), the raider book (`travelViewRaiders`, `seaRaidSpend`, `seaRaidPeerChase`, `seaRaidHear`, `seaRaidHeld`, `seaRaidWord`, `raidFrame`), `overworldLedgerHeard`'s `sp`, `overworldLedgerFrame`'s stale test | `b_band` (b_band, c_raid, d_stale) |

## Each JS file's end

DONE
- src/systems/cookItems.js: `dishUse` (`dish_use`). The rest of the file is dfo-sysa `cook_items`'s.
- src/net/recipeLaw.js: `dishSpell` (`dish_use::dish_spell`).
- src/scenes/world.js: the band and raider chase books listed above (`band_chase::BandBook`, `RaidBook`,
  `ledger_heard_spent`, `said_spent_stale`). `wildBands` is dfo-arena `wild::alert::WildAlert`, reused.

PORTED ELSEWHERE
- src/systems/travel/travelBands.js: `chaseYields` (dfo-sysb `naval::naval_raiders::chase_yields`); `bandLifeOf`,
  `bandChaseStep`, `bandWordOf`, `validBandWord`, `bandNearMe`, `bandSight` and the numbers (dfo-rulesc
  `systems::travel::bands`, read).
- src/systems/seaRaiders.js: `chaseStep`, `raiderWordOf`, `validRaiderWord`, `raiderNearMe`, `raiderLifeOf`,
  `raiderSight` (dfo-events `raid::sea`, read).
- src/systems/wild/wildAlert.js: `createWildAlert` (dfo-arena `wild::alert`, read).
- src/systems/cookItems.js: `isDish`, `dishOf`, `handOfDish`, `feedEffect`, `dishStandsLine`, `feastSharedLine`,
  `shareFeastWith` and the rest: dfo-sysa `cook_items` (read).

WIRING
- src/scenes/world.js: the band chase's host reads (`bandsNear` with `bandOk`, `bandNight`, `wanderAt`, `bandMake`'s
  `rollGroupComposition`, `bandRoom`, `journeyMet`, `bandYaw`, `bandStand`, `owSaySpent`, the feet, clocks and holds)
  and the raiders' (`raidersNear`, `tvRaidSea`, `raidContact`, `raidShips`, `naval.raiderHeld`) come in through
  `BandDoor` and `RaidDoor`.
- src/systems/survival/items.js `eatFood`, src/systems/survival/food.js `foodName`, src/systems/effects.js
  `assignModBundle` and the host's share door (`setFeastShare`) come in through `DishDoor`.

## CLIENT-DECIDES

- `band_chase::BandBook::frame`: src/scenes/world.js:29455 (the notice roll that starts a band's chase) and :29443 (a
  band spent once it stood or ran out of tries).
- `band_chase::RaidBook::frame`: src/scenes/world.js:29683 (a raider alongside makes the mod's raid).
- `dishUse`'s die is C&C's eat's (the `DishDoor::eat_food` seam).
