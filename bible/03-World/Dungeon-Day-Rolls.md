# The Day's Dungeons

Online, the dungeons the world makes past the Iliac Bay change each UTC day. A lair keeps its site. Its kind, dungeon
type, size, plan, name and the ground at its door can be different each day. A spawned dungeon keeps its pixel. Its
template, its size and whether it is Elite can be different each day. The account service draws one roll for each
dungeon each day. Every page and the game server lay the dungeon from that roll with their own game files. Offline,
a lair keeps its map id's own layout.

## How it works

- **The roll** (`src/world/dungeon/dungeonDayRoll.js`). A lair's roll is its kind (labyrinth, keep, ruin or graveyard),
  its dungeon type, its size (small, medium or full) and two seeds, one for its plan and one for its name. A spawned
  dungeon's roll is Elite or not, a size and a plan seed. A roll holds only numbers and size names, so the account
  service draws and checks it with no game files. Whether a lair stands on its cell is never rolled
  (`src/world/tamrielDungeons.js` `lairStandsAt`).
- **The service** (`server-account/src/dungeonDays.js`, `POST /v1/dungeons/days`). A page asks for at most
  `DAY_ROLLS_ASK_MAX` (64) dungeons at once. The first ask of a UTC day draws a dungeon's roll and keeps it in
  `dungeon_days`. Each later ask that day reads the same row. An account draws new rolls at most
  `DUNGEON_ROLL_ASKS_MAX` (120) times an hour. A row is kept `DUNGEON_DAYS_KEEP` (30) days, and the hourly
  `crew-signs` job deletes older rows.
- **The odds** are staff's: the realm setting `dungeons` on the Settings tab (`11-Multiplayer/Staff-Page.md`),
  checked by `dayOddsOf`. Unset, a day is drawn by `DEFAULT_DAY_ODDS`: the Bay's own mix of lair kinds and dungeon types
  (`BAY_LAIR_MIX`), the online world's sizes, and one Elite spawned dungeon in four. A change applies to the dungeons
  not drawn yet that day.
- **Laying a lair** (`src/world/tamrielDungeons.js` `lairOfDayRoll`). The plan seed picks a template of the roll's kind
  and dungeon type, which gives the ground at the door and the foes' table. A small lair has one interior block, a
  medium lair two, a full lair as many as its template (`LAIR_INTERIOR_OF_SIZE`). `lairLayout` lays the plan on the plan
  seed and `lairName` names the lair on the name seed. A roll that no template lays leaves the map id's own layout. The
  online size draw never shrinks a lair laid from a roll (`src/world/smallerDungeons.js` `dungeonSizeFor`).
- **Laying a spawn** (`src/world/dungeon/spawnOfDay.js` `spawnCloneOn`). The layout seed picks a template among the
  spawns' templates, and the roll says whether the spawn is Elite. A small or medium spawn is laid as the Bay's own
  small and medium dungeons are, but on the layout seed (`blocksAtSizeOn`). A full spawn keeps its template's blocks.
  Which pixels stand a spawn, and each spawn's clocks, are the world's as before (`src/world/spawnedDungeons.js`).
  With no roll, a spawn is the world's own clone of its pixel. The online size draw never shrinks a spawn laid from a
  roll.
- **The page's book** (`src/net/dungeonDayBook.js` `createDungeonDayBook`), online only. It gathers asks for 250 ms,
  keeps today's rolls, and turns its day at its own moment in the ten minutes past midnight (`src/net/dayTurn.js`), or
  at once when the service answers a later day. After a failed ask it waits a minute. Until a roll comes, a dungeon
  stands on its map id's own layout.
- **The world's wiring** (`src/scenes/dungeonDayHost.js` `createDungeonDayHost`). Each time the player comes into
  another 8-pixel cell, the page asks for the lairs within two cells. In the same ask it names the spawns in that cell
  and the cells beside it (`SPAWN_ROLLS_REACH`), on land past the Bay (`src/scenes/spawnGroundHost.js`
  `spawnIdsNear`). A roll that comes or moves builds its dungeon's pixel again, and a spawn stood on another roll is
  laid again (`src/scenes/spawnStandHost.js`). At a dungeon's door the page waits up to 4 s for the roll, then enters
  the dungeon as the roll lays it.
