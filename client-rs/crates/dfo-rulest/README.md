# dfo-rulest

The combat laws the scene hosts share (src/scenes/hostCombat.js) and the ask that a game server hold a page's own
foe (src/scenes/gsLedHost.js). `conformance/dfo-rulest.fixture.mjs` runs each `conformance/dfo-rulest/<part>.mjs`
against the real JS and writes `fixtures/dfo-rulest/<part>.json` as `[name, args, answer]` cases;
`cargo test -p dfo-rulest` holds every case to it.

| Module | Ports | Conformance part |
|---|---|---|
| `kit` | src/scenes/hostCombat.js `attackSkillOf`, `isBowWeapon`, `hasBowAttack`, `tallySwingSkills`, `backstabChanceOf`, `SWING_WEAPON_FATIGUE_LOSS`, `makeEnemiesHostile`, the aimed shot (`takeAimedShot`, `aimedDirection`, `aimedArrowMeta`, `aimedBlowInfo`), `plainFoeLootKeep`, `wildLootAfter`, `tryLanguagePacification` | `a_kit` |
| `voices` | src/scenes/hostCombat.js `enemyAttackVoice`, `enemyPainVoice`, `enemyHeavyPainVoice`, `playFoeVoice`, `playerAttackGrunt`, `playerClimbStrain`, `playerPainVoice`, `playPlayerVoice` | `b_voices` |
| `sounds` | src/scenes/hostCombat.js `enemySoundOccluded`, `tickEnemySound`, `playEnemyClip` | `c_sounds` |
| `landing` | src/scenes/hostCombat.js `applyDamageToNonPlayer`, the parry table, `windupFeedback`, `windupTag`, `foeMeleeReaches`, `landBlowEffect` | `d_landing` |
| `door` | src/scenes/hostCombat.js `windupDoor`, `feudNoteWord` | `e_door` |
| `stand_ask` | src/scenes/gsLedHost.js `ledKind`, `ledMarks`, `ledTerms`; src/scenes/gsAllies.js; src/net/standGrant.js `ledGrant` | `f_stand` |

## Flag-backs landed

- src/scenes/hostCombat.js, a foe's blow on another foe: `dfo_rulest::landing::apply_damage_to_non_player`, wired in
  `dfo-app` `hosts::gs::own_foes::OwnFoes::step` (the own pool's loop).
- A held foe's reach at the player: `dfo_rulest::landing::foe_melee_reaches`, in the same loop.
- The foe's attack voice: `dfo_rulest::voices::{enemy_attack_voice, play_foe_voice}`, in the same loop.
- The foe's attract voice: `dfo_rulest::sounds::tick_enemy_sound`, in the same loop. Its cues are posted by
  `dfo-app` `hosts::combat::gs::GsHostsHere::own_step`.
- The own pool's dead: `dfo-app` `hosts::combat::gs::GsHostsHere::own_fell`, drained into
  `hosts::dungeon::body_loot::OwnBodies::mint` in `client.rs`.
- The stand ask: `dfo_rulest::stand_ask::{led_kind, led_marks, led_terms, led_grant}`, read by `dfo-app`
  `hosts::gs::own_foes::OwnFoes::led_foe`.
- Ready for the hosts and not yet called: `dfo_rulest::door::windup_door` (the poise door), and
  `dfo_rulest::voices::{player_attack_grunt, player_pain_voice}` with `windup_feedback`. These replace the shortcut
  copies in `dfo-app` `hosts::combat::fight` (`grunt`, `pain`) once the Player view carries the held weapon and the
  infection.

## Each JS file's end

DONE
- src/scenes/hostCombat.js: every law in the table above. PORTED ELSEWHERE: `tellCues`, `zeroDamageHitSound`
  (dfo-rulesm), `enemyMissSound` (dfo-hosts `foes::cues`), `suppressOptionalCombatVoices` (dfo-powers `forms`),
  `SWING_FATIGUE_COST` (dfo-combat `technique::runner`), `playerBlowFrame` (dfo-sysa `blow_effects`), `calmLine`
  (dfo-app `hosts::gs`). NOT REACHED: `spawnEnemyLoot`, `equipEnemy` and `rollRoomBonus`. They need the loot chain
  (src/combat/enemyEquipment.js, loot.js `generateItems`, lootRarity.js `rollCorpseLoot`), which no crate ports yet.
  An own foe falls with no pieces until then. `setWindupAtMeListener` is WIRING: the host subscribes to it.
- src/scenes/gsLedHost.js: `ledKind`, `ledMarks`, `ledTerms` (`stand_ask`). The rest of the host is PORTED
  ELSEWHERE: dfo-net `gs_hosts::led`.
- src/scenes/gsAllies.js: `isAlly`, `allyKind`, `allyMarks` (`stand_ask`).
- src/net/standGrant.js: `ledGrant` (`stand_ask`). PORTED ELSEWHERE: `readStandGrant`, `standMark`,
  `standGrantRefusal` (dfo-wire `gs::grant`).

NOT REACHED
- src/scenes/gsFoeCasts.js `ownCompanion` and src/scenes/gsToldHost.js's `ally` frame: the own pool stands no
  companion, so no blow goes up as `ally` from it yet.
- dfo-net `gs_hosts::foes::FoesHost::route_hit` and `route_act`: the online driver sends hits straight to the relay
  (`online::driver`); routing them through the game server is the session's change, not the foe loop's.

## CLIENT-DECIDES

- `landing::apply_damage_to_non_player` (src/scenes/hostCombat.js `applyDamageToNonPlayer`): an own foe's blow on
  another own foe is rolled on the page. Server: roll it as heldBlows.js rolls an ally's.
- `dfo-app` `hosts::gs::own_foes::OwnFoes::step`: the own pool's pursuit, its brain and its deaths. A foe the server
  holds has its blows at the player asked of the server; the rest is the page's.
- `door::windup_door`: the poise meter's hold, break or stagger is the page's word on its own foe.
