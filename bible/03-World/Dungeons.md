# Dungeons

Every dungeon is laid in blocks of Daggerfall Online's own, on the squares its source dungeon's blocks stood on (the
Forge, below); `forge: false` still lays Daggerfall's own. Beside the layout, the dungeon engine runs Daggerfall Online's
own systems, each a part that makes a dungeon read and play better without moving a block. The design and its decisions
are in `DUNGEONS_2.0.md` at the repository's root.

## The plan and its print

`src/world/dungeon/plan/dungeonPlan.js` `dungeonPlanOf(location)` names a dungeon: its map and location ids, its kind
(Daggerfall's own, a lair past the Bay, a spawned or an Abyss Hollow), its type, its tier, its size and its blocks.
`planHash` is the SHA-256 of its canonical JSON. `dungeonPrint(plan, blocks)` adds `layoutDigest`: every model, action
door, flat and marker the layout stood. Two clients with one print stand the same dungeon.

The print guards what a dungeon remembers. A save's engine record and the room's shared memory each carry the print
they were made under. A record under another print is never laid back: the player is moved to the entrance with a line
that says why (`dungeonEngine.movedText`), as a change of the size setting already did.

Every new draw uses its own lane (`src/world/dungeon/plan/seedLanes.js` `dungeonLaneSeed`, `laneRandom`), seeded by the
dungeon's ids and the lane's name. A lane never touches DFRandom, so nothing new moves a classic roll.

`tools/dungeonParity.mjs` compiles every dungeon of the game's own locations twice, forged as the world lays it and in
Daggerfall's blocks as `forge: false` does, and proves the parsers agree: the plan, the layout, the print, the markers,
the quest markers both ways, the foes at three levels, the lights, the water, the fires, the flora and the encounters.
Its census (`tools/dungeonParity.json`) is a ratchet: 21,036 dungeons, 10,518 of them forged, no quest
marker that disagrees.

## The engine

`src/scenes/dungeon/dungeonEngine.js` `createDungeonEngine(ctx, parts)` is built once by the dungeon host, after its
api, from the parts in `src/scenes/dungeon/dungeonParts.js`. The host calls it at a handful of doors: the frame, the
draw, a press on an `engine:` key, a key's contents, the save, the room's memory, the ambient, a due respawn, the wake
spot of an online death and the teardown. Each part answers only the doors it needs and frees what it made.

A rule the room agrees on reads its switch alone (`getPref`), never the screen's skin, so every client plays it the
same. A look reads the skin too, and is each player's own.

## The parts

| Part | What the player sees | Law | Row |
|---|---|---|---|
| Traps | A trap can be noticed and disarmed; poison traps poison | `systems/dungeon/trapLaw.js` | `dungeon-traps` |
| Landmarks | Each block a name, said on first entry | `systems/dungeon/landmarkLaw.js` | `dungeon-landmarks` |
| Moods | Each light its flame's hue, each type a tone | `systems/dungeon/moodLaw.js` | `dungeon-moods` |
| Dressing | A few more of the dungeon's own scenery flats | `world/dungeon/dungeonDressing.js` | `dungeon-dressing` |
| The heart | A guarded cache at the dungeon's end | `systems/dungeon/heartLaw.js` | `dungeon-heart` |
| The director | Foes that hear, patrol, rally and never pop in | `systems/dungeon/directorLaw.js` | `dungeon-director` |
| Last fire | Online, a death wakes the player by their last fire | `systems/dungeon/lastFireLaw.js` | `dungeon-last-fire` |

Traps have a page of their own: `Dungeon-Traps.md`.

### Landmarks

Each interior block gets a name from the dungeon's type and the block's kind: "the Hall of Ash", "the Cistern of
Bones". The start block is always the Entrance; a border block gets none. The words are nouns, so a translation never
needs agreement. A name is drawn on the dungeon's landmark lane and is never given twice in one dungeon. The player hears
it once a visit, on first walking in; a load with no record of this dungeon starts the visit over. A name says which
part of the maze this is, never which way to go.

### Moods

DFU lights every dungeon light the same white. Here a light takes the hue of the light flat within 2.5 m: a torch
burns warm, a candle pale, a Turkis lamp teal. The hues are DFU's own, from the colours `DaggerfallInterior.AddLight`
gives each light record indoors. The records DFU leaves white take the colour of the record their art shows; an unlit
chandelier gives none. Every light and the ambient lean toward the type's tone: a volcanic cave reddens, a crypt goes
cold. Each hue is scaled to a luma of one, so no light gets brighter or darker. A light the layout did not hang, such
as a player's campfire, keeps the host's colour. Palaces, made levels and the arena take no mood.

### Dressing

Dressing stands up to three more of the dungeon's own scenery flats in each interior block. The set is the decorative
records the dungeon's blocks already use (Art, Buildings, Death, Misc, Outdoor, Plants, cave formations): in a forged
dungeon its type's scenery (see the Forge, below), in Daggerfall's blocks Daggerfall's own, so two dungeons that share a
block look different. Never a light, a person, a container, treasure or anything that reads as a thing to take. A
record stands only where most of its flats stand on a floor, so a chain or a stalactite stays where it hung.

A spot is on a flat dry floor, against a wall with the way past it open, at least 0.6 m from every wall, and clear of
every door, marker, mover, fire, flat and the way in. Candidates lie on a 1.6 m grid, a quarter of Daggerfall's 6.4 m
cell, asked in the block's own lane order. The plan is made the first frame the row is on, from the dungeon's own mesh
and its doors' and movers' boxes as the build stood them, so it is the same plan whenever it is made. It drops any spot
inside a Delve encounter. Dressing has no body and no cover.

### The heart

The dungeon's end guards its heart: the layout foe farthest from the way in, across the floor plan, by the end law the
Rift and a revenant's lair use (`sdEndRecords`: an interior block's marker before a border cap's, the dry first). It is
an elite with its own trait where the elite rules allow one: never a champion, never a kind under the elite floor. It
is the dungeon's one elite, unless it is an Elite dungeon.

A sealed cache stands on the floor beside the guardian. A player who
saw the guardian stand for 10 s or more wins the cache when it falls: the Delve vault's own roll at their level. The
save keeps the share and that it is theirs. A player who came later reads "won before" on the cache. Emptied, the cache
carries them back to the entrance. When the guardian stands again, the heart is sealed again. Main-story dungeons, made
levels, the arena, Abyss Hollows and palaces have no heart.

### The director

The director runs only where this machine runs the foes: offline, or the room's host. A made level and the arena have
none. It watches every player in the room, reading the others twice a second. It moves foes only by their motors' own
doors (`walkTo`, `makeHostileToPlayer`), and every walk it starts it also ends:

- **Noise.** A blow or a death is heard by idle foes within 24 m of walking (20 m in a straight line, one floor). They
  walk to look. At most eight paths are solved a frame, for the nearest foes first. With no navmesh, only through open
  air within 12 m.
- **Patrols.** In each block, at most two of the layout's random-marker foes walk a round between markers within 25 m
  on their floor, at half pace, only within 40 m of a player. A round does not set out while a player is in sight.
- **Kin.** Idle foes of the same kind within 8 m of a foe that has seen the player come to it.
- **No pop-in.** A due respawn waits while a player within 40 m stands in the marker's block, or a player within
  100 m has a clear line to it.

A walk ends on arrival, on a blow, after 20 s, or when the foe sees a player: its own senses take over, and its rounds
rest for 10 s.

### Last fire

Online, after a player stands 4 s within 3 m of one of the dungeon's fires, that fire is theirs. A death then wakes
them beside it, on a side whose floor is within 0.6 m of the fire's own; with no such side, or no fire, they go to the
door as before. The world host's respawn runs first: the heal, the gold penalty, the revenant's theft and the ended
chase are the same as at the door (`src/scenes/world.js` `respawnOnlinePlayer` asks the mode machine's `dungeonWake`).
Privateer's Hold keeps its own rise at the start. A made level, the arena and an Abyss Hollow have no last fire.
Offline a death still loads the save.

## The Forge

The Forge lays a dungeon in blocks of Daggerfall Online's own (`src/world/forge/`): no block, model or geometry of
Daggerfall's. Each block is a 16 x 16 grid of 3.2 m cells in the same 51.2 m square, in one to three storeys 6.4 m
apart. Rooms are carved by a seeded split of the square, joined by corridors through the rock and by stairs between
storeys. Every two blocks side by side share one or two doorways at the same cell and storey; a block closes its own
outer edges, so a Forge dungeon has no border caps.

A type sets the rooms' size and shape: halls and temples take an L two times in five, caves and mines a rough ellipse
with an uneven roof, and a room four cells or more each way stands pillars at its inner corners. Where a room meets a
corridor, two jambs and a lintel make a 1.8 m doorway. A share of doorways by type hang a door: Daggerfall's own
action door law, hinged at a jamb, a fifth of them on a low lock, never the way-in room's.

The mesh names the dungeon's swappable texture archives by role (0 and 1 walls, 2 floor, 3 ceiling, 4 trim), so each
dungeon draws it in its own textures. A block carries Daggerfall's markers on floor away from every doorway: foes,
treasure, quest places, and in the way-in block the start, the entrance and an exit door. The four quest places come
first, so foes never crowd them out. Every room carries a torch and its light, as do corridors, never in a passage out
or over the exit door. Every block is checked as one walk before it is served, through the world-data door (a block
family) and the model registry.

A block stands its type's scenery (`src/world/forge/forgeScenery.js`), drawn from Daggerfall's own dungeon flats: a
crypt's skulls and gravestones, a prison's stocks and iron maidens, a temple's statues, a cave's rock. Each room takes a
flat for every ten of its cells, on a quiet cell against a wall; a castle's court and the room its people stand in take
none. Each lift is half the flat's height, so it stands on the floor as Daggerfall's do.

Every block but the way-in block and a castle's tries twice for a trap, each try at its type's share: a pressure plate
of the Forge's own, iron, in a passage between two corridor cells. Walked on, it bites as Daggerfall's trap actions do.
It hurts a level's worth, drains magicka in a temple, coven, laboratory or vampire haunt, and poisons in a spider's or
scorpion's nest. Fair traps notice and disarm it. A Bay dungeon lays about one a dungeon, as Daggerfall's did.

A forged block carries its source block's kind, so its landmark is named as a wet block's, a quest block's or a tomb's
would be.

A block's name is a 64-bit hash of its dungeon and square, the same on every client. Its index and its dungeon's
model ids are the session's own, handed out in turn, so no two dungeons share a cached mesh. The print names a Forge
model by its place in its block, so two clients' prints of one dungeon agree. The Forge keeps the meshes of the last two
dungeons it made, and always those of the dungeon the world laid last (`src/world/forge/forgePin.js`), so a quest that
reads other dungeons' blocks never takes the meshes of the one the player stands in.

The world lays every dungeon Daggerfall's blocks laid in the Forge's blocks (`src/world/smallerDungeons.js`
`dungeonLocationFor`, `forgeTakes`): the main story's, the three palaces, the capitals' castles and the arena's
undercroft. A made level and the arena's floor are built in blocks of their own already. The Forge lays the squares the
size law kept, so a smaller dungeon is smaller forged. A curated block stands only on Daggerfall's layout, which
`forge: false` still builds. The size word online counts Daggerfall's blocks at that size.

A source block's cast comes with it, measured once into `src/world/forge/forgePeople.js` by `tools/forgePeople.mjs`,
so the game never reads BLOCKS.BSA for it. Its people (the palaces' courts, Medora, Gortwog, Nulfaga, the King of Worms
and his necromancers) stand in the block's greatest room, which no random foe shares, with the faction, look and name
Daggerfall gave them. Its fixed foes, the palaces' guards among them, stand through its other rooms; a water creature
is left out, as a Forge block has no water. A capital's castle borrows a Bay palace's halls, so it takes that court as
the capitals' law seats it (`src/world/capitalCastles.js`).

A castle's block takes the court's style, great square rooms with their pillars, and says so on its start marker, so a
palace's music, crime and rest read it as Daggerfall's did.

A block whose source asked a riddle (the Mantellan Crux's three, Shedungent's, Castle Daggerfall's foyer guard) lays a
riddle vault (`src/world/forge/forgeRiddle.js`). It is the block's smallest room with no way out but corridor doorways
whose sealing cuts no other room, stair or opening off, and each doorway holds a portcullis. A block that asks a riddle
takes its first sound layout with such a room. The riddle stands in the corridor beside the first: its own figure, or the Forge's
riddle stone where a statue asked. The right answer lifts every portcullis through the action system, as Daggerfall's
riddles open their ways. The vault holds treasure and no quest place, person or foe, so a riddle left unanswered never
shuts a quest away.

A forged build's save stamp is its classic stamp plus 16 times the Forge's version, and the plan's kit is that
version. A save made in Daggerfall's blocks, or before any stamp, loads at the start with the words for a changed
dungeon. The bench (`dungeon.html`) lays a dungeon as the world does: `?classic` keeps Daggerfall's blocks, and
`?forge` forges even a palace.

## The navmesh

`src/scenes/dungeonNav.js` bakes the Enhanced AI's navmesh once the player's feet are known, anchored where they came in
and on every layout foe's floor. The doors a foe opens are left out of the soup by the building's own rule
(`src/scenes/interiorNav.js` `doorsOutOfSoup`). When a door's lock changes, the mesh is baked again with the player's
feet among the anchors, and every held route is solved again. Only the first bake is kept in the browser's cache: a
later one carries this visit's feet and doors, which no later visit asks for.

## Daggerfall Unity

DFU is the reference. Each departure is named here and in its law:

- Poison traps poison: DFU's `DaggerfallAction` poison arm is empty.
- Lights take a hue: DFU's dungeon lights are all white at 0.8 (`RDBLayout.AddLight`).
- The director's walks, kin and respawn hold, the heart, the landmarks, the dressing and the last fire are Daggerfall Online's
  own. DFU's spawn band still sleeps far foes.
- Every dungeon Daggerfall's blocks laid is laid in the Forge's blocks: DFU lays Daggerfall's (`RDBLayout.cs`).

## Code and tests

- `src/world/dungeon/plan/` - the plan, the print, the lanes; `test/world/dungeon/plan.test.js`
- `src/scenes/dungeon/` - the engine and its parts; `test/scenes/dungeon/engine.test.js`
- `test/systems/dungeon/` - each part's law and part
- `tools/dungeonParity.mjs`, `tools/dungeonDressingProbe.mjs` - the real-data censuses
- `src/world/forge/` - the Forge; `test/world/forge/forge.test.js`, `forge_default.test.js`, `forge_arena2.test.js`
- `tools/forgePeople.mjs` - the people the Forge carries, measured
- `tools/mutants/dungeon_*.json` - the mutants; `tools/mutants/forge.json`
