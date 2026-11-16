# Career Table

Every creature's and class's career is a code table (`src/characters/enemy/careerTable.js`): the 43 creatures'
careers MONSTER.BSA held (`ENEMY000.CFG` to `ENEMY042.CFG`) and the 19 classes' (`CLASS00.CFG` to `CLASS18.CFG`). No
career read needs a file, so MONSTER.BSA is no longer one of the files the folder picker asks for, and the browser
stores neither it nor the CLASS files (`KEEP` in `src/scenes/dataSource.js`).

## What it holds

A career is rules: its name and the numbers the game's logic runs on - attributes, primary, major and minor skills,
hit points a level, the advancement multiplier, and the resistance, immunity, weakness, ability, attack and equipment
flags. The table holds Daggerfall's own values, byte for byte: DFU reads these files at runtime, and this game keeps
them in code instead, by the owner's rule (`01-Overview/Port-Doctrine.md`, "Rules in code").
`tools/careerTable.mjs` reads each record from the freeware through the game's own reader (`src/formats/classFile.js`).
`test/characters/enemy/careertable.test.js` holds the table to a fresh read.

## Who reads it

- `tableCareer(kind, index)` (`src/characters/enemy/enemyEntity.js`) answers a fresh copy of a career, or null.
- `loadMonsterCareer` and `loadClassCareer` answer from it, cached by index, so every spawn path (the dungeon's, the
  street's, a building's, the Enemy Expansion's) gets its career with no file. A mod's registered career template
  (`src/characters/enemy/customEnemies.js`) still comes first, as DFU's does.
- The city watch's Knight (`CLASS18`) and character creation's eighteen classes (`loadCareers`, the headless
  `?class=N`) read it too; `Stock-Classes.md`'s revision is applied over it as before.

## Code and tests

- `src/characters/enemy/careerTable.js`, `tools/careerTable.mjs` - the table and its read
- `test/characters/enemy/careertable.test.js`, `test/characters/enemy/monstercareer.test.js`
- `tools/mutants/career.json` - the mutants
