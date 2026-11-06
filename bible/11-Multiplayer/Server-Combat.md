# Server Combat

How the game server runs a dungeon's foes and judges the blows on them and by them. It runs only when the server
starts with `GS_FOES=1` and the player joins with `?gs=` on the page. Without that, a dungeon's foes run as
`Multiplayer.md` says: the room's host steps them and every other client stands them as puppets.

The server stands the foes and steps their AI on its own walls. It rolls each melee blow a player claims on them,
and each melee blow a foe swings at the seat it hunts. It also stands the encounter that breaks a player's rest.
Arrows, spells and loot are still the clients' work (Open, below).

## How it works

**The roster.** When the first seat is welcomed into a dungeon room, `game-server/src/foes.js` `RoomFoes.stand`
reads the layout's markers with the client's own `collectDungeonEnemies` (`src/characters/dungeonEnemies.js`),
at that seat's level. Each record is built as the client's dungeon build builds it: the kind's basics row, its
gender, its capsule height from its picture's header, its stand on the floor (`floorLanding`) or in the air for a
flyer (`flyerStandFeet`), its career, its entity (`makeEnemyEntity`) and its kit (`equipEnemy`): a class foe's
weapon, armour and poison, on the server's own dice. A record the client stands no foe for is
skipped on both sides, so index `i` names the same foe on every machine. The facing is `layoutFoeYawDeg`, one
function both sides call.

**The mods.** Every online client installs Daggerfall Enemy Expansion at its boot, and the online lane forces it
on with Meaner Monsters, so MUDEX loads beside it. `game-server/src/mods.js` `installRoomMods` makes the same
install at the lane's switches, once a thread, when a room's foes are first made. The roster and a rest's roll
then read the expansion's encounter tables, picked for each dungeon as the client picks them. Each foe takes the
client's rows, careers, combat hooks, forced gender and kit. The expansion's foes are drawn from the port's own
art, which has no TEXTURE file. `foeTexture` sizes such a foe by the stand-in the client draws it with, its idle
picture measured from the file's header or from the classic record it is rebuilt from.

**The tick.** Every room tick (`game-server/src/rooms.js` `Room.step`), each seat's movement is replayed first,
then the foes step, then the doors. Each live foe hunts one seat: the one that struck it in the last
`STRUCK_BY_MS`, else the nearest. It keeps the seat it hunts unless another stands `TARGET_SWITCH_M` nearer. It
steps on the client's own `EnemyAI` and `EnemyAttack` with no senses object, so it finds a body by sight or by
hearing. A room with no placed body holds its foes still.

**The brain's clock and boards.** The tactics brain reads one clock (`src/ai/tacticsClock.js`). One `RoomTable`
runs a thread, so its `step` ticks that clock once a tick, before any room, by the tick's own step capped by
`foeFrameDt`. A server foe's target always reads as the local player, so `RoomFoes.step` runs each foe's brain
inside `withTacticsScope` (`src/ai/tactics.js`) for the seat it hunts. Each seat then has its own
`TACT.MELEE_TOKENS`, as each player has on a client host, and no room shares a board with another. A foe that
turns to another seat, loses its seat or dies gives back its place on the old seat's board at once. Its brain
still steps, so a token left there would never go stale.

**The cost.** Measured on the dev machine with one body in the room: the cemetery (`dungeon:m131233`, 16 foes)
costs about 0.12 ms a tick at p50 and 0.7 ms at p99. The castle (`dungeon:m9570447`, 103 foes) costs about
0.25 ms and 2 ms. Each foe's sprite machine (A foe's blow, below) adds about a tenth to a tick. A full foes
frame for the castle is about 10 KB, and it goes every `FOES_FULL_MS`.

## A melee blow

A client sends `{ t: 'hit', i, kind }` for each layout foe its swing connects with. The server reads it with
`src/net/gsWire.js` `readGsHit`; a malformed one closes the socket with 4002. `RoomFoes.hit` then judges it:

- **The seat's rate.** A seat lands at most `HIT_HZ_MAX` blows a second on the room's foes, as the relay holds
  a peer's blows.
