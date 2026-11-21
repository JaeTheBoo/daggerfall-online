# dfo-rulesp

The window rows' flag-backs, second batch: the rule halves the window rows' trace found unported.
`conformance/dfo-rulesp.fixture.mjs` runs each `conformance/dfo-rulesp/<part>.mjs` against the real JS and writes
`fixtures/dfo-rulesp/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulesp` holds every case to it.

| Module | Ports | Conformance part |
|---|---|---|
| `craft_door` | src/systems/item/craftDoor.js `craftDoorServed`, `craftDoorPresses` | `a_small` |
| `start_quests` | src/scenes/quest/questBridge.js `gameStartQuests`, `GAME_START_QUESTS` | `a_small` |
| `kept_word` | src/scenes/wagon/wagonWardenHost.js `createWagonWarden`'s `keptWord` | `a_small` |

## Each JS file's end

DONE
- src/systems/item/craftDoor.js: `craftDoorServed`, `craftDoorPresses` (`craft_door`). `setCraftDoor` is WIRING (the
  realm home's host sets the door); `craftSettled` is WIRING (a promise's answer handed on).
- src/scenes/quest/questBridge.js: `gameStartQuests`, `GAME_START_QUESTS` (`start_quests`). The rest of the file is
  not this item's.
- src/scenes/wagon/wagonWardenHost.js: `keptWord` (`kept_word`). `wardenTownIn` is PORTED ELSEWHERE (dfo-rulesj
  `warden_town`); the stamp and the offline clock are PORTED ELSEWHERE (dfo-trades `wagon::warden`). The show it
  starts (`shows.start`, the guard's walk `approach`, the `alive` check) is DRAWING.

## CLIENT-DECIDES

None in this batch so far.
