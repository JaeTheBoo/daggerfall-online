# The Day's Dungeons

Online, the dungeons the world makes past the Iliac Bay change each UTC day. A lair keeps its site. Its kind, dungeon
type, size, plan, name and the ground at its door can be different each day. A spawned dungeon keeps its pixel. Its
dungeon type, size, plan, name and whether it is Elite can be different each day. Each of them also holds more or less
treasure on some days. The account service draws one roll for each dungeon each day. Every page and the game server lay
the dungeon from that roll with their own game files. Offline, a lair keeps its map id's own layout, and no spawned
dungeon stands.

## How it works

- **The roll** (`src/world/dungeon/dungeonDayRoll.js`). A lair's roll is its kind (labyrinth, keep, ruin or graveyard),
  its dungeon type, its size (small, medium, full or huge), its richness (poor, normal or rich) and two seeds, one for
  its plan and one for its name. A spawned dungeon's roll is Elite or not, a size, a richness and a plan seed. A roll
  holds only numbers and names, so the account service draws and checks it with no game files. Whether a lair stands on
  its cell is never rolled (`src/world/tamrielDungeons.js` `lairStandsAt`).
- **The service** (`server-account/src/dungeonDays.js`, `POST /v1/dungeons/days`). The first ask of a UTC day keeps
  one row in `dungeon_days`: 32 random bytes, the day's secret, and the odds in force. Each dungeon's roll is drawn from
  an HMAC of its map id under that secret (`rollOn`). So the row holds the whole world's day, and nothing is written
  for a dungeon. About 1.25 million spawned dungeons stand past the Bay, and a journey of 300 pixels passes 2,500 of
  them. A roll a player is told says nothing of another dungeon's roll.
- **A kept day** is never changed or deleted, because a quest may stand on it and the game server lays its room again.
  A change to what a roll draws, or in what order, must leave the old days' way in place. A test holds one day's rolls
  to their exact values.
- **The asks.** A page asks for at most `DAY_ROLLS_ASK_MAX` (256) dungeons at once, so one ask covers the ground round a
  player. An account may ask `DUNGEON_DAY_ASKS_MAX` (1,200) times an hour, counted in each account process's memory.
  The fastest journey crosses about 650 cells in an hour, an ask each.
- **The odds** are staff's: the realm setting `dungeons` on the Settings tab (`11-Multiplayer/Staff-Page.md`), checked
  by `dayOddsOf`. Unset, a day is drawn by `DEFAULT_DAY_ODDS`: the Bay's own mix of lair kinds and dungeon types
  (`BAY_LAIR_MIX`), the online world's sizes with one dungeon in 25 huge, as many poor dungeons as rich, and one Elite
  spawned dungeon in four. A change starts with the next UTC day, as a day drawn keeps its odds.
- **Laying a lair** (`src/world/tamrielDungeons.js` `lairOfDayRoll`). The plan seed picks a template of the roll's kind
  and dungeon type, which gives the ground at the door and the foes' table. `planOfDayRoll` lays the plan and `lairName`
  names the lair on the name seed. A roll that no template lays leaves the map id's own layout. The online size draw
  never shrinks a lair laid from a roll (`src/world/smallerDungeons.js` `dungeonSizeFor`).
- **The plan** (`planOfDayRoll`), a lair's and a spawned dungeon's alike. `lairLayout` grows the interior blocks from
  the starting block on the plan seed. It draws them from all the blocks Daggerfall has for that dungeon type, and
  closes each open side with a border block. A small dungeon has one interior block, a medium one two
  (`LAIR_INTERIOR_OF_SIZE`), and a full one as many as its template.
- **The huge size** has six to eight interior blocks (`HUGE_INTERIOR_BLOCKS`), and about 15 to 25 blocks in all. No Bay
  dungeon outside the main quest has more than four. The count comes off the plan seed. A cemetery has few blocks in all
  its pool, so a huge one keeps its template's one interior block. The sign at the door says Huge
  (`src/world/dungeon/dungeonLabel.js`). It says Large for a full dungeon.
- **Laying a spawn** (`src/world/dungeon/spawnOfDay.js` `spawnCloneOn`). The plan seed picks a template among the
  spawns' templates, which gives the kind, the dungeon type and the ground at the door. The roll says whether the
  spawn is Elite. `lairName` names it as it names a lair, so it does not keep its template's name. The pools are the
  spawns' own templates' blocks, gathered as a lair's are. Which pixels stand a spawn, and each spawn's clocks, are
  the world's as before (`src/world/spawnedDungeons.js`). The online size draw never shrinks a spawn laid from a roll.