- **The reach.** The foe must stand within `WEAPON_REACH` plus `MELEE_SLACK_M` across the ground of the body the
  server believes, and within `MELEE_UP_M` in height. The test is made against the foe's place now and at each of
  its last `TRAIL_TICKS` ticks, since a client strikes the puppet it sees, which trails the server's foe.
- **The line.** A ray at chest height from the body to that place must meet no wall.
- **The swing.** A seat banks at most `SWING_BANK` swings against one foe, one for each hand, refilled one every
  `SWING_FLOOR_S`: the quickest swing the shared weapon machine allows.

A blow that passes is rolled with `calculateAttackDamage` (`src/combat/formulas.js`) from the seat's own sheet
and its right hand's weapon. The sheet comes from the character's record on the account service
(`game-server/src/character.js` `recordStats`). The client's own number is not used for a melee blow.

## A landed blow and a kill

A landed blow turns the foe on the striker (`makeEnemyHostileToAttacker`). If the foe stood passive, every foe in
the room turns hostile with it (`makeEnemiesHostile`, `src/scenes/hostCombat.js`). Damage comes off its health,
and the striker is counted as one of the players fighting the foe (`noteFighter`). At zero it dies, and its record
names the killer's relay id in `v` for `KILLED_BY_MS`, as the client host's record does. The killer's client then
credits the kill and stands the corpse as it does for any room host's foe.

An arrow's or a spell's blow carries the client's number in `dmg`, held to `GS_HIT_DMG_MAX`. The server does not
judge those yet. Any other kind is refused.

## The seat's relay id

The hello's `id` names the seat in the foes stream: in a foe's `g` and in a kill's `v`. The identity token does
not carry the relay id, so the id is the client's word on a socket its token proved. A room worker gets it with the
rest of the hello, and the token's level with the rest of the token (`game-server/src/pool.js`).

The seat follows the online session's id. When that id is no longer the one the hello named,
`src/scenes/gsShadowHost.js` sends an `id` frame on the same socket, with no new hello or token.
`game-server/src/seats.js` `renewRid` takes it, so the foes go on hunting the same seat, and the next frame names
the new id in `g`. A kill names its killer's current id in `v`, as the foe holds the seat, not its id. A malformed
id closes the socket with 4002. An id another seat of the room answers to is refused, and the seat keeps its own.

## A respawn

Once each `RESPAWN_SWEEP_S`, the tick sweeps the room's dead foes with the sweep a client host runs
(`src/systems/dungeon/dungeonRespawn.js` `sweepRespawns`). A foe that fell `respawnMs` ago or longer is built again
from its layout record by the roster's own build: a new entity at full health on its marker, with its layout's
hostility, the room's level and its own gender. One sweep starts at most `RESPAWN_BURST` rebuilds, so a room cleared
at once comes back over a few seconds.

`respawnMs` is `dungeonRespawnMsAt` of the room's location, the time a client host gives the same dungeon. The
server's rooms are MAPS.BSA dungeons, never the zone's, so it is a regular or an elite dungeon's time. The clock is
the tick's.

The new foe has no killer, no trail and no record sent, so the next frame says its index is alive. A client
rebuilds its puppet on that record, as it does for a room host's respawn (`applyFoeRecord`).

## A rest's encounter

A player who rests in a dungeon rolls the rest's encounter on its own client, as DFU's `IntermittentEnemySpawn`
does. Offline it stands the foe itself. In a relay room the room's host stands it, and a joiner asks the host for
it in an act frame (`rs`). While the server runs the foes, the client sends the same ask up the server's socket
as a `rest` frame. Its rest breaks once, at the next hour's check, when the socket takes the frame.

`src/net/gsWire.js` `readGsRest` reads the ask with `readRestAsk`, the reader the room's host uses. A malformed
ask closes the socket with 4002. The reader holds the species only to a foe's kind, so a species no table gives
is refused, not closed. `game-server/src/restEncounters.js` then judges the ask, with the host's meter and search
from `src/systems/dungeon/roomEncounters.js`, the one module both sides import:

- **The layout.** The room's layout foes stand (`laidOut`), so a full frame never counts a layout of none.
- **The body.** The seat has a placed body, and the ask's feet stand within `ASK_FEET_SLACK_M` of it.
- **The band.** The band and the sight test are the dungeon arm's own (`SPAWNER_ARMS.dungeonRest`): 8 to 20 m,
  any bearing.