- **What keeps a roll.** The book holds a roll for each holder: the dungeon the player is in, a loaded save, and each
  running quest. A held roll stays in force over the day's turn until its last holder lets go. A save records the roll
  in its dungeon record (`dayRoll`), and the load holds it until the player is out of that dungeon, or for a minute if
  the load does not go in. A quest's dungeon site records the roll its markers were chosen on
  (`src/systems/quest/place.js` `pastBaySite`), and the quest holds it while the site stands. A held null roll is the
  map id's own layout.
- **The day's room** (`src/net/instanceRoom.js` `dungeonDayTag`). A lair or a spawn laid from a roll is a room of its
  own each day: its key carries `.d<day>` after its size and curated tags, and before an instance's tag. A dungeon on
  its map id's own layout has no day tag. The day is no layout tag: the place is still `dungeon:m<id>` (`instancePlaceOf`). The held
  map (`automapKeyOf`, `@<day>`), the remains (`remainsWholeAt`), the instance door's site and a party ping's place are
  each day's own. The room's memory and its Delve are the room's, so they are each day's too.
- **The game server** (`game-server/src/dayRollReads.js`). The relay gives each day's room of a lair or a spawn past
  the Bay to the game server (`server/src/gsDungeons.js` `gsDungeonRoom`), and no Bay dungeon's. Before it builds the
  room, the server reads that day's roll at `POST /v1/gs/dungeon-day`, signed with `GS_GRANT_KEY`
  (`src/net/gsDayRollLaw.js`). The door reads a roll a page drew and never draws one. Each thread keeps up to
  `READS_KEPT_MAX` (4096) rolls and lays the dungeon from the roll as the page does (`lairLocationOn`,
  `spawnCloneOn`). After a failed read, the room runs no layout foes until it empties and is built again. With no grant key, the server builds no
  day's room and says so once.
- **Deploy order.** Deploy the relay (`world401`) before the pages. An older relay takes a day's room for no world
  room.
- **Limits.** A staff teleport to a player in a day's room lays the dungeon from the staff member's own book, which
  can be another day just after midnight. Party members can hold different days for a short time after midnight. The
  Overworld shows a far spawn not asked for yet as its map id's own clone. A spawn's clocks are its pixel's, so a spawn
  that died stays gone over the day's turn until it stands again.

## Rules

- The account service rolls and every client builds. The game server keeps its game files and runs every foe (the
  owner).
- Every part of a dungeon rerolls except where it stands (the owner).
- Lairs, spawned dungeons and Elite dungeons past the Bay reroll. The Bay's own dungeons, castles, abysses and Super
  dungeons do not (the owner).
- A day is an epoch: each day has rows of its own, and no table is emptied (the owner).
- A rolled plan has no forced quest block (the owner).

## Daggerfall Unity

A DFU dungeon is its MAPS.BSA row's blocks, and it never changes (`DaggerfallDungeon`). Departures: the lairs and
spawned dungeons past the Bay are the port's own, and online they are drawn again each day.

## Code and tests

- `src/world/dungeon/dungeonDayRoll.js`, `src/world/tamrielDungeons.js` `lairOfDayRoll` - the roll and its lair
- `src/world/dungeon/spawnOfDay.js`, `src/world/smallerDungeons.js` `blocksAtSizeOn` - a spawn laid from its roll
- `server-account/src/dungeonDays.js`, `server-account/migrations/0238_dungeon_days.sql` - the service's rows
- `src/net/dungeonDayBook.js`, `src/scenes/dungeonDayHost.js` - the page
- `src/net/gsDayRollLaw.js`, `src/net/gsSignedAsk.js`, `game-server/src/dayRollReads.js` - the game server's read
- `tools/dungeonDayCensus.mjs` - every kind, dungeon type and size laid from rolls and walked, with an exit code
- `test/world/dungeonDayRoll.test.js`, `test/server/dungeondays.test.js`, `test/net/dungeondaybook.test.js`,
  `test/scenes/dungeondayhost.test.js`, `test/tesa8_lairs.test.js` - the roll, the service, the book, the wiring and
  the laid lair
- `test/net/dayrooms.test.js`, `test/server/gsdayroll.test.js`, `test/server/gameserver_lairs.test.js` - the day's
  room, the game server's read and the lair it builds from the roll
- `test/world/spawnofday.test.js`, `test/server/gameserver_spawndays.test.js` - a spawn laid from its roll on the page
  and on the game server
