# Stock Classes

The eighteen premade classes offered at character creation are DFU's (CLASS00..17.CFG), with their primary, major and
minor skills re-chosen so every class is useful from the first level. Everything else each file gives the class stays.
The player meets it in both chargen skins' class list and in each class's description.

## How it works

- `reviseStockCareer` (`src/systems/stockClasses.js`) copies the file's career and puts in the revision's skill lists
  (`STOCK_CLASS_REVISIONS`) and, for the Burglar, its armour. The reader (`src/formats/classFile.js`) still reads every
  byte as DFU does.
- It is applied where careers are loaded for chargen (`loadCareers` in `src/systems/chargenSession.js`), so both skins'
  wizards, the class questions, legacy births and the headless `?class=N` character all get it.
- `reviseClassDescription` rewrites each class's TEXT.RSC description (records 2100+n) to list the revised primaries
  and majors, in the player's language, keeping the record's own lead-in and closing question. Both skins apply it
  (`classDescriptionLines` in `src/ui/chargenArt.js`, `attachChargenText` in `src/ui/enhanced/enhancedChargen.js`).
- A custom class's biography quiz is matched (`classAffinityIndex`, `src/systems/customClass.js`) against the revised
  lists, the ones the player was shown.

## The birth law online

The account service takes a realm character's first save only with a class creation gives (`birthClassRefusal`,
`src/net/realm/birthClass.js`); any other newborn is refused (`realm-birth`). Every character the creator makes passes.

- A stock class is its table career number for number, at its index. The table (`src/net/realm/stockClassTable.js`)
  is written from CLASS00..17.CFG and the revisions by `node tools/stockClassTable.mjs <folder>`, since the service has
  no game files. A change to a revision or to the Burglar's armour reruns the tool: a stale row would refuse every
  newborn of its class, and CI holds each row to `reviseStockCareer` of itself. CLASS18.CFG is the City Watch's
  career, never a player's.
- A custom class is rebuilt from its picks with the builder's own functions and must come out the same: a name the
  builder's box holds, 4 to 30 hit points a level, twelve different skills, each attribute 10 to 75, and the flags and
  multiplier its picks give, the tally -12 to 40. The attributes may sum to anything, since the builder's hidden pool
  reset lets a class out short or over. A pick a later one of its kind wrote over leaves only its cost, so any set of
  that kind's other choices counts. The career index is the class its skills are closest to.
- The stats are held to every class's reach, since Load Roll brings back a roll saved under another class: each 10 to
  85 (a 75 and a roll of 10), with at most 14 points past 85 in all and none past 100.
- The maximum health is 25 plus the class's hit points a level, and the leveling is classic with nothing banked.
- A Project Legacy heir is judged against its realm parent: of the first two parents its line's record names, the
  account's realm character bound to that line and person, and that character's kept save (`realmParentOf`,
  `server-account/src/realm.js`). A birth binds its character. Founders founded at a load and characters that came
  through customs are bound by migration 0216, to the one stored person that names them. The record's word on who
  played a parent is never read.
- The heir adds on each stat the blood its parent's kept stat hands down (`bloodGift`,
  `src/systems/legacy/legacyLaw.js`). It may carry the class the parent kept: at the index the line records for the
  parent (one past the eighteen reads as 0), every field the same, the parent's lists or lists its swaps gave up
  (`swappedFrom`), and a swap only from a swapped parent. A founder, a founder's sibling and a member no bound parent
  bore get the plain law.
- The plain law runs first, and the parent is read only for a newborn it refuses. A record whose parents are not
  whole numbers is a bad request (`lineage-parents`, 400).
- What stays open: a page can add a member to its own line whose parent is a bound member. That member gets no more
  than a real child of that parent, so the server counts no births. Honest play gives a parent any number of children:
  up to six with each spouse, and at each fall a newborn heir and up to ten siblings, offered again until one is born.
  The Hearth reads the parent's kept skills: one career's primary and major six, the current one or one its swaps
  gave up, each at most a fifth of the parent's value and `HEARTH_MAX` (`birthMakeup.js` `hearthsOf`). The parent's
  skills are the page's word until their groups move. A parent that swapped before swaps kept their lists holds only
  its current ones, so an heir recorded before such a swap is refused.

## Rules

The owner asked for the premade classes to be more useful. Four rules choose the lists:

1. A class can fight from the first level: a primary or major in a weapon its career allows, or in Destruction.
2. A movement skill (Jumping, Running, Swimming, Climbing) is a primary or major only where it is the class: the
   Acrobat's Jumping and Running, the Burglar's Climbing, the Monk's and the Barbarian's Running.
3. No language skill takes a group slot; languages are still learnt as miscellaneous skills.
4. A pure fighter's primaries are two weapons and Critical Strike, which rolls on every attack
   (`skillsToHit`, `src/combat/formulas.js`) and trains on every connecting swing.

The Burglar is forbidden chain and plate, where its file forbids leather and chain.

Unchanged: attributes, hit points a level, the advancement multiplier, magery, advantages and disadvantages (what they
do is `Class-Specials.md`), every other equipment restriction, class foes (which read their own file), saved
characters (which keep their career), and starting kit and spells (chosen by class index).

## The lists

Primary; major; minor. **Bold** marks a skill that differs from the file.

