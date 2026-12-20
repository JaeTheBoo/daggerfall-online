# Orc Race

The Orc is a ninth playable race, from Orsinium in the Wrothgarian Mountains. Daggerfall has no playable Orc and no
orc paperdoll, so Daggerfall Online adds the race as its own: an id past DFU's, art built from the player's Redguard
files, and four gifts with no drawback.

## How it works

- **The race** (`src/systems/races.js`). `RACES.Orc` is 12, past the ids a classic save gives the Vampire, Werewolf
  and Wereboar (9 to 11). The Orc stands last in `RACE_TEMPLATES`, so a reader that takes `record % 8` still reads
  Daggerfall's eight. `DFU_RACE_KEYS` names those eight. The Orc has a human body and a span of 80 years.
- **Borrowed records.** Where Daggerfall keeps a record for each race (the voice, the death cry, the vampire's head),
  the Orc takes the Redguard's (`classicRaceId`). An Orc speaks with the Redguard's voice, not the orc foes' grunts.
  With Morrowind's data attached, an Orc wears Morrowind's orc body.
- **The art** (`src/characters/paperdoll/orcPaperdollArt.js`). Daggerfall's files never ship, so the Orc's heads and
  body are built when a screen first asks for them, from the player's own Redguard files. `getBytes` in
  `src/scenes/dataSource.js` answers the six scheme names (FACE08I0.CIF, FACE18I0.CIF, BODY08I0.IMG, BODY08I1.IMG,
  BODY18I0.IMG, BODY18I1.IMG), none of which ARENA2 holds. Each skin colour turns to the palette's green block by
  brightness. Each head also takes tusks and a red for a green headband. `ORC_HEADS` holds where each head's mouth,
  face and headband stand, never a pixel. A head of a size the table does not know stays the Redguard's. The race
  screen's backdrop is SCBG02I0.IMG, the mountains.
- **The vampire heads.** A race's `vampireHeads` names its vampire head file. The Orc's is VAMP08I0.CIF, a copy of
  Daggerfall's VAMP00I0.CIF built the same way. Only its two Redguard heads change: green skin and tusks. A vampire's
  blood and red eyes use the reds a living face's shadows use, so a `vampire` head keeps them red.
  `racialOverrideHeadArt` in `src/systems/vampirism.js` reads the file from the race and the record from the Redguard.
- **Orc Might.** An axe or a blunt weapon gains a third of the level to hit and to damage (`racialModifiers` in
  `src/combat/formulas.js`). Under the combat overhaul, the axe and blunt rows read Strength and Endurance
  (`pcaaoRacialModifiers` in `src/combat/pcaao.js`). Bare hands gain nothing.
- **Stalwart.** The Orc resists poison and disease (`resistanceFlags` 4 and 64): +30 to the saving throw.
- **Mountain blood.** +5 against the cold, as a Nord (`RACE_TEMP` in `src/systems/survival/temperature.js`).
- **The smith.** An Orc's smithing adds 5 to the anvil's quality margin (`qualityMargin` in `src/net/recipeLaw.js`).
  The account service reads the race off `realm_characters.race` (`crafterRace`). The character's first save writes
  it (`birthRaceStep` in `server-account/src/realm.js`), and no later save changes it.
- **Words.** The race card describes the Orc in the game's own words (`raceDescriptionRows` in
  `src/systems/raceDescription.js`); the other races keep TEXT.RSC's. An Orc's name is a given name, then gro- (a man)
  or gra- (a woman) and a parent's name (`raceFullName` in `src/characters/personNames.js`).
- **The world.** An Orc starts in Privateer's Hold, as every new character does. Random relatives are drawn from
  Daggerfall's eight only, so a family already drawn stays the same; an Orc joins a family by birth or marriage.
  Orsinium's people keep their faction race.

## Rules

- The Orc has four gifts and no drawback: no weakness, no Resist Magic, no Berserk (the owner).
- The Orc's art is built at load from the player's own files and never ships.
- The race screen is a list of the races' names, not the province map (the owner).

## Daggerfall Unity

DFU has eight playable races and no Orc. The Orc is a departure (SCOPE1): its id, its art, its gifts and its words are
Daggerfall Online's own. Its classic records are the Redguard's.

## Code and tests

- `src/systems/races.js` - `RACES.Orc`, `DFU_RACE_KEYS`, `classicRaceId`, the Orc's flags and backdrop
- `src/characters/paperdoll/orcPaperdollArt.js` - `ORC_HEADS`, `buildOrcArtFile`
- `src/systems/raceDescription.js` - the race card's words
- `server-account/migrations/0241_character_race.sql` - the race column
- `test/systems/orcRace.test.js` - the id, the borrowed records, the four gifts, the words
- `test/characters/orcPaperdollArt.test.js` - the names, a head and a body, the built files
- `test/net/orcRaceRecord.test.js` - the race on the row at the first save