- **The species.** The ask's species is on the dungeon's own encounter table, as the client's mods picked it for
  this dungeon (`encounterTable` with `dungeonPlace`).
- **The room.** Fewer than `SHARED_FOES_MAX` of the room's encounters are held: standing, being built, or dead
  with no frame yet to tell it.
- **The asker.** Fewer than `ASKER_STANDING_MAX` (2) of the account's own are held. A rest breaks at its first
  encounter, so an honest player has one standing, and a second lets one who ran from it rest again.
- **The gap.** One ask a `REST_ASK_GAP_MS` for each account (`restAskDue`). A refused ask spends no gap.

A refused ask is counted for the seat's leave line, as a refused blow is, and logged once a gap.

The server does not stand the species the client sent. It rolls its own with `chooseRandomEnemy`
(`src/systems/encounters.js`) on the dungeon's own table, at the seat's level: the record's, else the token's.
That is the roll the player's own rest makes. The client's `t` only has to be a species the table gives.

The server reads no spot from the client. It searches round the body it believes with the host's search
(`encounterSpotIn`: `PlaceFoeFreely`), so the spot's height and the back faces it passes are an honest search's.
A client asks only once its own search found a spot, so one is there, and the server makes up to
`REST_SEARCH_TRIES` tries. It takes no spot inside a fire's ward. The server lays out the dungeon's fires with
the fire law on its own walls (`dungeonFirePlan`), with the inputs the host reads, so it wards the fires every
client stands. Where no spot holds, nothing stands.

The foe is built by the roster's own build at the room's level, as a room host builds an asked encounter at its
own. It faces the asker and is numbered from 1, as a room host numbers its shared encounters. It hunts, swings,
takes blows and dies as a layout foe does. A dead one never stands again.

The encounters ride the foes frame's `x`, as a room host's shared ones do: the standing first, then the newest
bodies, at most `SHARED_FOES_MAX`. Past that the room forgets the body that died first, once a frame has told its
death. A full frame lists every encounter with `xf` set to `XF_WHOLE`. Once the room has forgotten a body, its
full frames set `XF_STANDING`: they list every standing one, and a client keeps the bodies it holds. A client
stands each as a shared encounter's puppet (`applySharedRecords`). A blow on one goes to the server as a `hit`
with `xs` set, and its blow at a seat comes down as a `harm` with `xs` set.

## A foe's blow

Each foe carries the client's sprite machine, `MobileUnit` (`src/characters/mobile/mobileUnit.js`). Every tick it
steps with the inputs the client's dungeon gives a foe's sprite: walking, the swing, a hurt and a held blow. Its
damage frame is the moment a melee blow lands, as on the client. Its shaft frame is dropped, because arrows stay
the clients' work.

At the damage frame, `RoomFoes.blow` judges the blow against the seat the foe hunts:

- **The reach.** `foeMeleeReaches` (`src/scenes/hostCombat.js`) on the body the server believes. It is the rule
  the client's dungeon asks of its own player: in sight, and within 0.25 m, or within the melee distance and the
  hit yaw.
- **The roll.** `calculateAttackDamage` from the foe's entity on the seat's sheet, with the weapon
  `chooseEnemyWeapon` picks. A seat with no sheet yet is rolled on the stock one.
- **The weight.** `partyFoeHits` by the players fighting the foe. The fighters are the seats that landed a blow on
  the foe in the last `PARTY_FIGHT_WINDOW_MS`.

The struck seat alone gets a `harm` frame. A swing that does not reach is a miss, with `far` set.

Each blow is the classic swing. The brain winds up a telegraphed blow only at the player its host notes
(`noteLocalPlayer`, `src/ai/tactics.js`), and the server notes none. `RoomFoes.blow` answers a landed wind-up's
verdict and weighs it by `blowScaled` (`src/ai/foeBlows.js`), but no wind-up comes (Open).

## The wire

The frames go over the game server's own socket. The relay carries none of them.

