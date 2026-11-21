# dfo-rulesz

The pkg-screens rules: the retro screen's pillarboxed rectangle, a guild chapter's Chronicle line and the Hall of
Records' Roll of Arms. `conformance/rulesz.fixture.mjs` runs each `conformance/rulesz/<part>.mjs` against the real JS
and writes `fixtures/rulesz/<part>.json` as `[name, args, answer]` cases; `cargo test -p dfo-rulesz` holds every case
to it.

| Module | Ports | Conformance part |
|---|---|---|
| `retro_screen` | src/systems/retroMode.js: retroScreenRect, retroAspectViewportRect, retroPillarWidth, retroTargetSize, retroWorldAspect | `a_retro` |
| `chapter_chronicle` | src/net/npcChapterLaw.js: chapterChronicleLine, chapterSeasonLine, chapterPatronLine | `b_chapter` |
| `hall_roll` | src/ui/hallOfRecords.js: hallOfRecordsRoll | `c_hall` |

## DONE

- src/systems/retroMode.js: `retro_screen`. The caller reads the settings (`getInt`'s clamped ints) and hands them in.
  The settings getters, the post-processing toggle and `retroFrameConfig` are WIRING (the settings store and the
  renderer's frame config); the retro pass that draws is DRAWING (render thread).
- src/net/npcChapterLaw.js: `chapter_chronicle` (chapterChronicleLine with the Season and patron lines it calls). The
  factions' tables are dfo-events `board::chapter`'s; seatSeasonName and chronicleWhen are dfo-seats'. The rest of the
  file is PORTED ELSEWHERE in part (dfo-events `board::chapter`: isRollFaction, hallHidden, hallPosterName,
  chapterSeasonOf, the doctrine words) or SERVER-ONLY (the Roll's merit, seats and writs the service reckons); this item
  covers the Hall of Records' line only.
- src/ui/hallOfRecords.js: `hall_roll` (hallOfRecordsRoll: the guilds each row's line names, their order, the rename,
  the lookup). The Roll's layout and the book's rows (hallOfRecordsTokens, hallOfRecordsChaptersTitle) are PORTED
  ELSEWHERE in dfo-ui-cards `hall_of_records`, which this crate feeds; hallOfRecordsBook and hallOfRecordsWindow are
  WIRING (the book reader's door).

## Not done here

- src/ui/imperialSheet.js: pkg-screens ports it.

## CLIENT-DECIDES

None: these rules only say what the client shows.

## Shortcuts

- `chapterSeasonLine`'s decline prints `fell` as JS's template does, but the fixture holds numbers and null only (the
  service writes a number).
- The Roll's first letter is upper-cased per char (`char::to_uppercase`), JS per UTF-16 unit; they differ only for a
  name that starts with a character outside the BMP.
