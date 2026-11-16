# Rules Table

The classic rules files a boot reads are a code table (`src/systems/rules/rulesTable.js`): SPELLS.STD's spells,
MAGIC.DEF's magic items and CLASSES.DAT's class-question weights. No file is read for them, so the spellbook, the
magic items, the artifacts and the class questions stand with no Daggerfall folder.

## What it holds

Rules: names and the numbers the game's logic runs on - each spell's effects, durations, chances and magnitudes, each
magic item's type, group and enchantments, and the class questions' weights and results. `tools/rulesTable.mjs` reads
each file through the game's own reader (`src/formats/spellsStd.js`, `src/formats/magicDef.js`), as DFU's own tables
carry such numbers. `test/systems/rules/rules.test.js` holds the table to a fresh read.

## Who reads it

- `src/systems/rules/rules.js` answers a fresh copy of each part: `classicSpellRecords`, `classicMagicItems` and
  `classicClassWeights`.
- `standardSpellsByIndex()` (`src/systems/spell/standardSpells.js`) folds the spells with every mod's records, first
  record winning a duplicate index as DFU does. With bytes handed in it folds those instead.
- The hosts' one registry door (`loadMagicRegistries` in `src/scenes/shared.js`), character creation's spellbook and
  class questions (`src/systems/chargenSession.js`) and the artifacts' catalogue (`replacementCatalog.js`) read it.
- FLATS.CFG's captions and PAINT.DAT's descriptions are text, and wait for the text phase (`OWN_DATA.md`).

## Code and tests

- `src/systems/rules/` - the table and its answers; `tools/rulesTable.mjs` - its read
- `test/systems/rules/rules.test.js`; `tools/mutants/rules.json` - the mutants
