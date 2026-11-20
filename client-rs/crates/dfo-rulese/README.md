# dfo-rulese

The rules still waiting after the scenes rounds 1-6 and fix2. `conformance/rulese.fixture.mjs` runs each
`conformance/rulese/<part>.mjs` against the real JS and writes `fixtures/rulese/<part>.json` as `[name, args, answer]`
cases; `cargo test -p dfo-rulese` holds every case to it.

## The enchant chain (`systems`)

`systems::enchanting` ports enchanting.js applyEnchantments (DFU SetEnchantments), enchantments.js
doEnchantedPayloads and classicEnchantmentType, and equip.js unequipItem. It caps the rows at eleven with the rows a
kept piece holds (a crafted jewel's, a Rare's, a Gilded's), fires the four created payloads (FeatherWeight,
ExtraWeight, SoulBound taking the gem from the pack, HealthLeech's clock), clears the owner's slots that hold the
piece (named by the host, as the JS finds them by identity, not by the mark), and stores the rows by classic type number. The armour given back and the Unequipped payloads stay the host's:
the slots cleared are answered for it. Part `sys_enchanting`. dfo-rulesd's `item_acts::enchant_rule` (itemActs.js
enchantRule) lays its rows with it.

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
- gambitTableHud.js gambitHudModel and gambitTableWords.js: now in dfo-scenerules (`ui::top::gambit_hud_model`,
  `ui::top::gambit_table_words`, part `ui_gambit_model`). Their helpers (unitCardId, tierStep, gridOrder, rangeCells,
  stakePicks, infoBox, the board keys) are in dfo-scenerules::ui::top::gambit_table_hud.
- roomLoot.js's claim state (mergeRoomWord, judgeRoomClaim, composeRoomView, listMovesSince, the legacy diff),
  the hands (liftPiece, givePiece) and the spent record: the room host's, outside the rolls this module ports.

## Uncited rule files (`files`)

Tests are `tests/files_*.rs`; parts are `conformance/rulese/files_*.mjs`. Every file below is reached from the page
(src/main.js through scenes/world.js, scenes/hostMagic.js, scenes/realmHomeHost.js, the trade and spellbook windows);
spoilBook is imported by server/ and game-server/ too. None is DEAD.

Ported (Rust module -> JS file):

- `files::spoil_book` -> `net/realm/spoilBook.js`: spoilIdOf, spoilFrameOk, spoilTermsOf, spoilLevelOf,
  spoilSlotsOf, spoilOpen, spoilDone, spoilsTidied, spoilKillsHeard, spoilTributeAsked, spoilKillsSpent, spoilTaken,
  spoilGoldKey, SPOIL_TOLD, spoilShown, spoilGoldAsked, spoilPieceAsked. dfo-rulesc held only its re-exports
  (spoilBookShape.js and spoilKills.js, `net::realm::spoil_book`); this builds on them.
- `files::craft_ask` -> `systems/item/craftAsk.js`: the press's gate (its own refusal, then the realm uid), the act
  each press sends (reforge, hone, imbue, gemSet, gemUnset, gemExtract, curseLift, imprint, potionMix, cook,
  enchant) and the salvage asked in parts of SERVICE_PIECES_MOST. The refusals and prices are dfo-rulesd's
  `systems::reforge`; laying the answer is dfo-rulesc's `craft_book`.
- `files::wild_insure_book` -> `net/wild/wildInsureBook.js`: the policies read and laid in, the card's line and
  offer, the Insure refusal, the act's body and answer, the fall's spend. The item law's answers come in.
- `files::royal_session` -> `net/royalSession.js`: the words, the pass's backing-off wait, leaving when away, and an
  entered contender's challenge or accept, foes, blow frame and ring. The room's words fold through dfo-netrest.
- `files::sailing_cabin_link` -> `net/sailingCabinLink.js`: the cabin lane's tick (its room, pose, join, and the
  boat's full record said only while others stand in the cell).
- `files::kill_effects` -> `systems/killEffects.js` ghostOf.
- `files::held_out` -> `systems/item/heldOut.js`: the windows' registry and heldOutOf, over the caller's handles.
- `files::book_acts` -> `systems/spell/bookActs.js`: PAID, bookWaitText and the wait count.
- `files::card_pack_ask` -> `systems/card/cardPackAsk.js`: the buy's `{ q }` and cardsOf.

Skipped, glue:

- videoQueue.js: an async promise chain that plays the quest videos one after another; it holds no rule.
- royalSession.js's pass ask and mint slot, room joins, HUD and receipts; sailingCabinLink.js's sessions and halo
  (wire.js cellHaloFor has no Rust port); killEffects.js's listener and door; bookActs.js and craftAsk.js's act queue
  (realmActs.js doAct); wildInsureBook.js's door, realm reserve and listeners; cardPackAsk.js's opener registration.

## CLIENT-DECIDES (ported; the server should own them)

- `src/systems/item/craftAsk.js:117` craftPresses: with no home (offline) the Reforge's presses stay the page's own
  functions, which roll and pay on the page. The server would need a craft door served offline too.
- `src/systems/card/cardPackAsk.js:24` buyPackAsked: where the realm does not hold the purse, the page buys the pack
  and takes the gold itself (cardSources.js buyCardPack). The home would need every purse, claims `log` included.
- `src/systems/spell/bookActs.js:45` bookAct: offline doAct runs the spell buy and make on the page, gold included.
  The server would need the offline book's acts.
- src/systems/roomLoot.js:775 `rollBonusSupplies` (called from scenes/hostCombat.js:200 and :206): each player's
  client rolls the supplies its own bonus adds to a room's container. The server would roll the bonus per character
  and send the pieces.
- src/systems/roomLoot.js:112 `roomBaseGender` and :104 `roomBaseLevel` (scenes/roomLootHost.js:778): every client
  computes a container's base on the room's dice, and the minter fixes its level. The server would mint the terms
  and roll the base.
- src/scenes/gate/gateArsenal.js:97 `judge`: the struck player's machine decides whether the Warden's marked blows
  (the Chains, the Brand, the Torment, the Gaze) land on it and how much they deal. The server would judge each
  blow against the positions it holds.
- src/systems/save/save.js:403 with src/systems/item/heldOut.js:52 `heldOutOf` (`files::held_out`): the page composes
  the pack it saves, the goods a trade counter holds out of the pack included. A held-out piece is the page's word
  for what it carries. The server would keep the staged goods itself.
- src/ui/item/itemMakerWindow.js:552 `applyEnchantments` (`systems::enchanting`): offline the Item Maker lays the rows,
  takes the bound soul's gem and unequips the piece on the page. The judge runs it online through itemActs.js:123
  enchantRule (dfo-rulesd `item_acts::enchant_rule`).
