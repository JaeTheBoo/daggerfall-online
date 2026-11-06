# Server Combat

How the game server runs a dungeon's foes, judges the blows on them and by them, and owns their loot. It runs only
when the server starts with `GS_FOES=1` and the player joins it. A page joins with `?gs=`, or on the relay's word: a
relay whose `GAME_SERVER_FOES` names the server says so in each welcome. Without that, a dungeon's foes run as
`Multiplayer.md` says: the room's host steps them and every other client stands them as puppets.

The server stands the foes and steps their AI on its own walls. It rolls each melee blow a player claims on them,
and each melee blow a foe swings at the seat it hunts. It also stands the encounter that breaks a player's rest.
It owns the dungeon's loot: each body's and pile's list, and every take (Loot, below). Arrows and spells are still
the clients' work (Open, below).

## How it works

**The roster.** When the first seat is welcomed into a dungeon room, `game-server/src/foes.js` `RoomFoes.stand`
reads the layout's markers with the client's own `collectDungeonEnemies` (`src/characters/dungeonEnemies.js`),
at that seat's level: its record's, or for a seat with none the level its sheet stands at (`sheetLevel`, The
seat's sheet). Each record is built as the client's dungeon build builds it: the kind's basics row, its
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
and its right hand's weapon. The sheet is the character's record, or for a seat with none the raised or the stock
sheet (The seat's sheet, below). The client's own number is not used for a melee blow.

## The seat's sheet

Every melee blow the server rolls reads the seat's sheet: as the striker for the seat's own blow, and as the target
for a foe's. `game-server/src/sheet.js` `standSheet` gives a seat its sheet when it is welcomed.

**The record.** A realm character's sheet is its record on the account service, restored and folded as the client
folds it (`game-server/src/character.js` `recordStats`). A hello waits `SEAT_WAIT_MS` for it. The server keeps the
last `RECORDS_KEPT` records it read, by character, the newest save of each. A record read before stands only while
the service is not reached. A refusal or another error answer stands none: a client can make the service refuse its
read, and the kept record may be older than the realm's. A read the hello stopped waiting for goes on for
`SEAT_LATE_MS`. When a new record comes, it becomes the seat's sheet. When a refusal comes, the seat stands as a
refused read does.

**A seat with no record.** A seat has none when:

- its token names no realm character in play (`rc` is not 1): one the realm does not hold, one not in play, or
  none. The relay refuses a token whose `rc` is 0, but the game server seats it.
- the realm holds no save of it yet: a character born or brought in whose first checkpoint has not landed.
- the service refused the read or gave another error answer. The service takes 60 seat reads an account in each 15
  minutes, and anyone with the token can spend them.
- the service was not reached, and the server kept no record read before.
- its save does not restore.

**The raised sheet.** A seat with no record stands on a fresh character with bare hands (`stockSheet`) raised to
its level (`raisedSheet`). Every skill is what Daggerfall gives a class character of that level: 30, and 5 more a
level, to 100 (`skillsLevel`). Its Strength, Agility and Luck are 50 and its other attributes 0, Speed and
Endurance among them, and it wears no armour. The level is the token's `cl`, but only beside its `wa`
(`sheetLevel`). The judge writes both at one checkpoint, so `cl` is then the level it trusts. Before a judged
checkpoint, `cl` is the level the client gave at the character's birth, so the seat stands at level 1. So does a
token with no `cl`. The token's `lv` is the character's Renown, not its level, so neither the sheet nor the roster
reads it.

**A refused read.** A judged character (`rc` 1 with a `wa`) whose read the service refuses stands on the stock sheet:
level 1, bare hands, every skill 30 and the stock attributes. Its claim is not read. The judge signs `wa` only beside
a record, so the refusal keeps from the server a record the realm holds. The raised sheet stays for a seat whose read
went unanswered, which a client cannot cause, and for a judged character whose save does not restore.

**The claim.** The hello carries `sheet` (`src/net/gsSheet.js` `gsSheetOf`): the skills and attributes a blow reads,
and the weapon in hand. The server reads it (`readGsSheet`) only for a seat with no record, and holds it to the
raised sheet (`claimedSheet`):

- A skill or an attribute under the raised sheet's stands, since a character can be weaker than its level's rule.
  One over it is held there.
- The weapon stands at Iron at most (`CLAIM_MATERIAL_MOST`), and within the token's `wa`: the most reach of any
  lawful weapon in the character's judged pack (`armsTop`). The token signs reach, not material. Steel and Silver
  share a reach, and a small Daedric blade has the reach of a big Steel one. Every lawful weapon is Iron at least,
  so an Iron one passes no material gate, to-hit or Silver bonus that the pack's best would not.
- An Iron weapon past the reach is a bare hand. So is a bow, a claim with no `wa`, and a `wa` with a bow in the
  pack (`wa[1]` 1), whose reach may be the bow's.

The log names each part of a claim the server held.

**Why the claim only lowers the sheet.** A client can keep its record from the server: the seat route takes any
holder of the token, so a client can spend the account's reads itself. The token signs nothing that holds the
attributes, the skills or the armour. A claim held only to the game's caps would make the character the best its
level allows, whenever it chose. So the server takes the client's word only where it makes the seat weaker. An
honest seat waits for its record for seconds. A seat with no record gains no armour or attributes by its claim, and
no weapon past an Iron one within its arms.

**What a client can still claim.** A judged character that makes the service refuse its read stands on the stock
sheet. Where its own skills are under 30, as a mage's weapon skills can be, the stock sheet's are higher. It gives
up its level, its weapon, its armour and any attribute over 50. A fighter of level 12 with a Steel Longsword lands
far fewer blows on it, for far less damage, and takes the same blows. A seat with no judged record stands on the
raised sheet, lowered as it likes. Where its own skills are under the level's rule, that sheet is stronger than its
own. A seat with no record also moves on the stats its hello claims, unbounded (`boundStats`).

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
rest of the hello, and the token's signed level (`cl` beside `wa`) with the rest of the token
(`game-server/src/pool.js`).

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
the tick's. A room built again from its keep (Loot) puts each kept death on its own tick's clock at its first tick.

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
(`src/systems/encounters.js`) on the dungeon's own table, at the seat's level: the record's, else `sheetLevel`'s.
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
- **The roll.** `calculateAttackDamage` from the foe's entity on the seat's sheet (The seat's sheet), with the
  weapon `chooseEnemyWeapon` picks. A seat with no sheet yet is rolled on the stock one.
- **The weight.** `partyFoeHits` by the players fighting the foe. The fighters are the seats that landed a blow on
  the foe in the last `PARTY_FIGHT_WINDOW_MS`.

The struck seat alone gets a `harm` frame. A swing that does not reach is a miss, with `far` set.

Each blow is the classic swing. The brain winds up a telegraphed blow only at the player its host notes
(`noteLocalPlayer`, `src/ai/tactics.js`), and the server notes none. `RoomFoes.blow` answers a landed wind-up's
verdict and weighs it by `blowScaled` (`src/ai/foeBlows.js`), but no wind-up comes (Open).

## Loot

In a dungeon the server runs, the server owns the loot of the layout's piles and bodies and of the rest
encounters' bodies: each list, and every take. A search's find (`srch:`) stays with the relay's seat (Open).
Without the server, the room's host judges the takes, as `bible/06-Systems/Online-Arc.md` says, and the client's
loot works as it does in any room.

**The terms.** `game-server/src/loot.js` `RoomLoot` mints each container's terms, `{ g, lv, n, tm }`. A pile's
are minted when the layout stands (`laidOut`), and a body's when its foe dies (`fell`). `g` and `tm` are the wall
clock, so no two lives of a container share a name. `lv` is the level over every seat in the room
(`roomBaseLevel`). `n` is the count of seats that fought the foe (`foeFighters`), at most 8. A foe that stands
again takes its body with it (`rose`). At each respawn sweep (`sweep`), a pile that stood empty past the
dungeon's respawn time gets new terms, and the body of an encounter the room let go is dropped. No client mints
terms for a container the server owns.

**The base.** A container's base is rolled once, the first time a seat opens it or claims from it. The roll is
`src/scenes/roomBaseRoll.js` `rollContainerBase`, which each client calls too. It runs on dice seeded by the
container's name (`roomContainerName`), as the room (`asTheRoom`) with each mod at its default, and at the terms'
level for the level gate. Before its first roll, the server reads the magic tables and the books' prices from the
game files, as the page does at its boot (`game-server/src/lootRolls.js` `lootReady`). It rolls under the online
page's lane (`asOnlinePage`). A body's champion and elite marks are the room's: the server picks them once over
the layout (`mark`), and its foes stream says them to every client (The wire). So the server's list is each
client's list, piece for piece.

**A take.** A client's take goes up the server's socket as a `claim` frame. The frame holds the room word the
client would say to the room's host (`claimWord`), and `readGsClaim` reads it. The server judges each claim in the
order it came, by the room's own rule (`judgeRoomClaim`), and makes three checks of its own (`refusal`):

- The seat stands: its shadow is anchored.
- The seat is within the container's activation distance plus `LOOT_REACH_SLACK_M`, and within `LOOT_UP_M`
  above or below it.
- The seat has a clear line to the container: a ray from its chest, `LOOT_EYE_M` over its feet, to `LOOT_SIGHT_M`
  over the container's feet meets no wall.

The server refuses a put, a claim on old terms and a claim on a base with another signature. It keys each claim
by the seat's account and realm character, never by the claim's id, so one seat's ids reach nothing of another's.
A container keeps the latest `LOOT_LEDGER_KEPT` answers of each of its latest `LOOT_LEDGER_SEATS` seats. A claim
asked again is answered from them, once, and an id said twice in one frame is judged once. A seat says at most
`LOOT_CLAIMS_HZ` claim frames a second, with a bank of `LOOT_CLAIMS_BURST`. Past it, a frame is refused unread.
The seat's leave line counts each refusal by its reason (`LOOT_REFUSALS`).

**The answer.** The server answers with the room's word (`roomWord`): the container's terms and its state. Each
client lands it as the room host's word, from the owner `GS_FOE_OWNER`, and drops any other word about a
container the server owns. The words go out once a tick (`flush`), only for what changed. The verdicts on a
seat's claims ride its own words alone (`y`). So do the ids of the pieces granted it (`u`), which never come after
their verdicts. A seat that joins gets every container's word. The server stores no pieces, so a word holds none.

**Each player's bonus.** The server rolls each seat's bonus over a base with the client's rule (`rollRoomBonus`).
The dice are the base's name and the seat's realm character, the token's `ci` (`standLootSeat`). A seat with no
realm character gets no bonus, and the welcome's `lb` tells a client it gets one. The roll reads the record's Luck
and the Renown stage the token signs, inside `withRollerLevel` at the seat's level, held to 1 to `ROOM_LEVEL_MAX`.
Rare and Legendary gear is rarer early on and more common as a character grows. The places its record spent
(`RoomLootBonus`) are spent. So the server serves no bonus and grants no bonus claim (`unread`) until the record's
read has answered, and serves the bonuses opened before it once it has.

The bonus goes to that seat alone, in the `b` of its `loot` frame: its places at the counts left, and the
signature it was rolled with. A new seat of the character gets it at its welcome. A bonus claim (`bq`) carries
`bh`, that signature. The server refuses a claim on another seat's bonus or on a spent place. A place is spent
once its count is gone, and a stack's count left stays the character's. A seat opens a container with a `claim`
that holds no claims, which asks for its bonus. The server answers an open only when the seat passes the three
checks.

**The client.** While the welcome's `loot` names the dungeon, `src/scenes/gsLootHost.js` opens the lane
(`src/net/gsLootLane.js`). The room's loot (`src/scenes/roomLootHost.js`) then sends each take up the server's
socket, not to the relay. It mints no terms, judges nothing as the room's host, and gives nothing back when the
dungeon goes. Once the server has judged the dungeon, it judges it for the rest of the visit, so a socket that
closes leaves no take to give back. A window opened on a container asks the server for this player's bonus, once
a generation of the lane (`roomOpened`). Until the bonus comes, the window shows the client's own roll of it, or
none where the welcome had no `lb`. A bonus that comes is composed at the next tick (`roomClaimTick`). A granted
piece carries the id the server sent (`servedGrant`), as the server's copy does.

**The room's marks.** The server picks the champions and elites once for the room. Its foes stream says each
foe's marks on its first record and on every full frame (`z`, `cp`). A client builds its foes at its own level,
so its own picks can differ. Where they do, the client takes the server's into the foe's record
(`src/scenes/gsFoeMarks.js` `adoptGsMarks`). A live foe stands again from it (`rebuildFoe`), so its scale is the
room's, and its body is composed again. A foe the stream retypes stands again from the record anyway.

**The keep.** A dungeon room the server drops keeps its dead and its loot (`game-server/src/roomKeep.js`). It
keeps the level its roster stood at, and each dead layout foe with its death on the wall clock and where it lies.
It keeps each pile's and layout body's terms and takes, and each character's bonus places spent and counts left
(`keep`). The next build of the room stands at that level and takes them back (`restoreDead`, `restore`). A death
goes on the new thread's clock at its first tick, so the foe stands again on time. A keep lasts the dungeon's
respawn time past the drop. `KeptRooms` holds at most `KEPT_ROOMS_MAX`, and lets the least recently used go
first. A room worker posts each keep to the main thread (`pool.js`). The main thread hands it to the worker that
next builds the room, so a worker that starts again still has it.

**The grant feed.** The server hands each granted take to `onGrant`, at once and once:
`{ uid, account, ci, room, canon, g, p, bonus, item, gold, worth, at }`. `uid` is
`src/systems/loot/grantUid.js` `grantUid`: 16 hex digits, hashed from the room, the container, its generation,
the place and the character. For a stack or gold, the hash takes the count that place granted before, so each
grant has its own id. `ci` is the token's realm character, or null for a seat with none. `item` is the piece the
seat receives, with that `uid`, or null for gold. `gold` is the gold granted, or 0 for a piece. `worth` is
`pieceWealth` (`server-account/src/judge.js`), and `at` the wall clock at the grant. The record is a copy, and the
server never changes it. The room table's `onGrant` is the feed (`seatPlayer`).

**The cost.** Only `flush` runs on a tick, and with nothing waiting it makes three size checks. A container is
rolled only when a seat opens it or claims from it. A flush with 17 containers open costs under a microsecond.
Measured on the dedicated box over 20,000 ticks, with half the foes dead and each container opened, a tick costs
about 0.044 ms in `dungeon:m131233` and 0.27 ms in `dungeon:m187853213`. The loot's share of that is within the
noise of a tick.

## The wire

The frames go over the game server's own socket. The relay carries none of them.

| Frame | Way | What it says |
|---|---|---|
| `hello` | up | adds `id`, the player's relay id, so a foe's target names this seat. Adds `sheet`: `sk` the skills of the weapon in hand, HandToHand, CriticalStrike and Dodging, `st` Strength, Agility and Luck, `w` the weapon in hand as [template, material] (absent for a bare hand). The server reads it only for a seat with no record, and only where it is weaker than the raised sheet. A malformed one is no claim. |
| `welcome` | down | adds `foes: true` when the server runs this room's foes. With it comes `loot`, the dungeon's key (`dungeon:<locationId>`): the server owns this room's loot. `lb` is 1 when the server rolls this seat a bonus there. |
| `foes` | down | the room host's foes frame (`n`, `k`, `f`, `tm`, and `lc` when full), keyed `dungeon:<locationId>`. `x` carries the rest encounters, and a full frame sets `xf`: `XF_WHOLE`, or `XF_STANDING` once the room has forgotten a body. Every `GS_FOES_MS` while something changed; a full one after a join and every `FOES_FULL_MS`. A layout foe's first record and each full frame's say the room's marks: `z` 1 for an elite and 0 for none, and `cp` a champion's trait. |
| `hit` | up | `i` the layout foe, `kind` melee, arrow or spell, `dmg` for an arrow or a spell. With `xs` 1, `i` is a rest encounter's number. |
| `rest` | up | `rs`, a rest's ask as the act frame carries it: `t` the species, `lo` and `hi` the band, `v` the sight test, `f` the feet, `y` the yaw and `s` the spot the asker's placement found, which the server does not read. |
| `id` | up | `id`, the player's relay id, when it is no longer the one the hello named. The seat answers to it from then on. |
| `harm` | down | to the struck seat alone: `i` the foe, `dmg` the damage it dealt (0 a miss), `far` 1 when the swing did not reach, `mh` each monster hit that set off its rider (at most `GS_HARM_HITS_MAX`), `pt` the poison its blade dosed, `bp` the body part it struck. `xs` 1 when the foe is a rest encounter. |
| `claim` | up | `w`, the room word a client says to the room's host about one container (`claimWord`): `k` the container (`loot:`, `corpse:` or `enc:` and its number, up to five digits), its terms, `h` the base's signature, `q` its takes, `a` its puts, and `bq` its takes of its own bonus, each `{ id, bp, n, tm, bh }` with `bp` the place and `bh` the bonus's signature. A word with no claims is an open, which asks for this seat's bonus. A malformed frame closes the socket (`CLOSE_BAD_FRAME`). |
| `loot` | down | `l` the room's words (`roomWord`) about the containers that changed, each with its terms and its state, and `y` the verdicts on this seat's own claims. `b` this seat's own bonus lists, each `[canon, g, pieces, h]`: `pieces` at the counts left, `h` the signature it was rolled with. `u` the ids of the pieces granted this seat, each `[claim, uid]`. At most `GS_LOOT_WORDS_MAX` of each a frame; ids and bonus lists past that ride frames ahead of the words. A seat that joins gets every container's word. |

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

## The relay in a server dungeon

`GAME_SERVER_FOES` in the relay's `[vars]` is the server's public address. With it, the relay leaves a dungeon's
layout foes to the server (`server/src/gsDungeons.js` `gsRunsLayout`), but only in a room the server builds. That
is a room keyed `dungeon:m<id>` whose tag names the size the online world draws for the id: no tag for the whole
dungeon, `.m` for medium, `.s` for small. The draw is the client's own (`src/world/dungeonSizeDraw.js`
`onlineSizeOfId`). The id's low 20 bits are under 500,000, its lane is at most `MAPS_LANE_MAX` and not in
`PORT_LANES`, and it is not in `PORT_DUNGEON_IDS`, which holds the arena's undercroft.

Every other room keeps its seat as before. That includes a building, a Bay spawn, the abyss, a sea vault, a place
past the Bay and the undercroft. It also includes the whole room of a dungeon drawn smaller, where a lapsed
instance or a guest's quest place stands, as the server never builds it. A dungeon too small to shrink, or kept
whole by a guard, is built whole under a smaller draw, and the relay cannot tell it from those. Of MAPS.BSA's
4,232 dungeons, 3,086 are the server's. The other 1,146 keep their seat: the 11 in the spawns' lane, and the rest
built whole under a smaller draw. In a server dungeon:

- No client hosts the layout foes. The seat (`_hostOf`) still holds the room's memory, a search's find and its
  shared encounters.
- A client's `foes` frame loses its layout records and its `lc` (`withoutLayout`). Its shared encounters still
  fan out, and a frame with none goes nowhere. The Staff Panel's monster feed (`staffFoesSeen`) reads these
  frames, so it shows no layout monster there.
- A `hit` with neither `xs` nor `own`, a layout blow, goes to no client (`_blowHostOf`). An encounter's blow and
  an own lane's blow go as before.
- The seat's room memory loses its `world.foes`, which hold the layout's foes alone, before the relay keeps it
  (`memoryWithoutLayout`). It also loses the piles and bodies in its `world.loot`, which the server keeps. So the
  relay holds no loot the server owns, and a newcomer stands no body, and loots no pack, on the seat's word. A
  search's find (`srch:`) stays in the memory.
- Each welcome carries `gs`, the address. The session keeps it as `gsAt`, and `startGsShadowHost` joins that
  server on the first welcome that names one. A `?gs=` on the page wins. The page keeps its first address, so a
  changed one takes a reload.
- Both addresses go through `gsAddressOf`: a `ws:` or `wss:` host with no credentials, path, query or hash. An
  address it refuses starts nothing, and the page logs it once.

So a client that leaves the server out gains nothing through the relay. Its own copy of the layout, and the kills
on it, stay on its own screen. A relay with no `GAME_SERVER_FOES`, as on live, does as `Multiplayer.md` says.

## Rules

| Rule | DFU | Here |
|---|---|---|
| The roster | `RDBLayout.cs` `AddFixedEnemies` and `AddRandomEnemies` (:352) | Kept, through `collectDungeonEnemies`, on the tables the online client's mods pick. The room's roster is drawn at the first seat's level. A client at another level rebuilds a foe whose species differs (`t`). |
| The mods | A mod loads where the player enabled it | Kept as online has it: the server installs Daggerfall Enemy Expansion and MUDEX at the switches the online lane forces (`installRoomMods`). Foraging and the Items mod are installed at import, before any room (`lootRolls.js`), as the page installs them before the enemy mods. They change a foe's kit, so the server's kit is the page's. |
| A foe's marks | None: DFO's own champions and elites | **Departure.** The server picks the room's once (`mark`) and streams them. A client built at another level takes them over its own picks. |
| A room left empty | None: a level unloads with its player | **Departure.** A dropped dungeon room keeps its dead and its loot for the respawn time (`roomKeep.js`), and its next build takes them back. |
| The foe's motor and swing | `EnemyMotor.cs`, `EnemyAttack.cs` `FixedUpdate`, `MeleeAnimation`, `ResetMeleeTimer` | Kept: the same modules, stepped at the server's 20 Hz, each step clamped by `foeFrameDt`. |
| Whom a foe hunts | One player | **Departure.** Several seats: the last to strike it within `STRUCK_BY_MS`, else the nearest, held unless another is `TARGET_SWITCH_M` nearer. |
| Melee reach | `WeaponManager.cs` reach 2.25 (:35) and sphere cast 0.25 (:51) | **Departure.** `WEAPON_REACH` plus `MELEE_SLACK_M` across the ground from the believed body, along the foe's trail, with a clear line. The slack and the trail pay for the time between the client's swing and the server's judgement. |
| Swing rate | The weapon animation's frames | **Departure.** A bank of `SWING_BANK` swings a foe, refilled every `SWING_FLOOR_S`. |
| Damage | `FormulaHelper.CalculateAttackDamage` | Kept, rolled on the server from the seat's sheet: the record's, or the raised or the stock sheet (The seat's sheet). |
| A sheet with no record | None: every DFU player has its own entity | **Departure.** A fresh character at the level the judge trusts, every skill at the rule `EnemyEntity.cs` `SetEnemyCareer` gives a class foe of that level, with Strength, Agility and Luck of 50, the other attributes 0 and no armour. The hello's claim may lower it, and its weapon stands at Iron within the signed arms. A judged character whose read is refused stands on the stock sheet at level 1. |
| Waking | `EnemyMotor.MakeEnemyHostileToAttacker` (:186-214), `GameManager.MakeEnemiesHostile` | Kept. |
| A respawn | None. A dead foe stays dead while its level stands, and a save keeps it dead. | **Departure**, the one a client host makes online: a dead layout foe stands again after the dungeon's respawn time, through `sweepRespawns`. The server rebuilds it at the room's level, where a client host rebuilds it at its own. |
| When a foe's blow lands | `EnemyAttack.cs` `MeleeDamage`, at the sprite's damage frame | Kept on the server's own `MobileUnit`. **Departure.** The server's sprite rolls its own attack frames, and the client lands the blow when the `harm` frame comes, not at its puppet's damage frame. |
| A foe's reach | `EnemyAttack.MeleeDamage`: in sight, within 0.25, or within `MeleeDistance` and the hit yaw | Kept, through `foeMeleeReaches`. **Departure.** It is measured to the body the server believes, not to the client's own. |
| A foe's damage | `FormulaHelper.CalculateAttackDamage` on the player's entity | **Departure.** Rolled on the server on the seat's sheet, the record's or the raised or the stock sheet: what changed since the last save, and mentor mode, are not in it. The armour that wears is the server's copy. |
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
| A body's and a pile's list | `EnemyEntity.cs` `SetEnemyCareer` rolls a body's items when it spawns (`GenerateItems`, :328), and `DaggerfallLoot.GenerateItems` a pile's, for one player | **Departure**, the room's rule online: one base for the room, rolled on the container's own dice after the foe dies, by the server and every client alike (`rollContainerBase`). The server mints the terms. |
| The terms' level | The player's level | **Departure.** The level over every seat in the room (`roomBaseLevel`), where a client host reads itself and its party. |
| A container's generation | None: a container lives once, and a save keeps it | **Departure.** `g` is the server's wall clock at the mint. A pile that stood empty past the dungeon's respawn time is minted again. |
| A take | The inventory window moves a piece out of the container's items, at the player's word | **Departure.** A claim the server judges by the room's rule (`judgeRoomClaim`), in the seat's own name and at a metered rate. The seat must stand, within the activation distance (`PlayerActivate.cs`, `src/player/activate.js`) plus `LOOT_REACH_SLACK_M`, with a clear line. |
| A put | The player puts any piece into a container | **Departure.** The server refuses a put into a container it owns. |
| A player's bonus | None: DFO's own layer of Luck and Renown | Kept from the client's rule (`rollRoomBonus`), rolled on the server at the record's Luck, the token's Renown stage and the seat's level, and sent to that seat alone. **Departure.** Only a seat with a realm character gets one, once its record's read has answered. |

## Code and tests

- `game-server/src/foes.js` - `RoomFoes`: the roster, the tick, the judgement, a foe's blow and the stream.
- `game-server/src/seats.js` - stands the room's foes on a welcome, hands each `hit`, `rest` and `claim` to them,
  and renews the seat's relay id (`renewRid`). A seat's loot reads its character, its Renown and its spent places.
- `game-server/src/loot.js` - `RoomLoot`: the room's marks, the terms, the base, each seat's bonus, the claims, the
  ledger, the rate and the three checks, the words, the grant feed, a pile's new terms and what a drop keeps.
  `standLootSeat` reads a seat's character and its read.
- `game-server/src/roomKeep.js` - `KeptRooms`, `keepRoom`, `restoreDead` and `settleKeptDead`: a dropped room's
  keep and its next build's dead.
- `game-server/src/lootRolls.js` - `lootReady`, the magic tables and the books' prices from the game files, and
  `asOnlinePage`, the online page's lane a roll runs under.
- `src/scenes/roomBaseRoll.js` - `rollContainerBase`, the base roll the clients and the server share, with
  `lootPlace` and `lootPileMarkers`.
- `src/systems/loot/grantUid.js` - `grantUid`, a grant's id.
- `src/scenes/gsLootHost.js` and `src/net/gsLootLane.js` - the client's half of the loot: the welcome's `loot`, the
  lane its claims go down, and a `loot` frame landed.
- `src/scenes/roomLootHost.js` - `gsJudges`, `roomOpened` and `servedGrant`, the room's loot while the server owns
  it.
- `src/scenes/gsFoeMarks.js` - `adoptGsMarks`, the room's marks off the foes stream; the dungeon's `rebuildFoe`
  stands a foe again from its record.
- `server-account/src/judge.js` - `pieceWealth`, a grant's worth.
- `game-server/src/restEncounters.js` - `RestEncounters`: a room's rest encounters, the judgement of an ask, the
  server's species roll, the spot and the fires it wards, the caps and the bodies shed.
- `game-server/src/mods.js` - `installRoomMods`, the online client's mods on the server, and `foeTexture`, the
  picture a foe is sized by.
- `src/systems/dungeon/roomEncounters.js` - the ask's reader, its gap, the host's spot check, the bounded search,
  the cap and the frame kinds, which the room's host and the server share.
- `game-server/src/rooms.js` - `RoomTable.step` ticks the brain's clock once a tick, and `drop` keeps a dungeon's
  dead and loot.
- `game-server/src/pool.js` - holds each room's keep a worker posts, and hands it to the worker that next builds
  the room.
- `src/ai/tactics.js` - `withTacticsScope`, the boards of one seat; `onTacticsBoards` for tests.
- `game-server/src/levels.js` - a dungeon level carries its location and the game files for the foes.
- `game-server/src/character.js` - `recordStats` returns the record's sheet and its spent bonus places
  (`lootSpent`); `stockSheet` is the blank one.
  `createSeatSource` keeps the newest record it read of each character, stands it only while the service is not
  reached, and hands a late answer in.
- `game-server/src/sheet.js` - `standSheet`, the seat's sheet at its welcome and an answer that comes after it;
  `sheetLevel`, `raisedSheet` and `claimedSheet` for a seat with no record, and the stock sheet for a refused one.
- `src/net/gsSheet.js` - the hello's `sheet`: `gsSheetOf`, the client's claim, and `readGsSheet`.
- `src/net/gsWire.js` - `readGsHit`, `readGsHarm`, `readGsRest`, `readGsClaim`, `readGsLoot`, `GS_FOES_MS`,
  `GS_FOE_OWNER`, `GS_HIT_KINDS`, `GS_HIT_DMG_MAX`, `GS_HARM_HITS_MAX`, `GS_LOOT_WORDS_MAX`.
- `src/combat/formulas.js` - `foeDamageScaled` and `tellPlayerStruck`, the formula's scale and struck step, which
  a served blow shares.
- `src/scenes/hostCombat.js` - `foeMeleeReaches`, the reach both sides judge a foe's blow by, and `equipEnemy`.
- `src/scenes/gsFoesHost.js` - the client's half, with `servedRoll`.
- `server/src/gsDungeons.js` - the relay's half: the rooms the server builds, a layout blow, a frame and a memory
  without the layout or the server's loot, and the welcome's `gs`.
- `src/world/dungeonSizeDraw.js` - `onlineSizeOfId`, the online size's draw, which the client and the relay share.
- `src/net/gsAddress.js` - `gsAddressOf`, the address check the relay, the session and the page share.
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
- `test/server/gameserver_workerlevel.test.js` - a room worker stands the roster of a seat with no record at the
  level its token signs: `cl` beside `wa`, never `lv`.
- `test/server/gameserver_sheet.test.js` - the level, the raised sheet and each hold on a claim, Iron and a bow's
  arms among them; a record over a claim; a kept record only while the service is not reached; the newer of two
  saves read; a late answer of the same save, and a late record over a socket; a refused judged read on the stock
  sheet; the client's claim; a foe's blow and the seat's own on its sheet, pinned and on the real formula; a room
  worker's seat.
- `src/systems/dungeon/dungeonRespawn.js` - `sweepRespawns` and `dungeonRespawnMsAt`, the respawn rule the server
  and a client host share.
- `test/server/gameserver_respawn.test.js` - the sweep, a respawn's time, the foe that stands again and its frame,
  the burst, and a client that stands the server's respawn as it stands a room host's.
- `test/server/gameserver_mixedroom.test.js` - the relay with the switch off and on: the seat, the frame, the blow,
  the memory and the rooms that keep their seat; the rooms' keys; a walk of MAPS.BSA, where each room the relay
  leaves to the server is the one it builds; the address; the session's `gsAt`; the shadow host on the relay's
  word and the page's, and an address it refuses; a page without `?gs=` end to end; the beta's and live's
  configs, and `GS_FOES=1` alone setting the switch.
- `test/server/gameserver_rest.test.js` - an ask that stands an encounter in the stream; the server's own spot,
  never the asker's; the expansion's table and species; the species the server rolls at the asker's level; the
  fires it wards; the hunt and its `harm`; each refusal and the wire's bounds; no ask before the layout; an
  account's cap; the bodies shed past the room's cap and `XF_STANDING`; refusals counted, not flooded; a kill and
  no respawn; the `rest` frame over a socket; and the client's ask, to the server and to the relay.
- `test/server/gameserver_mods.test.js` - the install at the lane's switches; each roster against the online
  client's collection, read in a process of its own; a stand-in's size; a rest's roll on the dungeon's own table.
- `tools/mutants/gsrest.json` - the mutants those tests kill.
- `test/server/gameserver_loot.test.js` - a grant's id; the wire's bounds; the base of every container on the
  server and on a client, each in a process of its own (`test/server/gsLootParity.mjs`), in a Bay dungeon and one
  past the Bay; the terms of a pile and a body, and a body that stands again; each refusal, the sight line, the
  ledger and the verdicts to the claimer alone; each seat's own bonus at its own level, one seat's claim on
  another's and an open from afar; the grant feed's record and the claimer's ids; a joiner's words, a pile's new
  terms and an encounter's body let go; the cost; and a claim over a socket, with `lb` for a realm character alone.
- `test/server/gameserver_lootclaims.test.js` - another seat's ids under any relay id; the ledger's bounds and an
  id said twice; the rate; a stack's count left and each grant's own id; `standLootSeat`; a seat with no realm
  character, and one whose read has not answered; the bonus's level held to the room's bounds.
- `test/server/gameserver_lootkeep.test.js` - the keeps' bounds and time; a dropped room's next build, its dead on
  time, its terms and takes and its bonus places; and the keep across a room worker that starts again.
- `test/server/gameserver_lootmarks.test.js` - the marks on the stream; a client at another level that takes them
  and rolls the server's lists, in a Bay dungeon and one past the Bay, and its takes granted; seven piles reached
  from where a client sees them; a foe's kit on the server and on an online page.
- `test/scenes/gsfoemarks.test.js` - `adoptGsMarks` and the foes frame that takes the marks first.
- `test/server/gsLootSeats.mjs` - what the loot tests share.
- `test/systems/partyloot.test.js` - the room's loot on two clients while the server owns it: no terms minted, no
  relay word landed, the claim up the socket, the verdict and the grant's id, nothing given back on a leave, the
  open once a generation and the served bonus. The server's ids, a bonus shown at the next tick by its signature,
  a new welcome's asks, and a seat the server rolls no bonus for.
- `tools/mutants/gsloot.json` - the mutants the loot tests kill.

## Open

- **Arrows and spells.** Their damage is the client's number. A shaft's flight and a spell's reach are not judged.
  A foe's own arrows and spells are rolled by the client it hunts.
- **Telegraphs.** The server's foes never wind up, since the server notes no player for the brain. A wind-up at
  each seat needs that note for each seat, and the foes frame must carry the wind-up so a client draws it.
- **The sheet a foe strikes.** The roll reads the record, or the sheet of a seat with none: buffs, drains and
  wounds since the last save, and mentor mode, are not in it. The armour that wears is the server's copy, and the
  client's own armour does not wear.
- **The party's toughness.** The server does not stream `n` or apply `partyFoeLoses` to a player's blow, so a foe
  a party fights is no tougher on the server.
- **The hit sound.** The client plays the hit sound for the weapon its own copy of the foe holds.
- **A blow in flight.** A `harm` frame on a socket that closes is lost.
- **A read that does not come.** A read the service refuses, or one past `SEAT_LATE_MS`, is not asked again. The
  seat stays on the sheet it stood on until it joins a room again. A record that comes late takes the sheet only:
  the body still moves on the stats the welcome held, and the home's taken-out pieces it names are not hidden.
- **A client's own copy.** A client that leaves the server out and holds the room's seat still steps the layout on
  its own screen. Its kills reach no other player, but what it credits itself off them is its own word.
- **The relay's view of the server.** The relay reads no game files. It cannot tell a MAPS.BSA id from another
  id the port might give a dungeon, and it does not know whether the server built a room. A dungeon too small to
  shrink keeps its seat, so a client that leaves the server out can still host its foes there.
- **A game server outage.** While the game server is down, the relay still carries no layout foes in a room it
  leaves to the server. Each client then takes its own copy after `FOES_STALE_MS`, so every such beta dungeon is
  played as solo copies.
- **The spawns' lane.** MAPS.BSA's 11 dungeons in the Bay spawns' lane keep their seat, since their keys look like
  a spawn's. The abyss's lane holds one MAPS.BSA id, which is not a dungeon.
- **A companion's blow.** In a server dungeon, a companion's blow (`al`) or a corpse spell (`cs`) on a layout foe
  reaches no one.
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
- **Other mods.** For its foes the server installs Daggerfall Enemy Expansion and MUDEX. For its loot it installs
  the page's loot hooks, Foraging and the Items mod among them (`lootRolls.js`). Roleplay & Realism, which every
  online client loads, adjusts a weapon's hit chance and damage there (`installRoleplayRealism`). The server's
  rolls do not.
- **A restart.** A game server that starts again has no keeps, so each dungeon's next build stands every foe and
  mints every pile again. A worker that dies loses what changed in its rooms since their last drop.
- **A search's find.** A `srch:` container stays with the relay's seat, as the server runs no search.
- **Stored pieces.** The server stores no pieces. It refuses a claim on a stored piece (`sp`), and a shaft lodged
  in a body is not in the body's list.
- **A claimer's health.** The server reads a seat as standing while its shadow is anchored. It holds no seat's
  health, so it cannot tell a dead player from a live one while the shadow stands.
- **The open zone.** The server rolls every base outside the open zone (`wild`, `ring`). Its dungeons lie past the
  Bay, which the server does not build yet. When it does, the server's place must read the zone's ring.
- **A closed socket.** A client that the server judged keeps the room's loot the server's for the visit. While its
  socket is closed, its takes reach no judge and lapse, and the piece goes back in the list.
- **A seat with no realm character.** It gets no bonus, and its client shows none. Its grant has `ci` null. The
  grant feed records only a character's grants, so it drops this one.
- **A read that never answers.** A seat whose record's read is refused, or does not come, gets no bonus while it
  stays.
- **A take, then a leave.** A take followed by a leave within one round trip loses the granted piece.
- **A bonus after the open.** An open window never composes again, so a bonus that comes after a window opens
  shows at the next open.
- **The grant's id.** `grantUid` is a hash with no key, so anyone can work out a grant's id. It names a grant and
  proves nothing; the feed's signature is the proof.
- **Past the Bay.** The server lays out only dungeons it finds by their MAPS.BSA map id, the Bay's own data
  (`bayLocationOf`). A dungeon past the Bay gets foes once the server builds it.
