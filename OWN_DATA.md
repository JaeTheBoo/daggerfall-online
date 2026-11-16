# Daggerfall Online - Own Data

## Leaving ARENA2: the plan

**Project:** Daggerfall Online
**Status:** Phases 1 (the dungeons) and 2 (every static model a town or a room places) stand in the world; phase 4's
procedural textures paint their pictures and the ground, and phase 5's Synth makes every sound effect. Towns and the map are World 2.0's.
**Measured on:** the freeware ARENA2 (`tools/fetch-data.sh`), with the game's own readers.
**Label:** OWN1.

---

# 1. The goal and the rule

The owner: "No need for daggerfall data anymore." Daggerfall Online boots and plays with no ARENA2 folder at all. Each part
of the game that reads ARENA2 today is replaced, one part at a time, until `REQUIRED_ARENA2`
(`src/scenes/dataSource.js`) is empty and the folder picker is gone.

**The rule: a replacement is original, by role, never a copy.** A replacement stands where Daggerfall's piece stood and
does its job: the same record, the same footprint, the same place in a quest or a layout. Its shape, its picture and
its sound are Daggerfall Online's own. A 1:1 recreation of a Daggerfall model, texture, sprite, sound or text is that piece
in another file. The Port Doctrine's non-negotiables keep it out of the repo ("a render of game data is game data"),
and it would ship Bethesda's art. The chest is the precedent (`bible/03-World/Chests.md`): the owner's own model
stands where ARCH3D's chest stood, fitted to the box the classic chest filled, and keeps its record.

What a replacement may know of Daggerfall: ids, counts, boxes, plans, factions, positions and rules - the numbers a
layout, a quest or a save addresses things by. A building's plan is where it stands on a 0.4 m grid and how high each
wing rises. What it may not carry: geometry, pictures, sound or prose taken from ARENA2.

**Rules in code (the owner).** Four tables in code hold Daggerfall's own values, byte for byte, and the game needs no
ARENA2 file for them: the career table (MONSTER.BSA's `ENEMY*.CFG` and the `CLASS*.CFG` files), the rules table
(SPELLS.STD, MAGIC.DEF, CLASSES.DAT), and the texture pack's palette (Daggerfall's 256 colours) and record-size catalog.
They are numbers and names only. The Port Doctrine (`bible/01-Overview/Port-Doctrine.md`) carries the same rule.

# 2. What ARENA2 supplies

Measured with the game's readers on the freeware set: 1,591 files, 517 MB. "Read by" names the reader the game
runs; "tools only" marks a file the game no longer reads, whose reader only the tools and their tests use.

