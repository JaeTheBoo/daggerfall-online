# dfo-rulesp

The window rows' flag-backs, second batch: the rule halves the window rows' trace found unported.
`conformance/dfo-rulesp.fixture.mjs` runs each `conformance/dfo-rulesp/<part>.mjs` against the real JS and writes
`fixtures/dfo-rulesp/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulesp` holds every case to it.

| Module | Ports | Conformance part |
|---|---|---|
| `craft_door` | src/systems/item/craftDoor.js `craftDoorServed`, `craftDoorPresses` | `a_small` |
| `start_quests` | src/scenes/quest/questBridge.js `gameStartQuests`, `GAME_START_QUESTS` | `a_small` |
| `kept_word` | src/scenes/wagon/wagonWardenHost.js `createWagonWarden`'s `keptWord` | `a_small` |
| `mentor` | src/systems/mentorMode.js `groupReferenceLevel`, `mentorEngages`, `mentorTargetLevel`, `mentorWorldLevel`, `mentorProfile`, `refreshMentor`, `pupilMentorLevel`, `refreshPupil`, `createMentorPresence` | `b_mentor` |
| `foe_traits` | src/scenes/foeTraitsHost.js `traitWire`, `traitWireKey`, `readTraitWire` (over src/systems/eliteFoes.js `promoteEliteFoe` and src/systems/bossTraits.js `giveBossTraits`), `traitsAuthority`, `hostLordTraits`, `strikeTraits`, `traitsFrame` | `c_traits` |
| `legacy` | src/scenes/legacyHost.js `createLegacyHost`: `onDeath`, `writeDeath`, `decideDeath`, `raisable`, `raise`, `raised`, `askRaise`, `raiseAnswered`, `takeBack`, `giveTollBack`, `pageGone`, `entomb`, `deathOutcome`, `willRise`, `succeed`, `play`, `takeBorn`, `placeHere`, `onBorn`, `payEstateOf`, `tick` (with `takeDeeds`, `remainsStep`, `layToRest`, `weddingStep`, `weddingNow`, `childrenStep`), `mantleRefusal`, `passMantle`, `topicRows`, `answerTopic`, `answerDeed`; src/characters/nameHelper.js's banks for a birth (`DfNameBanks`) | `e_legacy` (`e_legacy.json`, `f_kin.json`), `g_rest` |
| `town_book` | src/net/townEconBook.js `createTownEconBook`: `refresh`, `shareOf`, `regionalOf`, `stopped`, `heard`, `keepWatch`, `watchHeldCount`, `seaDeal`, `claim`, `witness` | `d_townbook` |

## Each JS file's end

DONE
- src/systems/item/craftDoor.js: `craftDoorServed`, `craftDoorPresses` (`craft_door`). `setCraftDoor` is WIRING (the
  realm home's host sets the door); `craftSettled` is WIRING (a promise's answer handed on).
- src/scenes/quest/questBridge.js: `gameStartQuests`, `GAME_START_QUESTS` (`start_quests`). The rest of the file is
  not this item's.
- src/scenes/wagon/wagonWardenHost.js: `keptWord` (`kept_word`). `wardenTownIn` is PORTED ELSEWHERE (dfo-rulesj
  `warden_town`); the stamp and the offline clock are PORTED ELSEWHERE (dfo-trades `wagon::warden`). The show it
  starts (`shows.start`, the guard's walk `approach`, the `alive` check) is DRAWING.
- src/systems/mentorMode.js: the profile, who mentors and the presence (`mentor`). The readers of a laid profile
  (`effectiveLevel`, `castingLevel`, `lootGateLevel`, `mentorPowerScale`, `mentoredSkill`, `mentoredStat`,
  `mentorGearScale`, `mentorArmorValue`, `mentorDamageTakenMult`, `mentorScaled`, `expectedSkillAt`) are PORTED
  ELSEWHERE (dfo-sheet `mentor`).
- src/scenes/foeTraitsHost.js: every export (`foe_traits`). `strikeTraits`'s floating number told again
  (`retellHit`) is DRAWING: `Struck::resisted` says when.
- src/systems/bossTraits.js `giveBossTraits` and src/systems/eliteFoes.js `promoteEliteFoe`: PORTED ELSEWHERE (dfo-rulesf
  `systems::boss_traits::give_boss_traits`, dfo-events `elite::foes::promote_elite_foe`); the flag-back was their call
  off the room's record, which is `foe_traits::read_trait_wire` here.
- src/net/townEconBook.js: `createTownEconBook` (`town_book`): its door's asks are queued and their answers handed
  back by the host (the account client's calls are I/O). Its constants are PORTED ELSEWHERE (dfo-netrest
  `laws::books`), and so are `parseTownCommand`, `TOWN_USAGE` and `townAuditLines` (dfo-netrest `laws::commands`).
- src/net/marketArrivals.js: PORTED ELSEWHERE. `createMarketArrivals`' sweep and settle are dfo-economy
  `market_book::Arrivals` (`start`, `soon`, `tick`, `begin`, `swept`) and `mine_on_road`, proved by
  conformance/economy/market_book.mjs's arrivals steps; `marketArrivedText` and `marketBackText` are there too. The
  flag-back was the vendor host's wiring of it (dfo-app `hosts::windows::vendor`), which is not a rule.

- src/scenes/legacyHost.js: the death, the Resurrect, the tombstone, the Succession, the birth, the slow tick and the
  talk (`legacy`). The realm's answers are asked through `LegacyDeps` and handed back (`tomb_answered`,
  `raise_answered`, in the order asked), as the JS's promises settle them. The record's own law is PORTED ELSEWHERE
  (dfo-tail `legacy`). WIRING: `registerModSaveData`'s save and load (`getSaveData`, `adopt`, `newGame`), `found`,
  `rebind`, `realmMember`, the realm line's write (`deps.stored`), `gainTold` (the home's claim of an estate paid),
  `repairItemLists` on a bequest paid and on a remains list (the load's item repairs), `readyList`'s list mark
  (`REMAINS_LIST`), `bornResult` (the chargen's roll, dfo-sheet's), the switch (`switchRefusal`, `switchTo`), the
  quest log and map marks (`questLogEntries`, `mapMarks`, `remainsToStand`, `remainsWhere`), the residents in the
  world (`residentsOf`, `spousesOf`, `kinOfResident`, `kinSlain`, `kinKilled`, `residentDied`, unions heard) and the
  seat and home moves (`moveFamilySeat`, `markHome`): not this item's flag-backs.
- wildBands.js (the inbox's "Next"): NOT REACHED. No such file is in the source (src/, server/, any branch's history).
  `wildBands` is a name in src/scenes/world.js (`const wildBands = createWildAlert()`), over
  src/systems/wild/wildAlert.js, which is PORTED ELSEWHERE (dfo-arena `wild::alert`).

## CLIENT-DECIDES

- src/scenes/legacyHost.js:551 (`onDeath`): the death's facts - its minute, place, purse and killer - are read and
  written by the client, and its dice are the client's: the remains' heirloom (:764), the Succession's newborn and
  their siblings (:961, :964), a child on the one played's clock (:1329) and the courtship's roll (:1286).
