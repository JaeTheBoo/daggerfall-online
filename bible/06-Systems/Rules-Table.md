# Rules Table

Three classic rules files are a code table (`src/systems/rules/rulesTable.js`): SPELLS.STD's spells, MAGIC.DEF's
magic items and CLASSES.DAT's class-question weights. No rules file is read: the spells', the magic items' and the
class questions' numbers come from code, and the browser stores none of the three files.

Their words and pictures still come from the player's folder. The class questions' text is TEXT.RSC record 9000
(`src/systems/chargenSession.js`). The spell icons are `ICON00I0.IMG`, and the classic skin's spellbook draws its
scroll art (`SPBK00I0.IMG`, `SPBK01I0.IMG`).

## What it holds

Rules: names and the numbers the game's logic runs on - each spell's effects, durations, chances and magnitudes, each
magic item's type, group and enchantments, and the class questions' weights and results. The table holds Daggerfall's
own values, byte for byte: DFU reads these files at runtime, and this game keeps them in code instead, by the owner's
rule (`01-Overview/Port-Doctrine.md`, "Rules in code"). `tools/rulesTable.mjs` reads each file from the freeware
through the game's own reader (`src/formats/spellsStd.js`, `src/formats/magicDef.js`).
`test/systems/rules/rules.test.js` holds the table to a fresh read.

## Who reads it

- `src/systems/rules/rules.js` answers a fresh copy of each part: `classicSpellRecords`, `classicMagicItems` and
  `classicClassWeights`.
- `standardSpellsByIndex()` (`src/systems/spell/standardSpells.js`) folds the spells with every mod's records, first
  record winning a duplicate index as DFU does.
- The hosts' one registry door (`loadMagicRegistries` in `src/scenes/shared.js`), character creation's spellbook and
  class questions (`src/systems/chargenSession.js`) and the artifacts' catalogue (`replacementCatalog.js`) read it.
- FLATS.CFG's captions and PAINT.DAT's descriptions are text, and wait for the text phase (`OWN_DATA.md`).

## Code and tests

- `src/systems/rules/` - the table and its answers; `tools/rulesTable.mjs` - its read
- `test/systems/rules/rules.test.js`; `tools/mutants/rules.json` - the mutants