| Part | Files | Measure | Read by |
|---|---|---|---|
| Dungeon layouts | `BLOCKS.BSA` (RDB) | 187 dungeon blocks; 914 models placed only in dungeons | `blocksFile.js`, `rdbLayout.js` |
| Interiors | `BLOCKS.BSA` (RMB interiors) | 882 models, 226,268 placements | `blocksFile.js`, `world/interior/` |
| Towns | `BLOCKS.BSA` (RMB exteriors) | 920 town blocks; 725 models, 19,135 placements | `blocksFile.js`, `rmbFlats.js` |
| Models | `ARCH3D.BSA` | 10,251 records; 2,489 placed by any block | `arch3dFile.js`, `meshReader.js` |
| The map | `MAPS.BSA`, `CLIMATE.PAK`, `POLITIC.PAK`, `WOODS.WLD` | 62 regions, every Bay place and its heights | `mapsFile.js`, `pakFile.js`, `woodsFile.js` |
| Pictures | `TEXTURE.*` | 472 files, 47.5 MB: walls, ground, flats, people and creatures | `textureFile.js` |
| Interface art | `.IMG`, `.CIF`, `.RCI`, `.CFA`, `.BSS`, `.GFX`, `.FNT` | 353 files, 14.7 MB: menus, faces, weapons, fonts | `imgFile.js`, `cifRciFile.js`, `fntFile.js` |
| Skies | `SKY00`-`SKY31.DAT` | 32 files, 248 MB | `skyFile.js` |
| Video | `ANIM*.VID`, `*.FLC` | 33 files, 97 MB: the splash, death, dreams, the Daedra | `vidFile.js`, `flcFile.js` |
| Sound | `DAGGER.SND` | 459 sounds | tools only (`sndFile.js`, the Synth's measure) |
| Music | `MIDI.BSA` | 131 songs | `hmiFile.js` |
| Creatures | `MONSTER.BSA` | 103 records | tools only (`bsaFile.js`, `classFile.js`) |
| Text | `TEXT.RSC`, `FACTION.TXT`, `BIOG*.TXT`, `RUMOR.DAT`, `NAMEGEN.DAT`, `PAINT.DAT` | 1,408 RSC records and the tables | `textRsc.js`, `factionFile.js`, `biogFile.js` |
| Rules tables | `SPELLS.STD`, `MAGIC.DEF`, `CLASS*.CFG`, `CLASSES.DAT` | spells, effects, classes, class-question weights | tools only (`spellsStd.js`, `magicDef.js`, `classFile.js`) |
| Flat roles | `FLATS.CFG` | the flats' captions and roles | `flatsFile.js` |
| Quests | `*.QRC`, `*.QBN` | 609 files (the game reads DFU's quest sources in `vendor/`) | `systems/quest/` |

Placements are steep. The 200 most-placed interior models hold 87.1% of interior placements, and 400 hold 96.6%. The
200 most-placed town models hold 74.0% of town placements, and 400 hold 93.3%. A family that covers the most-placed
models first changes most of what a player sees.

# 3. The routes

| Route | What it makes | Who makes it |
|---|---|---|
| **The Forge** (`src/world/forge/`) | Layouts and geometry from code: dungeons now; rooms, buildings and town blocks next | Code, here |
| **The Prop Forge** | Furniture, props and fittings by role, each fitted to the box its classic model filled | Code, here |
| **The owner's Blender models** | Characters, creatures, set pieces, hero props; baked by the `tools/bake*.mjs` tools | The owner; baked here |
| **Licensed packs** | Pictures, sounds and music under a licence that allows them in the repo | The owner; each a Port Doctrine exception |
| **Code tables** | Rules data DFU already keeps in C# (enemy stats, formulas) | Code, here, from DFU (MIT) |
| **Our own writing** | Books, rumours, letters, quest prose, in the 13 languages | The owner and the text core |

There is no Blender in the build environment. Code-made geometry is built and tested here; the owner's Blender work
comes in as files the bake tools turn into the game's models.

# 4. Phases

A phase is done when the game boots and plays with its files gone from the folder, the browser no longer stores them
(section 5), and a test holds both.

1. **Dungeons.** Done in the world: the Forge lays every dungeon Daggerfall's blocks laid, its cast carried (the
   palaces' courts and guards, the capitals' castles, the undercroft) and its riddles asked again at a vault. Left:
   the RDB blocks the classic path (`forge: false`), the curated blocks and the readers' corpus gates still read.
2. **Props, buildings and the rooms' kit by role.** The Prop Forge (`bible/03-World/Props.md`) stands 65 families
   over 434 pieces, the doors kept: 40.6% of interior placements and 53.0% of town placements. The Building Forge
   (`bible/03-World/Buildings.md`) stands all 387 town buildings on their measured plans, the doors kept: the other
   47.0% of town placements. The Room Kit (`bible/03-World/Room-Kit.md`) stands the rooms' 751 kit pieces on their
   measured plans: 59.3% of interior placements, all the props and the chest leave. Where any stands, the classic model
   is no longer read, and a host that builds from a classic piece builds from the forge's
   (`src/world/forgedModels.js`). Every static model a town or a room places is now Daggerfall Online's own; the layouts that
   place them are phase 3's.
3. **Towns and rooms.** World 2.0's (`WORLD_2.0.md`): towns, their blocks and their buildings, each building with its
   own interior definition, the legacy blocks' rooms kept working as its section 6.8 asks (their keys, homes, decor and
   quests). The Room Kit already makes those rooms' pieces Daggerfall Online's own; the Imperial City's fabric interiors
   (`src/world/interior/fabricInterior.js`) are the generator a building's own interior can grow from.
4. **Pictures.** Under way: the procedural textures (`bible/07-Rendering/Procedural-Textures.md`) paint every picture
   the forged world wears, 1,171 in 194 archives, and the ground's twelve sets, from recipes in code; no TEXTURE file and
   no measured table is read for them. Next: the flats, the sky and the interface, and the licensed packs the owner
   approves. People and creatures move to the 3D characters the Port Doctrine already plans. The interface keeps its
   enhanced skin and drops the classic one's art.
5. **Sound and music.** Sound stands: the Synth (`bible/08-Audio/Synth.md`) makes all 458 of DAGGER.SND's clips in
   code from each clip's measure; the engine reads no sound file and the browser stores none. Next: the music, from
   the owner or a licensed set, and a listen to the clips with the owner's word on them.
6. **The map.** World 2.0's (`WORLD_2.0.md`): the Bay's places, regions, climates and heights as Daggerfall Online's own
   world data, the way the provinces past the Bay are already made.
7. **Text.** Our own books, rumours and letters; the rules tables in code; quest prose in the text core. Under way:
   every creature's and class's career is a code table (`bible/04-Characters/Career-Table.md`); the spells', magic
   items' and class questions' numbers are another (`bible/06-Systems/Rules-Table.md`). The browser stores none of
   their files. The class questions' text (TEXT.RSC) still waits for this phase.
8. **No folder.** `REQUIRED_ARENA2` empty, the picker removed, `fetch-data.sh` kept for the readers' corpus gates.

# 5. How progress is measured

- **What the browser stores.** The ingest diet (`KEEP` in `src/scenes/dataSource.js`) stores only the files live code
  reads. `test/scenes/audit18.test.js` holds it to the source, and names the files made in code, which it refuses and
  no live code may fetch. `REQUIRED_ARENA2` lists the files a boot cannot do without.
- **A boot without the files.** For each finished phase a test boots the game's builders with that phase's files
  removed and requires no read of them.
- **Never a copy.** Each new family is checked against its classic model: it fits the box, and its triangles are its
  own. `test/tooling/doctrine.test.js` keeps holding every committed picture to the Port Doctrine.

# 6. What needs the owner

- Blender models for the people and creatures, and for any set piece wanted by hand rather than by code.
- The choice of licensed packs for pictures, sounds and music, each written into the Port Doctrine as an exception.
- The writing that replaces Daggerfall's text, or the order to have it drafted for review.
- Decisions as each phase reaches them: the classic interface skin's future, and the Bay's place names.
