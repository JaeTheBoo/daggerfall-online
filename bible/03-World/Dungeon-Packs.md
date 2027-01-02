# Dungeon Packs

A dungeon pack is a folder of dungeon cells, entrances and whole dungeons made in Daggerfall Dungeon Maker. The game
ships it, and some of the day's dungeons past the Iliac Bay are laid from it (`Dungeon-Day-Rolls.md`). The page and the
game server lay the same dungeon from the same files. The first pack is the Dwemer ruins (`vendor/dwemer-ruin/`).

## How it works

- **The files** (`vendor/<slug>/DungeonPack/`), as the editor's File > Export to Daggerfall Online writes them.
  `pack.json` names the cells, entrances, dungeons, models and pictures. `blocks.json.gz` holds the cells and entrances
  in the shape of world-data blocks. `models/` holds the geometry, `pictures/` what the models wear, and `music/` and
  `sky/` what a dungeon has of its own. A pack holds data only, never code, and none of Daggerfall's own files. Where a
  model wears a texture of Daggerfall's, `pack.json` names its record and the page reads it from the player's data.
- **The list** (`src/world/dungeonPacks/packList.js`) names each pack the build ships. An entry has the pack's permanent
  number, its room word, the first day it is drawn on, its budget and its names. It can stand in for the pack's own
  share and provinces. A folder the list does not name is never opened by an online page.
- **Reading** (`packFormat.js`). A pack is checked whole before anything is laid from it. One that is not whole is said
  in the console, and its dungeons stay Daggerfall's.
- **The numbers** (`packNumbers.js`). Each pack has 1,000 block, model and picture numbers of its own, worked out from
  its number, 1 to 89. A model's places in the blocks are written as the pack's own items, and `packBlocks.js` gives
  them their numbers when it opens the pack.
- **The page** (`src/scenes/dungeonPacksPage.js`) reads `pack.json` and the blocks at boot. It fetches a model bundle, a
  picture, a song or a sky when a dungeon or an entrance that uses it is built. The game server
  (`game-server/src/dungeonPacks.js`) reads all but the pictures, songs and skies from disk, once a thread.
- **The draw** (`packDraw.js` `packOfDay`). A pack reads the day's roll and nothing else, so the account service knows
  nothing of packs. It hashes the roll's layout seed under a salt of its own. A pack takes the dungeon when its first
  day has come, the province is one of its own and the hash falls in its share. The packs are asked by number, so a
  later pack only takes dungeons no earlier one took. A dungeon no pack takes stands exactly as before.
- **What a pack makes of it** (`packChoice`, `layPackDungeon`). It lays one of its whole dungeons or a random one, each
  as likely as each cell a random one can begin with. It puts one of its entrances over the dungeon and names it.
- **A random dungeon** (`randomPackBlocks`) begins with a cell that has a way in. A full roll asks for a second inner
  cell and a huge one for a third. Every open side is closed with one of the pack's border cells, or with the place's
  own where the pack has none. A budget of triangles and monsters has the last word, so a heavy cell stands alone or
  takes light borders (`PACK_TRIANGLES_MAX`, `PACK_MONSTERS_MAX`). A cell that does not fit with four of the lightest
  borders is never laid to begin with. So the Dwemer ruins' entry asks for 95 monsters, where the usual most is 75.
- **A cell that is not random** is laid only by a whole dungeon that names it. The Dwemer ruins' two quest cells are
  such cells.
- **The room** (`src/net/instanceRoom.js`) carries the pack's word after the size, `.c901` for the first pack
  (`packRoomNumber`). A page without the pack asks for the room without the word, and the game server lays none there.
  So two pages never share a room of two different dungeons.
- **The entrance** is the place's exterior, one block or more. Its shaped land (`packLand.js`) is raised and lowered on
  the ground the game has levelled, in the terrain's own job. The edge of the map pixel is never moved.
- **What moves at an entrance** (`src/scenes/dungeonPackMovers.js`). `pack.json` lists an animation by the place of its
  model among the block's loose models, with the steps a cell's have. `src/world/rmbLayout.js` hands it on, and the
  streamed world turns the model each frame, out of the town's merged mesh. Each page keeps its own clock.

