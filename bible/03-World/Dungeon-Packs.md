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
  number, its room word, the first day it is drawn on and its names. It can name the zones of the land the pack is drawn
  in and the share of each, the cells it lends, who lives in its dungeons, and the blocks it never keeps. With no zones,
  a pack has its own file's share and provinces. A folder the list does not name is never opened by an online page.
- **Reading** (`packFormat.js`). A pack is checked whole before anything is laid from it. One that is not whole is said
  in the console, and its dungeons stay Daggerfall's.
- **The numbers** (`packNumbers.js`). Each pack has 1,000 block, model and picture numbers of its own, worked out from
  its number, 1 to 89. A model's places in the blocks are written as the pack's own items, and `packBlocks.js` gives
  them their numbers when it opens the pack.
- **The page** (`src/scenes/dungeonPacksPage.js`) reads `pack.json` and the blocks at boot. It fetches a model bundle, a
  picture, a song or a sky when a dungeon or an entrance that uses it is built. The game server
  (`game-server/src/dungeonPacks.js`) reads all but the pictures, songs and skies from disk, once a thread.
- **The draw** (`packDraw.js` `packDayOf`). A pack reads the day's roll and nothing else, so the account service knows
  nothing of packs. It hashes the roll's layout seed under a salt of its own. A pack takes the dungeon when its first
  day has come and the hash falls in the share of the zone the dungeon stands in (`tamrielBiomes.js`). The packs are
  asked by number, so a later pack only takes dungeons no earlier one took. A dungeon no pack takes stands exactly as
  before.
- **What a pack makes of it** (`packChoice`, `layPackDungeon`). It lays one of its whole dungeons or a random one, each
  as likely as each cell a random one can begin with. It puts one of its entrances over the dungeon and names it.
- **A random dungeon** (`packMix.js` `mixPackCells`) keeps the plan the day's roll laid: the same size and shape. Cells
  of the pack stand in place of some of its blocks, for every cell opens where Daggerfall's blocks do. The start is
  always one of the pack's. The inner cells its size asks for come first, from the start outward, and then the borders
  beside them. Each block after that becomes a cell of the pack by chance, one in three inside and one in four at the
  sides, while the budget holds it. No cell stands twice while another fits.
- **The budget** (`PACK_PART_OF_SIZE`) is the most monsters and triangles a dungeon's pack cells hold together. Only the
  fewest cells may go past it, and then the lightest is laid. Daggerfall's own blocks are not counted.
- **One cell in a regular dungeon** (`layLentCell`). A dungeon the pack could have taken and did not may hold one of its
  cells, never as its start. Its name, its entrance, its type and its enemies stay its own.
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

## The Dwemer ruins

- **Where** (`dwemerZones.js`): one dungeon in twenty in each of 21 zones, and none anywhere else. The zones are those
  of the provinces UESP names ruins in: all ten of Morrowind, five of Skyrim, four of Hammerfell and two of High Rock.
  Each zone has a rate of its own in the table, so one can be changed without the rest.
- **How much of one is Dwemer** (`PACK_PART_OF_SIZE`):

| Size | Fewest inner cells | Fewest border cells | Most monsters | Most triangles |
| --- | --- | --- | --- | --- |
| Small | 1 | 2 | 75 | 170,000 |
| Medium | 2 | 2 | 95 | 170,000 |
| Large | 2 | 3 | 110 | 220,000 |
| Huge | 4 | 4 | 150 | 300,000 |

- **The cells** (`dwemerCells.js`): a ledger of every cell and entrance and what each is for. A test holds it to the
  pack's files both ways. `tools/dwemerCensus.mjs` counts how often each one stands.
- **Who lives there** (`dwemerFoes.js`): automatons, golems, the dead and vermin, weak to strong. Where a cell of
  Daggerfall's rolls an enemy, it is drawn from this list, and so is who finds a player at rest. A group is only mixed
  with others of the list (`dungeonEnemies.js` `packFoesAllow`). Two of Daggerfall's blocks place people of their own,
  so a ruin never keeps them. The rolled dungeon type still sets the strength and the loot.
- **Far from a city** some enemies are turned into stronger creatures of the rolled type, as in any dungeon. None of
  them is a person.
- **The machines**: 19 of the cells have gears, wheels, presses, cranes, clocks or an orrery, 389 parts in all, and each
  part goes through an animation of its own. A valve that runs nothing but a machine stops it and starts it again. The
  valves of doors, lifts and the assembly line are Daggerfall's own actions. No part turns where a body walks or rides.
- **The rare cell**: one in fifty of the regular dungeons in those zones holds one. It can be any cell but a quest's.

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
  empty name is a random dungeon, by `&seed=` and `&size=`. With `&elite` it is an Elite one.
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
5. A Dwemer cell added, renamed or taken out is written in `dwemerCells.js`. Run `tools/dwemerCensus.mjs`: it says
   whether the new cell is ever laid, and whether every doorway still meets another.

Deploy the game server before the pages.

## Rules and limits

- A pack never takes a graveyard or a dungeon of the Bay.
- **An Elite dungeon** is taken, and lent a cell, as often as any other. It stands three monsters at each marker, and a
  huge one of the pack's two (`ELITE_COPIES_OF_SIZE`). A pack's cells hold more monsters than Daggerfall's, so that is as
  many as a huge Elite dungeon of Daggerfall's has. Its name starts with Elite.
- The curated blocks (`Delve-II.md`) never stand in a pack's dungeon.
- Offline, no dungeon rerolls, so no pack is drawn but on the bench.
- A pack's rooms weigh more than Daggerfall's. Half of the huge Dwemer ruins pass 222 monsters and 304,000 triangles,
  Daggerfall's cells among them. Monster packs then grow with the player's level (`src/systems/packGrowth.js`). The game
  server holds each room's walls in memory.
- Every moving part is stood again each frame, on the page and on the game server. A Dwemer ruin has about 40
  of them, and the most in 102 ruins laid was 104. A frame of them took 0.3 to 0.9 ms, and 2.2 ms at most, on a desktop
  computer.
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
- `test/world/dungeonpack_draw.test.js` - which dungeons a pack takes or lends a cell, the names, the land and the bench
- `test/world/dungeonpack_mix.test.js` - how a pack's cells stand among Daggerfall's
- `test/world/dwemer_dungeons.test.js` - the ledger, the zones and their rates, the fewest cells, who lives there, and
  with the game's files every doorway
- `tools/dwemerCensus.mjs` - how often each Dwemer cell stands, and what the dungeons weigh
- `test/server/gameserver_dungeonpacks.test.js` - the game server lays a pack's dungeon as the page does, and every
  random cell of a shipped pack is laid on some day