| Frame | Way | What it says |
|---|---|---|
| `hello` | up | adds `id`, the player's relay id, so a foe's target names this seat. |
| `welcome` | down | adds `foes: true` when the server runs this room's foes. |
| `foes` | down | the room host's foes frame (`n`, `k`, `f`, `tm`, and `lc` when full), keyed `dungeon:<locationId>`. `x` carries the rest encounters, and a full frame sets `xf`: `XF_WHOLE`, or `XF_STANDING` once the room has forgotten a body. Every `GS_FOES_MS` while something changed; a full one after a join and every `FOES_FULL_MS`. |
| `hit` | up | `i` the layout foe, `kind` melee, arrow or spell, `dmg` for an arrow or a spell. With `xs` 1, `i` is a rest encounter's number. |
| `rest` | up | `rs`, a rest's ask as the act frame carries it: `t` the species, `lo` and `hi` the band, `v` the sight test, `f` the feet, `y` the yaw and `s` the spot the asker's placement found, which the server does not read. |
| `id` | up | `id`, the player's relay id, when it is no longer the one the hello named. The seat answers to it from then on. |
| `harm` | down | to the struck seat alone: `i` the foe, `dmg` the damage it dealt (0 a miss), `far` 1 when the swing did not reach, `mh` each monster hit that set off its rider (at most `GS_HARM_HITS_MAX`), `pt` the poison its blade dosed, `bp` the body part it struck. `xs` 1 when the foe is a rest encounter. |

Each record is one the relay's `validFoeRecord` takes. Its `g` is the relay id of the seat the foe hunts, or
empty. A foe's maximum health rides `k` once, and again on each full frame. The client reads a `harm` frame with
`readGsHarm`, which holds `dmg` and each hit to `GS_HIT_DMG_MAX`, `pt` to the poisons the relay's hits carry, and
`bp` to the body's parts (`NUMBER_BODY_PARTS`). A frame with no `bp` reads as -1, no part.

## How the client shows it

`src/scenes/gsFoesHost.js` is wired by `src/scenes/gsShadowHost.js`, so no host grows. While the welcome says
`foes`:

- The dungeon never steps its own layout foes: `setDungeonAuthority` is held off.
- A `foes` frame from the relay is refused. The server's frame is applied through `applyDungeonFoes` with the
  owner `GS_FOE_OWNER`, inside `applyingOwnerTm`, so the puppets ease by the server's clock.
- A blow on a layout foe or a rest encounter goes to the server as a `hit`, not to the relay's host. A blow on an
  owned foe or a companion still goes to the relay. A blow the socket refuses stays in the client's blow queue
  (`src/net/hitPend.js`).
- A rest's ask goes to the server as a `rest` frame, not to the relay's host.
- A puppet's blow at this player rolls nothing on this client. The server's `harm` frame lands through the
  dungeon's `servedFoeBlow` instead, on a layout foe, a surplus puppet or a rest encounter the server streams.

The puppets are the room host's puppets (`Multiplayer.md`). A foe whose `g` is this player's relay id swings at
this player. When the server's `harm` frame comes, the dungeon runs it through `resolveFoeMelee`, the arm a local
blow takes: the miss or hit sound, the Dodging tally, the damage, the landing effect, the flash and the cries,
each once. A frame for a foe the dungeon does not hold, or holds dead, is dropped. So is a frame that comes while
this player is dead. When the socket closes or the room changes, the dungeon takes its foes back where they stand,
and rolls their blows itself again.

`servedRoll` stands in for the formula. It rolls nothing and does not weigh the server's number again. It puts the
client copy's own scale on it once, as the formula does (`foeDamageScaled`): an elite's, a champion's, a place's
or a hero's. The frame's `mh` and `pt` set off the disease, paralysis and poison riders here. Then
`tellPlayerStruck`, the formula's own last step, tells what listens for a foe's blow: the full-health guard, the
set powers, the champions, the revenants, the Ring of Namira, and the Shield Widget with the part `bp` names.

## Rules