## What a pack's object can have

Daggerfall's objects have a place, a turn and an action. A pack's can have more, kept in `pack.json` by the object's
place in its block and put on it as `pack`:

- **A size** on each axis (`src/world/rdbLayout.js`), a flat's too. Its walls and its box follow.
- **An animation** (`packAnimation.js`): moves, turns and waits, gone through over and over. The action system owns it
  (`src/world/actionSystem.js` `addAnimated`), so its walls move with it, it carries the body it meets, and a save and a
  room hold how far it is. The game server runs it on the room's own clock.
- **A switch**: an object whose use stops another object's animation or starts it again. It works with any of
  Daggerfall's triggers and with the rest of its chain.
- **No walls**, for a banner that is walked through.
- **A model of the pack's own**, with see-through parts.

A whole dungeon can also have a song of Daggerfall's or a music file of its own (`src/scenes/dungeonPackAir.js`), and a
sky: a picture all the way round, drawn behind the walls where a cell is open (`src/render/panoramaSky.js`).

## The bench

An offline page can look at a pack before it ships, listed or not (`src/scenes/dungeonPackBench.js`):

- `?dungeon=<name>&pack=<slug>` stands in one of the pack's dungeons, or in one of its cells closed by its borders. An
  empty name is a random dungeon, by `&seed=` and `&size=`.
- `?world&pack=<slug>` walks the land on days the page draws itself, and the pack takes every dungeon past the Bay it
  can.

An online page never listens to it.

## Adding or changing a pack

1. Export it from the editor into a copy of the game's source. The editor writes `vendor/<slug>/DungeonPack/`.
2. Write `vendor/<slug>/README.md` with the terms of every model in it, and its rows in `Mod-Registry.md` and
   `src/ui/credits.js`. List its pictures in `vendor/<slug>/<slug>.files.json`, with a row in
   `test/tooling/doctrine.test.js`. The editor finds a texture of Daggerfall's that is unchanged, but not one that is
   painted over: look for those, as a repaint needs an exception of its own (`Port-Doctrine.md`).
3. Add it to `packList.js` with a number no pack has had, and a first day after the release. A day already begun keeps
   its dungeons.
4. When a shipped pack's files change, give it a new room word and look at its first day again: a kept day lays its
   dungeons from today's files.

Deploy the game server before the pages.

## Rules and limits

- A pack never takes a graveyard, an Elite dungeon, or a dungeon of the Bay. Its cells hold more monsters than
  Daggerfall's, and an Elite dungeon stands three for each.
- The curated blocks (`Delve-II.md`) never stand in a pack's dungeon.
- Offline, no dungeon rerolls, so no pack is drawn but on the bench.
- A pack's rooms weigh more than Daggerfall's: about thirty times the triangles at the budget's end. The game server
  holds each room's walls in memory.
- A pack changes no settlement and no building.
- A model that moves at an entrance has no walls. In Daggerfall Unity it has.

## Daggerfall Unity

Daggerfall Unity has no such thing. There the same cells travel in a `.dfmod`, and the scripts the editor writes beside
them do what `pack` does here. The steps, their order and the switch are the same in both.

## Code and tests

- `src/world/dungeonPacks/` - the format, the numbers, the blocks, the draw, the land and the animation
- `src/scenes/dungeonPacksPage.js`, `src/scenes/dungeonPackStand.js`, `src/scenes/dungeonPackAir.js`,
  `src/scenes/dungeonPackMovers.js`, `src/scenes/dungeonPackBench.js`, `src/render/panoramaSky.js` - the page
- `game-server/src/dungeonPacks.js`, `game-server/src/levels.js` - the game server
- `test/world/dungeonpack_files.test.js` - the shipped pack opens whole, its objects and animations, and what a broken
  pack says
- `test/world/dungeonpack_draw.test.js` - which dungeons a pack takes, what it lays, the names, the land and the bench
- `test/server/gameserver_dungeonpacks.test.js` - the game server lays a pack's dungeon as the page does, and every
  random cell of a shipped pack is laid on some day
