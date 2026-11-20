# dfo-combat

The combat rules the Rust client shows and predicts, ported from the JS in `src/` and held to it bit for bit by
`conformance/combat_*.fixture.mjs`. The game server decides damage and hits; this crate computes what the client
needs to show a fight and to build the intent it sends.

| Module | JS it ports | What it gives the client |
|---|---|---|
| `swing` | `characters/weaponStates.js`, `combat/swingLaw.js`, the two Roleplay & Realism swing laws | The weapon machine (strike states, frames, hit and done moments, the bow's draw, cooldowns), the swing's clock under each law, blow and shot schedules, gestures |
| `view` | `combat/fpsWeapon.js`, `playerWeapon.js` `_tuneClassic` | `WeaponView`, the first-person weapon's state for the drawing thread: weapon type, state, frame, anim row, technique, the blow's clock; where a frame sits on screen |
| `cast` | `combat/fpsSpellCasting.js`, `systems/castSpeed.js` | The spell hands' steps, release, recovery and hold; the cast's rate; where the hands sit; the readied hands |
| `terms` | `net/gsSwingTerms.js`, `net/bossBlowLaw.js` | The terms a `hit` or a shaft carries (way, off hand, technique and press); the boss room's readers |
| `feel` | `net/combatFeel.js`, `scenes/puppetLead.js` | Round trips, answer times, snaps, fixes and frame times of a fight; the puppet's lead |
| `technique` | `combat/techniques.js`, `combat/technique/*` | The roster, reach, aim and flight laws, refusals, cooldowns, HUD chips |
| `hands` | `combat/twoHands/*`, `combat/diverseWeapons/*` rules | Single, fists and dual modes, the off hand's burden and to-hit, guard, pair spread, run pump; Diverse Weapons' file names |
| `reach` | `combat/playerWeapon.js`, `spineAim.js`, `rigMuzzle.js` | Reach, sphere-cast target picking, the hands in use, gestures |
| `gun` | `combat/gun/*`, `arrowFlight.js`, `bowBloom.js` | The guns' machines and feel, recoil and shake, the sheets' geometry, the shaft's flight laws, the bow's bloom |
| `blood` | `combat/blood/*` (data and timing) | When blood shows, how much, how long it stays wet |
| `damage` | `combat/formulas.js`, `pcaao.js`, `duelCombat.js`, `pvp*.js` and small rule files | The hit and damage chains, matching the JS (see CLIENT-DECIDES) |

Run `node conformance/run-all.mjs` before `cargo test`: the combat fixtures are generated (seeded, no ARENA2 data)
and stay out of git.

## CLIENT-DECIDES

Places where the JS client computes an outcome the server takes on its word. The port matches each one so behaviour
is the same today; none is new.

- `src/combat/duelCombat.js` `resolveDuelStrike`: the striker's page rolls the PvP blow; the relay only clips it.
- `src/combat/siegeCombat.js` `siegeSpellNumbers`, `src/combat/pvpSpellCrit.js` `pvpCritHarm`: the caster's page rolls
  a spell's harm and crit.
- `src/combat/formulas.js:609` `calculateAttackDamage` (and `:480` `weaponAttackDamage`, `:420`
  `handToHandAttackDamage`, `:385` `calculateSuccessfulHit`, `:507` `backstabDamage`), `src/combat/pcaao.js:1614`
  `pcaaoAttackDamage`: the page rolls hit, damage, crit and backstab on foes it hosts (`playerWeapon.js:1251`
  resolveHit, unless `served`). The game server runs the same JS for its own foes.
- `src/combat/formulas.js:569` `damageEquipment`: item wear is decided on the page (not ported).
- `src/combat/twoHands/handsLaw.js:253` `offHandToHit`, `:281` `offHandDamage`: applied on the page at
  `playerWeapon.js:1250-1262` and `duelCombat.js:249-250`; the server runs them too for its foes.
- `src/combat/arrowFlight.js:499` playerArrowHitFoe, `:578` playerArrowDamage, `:594` lodgeShaft: a shaft's damage and
  lodging on the page when the server does not take the shot.
- `src/combat/bowBloom.js:22` bowBloomShot (the spread direction), `:78` bowShotStamp, `:84` bowFastDamage: the page
  stamps the stacks; the server recomputes them on its own gap.
- `src/combat/techniques.js:698-702` pay: the page drains its own fatigue and starts its own technique cooldown.
- `src/combat/techniques.js:906,932` spendAmmoFor, `:910,934` tallySwingSkills: the page spends its arrows and
  tallies its own skill use for a technique's shot.
- `src/combat/techniques.js:946` `turn = Math.random()`: the page picks where a Volley falls; the server flies it.
- `src/combat/technique/techniqueBlow.js:46` blowReaches, `:96` techniqueBackstab: the page picks a technique's foes
  and backstab on foes it hosts.
- `src/characters/weaponStates.js:24` getMeleeWeaponAnimTime and `:144` swingPacePct: the page sets its own swing
  cadence (Speed, weight, the pace powers). The game server holds only a floor (`SWING_FLOOR_S`,
  `game-server/src/seatHands.js:7`), so a page may swing at any pace above it.
- `src/combat/fpsSpellCasting.js:77` CAST_RECOVER_S over the cast's rate: the page paces its casts; the server holds
  only `CAST_RECOVER_S / CAST_RATE_MAX` (`game-server/src/spells.js:39`).

## DEAD?

None found: every ported file is reached from `src/main.js` or imported by `game-server/`.

## Not ported here

Drawing and sound belong to the other thread: `fpArm.js` (the Morrowind arm), `weapon/weaponRig.js` and
`weapon/weaponWidget*.js`, `shieldWidget*.js`, `climbHands.js`, `climbRig.js`, `heldPose.js`, `thunderlockArt.js`,
`combatVoices.js`, `technique/techniqueFx.js`, the blood decals' pools and atlas, the guns' viewmodels and pixel keying.
Also not ported: `combatStats.js` (the Stats page's estimates), `enemyEquipment.js` and `rriEnemyEquipment.js` (a foe's
kit, rolled where the foe is built), `pcaaoMeanerMonsters.js`, the technique runner (`stepTechnique`, `claimShot`), and
pvpGearPowers (needs the loot powers in dfo-items). Each module's doc names what it leaves out.
