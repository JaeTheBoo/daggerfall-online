# dfo-ruless

The offline character and its creation: the player before and after chargen, the damage door, the headless `?class=`
character, the chargen wizard's step machine and its window, and the boot's door that picks which of them makes the
character. `conformance/dfo-ruless.fixture.mjs` runs each `conformance/dfo-ruless/<part>.mjs` against the real JS and
writes `fixtures/dfo-ruless/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-ruless` holds every case
to it. The headless part reads ARENA2 (CLASS*.CFG, FACTION.TXT): its fixtures end in `.arena2.json`, are git-ignored,
and its test skips when they are missing.

| Module | Ports | Conformance part |
|---|---|---|
| `player_entity` | src/characters/playerEntity.js `playerEntity`, `surfacePlayer`, the damage door (`hurtPlayer` and its registries, `damageShieldPool`, `playerDamageMods`, the staff switches, the trace, `forcePlayerDeath`, `presentHeardDeath`, `presentPlayerDeath`) | `a_boot`, `f_door` |
| `headless` | src/systems/chargenSession.js `applyHeadlessChargen` over src/systems/chargen.js `createCharacter` | `b_headless` |
| `flow` | src/ui/chargen.js `ChargenFlow`: every step, input, hit, request, the custom class builder and `customImport`, `result()`, and the state `ChargenView` draws | `c_flow`, `d_career` |
| `career_data` | src/systems/specialAdvantages.js `parseCareerData` | `d_career` |
| `window` | src/systems/chargenSession.js `createChargenWindow`, `withLevelingChoice`, `classicChargenWindow` | `e_window` |
| `boot_way` | src/scenes/testPresetHost.js `createTestPreset`, src/systems/realmSaves.js `setRealmNotice`/`takeRealmNotice`, src/scenes/shared.js `exitToTitleMenu`'s last word | `a_boot` |

## The host's half

- `flow::FlowHost`: the race, class and text descriptions, the reputation and bonus boxes, the backstory, the seed,
  `randomName`, the grammar, the animation clock and `now`. The host also sets `pcaao_fixed_strength` from the
  PCAAO setting (true by default, as the JS).
- dfo-rulesd `ChargenHost` (through `headless::apply_headless_chargen`): the starting kit (src/systems/startingGear.js
  `assignStartingEquipment`), the item generator and SPELLS.STD; the CLASS*.CFG career and FACTION.TXT are read by the host.
- `window::ChargenWindow`: the three question screens are drawn by the host; it hands each answer to `answer`.
- `player_entity::DamageDoor`: the hosts register their modifiers, saves, evasions, soaks, holds, the veto, the
  avoid-death hook and the foe's-blow probe; `hurt_player` answers the events the JS sends its listeners, in order.

## Each JS file's end

DONE
- src/characters/playerEntity.js: all of it (`player_entity`). The death presenter and listeners are the host's to
  run on `DoorEvent::Death`; PvP's levitation bar is passed in (src/systems/wild/pvpRules.js).
- src/ui/chargen.js: `ChargenFlow` (`flow`). Its drawing is PORTED ELSEWHERE: dfo-ui-social `ChargenScreen`.
- src/systems/specialAdvantages.js: `parseCareerData` (`career_data`). The rest of the file is not this item's.
- src/scenes/testPresetHost.js: `createTestPreset` (`boot_way`). Each arm's work is the host's (see below).

PORTED ELSEWHERE
- src/systems/chargenSession.js `finishChargen`, `applyCreationExtras`, `handHeroGenderToGrammar`: dfo-rulesd
  `systems::chargen_apply`.
- src/systems/legacy/store.js `newestSaveOf`: dfo-tail `legacy::store` (`boot_way::born_address` uses it).
- The heir's result (src/scenes/legacyHost.js `bornResult`): dfo-rulesp `legacy`.
- src/systems/iliac/iliacItems.js `giveBinderAtChargen`, createRegionConditions, bootstrapRegionPower: dfo-realm.

DRAWING
- src/systems/chargenSession.js `enhancedChargenOverlay`, `chargenViewDeps`, `chargenWizard`; src/ui/levelingChoice.js,
  src/ui/legacy/legacyModelChoice.js, src/ui/startChoice.js.

WIRING
- src/systems/chargenSession.js `loadSpellIndex`, `loadBiogs`, `loadBiog`, `loadClassQuestionData`, `loadCareers`,
  `loadFactions`, `createChargenFlow`: the host reads the files and hands the data to `ChargenFlow::new` and its
  fields. `codeToKey`: the Rust screen maps its own keys (dfo-ui-social `ChargenScreen::key_down`).
- src/systems/realmSaves.js: only `setRealmNotice`/`takeRealmNotice` are this item's (DONE in `boot_way`); the realm
  calls are dfo-tail's and the net rounds'.
- src/scenes/shared.js: only `exitToTitleMenu`'s once-only last word is this item's (`boot_way::TitleDoor`); the
  navigation is the host's.

NOT REACHED
- src/systems/startingGear.js `assignStartingEquipment`: no crate ports it yet; the host hands it in through dfo-rulesd
  `ChargenHost` and its creation extras.

## CLIENT-DECIDES

- `headless::create_character` (src/systems/chargen.js:249 `createCharacter`): the device rolls the whole character
  (stats, the bonus pool, the skills). Server: roll it, or check it against the class's ranges.
- `player_entity::DamageDoor::hurt_player` (src/characters/playerEntity.js:428 `hurtPlayer`): the device moves its own
  health for the blows it is handed, and its saves, shields and mercy decide whether it dies.
- `flow::ChargenFlow::result` (src/ui/chargen.js): the wizard's stats, skills and custom class are the device's.