| # | Class | Primary | Major | Minor |
|---|---|---|---|---|
| 0 | Mage | **Destruction**, Alteration, Mysticism | Illusion, **Thaumaturgy**, Restoration | Medical, Short Blade, Blunt Weapon, Dodging, **Etiquette, Mercantile** |
| 1 | Spellsword | Long Blade, **Restoration, Alteration** | **Axe, Blunt Weapon**, Destruction | **Illusion**, Thaumaturgy, Mysticism, Short Blade, **Dodging**, Archery |
| 2 | Battlemage | Destruction, Long Blade, Axe | Thaumaturgy, Alteration, **Restoration** | Illusion, Mysticism, **Dodging**, Archery, Short Blade, Blunt Weapon |
| 3 | Sorcerer | **Destruction**, Mysticism, Alteration | **Thaumaturgy**, Illusion, **Blunt Weapon** | **Restoration**, Short Blade, Dodging, Medical, **Mercantile, Streetwise** |
| 4 | Healer | Restoration, Medical, Dodging | **Blunt Weapon**, Alteration, Mysticism | **Thaumaturgy, Destruction**, Illusion, Etiquette, Streetwise, Short Blade |
| 5 | Nightblade | Illusion, Stealth, **Short Blade** | **Destruction, Backstabbing, Dodging** | Alteration, **Thaumaturgy**, Critical Strike, **Lockpicking**, Restoration, **Mysticism** |
| 6 | Bard | Etiquette, Streetwise, **Short Blade** | **Illusion, Mercantile**, Stealth | **Pickpocket**, Lockpicking, Alteration, Restoration, Destruction, Archery |
| 7 | Burglar | Lockpicking, Stealth, **Short Blade** | **Climbing, Backstabbing**, Dodging | Critical Strike, Pickpocket, **Mercantile**, Streetwise, **Archery**, Running |
| 8 | Rogue | Long Blade, Stealth, Dodging | Pickpocket, Backstabbing, Streetwise | Critical Strike, **Short Blade**, Lockpicking, **Archery**, Blunt Weapon, Running |
| 9 | Acrobat | Dodging, Jumping, **Short Blade** | **Running, Archery**, Stealth | **Climbing, Hand-to-Hand**, Critical Strike, Backstabbing, Pickpocket, Swimming |
| 10 | Thief | Pickpocket, Stealth, Short Blade | Backstabbing, Lockpicking, **Dodging** | Critical Strike, **Climbing**, Running, Streetwise, Mercantile, **Archery** |
| 11 | Assassin | **Short Blade**, Critical Strike, Stealth | **Backstabbing**, Long Blade, **Archery** | Dodging, Lockpicking, Climbing, Pickpocket, **Streetwise, Blunt Weapon** |
| 12 | Monk | Hand-to-Hand, Critical Strike, Dodging | Medical, Blunt Weapon, **Running** | Archery, Short Blade, **Stealth**, Jumping, Climbing, **Swimming** |
| 13 | Archer | Archery, Dodging, **Critical Strike** | **Short Blade, Long Blade, Stealth** | **Axe, Blunt Weapon, Hand-to-Hand**, Running, Climbing, Swimming |
| 14 | Ranger | **Archery**, Long Blade, **Stealth** | **Axe**, Critical Strike, **Dodging** | **Climbing, Swimming**, Running, **Medical**, Short Blade, Blunt Weapon |
| 15 | Barbarian | Axe, Blunt Weapon, **Critical Strike** | **Long Blade, Dodging**, Running | Medical, Climbing, **Jumping, Swimming**, Archery, **Hand-to-Hand** |
| 16 | Warrior | Long Blade, Axe, **Critical Strike** | **Blunt Weapon**, Archery, **Dodging** | **Short Blade, Hand-to-Hand**, Medical, Climbing, Running, Swimming |
| 17 | Knight | Long Blade, Blunt Weapon, Etiquette | Axe, **Critical Strike, Medical** | **Archery, Short Blade**, Dodging, **Mercantile, Running**, Swimming |

## Daggerfall Unity

DFU's `CreateCharClassSelect` hands each career as the file has it. The revision is a departure in chargen only; the
custom class's biography match scores against the revised lists where DFU's `BiogFile.GetClassAffinityIndex` scores
against the files. DFU has no server; the birth law is Daggerfall Online's own, and refuses nothing its creator makes.

## Code and tests

- `src/systems/stockClasses.js` - revisions, `reviseStockCareer`, `reviseClassDescription`
- `test/systems/stockclasses.test.js` - the lists by the four rules, the Burglar's armour, both description seams, the
  reader untouched
- `src/net/realm/birthClass.js`, `src/net/realm/stockClassTable.js`, `tools/stockClassTable.mjs` - the birth law and
  its table
- `test/net/birthclass.test.js` - the law's bounds, each refused one past them, and the table against the game files
- `test/net/birthclass_creator.test.js` - the real creator driven through every stock class and race, every pick,
  hit point and attribute bound, random sessions, the import door, Save and Load Roll, and legacy heirs
- `test/server/birthheir.test.js` - an heir judged against its bound realm parent, a founder or a forged line under
  the plain law, the reads a birth costs, and migration 0216
- `tools/lib/lawfulBirth.mjs`, `test/tooling/lawfulbirth.test.js` - the lawful newborn the fixtures share