- **A dungeon pack** (`Dungeon-Packs.md`) may take a rolled lair or spawn. It lays cells of its own among the plan's, an
  entrance and a name of its own. It may also lend one cell to a dungeon that stays as it is. It reads the same roll, so
  the service draws and keeps nothing more.
- **A spawn's own roll** (`src/world/dungeon/spawnOfDay.js` `ownSpawnEntryOf`). Until a day's roll comes, or when none
  does, a spawn stands on a roll worked out from its pixel. It is Elite as the pixel is, at the size the online world
  draws for its id, with normal treasure. It is kept under `OWN_ROLL_DAY`, day 1 of the clock, which the service never
  draws. So its room is `.d1`, and the game server works the roll out itself and asks nobody. A spawn held on a null
  roll is a clone of a Bay dungeon, under that dungeon's name and in the room with no day tag. Only a record from before
  the rolls holds one, as its markers, remains or anchor lie in that clone.
- **Richness** (`src/world/dungeon/dungeonRichness.js`). The treasure piles of a poor dungeon hold half of a normal
  dungeon's, and a rich one's hold half as much again (`RICHNESS_LOOT`). It moves how many pieces a pile rolls and its
  gold, with an Elite dungeon's own share on top. It moves no foe's body and no piece's rarity. The page and the game
  server read it in the one pile roll (`src/scenes/roomBaseRoll.js` `rollPileLoot`). On the default odds, a day's piles
  hold as much on the whole as if no dungeon were poor or rich. No sign tells a player how rich a dungeon is.
- **The enemies** are no part of this roll. It fixes the layout and the foes' table for everyone, and each player's
  copy of the dungeon draws its own enemies from them for the day (`11-Multiplayer/Instances.md`, Its enemies).
- **The page's book** (`src/net/dungeonDayBook.js` `createDungeonDayBook`), online only. It gathers asks for 250 ms,
  keeps today's rolls, and turns its day at its own moment in the ten minutes past midnight (`src/net/dayTurn.js`), or
  at once when the service answers a later day. After a failed ask it waits a minute. Until a roll comes, a lair
  stands on its map id's own layout and a spawn on its own roll.
- **The world's wiring** (`src/scenes/dungeonDayHost.js` `createDungeonDayHost`). Each time the player comes into
  another 8-pixel cell, the page asks for the lairs within two cells. In the same ask it names the spawns in that cell
  and the cells beside it (`SPAWN_ROLLS_REACH`), on land past the Bay (`src/scenes/spawnGroundHost.js`
  `spawnIdsNear`). A roll that comes or moves builds its dungeon's pixel again, and a spawn stood on another roll is
  laid again (`src/scenes/spawnStandHost.js`). At a dungeon's door the page waits up to 4 s for the roll, then enters
  the dungeon as the roll lays it. The entered dungeon's roll is held from the door on, also while the dungeon still
  builds.
- **The names on the map.** The host also asks for the roll of every lair the player has found, each time one more is
  found (`askFound`). So the held map, its Find box and the Overworld name a far lair as it stands today. The store of
  found places keeps the name each was found under, which the map reads only for a lair that no longer stands. The
  world's registry keeps a lair's row after its roll moves, so `rowAt` (`src/scenes/tamrielPlacesHost.js`) reads the
  roll in force.
- **What keeps a roll.** The book holds a roll for each holder: the dungeon the player is in, a loaded save or a
  Recall, each running quest, and the remains of each of the family's fallen. A held roll stays in force over the day's
  turn until its last holder lets go. Where two holders keep different rolls, the first holder's is in force. A held
  null roll is the map id's own layout. A record that kept no roll holds that layout, as it was made on it.
- **A quest** holds the roll its markers were chosen on, which its dungeon site records (`src/systems/quest/place.js`
  `pastBaySite`), from its start until it ends or is set aside. It holds the roll also when it has put nothing in the
  dungeon yet, so the dungeon keeps the name the quest gives it. **The fallen** (`06-Systems/Legacy-Arc.md`) hold the
  roll of the dungeon they fell in, which their death records (`place.dungeon.dayRoll`), until an heir takes the
  remains (`remainsDayRolls`). So an heir finds them on a later day, with the things that lie with them.
- **A save** records the roll in its dungeon record (`dayRoll`). The load holds it until the player is out of that
  dungeon, or for a minute if the load does not go in.
- **A Recall's anchor** records the roll too (`src/systems/teleportAnchor.js`). The Recall holds it the same way, so it
  comes into the layout the anchor was set in. Another day's layout on the same pixel is another interior
  (`isSameInterior`). Where a quest or the fallen hold the dungeon on another layout, the Recall stands the player at
  the entrance.
