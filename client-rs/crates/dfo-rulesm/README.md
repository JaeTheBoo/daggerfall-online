# dfo-rulesm

The dungeon fight's timing (a held blow's cues, a swing the game server rolls), the owner's half of a foe's body
claims, and a town's economy as the client reads it. `conformance/dfo-rulesm.fixture.mjs` runs each
`conformance/dfo-rulesm/<part>.mjs` against the real JS and writes `fixtures/dfo-rulesm/<part>.json` as
`[name, args, answer]` cases; `cargo test -p dfo-rulesm` holds every case to it.

| Module | Ports | Conformance part |
|---|---|---|
| `tell_cues` | src/scenes/hostCombat.js `tellCues`: WIND, RELEASE and LAND of a telegraphed blow, the perfect dodge's ring, the threat mark | `a_tell` |
| `served_swings` | src/scenes/gsBlowHost.js `servedSwings`, `servedSwingHeld`, `keyOf`, `SERVED_SWING_KEPT_MS`; src/scenes/hostCombat.js `zeroDamageHitSound`; src/scenes/dungeonContext.js `resolvePlayerHit`'s held zero-damage sound and the `hit` frame's steps | `b_served` |
| `body_owner` | src/scenes/bodyLootHost.js the owner's half (`ownState`, `addPlace`, `settleOwn`'s takes, `ownerPeek`, `askBudget`, `ownerClaims`, `sayVerdicts`), as src/scenes/exteriorFoes.js wires it | `c_body` |
| `town_econ` | src/systems/town/townEcon.js `createTownEcon`: `prosperityOf`, `bandOf`, `exchangeOf`, `shopFactor` | `d_town` |

## Flag-backs landed

- src/scenes/hostCombat.js, the held foe's blow schedule: `dfo_rulesm::tell_cues::TellCue::step`.
- src/scenes/dungeonContext.js `servedSwings`, the damage frame's timing: `dfo_rulesm::served_swings::ServedSwings`
  (`swing`, `held`, `kept`), `served`, `key_of`, `swing_zero_sound`, `zero_damage_hit_sound`, `hit_frame_steps`.
- src/scenes/exteriorFoes.js, the owner's half of body claims: `dfo_rulesm::body_owner::BodyOwner` (`mint`,
  `own_take`, `peek`, `claims`, `frame_settled`) and `OwnBody`.
- src/systems/town/townEcon.js `createTownEcon`: `dfo_rulesm::town_econ::{reading_of, prosperity_of, band_of,
  exchange_of, shop_factor}` over a `TownEconHost`.

## Each JS file's end

DONE
- src/scenes/hostCombat.js: `tellCues` (`tell_cues`), `zeroDamageHitSound` (`served_swings`). Outside this item's
  scope and left: `landBlowEffect`, `playerBlowFrame`, the aimed shot, the loot spawn chain, `windupDoor`. Already
  ported elsewhere: `playerAttackGrunt`, `playerPainVoice`, `windupFeedback` (dfo-app `hosts::combat::fight`),
  `calmLine` (dfo-app `hosts::gs`).
- src/scenes/gsBlowHost.js: `servedSwings`, `servedSwingHeld`, `keyOf` (`served_swings`). The rest of the file
  (`sendServedSwing`, `landServedBlow`, shots, spells) is PORTED ELSEWHERE: dfo-app `hosts::gs::blow`.
- src/scenes/dungeonContext.js: `resolvePlayerHit`'s served pass and the weapon rig's `hit` frame steps
  (`served_swings`). The rest of the host is not this item's.
- src/scenes/bodyLootHost.js: the owner's half (`body_owner`). The reader's half is PORTED ELSEWHERE: dfo-app
  `hosts::dungeon::body_loot` (`hear`, the peek) over dfo-loot `body_loot`; the claimer's ledger is dfo-loot `claims`.
  NOT REACHED: the reader's claims through the window (`settleReader`, `sendClaims`, `takePuppet`) and the legacy take
  (`legacyTake`, `grantCorpse`, `legacyBack`): they need the window's item moves, which are the host's.
- src/scenes/exteriorFoes.js: the owner's half of body claims, through bodyLootHost.js (`body_owner`). The rest of
  the pool is the scenes rounds' (dfo-hosts `foes`, see the earlier reports).
- src/systems/town/townEcon.js: `prosperityOf`, `bandOf`, `exchangeOf`, `shopFactor` (`town_econ`). NOT REACHED:
  `tipAt`, `panelLinesAt`, `tipFnAt`: townEconLaw.js `townTipOf` and `townPanelLinesOf` are in no crate yet (dfo-netrest
  `laws::town_econ` left them to the seat port).

PORTED ELSEWHERE
- src/characters/weaponStates.js, the wielder's ctx (`{ entity, weaponType, usingRightHand }`: the hand's type, its
  weapon's weight against Strength, the pace powers): dfo-combat `swing` (`SwingCtx`, `Wielder`, `HandWeapon`,
  `read_swing`, `melee_weapon_anim_time`, `bow_reload_seconds`, `swing_pace_pct`), checked by reading it and its
  fixture conformance/combat_swing.fixture.mjs, which builds each ctx from a real fighter in either hand
  (`usingRightHand`) under all three laws. The machine's frame clock is also dfo-fpview `machine`. The host fills
  `Wielder::item` from the hand the swing is in (src/combat/swingLaw.js's equip slot pick).

## CLIENT-DECIDES

- `body_owner::BodyOwner::claims` (src/scenes/bodyLootHost.js:231 `ownerClaims`): the body's owner, a client, grants
  every peer's take of its foe's body. Server: hold the bodies' lists itself (as gsBodyHost.js already does for the
  foes it runs).
- `body_owner::BodyOwner::own_take` (src/scenes/bodyLootHost.js:150 `settleOwn`): the owner judges its own takes.

No other rule here decides an outcome: the cues and the held sound are what the client shows; the served pass keeps a
swing for the server's verdict; the town's reading is the TE1 law's on rows the host was handed.

## What stays the host's

- Playing the cues and sounds, the threat bar and the "Perfect" word, the blood and the foe's door at the hit frame.
- The window over a body (`composeOwn`, `ownWindow`), lifting a refused take back out of the pack and saying
  `ROOM_TAKEN_TEXT`, sending the frames through the hit queue and reporting each verdict frame's fate.
- Which towns, seats, raids, shares, lanes and regions the town economy reads.
