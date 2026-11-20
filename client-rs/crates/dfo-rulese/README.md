# dfo-rulese

The rules still waiting after the scenes rounds 1-6 and fix2. `conformance/rulese.fixture.mjs` runs each
`conformance/rulese/<part>.mjs` against the real JS and writes `fixtures/rulese/<part>.json` as `[name, args, answer]`
cases; `cargo test -p dfo-rulese` holds every case to it.

## The enchant chain (`systems`)

## Scene rules (`scenes`)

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
