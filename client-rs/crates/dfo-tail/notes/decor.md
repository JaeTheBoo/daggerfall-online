# decor

`crates/dfo-tail/src/decor.rs` and `src/decor/*.rs`. Held to the JS by `conformance/tail/decor.mjs` and
`tests/decor.rs` (10 tests). The fixture is about 1.06 MB, at the brief's limit.

## Ported

- `src/net/decorLaw.js`, all of it: `decor/law.rs`. This covers the caps and ids, a piece's item and its projections
  (what, light, name, place, piece, yard place and yard piece), mounts and trophies, the drawn scale, price, refund,
  sale back, rescale, gold move and delta, minted ids, base keys, the hidden list and the station tables.
- `systems/decor/decorDraft.js`: `decor/draft.rs` (delta, parts, gold, texts, txn).
- `systems/decor/decorActs.js`: `decor/acts.rs`. This covers `decorPayOf`, DECOR_RULES' pay and back rules as
  outcomes, and the intents' arguments.
- `systems/decor/decorLook.js`: `decor/look.rs`.
- `systems/decor/decorDoorways.js`: `decor/doorways.rs`. These are the pure parts: free, aimed, fit, quad and the
  door predicates.
- `systems/decor/decorPlacer.js`: `decor/placer.rs`. These are the pure parts: nudge, wall offset, wrap, entry
  sizing, hangs and the hung foot.
- `systems/decor/decorInteriorDoors.js`: `decor/doors.rs` (keys, index, removable).
- `systems/decor/decorHotbar.js` and `decorFavourites.js`: `decor/store.rs`. The caller does the storage.
- `systems/decor/decorCatalogue.js`: `decor/catalogue.rs`. This covers the kinds, the model and flat kinds, the
  keys, sizes, room entries and the filter.
- `systems/decor/decorUse.js`: `decor/usage.rs`.
- `systems/decor/decorGrants.js`: `decor/grants.rs`. The struct holds the module state. The caller does the network.
- `systems/decor/decorFurnish.js`, plus the descriptor and lines of `decorItems.js` and `homeStranded.js`:
  `decor/furnish.rs`.
- `scenes/decor/decorRoom.js` (keys) and the texts and `decorEditPrice` of `decorTool.js`: `decor/room.rs` and
  `decor/acts.rs`.
- The JS value helpers (truthiness, Number(), String(), strict equality, spread, en-US numbers): `decor/val.rs`.
  The yards module reuses them.

## CLIENT-DECIDES

- `src/systems/decor/decorActs.js:38` DECOR_RULES: where the realm judge holds the room, the page runs its own half
  of the gold (pay from the purse, give back into the account).
- `src/scenes/decor/decorRoomPay.js:25` roomPay: when no home acts for the room (`actThroughHome` is false), the page
  pays for itself.
- `src/systems/decor/decorDraft.js:65` decorDraftGold: the draft's pay and give-back the page shows and asks for.
- `src/scenes/decor/decorTool.js:207` decorEditPrice: the rescale price the page asks.
- `src/systems/decor/decorPlacer.js:138` decorHungFoot, and the placer's steps: the page decides where a piece
  stands.
- `src/systems/decor/decorGrants.js:91` openOwnChest: the page gates a chest until the grants arrive.

## DEAD?

None. Every file in `systems/decor/` and `scenes/decor/` has importers.

## Skipped

- `decorCatalogue.js` collectDecor, decorCatalogue and decorFlatLight: they need the blocks and the world tables.
- `decorScan.js`, `decorRooms.js`, `decorPack.js` and `homeDecorCap.js`, the rest of `homeStranded.js`, and the
  factories (createDecorDoorways, createDecorPlacer, createInteriorDoors): host and I/O code.
- `decorItems.js` decorItemFlat, decorStandOf, decorMountOf, the dyes, decorItemName, decorOwnEntry and
  decorFurnishingEntry: they need item templates and images.
- `decorMods.js`: the mod rooms' data tables and the naming of mod flats. This is data, not rules.
  `is_decor_mod_entry` is ported.
- `scenes/decor/decorBase.js` (the base room's draw buckets), `trophyArt.js` (pixel art) and `decorRoomPay.js`
  (wrappers over the acts, whose argument shapes are ported).

## RULES-FOUND rows

- `src/scenes/decor/`: decorTool's texts, decorEditPrice and the door aim line are ported. decorRoom's keys are
  ported. decorBase, trophyArt and decorRoomPay are drawing code and act wrappers, so they are not ported.