- **The day's room** (`src/net/instanceRoom.js` `dungeonDayTag`). A lair or a spawn laid from a roll is a room of its
  own each day: its key carries `.d<day>` after its size and curated tags, and before an instance's tag. A dungeon on
  its map id's own layout has no day tag, and a spawn on its own roll has `.d1`. The day is no layout tag: the place
  is still `dungeon:m<id>` (`instancePlaceOf`). The held map (`automapKeyOf`, `@<day>`), the remains
  (`remainsWholeAt`), the instance door's site and a party ping's place are each day's own. The room's memory and its
  Delve are the room's, so they are each day's too.
- **The game server** (`game-server/src/dayRollReads.js`). The relay gives each day's room of a lair or a spawn past
  the Bay to the game server (`server/src/gsDungeons.js` `gsDungeonRoom`), and no Bay dungeon's. Before it builds the
  room, the server reads that day's roll at `POST /v1/gs/dungeon-day`, signed with `GS_GRANT_KEY`
  (`src/net/gsDayRollLaw.js`). The door reads a day a page's ask drew and never draws one. Each thread keeps up to
  `READS_KEPT_MAX` (4096) rolls and lays the dungeon from the roll as the page does (`lairLocationOn`,
  `spawnCloneOn`). After a failed read, the room runs no layout foes until it empties and is built again. With no
  grant key, the server builds no day's room and says so once. The judge reads the same roll for a Delve vault won in
  a day's room, so the vault holds the pile of that day's dungeon (`game-server/src/vaultDayRoll.js`).
- **Deploy order.** Deploy the relay (`world404`) and the game server before the pages. An older relay takes a day's
  room for no world room. An older game server lays no foes in a spawn's own room.
- **Limits.** A staff teleport to a player in a day's room lays the dungeon from the staff member's own book, which can
  be another day just after midnight. Party members can hold different days for a short time after midnight. A quest is
  shared with its roll, but the remains and an anchor are one player's: a party member enters the day's own layout. The
  Overworld shows a far spawn not asked for yet as its own roll lays it. A spawn's clocks are its pixel's, so a spawn
  that died stays gone over the day's turn until it stands again. The service answers any dungeon's roll to a signed-in
  account, so a player with a client of their own can look for the day's rich ones.

## Rules

- The account service rolls and every client builds. The game server keeps its game files and runs every foe (the
  owner).
- Every part of a dungeon rerolls except where it stands (the owner).
- Lairs, spawned dungeons and Elite dungeons past the Bay reroll. The Bay's own dungeons, castles, abysses and Super
  dungeons do not (the owner).
- A day is an epoch: each day has a row of its own, and no table is emptied (the owner).
- A rolled plan has no forced quest block (the owner).

## Daggerfall Unity

A DFU dungeon is its MAPS.BSA row's blocks, and it never changes (`DaggerfallDungeon`). Departures: the lairs and
spawned dungeons past the Bay are the port's own, and online they are drawn again each day.

## Code and tests

- `src/world/dungeon/dungeonDayRoll.js`, `src/world/tamrielDungeons.js` `lairOfDayRoll`, `planOfDayRoll` - the roll,
  its lair and its plan
- `src/world/dungeon/spawnOfDay.js`, `src/world/dungeon/dungeonRichness.js` - a spawn laid from its roll, and what the
  piles hold
- `server-account/src/dungeonDays.js`, `server-account/migrations/0238_dungeon_days.sql` - the service's day
- `src/net/dungeonDayBook.js`, `src/scenes/dungeonDayHost.js` - the page, and what keeps a roll there
- `src/net/gsDayRollLaw.js`, `src/net/gsSignedAsk.js`, `game-server/src/dayRollReads.js` - the game server's read
- `game-server/src/dungeonRoomRoll.js` - the roll a dungeon room is laid from, read off its key
- `tools/dungeonDayCensus.mjs` - every kind, dungeon type and size, and the spawned dungeons, laid from rolls and
  walked, with an exit code
- `test/world/dungeonDayRoll.test.js`, `test/server/dungeondays.test.js`, `test/net/dungeondaybook.test.js`,
  `test/scenes/dungeondayhost.test.js`, `test/tesa8_lairs.test.js` - the roll, the service, the book, the wiring and
  the laid lair
- `test/net/dayrooms.test.js`, `test/server/gsdayroll.test.js`, `test/server/gameserver_lairs.test.js` - the day's
  room, the game server's read and the lair it builds from the roll
- `test/scenes/recallday.test.js` - a Recall into another day's layout
- `test/server/delve_vault_dayroll.test.js` - a Delve vault past the Bay holds its day's dungeon's pile
- `test/world/spawnofday.test.js`, `test/server/gameserver_spawndays.test.js` - a spawn laid from its roll on the page
  and on the game server
- `test/world/dungeonrichness.test.js`, `test/world/tier1_dungeontiers.test.js` - the piles and the sign