| Rule | DFU | Here |
|---|---|---|
| The roster | `RDBLayout.cs` `AddFixedEnemies` and `AddRandomEnemies` (:352) | Kept, through `collectDungeonEnemies`, on the tables the online client's mods pick. The room's roster is drawn at the first seat's level. A client at another level rebuilds a foe whose species differs (`t`). |
| The mods | A mod loads where the player enabled it | Kept as online has it: the server installs Daggerfall Enemy Expansion and MUDEX at the switches the online lane forces (`installRoomMods`). |
| The foe's motor and swing | `EnemyMotor.cs`, `EnemyAttack.cs` `FixedUpdate`, `MeleeAnimation`, `ResetMeleeTimer` | Kept: the same modules, stepped at the server's 20 Hz, each step clamped by `foeFrameDt`. |
| Whom a foe hunts | One player | **Departure.** Several seats: the last to strike it within `STRUCK_BY_MS`, else the nearest, held unless another is `TARGET_SWITCH_M` nearer. |
| Melee reach | `WeaponManager.cs` reach 2.25 (:35) and sphere cast 0.25 (:51) | **Departure.** `WEAPON_REACH` plus `MELEE_SLACK_M` across the ground from the believed body, along the foe's trail, with a clear line. The slack and the trail pay for the time between the client's swing and the server's judgement. |
| Swing rate | The weapon animation's frames | **Departure.** A bank of `SWING_BANK` swings a foe, refilled every `SWING_FLOOR_S`. |
| Damage | `FormulaHelper.CalculateAttackDamage` | Kept, rolled on the server from the record's sheet. A character with no record is rolled on a blank sheet (`stockSheet`). |
| Waking | `EnemyMotor.MakeEnemyHostileToAttacker` (:186-214), `GameManager.MakeEnemiesHostile` | Kept. |
| A respawn | None. A dead foe stays dead while its level stands, and a save keeps it dead. | **Departure**, the one a client host makes online: a dead layout foe stands again after the dungeon's respawn time, through `sweepRespawns`. The server rebuilds it at the room's level, where a client host rebuilds it at its own. |
| When a foe's blow lands | `EnemyAttack.cs` `MeleeDamage`, at the sprite's damage frame | Kept on the server's own `MobileUnit`. **Departure.** The server's sprite rolls its own attack frames, and the client lands the blow when the `harm` frame comes, not at its puppet's damage frame. |
| A foe's reach | `EnemyAttack.MeleeDamage`: in sight, within 0.25, or within `MeleeDistance` and the hit yaw | Kept, through `foeMeleeReaches`. **Departure.** It is measured to the body the server believes, not to the client's own. |
| A foe's damage | `FormulaHelper.CalculateAttackDamage` on the player's entity | **Departure.** Rolled on the server on the seat's sheet, the record's: what changed since the last save, and mentor mode, are not in it. The armour that wears is the server's copy. |
| A foe's weight | One player | **Departure.** `partyFoeHits` by the seats that landed a blow on the foe on the server. No telegraph weighs it (Open). |
| A foe's scale | None: DFO's elite, champion, place and hero scales set a foe's `damageScale` | **Departure.** The server's foe has no scale. The client puts its own copy's `damageScale` on the served number once, so the scaling is the client copy's. |
| A foe's riders | `EnemyAttack.cs` `OnMonsterHit` per hit, `FormulaHelper.InflictPoison` | **Departure.** The server says which hits set off a rider and which poison its blade dosed. The client rolls each rider's own chances. |
| A blow under a window | `GameManager.PauseGame`: an open window stops the world | **Departure.** The server's world does not pause, so a foe's blow lands while this player has a window open. |
| Melee tokens | None in DFU: DFO's brain keeps `TACT.MELEE_TOKENS` on a board for each player a host's foes hunt | Kept for each seat: a foe takes its token on the board of the seat it hunts (`withTacticsScope`). |
| A rest's encounter | `PlayerEntity.cs` `IntermittentEnemySpawn` (:610): the resting player's own spawner stands the foe | **Departure.** The asker's client rolls it, and the server stands it by the asker's feet, where every seat fights it. |
| The encounter's species | `RandomEncounters.cs` `ChooseRandomEnemy` (:1334) at the player's level | Kept, rolled on the server on the dungeon's own table. **Departure.** The client's species is only checked against that table. **Departure.** The server rolls at the record's level. A client's own rest rolls at its effective level: a mentor's group level (`effectiveLevel`), and a Super dungeon's top band. |
| The encounter's spot | `FoeSpawner.cs` `PlaceFoeFreely`, tried again each frame until it finds one | **Departure.** The server's own search round the believed body, up to `REST_SEARCH_TRIES` tries. It reads no client's spot. None inside a fire's ward, DFO's own rule online. |
| The encounter's level | The player's level | **Departure**, the room host's rule: the room's level, as a host builds an asked encounter at its own. |
| An ask | None: one player, one rest | **Departure.** One ask a `REST_ASK_GAP_MS` for each account, its feet by the believed body, none before the layout stands. At most `ASKER_STANDING_MAX` of an account's and `SHARED_FOES_MAX` of the room's held. |
| A dead encounter | Stays dead | Kept. The respawn sweep reads only the layout's foes. **Departure.** Past `SHARED_FOES_MAX` the room forgets the body that died first, once a frame has told its death. |

