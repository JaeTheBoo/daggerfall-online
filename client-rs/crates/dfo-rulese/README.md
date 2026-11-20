# dfo-rulese

The rules still waiting after the scenes rounds 1-6 and fix2. `conformance/rulese.fixture.mjs` runs each
`conformance/rulese/<part>.mjs` against the real JS and writes `fixtures/rulese/<part>.json` as `[name, args, answer]`
cases; `cargo test -p dfo-rulese` holds every case to it.

## The enchant chain (`systems`)

## Scene rules (`scenes`)

The rule parts the scenes worker (dfo-scenerules) left blocked or unreached. Each module names its JS file.

| Module | Ports | Conformance part |
|---|---|---|
| `room_loot` | systems/roomLoot.js: signatureOf, isRoomBaseKind, roomContainerName, roomBaseLevel, roomBaseGender, roomRoller, sameRoomTerms, roomTermsBeat, baseSignature, bonusShare, rollBonusSupplies | `scenes_room_loot` |
| `temperature` | systems/survival/temperature.js temperatureBreakdown, hourBand and the names (the rows of temperatureCard.js packTemperature) | `scenes_temperature` |
| `work` | ui/workTab.js commissionPieceText | `scenes_work` |
| `gate_arsenal` | scenes/gate/gateArsenal.js createGateArsenal: judge, order, at, reset | `scenes_gate_arsenal` |
| `ore_tip` | ui/oreMapTip.js oreMapTip's facts; net/nodeLaw.js VEIN_TABLES, veinTable, DUNGEON_VEINS, deepClimateOres, regionSignature's ores | `scenes_ore_tip` |
| `pack_sort` | ui/packSort.js sortedItems, sortInPlace, SORT_STORE_KINDS | `scenes_pack_sort` |
| `pass_text` | ui/passText.js: the season, folio, stage and challenge words, PASS_EVENT_TEXT, passGrantKind, passGrantName, passPanelNumeral | `scenes_pass_text` |
| `stats_resist` | ui/statsCard.js RESIST_ROWS, resistanceRows; systems/spellcast.js savingChance, careerTolerance, spellHasFlags, elementalResistanceChance | `scenes_stats_resist` |
| `ground_in` | scenes/gate/gateLanes.js createTheatreGateScans groundIn, its dig and its idle warm | `scenes_ground_in` |

What the host hands in: a piece's sort facts (packPages.js pageOf, lootRarity.js rarityOf, itemValueOf, quickslotKey),
an ore's word (profItems.js materialLabel), a recipe's name (recipeLaw.js RECIPES), the grants' vocabularies, the
saving throw's live willpower and worn resistances, and the square's registry and scanner. The pack's Sort collates
names by a Latin approximation of `Intl.Collator` (a `shortcut:` in `pack_sort`).

Already ported elsewhere (read and checked, nothing left here):

- revenantStarsWindow.js: every export (rvnStarName, rvnStarKindWords, rvnStarStatWords, rvnStarLines,
  rvnSkySummary, rvnStarRefusal, rvnArtNote, RVN_SKY_EDGE) in dfo-scenerules::ui::top::revenant_stars_window, with
  conformance (ui_top_iz2). The sky's canvas is drawing.
- packPicker.js: siftEntries in dfo-scenerules::ui::top::pack_picker (ui_top_iz2); packTierWord in
  dfo-ui-intro::pack_picker; freshPackSift is the picker's state.
- sailClothPanel.js: sailClothRows, sailPatternName, SAILCLOTH_SHUT and clothSvg's cells in dfo-ui-panes::refit
  (cloth_rows, cloth_press, cloth_cells); sailClothOf and sailSecond in dfo-scene::naval::sail_cloth.
- statsCard.js: flipEdgeMs in dfo-scenerules::ui::top::stats_card; the page's rows are dfo-ui-desk::stats.
- skinCard.js: the press law (the Look toggle wears the last body, else the character's own) in
  dfo-ui-panes::cards::skin (SkinCard::press); skinSets and wornSkin read the mod's settings and sprite tables.
- nameCone.js: nameOffDeg, nameConeTarget, nameConeStep in dfo-scenerules::ui::top::name_cone (ui_top_iz2).
- tutorialPopup.js: keyWord in dfo-scenerules::ui::top::tutorial_popup; boundKeyName and the pages' queue
  (tutorialFirstUse, the line, the watch) in dfo-ui-intro::tutorial.
- useMagicItemWindow.js: usableMagicItems and its text in dfo-scenerules::ui::top::use_magic_item_window
  (ui_top_iz2).
- temperatureCard.js: discomfort, breakdownLines and the card's lines in dfo-ui-cards::temperature; the readout,
  boonEffect and restedLeft in dfo-rulesc::systems::survival::status. Only the breakdown was missing (above).

Not ported:

- egRuinColumns / egHall.js egCircleLights: the circle's light list (where each lamp stands and its colour, held
  to the renderer's budget) is drawing data, not a rule; it is the drawing thread's. egRuinColumns itself is in
  dfo-scene::elite::ruin::plan.
- gambitTableHud.js gambitHudModel and gambitTableWords.js: not done. The model is about 475 lines over the words
  file's 87 exports; it needs its own pass. Its helpers (unitCardId, tierStep, gridOrder, rangeCells, stakePicks,
  infoBox, the board keys) are in dfo-scenerules::ui::top::gambit_table_hud.
- roomLoot.js's claim state (mergeRoomWord, judgeRoomClaim, composeRoomView, listMovesSince, the legacy diff),
  the hands (liftPiece, givePiece) and the spent record: the room host's, outside the rolls this module ports.

## Uncited rule files (`files`)

## CLIENT-DECIDES (ported; the server should own them)

- src/systems/roomLoot.js:775 `rollBonusSupplies` (called from scenes/hostCombat.js:200 and :206): each player's
  client rolls the supplies its own bonus adds to a room's container. The server would roll the bonus per character
  and send the pieces.
- src/systems/roomLoot.js:112 `roomBaseGender` and :104 `roomBaseLevel` (scenes/roomLootHost.js:778): every client
  computes a container's base on the room's dice, and the minter fixes its level. The server would mint the terms
  and roll the base.
- src/scenes/gate/gateArsenal.js:97 `judge`: the struck player's machine decides whether the Warden's marked blows
  (the Chains, the Brand, the Torment, the Gaze) land on it and how much they deal. The server would judge each
  blow against the positions it holds.
