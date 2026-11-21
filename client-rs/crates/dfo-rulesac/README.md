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

## Each JS file's end

DONE
- src/systems/cookItems.js: `dishUse` (`dish_use`). The rest of the file is dfo-sysa `cook_items`'s.
- src/net/recipeLaw.js: `dishSpell` (`dish_use::dish_spell`).

PORTED ELSEWHERE
- src/systems/cookItems.js: `isDish`, `dishOf`, `handOfDish`, `feedEffect`, `dishStandsLine`, `feastSharedLine`,
  `shareFeastWith` and the rest: dfo-sysa `cook_items` (read).

WIRING
- src/systems/survival/items.js `eatFood`, src/systems/survival/food.js `foodName`, src/systems/effects.js
  `assignModBundle` and the host's share door (`setFeastShare`) come in through `DishDoor`.

## CLIENT-DECIDES

None yet: `dishUse`'s die is C&C's eat's (the `DishDoor::eat_food` seam).