## Loot on the server: the plan

Today a dungeon body's base list is computed by every client from dice seeded by the container's name and the
room's terms (`src/systems/roomLoot.js`), and the room's host grants each take (`src/scenes/roomLootHost.js`).
The server takes the host's part in four steps:

1. **Terms.** At a foe's death the server mints the body's terms (`lv`, the room's level) and sends them in the
   foes frame, as the host's act frame carries them now.
2. **The base.** The server computes the base list with the same seeded chain, so client and server agree on
   every piece. A test holds the two lists equal for a dungeon past the Bay as well as one in it.
3. **The claims.** A take becomes a `claim` frame to the server, which grants it once against the list and tells
   the room what is gone.
4. **The record.** The account service writes the granted piece into the character's record, so no client adds
   an item it was not granted.

Each player's own bonus layer is rolled on the server from the seat's record, at the seat's level. Rare and
Legendary gear is rarer early on and more common as a character grows. The server applies that through the same
module the client does (`src/systems/loot/lootLevelGate.js`), never a copy.

## Code and tests

- `game-server/src/foes.js` - `RoomFoes`: the roster, the tick, the judgement, a foe's blow and the stream.
- `game-server/src/seats.js` - stands the room's foes on a welcome, hands each `hit` and `rest` to them, and renews
  the seat's relay id (`renewRid`).
- `game-server/src/restEncounters.js` - `RestEncounters`: a room's rest encounters, the judgement of an ask, the
  server's species roll, the spot and the fires it wards, the caps and the bodies shed.
- `game-server/src/mods.js` - `installRoomMods`, the online client's mods on the server, and `foeTexture`, the
  picture a foe is sized by.
- `src/systems/dungeon/roomEncounters.js` - the ask's reader, its gap, the host's spot check, the bounded search,
  the cap and the frame kinds, which the room's host and the server share.
- `game-server/src/rooms.js` - `RoomTable.step` ticks the brain's clock once a tick.
- `src/ai/tactics.js` - `withTacticsScope`, the boards of one seat; `onTacticsBoards` for tests.
- `game-server/src/levels.js` - a dungeon level carries its location and the game files for the foes.
- `game-server/src/character.js` - `recordStats` returns the record's sheet; `stockSheet` is the blank one.
- `src/net/gsWire.js` - `readGsHit`, `readGsHarm`, `readGsRest`, `GS_FOES_MS`, `GS_FOE_OWNER`, `GS_HIT_KINDS`,
  `GS_HIT_DMG_MAX`, `GS_HARM_HITS_MAX`.
- `src/combat/formulas.js` - `foeDamageScaled` and `tellPlayerStruck`, the formula's scale and struck step, which
  a served blow shares.
- `src/scenes/hostCombat.js` - `foeMeleeReaches`, the reach both sides judge a foe's blow by, and `equipEnemy`.
- `src/scenes/gsFoesHost.js` - the client's half, with `servedRoll`.
- `src/scenes/dungeonContext.js` - `servedFoeBlow`, the door a `harm` frame lands through.
- `test/server/gameserver_foes.test.js` - the roster against the client's collection, the hunt and the swing, each
  refusal of a melee blow, the trail, a kill and its killer, delta and full frames, the flag end to end over a
  socket, and the client's routing. A foe's blow: the `harm` frame's bounds, the roll on the seat's sheet and its
  weight, a miss, one frame for each damage frame, the frame down the socket, and the client host's door. The
  room table's clock and a foe that swings again and again; a class foe's kit, its blows, its poison and the part.
  Each seat's own tokens, two rooms on one table that share none, and a foe that turns or dies.
- `test/characters/enemy/tact2.test.js` - two crowds in two scopes, each with its own two tokens.
- `test/scenes/gsserved_blow.test.js` - the dungeon's player arm with the server live and without it, the client
  copy's scale, a frame while dead, and a lethal served blow through the player's door.
- `test/server/gameserver_relayid.test.js` - a renewed relay id in the seat, in `g` and in `v`, over a socket and on a
  room worker; each refused change; the client's `id` frame.
- `test/server/gameserver_workerlevel.test.js` - a room worker stands a seat with no record at the token's level.
- `src/systems/dungeon/dungeonRespawn.js` - `sweepRespawns` and `dungeonRespawnMsAt`, the respawn rule the server
  and a client host share.
- `test/server/gameserver_respawn.test.js` - the sweep, a respawn's time, the foe that stands again and its frame,
  the burst, and a client that stands the server's respawn as it stands a room host's.
- `test/server/gameserver_rest.test.js` - an ask that stands an encounter in the stream; the server's own spot,
  never the asker's; the expansion's table and species; the species the server rolls at the asker's level; the
  fires it wards; the hunt and its `harm`; each refusal and the wire's bounds; no ask before the layout; an
  account's cap; the bodies shed past the room's cap and `XF_STANDING`; refusals counted, not flooded; a kill and
  no respawn; the `rest` frame over a socket; and the client's ask, to the server and to the relay.
- `test/server/gameserver_mods.test.js` - the install at the lane's switches; each roster against the online
  client's collection, read in a process of its own; a stand-in's size; a rest's roll on the dungeon's own table.
- `tools/mutants/gsrest.json` - the mutants those tests kill.

## Open

- **Arrows and spells.** Their damage is the client's number. A shaft's flight and a spell's reach are not judged.
  A foe's own arrows and spells are rolled by the client it hunts.
- **Telegraphs.** The server's foes never wind up, since the server notes no player for the brain. A wind-up at
  each seat needs that note for each seat, and the foes frame must carry the wind-up so a client draws it.
- **The sheet a foe strikes.** The roll reads the record: buffs, drains and wounds since the last save, and mentor
  mode, are not in it. The armour that wears is the server's copy, and the client's own armour does not wear.
- **The party's toughness.** The server does not stream `n` or apply `partyFoeLoses` to a player's blow, so a foe
  a party fights is no tougher on the server.
- **The hit sound.** The client plays the hit sound for the weapon its own copy of the foe holds.
- **A blow in flight.** A `harm` frame on a socket that closes is lost.
- **Account characters.** A character with no realm record is rolled on a blank sheet, so most of its blows miss.
- **A mixed room.** A player without `?gs=` runs the foes alone, as a room with no live host does. Every player in
  the room should join the server.
- **A relay id the client names.** The token does not carry the relay id, so a hello can name another player's
  id. Only a renewal is refused an id another seat of the room answers to.
- **Quest foes.** Only the layout's foes and the rest encounters run on the server. A quest's foes spawn only
  where the dungeon's authority is, so none spawns while the server runs the foes.
- **A refused rest.** The asker's rest breaks once the socket takes its ask, as it does for the relay. If the
  server refuses the ask or finds no spot, the rest broke for nothing, and the server says nothing back.
- **The server's walls.** The server reads a dungeon's models without the client's seam patches (`patchSeams`).
  A spot or a fire by a patched model can differ from a client's.
- **A companion's blow.** A companion's blow (`al`) on a layout foe or a rest encounter goes to the relay, where
  no host steps the foes, so it reaches no one.
- **Other mods.** The server installs Daggerfall Enemy Expansion alone. Roleplay & Realism, which every online
  client loads, adjusts a weapon's hit chance and damage there (`installRoleplayRealism`). The server's rolls do
  not.
- **An encounter's body.** Its loot is the clients' work, as a layout foe's is.
- **The room's dead.** A room the server drops `EMPTY_KEEP_MS` after its last player leaves forgets its dead, so
  its next build stands every foe at once. A client host's dead ride the relay's room memory with their stamps.
- **Loot**, as planned above.
- **Past the Bay.** The server lays out only dungeons it finds by their MAPS.BSA map id, the Bay's own data
  (`bayLocationOf`). A dungeon past the Bay gets foes once the server builds it.
