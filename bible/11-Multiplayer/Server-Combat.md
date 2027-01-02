# Server Combat

How the game server runs a dungeon's foes, judges the blows on them and by them, and owns their loot. It runs only
when the server starts with `GS_FOES=1` and the player joins it. A page joins with `?gs=`, or on the relay's word: a
relay whose `GAME_SERVER_FOES` names the server says so in each welcome. Without that, a dungeon's foes run as
`Multiplayer.md` says: the room's host steps them and every other client stands them as puppets.

The server stands the foes and steps their AI on its own walls. It rolls each melee blow a player claims on them,
and each melee blow a foe swings at the seat it hunts. It flies and rolls every arrow, a player's and a foe's
(Shots, below). It also stands the encounter that breaks a player's rest. It lands each spell a player casts at its
foes, and it casts its foes' spells. It flies each spell's missile, both ways (Spells, below). It owns the dungeon's
loot: each body's and pile's list, and every take (Loot, below). It counts each player's health there (A seat's
vitals, below).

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

**The day's foes.** Every roll of the list, its kinds, groups, marks and stronger foes, takes one seed
(`foeRosterSeed`, `src/systems/dungeon/foeRoster.js`). In a player's own copy of a dungeon it is drawn from the
dungeon, the copy's owner and the UTC day the roster stood on (`rosterDay`). So two players meet different foes in
one dungeon, each meets the same foes there all day, and a party meets its leader's. A room all players share, a main
story dungeon, Privateer's Hold and the crowns' castles take the dungeon's LocationId, so their foes are always the
same. The page draws the same list from the key of its own room. Where a page's day turned a moment before or after
the server's, the server's kinds stand on the page too.

**A group's dungeon** (`game-server/src/groupStand.js` `RoomGroup`, `src/systems/party/groupStand.js`). In a
player's own copy of a dungeon, the room counts the members of one party who stand in it, once a second, on the
relay's word of who shares a party. Each player past the first gives every foe half its health again, and its blows a
tenth more, up to `PARTY_MAX` players. A strong foe far from a city takes as many more hits. A foe that is hurt
keeps the share of its health it has. The size only rises. The room keeps the largest of the day, and so does each
member's carries (`groups`), by dungeon and day. So a member who comes back alone, or with others, finds the
dungeon as hard as it was. The next UTC day it starts at one again.

A room all players share, a crown's castle, a building and the open world stand for no group: there the players who
fight a foe weigh its blows. A foe whose record names its level, a player's ally and a staff event's mini boss keep
their own strength. A foe led into another room stands at the health that room's group gives it.

**The marks.** The room picks each foe's elite and champion marks before its roster is built (`RoomLoot.mark`,
Loot). Each foe then wears its own before its kit, as the client's build puts them on. The rule is
`wearDungeonMarks` (`src/systems/dungeon/foeMarks.js`), which both sides call. An elite takes its health, its
damage and its boss traits. A champion takes its trait's health, damage and speed. A foe that stands again, and a
room built from its keep, wears the same marks. A mark its kind refuses, such as a champion below
`CHAMPION_MIN_LEVEL`, is no mark: the stream does not say it, and the loot does not roll it.

**An Elite dungeon.** It stands three foes at each record before the marks are picked, or what its dungeon pack says
(`src/world/spawnedDungeons.js` `eliteFoesAtMarker`), the record first
(`game-server/src/eliteStand.js`). The copies are placed by the client's own `expandEliteEnemies` and
`eliteCopyRays` on the room's walls, so the count at each record is the page's. The same mark rule then doubles
each other foe of it.

**Mixed groups.** Before the marks are picked, any dungeon's groups of one kind are mixed over their kin by the
client's own `mixFoeGroups` (`src/characters/foeGroups.js`; `04-Characters/Characters-Arc.md`, Mixed groups). It draws by
the roster's seed at its level, so an Elite dungeon's three at a marker are three kinds.

**Far dungeons.** In a dungeon far from a city, some of the mixed foes then become stronger creatures, and more of them
are marked champions and elites, by the client's own table (`src/characters/farFoes.js`;
`03-World/Far-Dungeons.md`). The room keeps its grade as `farGrade`, and its loot is rolled at it. The strong ones stand
at the rows of their kinds (`standInDungeon`).

**A spawned dungeon.** A dungeon the world stands on a Bay pixel with no MAPS.BSA row has an id of its own: the
spawns' lane over the pixel. `game-server/src/madeDungeons.js` builds it as its page does. It reads the same
location index, picks the same template by the world's roll (`pickTemplate`) and clones it under the pixel's id,
dressed as where it stands (`synthesizeDungeonLocation`). A curated block it lays comes from the port's own blocks
on the world-data door (`installCuratedBlocks`), once a thread. The server reads no ground, so it builds a spawn
wherever the roll stands one and no location stands.

**A spawn past the Bay.** A spawn the world stands past the Bay has its id in the world's spawn lane, over the
world pixel's key. Its page dresses it off the continent it traces at boot, so the server installs the same one for
its thread first (`game-server/src/serverTamriel.js` `tamrielReady`): the lore land seamed to the folder's own Bay by
the page's own `preloadLoreTrace`, with its fit. The install reads the Bay's land, heights and regions. If it fails,
from a missing file or a fault, the thread logs why once and builds nothing past the Bay. The level source waits for
the install before it builds such a room.

`worldSpawnAt` reads the pixel's region, politic and climate through the maps composed as the page composes them, then
clones the same template. It refuses a pixel at sea, past the Veil or on Cyrodiil's tiers, where its page stands no
spawn. A day's room is laid from that day's roll, as its page lays it (`src/world/dungeon/spawnOfDay.js`).

**A lair past the Bay.** A lair stands on its cell's one site, and its id is the lairs' lane over the cell. The
server reads it from the page's own place host (`createTamrielPlaces` `lairLocationAt`), handed what the world host
hands it at boot (`game-server/src/pastTheBayLairs.js`). The game's rows give the lairs' templates, their count on
each of the Bay's climates and each dungeon type's blocks. The maps are composed as the page's, the coasts dilated,
and each location's neighbourhood is smoothed. A lair's pick reads the Bay's land through both, so one changed
pixel could move a cell's pick. The host is made once a thread, after the continent, in about 1.5 s; a lair then
takes under a millisecond. It stands no lair where its page stands none.

**A capital's castle.** A capital's centre holds its castle: a Bay palace's halls under the port's own names
(`src/world/capitalCastles.js`). The server builds it under the capital's id with the page's own halls, a castle's
dungeon type, its province's region and `capital`, which keeps it whole (`capitalCastleAt`). The halls' copies go
on the world-data door by the page's own rule (`registerCastleBlocks`). The castle's guards keep the peace; its
border blocks' foes fight. Its climate only picks the page's textures, which the server does not draw. The other
dungeons the port makes keep their seat (Open).

**The arena's undercroft.** The fighters' hall under the colosseum is the stair's own record under Daggerfall city
(`undercroftAt`), laid whole. The server stands the page's own list (`undercroftFoes`,
`src/world/arena/arenaUndercroft.js`): the hall's chained beasts first, then the keep's foes at the markers past
the hall's reach. A chained beast hunts nobody. A blow on it wakes nobody, and the yield floor holds it at 1, so it
leaves no body. The undercroft has no champions. The Imperial City's arena shares the room. The record's blocks,
type and ids are the undercroft's own, so the foes are the same under either city. A practice bout in the training
pit stays its page's own (Open).

**An Ocean Hole's abyss.** The abyss is the world's template for its pit, cloned under the abyss's name
(`abyssAt`), laid out at the size the template draws, renamed and flooded (`levels.js` `drownAbyss`). Its foes are
the page's by index: drawn by the dry layout's water, the flame foes destroyed for good, some swapped for the deep's
kinds and the aquatic quota kept (`game-server/src/abyssFoes.js`). A rest's roll there passes the same verdict, the
fires go out, and each container's list takes the abyss's loot upgrade (`game-server/src/abyssLoot.js`).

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
steps on the client's own `EnemyAI` and `EnemyAttack` with the hunted seat's senses (`senseBag`), so it finds a body
by sight, by hearing once found, or by a failed Stealth roll. A room with no placed body holds its foes still.

**A room that throws.** `RoomTable.step` steps or drops each room inside its own guard. A room whose step or drop
throws is logged once every `ROOM_FAULT_LOG_MS`, with the throws since, and the thread's other rooms step on. A
room its drop let go keeps no count of its throws.

**The brain's clock and boards.** The tactics brain reads one clock (`src/ai/tacticsClock.js`). One `RoomTable`
runs a thread, so its `step` ticks that clock once a tick, before any room, by the tick's own step capped by
`foeFrameDt`. A server foe's target always reads as the local player, so `RoomFoes.step` runs each foe's brain
inside `withTacticsScope` (`src/ai/tactics.js`) for the seat it hunts. Each seat then has its own
`TACT.MELEE_TOKENS`, as each player has on a client host, and no room shares a board with another. A foe that
turns to another seat, loses its seat or dies gives back its place on the old seat's board at once. Its brain
still steps, so a token left there would never go stale.

**A companion's blow.** A crew hand or a sworn revenant stands on its player's own client, so the server holds no
body for it. While the server runs the foes, that client sends each companion swing that reaches a layout foe, a
rest encounter or a held foe as an `ally` frame: in a dungeon once its own roll hits (`src/scenes/gsFoesHost.js`),
in a cell and a building as the swing comes due (`src/scenes/gsFoeCasts.js` `companion`). The frame names the foe,
the companion's number, its species and its feet, and a sworn revenant's record id (`rv`), since two sworn ones may
share a species (`src/scenes/gsAllyFrame.js`). It carries no damage, and no rank, star or kit. A corpse spell (`cs`)
at a server foe's body is dropped, as the server runs no corpse prefab.

**A companion's roll.** `game-server/src/allyBlows.js` `AllyBlows.blow` judges the blow and rolls it with
`calculateAttackDamage` from a stand-in. The stand-in is that species built at the seat's level with the
roster's kit, as DFU rolls one foe's blow at another (`EnemyAttack.cs` `ApplyDamageToNonPlayer`). The blow lands
as the seat's own (A landed blow and a kill): the foe turns on the seat, and its blows come off the seat's count.

**A sworn revenant's roll.** Its stand-in also wears its strength: its rank, its Blade's stars, a Devoted one's
loyalty and the kit its player gave it. One rule lays it on the page's body and on the stand-in
(`src/systems/revenant/swornStrength.js` `applySwornStrength`). The numbers come from the seat's record alone.
`game-server/src/swornRecords.js` `recordSworn` reads the save's sworn revenants by the page's own law
(`mergeRevenants`), which holds each to its bounds. A blow's `rv` picks one of them, and only one of the blow's
species. When the seat's record is read again, the next blow builds the stand-in again. The stand-in's blows wear
its own copy of the weapon, so the save's weapon keeps its condition. A crew hand names no record. It swings as a
plain one of its species, and so does a revenant the record does not hold yet.

**A companion's kinds.** The server stands only a species the seat's companions may be (`companionKinds`): each
crew hand ashore in its record, each hand on a boat's roster and each sworn revenant (`recordCompanions`), and each
held revenant that knelt to the seat since (`ledRevenant.js` `noteOath`). So a hand taken ashore, or a revenant
sworn, after the record was read fights. Under `GS_DECLARED=log` a blow on a held foe by any other species the
server can stand is rolled all the same, and the log names it once each `ALLY_TOLD_MS`. Such a blow is a called
striker's, not the player's own work (Kills no work is proved for). Under `refuse` it is refused.

**A companion's judgement.** A seat holds at most `COMPANION_SLOTS`
numbers, and a new number takes the slot of one idle for `ALLY_IDLE_MS`. A number keeps its species and its
revenant. A revenant stood again under a new number keeps its swing bank and gives its old number back. The blow
spends the seat's own `HIT_HZ_MAX` bank. The feet must stand within the leash, `CATCH_UP_M` plus
`ALLY_LEASH_SLACK_M`, of the believed body. The foe must stand within `MELEE_DISTANCE` plus `ALLY_REACH_SLACK_M`
of the feet across the ground and `ALLY_UP_M` in height, along its trail, with no wall between their chests. Each
companion banks `ALLY_SWING_BANK` swings, refilled at its species' quickest attack (`allySwingS`). A refused blow
lands nothing. The log says so once each `ALLY_TOLD_MS`, and the seat's leave line counts each reason.

**A companion's shaft and spell.** A shaft that meets a foe carries `sh`. The server takes it from a kind with a
bow attack alone, from feet within `HELD_SHAFT_M` of the foe with nothing between, and rolls it on the stand-in's
bow as the seat's shaft. A dungeon's foe shaft reaches the damage door as a shaft (`hurtFromFoe`'s kind), so a
companion's goes up with `sh` there too (`gsFoesHost.js` `gsAllyOf`). A companion's spell carries `sp`, its stock
index, and no number. It goes up for each foe it met that is the server's: a layout foe, a rest encounter or a held
foe (`gsFoeCasts.js` `spell`). An area asks from the cast engine (`hostMagic.js` `applySpellToFoe`), and a bolt or
a touch from the dungeon's missiles (`gsDungeonLed.js` `spell`). The page lands none of it on the foe.

**What a companion's spell gives it.** The server holds no body for a companion, so it lands the foe's half of a
Transfer spell alone. The page rolls the companion's own half, on a copy of the foe (`gsFoeCasts.js`
`landTransferGain`).

**A companion's spell on the server.** The stand-in is built with its kind's spells (`assignEnemySpells`), and the
server lands the spell from it. It refuses one the stand-in does not hold, or holds for itself alone. It judges the
reach by the spell's own range (`allyBlows.js` `_carries`). A touch reaches as a swing does, and a bolt as a shaft
does. An area about the companion reaches `EXPLOSION_RADIUS` and `ALLY_REACH_SLACK_M`, with nothing between. An area
at range flies as a bolt, and its blast also reaches a foe out of sight beside one in its flight, within
`EXPLOSION_RADIUS` and `FOE_CAST_SLACK_M`. A cast spends one swing of the companion's bank (`_casts`). A blast comes
as one frame a foe, so its frames within `ALLY_BLAST_MS` are one cast: each foe once, within `REACHED_WIDTH_M` of
the first. The room runs the spell's rounds (`spells.js` `_hold`).

**A quest's foes.** The server runs no quest foe's brain. The quest's owner spawns and steps its quest foes on its
own client, on its own lane (`Multiplayer.md`), and its party stands them as puppets. The server holds each one
(Held foes, A dungeon's loose stands): its health, every blow on it, its blow at a player and its body's list.
The kill and the injury still credit the owner's quest, which drives its own foe. Until the server answers the
ask, and for a kind it does not hold, the foe is its owner's as in a room a client hosts. A quest foe and the
server's foes each hunt a player on their own. A quest's things stand only in a room built whole
(`questMountsHere`). For a dungeon drawn smaller, that is a room a client hosts (The relay in a server dungeon).

**The cost.** Measured on the dedicated box with one body in the room: the cemetery (`dungeon:m131233`, 16 foes)
costs about 0.05 ms a tick at p50 and 0.22 ms at p99. The castle (`dungeon:m9570447`, 103 foes) costs about
0.18 ms and 0.39 ms. Each foe's sprite machine (A foe's blow, below) adds about a tenth to a tick. A full foes
frame for the castle is about 10 KB, and it goes every `FOES_FULL_MS`.

**The cost of a full room.** Measured on the box in the castle with 8 seats, with spells, shots and loot all on.
A tick is the room's foes step, the loot's flush and the foes frame, as `Room.stepFoes` runs them. The room's
cap of 64 missiles stays in the air, half of them arrows and half spell missiles, each landing through its own
path. With every foe alive, a tick costs about 2.3 ms at p50 and 3.5 ms at p95, and about 2.2 ms with no missile.
With half the foes dead and every container opened, it costs about 1.0 ms at p50 and 2.1 ms at p95. The missiles
add under 0.1 ms at p50. The box was near idle while it ran.

**The cost with every check on.** The same room, with each seat's lag at 100 ms, so each wind-up at a seat is held
(A foe's blow). Each seat strikes once a second with a Shock dagger, its shafts carry a Shock bow's spell, and it sends
a report every fifth tick to its health count under `enforce` (A seat's vitals). With every foe alive and 64 missiles
in the air, a tick costs about 2.3 ms at p50 and 3.6 ms at p95, against 2.3 ms and 3.5 ms with none of these. With
half the foes dead it costs about 1.0 ms and 2.1 ms, as without. With half the seats dead it costs about 1.6 ms at
p50, since no foe hunts them and the server refuses what they send.

## A melee blow

A client sends `{ t: 'hit', i, kind }` for each layout foe its swing connects with. The server reads it with
`src/net/gsWire.js` `readGsHit`; a malformed one closes the socket with 4002. `RoomFoes.hit` then judges it:

- **The seat's rate.** A seat lands at most `HIT_HZ_MAX` blows a second on the room's foes, as the relay holds
  a peer's blows.
- **The reach.** The foe must stand within `WEAPON_REACH` plus `MELEE_SLACK_M` across the ground of the body the
  server believes, and within `MELEE_UP_M` in height, or that near from the body's eyes to the foe's middle, as
  the page measures (`sight.js` `swingNear`). The test is made against the foe's place now and at each of its
  last `TRAIL_TICKS` ticks, since a client strikes the puppet it sees, which trails the server's foe.
- **The line.** The body must see the foe: a ray from its chest or its eyes to the foe's chest or its middle
  meets no wall (`sight.js` `bodySees`). The page swings at a foe whose middle its eye sees, so a table
  between the two refuses nothing.
- **The swing.** A seat banks at most `SWING_BANK` swings against one foe, one for each hand, refilled one every
  `SWING_FLOOR_S`: the quickest swing the shared weapon machine allows. A sheet that holds a pair refills one every
  `SWING_PAIR_FLOOR_S`, the pace of its flurry (`seatHands.js`). The hands are read at each swing, so a pair taken up or
  put away during a visit changes the pace at its next swing. A fighter in a fight between players keeps the older
  floor (`PVP_SWING_FLOOR_S`).

**A refused blow.** The seat's leave line counts its refused blows by reason (`BLOW_REFUSALS`,
`game-server/src/refusalTally.js`), as it counts its companions' and its shots'. The log says the first of each
reason, then at most one each `BLOW_TOLD_MS`, with the count so far. An out-of-reach one says how far the foe stood
from the body the server believes. A blow on a number the server holds no standing foe by is no refusal. The leave
line counts those apart, on a foe the server does not hold and on a fallen foe, and the log says how long ago a
fallen one fell. Its page still shows such a foe standing, and no blow takes its health.

**The swing watch.** The swing's rate above is one for every character. The server also times each blow against its own
character's swing, and only logs what it finds (`game-server/src/swingWatch.js`). The time is the page's own law
(`getMeleeWeaponAnimTime`) on the seat's record and the weapon the blow named, its Flurry with it
(`06-Systems/Damage-Affixes.md`). It adds what the record cannot show yet:
War Rhythm and Cyclone for their time, the Courier's Haste after a kill, Frenzy at the health the server counts,
and a curse at its best. A blow may come `SWING_EARLY_SHARE` sooner than that time, and the rule never
asks for less than `SWING_LEAST_S`. Only a seat on its character's record is watched.

**Its lines.** Each is `swing watch: ` and one JSON object. `quick` is a blow that came sooner, at most one each
`QUICK_TOLD_MS` a seat: the weapon, the character's own time, the least time, the time between the blows, and the
Speed, Strength, bonuses and path it was read from. `visit` counts the seat's blows as it leaves: `judged`, `quick` and
`untimed` (a weapon in neither hand of the record). `fault` is the seat's first error, which never costs it the blow.
Not in the time, so left to the slack: a dish's Speed, a festival's, a Quenched blade's, the Mace of Molag Bal's
Strength and a Cyclone that hit nothing. A gate boss's blows, a duel's and a skill's uses are not watched. Grafana
reads the lines with the balance log's query (`05-Combat/Balance-Log.md`, Reading it) and this prefix.

A blow that passes is rolled with `calculateAttackDamage` (`src/combat/formulas.js`) from the seat's own sheet
and its weapon, with the seat's paths (`rollAsSeat`, A seat's paths, below). The sheet is
the character's record, or for a seat with none the raised or the stock sheet (The seat's sheet, below). The
client's own number is not used for a melee blow.

**The hand's piece.** The record holds the hand the character had when it was read, and a blade drawn from the pack
since moves no read. So a melee `hit` names the piece its swing struck with: `w`, its `[template, material]`, and `u`,
its id where it has one, or `bh` 1 for the bare hand (`gsHand.js` `hitHand`). The blow rolls with that piece where the
record's pack holds it, by its id, else by its kind and metal (`game-server/src/seatHand.js` `handWeapon`). A piece
the pack does not hold, a bow, a hit that names nothing and a seat with no record roll the record's right hand. The
bare hand is a fist, or the wraps that hand holds. A pair's off hand rolls with its own piece, so its own strike
spells, and the off hand's share.

**The worn hand.** Once the server holds what the seat wears (Server-Character.md, What is worn), a named piece is
looked for among the pieces its page last put in the hands, and a shot's bow too (`shots.js` `shotBow`). So a bow
in the left beside a blade, as Bow Left Hand With Switching holds them, stays in hand. While the page holds a piece
with no id in a hand, the record's pack stands.

**The swing's terms.** The roll takes the page's own swing options (`game-server/src/seatSwing.js`), each held to
what the server knows. The `hit` names the swing's way (`sw`, a place in `GS_SWING_WAYS`), a pair's off hand
(`oh`), and a technique (`tc`) with its press's number (`tu`), sent by `src/net/gsSwingTerms.js`. The backstab is
the server's own reading of the foe's back to the body it believes (`seatBehind`, `backstabSkillOf`), as a shaft's
is. The way's modifiers are `playerAttackOptions`'; an off hand counts only where the record holds a pair.

**A technique's blow.** A technique must be the line on the weapon that struck (the gauntlets' when bare) or the martial
path's signature for its family (`swingTechnique`). It waits out its cooldown on the seat's technique clocks, which its
bow's share. One from a pair's off hand names both (`tc`, `oh`) and takes the off hand's share too. The
blows of one press come within `PRESS_MS`, each foe once, and Skull Crack's or Haymaker's one foe alone. Its strike,
to-hit, multiplier and fatigue are the page's (`swingBlow`), and it reaches by its own reach (`techniqueReach`): a
Whirlwind's ring, a Lunge's lane. A name the record cannot carry is rolled plain and logged once.

**A technique that acts by itself** (`game-server/src/seatZones.js`). For the six that a gem alone gives the page sends
no blows. It says once that it used one (`gem`, `tc`), and the server runs it on the body it holds, at the room's pace,
by the same steps as the page (`src/systems/specialGems/zones.js`). It waits out its cooldown on the seat's clocks, and
one that the record does not carry is dropped. Each hit is answered with a `blow` frame whose `zh` says whether it was
the first on that enemy. A boss the relay runs takes one whole, as one blow, if it is in reach at that moment.

## The seat's sheet

Every melee blow the server rolls reads the seat's sheet: as the striker for the seat's own blow, and as the target
for a foe's. `game-server/src/sheet.js` `standSheet` gives a seat its sheet when it is welcomed.

**The record.** A realm character's sheet is its record, restored and folded as the client folds it
(`game-server/src/character.js` `recordStats`). The server reads it from the character's home on the relay first
(`GS_HOME_URL`), since the home holds the page's newest save, and waits `SEAT_HOME_WAIT_MS` for it
(`Server-Character.md`, The record the game server reads). When no home holds the character, it reads the account
service's record, and a hello waits `SEAT_WAIT_MS` for that. A seat in a player's house asks the service as well, for
the pieces taken out of the house.

**Keeping the record.** The server keeps the last `RECORDS_KEPT` records it read, by character, the newest save of
each. A record read before stands only while the service is not reached. A refusal or another error answer stands none: a client can make the service refuse its
read, and the kept record may be older than the realm's. A read the hello stopped waiting for goes on for
`SEAT_LATE_MS`. When a new record comes, it becomes the seat's sheet. When a refusal comes, the seat stands as a
refused read does.

**The online layer.** A record's sheet wears the layer its page lays over the save's maximums online
(`src/systems/renownLayer.js`): Renown's health and magicka at the Renown the token signs (`lv`), and the level's
floor of health from the record's class, level and Endurance (`src/systems/levelEven.js`). The record's sigils and
sets wake at that Renown too (`wearRenown`), so a set's two-piece stats are on the sheet.
`game-server/src/seatLayer.js` `wearLayer` lays it at the welcome, on a record that comes late, and on a sheet read
again (`seatReread.js`). So the most health and magicka the server allows a seat is what its page shows. A token
that signs no Renown lays none, as its page is then offline. A sheet with no record wears none.

**The metal a blow needs.** A foe's blade or arrow under a target's `minMetalToHit` hurts it less, or not at all
(`src/combat/formulas.js`). The page writes that field in the save, so a record's sheet does not read it. The sheet
takes it from the record's own curse instead (`character.js` `curseMetal`). A werewolf in its own shape needs iron,
the beast and a vampire need silver, and any other character needs no metal.

**A seat with no record.** A seat has none when:

- its token names no realm character in play (`rc` is not 1): one the realm does not hold, one not in play, or
  none. The relay refuses a token whose `rc` is 0, but the game server seats it.
- the realm holds no save of it yet: a character born or brought in whose first checkpoint has not landed.
- the service refused the read or gave another error answer. The service takes 60 seat reads an account in each 15
  minutes, and anyone with the token can spend them.
- the service was not reached, and the server kept no record read before.
- its save does not restore.

**Waiting for the record.** On a game server that reads records (a seat source), no claim stands for a seat with
none. Its body runs on the stock body's motor stats: Speed 50, Running 30 and Swimming 30, with no jump boost and no
longer stride. A
claim under them stands (`game-server/src/seatUnread.js` `unreadStats`). Where the server runs the room's foes, the
seat sees them but stands out of the fight and the loot (`unserved`): its blows, casts, takes and reports are
refused, and no foe strikes it. Its read goes on, and it is asked again at `UNREAD_ASKS_MS`, about a minute and a
half in all (`holdUnread`). When the record comes, the sheet, the level, the body's stats and the count are the
record's. The page is told the stats (`stats`), and the count joins again. The sheets below stand only on a server
that reads no records.

**The raised sheet.** A seat with no record stands on a fresh character with bare hands (`stockSheet`) raised to
its level (`raisedSheet`). Every skill is what Daggerfall gives a class character of that level: 30, and 5 more a
level, to 100 (`skillsLevel`). Its Strength, Agility and Luck are 50 and its other attributes 0, Speed and
Endurance among them, and it wears no armour. The level is the token's `cl`, but only beside its `wa`
(`sheetLevel`). The judge writes both at one checkpoint, so `cl` is then the level it trusts. Before a judged
checkpoint, `cl` is the level the client gave at the character's birth, so the seat stands at level 1. So does a
token with no `cl`. The token's `lv` is the character's Renown, not its level, so neither the raised sheet nor the
roster reads it.

**A refused read.** A judged character (`rc` 1 with a `wa`) whose read the service refuses stands on the stock sheet:
level 1, bare hands, every skill 30 and the stock attributes. Its claim is not read. The judge signs `wa` only beside
a record, so the refusal keeps from the server a record the realm holds. The raised sheet stays for a seat whose read
went unanswered, which a client cannot cause, and for a judged character whose save does not restore. A seat on the
stock sheet sends no uses, and no foe rolls its language (`Server-Character.md`, Before the record).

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
own. On a server that reads no records, a seat also moves on the stats its hello claims, unbounded (`boundStats`).

## A landed blow and a kill

A landed blow turns the foe on the striker (`makeEnemyHostileToAttacker`). If the foe stood passive, every foe in
the room turns hostile with it (`makeEnemiesHostile`, `src/scenes/hostCombat.js`). Damage comes off its health,
and the striker is counted as one of the players fighting the foe (`noteFighter`). At zero it dies, and its record
names the killer's relay id in `v` for `KILLED_BY_MS`, as the client host's record does. The killer's client then
credits the kill and stands the corpse as it does for any room host's foe.

**The balance log.** Each landing (`RoomFoes._land`), each foe's blow at a seat (`RoomVitals.harm`), each guard
allowed and each death also feed the balance log (`balanceLog.js`, `05-Combat/Balance-Log.md`): the blow's roll,
its steps and what landed, summed into one line a kill, a death and a visit. It changes no blow.

**The answer.** The record of each layout foe a seat's blow changed goes to every seat as soon as the seat's
frame is read (`Room.answer`, `RoomFoes.struck`), in a `foes` frame of its own. The stream's next turn does not
say it again. So the striker sees the health its blow left after one trip to the server, not after the wait for
the stream's turn as well. A rest encounter's foe waits for the stream.

**The verdict.** Every `hit` is answered to its seat alone with a `blow` frame, ahead of that record
(`RoomFoes.hit`): `d` the damage that reached the foe's health, 0 for a miss; `no` for a blow refused, for its
rate, its reach, its line, its swing or a foe that is dead; `pz` when the blade's dose was spent; and `q`, the
number the `hit` carried. A blow that took health says `cr` when its critical strike came up and `bs` when it
was a backstab. The roll is heard for these (`rollNotedAsSeat`, `rollWords` in `game-server/src/seatRolls.js`).
The seat's page plays the blow from it (How the client shows it).

**A shaft's verdict.** A seat's shaft that meets a foe is answered the same way, when it lands
(`RoomShots._shotHit`): a `blow` frame with `sh`, the shot's number, in place of `q`, and `cr` and `bs` as a
swing's. A shaft that meets no foe says nothing.

**A blade's dose.** The dose is on the server's own record of the seat's right-hand weapon. The roll spends it on
the first blow that takes health (`onInflictPoison`), and the foe makes its saving throw on the server's dice
(`_dose`, `inflictPoison`). A foe the dose takes on is held for its rounds as a foe under a spell is
(`RoomSpells._hold`), and the rounds' harm is the seat's. The page's blade loses its dose when the verdict says
`pz`, and not before.

A `hit` of kind `arrow` is refused, since the server flies each shot itself (Shots, below). One of kind `spell` is
refused, since a spell lands from its `cast` alone (Spells, below). Any other kind is refused.

**A foe's boss traits.** A foe with boss traits answers each blow, shaft and spell through the client's two doors
(`src/systems/bossTraits.js`), on the server's entity. The striker's half (`bossStrikeAt`) resists a seat's blow by
its kind, its weapon and its element. A foe's own spell on another foe is not resisted. The owner's half
(`bossTakeAt`) takes the curb and the ward's part, and a seat's blow starts the wrath's clock. A blow's thorns are
its striker's client's, at its own swing. The traits' clock (`tickBossClock`) ticks once a tick in
`RoomTable.step`. A wrath come due turns in the foes' step (`bossTraitsTick`), struck or not. A traited foe's
record carries its wrath and its ward's share (`bw`, `bv`, `traitWire`), as a room host's does.

## The seat's relay id

The hello's `id` names the seat in the foes stream: in a foe's `g`, a kill's `v` and a soul trap's `j`. The identity
token does not carry the relay id. The relay binds each id to the page that first named it, which the game server
cannot see, so the relay vouches for it. The welcome of each room the game server takes (a dungeon, a building, a
cell of the open world: `gsPassRoom`) carries `gp`, a pass sealed with `GS_PASS_KEY` over the
account, the realm character, the room, the id and an expiry two hours on (`src/net/gsPass.js`,
`server/src/gsDungeons.js` `gsPassFor`). The page keeps it with its room (`src/net/online.js` `gsPass`) and sends it
in the hello as `pass`.

Outdoors a page holds a socket in each neighbour cell. Each cell's pass is kept with that cell's socket, so a
crossing that makes a neighbour's socket the page's own brings that cell's pass with it. A seat with no pass for its
cell is named nobody: its held foes name no owner, so no page binds a puppet of them, and its kills name no killer.

With the key set (`game-server/src/seatPass.js`), the main thread takes the id only from a pass that matches the
token's account and character and the hello's room. It puts that id on the hello a room worker gets, with the token's
signed level (`cl` beside `wa`) (`game-server/src/pool.js`). A hello with no such pass is welcomed, named nobody, and a
refused pass is logged (`pass:`). The server also spends each token once across all its rooms. Without
the key, the hello's `id` is the client's word on a socket its token proved. With or without it, a token that names a
character the realm does not hold (`rc` 0) is closed, as the relay closes it.

**The pass as the door.** A token proves who a player is, not that the relay let it into the room. So with the key,
a seat whose hello opened no pass stands out of its room's fight and loot (`game-server/src/seatPassGate.js`): its
welcome goes as any other and its page sees the server's foes, but the room refuses its blows, shots, casts, asks
and claims, lands no foe's blow on it and counts none of its uses, as for any seat out of the fight (`unserved`,
`game-server/src/seatVitals.js` `out`). A pass for its account, character and room that opens later, in an `id`
frame, lets it in, whatever id it names. A page whose hello beat the relay's welcome sends that frame as soon as the
pass comes, so an honest player is held out for that moment. Each hold and each lift is logged (`pass:`).

An id another seat of the room answers to names nobody, at the hello and at a renewal, and the seat that holds it
keeps it. The welcome's `id` is the id the seat answers to, or null.

The seat follows the online session's id. When that id or the relay's pass for it changes, `src/scenes/gsShadowHost.js`
sends an `id` frame with the pass on the same socket, with no new hello or token. A pass comes after the hello when
the game server's welcome beat the relay's. `game-server/src/seats.js` `renewSeatId` reads the pass on the seat's own
thread and answers `{ t: 'id', id, ok }`: the id the seat answers to now, and `ok` 1 when it took this one. The foes go
on hunting the same seat, and the next frame names the new id in `g`. A kill names its killer's current id in `v`, as
the foe holds the seat, not its id. A malformed id closes the socket with 4002.

A seat named nobody runs no kill of this player's as its own. So the page asks the relay for its pass again, a `gp`
frame (`src/scenes/gsPassAsk.js`), when the server names the seat nobody after a hello or an `id` frame that carried a
pass, and when its pass has `GS_PASS_RENEW_S` (an hour) or less to run. The session asks only a relay at
`GP_RELAY_MIN` or later (`askGsPass`), as an older one closes the socket on a `gp`. The relay seals a fresh pass for
the account, character, room and id the socket's hello proved (`gsPassAgain`). It answers `{ t: 'gp', gp }` on that
socket alone, at most once in `GS_PASS_ASK_MS` (30 s), and counts an ask inside that wait as junk, as a page never
sends one.

The session's `gp` handler keeps the new pass, and the shadow host sends it up in an `id` frame. The page waits
`GS_PASS_ASK_MS` and `PASS_ASK_SLACK_MS` (2 s) after an ask, twice as long after each next one, up to
`PASS_ASK_MAX_MS` (10 minutes), until the server names the seat. The server reads the new pass as it reads any: a
run-out or forged one still names nobody.

The page asks its token minter for the game server's token under one room, `GS_TOKEN_ROOM`. The minter hands it
the game server's own token, which the mint answers beside the relay rooms' one, and the game server refuses a token
minted for a room or a home (`06-Systems/Accounts-And-Cloud-Saves-Arc.md`). A hello that carries a token marks it
spent there, so a reconnect gets a fresh token and is never refused its own. A mint that gives no
token lets the room go, and the host mints again after `RETRY_MS` or the minter's own hold (`coolMs`), the longer,
and up to half as long again, so pages that failed together do not ask together. It says the failure once a streak.

## A respawn

Once each `RESPAWN_SWEEP_S`, the tick sweeps the room's dead foes with the sweep a client host runs
(`src/systems/dungeon/dungeonRespawn.js` `sweepRespawns`). A foe that fell `respawnMs` ago or longer is built again
from its layout record by the roster's own build: a new entity at full health on its marker, with its layout's
hostility, the room's level, its own gender and its marks. One sweep starts at most `RESPAWN_BURST` rebuilds, so
a room cleared at once comes back over a few seconds.

`respawnMs` is `dungeonRespawnMsAt` of the room's location, the time a client host gives the same dungeon. The
server's rooms are MAPS.BSA dungeons, the world's spawns, the lairs past the Bay and the capitals' castles, never the zone's, so it is a
regular or an elite dungeon's time. The clock is the tick's. A room built again from its keep (Loot) puts each kept death on its own tick's clock at its first tick.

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
- **The fighters' hall.** In the arena's undercroft, no ask is taken in the hall's reach (`undercroftHallNear`),
  where the page asks for none.

A refused ask is counted for the seat's leave line, as a refused blow is, and logged once a gap.

**The number.** A room numbers its encounters from 1, and comes round to 1 again past `GS_LOOT_NUMBER_MAX`,
the most a loot key holds (`src/net/gsWire.js`, `restEncounters.js` `_number`). A number an encounter of the
room still holds is passed over: a room holds far fewer than the bound, so one is always free. A container a
body left under the number goes as the number is given again. No ask is refused for the room's numbers, so a
busy cell that never empties stands foes for as long as it lives.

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
damage frame is the moment a melee blow lands, as on the client. Its shaft frame looses the foe's arrow (A foe's
shot, below).

At the damage frame, `RoomFoes.blow` judges the blow against the seat the foe hunts:

- **The reach.** `foeMeleeReaches` (`src/scenes/hostCombat.js`) on the body the server believes. It is the rule
  the client's dungeon asks of its own player: in sight, and within 0.25 m, or within the melee distance and the
  hit yaw.
- **The roll.** `calculateAttackDamage` from the foe's entity on the seat's sheet (The seat's sheet), with the
  weapon `chooseEnemyWeapon` picks. A seat with no sheet yet is rolled on the stock one. The foe's own
  `damageScale` is held out of the roll (`rollAtSeat`, `game-server/src/seatRolls.js`), since the struck client
  puts its copy's on once (How the client shows it). The roll still weighs the part of a blow past 30 points by that
  scale (`damageScaleHeldOut`; heavy harm, `05-Combat/Balance-Arc.md`). The hit is the server's, so the
  roll reads the struck seat's own
  hero miss cut (`seatThreatOf`) where the foe answers the hero (`answersSeatHero`).
- **The weight.** `partyFoeHits` by the players fighting the foe, and by no fewer than the group its room stands for
  (`fightersWeighed`; A group's dungeon). The fighters are the seats that landed a blow on the foe in the last
  `PARTY_FIGHT_WINDOW_MS`.

The struck seat alone gets a `harm` frame. A swing that does not reach is a miss, with `far` set.

**A telegraphed blow.** A foe of the tier winds up as it does on a client host (`Tactics-Arc.md`). The brain winds
up only at the player its host notes (`noteLocalPlayer`, `src/ai/tactics.js`). So before each foe steps, `noteSeat`
(`game-server/src/windups.js`) notes the seat it hunts: the body the server believes, and the view's yaw at the end
of that seat's last batch (`MovementShadow.yaw`). A waiting foe reads that seat's back by the same note. Each room
keeps its own live wind-ups (`withBlowRoom`, `src/ai/foeBlows.js`), so a wind-up in one room never holds back a foe
in another room on the same thread.

**Its landing.** The brain judges the landing on the seat's body. A seat out of the mark then is missed: its `harm`
has `far` set, and the foe overreaches. A seat still in the mark is struck. The brain looks at a landing on its own
beat, 16 times a second, so it lands up to a beat and a tick late, as a client host's foe lands up to a beat late.
The `harm` goes at the sprite's damage frame after the landing, never before it. `RoomFoes.blow` takes the brain's
verdict in place of the reach, and weighs the roll by the shape once (`blowScaled`). An elite archer's aimed shot
looses its shaft at the landing (A foe's shot).

**The hold.** A seat's screen shows a landing half a round trip after the server tells it. Its move reaches the
server half a round trip after that. So the server holds the verdict for the seat's lag. The main thread pings each
seat's socket every `LAG_PING_MS`, and the browser answers by itself (`pingSeat`, `game-server/src/seatLag.js`). The
seat's lag is the median of its last `LAG_SAMPLES` round trips. A wind-up the brain begins at a seat with a lag runs
later on the server by that round trip and `HOLD_MARGIN_MS`, at most `HOLD_MAX_MS` (`holdWindup`,
`game-server/src/windups.js`). Through the hold the brain reads the seat on its trail, `HOLD_MARGIN_MS` behind the
tick (`noteSeat`). The trail keeps where the body stood as each batch arrived, by the server's clock (`SeatTrail`).
So the landing is judged where the seat stood when its own screen showed it.

**A line that is gone.** A socket that answers no ping for `PONG_DEAD_MS`, twenty pings, is ended, and its seat
leaves as at any close (`pingSeat`). Any pong counts, however late, so a slow or stalled line stands. The main
thread logs each such end (`lag:`).

**What the hold leaves alone.** A seat with no measured lag is not held. An aimed shot and a charge are not held:
the arrow and the run are judged as they go. Nor is a pyre, whose blast no server foe casts. A foe killed in the
hold lands nothing, and nor does one whose seat leaves: its wind-up goes with it. The record tells the landing
unheld, so a client draws it on time, and through the hold the record tells the blow landed. The `harm` and the
foe's swing come after the hold. A held blow that strikes comes off the seat's count then, with its seed (A seat's
vitals). A seat out of the fight is no body, so no foe winds up at it, and one that dies in the hold is struck by
nothing.

**What a client draws.** The foe's record carries its wind-up as a room host's record does (`windupWire`, The
wire). Each client draws it on its puppet, as it draws a room host's (`applyBlowRecord`, `src/ai/puppetBlows.js`).
A client that joins halfway draws the rest of it. The struck client also judges its own feet, for its cues and for
what the landing does to it, but the `harm` decides the blow.

## A seat's vitals

The server counts each seat's health in the rooms it runs, so a client that ignores a blow is found out.
`game-server/src/seatVitals.js` `RoomVitals` (`RoomFoes.vitals`) keeps one count for each account and record's
character. `GS_VITALS` sets its mode (`VITALS_MODES`): `enforce`, the default, cuts a rise it cannot account for and calls a
death, and `measure` only counts and logs. `all` is `enforce`, and cuts magicka and fatigue too. Any other value stops
the server’s start (`vitalsFromEnv`).
`GS_ENFORCE` is apart: it makes the server the authority on where a body stands.

**Where it is set.** The beta sets `GS_VITALS` in `infra/realm/realm-stack.sh`, `enforce` unless its caller says
otherwise, and writes it into the game server's unit file. A server started with it unset enforces too
(`vitalsFromEnv`). `measure` is for a local check: an honest player's leave line names no rise past the credit and
no claim past the record (Measuring, below).

**The start.** A count starts full, at the record's maximum health with the online layer on it (The seat's sheet,
above). Each level the token signs past the record adds
`VIT_HEALTH_PER_LEVEL`, the best body's health a level (`healthCapAt`). A seat with no record gets `healthCapAt` at
its signed level. A count starts with its bank full: a credit of `VIT_PVE.bank` of its maximum. The first report
after a join rises no higher than the start.

**A blow.** A foe's blow or shaft comes off the count at the foe's own scale (`foeDamageScaled`), the one the struck
client puts on its copy. One blow never takes a full count to 0: it leaves 1, as the client's full-health guard does.
A foe's spell the server lands, and each round of what one left, keep the same rule.
The count keeps each blow: its word, what it took, the foe, the time and the count before it. The `harm` frame carries
`w`, the word of that change. For a seat that reports, it carries `ev` too, a new 32-bit seed from the server's random.

**Special gems** (`06-Systems/Special-Gems.md`). The server works the gems of the record it holds
(`game-server/src/seatGems.js`). Their guards lighten a hit before the count takes it. What they give goes through the
count as a heal does, and they step twenty times a second. An enemy's record tells its holds as one number (`gh`), a
shove (`gp`) and the copy that fools it (`gl`), so the page that leads it obeys them. What the page says of its gems is
held to the room: a dodged enemy stands within 12 m, a broken shield stood in the last 3 seconds, and each keeps the
gem's own wait.

**The door's claims.** The client still lands each blow through its own damage door (`hurtPlayer`,
`src/characters/playerEntity.js`): its evasions, its guards, a Shield and a death save. While it lands a served blow
(`saw`), the door's chance rolls are the seed's (`setDoorRolls`, `src/systems/doorRoll.js`). The Dancer's Step, the
Phantom Strike, Foresight, the Raven and Stendarr's mercy each roll `gsDoorRoll(ev, code)`, one number for each
registry. The door records what each step kept off (`openDoorTrace`). The next report carries these as claims `g`,
each `[w, code, n]`: a registry's guards (`GS_GUARD_REGISTRIES`) and the points they kept, or a step of
`GS_DOOR_STEP`: a Shield and its points, an evasion, a death save or the guild's mercy.

**The check.** `game-server/src/seatGuards.js` `allow` holds each claim to what the record's powers reach on its blow
(`guardBookOf`, read once a sheet), by what the server sees. Each cooldown and window has `GUARD_CLOCK_SLACK_MS` for
the client's clock against the server's.

- **An evasion** stands only where the seed's roll for its registry is under the record's chance.
- **A registry's guards** keep at most their share of the blow, never past the registry's top (`GUARD_TOPS`), with
  `GUARD_CARRY` for the door's rounding. The loot's points are whole: Bulwark's and the Ward's, whose pool the count
  keeps. Bracing, Spellguard and Hold Fast are shares (`06-Systems/Support-Affixes.md`), and Hold Fast counts the foes the
  room holds near, with 2 m of slack. Hex and Bedrock
  read the blows the count kept. The Last Stand and Hold the Line read the count before the blow, with
  `GUARD_LINE_SLACK`.
- **A whole blow** turns by Dawnward once its charges came, or by the Raven on its roll. Iron Hide's ward rises on a
  kill the server saw, the Reprieve when a blow takes the count across its line, and Gearward on its cooldown.
- **A Shield** keeps at most the pool that the casts the server saw raised: the seat's own, or a mate's gift. Each
  blow's claim is held to the share and cap the caster's own record gives (`06-Systems/Shield-Spell.md`). A bottle's
  Fire, Frost or Lightning Shield raises the pool too, at most 50, by the drinker's own rule (`bottleShield`).
- **A death save** stands once its cooldown is past, and Unbroken halves the blows in the window after. The guild's
  mercy stands on the seed's roll under the rank.

What a claim keeps goes back on the count, never more than the blow took. A save or the mercy raises the count to what
it leaves, and a save's heal is credited. A claim past its bound sticks, as does one of a blow the count never rolled
or claimed already. It is counted, the first is logged, and the leave line names them (claims past the record).

**A spell's claims.** A foe's spell the server landed is no blow of the struck tail's, so the page marks its hurt
(`withServedHurt`, from `landServed` and `roundServed`) and the door traces it as it traces a blow. The count marks
the blow a spell's (`blow.spell`), and `allow` holds its claims to what the door asks of any hurt: the loot's Last
Stand and worn guards; the sets' Unbroken, Hold the Line, Iron Hide's ward and the Reprieve's points; a Shield; a
death save and the mercy. An evasion, Hex, Bedrock, Bulwark, Dawnward, the Raven, Gearward and the paths' lighter
blows answer a foe's blow alone, and a spell raises no Reprieve. The server sees only the most a Shield's cast
could roll, so it cannot count the pool itself: the claim says what the pool kept.

**On trust.** The server cannot see a window only the client keeps: the juggernaut's and the brawler's lighter blows
after their strike, the warden's Living Aegis and the Phantom Strike's. It takes each as open, and holds its claim to
its share or its chance. The Firmament's tree is the account's, which the server never reads, so a Firmament claim
sticks.

**A report.** The client sends `vit` when its vitals move or its door kept something off, at most every
`GS_VIT_REPORT_MS`. It says the player's health and maximum, magicka and fatigue, the last word it applied, the
potions it drank and the claims. The server reads at most `VIT_REPORT_HZ` a second, banked to `VIT_REPORT_BANK`, and
only a report whose number is new. The changes past the report's word are counted in. A loss is taken as it is, since
a foe's spell lands on the client alone.

**The credit.** A rise the claims do not account for is paid from credit the server can see:

- unseen regen at PvP's rate (`VIT_PVE.hpRegen`, a thousandth of the maximum a second), up to the bank;
- a heal spell the seat cast on itself, used from an item on itself, or a mate gave it (Gifts, below): Heal
  Health's top roll, and Regenerate's top roll each round for its rounds;
- a declared potion (Potions, below);
- a landing's leech, within life steal's limit, and a kill's heal, as far as the record's powers give them, and a
  `gain` frame;
- a death save's heal;
- what Recovery gives back of the blows a report applied (`seatRecovery.js`);
- a rest (A rest, below).

Each heal is counted with what the record's Healing Hands, Lasting and Apothecary add to it
(`src/systems/spell/spellHelp.js`).

The credit holds at most the maximum. A credit paid and not spent in `PVP_VITALS.creditMs` lapses to the bank, but for
the one point a page may still carry as parts of a point (`HEAL_CARRY`). A
report at no health is a death and never a rise, however far under 0 the killing blow took the count.

**The bank** is all that a client which keeps nothing off its blows may ignore: a quarter of its maximum once, then a
thousandth of it a second. That is 0.1 health a second at 100 health and 0.3 at 300, and the bank refills in about
250 s. A client that ignores every blow dies about one blow after an honest one with no guards would. One that claims
every guard its record has dies about when an honest one of that record would.

**No bank.** `GS_VIT_BANK` says whether a count keeps the bank (`BANK_MODES`): `on`, the default, keeps it; `off`
keeps none, for health, magicka and fatigue. With no bank the credit holds only what a cause the server knows gave. A
count joins with none, and a round's heal (Regenerate, the sky) pays no more than the count lacks, as the page's
rounds stop at full. A page that writes its own count back up after a loss is cut to what an honest twin keeps. Any
other value stops the server's start (`bankFromEnv`).

**Gifts.** A heal or a Shield a seat gives a party mate is credited to the mate's count. A gift under the crosshair
comes in the cast's `a`. A release whose touch, area or missile reached mates sends one `gift` frame,
`{ t: 'gift', n, as }`: the release's number and the mates' relay ids, at most `GS_GIFT_MATES_MAX`. The server keeps a
seat's last `GIFTS_KEPT` releases made only of gifts for `GIFT_WINDOW_MS`, a missile's whole flight and a frame's lag.
Each mate is credited once a release, if it stands within `VIT_ALLY_M` of where the release left, plus the missile's
flight so far. An area of gifts lands on its caster too, so the server credits the caster at the cast.

**Where a gift is told.** A page tells a gift wherever the server counts health: a dungeon, a building and a cell
(`gsMagicHost.js` `counts`). In a cell and a building a release made only of gifts is told at any range (`given`).
The server flies no missile there, since it has no ground to fly one over (`_hasGround`): the page flies it and
names the mates it reached, and such a missile lands on no held foe. The server finds a mate by its relay id among
the bodies its last step saw, which it keeps in a room with no foe as well (`RoomFoes.step`). A seat with no relay
id is found by no gift, and its heal is then a rise with no cause.

**Potions.** A declared health potion pays `potionHealAt` at the signed level. The potions the record holds and the
ones the room granted (Loot) pay at once. Past them, one each `PVP_VITALS.potionMs` pays, and the first is logged.
With no bank, none past them pays, and the record read again adds the potions it gained since, as a purchase.

**A rest.** A rise the credit cannot pay is checked for a rest since the last report. No hostile foe or rest
encounter may stand within `RESTING_DISTANCE`, and no blow may have come. It pays DFU's rested hour
(`healthRecoveryRate`) for each `REST_WAIT_PER_HOUR`, with `VIT_PVE.restSlack`. A seat with no carries that joins
again within `VITALS_MEMORY_MS` goes on from the room's count, with a rest's worth for the time it was away.

**The pit's healers.** A practice bout in the arena's undercroft is its page's own, and its healers make the fighter
whole at its end. So a seat in the training pit's ring (`inPitRing`, with `PIT_RING_SLACK_M`) is credited whole:
health, magicka and fatigue. It needs no hostile foe within `RESTING_DISTANCE` and no blow since the last report, as
a rest does. A chained beast is no foe near.

**A cut.** Under `enforce` a rise past the credit is cut, and so is what a claim past the record kept. Cuts gather
until they reach `VIT_CUT_MIN`, so the bar does not flicker. The server sends `{ t: 'vit', w, c }`, and the client
takes `c` off its health, never below 1. A shown maximum past the server's is logged once. A rise may reach it, up to
`VIT_PVE.maxSlack` of the server's.

**A death.** A count at 0 or under waits `VIT_ACK_MS` for a report that saw the blow. A report whose claims the record
allows, or that kept health the credit pays, lives. Else the server calls the death and sends `{ t: 'vit', w, d: 1 }`.
The client dies by its own death (`forcePlayerDeath`), and leaves the room as any death online does. A client that
reports 0 died on its own path and is told nothing. Only the counts at 0 are stepped each tick.

**A death's line.** Each death is logged (`seatVitals.js` `fellWord`), the client's own word of one too: why it
is a death, what the server's count held as it came, and the blows the server rolled at the seat in the
`VIT_FELL_LOOK_MS` before. The last blow is named by its foe's kind and marks (`foeWord`) and what it took. A
death with no such blow, or one that came while the count still held health, was the client's own: a foe the
server does not hold, the client's scale of a blow, a fall. Such a line adds how the server's copy of the body
stood (`bodyWord`): falling and how far down, swimming, levitating or riding, and its height.
`tools/lib/gsJournal.mjs` reads the line as `fell`.

**Out of the fight.** Under `enforce` a dead seat is refused its blows, its companions' blows, its shots, its casts
(an item's among them), its gifts, its reflections, its rest asks and its takes. No foe hunts it, and it gets no
`gain`. Each refusal is counted for the leave line. A blow, a cast and a take are each answered refused
(`seatOut.js` `answerOut`): its page plays no hit or miss and says "That blow did not count." once a run, gives
back the cast's magicka, and says why the take failed.

**A rejoin.** A character whose count died and joins a room again, this one or another, stays dead until its first report. A page that stands
comes back at half its maximum (`respawnHealth`), as the client's respawn does, or at its lower word, such as a
Resurrect's. A page that still lies dead is the same death, counted and told once. A report that says it rose
and holds no health is no rise. A room forgets a character not heard of for `VITALS_MEMORY_MS` after its seat left, and keeps at most
`VITALS_MEMORY_MOST`.

**One count across rooms.** A character's count goes with it from room to room (`game-server/src/vitalsCarry.js`).
The leave (`parkVitals`, from `seatLeave`) writes into the character's carries, on the wall clock: its health,
magicka, fatigue and credit, whether it lies dead, what a foe's spell left on it, its timed guards (a Shield's pool,
the death saves' last uses), its Regenerate, its reflections and its special gems' turns. The next room's join takes
them once (`takeVitals`), on any worker. A count at 0 that waits for its page's word dies at the leave, so it is told once. A room that counts
none of the seat (no foes run there, or its page sends no health) lets the count go (`letVitalsGo`): its page heals
unseen there. A character the server holds no count of is counted as before, from its record's maximum and its
page's first report.

**The way between.** Between rooms the count gains what the game gives with no rest: the sky's regeneration, the
Regenerate's rounds, and a career's Regenerate Health that holds everywhere, its rounds run from the carried health
(`regenerateOverRounds`, `src/systems/passiveSpecials.js`). A page that joins its own room again is judged for a rest
from its leave; one that came through a door or over an edge is not.

**The career's heals.** A career's Regenerate Health and its Rapid Healing are credited as the page's rounds give them
(`careerHeal.js`). The server does not run the light, the darkness or the water a flag asks for, nor the page's health
between reports, so it counts each at its most: Regenerate Health at its share under half. Rapid Healing's rounds count from `RAPID_HEALING_CALM_MS` past the last harm the count saw. A rest's rounds
credit both too. Neither pays more than the count lacks.

**A journey.** The judge tells the rooms of each journey it lets go (`actJudge.js` `onJourney`). The note rides the
character’s carries (`journeyCarry.js`) to its next join in the open world, where a journey ends. Its minutes pass on
the count as magic rounds, as the page’s tick walks them on arrival: what lingers and the timed guards run out, and
the way’s regeneration is the trip’s. A cautious journey rests at inns, so the arrival is counted full, as its page
heals it (DFU `DaggerfallTravelPopUp`).

**A session’s hours.** A hall’s training session spends three hours on its character’s clock, an intensive one four
days more, and a quest’s lesson TrainPc’s three hours (DFU `TrainPc.cs`). The judge answers those minutes beside its
answer (`actVerdict.js` `sessionMinutes`), and hands them to the character’s live seat (`actJudge.js` `onGift`,
`seatWords.js`). The seat’s count is credited their magic rounds, as its page’s tick runs them: the sky’s
regeneration, a career’s Regenerate Health, a Regenerate still running and the record’s round gifts
(`judgedGifts.js` `judgedGift`). A hall’s page spends the hours after the answer, so the credit pays its rise. TrainPc
raises them at once, so its report can come first and be cut. A gift then gives back what the count cut in the
`VIT_DUE_MS` before it, never more than the gift, and sends the page a `gain` (`notePast`).

**A gift with no seat.** The judge names each gift by its session's seed (`giftIdOf`), so a page that asks again
after a lost answer is answered with the same gift. A gift that finds no live seat waits on the character's carries
(`giftCarry.js` `giftWaits`, the main thread's `gifted`). The count takes it at its next join: the hours' rounds raise
it as they raised the page, which ran them meanwhile, never past its most (`judgedGifts.js` `takeGifts`). Each gift is
taken once, live or kept (`giftTaken`). A character the server keeps no carries of takes none, as its next count
starts full.

**A layer that moved.** The count carries the maximum it stood under and the online layer’s share of it. Where the
next room’s sheet wears another layer (a Renown level, the sky’s stars, the level’s floor), health and magicka keep
their fraction of the new maximum, as the page’s `setRenownLayer` keeps them (`vitalsCarry.js` `layerMoved`). They
only rise by it, never past the new maximum.

**A Renown level inside a room.** The account service signs a Renown level that rises while its player is in a room,
and its page carries the order to the game server too, once a socket and a level (`src/net/gsRenownUp.js`). The main
thread holds the identity key, so it reads that one frame after the hello (`seatRenown.js` `renownHearer`). It
believes an order signed for the seat’s own account whose level rises, and hands the level to the seat’s thread
(`seatWords.js` `renowned`). The seat stands at it, its record wears the new layer, its books are read again, and its
count keeps health and magicka at their fraction of the new maximums. Every other frame goes to the seat’s thread
unread.

**A star or a level inside a room.** The home asks a seat to read its record again when a level, a star or a respec
moves it (`Server-Character.md`, A star inside a room). The new sheet, or the same one under another sky, wears its
layer and moves the count as a Renown level does (`seatReread.js`, `vitalsCarry.js` `wearLayerAgain`). A new sheet
wears the buffs the server holds before its maxima are read, so a running Fortify is not cut from the count.

**A rise where it fell.** The starting dungeon's respawn, an ally's raising and a respawn in the open country
leave the character in the room, so its seat never joins again. Its client says so: a player whose health comes
back from nought, in the mode it fell in, sends `rz` in each report for `GS_RISE_SAY_MS`
(`src/scenes/gsVitalsHost.js`). The first of them goes at once, not at the reports' pace, so no swing reaches
the server before the rise. A respawn out of a dungeon or a building heals first and then leaves, and its
socket stands until the body moves, so it says nothing of a rise to that room.

A dead count that hears `rz`, `VIT_RISE_MS` or more after its death, is in the fight again at half its maximum,
and its next report is held to that half (`_rise`). A count a Resurrect raised rises as soon as it says so,
inside that wait. A report that does not say it leaves the count dead.

**Why it may rise.** The rise's log line ends with the reason the server knows (`riseWord`): `raised`, `the
starting dungeon`, `in the open`, or `no Resurrect heard` (`RISE_UNHEARD`). The starting dungeon is Privateer's
Hold, known by its map's id on the room's level (`isPrivateersHold`), since a room's foes are keyed by their
location. The page reads the same rule online (`systems/startDungeon.js` `risesInStartDungeon`): a start cell a
player's settings move changes only the offline start, and an online death elsewhere leaves by the door.

**A Resurrect's rise.** A death records where the count fell (`fellAt`). A Resurrect's cast says so (`rz` on the
`cast` frame, sent by `gsMagicHost.js` `raise` once the party heard the call), and each dead count that fell within
`VIT_RAISE_M` of the caster is raised for `VIT_RAISE_MS` (`raised`), whatever comes of the cast itself. Under
`enforce` a rise by a Resurrect is told to the character's home (`raised`), which gives the death's toll back. A seat
out of the fight claims no loot (`seats.js`).

**A rise with no reason.** `GS_RISE` says what a rise with `no Resurrect heard` meets (`RISE_MODES`,
`riseFromEnv`): `log`, the default, or `refuse`. Neither weighs a rise under `measure`. Under `refuse` the count
stays dead (`_unheard`). The log says so once a seat, with where it fell, and the leave line counts it. A seat that
then sends its steps stands in the room. `VIT_UNRISEN_MS` after it first said it rose, it is sent `vit` with `d`
again, once a death, and its page shows that death (`stayed`, called for each `in` frame by `seats.js`). That
death is counted and told to the home, so it pays its toll again (`_diedAgain`). The wait is for a Resurrect's cast
still on its way. A page that left for its respawn's place sends no step, and is told nothing.

**What `log` does.** Under `log` the count rises, and the log says once a seat what `refuse` would have done. A seat
that joins again answers for nothing an older seat said.

**Measuring.** Under `measure` the server acts on nothing. It counts each rise past the credit, each claim past the
record and each death it would have called, logs the first of each, and names them in the leave line. The count takes
the client's word after each report. A hello with no `vt` is served its foes as before. Under `enforce` such a hello
is seated without the foes, and its client plays its own copy.

**Magicka and fatigue.** They are counted the same way. A cast's cost (Spells) and a swing's fatigue
(`SWING_FATIGUE_COST`) come off the count. Under `enforce` a cast the count and its unclaimed credit cannot pay
is refused (`affords`); a swing never is. A rise is paid from regen, a rest, a declared potion and a `gain`. A
rise past that is counted, and the count takes the client's word: nothing is cut. A report settles magicka only
when it names the last cast the server read (`cv`, `castRead`), so one made before that cast's word reached the
page does not undo its cost. A seat that joins a room again has read none there (`join`). The fatigue count is in
the page's own unit, `FATIGUE_MULTIPLIER` (64) to a point, so a Heal Fatigue is credited at 64 times its roll, as
the page lands it (`healCast`).

**The record’s gifts.** The server credits what the record’s own powers give, read from what it holds
(`game-server/src/poolCount.js` `poolBookOf`, cached by sheet). Each magic round: the sky’s `mpRegen`, the Wellspring
of Artaeum, Willpower’s magicka (`willpowerRegenPct`, `src/systems/attributeVitals.js`), Grit’s health and fatigue,
Hist-Sap and Steadfast, never past what the pool lacks. Each kill: the sky’s
`killMana`, the wellspring lines, Soul Siphon, Death’s Due, Soul Well, Soul Harvest and Tireless.

Each weapon blow that lands (`foes.js` `_land`, `weaponLanded`): the Arcane Conduit’s magicka, the Discipline’s share of the last
cast’s cost, and the Realm Defender’s Azura’s Prophecy magicka and Meridia’s Preservation health. Each foe a path’s press strikes (`seatSwing.js` `judgePress`, `pressed`): Windstrike’s fatigue and
Judgement’s health. A blow that takes health under a line: Absolution’s and Stand Firm’s heal. A spell that restores
magicka is credited as a heal. A gift behind a chance or a clock the server does not run is counted at its most.

**A strike’s drain.** A blow of the Mace of Molag Bal that lands drains the foe’s magicka, up to the blow’s damage,
into the wielder’s (`weaponLanded`, from the blow’s weapon, or the worn one where the blow names none). The page’s
save may keep it, so the server credits it at its most. A shaft and another weapon drain nothing. A blade with
the vampiric enchantment that strikes (`VampiricEffect`, WhenStrikes) heals its wielder the damage the blow dealt,
up to life steal's limit: 5% of maximum health a strike, less what the same blow's leech gives
(`lifeStealMost`, `src/systems/lifeSteal.js`).
The page rolled no blow on the server's foe, so its own enchantment never ran: the server credits the heal and
sends it in a `gain` frame (`healSent`), which the page lands on its player.

**Titan's Mending.** While the server counts a seat's health, Titanheart's power is the server's alone
(`game-server/src/seatMending.js`; the rule is `src/systems/loot/titansMending.js`). Each report judges the blows its
word covers for the first time, after what their claims gave back. A blow that left the seat standing and took the
power's share of its health wakes the power once it has recovered. A foe's spell and a blow a death save turned wake
nothing. The recovery runs on the server's clock. Each round falls due a magic round after the last, and the room's
step credits its heal and sends it in a `gain` frame with `mr`, the round's number. The page lands it and says the
first round. While a server counts its health (`src/net/gsHealthCounted.js`) the page never wakes or heals for the
power, so a client cannot wake it, speed it up or repeat it. Offline, `lootPowers.js` runs it.

**The trade-offs of crafted gear** (`06-Systems/Gem-Crafting.md`). The seat's record says which ones are worn and which
the player picked, and `seatGuards.js` counts what they take off a blow and add to it. The Blood Oath's share counts
only where the saved record holds a sworn Revenant. What the count owes later stands in `game-server/src/seatDues.js`:
each second's part of a hit that Long Fuse held back, and the health a spell cost under Blood Casting
(`castPayment.js`). The page takes each off its own player, and the fall in its report pays the oldest debt. A debt left
unpaid for ten seconds comes off the count and is cut from the page. The debts go with the seat from room to room
(`vitalsCarry.js`).

**A held foe’s spell drunk.** The page lands a held foe’s spell on its own player and rolls the absorption. When its
Spell Absorption drinks a spell of a held foe it leads, it sends `fcast` with `ab`, and with the held foes the
spell’s area met, if any (`gsFoeCasts.js` `absorbed`). The server spends the cast as any other and credits the most
the seat’s record could drink of it (`game-server/src/heldAbsorb.js`): every source the chain rolls, in a building or
outdoors by day or night, with room for all of it, then half. Its wards are the room’s own magic’s. A seat beyond
`FOE_TURNED_M` of the caster, or a record that could drink none, is refused.

**Items.** The page names in its report each tonic, candle kneel, forage food and spent Welkynd Stone it used (`it`,
`src/net/gsItemUses.js`, from `useTonic`, `meditate`, `eatForagingFood` and `useItem`). The server credits each by
the item’s own rule (`itemGift`; a Welkynd Stone fills the magicka) while the record holds a use of it the room has
not heard (`itemUsesHeld`: each stack, each candle’s charges). One past them may be a piece the record gained since
the room read it: it is credited at once and the record is read again, as a wear’s is (`seatWear.js`). Once the read
holds it the credit stands. One still unheld after `WEAR_WAIT_MS` is logged once, and its gift is taken back off the
credit and then cut (`_usedWaits`, run each tick).

**A building’s service.** The page names in its report each service that filled its pools at once (`pl`,
`src/net/gsPlaceUses.js`): a temple’s free heal for its own and a Mages Guild’s recharge (`onPushEffects`), and a
tavern’s drink (`tavernRefresh`). The server credits it only where the room’s block makes it that building
(`game-server/src/placeUses.js` `buildingTypeOf`, `buildingFactionOf`). A heal fills the health of a record ranked
at or past its divine’s healing rank (`templeHeals`). A recharge fills the magicka of a member whose career cannot
regenerate it, in the guild’s own hall (`guildRecharges`, DFU `MagesGuild.FreeMagickaRecharge`). A drink gives the strongest pour’s magicka and fatigue, and the record’s
rounds for its quarter hour. Any other is logged once and pays nothing.

**A building past the Bay.** A town the port made past the Bay, an Arena place’s or a country place’s, has no block
this server lays out, so its building’s room has no walls (`interiors.js` `openBuilding`). Its type is still read
as its page stands the town: `game-server/src/madeBuildings.js` `madeBuildingType` asks the page’s own place host
(`tamrielPlacesHost.js`) for the town, on the page’s composed maps and heights, and reads the type off the block at
the key’s grid cell. A room source stands the continent in its thread before it builds such a room
(`levels.js` `createLevelSource`, `madeTownRoom`). A block is read only up to its record count.

**A capital and a pack.** A capital’s slice is found by its place id, on its town’s classic rows
(`tamrielCapitals.js` `capitalBase`, `cityBlockNames`). A block of the Imperial City’s own fabric is typed as the
page’s census types it (`imperialFabricBuildings.js` `fabricCellBuildings`). A capital’s port block that the game’s
files do not hold, a wall or a garden, is no building. A key’s tag above its 24 bits names the town packs its page
laid (`LAYOUT_ROOM_MODS`). The first building of a town’s first block is keyed `1 << 24`, the tag’s own unit, so a
key that is a round multiple of it is that building under one tag less (`layoutRoomKey.js` `layoutRoomKeyParts`).
The town is read under those packs alone (`setLayoutPinOracle`), so a pack’s tavern pours where the classic block
beneath it has none. A tag of no pack is typed nowhere.

**Under all.** A rise of magicka or fatigue past the credit is cut, gathered to `VIT_CUT_MIN`, in a `vit` frame with
`cm` or `cf` (`_poolsHeld`). The page lowers its pool by it to show the server’s count. A report
made before the page applied a cut is counted with the cut off it. A rise the credit cannot pay is checked
for a rest, as health’s is, so a rest with health full is paid too (`_rested`, once a report). Each rested minute is a
magic round its page runs, so a rest also credits the sky’s heal and the record’s round gifts for its minutes. A
pool no report names starts at the record’s most (`_poolFromRecord`): a page silent on its magicka casts only what
that pays for.

**A pool’s most.** It is the record’s with the needs at their best (`poolMaxOf`): Well fed’s Strength and
Endurance in the fatigue, Well rested’s Intelligence in the magicka, since a meal or a night’s rest moves them
while the seat sits. A page’s shown maximum passes that by `VIT_PVE.maxSlack` at most, said once.

**The band.** Under `all` the server also counts the fatigue a body’s motion costs, by DFU `PlayerEntity.cs`: each
game minute’s loss and a jump’s. Each step the shadow replays (`seatEvents.js` `tallyMotion`, `poolDue.js`) owes the
least the page’s band charges: a walk’s loss for each minute of unbroken motion, a run’s more for each of unbroken
running, at the least multiplier the record allows. The page’s own falls pay the dues, before or after. A due no fall
paid in `VIT_DUE_MS` comes off the credit, and what that lacks is cut. A cell of the open world replays no steps,
so its body owes by its page's own frames (`fieldBody.js` `_exert`): moving while its input moves it, running while
the run key is held with it out of the water, and a jump where its page said it jumped. A free or a placed batch owes
none.

**The collapse.** A page that collapses from exhaustion says so at once, before the hour raises its pools: its report
carries `x` (`gsVitalsHost.js`, heard from `needs.js` `markOutCold`). Under `all`, where the server's own count of
fatigue stands at none, no hostile foe stands near and the body is not swimming, `seatVitals.js` `_collapsed` credits
the hour as the page's rest arm pays it (`rest.js` `exhaustionOutcome`) and counts one Medical use, as DFU's
`CollapseFromExhaustion` tallies it. A collapse said with fatigue left, or again before fatigue rises, gives nothing.

**The client.** `src/scenes/gsVitalsHost.js` is wired by `gsShadowHost.js`, so no host grows. The hello says `vt`.
While the welcome says `vt`, the client applies each `harm` frame's word, rolls its door on the seed, and sends its
reports with their claims. It declares each potion drunk (`setPotionListener`, `src/combat/pvpPotions.js`). A report
the pace holds goes out from a timer, and each frame the socket brings sends one too. So a background tab, whose frame
loop sleeps, still answers inside `VIT_ACK_MS`. A gift goes up through `servedCasts()`: `ally` for the crosshair's,
`gift` for a release's.

**Staff.** A staff member's `/heal` and `/god` are the page's own (`characters/playerEntity.js`), and each is said
to the server as it is used, in a `staff` frame (`gsShadowHost.js`, `gsWire.js` `readGsStaff`). `heal` fills the
count and pays its next rise whole. Under `god` no blow comes off the count, as the page withholds every blow,
until it is said off; the page says it again at each welcome. The server hears them only from a seat whose
token names it staff (`g`, `staffCommands.js` `isStaff`): any other seat's word changes nothing and is logged
once (`seatVitals.js` `staffWord`). The page says `god` only as it changes. A page that is not staff sets it off
at each token it is issued, and the server logs no `god` said off, which claims nothing.

**The cost.** Measured on the box in the castle with 8 seats, spells, shots and loot all on (The cost of a full
room). Each seat sends a report every fifth tick, which claims a guard on each blow it saw. A tick costs about what it
cost without the count: 2.3 ms at p50 and 3.8 ms at p95 with every foe alive under `enforce`, against 2.3 ms and 3.7 ms
without. With half the foes dead it is about 0.9 ms and 2.1 ms, as without. With half the seats dead it costs about
1.5 ms at p50, since no foe hunts them. Only a count at 0 is stepped each tick.

## Shots

The server flies every arrow in a room whose foes it runs: each shot a player looses and each shaft a foe looses.
Both ways, the roll is the client's own formula. A gun's orb flies the same way, at its own speed.

**The flight.** `game-server/src/missiles.js` `Flights` flies each shot once a room tick on the client's missile
law. A step's reach is `missileReach` (`src/systems/spellcast.js`), and it meets the walls through the client's
`flightStop` (`src/systems/flightStop.js`): one ray a step on the server's walls. The step's swept sphere is then
tested with `sweptSphereContact` against the bodies the flight may strike: the room's foes and the seats' believed
bodies. A player's flight meets a foe at its place and at each of its last `TRAIL_TICKS` places, where its client
drew the puppet. A foe's flight (`rewind` false) meets a foe only where it stands now. The bodies a step meets are
struck nearest first, a seat and a foe alike, so none is struck through another. The owner's handler says what a
contact does, so a spell's missile flies the same way (A spell in flight, below).

**A flight that throws.** A flight whose own step throws, in its handler or its walls, ends there with no handler
of its own (`_fault`). The core counts it (`faults`), logs the first, and flies the others on, each once. The
room's foes then run their held effects' rounds even when the shots' step throws (`RoomFoes.step`), and the throw
still reaches the room's guard.

**The caps.** One owner keeps at most `FLIGHTS_PER_OWNER_MAX` flights in the air, and a room `FLIGHTS_PER_ROOM_MAX`.
Past either cap the launching owner's own oldest drops, so no owner's shot ends another's. A full room refuses an
owner that holds none of its flights and counts it (`refused`). A seat's shot and cast ask first (`refuses`), so one
refused for a room full of shots or missiles takes nothing from the bank, sets no cooldown, starts no draw's clock
and spends no round or magicka. A Volley's later shaft that a full room refuses when it falls is counted, and its
round is given back. A seat that left has its flights taken out of the air before the next step (`forget`), and a
contact for it lands nothing. Its Volley's shafts still to fall never loose.

**The broad phase.** While flights are live, each tick lays the foes on a grid of `CELL_M` cells on the ground,
once: each foe goes in every cell its body and its trail cross. A step asks the grid for the foes in the cells it
crosses. A bounding sphere about each capsule turns away a step that never comes near it, and one that would enter
it no sooner than the nearest contact found already, before the exact test. A trail's places are weighed by their
shapes first, and only the nearest is held to the walls, by one ray.

**The garbage.** Sampled on the dedicated box with V8's heap sampler, counting what the scavenger takes: a warm
step of 64 flights among 100 foes allocates about 71 KB in a walled room and 90 KB in the cemetery's walls. The
flight core, `flightStop` and `coverStep` (into `out`) and the contact test (`sweptSphereContact`) build no array
or answer of their own, and the grid's arrays are kept. A new flight's first step builds its reach
(`missileReach`), and a shaft that flies on through a foe keeps the foes it struck. What is left is mostly the
numbers the calls pass and answer, which V8 boxes where a call is not inlined: about 16 bytes a contact test and
130 a wall ray (`Collider.raycast`).

**A player's shot.** While the server runs the foes, the dungeon tells each shaft its player looses to
`src/scenes/gsShots.js`, and the client sends a `shot` frame. `readGsShot` reads it, and a malformed one closes the
socket with 4002. `game-server/src/shots.js` `RoomShots.loose` then judges it:

- **The body.** The seat has a placed body.
- **The bow.** The seat holds the bow the shot names (BOW-HELD, below).
- **The point.** The shot leaves within `SHOT_FROM_SLACK_M` of the believed eye, with no wall between.
- **The rate.** A seat banks `SHOT_BANK` shots, refilled one every `SHOT_FLOOR_S`: a bow's release at the classic
  rate, the quickest the shared weapon machine allows, and sooner for a bow by its seat's Flurry.
- **The draw.** The draw the shot claims is held to the time since the seat's last shot, plus
  `SHOT_CLOCK_SLACK_MS`, and to the longest hold the bow machine allows. A technique has no draw: the client's bow
  machine is cut for it (`techniqueStrike`), so the server rolls its draw as 0, whatever the shot claims. Every
  shot starts the draw's clock again, a technique's too, as the client's `lastDrawMs` does. A draw of 0 is also the
  instant shot, which a bow looses when it is not set to draw and release (the default). Roleplay & Realism's draw
  rule leaves it whole, as on the client.
- **BOW-FAST.** A bow's own shot carries its stacks and its bow's pull, as the client stamps them (`bowShotStamp`):
  the stacks count on the server's own gap since the seat's last such shot, less `SHOT_CLOCK_SLACK_MS`, so a paced
  shot that the network or the room's tick brings early stays whole. A shot let in early owes its lead: the next
  window counts from when that shot was due, so the slack never adds up to a quicker pace (`bowFastHeard`). A
  technique's shaft and a gun's ball carry neither, and leave the stacks and their clock as they stood.
- **The hand.** A shot the client says left a pair's off hand (`oh`) is rolled at the off hand's terms,
  `offHandToHit` and `OFF_HAND_BLOW`, where the record holds a pair: a weapon in each hand and no shield, as the
  two-hands law reads them (`handsModeOf`).
- **The technique.** A shot may name one in `tc`. It must be the technique the client's key would loose with that
  bow (`shotTechnique`): the line on the bow, else the signature of the seat's martial path for the bow's family.
  Only a Volley or a Piercing Shot looses shafts. Each technique waits out its own cooldown on the server's clock,
  shorter by the seat's Swift Technique (`techniqueCooldown`), less `SHOT_CLOCK_SLACK_MS`. A signature's waits with
  its path's.

A refused shot is counted for the seat's leave line and logged once for each reason.

**A seat's clocks.** Its bank, its cooldowns, its draw clock and its stacks are kept by its account and its
record's character (`shotKeyOf`), not by its socket, so a seat that joins again finds them as it left them. A seat
with no account keeps its own. A room forgets a character it has not heard of for `SHOT_MEMORY_MS`, the longest
cooldown a shot's technique has, and keeps at most `SHOT_MEMORY_MOST`, the least lately heard going first.

**A Volley.** One `shot` frame carries the whole Volley: its disc's centre, its count, the turn it falls at and
which rounds were conjured. The client sends it with the first shaft and no frame for the others
(`carriedShaft`). The server holds the count to the technique's `arrows`, and the centre to its range of the
believed feet and in the eye's sight at the centre's own height, so none falls on a storey below through the floor.
It takes one shot from the bank. It then flies the shafts `volleyShafts` gives
(`src/combat/technique/volleyFall.js`), the fall the client's runner looses, on the server's walls and the
believed feet. The first leaves at once and each other at its time after it. Each spends a round (The rounds,
below). The loose counts a use for each round paid, on one swing credit, as the page counts each shaft
(`techniques.js` `loose`).

**A Piercing Shot** flies at its technique's speed. Its handler answers false while `techniquePierces` says it
flies on, so it strikes each foe on its lane once, up to its number. A technique's shaft is weighed by
`scaleBlowDamage` and `blowMult`, and carries no BOW-FAST stacks or pull, as on the client.

**The roll.** A shot that meets a foe is rolled with `playerArrowDamage` (`src/combat/arrowFlight.js`), the client's
own shaft formula, from the seat's sheet, the held bow, the claimed draw and the hand, with the seat's martial path
(below). BOW-FAST and the bow's pull then weigh a bow's own shot, as on the client (`bowFastDamage`). It lands as a
melee blow lands. A shaft that spent a round (The rounds, below) lodges in the foe's pack through the client's
`lodgeShaft`. The client still flies its own shaft, so the arrow is seen and its blood and sound play there. The
blow that shaft lands is dropped (`gsFoesHost.js`). A hit casts the bow's Cast When Strikes spells where the record
holds the bow the shot names (A weapon's strike spells, under Spells).

**A seat's paths.** `game-server/src/seatRolls.js` imports `src/systems/martialPowers.js` and `arcanePowers.js`,
so every room worker that rolls has the paths' powers registered. A record's sheet is its player's own (`ownPowers`,
The caster's own power, below), so each path reads it as the seat's own client reads its player. A path keeps its
windows, stacks and marks in its module, and one worker serves many seats. So `asSeat` runs a roll with that seat's
own memory of its martial and arcane paths in their place (`asMartialSeat`, `asArcaneSeat`). `rollAsSeat` rolls a
seat's swing and shaft so, and tells a blow that lands to the path, as the client's strike listener is told. A
spell's landing on a foe runs in `asSeat` too (`RoomSpells._strike`).

**A seat's items and sets.** `asSeat` puts two more memories of the seat's in place: its items' (`lootSeatMemory`)
and its sets' (`setSeatMemory`). So a power that remembers the blows before it rides the server's roll as it rides
the page's: Flow, First Blood, the Undertow, the Broadside, the Hourlock's third shot, Constrict, Bound in Silk and
the rest. A power reads its module's memory for a record only while that seat's own is there (`memoryHeldFor`,
`src/systems/ownPowers.js`). A landed blow leaves its stacks and marks there (`lootStrikeKept`, `setStrikeKept`). So
do a foe's blow the count took (`setHurtKept`), a kill the server pays (`setKillKept`) and a spell the seat casts
(`setCast`). The Hunter's Moon reads the shared sky's night. The Eltheric Undertow reads the tiered ground under the
seat's body (`seatAtSea`). A record read again takes its seat's memory with it (`memoryCarried`).

**BOW-HELD.** A seat on its record shoots a bow of the named template from the record's pack: the named material
if the pack holds it, else the least it holds. A seat with no record shoots only where its token signs a bow in
the judged pack (`wa[1]` 1), and that bow stands at Iron at most, as a claimed blade does. A shot that names a
blade, a bow the pack lacks, or no signed bow is refused. A record's piece the shared rolls cannot read, a line on
it that is no object, is passed over (`wellFormed`), and logged once for the seat.

**The rounds.** The server counts a record seat's real rounds for its bow (`realRoundsOf`): the ammunition its
record's pack held, never a conjured or a quest one, and one for each shaft a foe's `harm` gave it. A take the
server grants off a body or a pile counts too, at once, when it is a real round by the same rule (`isRealRound`,
`gained`). Each real shaft spends one, and only a shaft that spent one lodges: the server sets `summoned` from its
count, never from the client's word. A seat with no record spends and lodges none. A sheet a character joins again
with counts afresh.

**Conjured rounds and stuck shafts.** A shaft the client says was conjured (`s`, or a Volley's bit) spends one of
the record's own conjured rounds (`conjuredRoundsOf`), an allowance apart from the real ones, and lodges none. A
shaft that a Thrifty Quiver kept says so too. It spends nothing, lodges none and sticks nowhere, and the server holds
such shots to the bow's own share (`_spend`, `game-server/src/shots.js`). A
real arrow that ends on a wall stays there, as the page's does (`arrowFlight.js` `stickable`); a gun's pellet does
not. A character keeps its newest `STUCK_ARROWS_MAX`, through a sheet it joins again with. Once the seat's body is
within `ACT_REACH_M` of one, that shaft is a real round again. A tick looks only at the characters with one stuck.

**A round it cannot see.** A shot past either count is still flown, as one conjured, and logged once: the record
does not hold a stack bought or conjured since its save, so a refusal would fail an honest seat. It earns no use.

**A foe's shot.** A foe with a bow looses at its sprite's shaft frame. The shaft leaves from `enemyArrowOrigin`
and takes the client's aim (`arrowAimDirection`) at the middle of the hunted seat's believed body, lower for a
crouched one, with an aimed shot's own speed and weight. It stops on the first body it meets, a foe's among them,
where that foe stands now.
Only the seat it was loosed at is rolled against, as the client's arm judges: `calculateAttackDamage` from the
foe's entity on the seat's sheet, its scale held out as a swing's is (`rollAtSeat`), weighed by `partyFoeHits`.
That seat alone gets a `harm` frame with `k` set to `arrow` and `ra` 1. A shaft that strikes no seat sends
nothing.

**How the client lands it.** The stream's ranged bit already makes every client's puppet loose a shaft. While the
server runs the foes, a room foe's shaft is only drawn: it rolls nothing (`gsRollsFoe` with the dungeon's
`isRoomFoe`, `src/scenes/foeShaft.js`), and it stops on the player or on a foe other than its shooter
(`drawnShaftStops`), since it leaves from inside its shooter's reach. The server's `harm` lands through
`servedFoeBlow`, which hands a shaft's frame to `foeShaftOnPlayer`, the arm the dungeon's own enemy arrow lands
through: the Dodging tally, the damage once and unweighed, the sound, the flash and the cry, or the miss. The arrow
joins the pack where `ra` says so. A foe another player owns, and one this client alone runs, a quest's or a loose
one, still rolls its shaft on the client it hunts.

**The cost.** Measured on the dedicated box: 64 shots in the air among 100 foes, each with its trail, cost about
0.17 ms a tick at p50 and 0.5 ms at p99. The grid hands the steps about 4,600 bound tests a tick, and about 1,100
pass to the exact test. `flightStop` is a module of its own, so a room worker loads no render module for it.

## Spells

`game-server/src/spells.js` `RoomSpells` runs a room's spells beside its `RoomFoes`. Each rule is the client's own
module, run on the server's bodies and on the room's dice.

**The game's spells.** `game-server/src/magicFiles.js` `magicFiles` reads SPELLS.STD and MAGIC.DEF once a thread,
through the client's own `loadMagicRegistries` (`src/scenes/shared.js`). It reads them from the folder the server
was set up with: `setup.arena2`, which each worker and the record reader take, and a room's level's `arena2`. Every
room shares the load. It installs the online mods first, so their spells are in the list, as on a client. A foe's
spells come from it. A seat with no record has no spells, so it casts nothing on the server.

**The book.** `recordStats` restores a record with it (`restorePlayer`), then holds the book the server casts from
(`game-server/src/spellBook.js` `heldBook`):

- A spell that does what its record or a known spell does is that spell's copy: its fields, with the record's name,
  icon and marks where a book may hold them, and no price or mark of its own. A known spell is one of SPELLS.STD's
  or a mod's, a ready-made one (Resurrection, Shared Cartography, a path's signature spell or Balyna's Healing
  Touch), or one of the nine a newborn's book starts with. A spell no shop sells stands only as the live curse's.
- A record's spell that names a path's signature (its `path` and `index`) is the save's word. It is the known
  spell it does for the record: its own path's signature first, else one that is no path's, else the record's
  with no path's mark. So a mark on a stock spell calls no path's rider.
- Any other is a made spell, held to the spell maker's limits in the maker's own shape. It may hold one to three
  effects the maker offers. Each number goes to at most its spinner's most (`spinnerRange`), and to no less than 0.
  Its range and element must be ones its effects allow, and any stands where they share none. It keeps its name,
  its icon and its record's key (`bookKey`).
- A spell that is no spell is dropped: it has no range or element, or its effects are not a list of whole effects
  with at least one real one. So is a made one the maker could not make. The record reader logs how many it dropped
  and held. The book holds 1,024 spells at most. No entry's shape makes the read throw.

**A player's cast.** At each release the client sends a `cast` frame: the cast's number, the spell's place in the
book, its key, the eye and the aim. The key (`spellKey`) is a hash of what the spell does: its range, its element
and its effects. `RoomSpells.cast` finds it in the record's book at its place, or else by its key (`bookSpell`), so
a book that changed since its save still finds it.

**A spell past the record.** The seat casts only its record's book. The realm keeps the book (`Server-Character.md`),
and the seat reads it at each hello, so a spell bought or made in a town is there at the next room. A curse caught in
a room is the one way a spell joins the book there. So the frame carries its spell too (`carriedPart`): `s`, a stock
spell's index, or `m`, a made spell's numbers. The seat takes only `m` that makes the key and does what a stock spell
some curse grants does, one the shops sell (`carriedSpell`), for a seat with a record whose book holds no spell with
the key. It casts that stock spell. The server logs the first cast past the record and counts each one in the seat's
leave line.

**A spell made or bought in the room.** A spell made or bought since the room read the record is not in its book
yet. Its cast waits while the record is read again (`game-server/src/bookWaits.js`), asked each `WEAR_REREAD_MS`,
with at most `BOOK_WAITS_MAX` casts a seat. Once the book holds its key, the cast is judged as any other. One still
missing after `BOOK_WAIT_MS`, short of `CAST_PREPAID_MS`, is refused. The page lands a self cast's heal at once and
reports it before the read comes back. So those heals are credited as the cast waits (`healAhead`), from the spell
its frame carries: a stock spell, or a made one the maker could make. A cast that stands is not credited again. A
refused one's heals come off the credit, and then are cut (`healBack`). A seat's waiting casts are judged as it
leaves, and its leave line counts them.

The server refuses a cast:

- **not in the book**: the book holds no spell with that key and the frame carries none the server takes, after the
  wait where the seat can wait, or there is no record.
- **too soon**: past a bank of `CAST_BANK` casts, refilled one every `CAST_FLOOR_S`, the cast's recovery at the
  quickest cast speed.

A touch that meets no foe is no refusal: the cast is spent, as its page spent it, and lands on nothing.

**A path's own spell.** Two paths' signature spells can do the same: Aegis Bolt and Chain Lightning, and Rift Lance,
Shadow Bolt, Dawnbolt and Siphon Life. A record's one is the caster's own path's, else a known spell that is no
path's, else the record's with no path's mark (The book, above). So a signature spell keeps its path, and only its
caster's path's rider answers it.

**The cost.** A cast's cost is `calculateCastCost` at the online prices, from the seat's sheet, and it comes off
the seat's magicka count (A seat's vitals). The cost a player pays is the server's. Every cast is answered to
its seat with a `spell` frame: `n` the cast, `c` what it cost, `m` the count after, and `no` for one refused. The
page sets what it spent right by the difference, and takes back the whole of a refused cast's
(`gsMagicHost.js` `verdict`). Under `enforce` a cast the count and its unclaimed credit cannot pay is refused
as `no magicka`, and lands nothing.

**The page pays first.** The page takes a cast's magicka as the cast begins and tells the server of the release
some frames later, so its report in between already shows the cost paid. A fall the reports showed in the
`CAST_PREPAID_MS` before a cast is that cast's payment (`seatVitals.js` `_prepaid`): the cast is judged against
the count with it, and the cost comes off once. What the page paid for a cast the server refuses goes back on
the count, as the page takes it back (`castRead`).

**A cast in a building.** In a building the server counts the player's body and runs no foe of its own, so the
page lands its own spells there. A cast on the caster alone still goes up (`gsMagicHost.js` `counted`): the
server credits its heal and takes its cost. A cast at a target stays the page's.

**What fills the pool.** A rested hour gives back an eighth of the pool, as DFU's
`CalculateSpellPointRecoveryRate` does. Online every career rests its magicka back, but a career that cannot
regenerate spell points only up to `NO_REGEN_REST_SHARE` of its maximum (`restMagickaCeiling`). A rested hour takes
`REST_WAIT_PER_HOUR`, 0.75 s. Potions, Spell Absorption, the paths' passives and an item used for its spell give
back more, and the server does not see them all. So a rise past its credit is counted, not cut, and the count
takes the page's word: no honest cast is refused for a gain the server missed. The leave line names what rose
past the count.

**A landing's word.** Each landing of a seat's cast goes to the seat as a `blow` frame that names the cast
(`sp`), with what the landing took off the foe's health. The page shows that number, as its own spell's would
(`gsBlowHost.js` `landServedSpell`). A weapon's Cast When Strikes spell names no cast and sends no frame of its
own: its number rides its blow's verdict (A strike's number).

**Where it lands.** The eye is the client's while it stands within `EYE_SLACK_M` of the believed body's eye, with
no wall between the two. Else it is the believed body's. A touch, an area around the caster and a missile all
leave from that eye.

- **A gift** (`a`, or a `gift` frame for the mates a touch, an area or a missile reached): on a party mate, on the
  client. The server lands nothing, and credits the heal or the Shield to the mate's count (A seat's vitals). It
  keeps a Spell Reflection or a Comprehend Languages on the mate at the caster's level, apart from the mate's own.
- **Self**: on the player, on the client. The server lands nothing, and credits a heal or a Shield to the seat's
  count. A Spell Reflection in it is judged as the client's landing keeps one (`renewRounds`): onto a live one of
  the seat's own, judged or saved, it renews the rounds and the chance stands. Else it holds the chance the cast
  froze, its school past 100 on the caster, for the cast's rounds (A reflection, below).
- **Touch**: `pickTouchTarget` (`src/systems/spellcast.js`) down the aim, against each foe within `TOUCH_NEAR_M`,
  at its place now and along its trail, with a clear line from the eye. A frame that says its touch met a body
  the server does not run (`o`) lands on none of its foes.
- **Around the caster**: each foe `sweepFoes` finds within `EXPLOSION_RADIUS` of the eye, with a clear line at
  chest height from the body.
- **At range**: a missile the server flies from the eye down the aim (A spell in flight, below).

**The landing.** Each foe met takes `applySpell` (`src/systems/effects.js`) with the seat's sheet as the caster:
absorption, reflection, resistance and the save, as on a client. Its damage is weighed by `blowTaken` and lands
through the room's `_land`, as a blow does. So it wakes the foe, turns it on the seat and names the killer. A pacify
makes the foe not hostile, unless its kind is immune, and a foe that is not hostile streams no target. A paralysed
foe does not walk, swing or cast: its motor only lets it fall, as on a client. A spell the foe reflects goes back
to the seat in a `harm` frame that names the seat's own spell, and the client lands it on its player.

**The caster's own power.** `recordStats` marks the record's sheet online and `servedPlayer`, so its mastered
skills pass 100. `ownPowers` (`src/systems/ownPowers.js`) is the one test of whose powers count: the local
player's, or a served record's. Each power that reads only the entity's own state passes it: the gear's lines and
the stateless Legendary powers (`lootPowers.js`), the arcane and martial paths' passives and pierce (`pathHeld`,
`martialHeld`), the weapon past 100 (`weaponMastery.js`), and a spell's power, pierce and school potency
(`spellPower.js`). So the record's spells, blows and arrows roll as its client's do online. The paths keep their
memory for each seat (A seat's paths, above). A loot power that keeps memory in its module stays the local player's
(`servedRecord`), named in Open. In all else the sheet stays a peer's.

**The sky.** A seat's read carries the character's Firmament tree, packed, beside its save: the home's record answer
(`firm`, the tree the vault handed the home) and the account service's `/v1/gs/seat` alike. `character.js` `wearSky`
puts it on the record's sheet (`servedSky`) and folds the sheet again, so the stars' attributes, skills and armour
count, and the record's motor stats are read again under it. The sheet's blows, spell power, cast price, guards and
layer read the same sky at the mentor's share (`firmamentPowers.js` `servedFight`), as the page's read its own. The
guard book allows the sky's share off a blow and a spell and its evasion on the blow's roll, and the count credits
its kill heal and regeneration. A read with no tree takes the sky off.

**The riders.** A path's rider answers a seat's spell on the server, as on its client. `_strike` tells
`tellSpellLanded` with the cast's token and the room's own acts (`RoomSpells._acts`). The foes near the struck one
are the room's live foes in reach with no wall between, and a rider's blow lands as the seat's. A seat's Conflux
and Seer marks are its own, in its seat's memory (`asSeat`).

**What a spell gives back.** What a Transfer or a rider gives its caster goes to the seat in one `gain` frame: `h`
health, `f` fatigue and `m` magicka. `r` names the path whose rider lands a bundle on its caster: Aegis Bolt's
Shield, Fleeting Hold's Chameleon or Shadow Bolt's Shade (`GS_RIDERS`), `rn` its magnitude. The client lands it
once, through its player's own sinks (`playerDoor().restore`), and casts the bundle (`riderBundle`) on its player
as a power lands.

**Effects over time.** A foe that holds an active effect joins `RoomSpells.held`. `RoomSpells.step` runs their
rounds once each classic minute (`ROUND_MS`), at most `ROUNDS_AT_ONCE` after a stall, through the client's
`runMagicRoundsFor` and `killIfAnyLiveStatZero`. A round names the caster of its effect, and its damage is the blow
of that caster's seat. An effect a player cast with no caster named is the last seat's whose spell stuck to the foe,
and a foe's effect is nobody's. A live stat that reaches nothing kills as the blow of the seat whose drain last
took. A foe that holds nothing more, or that the room no longer holds, drops out. A room with no such foe pays one
check a tick, about 5 ns.

**A foe's cast.** A foe of a casting kind gets its spells and its magicka from `assignEnemySpells`, as the client's
build gives them, and an `EnemyCaster` (`src/characters/enemy/enemyCasting.js`). While it hunts a seat, the caster
decides each tick after its attack steps, as on a client. A cast passes the silence gate, and its cost, priced from
the seat's sheet, comes off the foe's magicka. The foe's record then carries `c`, the cast's number, and `s`, its
spell, so every client plays the cast. Where it lands:

- **Self**: on the foe, on the server.
- **Touch**: a cast from the foe's middle at the seat's capsule (`pickTouchTarget`), with a clear line. When it
  meets, the seat gets one `harm` frame with `sp`, the spell's index, and `sl`, the foe's level.
- **Around the foe**: never chosen. The caster picks a spell at range or an area at range (`pickRangedSpell`), or
  a touch or a self spell (`pickTouchSpell`), as on a client. A foe's spell around itself is never cast. One cast
  would meet each seat whose capsule the sphere meets, with a clear line to its chest, by a `harm` frame, and each
  other foe in the sphere with a clear line, on the server.
- **At range**: a missile the server flies at the seat (A spell in flight, below).

A monster hit's spell rider comes on the melee `harm` frame, in `mh`.

**What a foe will not cast again.** The chooser casts no spell whose effects all stand on its target already
(`effectsAlreadyOnTarget`), as DFU's does. Under `GS_FOE_SPELLS=server` its target is the seat's live one
(`RoomSpells.decide`, `SeatMagic.of`), so a foe casts no Paralysis, Sleep or Silence at a seat the server holds
under one, and the hold runs out its rounds. Under `page` the server does not hear what a foe's spell left on a seat,
and the chooser reads the record's sheet (`landsFoes`).

**Who rolls a foe's spell on a player.** `GS_FOE_SPELLS` says (`FOE_SPELL_MODES`, `foeSpellsFromEnv`): `page`, the
default, or `server`. Any other value stops the server's start. Under `page` the player's client lands it, on its
own player. The server decides the spell, the moment and the reach, and spends the foe's magicka. The client lands
`sp` at `sl` with `applySpellToPlayer`, through the dungeon's `servedFoeBlow`, and its loss reaches the count only
in the client's report. A monster hit's rider lands on the client under both.

**A seat's own magic is the server's under both.** The room keeps each seat's target under `page` too
(`RoomSpells.keepsSeats`): its wards, its buffs, its concealments and its bottles' effects, as the paragraphs below
say. `GS_FOE_SPELLS` moves a foe's spell alone. So a player's own Fortify counts in its blows, its health and its
swing's time wherever the server runs the room.

**The server's landing.** Under `server` the room lands it (`spells.js` `_landed`, `seatMagic.js` `SeatMagic.land`).
Each seat has a target: its sheet, with a list of effects of its own. `applySpell` runs on it with the room's dice,
so the save, the magnitude and what lingers are the server's. Health comes off the count as a blow does, with a
word and a seed, scaled once, by its caster (`RoomVitals.harm`). Magicka and fatigue come off the count's pools. A
Transfer gives its caster its share on the server. A spell the server reflected lands on its foe at once, and no
`reflect` is asked. A spell the seat absorbed gives it magicka: the room reads what the chain gave
(`SeatMagic.absorbed`) and sends it as a `gain` after the `harm`, credited to the count, and the page says the
line from the frame's word (`landServed`).

**The count on the target.** For each landing the count's health, magicka and their maxima are laid on the target
itself (`lend`), and the maxima taken off after. The sheet's maxima are accessors whose setters write the record's
stored maximum, so an assignment through the sheet would raise it at each landing.

**The wards the server sees.** A foe's spell meets only what stands on the seat's target: Spell Resistance, Spell
Absorption, an elemental resistance and Free Action, from five sources. A bottle of the seat's pack is the fifth
(A bottle, below). The record's saved ones, each held to what
the record casts on itself and aged from the welcome (`savedWards`). Each worn piece that casts one while held, at
the record's level, read afresh at each landing and round and as a worn set is laid (`heldWards`, `SeatMagic.wore`).
A self cast the server judged, an area of gifts on its caster among them (`selfCast`, `_gives`). A party mate's gift
the server judged (`spells.js` `_ally`), landed as the page lands a gift (`allyCastSpell`) and never merged with the
seat's own. What a record casts, and what its pieces cast, is `recordCasts.js`.

**What ends a hold.** A Cure Paralyzation the seat casts, or a mate gives, ends a paralysis the server holds. A
Dispel Magic the seat casts ends every effect on its target, and credits the count what a temporary Drain on it took.
The sheet's own immunities count, as the chain reads them.

**A bottle.** A report names the recipe of each bottle its player drank (`p`), and the count hands each to the
seat's magic (`SeatMagic.drank`). Its wards land as the page lands a bottle: no save, no chance roll
(`potionBundle`). A bottle counts when it left the seat's pack between two sheets (`_pack`, `gone`); when the pack
still holds one, on trust, until a newer sheet shows it gone (`owed`); or when the room granted a potion the record
does not show yet (`granted`). So one bottle is one ward. Any other is refused and logged once a seat, and the
page's own ward then keeps nothing off. The magic reads the seat's sheet at every report, so a record read again
before the word comes still shows the bottle that left.

**A bottle's keyed effects** (`06-Systems/Potion-Effects.md`) land on the target too, and the sheet every roll reads
wears them (`wearBuffs`). So the server's blows read Fortify Attack and Blind, a foe's spell meets Weakness, and the
maxima read a Fortify of a vital. A bottle lands at its most and takes the one-potion rule, as its page lands one
online. What a Fortify of a vital raises is credited to the count (`_bottleSinks`). What a temporary Drain took is
credited as it ends or is dispelled (`_givenBack`). An elemental shield stands its ward on the target and raises the
count's Shield pool (The check, above). A report hands its bottles over before the maximum is read, so a raised maximum
pays the report's rise.

**What lingers.** A paralysis, a silence and a fatigue drain stay on the target and run in the room's rounds
(`SeatMagic.step`, `ROUND_MS`). Each round's drain comes off the count, and an `fx` frame tells the seat what it
took and what lingers now (`GS_LINGER`). Health is told in whole points: a round's fraction is carried to the next
(`_tell`), and no frame names a health of nought. A paralysed seat's blow and shot are refused. Its replayed frames carry no
input (`MovementShadow.held`), and its free batch is held to `AHEAD_FLAG_M`. A silenced seat's cast that costs
magicka is refused. A paralysis a Free Action keeps off is not said.

**Where what lingers ends.** A death ends it and leaves the wards, the buffs and the concealments, as the page's
respawn leaves them (`died`). It goes with the character to its next room, less the rounds the way took, and runs its
rounds there though no foe stands in it (One count across rooms).

**A ward goes with its character.** A ward the server judged (a self cast, a mate's gift, a bottle) leaves the
room with its seat (`SeatMagic.park`, from `seatLeave`) and stands in the room the character sits in next
(`arrive`, at the welcome), less the rounds the way took on the wall clock. It rides the character's carries
(`seatEvents.js`), which the room table keeps between seats and the pool hands from thread to thread. So a Free
Action drunk before a dungeon's door counts inside it. A saved ward and a worn piece's are read from the record
again, also as a character comes back to a room it left. A seat with no carries keeps its wards in the room. A room
lets go of a character `LEFT_KEPT_MS` after it left, once nothing of it runs there (`_forget`).

**A buff.** The page writes the save's list of effects, so a seat's record reads none of its entries that raise an
attribute (`seatBuffs.js` `toldOff`): no Fortify, no artifact's gain, no raised ceiling, and a disease's or a
poison's map only where it lowers. Nor does it read any entry a potion's keyed effect lands as, helping or harming:
the server wears the ones it judged, and a told one would count twice. The needs' map keeps what the needs give: a boon is five points of a stat its
table names (`NEEDS_TOP`, from `needs.js` `BOON`), so a told entry lifts no stat past an honest one.

**The pace under a buff.** The body's pace is read before those entries go (`character.js` `recordStats`), so a hasted
body is not put back. It counts the Fortify Speed the page told and the one its worn pieces cast while held. It is held
to the record's own Speed and the largest Fortify a caster could make for it (`fortifiedSpeedMost`).

A Fortify Attribute the seat casts on itself or drinks lands on its target with the room's dice (`selfCast`), runs
the room's rounds, and goes with the character beside its wards (`buffs`). The sheet every roll reads wears what
the target holds (`wearBuffs`). The magnitude is the server's roll, not the page's. Of the Fortify spells on one
stat only the strongest counts, as on the page (`statMods.js` `isSpellFortify`). A party feast's gift is known by
its record (`isFeastRecord`) and adds as a dish does.

**A told Fortify.** The server hears no cast made where it runs no room, such as a gate boss's court. So the Fortify
spells a record told are kept apart (`toldFortifies`), and each stands on the target, held to the points and the
rounds the record casts on itself (`savedBuffs`), aged as a saved ward is. A mate's gift and a bottle stand by the
server's own word alone. A cast that renews a told one makes it the server's own.

**A worn piece's Fortify.** What a worn piece casts while held stands on the target too, at its most, beside any
spell's (`heldBuffs`). A broken piece casts none.

**A buff while its player is away.** A page keeps a spell's rounds while its player is logged out. So a carried
Fortify spell the record still tells stands for the rounds told, never for more than it left with
(`roundsOnArrival`). Any other buff ran on, a potion's on the world's clock.

**A vampire's night.** A curse's maps are held to its own table (`character.js` `clipCurses`). A vampire's stat is
held to a quarter of the record's own stat (`vampireStatAmount`). Its raised ceiling is not the page's: the server
takes it from the clipped map, by what the night raised, and `toldOff` keeps it. So a strong vampire keeps its whole
gain past 100 on the server, as on its page.

**What a player reads of a silence.** A silence says its line as it begins: the page says it when a landing's
list first names one (`landServed`), as a rolled landing does, and says nothing again for one that stands. The
page's own gate then holds each cast and says the line. A cast that reaches the server through a silence its page
does not show is refused, and the server first says again what lingers (`welcomed`). So the page's word of that
refusal is the silence's line, not the fizzle's (`gsMagicHost.js` `verdict`), and its gate holds the next cast.

**A hold's grace.** The page hears of a hold half a round trip after it lands and walks until then, and those
steps reach the server half a trip later still. So for `holdGraceMs` after the landing the seat's steps are
replayed with their own input (`SeatMagic.stilled`, asked with each batch's arrival). The grace is the seat's
measured round trip (`seat.lagMs`) and one batch (`HOLD_MARGIN_MS`), `HOLD_GRACE_TRIP_MS` for a seat with no
measure, and never past `HOLD_GRACE_MAX_MS`. It is granted once a hold: a Paralysis that lands on a held seat
begins nothing, and renews the hold only past the seat's save (`06-Systems/Systems-Arc.md`, Paralysis). The cost is that a page which ignores a hold moves for that long, once a hold.

**A seat that joins again.** What lingers is its account's, so a seat that joins the room again in a hold is
still held. Its welcome clears the page's markers, so the server says at once what lingers (`welcomed`, an `fx`
frame after the welcome), and each round's word follows the seat that is here.

**A reflection.** The server rolls a seat's Spell Reflection as it sends a foe's spell (`_harm`). The chance is
the best one the server sees on the seat (`_wardChance`): a self cast or a mate's gift it judged, in their rounds;
one the record saved, for the rounds it had left from the welcome (`sheetOpened`); and each worn item that casts
one while held, at the record's level and with no school. A saved one counts only as far as the record casts one
on itself: from its book, or from a piece it holds that casts one when used. It rolls that chance for each effect in turn, as DFU's `TryReflection`
meets them, and the `harm` frame carries the verdict: `rf` 1 or 0. Where the server sees none, the frame carries
no `rf`. The client's chain takes the verdict in place of its own roll (`reflectVerdict`).

**The word.** A spell the server reflected goes up in a `reflect` frame once the client's chain reached the
reflection, naming the foe and the spell. The server lands it on that foe once, as the client's reflection lands
one. It answers only a `harm` it reflected, with that spell of that foe, sent to that seat in the last
`REFLECT_WINDOW_MS`. Any other word is refused: the server logs the first and counts each in the leave line. The
client lands nothing on the foe's puppet (`served`).

**A seat's spell state.** Its cast bank, its judged reflection and the spells reflected off it are
kept by its account and its record's character, as its shot clocks are, so a seat that joins again finds them. A
room forgets a character not heard of for `SPELL_MEMORY_MS` once its judged reflection ended, and keeps at most
`SPELL_MEMORY_MOST`. A caster browsing an Identify window or a Create Item picker is quiet, so a character owed a pass
or a piece is kept for `SPELL_OWED_MS` (10 minutes) after the cast or its last pass. **Departure.** DFU's window has
no time limit.

**A weapon's strike spells.** The server rolls a seat's melee blow with the record's piece its swing names, else its
right-hand weapon (`weaponOf`, The hand's piece), and a shot with the record's bow (BOW-HELD). The formula's tail then runs the weapon's Strikes payload,
as on a client. `game-server/src/itemSpells.js` `strikeCtx` hands it the room's spells and a door to
`RoomSpells.strikeSpell`. So a Cast When Strikes spell lands on the struck foe through `_strike`, saves rolled, at
the record's level. The weapon pays `DURABILITY_LOSS_ON_STRIKE`, as `CastWhenStrikes.cs` spends it, and a miss
casts nothing and wears nothing. A shot whose named material the record's bow does not have casts nothing, and the
server logs that once (`_bow`). The client's own strike sends its spell up as a `spell` hit, which is dropped
(`gsFoesHost.js`), so the spell lands once. The leave line counts the strike spells.

**A strike that fells.** The strike spell lands inside the blow's roll, as DFU's Strikes payload does
(`FormulaHelper.CalculateAttackDamage`). So the spell, or a power's follow-up, can take the foe's last health before
the blow itself lands, and the blow then meets a body. The blow still connected. The server runs the weapon's on-hit
powers for it as on a living foe (`seatVitals.js` `weaponLanded`), and its verdict carries the damage the blow rolled
(`foes.js` `blowOnFelledFoe`), for a swing and for a shaft alike. So the page plays the hit and gives its strike
gifts, and never plays such a blow as a miss. The balance log counts the blow in its striker's visit, with nothing
landed (`05-Combat/Balance-Log.md`).

**A strike's number.** Each strike spell that takes health adds what it took to its blow's verdict, in `ss`, in the
order the spells landed (`itemSpells.js` `strikeCtx`, `strikeWords`), for a swing and for a shaft alike. The page
shows each as a hit number before the blow's own, as its own strike shows them (`gsBlowHost.js` `reportServedBlow`).
A blow whose strike spells took nothing carries no `ss`.

**An item's cast.** An item's Cast When Used spell at a foe is readied free on the client (`setReadySpell`). Its
release sends a `cast` that names the piece in `it` (`usedPart`): `u` its id, or `p` its place in the pack, and
`s` the spell's index. One on its user lands at once on the client, which sends the same `cast`
(`castByItemSelf`), so the count is credited its heal or Shield (Self, above). `RoomSpells.cast` finds the piece in the record's pack (`usedItem`), or by its id among the pieces the room
granted the character since. A take off a body or a pile keeps such a piece as granted (`tookPiece`), as the
rounds are kept. It must cast that spell when used, and the spell must be in the game's list. Else the cast is
refused (`an item its record does not hold`) and logged once.

**An item's uses.** An item's cast is free. Each use comes off the seat's meter for that piece, which starts at its
condition in the record or as granted and drops `DURABILITY_LOSS_ON_USE` a use, as `CastWhenUsed.cs` spends it
(`_use`). The meter refuses nothing and leaves the piece as it is. A use past it is counted and logged once.

**Soul Trap.** A seat's Soul Trap lands on the server's foe by a cast or a strike. When it is laid anew
(`trapActive`), the server notes the seat whose spell laid it (`RoomSpells.traps`). A second trap renews the first
and keeps its caster, as the effect does. When the foe dies with a live trap on it, `fell` rolls the trap against
the chance its cast froze, as `EnemyEntity.cs` rolls it at the kill; a Dwarven Dragon has no soul. The foe's record
names the trapper as `j`, the seat's relay id, and the roll settled as `q` (100 taken, 0 failed), for `KILLED_BY_MS`,
as it carries the killer (`v`). The soul is the trapper's whoever struck.

The server tells the trapper's home a `soul` event (`tellSoul`). Where the home holds the rules (`claims` `log` or
`on`), it fills the first empty gem of the save it holds, Azura's Star first (`server/src/homeServedPieces.js`). It
tells the gem as a numbered change and says the result (`served`), which the page shows. A checkpoint the page took
before it heard the change is read with the gem laid. The page fills no gem of its own for such a foe
(`src/systems/soulHome.js`), and a gem it fills is a change of power, put back. With no such home, the client `j`
names fills its own gem by the settled roll (`attemptSoulTrap`), or says it has none. No other client fills a gem.

**Create Item.** A self cast of Create Item that lands on the server owes its seat one piece, for the rounds the
server rolled (`RoomSpells.conjureTaken`). The page's picker sends its row as a `ci` deed (`src/systems/createItemAsk.js`
`conjurePicked`), which spends one owed piece and tells the seat's home a `conj` event. A deed with nothing owed does
nothing. The home mints the piece as the picker mints it (`createTempItem`), at the save's classic minute, under an id
of its own. It tells the piece as a numbered change that adds it, and the page lays it and says it. Where no game
server runs the room, or the home holds no rules, the page mints the piece itself.

**Identify.** A self cast of Identify that lands on the server holds its window's passes, at the chance the cast froze
(`RoomSpells.identifyTaken`). Each click of the trade window sends the staged pieces' ids as an `id` deed
(`src/systems/identifyAsk.js` `identifyCast`), and the server rolls each piece on the room's dice. The cast paid for
the first pass, as in DFU's window. Each later pass costs the window's price (`identifyRefund`) off the seat's magicka
count, and a count that cannot pay it gets no pass. The seat's next cast ends the passes, since the window is shut
before it. A deed with no pass held does nothing.

The seat's home hears an `idfy` event naming the pieces and the ones the roll took. It marks those known on the save
it holds, tells them as a numbered change, and says the tally (`served`), which the page shows. Where no game server
runs the room, or the home holds no rules, the page rolls the pass itself.

**The client.** `src/scenes/gsMagicHost.js` is wired by `gsShadowHost.js`, so no host grows. While the server runs
the room's foes, it opens `src/systems/servedCasts.js` to the cast engine (`src/scenes/hostMagic.js`):

- A release still spends and draws, and it sends its `cast`, with what it carries of its spell. An item's free
  cast names its piece in its place, and so does an item's spell on its user. Any other free cast sends none.
- A touch is picked before the `cast` goes. One that met a body the server does not run (a companion, an owned foe,
  a duel or a boss) says so (`o`), and lands here.
- A spell of the player's lands on no layout foe or rest encounter here, and no spell `hit` goes up.
- A spell on the player, an owned foe or a companion lands on the client.
- A server foe's streamed cast plays its one-shot. One at range is drawn as a missile too (`castOneShot`), from
  the puppet's middle at the body the stream names, this player or a peer. The drawn missile lands nothing: it
  passes its caster by, and stops on another foe only for an area at range. Its spell comes in the `harm` frame.

A `harm` frame with `sv` is shown, not rolled (`servedSpell.js` `landServed`). `dmg` goes through the player's own
damage door under the frame's word and seed, and the next report claims what the door kept off it (A spell's
claims). `m` and `f` come off the pools, and the lines are said from `o`. What
lingers stands in the player's effects as markers (`served`), one a kind, with the server's rounds. A marker runs
no round on the page, and a served paralysis holds over the page's own Free Action (`entityIsParalyzed`). Only an
`fx` frame, a new welcome or the socket's close takes one off. A marker is never saved (`snapshotPlayer`) and never
told to the home (`sheetSliceOf`).

A `harm` frame with `sp` lands the foe's spell, with the server's verdict where it carries `rf`, and sends `reflect`
when the chain reflected a spell the server reflected. One with `bk` and `bh` lands the player's own spell at that
place, else the first spell with that key. A spell the client does not know is dropped. A `gain` frame lands once,
and never on a player who is dead. The server sends none to a seat out of the fight (A seat's vitals). With no game
server the door stays shut, and the cast engine lands every spell on the client.

**A spell in flight.** `game-server/src/spellFlight.js` `spellFlight` is `RoomSpells.flight`, the door to the
room's `Flights`, the ones the shots fly on (Shots, above). A missile flies at `MISSILE_SPEED`, with the client's
missile radius and life, and meets a wall from its middle, as the client's spell missile does.

- **A seat's** (`flight.spell`) leaves the cast's eye down its aim. It strikes the room's foes, the rest
  encounters among them. A single target lands on the foe it meets through `RoomSpells.landAt`, as a touch lands.
  A room full of others' flights refuses the cast first (`a room full of missiles`), so it spends nothing.
- **A foe's** (`flight.foeSpell`) leaves its middle, aimed once as it leaves at the middle of the hunted seat's
  believed body: the client's aim for a caster's missile. It strikes the seats, never its caster, and meets a foe
  only where it stands now (`rewind` false). A single target lands on the first seat it meets, which gets one
  `harm` frame with `sp` (`RoomSpells.foeLandAt`). One the flights refuse is let go before the foe spends.
- **An area at range** bursts on its first contact: where it then is, or `WALL_BACK_M` back from the wall it
  struck. A foe's area strikes the foes as well. Each body within `EXPLOSION_RADIUS` with a clear line takes it: a
  seat's burst lands on the foes, and a foe's on the seats and the other foes.
- A missile that meets nothing flies its life and lands nothing. One that meets a wall lands nothing, unless it
  is an area at range.

**The cost of spells.** Measured on the box with one body in the castle (`dungeon:m9570447`, 103 foes, 86 of them
casters): about 0.19 ms a tick at p50 and 0.37 ms at p99, about 0.006 ms more at p50 than with no spells. That is
mostly each caster's choice. With 30 foes each holding a burn, a tick costs about 0.012 ms more.

**The cost of missiles.** Measured on the box in the castle with 8 seats and the room's cap of 64 spell missiles
kept in the air: a tick costs about 2.30 ms at p50, against 2.16 ms with none. The flights' own step
(`flights.step`) is about 0.13 ms of that, since the grid hands each step only the bodies near its missiles.

## Loot

In a dungeon the server runs, the server owns the loot of the layout's piles and bodies and of the rest
encounters' bodies: each list, and every take. A search's find (`srch:`) stays with the relay's seat (Open).
Without the server, the room's host judges the takes, as `bible/06-Systems/Online-Arc.md` says, and the client's
loot works as it does in any room.

**The terms.** `game-server/src/loot.js` `RoomLoot` mints each container's terms, `{ g, lv, n, tm }`. A pile's are
minted when the layout stands (`laidOut`), and a body's when its foe dies (`fell`). `g` and `tm` are the wall clock,
so no two lives of a container share a name. `lv` is the level over every seat in the room (`roomBaseLevel`). `n` is
the count of seats that fought the foe (`foeFighters`), at most 8. A body lies where the client lays its corpse, on
the floor under the foe (`floorLanding`), so a flyer killed in the air is looted from the floor. A foe that stands
again takes its body with it (`rose`). No client mints terms for a container the server owns.

In a player's own copy of a dungeon, `lv` is no more than the level its foes stand at (`level`). So a strong friend
gets a new character's loot from the weak foes that character's dungeon stands.

**The sweep.** A pile left empty past the respawn time gets new terms at each sweep (`sweep`). The time runs
from its last take. A pile its room's keep brought back has no base yet, so the sweep rolls it once to see that
it is empty.

**A body the room let go.** At each sweep the container of an encounter's body the room holds no longer is
dropped (`_letGo`). It goes at once where its page took the body down or carried it off. Where the room's own
count let the body go (`restEncounters.js` `_shed`), the container is kept `LOOT_SHED_KEPT_MS` more: the page
may show that body a while yet, and what it shows is there to take. A seat that joins is told nothing of such
a body.

**The base.** A container's base is rolled once, the first time a seat is told of it. The roll is
`src/scenes/roomBaseRoll.js` `rollContainerBase`. It runs on dice seeded by the
container's name (`roomContainerName`), as the room (`asTheRoom`) with each mod at its default, and at the terms'
level for the level gate. Before its first roll, the server reads the magic tables and the books' prices from the
game files, as the page does at its boot (`game-server/src/lootRolls.js` `lootReady`). It rolls under the online
page's lane (`asOnlinePage`). A body's champion and elite marks are the room's: the server picks them once over
the layout (`mark`), and its foes stream says them to every client (The wire). A mark the foe does not wear is
none (`markOf`).

The server loads no player, so Unleveled Loot's arms stay off there, except one: a body's gold is divided by the
terms' level and multiplied by the mod's Luck roll, as a page divides it (`bible/06-Systems/Unleveled-Loot.md`).

**The ground of a roll.** A body carries its own parts and its ground's herb, and a pile's plants are its ground's
herbs (`bible/06-Systems/Potion-Mixing.md`). The server hands each roll the ground its container lies on
(`game-server/src/lootGround.js`). A dungeon's is the ground above it, as its page names it (`dungeonWhere`); an
abyss past the Bay lies on its pit's ground, so a dungeon's level holds the maps. A body in a cell of open country lies
on its own map pixel. A page's own roll hands the same ground (`roomLootHost.js`), so its list is the server's.

**A caster's potions.** A caster's body rolls its potions with its own finds, by the foe's level and marks, so the
server's list holds them (`src/systems/loot/casterPotions.js`). No other loot door gives a potion online.

**The tables a roll draws by.** Each room thread reads the gathering tables in force from the account service, with an
ask signed by the grant key (`/v1/gs/gather-tables`, `src/net/gsGatherTablesLaw.js`). It keeps them as a page keeps
them (`src/net/regionalBook.js`). Before a read lands, and with no grant key, the code's own tables stand. A roll
draws by the tables in force when its container's terms were minted (`tm`). A page reads them from its own book
(`pageTablesAt`), so a page and the server draw alike.

**The list a client shows.** The list is the server's, and no client's roll of it is asked. A seat hears of a
container with its base: the `s` of a `loot` frame, `[canon, g, pieces, h]`, ahead of the container's word or
in its frame (`_introduce`, `_send`). A word for a container the seat has not been told at its terms waits with
its verdicts until the list goes. A flush rolls `LOOT_INTRO_ROLLS` bases and bonuses at most, and the rest wait a
tick. A base past `LOOT_LIST_MAX` pieces, or one that will not roll, goes unsaid, and its word goes alone: that
client then rolls its own, and a roll that differs is refused as `skew`. A client's own roll can differ where
its game files are not the server's, which is why the list is sent.

**A take.** A client's take goes up the server's socket as a `claim` frame. The frame holds the room word the
client would say to the room's host (`claimWord`), and `readGsClaim` reads it. The server judges each claim in the
order it came, by the room's own rule (`judgeRoomClaim`), and makes four checks of its own (`refusal`):

- The seat stands: its shadow is anchored.
- The server trusts where it stands: no jump or first placement put it there under `SETTLE_MS` ago, and a
  checked batch has moved it since (`unsettled`). Else the claim is refused as `placed`.
- The seat is within the container's activation distance plus `LOOT_REACH_SLACK_M`, and within `LOOT_UP_M`
  above or below it.
- The seat sees the container (`_sight`, `sight.js` `bodySees`): a ray from its chest, `LOOT_EYE_M` over its
  feet, or from its eyes, to one of the container's marks meets no wall. The marks are the sight point,
  `LOOT_SIGHT_M` over the container's feet, and a point `LOOT_LOW_UNDER_M` under it, each with points
  `LOOT_SIDES_M` to each side across the line.

A page takes what its eyes see any part of, so a kerb or a post on one line refuses nothing. A wall between
the two stands on every line. A random pile stands on the floor under its marker, as each page stands it
(`_pileFeet`), and a fixed pile at its marker. Reach and sight are measured to there, never to the marker. A
held foe's body is measured to where its page laid the corpse (A held foe's body).

**The carry limit.** A seat on its record's sheet takes only what its character can carry
(`src/systems/loot/lootCarry.js` `carryRoom`). The server weighs the sheet's pack and purse, plus what the room
granted the seat since the sheet was read (`game-server/src/lootCarry.js` `LootCarry`). The limit is the
strength's (`entityMaxEncumbrance`) plus the wagon's free room, since a claim does not say which of the two a piece
went to. A stack is cut to what fits, and a piece that weighs nothing always fits. A claim that fits none is
refused `heavy`. Its page says so and saves at once (`gsLootSaves`), and the server reads the record again
`LOOT_CARRY_REREAD_MS` later, so a pack lightened since the last save is weighed as it is. A seat on the stock
sheet is not weighed.

**A refusal says why.** The server tells the seat why it refused each claim: the `n` of a `loot` frame,
`[claim, why]`, sent ahead of the verdict or with it. The page says the reason where it is about where the
player stands (`GS_REFUSED_TEXT`: `far`, `wall`, `placed`, `dead`), and the room's own refusal for any other.
The log line of a `placed`, `far` or `wall` refusal says where the server holds the body and the container.

**A container the room does not hold.** A claim that names one, or one held for another seat alone, is
refused `unborn`, and each claim of the frame is told so once (`_unborn`). An open is told nothing. The page
of a held foe's body settles every take in flight on that body as not granted, says none of them again, and
lets the body go (`gsBodyHost.js` `unborn`). So a take is never left to lapse and be said twice.

**A placement's cause.** The shadow (`game-server/src/shadow.js`) takes an anchor longer than `JUMP_M` as a
jump: a load, a teleport, a respawn. It checks no wall and no speed on it. It asks what explains it
(`placeCause.js` `PlaceCauses`): a spot of the room where the game puts a body (a dungeon's enter, start and
quest markers, each teleporter's far end; a building's door landings, beds and ladders), a place the body stood
there before (kept in the character's carries), the feet and the anchor its save names, a placement the server
ordered, or a staff seat. A jump with a cause stands, however many come.

**A Recall's anchor.** A page that lays an anchor in a dungeon or in the open country says so (`mark`,
`src/scenes/gsMarkTell.js`), once, and only for one laid where its body stands. The server keeps the place where
it believes the body stood then, with the character, for that room (`PlaceCauses` `mark`). A Recall back lands on
it however many rooms the character went through between, past the places it stood, which a long trip lets go.
The page names no place.

**A staff pull.** An Admin's or the Shadow Fang's page names the player it brings on its own game server socket
(`pull`, `src/scenes/gsStaffPull.js`) before it asks the relay. The server reads who may pull from the seat's
signed glyphs (`staffPullAllowed`). Each named seat in the room may then land on the member's body as the server
believes it, for `STAFF_PULL_TIMEOUT_MS`; a seat that comes into the room inside that wait may too
(`game-server/src/staffPull.js`). A pull by anyone else is refused and logged, and moves nobody.

`GS_PLACES` says what a jump with none meets (`PLACE_LAWS`). Under `log`, the default, it spends a bank of
`JUMP_BANK` jumps, one more each `JUMP_REFILL_MS`, and the log says it (`placed with no cause`). Under `on` it is
flagged `jump` at once, and so is a seat's first placement in a dungeon away from every cause (`placed`, put
back at the way in). A building's first placement is held only to its walls: the server lacks the town's frame.

A client could say it stood at a pile and then back where it was. The second check stops that. An honest client
sends a batch each update, so it can loot about a second after it arrives. A seat that jumps to a pile must stand
there, in the open, for that second. A refused jump puts the body back, and it stays trusted where it was.

The server refuses a put, a claim on old terms and a claim on a base with another signature. It keys each claim
by the seat's account and realm character, never by the claim's id, so one seat's ids reach nothing of another's.
A container keeps the latest `LOOT_LEDGER_KEPT` answers of each of its latest `LOOT_LEDGER_SEATS` seats. A claim
asked again is answered from them, once, and an id said twice in one frame is judged once. A seat says at most
`LOOT_CLAIMS_HZ` claim frames a second, with a bank of `LOOT_CLAIMS_BURST`. Past it, a frame is refused unread.
The seat's leave line counts each of its refusals by its reason, in the order of `LOOT_REFUSALS`
(`RoomLoot.summary`).

**The answer.** The server answers with the room's word (`roomWord`): the container's terms and its state. Each
client lands it as the room host's word, from the owner `GS_FOE_OWNER`, and drops any other word about a
container the server owns. The words go out once a tick (`flush`), only for what changed. The verdicts on a
seat's claims ride its own words alone (`y`). So do the ids of the pieces granted it (`u`), which never come after
their verdicts. A seat that joins gets every container's word.

**A fault.** The client leaves a malformed word, bonus list or id out of a `loot` frame, and the rest stand
(`readGsLoot`). On the server, a word that throws leaves its container unsaid, and a flush that throws drops
what the tick owed. A sweep's roll that throws mints nothing, and the sweep goes on. The log hears of each at most
once each `LOOT_FAULT_LOG_MS`, with the count, and the foes stream goes on.

**Stored pieces.** A body's stored pieces are what reached its foe alive: an arrow lodged in it, or a stack grown
past its kit. The server reads them by the rule a client host reads them by (`src/systems/loot/lifeAdds.js`
`lifeAddsOf`). It reads them when the body's word is first said or claimed, so the arrow that killed the foe,
lodged after the blow, is in the list. The word says them in `s`, with their ids in `si`. A take of one names
its id (`sp`), and it is judged and granted as a base piece is. The keep keeps them.

**Each player's bonus.** The server rolls each seat's bonus over a base with the client's rule (`rollRoomBonus`).
The dice are the base's name and the seat's realm character, the token's `ci` (`standLootSeat`). A seat with no
realm character gets no bonus. The welcome's `lb` tells a client it gets one: its seat has a realm character
whose record's read answered or is still coming (`lootServed`). The roll reads the record's Luck
and the Renown stage the token signs, inside `withRollerLevel` at the seat's level, held to 1 to `ROOM_LEVEL_MAX`.
Rare and Legendary gear is rarer early on and more common as a character grows. The places its record spent
(`RoomLootBonus`) are spent. So the server serves no bonus and grants no bonus claim (`unread`) until the record's
read has answered, and serves the bonus of each container the seat was told of once it has.

The bonus goes to that seat alone, in the `b` of its `loot` frame: its places at the counts left, and the
signature it was rolled with. It is rolled and sent with the container's list, unasked. A bonus claim (`bq`)
carries `bh`, that signature. The server refuses a claim on another seat's bonus or on a spent place. A place is
spent once its count is gone, and a stack's count left stays the character's. A seat may still open a container
with a `claim` that holds no claims, which asks for its bonus. The server answers an open only when the seat
passes the four checks.

**The client.** While the welcome's `loot` names the dungeon, `src/scenes/gsLootHost.js` opens the lane
(`src/net/gsLootLane.js`). The room's loot (`src/scenes/roomLootHost.js`) then sends each take up the server's
socket, not to the relay. It mints no terms, judges nothing as the room's host, and gives nothing back when the
dungeon goes. Once the server has judged the dungeon, it judges it for the rest of the visit, so a socket that
closes leaves no take to give back. A granted piece carries the id the server sent (`servedGrant`), as the
server's copy does.

**What the client shows.** The lane keeps the server's list of each container (`heldGsBase`), and the room's loot
shows it in place of a roll of its own (`rollRoomBase`). A take names the server's signature. The bonus the
client shows is the one the server sent, and none until it has: the client rolls no bonus where the server
judges. A list or a bonus that comes is composed at the next tick (`roomClaimTick`).

**The ask.** A window opened on a container whose bonus has not come asks the server for it (`roomOpened`). The
server answers no open it refused, so a window opened again asks again, `GS_BONUS_ASK_MS` apart and at most
`GS_BONUS_ASKS_MAX` times a generation (`gsBonusAskDue`).

**The room's marks.** The server picks the champions and elites once for the room. Its foes stream says each
foe's marks on its first record and on every full frame (`z`, `cp`). A client builds its foes at its own level,
so its own picks can differ. Where they do, the client takes the server's into the foe's record
(`src/scenes/gsFoeMarks.js` `adoptGsMarks`). A live foe stands again from it (`rebuildFoe`), so its scale is the
room's, and its body is composed again. A frame that kills the foe while the new body builds wins: the new body is
dropped, and the old one stays dead with its corpse and its loot (`keep`). A foe the stream retypes stands again
from the record anyway. The server's own foe wears the same marks (The marks), so the health a client shows is the
health the server's blows take.

**Marks past the layout.** A record past the client's own layout names no foe of it: a quest's foe or a summon
stands in that place on the client. Such a record marks nothing there.

**The keep.** A dungeon room the server drops keeps its dead and its loot (`game-server/src/roomKeep.js`). It keeps
the level and the day its roster stood at, the level its packs grew by, and each dead layout foe with its death on the wall clock and where it
lies. It keeps each pile's and layout body's terms and takes, and each character's bonus places spent and counts left
(`keep`). The next build of the room stands at that level, by that day's roll, and takes them back (`restoreDead`,
`restore`). A death goes on the new thread's clock at its first tick, so the foe stands again on time.

A keep lasts the dungeon's respawn time past the drop. `KeptRooms` holds at most `KEPT_ROOMS_MAX`, and lets the least
recently used go first. A room worker posts each keep to the main thread (`pool.js`). The main thread hands it to the
worker that next builds the room, so a worker that starts again still has it.

A drop whose keep throws keeps nothing (`drop`). The room table lets its own keep of the room go, and hands the
main thread a null keep, which lets that one go too. The log hears of it. So the room's next build stands fresh,
and never on an older keep, whose pieces taken since would come back.

**Over a restart.** Under `GS_MEMORY=on` the rooms' memory keeps the keeps on disk (`game-server/src/roomMemory.js`),
so a deploy's stop or a crash forgets no dungeon. Each room worker writes a file of its own in `GS_FEED_DIR/rooms`:
a standing dungeon's first line whole, and after it only what changed, once each `MEMORY_WRITE_MS` after a tick. A
drop writes its keep whole, and the stop's drain writes everything and syncs it. A file four times what it keeps is
written afresh. A start reads the last run's files once and hands each room to the worker its key hashes to now
(`prepareRoomMemory`). Each keep lasts until its
own time on the wall clock, so a cleared dungeon resets when it would have. A line that does not read is left out,
and the start's one line says how many. A living foe's wounds and an encounter's body are not kept.

**The grant feed.** The server hands each granted take to `onGrant`, at once and once:
`{ uid, account, ci, room, canon, g, p, bonus, item, gold, worth, at }`. `uid` is
`src/systems/loot/grantUid.js` `grantUid`: 16 hex digits, hashed from the room, the container, its generation,
the place and the character. For a stack or gold, the hash takes the count that place granted before, so each
grant has its own id. `ci` is the token's realm character, or null for a seat with none. `item` is the piece the
seat receives, with that `uid`, or null for gold. `gold` is the gold granted, or 0 for a piece. `worth` is
`pieceWealth` (`server-account/src/judge.js`), and `at` the wall clock at the grant. The record is a copy, and the
server never changes it. The room table's `onGrant` is the feed (`seatPlayer`).

**The record.** The game server reports each take it grants to the account service (`game-server/src/grantFeed.js`).
The room calls `onGrant` with the grant, and the main thread's feed copies it, batches the grants, signs each batch
with `GS_GRANT_KEY` for `GS_GRANT_AUDIENCE` and sends it off the tick. The service writes each grant once, keyed by
its uid (`server-account/src/gsGrants.js`), which the piece keeps in the client's save.

**The homes' events.** The main thread also tells each realm character's home what its seat did: each grant, the skill
uses its rooms counted, each kill, and under enforce a death and a Resurrect's rise (`game-server/src/homeFeed.js`,
`game-server/src/seatEvents.js`). `Server-Character.md` has the events and the relay's door for them. With
`GS_FEED_DIR`, both feeds keep their queues in files there (`game-server/src/feedLog.js`). A game server that starts
again sends first what the last run left.

**The checkpoint.** At the next checkpoint a granted piece whose core is unchanged is witnessed once: the budget
charges nothing for it, and the ledger holds it as the grantee's. Granted gold and stacks are witnessed at their
worth. A purse or a stack whose grant comes after the save that showed it pays that save's charge back at the next
checkpoint, once. A piece whose core changed is a finding with no strike. A granted uid in another character's save
holds nothing. A piece with no grant is charged as a find. With no key, nothing changes.
`06-Systems/Integrity-Arc.md` has the rest.

**The cost.** Only `flush` runs on a tick, and with nothing waiting it makes six size checks. A container is
rolled only when a seat opens it or claims from it. A flush with 17 containers open costs under a microsecond.
Measured on the dedicated box over 20,000 ticks, with half the foes dead and each container opened, a tick costs
about 0.044 ms in `dungeon:m131233` and 0.27 ms in `dungeon:m187853213`. The loot's share of that is within the
noise of a tick.

## Skill uses

**What the server counts.** Each use the server sees goes to the seat's home (`game-server/src/seatEvents.js`).
`Server-Character.md` has the events, the credit a seat earns and how a use is weighed. Each count runs the page's own
rule, from `src/systems` or the foe's motor, so that both run one rule. The page still counts what its player does,
but its puppets run no senses. So in a served room only the server counts Stealth and the languages, and the home's
measure leaves those skills out (`OWN_UNMEASURED_USES`). A foe the page runs there, as a quest's, checks Stealth on
the page, and the server counts that check (Stealth, below).

**Backstabbing.** A melee blow the server took and an arrow it landed count Backstabbing when the foe faces away from
the seat's body, by the page's test (`isBackFacing`). A watchful revenant teaches none
(`src/systems/skillUses.js` `backstabCounts`).

**What a foe keeps of a seat.** A foe's brain hunts with the seat's senses, as the page's foe hunts its player
(`game-server/src/seatSenses.js` `senseBag`, after `scenes/shared.js` `sensesContext`). The senses are the seat's
Stealth from its sheet, whether its replayed body moves under half speed, the realm's game minute, the room's dice,
and what hides the seat (below). The brain keeps its memory of each seat apart: detection, first meeting, its
Stealth minute and the spawn band. So a seat it turns to is one it has yet to detect. A foe that sees the seat
detects it. One that detects it and can hear it keeps it. Otherwise it runs the page's Stealth check. The brain aims
its sight at the hunted seat's eye, from the replayed body's height. A seat on the stock sheet has no senses: a foe
hears it within its radius.

**Stealth.** A hostile foe that hunts a seat, but neither sees nor hears it, checks once a game minute on the realm's
clock, in the band and within stealth reach (`_stealthCheck`). It rolls the seat's Stealth on the room's dice, and
the seat's Stealth counts once that minute across its foes. A slow mover checks on even minutes only
(`stealthMinute`). A fast mover that a foe has met is found outright and counts nothing. The roll is the brain's
own, so a failed roll is what finds the seat.

**What hides a seat.** An Invisibility, a Chameleon or a Shadow hides a seat only where the server knows of it
(`game-server/src/seatConceal.js`). A self cast it judged and a bottle it heard stand on its own target for the seat
(`seatMagic.js` `selfCast`), and go with the character over a room's edge. A worn piece that casts one while held is
read from the record; a broken piece casts none. What the record says stands on it counts nothing. A blow the seat
lands, by blade, shaft, spell or a number its page told of its own blow, ends the normal powers (`unveil`); a
fall's, a round's, a mate's or a foe's ends none. A cast's
or a bottle's goes. A worn piece's stands again `WORN_CONCEAL_BACK_ROUNDS` rounds after the last blow. A true power
stays. A foe that sees through Invisibility is not blinded.

**A foe the page runs.** A quest's foe is its owner's to step, so it checks the owner's Stealth on the page. The page
counts none in a served room. It sends a `sneak` frame instead, once a game minute (`practiceDoor.js` `servedUse`).
The server counts it as one of its own foes' checks (`sneakSeat`): once that minute across all foes, and not on a
slow mover's odd minute. The page's word names the foe (Open).

**The tongue.** A foe's first detection of the seat it hunts is its first contact, by sight or by a failed Stealth
roll. Only the hunted seat meets a foe, as DFU's own target guard has it. A foe that speaks a language then rolls the
page's check once for that body and character (`calculateEnemyPacification`), fresh on the room's dice as the page's
roll is fresh. A risen foe is a new body and meets the seat anew. A success calms the foe for the room and counts 3.
A failure counts 1, and none for Etiquette or Streetwise. A seat on the stock sheet rolls none.

**What the check reads.** The hand the seat's last batch said (`h` 1 sheathed), the seat's mentor mode, and its best
live Comprehend Languages (`game-server/src/spells.js` `tongueChance`). That is a self cast or a mate's gift the
server judged, a worn item's, or one the record saved. A saved one counts only as far as the record casts one on
itself, from its book or a piece it uses, at that chance and rounds.

**A calm foe.** The seat that talked a foe down hears it by a `calm` frame, and its HUD says the page's line
(`calmLine`). A live foe that is not hostile carries `pc` 1 in its record. Each page stands its puppet down where an
accepted record of the game server's lane lands: a layout foe's, a surplus foe's or a rest encounter's
(`src/scenes/gsCalm.js` `calmPuppet`). A record without `pc` turns back only a puppet it stood down, and a refused
frame changes nothing. A foe handed back to the page does not roll its language again (`handBackCalm`).

**The cost.** Each tick a foe works out the band for the seat it hunts, a few sums. While it detects the seat, it
casts a hearing ray once a game minute at most. It rolls Stealth once a game minute, and the tongue once a body and
character. A blow costs a facing test and a note of its foe, kept in place. Mentor mode costs a few comparisons a seat
each second, and is laid again only when something changed (`Server-Character.md`). A step allocates nothing past a
foe's first meeting with a seat, and a mentor's checks allocate its overlay.

## Held foes

**The reach.** `GS_REACH` says how far the server's foes reach (`src/net/gsReach.js`): `bay`, `dungeons`,
`indoors` or `all`, each holding the ones before it. The game server and the relay read the same word. Under
`indoors` a building's room holds foes. Under `all` a cell of the open world is a room too (`rooms.js`
`roomAccepted`), with no walls (`levels.js` `fieldLevel`).

**A building past the Bay.** A town past the Bay has no MAPS.BSA row, so the server cannot lay out its blocks. Its
building is a room with no walls, as a cell is (`game-server/src/interiors.js` `openBuilding`). A seat's body there
is where its page says, at the open world's pace (`fieldBody.js`). Every foe in it is one a page asked for, held and
led as a cell's, and the server rolls its body. It is never the wilderness, whatever its page says (`wilds.js`). A Bay
building that will not build is no room: its seat is closed with 4004.

**A held foe.** In a building and in a cell the page stands and steps its own foes, and the server holds each
one of a kind it holds (`game-server/src/ledFoes.js`, `src/scenes/gsLedHost.js`). The page asks (`stand` with `ld`).
The server builds the foe from its kind and the marks the ask names, at the asker's level, and holds its sheet and
its health. The page says where its
held foes stand (`led`, each `LED_REPORT_MS`). A swing that reaches one goes up unrolled (`hit`), and the server's
`blow` is what lands. The swing still connects on the page, so it reaches the strike's dispatcher
(`src/systems/worldTick.js` `playerWeaponHitEntity`) and a vampire feeds on it, as in a dungeon.

When a held foe's blow at the player comes due the page asks (`swing`), and the server's `harm` is what lands. One
in reach tallies Dodging on the page, as in a dungeon. Under `skills:server` the tally leaves the use to the
server's count (`src/systems/skills.js` `tallySkill`). The server calls the death.

A swing or a shaft of the player's that reaches a foe the server rolls, held or a dungeon's, still counts on the page
what the page's own roll counts. A back turned to the player counts Backstabbing as its skill is read
(`src/scenes/hostCombat.js` `backstabSkillOf`). The foe is noted as the one the blow was traded with, which weighs
the uses past 100 (`src/systems/skillSoftcap.js` `noteSkillChallenge`). The swing reads both in
`src/combat/playerWeapon.js` `resolveHit`, the shaft in `src/scenes/gsBlowHost.js` `servedShaftHit`. Under
`skills:server` these tallies also leave the use to the server's count.

**A held foe's body.** The server fells a held foe where its page last said it stood. A running foe or a flyer
has left that place by the time its page lays the corpse, so a take beside the corpse would be refused as too
far. So the page's `led` report names each of its own held foes' bodies once the corpse lies, outdoors or in a dungeon, in a standing foe's
row, and again when the corpse moves `BODY_PLACE_MOVED_M` or more (`src/scenes/gsBodyPlace.js`). The server lays
the body there (`ledFoes.js` `ledBodyLaid`, `loot.js` `laid`). Only the foe's asker lays it. It goes no farther from where the foe fell than the foe's pace allows:
`LED_PACE_MPS` over the time from its last report to its death plus `LED_DEATH_HEARD_MS`, and `LED_SLACK_M`
more. A place past that is cut to it, and logged. An older server passes the row by.

**The server's number on the page's copy.** A verdict's damage passed the server's doors, so the pool lands it
whole (`src/systems/ledDoor.js` `LED_VERDICT`): the copy's traits, ward, Shield and fighters' weighing take no
share of it again, and its thorns come once, at the verdict's play. The copy of a held foe is weighed by no
fighters' count for a blow its page tells either, since the server holds the health. So the copy falls with the
server's foe, by the blow that felled it. A held elite's wrath and its ward's share are the record's (`bw`, `bv`,
`src/scenes/gsLedWord.js` `servedTraits`).

**Whose kill.** A death's record names the seat whose blow it was (`v`). A copy still standing takes it as this
player's kill where it names this player, as a peer's where it names another, and as nobody's where it names
none (`ledDeathBlow`). On a puppet of another page's foe, a record that names this player counts the kill here
once (`countServedKill`), since that foe's own page counts none of it.

**What lingers on a held foe.** A held foe's record carries `fx` while the server holds something on it that its
page must show, since only its page moves it: each `[code, rounds]` by `GS_LINGER` (`seatMagic.js` `lingerList`),
a paralysis a ward keeps off left out. The record is told again when the list changes. A held foe the server
holds paralysed swings at nobody: its page's `swing` is refused (`ledSwing`). A cell's body has an eye, standing
(`fieldBody.js`), so a shot loosed from it is judged as a walled room's is. The page lays the list on its own held
foe as markers (`gsLedHost.js`, `servedSpell.js` `setServedLingering`), so the foe's brain there is held as the
server says, and a record that names nothing frees it.

**A shaft at a held foe.** In a cell and a building the page flies its own shaft, for the same reason. Where it
meets a held foe the arrow's law asks the server's door before it rolls (`arrowFlight.js` `setShaftMetDoor`,
set by `gsFoesHost.js`): the page lands nothing and sends a `shot` frame that names the foe (`on`), with the bow
and the draw. The server judges the bow, the bank and the round as for any shot, flies nothing, and rolls the
blow on the seat's own bow (`shots.js` `loose`, `_met`, `_strike`) if the foe is held, within a shaft's whole
flight of the seat's body. Its `blow` is what the page plays. In a dungeon the server flies the shaft itself.

**A shaft at a body.** A foe that died while the shaft flew is a body the room still holds. The round is spent,
nothing is rolled, and the `blow` says a miss (`d` 0), so an honest shot is answered and is no refusal. A number
no held foe has is refused, and so is a body past a shaft's flight.

**A Volley at held foes.** Each shaft of a Volley that meets a held foe goes up by itself: a `shot` frame with
`on` whose `tc` names the Volley by the page's number for it (`v`, `gsShots.js`), the Volley's count and conjured
bits (`n`, `m`) and the shaft's own place (`k`, set by `techniques.js`). The first one told opens the Volley
(`shots.js` `_volley`): the technique, the count, the cooldown and the bank are judged as for any loose, and
every round is spent and credited once. The cooldown runs from the loose, which was that shaft's turn and fall
earlier (`volleyAgeMs`). Each shaft is then rolled on the seat's bow, weighed by the Volley (`_volleyShaft`). A
place past the count, or told twice, is refused. The Volley stays open while its cooldown runs. The server has
no ground there, so it does not judge where the disc lay.

**The clock of a held foe's blows.** `GS_HELD_SWINGS` says who decides when a held foe swings
(`HELD_SWING_MODES`, `heldSwingsFromEnv`): `page`, the default, as above; `log`; or `server`. Under the last two
the page still asks for each swing, so a blow lands with the swing it draws, and the clock (`ledFoes.js`
`ledClock`, each tick) acts only on a foe its page plainly keeps from fighting. Under `log` it counts and logs
the blow it would swing; under `server` it swings it, by the server's roll, and the seat's page lands the `harm`.

**When the clock swings.** A foe is in a fight with a seat for `LED_FIGHT_MS` after that seat's last blow on
it, or after its page's last swing at that seat (`ledFights`). The server's own swing renews neither. It is in
reach while it is believed within `LED_CLOCK_REACH_M`, a foe's own melee reach, or for `LED_MELEE_MS` after the
seat's own blade reached it. Then a blow comes due once the foe has swung at nobody for its slowest melee timer
at that seat's level and reflexes (`ledSlowestMs`) and `LED_CLOCK_GRACE_MS`, while no other foe swung at that
seat either. So a foe that waits its turn, or fights another seat, is left alone. So is one that casts, is
calm, is held paralysed, or has not noticed the seat. A foe its page reports standing off is not in reach.

**What the clock says.** Each blow the clock finds is named by what last held the fight (`ledClockWhy.js`
`clockCause`). A page that has not reported the foe for `LED_REPORT_QUIET_MS` is silent, and that comes first.
Otherwise it is the later of two things: the seat's last blow on the foe, named as the balance log names it
(`balanceLog.js` `sourceOf`: its melee, a companion's blow, a power, a spell), and its page's last swing at the
seat. The first blow the clock finds for a seat in a room, and every tenth, is logged with that cause and what the
server knew of the foe. That is how far off it stood, its page's last report, how long it went without a swing
against the wait, and what the server holds on it. The seat's leave line counts every blow by cause.

**A spell at a held foe.** A touch, and an area about its caster, are the server's to land on a held foe: the
page lands neither there (`gsMagicHost.js` `holds`, asked with the spell) and sends the release as a `cast`
from a cell and a building too, its eye in the room's frame. The server finds the foe by its own reach, rolls the
save chain, holds what lingers and answers with `blow`. A touch on a body the server does not hold says so (`o`),
and lands on the page.

**A missile at a held foe.** In a cell and a building the page flies its own missile, since only the page has the
ground it stops on. Where the missile, or its blast, reaches a held foe the page lands nothing and tells the
server (`gsMagicHost.js` `land`): one `cast` frame a release, naming each held foe it reached (`on`). The server
strikes each by its own roll (`spells.js` `_reached`) if it is held and alive, within a missile's whole flight
of the seat's body, and within `REACHED_WIDTH_M` of the first one struck. A spell at one target strikes one.
The cast is paid for then, once. In a dungeon the server flies the missile itself, at a held loose stand too.

**A Troll's body.** A held Troll that falls gets up again unless a spell burns its body (`04-Characters/Enemy-Expansion.md`),
so its fall tells no kill: `foeFell` lays the body down (`game-server/src/killPay.js`, `downBody.js`). The page holds the
foe while its body lies, and names it in `on` when a missile of its player's meets it (`gsMagicHost.js` `body`). In a dungeon the
server's own missile meets it (`missiles.js` `VS_BODIES`). The server rolls the spell on the body, its later rounds too
(`trollBody.js`). A body it burns tells the kill then, once: to the seat that felled the Troll, or to the one that burnt it where that
seat is gone or no seat felled it. Every other seat that fought it, the burner too, has its Renown.

**What the page hears of it.** The record of a burnt body carries `bu` 1, and every page that shows the body lays its ash.
The page holds the rise up to `BURN_ANSWER_S` seconds for that word. A body the page takes away as the Troll rises burns
no more and pays nothing. A quest's Troll and a world event's tell their kill at the fall. A body carried over a room's
edge still burns in the next.

**A held foe's empty fatigue.** The server holds a held foe's fatigue, and every spell and round on it drains
it there. Its brain is its page's, so the server counts each drain that leaves it living with none
(`ledFoes.js` `ledFatigueDrain`), and its record carries the count (`xd`). At each new count the page staggers
the foe (`src/characters/enemy/foeFatigue.js` `staggerAtEmptyDrains`), within the stagger's 3 s guard and an
elite's second wind (`12-Enhanced-AI/Feud-Arc.md`). A count already seen does nothing. The page's own stream tells
the other players, as it tells any stagger.

**Which foes.** `ledKind`: an encounter's own foe, a quest's foe or a watchman, plain or standing as an elite or a
champion, and a plain foe with boss traits, such as a hold's captain where no elite stands. A raid's leader, the
season's Colossus, a hunter's mark and a staff event's mini boss are held too: each is an elite underneath. So is an
ally: a summon, a raid's refugee, a road fight's ally, a town's defender and a dungeon's own ally (An ally). A defender turned back by a
crime is held as the watch. So is a foe a spawner or a quest set on a side that is not its kind's own (A side). A
revenant is held, stood from its record or named as it stood, in a dungeon too (A revenant).

**Which foes stay the page's.** A giant of the zone, a bout's fighter, a villain's hunter and a companion are each
the page's own, as they always were: no ask names their terms. So is an elite or a champion its page stood at a
level of its own, and a raid's leader or a mini boss that carries a revenant's name.

**The marks.** An ask names what its foe stands as (`ledMarks`, `gsWire.js` `readGsStand`): `z` an elite with `bt`
the mask of the traits its page drew, or `cp` a champion's trait, and `q` a quest's foe. `bt` without `z` names the
traits of a foe that is no elite, a mini boss's among them, at an elite's most, and never beside `cp`. Traits harden
a foe and pay nothing, so no grant is asked for them (`standMark`). The server wears the marks by the street's own
rule (`src/systems/dungeon/foeMarks.js` `wearStreetMarks`), so its copy has an elite's or a champion's health, blows
and traits. It rolls the body's list by them (`loot.js` `_base`), as it does a dungeon's marked foe. A quest's foe's
body is its asker's alone (`only`). `al` names an ally, which carries no other mark but `q` and `lv`, its level (An
ally). The marks are the page's word.

**A named level.** A dungeon's plain foe its page stood at a level of its own (`src.level`), such as a revenant's
band or a diver, is asked for with `lv`. The server builds its copy at that level, held between
`NAMED_FOE_LEVELS_BELOW` under its asker's level and its asker's own (`src/systems/dungeon/foeMarks.js`
`namedFoeLevelOf`), and with no scaling, as the page's own build takes none. So a page's word makes no foe stronger,
nor more than two levels weaker. A diver stood far from its player's level is built nearer it.

**A side.** A foe a spawner or a quest set on a side that is not its kind's own, such as a treasure's undead guards
(`exteriorFoes.js` `spawnFoe`'s team) or a quest's turned foe, is asked for with `sd`: the side's index among the
teams (`enemyTargets.js` `MOBILE_TEAMS`), never the players' ally's, which is `al`'s. The server's copy stands on
it, its team alone, as the page's own SetEnemyTeam sets it (`wearStreetMarks`). A side changes whom a held foe
fights, so a held foe's blow at another of its kind lands (`heldBlows.js` `heldSwingAt`). It changes nothing a foe
is worth, and no grant is asked for it.

**An ally.** A foe on its player's side (`src/scenes/gsAllies.js` `isAlly`, `allyKind`) is asked for with `al`
(`allyMarks`). The server builds it with no elite's or champion's mark and no scaling
(`game-server/src/heldBlows.js` `allyRecord`) and turns both its teams (`foeMarks.js` `wearAllyTeam`). `lv` is the
level its maker stood it at. The server takes the lower of that and its asker's level (`allyLevelOf`), so a false
level buys no ally stronger than a summon at the asker's own. No seat but its asker lands a blow on it (`foes.js`
`_hit`). A dungeon's own ally, a summon or a quest's ally among its loose stands, is asked for the same way. A
town's defender is a watchman asked for with `al`. A crime turns him back on the page, so his marks
change and the page asks for him again as a watchman (`outgrown`).

**A turned ally.** A quest hands its player a bodyguard by its team alone (`quest/actions.js` `ChangeFoeTeam`), so
its kind's own copy of its team is left. It is held as an ally all the same, with `q`. An ally that stood as an
elite, a champion, a leader or a mini boss, carried boss traits, or was scaled as a foe of the wilds before it
turned is held as a plain ally of its kind: its ask names none of those, and never `wl`, so no ask makes an ally
stronger than a summon at its asker's level. Such an ally is weaker on the server than it stood on its page. A
revenant, a bout's fighter, a giant and a villain's hunter stay the page's own.

**An asker's most, each side apart.** A room holds at most `ASKED_STANDING_MAX` of one account's asked foes.
Its allies and its foes are counted apart (`heldBlows.js` `heldOnSide`), each to that most, so a town's
defenders take no raider's place among the foes the server holds. An ask still being built counts on both sides.

**A blow between two held foes.** Where the server holds both foes, the page rolls nothing. At the swinger's
damage frame its pool asks the door (`gsLedHost.js` `maul`, `src/scenes/gsMaulHost.js`), which sends `swing`
with `at`, the struck foe. Only the page that leads the swinger may ask. The server (`heldBlows.js`
`heldSwingAt`) refuses a dead or missing foe, a foe of the swinger's own side and a swinger it holds paralysed,
and lets one foe swing at one target once each `LED_SWING_S`. Reach is `ledReaches` between the feet the two were
last reported on. The roll is the room's one roll of a foe's blow (`foes.js` `blowRoll`), on the struck foe's
sheet, landed by `_land`. An ally's blow on a foe is its asker's: the kill, the fighters and the body's loot.
Any other foe's blow is nobody's.

**The verdict on that blow.** The server answers the asking page with `maul`: the swinger, the struck foe, `d`
the damage and `far` for a blow out of reach. The page plays it as its own blow between two foes plays
(`hostCombat.js` `applyDamageToNonPlayer`), with the server's number in place of a roll, and lands that number
on its own foe through the foe's pool (`land`), told to nobody. Every page takes the health and the death from
the foes' records. A blade's dose is the server's to lay (`_dose`).

**A foe's shaft at a held foe.** The page flies a foe's shaft. Where the shaft of a held foe of its own meets a
held foe, the pool asks the same door with the shaft, and the `swing` carries `sh`. The server takes it from a
foe with a bow attack alone, no further than `HELD_SHAFT_M`, and rolls it on the bow. A shaft strays into
whatever it meets, so the struck foe's side is not asked.

**An ally and a foe of the server's own.** In a dungeon the server runs the brains of the layout's foes and a
rest's encounters. A held ally's blow or shaft at one goes up as `swing` with `fo`, the foe's number as a `hit`
names it, and `xs` for a rest's encounter (`gsDungeonLed.js` `serverFoe`). The server (`heldSwingAt`) takes it
only from an ally, at a foe whose brain it runs. It rolls the blow as one between two held foes, lands it as the
asker's, and answers `maul` with `i` and `fo`. The struck foe then hunts the ally (`allyBy`).

**A foe of the server's own that hunts an ally.** Such a foe hunts a held ally as it hunts a seat
(`game-server/src/allyHunt.js` `allyHunted`): the ally that struck it last for `ALLY_STRUCK_MS`, unless a seat
struck it since, else the nearest body. It turns between an ally and a seat only when the other is
`ALLY_SWITCH_M` nearer. Its brain runs at the ally's feet with a memory of the ally kept apart
(`seatSenses.js` `mindOnAlly`), and it casts at no ally. At its sprite's damage frame the server rolls its blow
or shaft on the ally's sheet (`allyBlow`): the melee reach rule of a blow at a seat, or a shaft's `HELD_SHAFT_M`
with nothing between. It lands as nobody's blow. The ally's asker is told with `maul`: `fo`, `at` the ally, `d`
and `far`, and its page lands that number on the ally through the ally's pool.

**A held foe's spell on a held foe.** A held caster's casts are its page's, as only the page sees where they go.
Where its area meets held foes, the page that leads it lands nothing and sends `fcast`: the caster, the spell's
stock index and each held foe it met (`on`), once a blast (`gsFoeCasts.js` `spell`).

**The server's landing of it.** `game-server/src/heldCasts.js` `heldCastAt` takes it only from that page, of a
spell its own copy of the caster holds, while the copy has the magicka and is neither silenced nor paralysed. It
paces the casts as a seat's (`CAST_BANK`, `CAST_FLOOR_S`) and spends each off the copy's magicka. An area about the
caster goes off at its middle, one at range where it met the seat it hunts. The spell lands from the copy on each
held foe its sphere meets, with a slack and nothing between, and the room runs its rounds. An ally's spell on a foe
is its asker's blow.

**A spell turned back.** A held foe's spell that the player's Spell Reflection turns back lands nothing on the
page's copy of the caster (`hostMagic.js` `applySpellToPlayer`). The page sends `fcast` with `rf` and no foes. The
server lands the spell on its own copy, once reflected, only while it sees a Spell Reflection on the seat
(`_wardChance`) and the caster stands within `FOE_TURNED_M` of the seat's body. One its Spell Absorption drank goes
up with `ab` instead (see the count's pools).

**A spell on itself.** A held foe's spell on itself alone, a Heal among them, goes up from the page that leads it
as `fcast` with `me` and no foes (`gsFoeCasts.js` `self`, called from `enemyCasting.js` `castEnemySpell`). The
server lands it on its own copy, from that copy's spells, paced and spent as any of its casts. A spell that only
heals lands nothing on the page. For `SELF_CAST_TAKEN_MS` after, the page takes the health the server holds, a rise
too (`gsLedHost.js`); before and after, a record only lowers it. A spell that does more lands on the page as well,
for what the page shows of it.

**A rider's charge.** Enhanced Riding's charge into a held foe (`rrRidingHost.js` `chargeFoe`) sends `charge`, the
foe and no number (`gsToldHost.js` `toldCharge`). The server (`game-server/src/seatCharge.js` `chargeAt`) rolls it
by the mod's rule (`rrChargeDamage`) from the seat's own sheet: its Hand-to-Hand's range, its agility and its
willpower. It lands as the seat's melee blow, once a foe. It takes the charge only where the seat's trail went
faster over `CHARGE_SEEN_MS` than its own feet can (`paceOfSheet`, past `CHARGE_PACE_SLACK`), which only a mount
explains, and passed within `RR_TRAMPLE_REACH` and `CHARGE_SLACK_M` of the foe. The knockback and the rider's
fatigue stay the page's.

**What the page still tells.** A held foe's copy on the page takes none of a number the page resolved on it
(`src/scenes/gsToldHost.js`): its health is the server's. Where the server rolls the blow, the page sends no
number: the player's own shaft and spell go up as `shot` and `cast` with `on`, a party mate's blow from the mate's
own seat, a companion's swing, shaft and spell as `ally`, a held foe's blow on a held foe as `swing` with `at`
and a held ally's on a foe of the server's own with `fo`, its spell as `fcast` and a charge as `charge`. An effect the server landed lies on no copy here, so its rounds are the
server's alone. In a dungeon the same holds for the page's loose stands (`gsDungeonLed.js`
`kept`).

**What is still told.** The page still tells the damage of a fall, a quest's kill, a power's own blow of the
player's that no blow the server rolled set off (`toldPower`), and any blow, spell or round by a foe the server
does not hold (Which foes).

**A power on a blow the server rolled.** The loot's follow-ups and Ruhn's Cleave ride a seat's swing or shaft
the server rolled, as the page's strike listener hears its own blow (`game-server/src/seatPowers.js`
`seatFollowUps`): Many Endings, Open Hand, Chain Lightning, Earthshaker, Dragonfire, Hammerfall, a short blade's
follow-up hits, and the Cleave on a melee blow. They run the page's own code (`lootPowers.js` `lootFollowUps`, `sigilSetPowers.js` `setCleave`) on the
seat's record, with the room as the door (`playerDoor.js`): its live foes but another seat's allies, its walls, and a
hurt that lands as the seat's blow. A set wakes at the Renown on the seat's sheet (`wearRenown`). A loot power's number goes to
the seat as `fu`, with the power's name, and the page shows it as its own follow-up (`gsShadowHost.js`
`showServedFollowUp`).

**A wound a rolled blow leaves.** Venom Strike, Open Wound and an arrow's poison are kept in a book for each seat
(`game-server/src/seatWounds.js`), paid once a step as the seat's own blow, and go with the seat. An arrow's explosion
lands with its blow. The foes that fight a seat, for Outnumbered, are the held ones that hunt it within reach, with 2 m
of slack (`seatPowers.js` `inCrowd`). A blow the seat's shield blocked says so on its `harm` (`bl` 1), which arms the
page's Shield Counter as it does the server's (`06-Systems/Damage-Affixes.md`).

**A power on a foe's blow the server rolled.** A foe's blow or shaft the server rolled and counted pays back the
thorns the seat wears (`seatThorns`, `lootThorns`) and Spite of the Spurned's share (`setSpite`), never a foe's last
point. Spite's share is of what the count took, at the foe's own scale. The thorns' share is of that hit as it was
before the seat's armour, which the roll's resolution carries (`beforeArmourTimes`). The page marks such a blow
(`servedPlayerBlow`) and pays neither for it. A blow that takes the count under the Wrath's line also strikes the
Wrath's Nova on the room's own foes (`seatHurt`). A foe its page leads takes the page's Nova instead, as the page
tells it.

**Why a number is told.** The page names why it tells a number (`wy`, `src/net/gsWire.js` `GS_TOLD_WHY`, from the
damage door's own word by `gsToldWhy`): a spell's later round, a party mate's relayed blow, another foe's or a
companion's blow, no one's blow (a fall, a kill the page judged), or the player's own blow of another kind (a
power's). A number that names none is the player's own shaft or spell, which an honest page never tells. A fall
carries `fl` and a quest's kill `qk`, the proof the server checks it by. Each told number is logged with its kind
and its reason (`declared:`). The reason is the page's word.

**What a told number meets.** `GS_DECLARED` says (`game-server/src/ledTold.js`). Under `log`, the default, it stands
as told, capped and counted (`ledDeclared`). Under `refuse` it stands only where the server backs it with what it
holds itself, whatever reason it names. A fall stands as the drop the server saw in the foe's reported feet over
`FALL_SEEN_MS`, by the pools' own rule (`FALL_HP_PER_METRE` past `FALL_DAMAGE_THRESHOLD`), and never more than
told; the drop is then spent. A quest's kill stands on a foe this seat's account asked for as a quest's, and takes
its whole health. Both are nobody's blow. Any other told number is refused. In both modes a kill made mostly by told
numbers pays from an allowance (Kills no work is proved for).

**Kills no work is proved for.** A page asks for its held foes, tells some of the numbers that land on them and calls
up allies, so a kill of those alone proves no fight. Each foe keeps what took its health in three parts
(`game-server/src/unprovedKills.js` `noteHealthLost`): numbers its page told, blows of strikers its page called up (a
held ally, a foe on another foe, a companion the record does not list), and the player's own blows as the server
rolled them. A held foe that lost at least half to the last pays as any foe does.

**Whose allowance a kill takes.** Any other kill of a held foe takes one from a character's allowance:
`STATED_KILLS` where told numbers did more, `CALLED_KILLS` where called strikers did. The character charged is the one
that told the numbers, else the killer, else the asker, whichever is still in the room.

**A kill past the allowance.** The damage still lands and the foe still dies. The kill pays nobody: no home hears of
it, no other fighter has its Renown, and the body lies bare. A world event still counts the foe among its dead. Each
is counted (`cheat.stated-kill`, `cheat.called-kill`) and logged (`unproved kill:`). A foe carried over a room's edge
keeps its parts, and a body that paid nothing pays nothing there.

**An allowance.** `game-server/src/allowances.js` `takeAllowance` holds a number of tries that come back with time, on
the wall clock. It is kept in the character's carries, so another room, another worker, a new socket and a restart
that keeps the carries all go on with what is left. A seat that plays no realm character has none and is never
short, since none of its kills reaches a home. An honest player's kills by told numbers or allies stay well inside
theirs.

**An item's missile.** A wand's or a staff's missile at a held foe in a cell or a building is flown by the page, as
a book's is. Its `cast` names the piece (`it`) and the held foes it reached (`on`), and no book place
(`gsMagicHost.js` `land`, `readGsCast`). The server finds the piece in the seat's pack and casts the piece's own
spell, free of magicka (`spells.js` `_cast`).

**The Ring of Namira.** A held foe's blow at a wearer of the ring is reflected at the roll's tail, by the foe's team
(`artifactEffects.js` `onPlayerStruckByEnemy`). The page's copy takes none of its own reflection. The server gives
a held foe a door before its blow (`heldReflect.js` `armHeldReflect`), so the reflection lands through the room's
one landing as the wearer's blow: its death, its fighters and its kill.

**A leader.** A raid crowns its leader, the season its Colossus and a hunt its mark once the foe stands, so each
is first held as a plain foe. The page then lets that copy go and asks again by the new marks (`pump`). Until it
does, the plain copy's record is not the crowned foe's: its health and its death are not taken (`outgrown`), and
the crowned copy's health is taken whole. `rl` 1
names a raid's leader and 2 the Colossus, on an elite alone. The server crowns its copy with the page's own
promoters (`src/systems/eliteFoes.js` `promoteRaidLeader`, `promoteColossus`) and gives it a leader's most
traits. `hm` names a hunter's mark: its body carries its kind's own drop and no elite's pieces. No loot is laid
on the server's copy, since its body's list is rolled apart.

**A mini boss.** A staff event crowns its mini boss the same way. `sb` names it with `hp`, the health it stands
on here (`promoteStaffBoss`): never under its kind's own, nor over `GS_STAND_BOSS_HP_MAX`. The server's word of
that health is no new mark. Every hit on it is the server's roll, and is then taken by the rule of its page's
own door (`eliteFoes.js` `staffBossTaken`, `foes.js` `_land`). A spell lands a tenth. Any hit is held to a
hundredth of the boss's health, split among the seats fighting it. Paralysis never holds it
(`isImmuneToParalysis`).

**A revenant.** A revenant's sheet is its record's, which only its page holds. The ask names the terms the body
stood on under `rv` (`gsWire.js` `readGsRevenant`): `id`, `rk` its rank, `wr` its wrath, `wd` its wounds and
`ad` its lessons as masks, `wq` its weakness, `dr` the Dread. Each is held to its bound, and a weakness its
kind cannot draw is drawn again from its id. The server wears them over every other mark by the rule the page's
own stand calls (`src/systems/revenant/revenantSheet.js` `wearRevenant`, `standRevenant`), under its sky, and
builds a class foe its rank's levels higher. The terms are never compared, so a lesson learned as it stands
starts no new ask. Every seat's blow on it is weighed by its copy's lessons and weakness
(`serveRevenantRules`). A sworn one stays the page's own.

**A dungeon's revenant.** A dungeon's revenant is asked for by its terms and never `lv`. A class foe of it takes
no dungeon scaling, since its page builds it at its rank's level with none (`restEncounters.js` `ranked`). A
monster of it takes the dungeon's, as its page's build does.

**A name taken as it stands.** A foe that kills its player, or fells a companion, may take a revenant's name
where it stands (`revenant.js` `revenantDeed`). Its page stamps the name on it and leaves its health and its
kind's sheet as they were (`namedRevenant`). A held one keeps its copy: the page tells the server once with
`named`, the name's `id`, `rk`, `ad` and `wq` under `rv` with `nm` 1 (`gsWire.js` `readGsNamed`). The server
stamps its copy the same way (`stampRevenant`, `ledRevenant.js` `revenantNamed`), and from then on the copy goes
down at no health. Another seat's word, a second word, or one for a dead copy is refused and counted. An ask
for such a body names `nm` 1 too. One stood at a level of its page's is asked for with `lv`, and `named`
follows once it is held. A copy told another name is let go (`outgrown`).

**A revenant's falls.** A revenant does not die of a blow: its page plays a last stand, a tearing away or a
kneel. So the server's copy is never dead (`game-server/src/ledRevenant.js`). At no health it is down: no body is
laid, no blow lands on it or by it, and its record says `dn` (2 for its asker's own whole kill) and `sn`, its
last stands so far. The page keeps its foe's last health until that word (`gsLedHost.js` `lands`), then plays
the fall through its pool's door once (`fallen`). It tells the server with `fate`: `k` 1 a last stand,
with `rk` its rank now, or `k` 2 a kneel. A stand is taken only from a copy that is down with a stand left:
it rises on its rank's share (`standHealth`), loses no health to the roar, and strikes with phase two's blows.
Every other end is `gone`.

**A revenant's trust.** The terms are the page's word, as an elite's mark is, and the server rolls no body for a
revenant: an executed one's pile and trophy, and every change to its record, are still the page's. Which fall
the page plays is its word too, since the will is broken by staggers and dodges only the page sees. A held
revenant goes over a cell's edge with its stands, its phase two and whether it is down (`ledCarry.js`).

**The page's word.** That a raid, a posting or a staff event stands behind such an ask is the page's word, as
the marks are: the server holds no ledger of them. A foe named as one is as hard to fell as the real one.

**A spawn's grant.** `GS_GRANTS` says whether a marked foe's ask must stand on the relay's spawn grant: `off`,
`log` or `on`. The relay rolls which members of a stand are elite and each one's champion trait, and signs them
(`src/net/grantLaw.js`). The page shows the grant its foe stands on with the ask (`src/net/standGrant.js`
`ledGrant`: `gr`, `gi`), and the server reads it with the relay's public key, `GS_SPAWN_KEY`
(`game-server/src/spawnGrant.js`). An ask that names an elite, a champion, a leader or a mini boss is refused
when it shows no grant, one the relay did not sign, another account's, another room's, one that ran out, a
member the grant does not have, a mark the relay did not roll, or a member that stood before. A plain foe, a
quest's foe and a foe its character carried in need none.

**What a grant proves.** An elite or a champion of the street is the relay's roll. A page sets a leader's and a
mini boss's marks after the stand, and a dungeon's search sets its elite's. For these a grant proves only that
the relay counted the stand, and one member stands one foe. A kind whose marks the relay never rolls (`kept`) is
believed, as every page believes it. Under `log` nothing is refused: each reason is logged once a seat and
counted on its leave line. With no key the setting is `off`, and the start says so. The relay's own buckets
bound how many grants an account gets only while its law enforces (`grantMode`).

**A stand with no grant.** A page whose grant does not come, or which the relay refuses, stands its street foe
plain: it rolls no elite and no champion of its own (`exteriorFoes.js` `spawnFoe`), so the server holds it. A
foe whose elite its caller decided asks `kept`. A fallen star's master is one: its waves ask the star's own kind,
whose marks the relay rolls, and the master does not (`starfallHost.js` `stand`).

**A grant owed.** A stand whose grant did not come in time is owed one (`src/scenes/grantOwed.js`). Its kind is
asked again, alone, with a longer wait, up to `GRANT_OWED_TRIES` times, and the member is laid on the foe when it
comes. So a searched grave's elite or a delve's captain in a dungeon stands on a grant like a street foe. A plain
encounter asks none, since its grant names its species. While a marked foe's grant is owed, its page asks the server
for none of it (`gsLedHost.js` `stand`), so no ask is refused for the want of it. A marked foe taken over from a
player who left waits the same way: for the grant handed to it, and for one asked anew at once as `kept`. The first
to come is laid on it.

**An ask's reach.** The server stands a foe of a page's own within `LED_STAND_M` of its asker's body
(`src/net/ledStandLaw.js`, shared by `game-server/src/ledFoes.js` and the page). The page asks for one only once
its player stands that near across the ground (`gsLedHost.js` `stand`), so a camp a map square from a town is
asked for as the player walks up, with no refusal and no wait. The height is the server's to weigh.

**A foe of the wilds.** The street's build makes a foe of the wilderness tougher by the hour, the place, its kind
and its player's standing (`exteriorFoes.js` `spawnFoe`). The server works the same scaling out for a foe it holds
in a cell (`game-server/src/wilds.js`), and wears it between an elite's mark and a champion's, as that build does.
The standing is the asker's record's, the hero's threat its level and Renown, and the hour the sky's clock read off
the wall clock (`src/net/skyLaw.js`). The ground is the server's own reading: the asker's body against the
footprint of the location in its map pixel, from the game's maps (`onLocationGround`). On a location's ground no
foe is scaled. Past the Bay the server holds no map, and takes the ask's word (`wl`).

**A dungeon's foes.** The server's build scales a dungeon's foe as its page's build does (`foes.js` `_build`,
`seatChallenge.js` `buildScaling`): by the place's veteran and, for a layout's foe, by the standing and the hero's
threat of the seat the room first stood for (`seatScaleOf`, kept as `scaleFor`). A seat that joins after changes
nothing. An elite or a champion takes its own part of the health over that, and the room's packs grow by the level of
the party's leader (`05-Combat/Harder-Enemies.md`). A rest's encounter, which every page stands as a puppet, takes the
place's alone. A record that names its
level takes none, and an ally answers no hero. A room built again from its keep is scaled for the seat that stands
it then.

**Whose scale a blow takes.** A foe's health and skill are the server's, scaled as above. The scale of its
blows is not: the server rolls a foe's blow at a seat with the foe's scale held out (`seatRolls.js` `rollAtSeat`),
and the struck page multiplies the roll by its own copy's scale (`gsFoesHost.js` `servedRoll`). So each player is
struck by its own level and Renown, in a cell as in a dungeon.

**Whose accuracy a blow takes.** Whether a blow lands is the server's roll, so the roll reads the struck seat's own
hero miss cut (`Balance-Arc.md`), not the cut of the seat the room was built for. A foe answers the hero where
each page's copy of it reads its own: a layout foe and a rest's encounter, unless its record names its level, and a
led foe that its asker's dungeon or wilds terms scale (`answersSeatHero`, `seatChallenge.js`). An ally never does.

**A foe promoted after its ask.** A raid crowns its leader, a bout tags its fighter and a quest may take a foe once
it stands, after the ask has gone. Each report compares a held foe's kind and marks with its ask's. One that
changed is let go (`gone`), and asked for again where its kind is still one the server holds.

**When a foe is asked for.** The server places a foe by its asker's body. So the page asks for none until
`LED_BODY_MS` after it first told this room where the body stands (`gsShadowHost.js`). With each report it asks
for every foe of a held kind it stands that the server does not hold yet. A refusal is no last word: the server refuses
what it cannot place yet, and more asks than its rate. The foe is asked for again after `LED_ASK_AGAIN_MS`,
twice as long each time, to `LED_ASK_AGAIN_MOST_MS`. A foe its character carried in from the last cell is no
new ask of the room's rate (`restEncounters.js` `_standRefusal`): a fight at a cell's edge crosses it often.

**No foe stays unasked.** An ask with no answer in `LED_ASK_LOST_MS` is taken as refused and waits as a refusal
does (`gsLedHost.js` `dropLost`); a body's ask is said again at the next report. An answer that comes after that
names a copy the page no longer waits on, so the page tells the server to let it go (`gone`). A seat out of the
fight is answered its ask with no number (`game-server/src/seatOut.js` `answerOut`), so the same wait applies; its
ask for a body is left unanswered, since a page takes a body's refusal as the room's last word.

**How many foes one player has standing.** A walled room holds `ASKED_STANDING_MAX` of one account's asked foes
at once, a pack round its bounty. A room with no walls holds `LED_ASKED_STANDING_MAX` (`restEncounters.js`
`askedMost`), since every foe of its page's pools is asked for there: a raid at its most with its leader and a
wave of the watch beside it. It is one frame's worth, so a seat is told every standing foe of its own.

**How fast one player asks.** An account asks a room for at most `ASKED_PER_WINDOW` foes in `ASKED_WINDOW_MS` while
its body stays put (`restEncounters.js` `asksAllowed`), or `LED_ASKED_PER_WINDOW` in a room with no walls. There a
body that moves may ask for more: `LED_ASKED_STANDING_MAX` more for each `ASKED_RENEW_M` it moved since the first ask
of the window. The page lets a foe go that far behind its player (`exteriorFoes.js` `ENCOUNTER_CULL_DISTANCE`), so a
fast journey meets a whole standing set anew in that distance. The distance is the server's belief of the body, which
runs at a journey's top and, while `GS_PLACES` is off, follows an unexplained placement. A page may take its foes down
and ask again, so moving earns at most `ASKED_MOVING_SETS` (two) sets a window. A body that stands still, climbs or
walks back and forth asks for no more, and a walled room takes no more at all.

**A foe held again.** A foe let go and held again (a new room, a join again) takes the health the server holds
whole (`gsLedHost.js` `letGo`). A copy weaker than the server's would fall first, while the server's foe stood,
and leave a body with no list. A character's carries bring the health over a cell's edge, so both sides agree.

**The pools.** A pool says it is stepping and is answered the door to the held foes (`src/systems/ledDoor.js`
`ledDoorOf`). `exteriorFoes.js` and `cityGuards.js` use it, in a building and outdoors alike, so no scene hands a
pool its door. A dungeon's own pool is `src/scenes/gsDungeonLed.js`.

**A dungeon's loose stands.** In a dungeon the server runs, the layout's foes and a rest's encounters are the
server's own. A foe the page stands loose past them is held as a street's foe is: a quest's, a searched crate's
ambush and its elite, a bounty's pack, a vault's guards, a body that rises, a hostile summon. It is asked for by
its number on the dungeon's own lane, so a party member's page finds its puppet of it. The server scales it by
the place and by its asker (`foes.js` `_ledScaling`), as that page's build does. The welcome says whether the
server runs this dungeon's foes (`setDungeonServed`): a dungeon it does not run is the page's. No foe is
carried out of a dungeon or a building: only a cell's are.

**A blow in a dungeon.** A swing that reaches a held stand rolls nothing (`gsBlowHost.js` `servedSwings`) and
goes up by the door (`sent`). Its verdict lands whole on the page's own foe: no trait, shield or party weight of
the page's takes a share again. A dungeon sends every shaft and cast up, and the server flies them at its held
foes too. So the page's own shaft lands nothing on one (`foeShaft.js` `gsLandsShaft`), and its spell takes no
health (`flown`) while its lasting effects stay the page's. Any other damage the page resolved is told (`told`),
and the page's copy keeps none of it (`kept`).
A held stand's blow at the player is asked of the server. The dungeon's own stream names no held foe (`rest`),
or it would stand a second puppet of each.

**A cell.** The page's shadow host joins a cell where the world host gave it the world's frame
(`gsShadowHost.js`, `toWorld`). The room's frame is the world's own metres: the map's units over
`STEP_UNITS_PER_M`, the height as it is (`roomFrame`, `worldMetres`). The seat's health is counted as in a
building, and a cast on the caster alone goes up. A server whose reach stops short closes the knock
(`CLOSE_ROOM_SHUT`), and the page knocks at no cell again until it reloads.

The body is where the page says (`fieldBody.js`), no faster than a pace allows. `GS_CELL_PACE` names the law
(`cellPace.js` `CELL_PACE_LAWS`). Under `journey`, the default, the pace is the relay's ceilings for the seat's
sheet (`stepCeilings`) at the fastest carrier, times the most a journey's pace counts for in a cell (`paceCapOf`),
whether a journey runs or not (`fieldMps`). So a journey at x100 is believed whole, and so is a page as fast with
none. Under `log` the body moves the same, and the log says each `FIELD_SAY_MS` what `own` would hold. A
placement past `FIELD_PLACE_M` after the first word asks a dungeon's causes (A placement's cause): a place the
body stood, an order, a staff seat, an anchor, a respawn and a journey's far pixel. One with none is said in the
log and stands under `GS_PLACES=log`; under `on` it is held to the pace as any batch.

**A cell under its own pace.** Under `own` the body goes no faster than its character's own pace
(`ownCeiling`): its run at the relay's headroom, its gallop where its record holds a horse or a cart, a flight's
where it holds a dragon, a ship or a boat. A time bank like a dungeon's replay holds the seconds its frames
spend. A fall costs nothing, and a rise costs as the relay's law counts one (`stepOver`). A journey's pace
counts only for a step along the line of one its page named, at the server's pace (`seatTrip.js`). A step past
the pace stands where another seat's
body carried it (`_carried`): a wagon's rider beside its driver, near it at both ends of the step. Any other is
held to the pace and catches up at it. A staff seat is held by the `journey` law.

**A journey's pace.** While its clock runs past 1 the page names the line it walks (`trip`,
`src/scenes/gsTripTell.js`): its autopilot's way ahead (`journeyLine.js`), or the heading its body moves along
where none drives, as at the helm. It names it again when the way changes, and says the end at once. It names
no pace. The server decides one from what it holds (`journeyGround.js`): a road's or a track's of Basic Roads'
arrays, a hamlet's or a village's streets', else the open ground's; past the Bay a road's. A held foe alerted
to the seat slows it as the page's governor does, to the near-enemies pace its player set. A paralysed body
walks at no pace.

**A journey's line.** A step ending more than `JOURNEY_LANE_M` off the line is the character's own. The page's
word or a death ends the journey. A fight's frame does not: the page travels on past a foe that swings at it, and
names its line again only when its way changes. It goes with its character over a cell's edge. A journey the
judge let go names its far pixel (`journeyTo`), and a landing there within `JOURNEY_LAND_MS` is its end, once.

**A journey's step.** A fast journey's page places its body as it goes, and at a journey's pace one placement can
pass `FIELD_PLACE_M`. A long placement that ends on the line of the journey the body walks (`seatTrip.js`
`onTripLine`), no further than the journey's law lets any batch go, is a step of the journey
(`fieldBody.js` `_tripStep`, the cause `trip`). It counts as caused, and the log says nothing of it. One off the
line, or past the pace, meets the placement law as any other. The own law asks a journey's step no cause, since its
pace already judges a step along the line. The log law's measure of the own law judges it the same way.

**A batch past the pace.** Each batch held to the pace counts in the leave line's `past the pace`. The log says
one at most once in `FIELD_SAY_MS`, with the count so far (`fieldBody.js` `_pastSaid`). It names how far the
batch went and how far it was let go, and the time since the batch before it. It names the time its own frames
cover, and what moved it. That is `stepped` for its page's steps, `placed`, or `free` for a way the server does
not model, such as a climb or a ride. It also says whether the batch ended on its journey's line.

**How far a batch may go.** Under `journey` a batch may go the pace over the longer of two times, and the slack
(`fieldBody.js` `_journeyReach`). One is the time since the batch before it. The other is the time its own frames
cover, as far as the clock gave that time (`_spend`, out of a bank that only real time fills). The server stamps a
batch as it comes, so batches the network held and let go together arrive at once. Their frames still carry their
time. A journey's step meets the same bound.

**A held foe's body.** The server mints a body for each held foe whose death it called (`loot.js` `fell`). In a
room with no floor the body lies where the page led the foe. Every page that stands the foe shows the server's
list on its body in place of its own (`src/scenes/gsBodyHost.js`): the foe's own page, and each page that holds a
puppet of it. The list is the room's pieces not yet taken, what reached the foe alive, and this player's bonus. It
follows the room's word as others take from it. Until the list comes the body is shut. Nothing is written under an
open window.

**A take off it.** Each take is a claim to the server, kept in the claimer's ledger
(`src/systems/loot/claimLedger.js`). The piece leaves the pack until the verdict. A grant gives it back under the
server's id. A refusal for where the player stands says the server's reason, and the piece shows on the body again
while the room's word still has it. A piece the player lays on the body goes back to the pack. The relay carries
nothing of such a body: its owner's page offers no pile of it (`bodyLootHost.js` `placesLeft`) and answers no
take, peek or claim a peer sends.

**Coin off it.** A realm character's granted coin comes as its home's change (`gsBodyHost.js` `verdict`), so the
page claims a server body's coin of nobody: `compose` marks each gold stack on the list as told
(`src/systems/coinOrigin.js`). The window still shows the coin in the purse at the click, and the ledger lifts it
out until the verdict. That lift is told to the purse's flow (`roomLoot.js` `liftPiece`, `gainGate.js`
`goldPlaced`), so the purse's read (`goldRead`) never takes waiting coin for gold the page paid out. A coin read
as paid out comes off the home's count, and the grant would only put it back.

**A watchman's body.** A watchman is his asker's to answer for. His body's box is his asker's account's alone
(`only`): no other seat hears its word or its list, and another seat's claim finds no body. It carries his kit
only for an asker who felled him. One another hand felled is bare: every place of its list is gone, and it rolls
no bonus. His page shuts his body as he falls (`cityGuards.js`), so the kit that page rolled is never on it.

**A blow on a watchman.** A seat's blow that lands on a watchman is an Assault, told to its home once a seat a
watchman, and his death by its hand is a Murder with the watchman fallen (`game-server/src/seatCrimes.js`). A home that
holds the law keeps them for its court.

**While the body lies.** The page keeps the foe held while its body lies in its pool, so the server keeps the
body's box. The foe's own page tells the server when the body is gone. A dead puppet stays held until the server's
record says it died, which may come after its owner's stream does. A body first heard of as a body is held as one
(`puppetOf` with `dead`).

**A body with no list.** The page never rolls a list in the server's place. What the page rolled for a held foe
is gone as the foe falls, and its body waits, shut, for the server's list however long that takes. A foe can fall
on the page alone while the server's copy stands, and then the server has no body for it: a record that says the
foe stands, read `BODY_LIVES_AFTER_MS` or more after the fall, lets the body go. A body let go holds nothing of
the server's and is asked for no more. When the socket closes or the page leaves the room, no claim in flight is
answered and nothing comes to the pack without its verdict. Every body the page held is set aside for the next
room.

**Over a room's edge.** A cell is a room of its own, so a walk over its edge is a leave and a join. A realm
character's held foes go with it in its carries (`game-server/src/ledCarry.js`, `seatEvents.js`), which the room
table keeps between seats. Each is carried as what it was built from, the health it has, and for a body its box
with what was taken. A foe that stands always goes. A body goes too, from a room left empty and from one where
others stand, unless another seat fought for it (`bodyStays`: its box was minted for more than one fighter, and
it is not its asker's alone): then it lies on for that seat.

**A foe that left falls once.** A room holds a foe until its page takes it down or its seat walks on
(`restEncounters.js` `holds`). After that nothing lands on it there: no round of a spell it held, and no blow of a
companion still on its way (`foes.js` `_land`). So it falls in the room it stands in, and pays its kill there. A
lasting spell does not go with it.

**A box carried off.** It is closed where it lay (`loot.js` `carryOut`), so a piece is taken in one room only. A claim
answered there before is answered the same again. Any other is refused as `unborn`, and an open shows nothing.

**A carried foe asked for.** In the next room the page asks by the same number, and the server stands the
carried foe in place of a new one (`restEncounters.js` `stand`). It does so only for an ask of the same species
and marks. A body is kept within `LED_CARRY_MS`. A foe that stands is kept until its page asks for it or newer
ones push it out, so one at a player's heels comes back with its wounds after any stay in a building. Its grant
was judged where it first stood, so no grant is asked again. A character carries `LED_CARRY_MAX` at most.

**Carried over a restart.** Under `GS_MEMORY=on` the stop writes every character's carries once, after each worker
drained and each seat handed its carries back (`game-server/src/carryMemory.js`, `carries.log` in the rooms'
memory). With its held foes and bodies go the wards and buffs the server judged on it, its skill uses' fractions,
its swing and jump buckets and its allowances. The next start reads them once and deletes the file, so a crash later brings back
nothing older. A page left open asks for its foes again by their numbers: each carried foe stands at its wounds,
and each body lies with its list. A crash keeps no carries.

**A foe felled as its seat left.** A death is told at the room's next turn, so a socket that closes under it
leaves a page that still shows the foe standing, and asks for it so. A body that fell no more than
`LED_UNHEARD_MS` before its seat left is carried as `unheard`, with whether its asker's blow felled it. An ask
that calls it standing is answered with the body: the foe stays dead, its record tells the page, and names its
asker's own blow. An older body asked for as standing stays carried, and a new foe stands.

**A body set aside.** As its room is left the page sets each listed body aside (`gsBodyHost.js` `park`). It
shows nothing of the server's, keeps its quest's pieces, and is shut where it holds nothing else. The page asks
for it once in each room it joins, by its foe's number, as a body (`cy`). A room that carried it lays it where it
lay, with no check of where its asker stands, and its list comes as any body's does. A building with no body for
it leaves it shut. A visitor's seat has no carries, so its bodies lie on in the room it leaves.

**A body in the cell behind.** A cell with no body for an ask means the body lies in the cell behind, kept
there for a mate who fought for it. The page makes it a target again, and a press says where to search it from
(`gsBodyHost.js` `away`, `gsWords.js` `GS_BODY_AWAY_TEXT`). Back in that cell the ask makes it its asker's again
(`_standKept`).

**A crowded cell.** A cell is thirteen kilometres wide, and a town's whole crowd stands in one room. So a room
with no walls holds up to `LED_ROOM_FOES_MAX` foes and bodies, where a walled room holds one frame's worth.
Each seat's frame carries the held foes that seat is told (`restEncounters.js` `recordsBySeat`, `foes.js`
`seatFrame`): its own, the standing first and then its newest bodies, then the others' within `LED_TOLD_M` of
its body, the standing and the nearest first, `SHARED_FOES_MAX` in all. A seat with nothing to hear is sent no
frame. A full frame goes to every seat with `XF_STANDING`, so a seat keeps the bodies it holds. A foe that did
not change is told to a seat that walks into its range at the next full frame. A body whose asker's seat has
left lies `LED_ORPHAN_BODY_MS` for it to come back to, then goes.

**A quest's pieces.** What a quest gives its foe to carry is the quest's own (`src/systems/loot/serverBodies.js`
`isQuestPiece`), and the character's home proves it by the quest's key. Those pieces stay on the body as the foe
falls, beside the server's list, and through every rewrite of it. Taking one asks nothing of the game server. A
body that holds one is open at once, and a body let go keeps them.

**A foe that should have been held.** A foe of a held kind can fall with no server to hold it: before its ask was
answered, or while the game server cannot be reached. While a realm character plays in a room the server holds
foes in, its body keeps its quest's pieces and nothing else (`unservedBody`). The room is the one the shadow host
told the server it stands in (`ledDoor.js` `serverHoldsFoesHere`): a building, or a cell unless the server said
it runs none. A character the page keeps itself is untouched. Such a body says why it is empty the first time
it is opened (`src/systems/gsWords.js` `GS_UNSERVED_BODY_TEXT`, said by `corpseMarker.js`).

**What a held foe does not close.** The page decides when its foe swings, so a changed page can keep its own foe
from hitting it. The
server builds the foe from the kind and the marks the page names, with no proof of the spawn behind them, and
without the open zone's scaling or the zone's watch's. The scale of a foe's blow is the struck page's to apply. A foe of a kind the server does
not hold carries its page's own roll, read and claimed through the relay. In a shared dungeon a stranger's shaft
or spell can meet a held quest foe that stranger's page does not show.

**A told number under each mode.** Under `GS_DECLARED=log` a number the page tells on a held foe is taken, capped
and counted (`ledDeclared`). Under `refuse` only a fall the server saw and a quest's kill stand. So a number an
honest page still tells is refused there: a power's own blow set off by a blow the page resolved (a loot
follow-up or Ruhn's Cleave off a foe the server does not hold, a path's rider, a revenant's art, the Warden's Nova), and a blow or a spell of a foe the server does not hold.

## The wire

The frames go over the game server's own socket. The relay carries none of them.

| Frame | Way | What it says |
|---|---|---|
| `hello` | up | adds `id`, the player's relay id, so a foe's target names this seat, and `pass`, the relay's pass for that id in this room (`gp`), when the page has it. Adds `sheet`: `sk` the skills of the weapon in hand, HandToHand, CriticalStrike and Dodging, `st` Strength, Agility and Luck, `w` the weapon in hand as [template, material] (absent for a bare hand). The server reads it only for a seat with no record, and only where it is weaker than the raised sheet. A malformed one is no claim. `vt` 1: this client reports its health (A seat's vitals). |
| `welcome` | down | adds `id`, the relay id the seat answers to, or null when it answers to none. Adds `foes: true` when the server runs this room's foes. With it comes `loot`, the dungeon's key (`dungeon:<locationId>`): the server owns this room's loot. `lb` is 1 when the server rolls this seat a bonus there: a realm character whose record's read answered or is still coming. `vt` 1 when the server counts this seat's health. |
| `stats` | down | `stats`, the motor stats the seat's body runs on from now: a record read after the welcome (Waiting for the record). |
| `foes` | down | the room host's foes frame (`n`, `k`, `f`, `tm`, and `lc` when full), keyed `dungeon:<locationId>`. `x` carries the rest encounters, and a full frame sets `xf`: `XF_WHOLE`, or `XF_STANDING` once the room has forgotten a body. A dungeon's full frame also says `gz`, the group its foes stand for past one (`src/scenes/gsRoomStand.js`). A caster's record carries `c`, its cast's number, and `s`, the spell's index. Every `GS_FOES_MS` while something changed; a full one after a join and every `FOES_FULL_MS`. A layout foe's first record and each full frame's say the room's marks: `z` 1 for an elite and 0 for none, and `cp` a champion's trait. A traited foe's record carries `bw` 1 in its wrath and `bv` its ward's share. A dead foe's record carries `j`, the relay id of the seat whose Soul Trap it held, and `q`, the trap's roll settled (100 taken, 0 failed), for `KILLED_BY_MS`. A foe's record carries its wind-up while it winds up, as a room host's does: `wk` the shape and its flags, `wy` its yaw, `wl` the ms to its landing, `wo` where it was wound up and `wn` its serial, with `wp` a shot's or a leap's point. For `WIRE_LANDED_S` after the landing, `wk` has the landed flag and `wl` is 0. A held wind-up's `wl` runs to its landing unheld, and it has the landed flag through its hold (The hold). `ws` is 2 while the foe overreaches. At any other time the record carries none of them. A live foe that is not hostile carries `pc` 1: a passive one from its build, and one a language check or a spell calmed. |
| `hit` | up | `i` the layout foe, `kind` melee. With `xs` 1, `i` is a rest encounter's number. `q`, 1 to 65535, is the swing's number, which the verdict says back. `w`, `u` or `bh` name the piece the swing struck with (The hand's piece). `sw`, `oh`, `tc` and `tu` are the swing's terms, and `wy` says why a number is told, with `fl` 1 for a fall and `qk` 1 for a quest's kill. The server refuses a `hit` of kind arrow or spell. |
| `blow` | down | the verdict on a `hit` or on a shot's shaft, to its seat alone: `i` (and `xs`) the foe, `d` the damage that reached its health (the damage the blow rolled where its own roll felled the foe: A strike that fells), `no` 1 for a blow refused, `pz` 1 for a dose spent, `cr` 1 for a critical strike and `bs` 1 for a backstab on a blow that took health, `ss` what each of the weapon's strike spells took, in order, when any took health (A strike's number), and the hit's `q` or the shot's number `sh`. The client leaves a malformed one unplayed (`readGsBlow`). |
| `files` | down | `gf`, the mark of the server's copy of each game file a dungeon is built from (`GS_MARKED_FILES`), each `[name, mark]`: the first sixteen hex digits of the file's SHA-256 (`fileMarksOf`). Sent after the welcome of a room built from the game's files. |
| `gfx` | up | `f`, the marked files whose copy on the page is not the server's. The server logs it once a seat and refuses nothing. A malformed one closes the socket. |
| `swing` `at` | up | on a `swing` frame: the held foe the swinger's blow is at, 1 to `FOE_SEQ_MAX` and never the swinger. `sh` 1 says the blow is a shaft that met it. A malformed one closes the socket with 4002 (`readGsSwing`). |
| `swing` `fo` | up | on a `swing` frame in place of `at`: a foe of the server's own the held ally's blow is at, as a `hit` names it, with `xs` 1 for a rest's encounter. `sh` 1 for a shaft. A malformed one closes the socket with 4002 (`readGsSwing`). |
| `fu` | down | a power's follow-up the server rolled on a blow it rolled, to its seat alone: `i` (and `xs`) the foe, `d` what it took, `w` the power's name, at most `GS_FOLLOW_UP_WORD_MAX` letters. The client shows it as its own follow-up and lands nothing (`readGsFollowUp`). |
| `maul` | down | the verdict on a `swing` with `at`, to the seat that asked: `i` the swinger, `at` the struck foe, `d` the damage that reached its health (0 a miss) and `far` 1 for a blow that did not reach. With `fo` (and `xs`) it names a foe of the server's own and one held foe, `i` or `at`, never both: the held ally's blow at it, or its blow at the ally, told to the ally's asker. The client leaves a malformed one unplayed (`readGsMaul`). |
| `ally` | up | a companion's blow: `i` the layout foe (`xs` 1 for a rest encounter), `n` the companion's number on the player's own lane, 1 to `FOE_SEQ_MAX`, `m` its species, at most `FOE_TYPE_MAX`, and `f` its feet. `sh` 1 for a shaft, or `sp` a spell's stock index under `GS_SPELL_INDEX_MAX`, never both. `rv` a sworn revenant's record id, at most `GS_REV_ID_MAX` characters; a crew hand sends none. It carries no damage. The server reads it with `readGsAllyBlow`, and a malformed one closes the socket with 4002. |
| `named` | up | `i` a held foe of the seat's, and `rv` the revenant's name it took as it stood: `id`, `rk`, `ad` and `wq` as an ask names them, with `nm` 1 and never `wr`, `wd` or `dr`. A malformed one closes the socket with 4002 (`readGsNamed`). |
| `fcast` | up | a held foe's spell, from the page that leads it: `i` the caster, `sp` the spell's stock index, `on` the held foes its area met, each once, never `i`, at most `GS_FOE_CAST_ON_MAX`. `rf` 1 with no foes for a spell turned back off the player's Spell Reflection. `me` 1 with no foes and no `rf` for a spell the caster cast on itself. `ab` 1, never with `rf` or `me`, for one the player's Spell Absorption drank. A malformed one closes the socket with 4002 (`readGsFoeCast`). |
| `charge` | up | a rider's charge: `i` the held foe the mount ran into. A malformed one closes the socket with 4002 (`readGsCharge`). |
| `shot` | up | `n` the shot's number, 1 to `GS_SHOT_ID_MAX`; `o` the point it leaves; `d` its unit aim; `dr` the bow's draw in ms, at most `GS_SHOT_DRAW_MS_MAX`; `w` the bow as [template, material]; `s` 1 for a conjured arrow. `tc` a technique: `i` its id, and for a Volley `c` the disc's centre, `n` its shafts (at most `GS_SHOT_SHAFTS_MAX`), `r` the turn, 0 to 1, and `m` the conjured rounds, one bit a shaft. A Volley's shaft that met a held foe carries no `c` and no `r`: `v` its Volley's number, 1 to `GS_SHOT_ID_MAX`, and `k` its place, under `n`. |
| `shot` `on` | up | on a `shot` frame from a cell or a building: the held foe the page's own shaft met. The server flies nothing and rolls the blow on that foe. Never with a Volley's disc (`c`), and always with a Volley's shaft that names its place (`k`). |
| `cast` `on` | up | on a `cast` frame from a cell or a building: the held foes the release's missile or blast reached, 1 to `GS_CAST_ON_MAX`, each once. Never with `a`, `o` or `it`. The server lands the spell on each by its own roll. |
| `cast` `rz` | up | on a `cast` frame: 1 where the release is a Resurrect cast at a fallen mate's body. The count raises each dead count that fell beside the caster. Any other value makes the frame malformed. |
| `cast` | up | a player's release: `n` the cast's number, `k` the spell's place in the record's book, `h` its key (`spellKey`), `e` the eye, `d` the aim. A spell at range flies from the judged eye down `d`, on the server. `o` 1 for a touch that met a body the server does not run. `s` a stock spell's index, or `m` a made spell (`r` its range, `e` its element, `f` each real effect's numbers), for a spell past the record. An item's cast carries `it` in place of `k`, `s` and `m`: `u` the piece's id or `p` its place in the pack, and `s` its spell's index. An item's missile that reached held foes carries `it` with `on`. `a` a party mate's relay id, for a gift the client landed on that mate. |
| `gift` | up | `n` a release's cast number and `as` the relay ids of the party mates it reached, at most `GS_GIFT_MATES_MAX`, none twice. A malformed frame closes the socket (`CLOSE_BAD_FRAME`). |
| `reflect` | up | `i` the foe (`xs` 1 for a rest encounter) and `sp` the spell of its that the server reflected, once the player's chain reached the reflection. |
| `rest` | up | `rs`, a rest's ask as the act frame carries it: `t` the species, `lo` and `hi` the band, `v` the sight test, `f` the feet, `y` the yaw and `s` the spot the asker's placement found, which the server does not read. |
| `id` | up | `id`, the player's relay id, with `pass`, the relay's pass for it, when either is no longer what the seat last heard. With the relay's key, the seat takes the id only on that pass. |
| `id` | down | the answer to an `id` frame: `id` the relay id the seat answers to now, or null, and `ok` 1 when it took the one asked. |
| `harm` | down | to the struck seat alone: `i` the foe, `dmg` the damage it dealt (0 a miss), `far` 1 when the swing did not reach, `mh` each monster hit that set off its rider (at most `GS_HARM_HITS_MAX`), `pt` the poison its blade dosed, `bp` the body part it struck. `xs` 1 when the foe is a rest encounter. `k` is `arrow` for a foe's shaft, with `ra` 1 when its arrow is the seat's. A spell carries `sp`, the foe's spell's index, or `bk` and `bh`, the place and key of the player's own spell the foe reflected, and `sl`, the level it was cast at. A foe's spell carries `rf` where the server rolled the player's Spell Reflection: 1 it reflects, 0 it does not. `w` the word of the seat's count the blow changed, and `ev` the seed its door rolls on, for a seat that reports. `dw` the word the seat's Dodging earned: 1 it dodged a hit, 2 the blow only grazed (`GS_HARM_DODGING`), said on the struck page. `ar` what the seat's armour stopped for each 100 points that landed (at most `GS_HARM_ARMOUR_MAX`), none where it stopped nothing, said on the struck page at its own scale of the foe. |
| `harm` with `sv` | down | a foe's spell the server landed itself: `dmg` the health it took, and `sv`: `o` its word, bits of `GS_SPELL_WORD` (saved, resisted, absorbed, reflected, chance failed, held); `m` and `f` the magicka and fatigue it took; `fx` what lingers on the seat now, each `[code, rounds]` by `GS_LINGER`. It carries no `rf`, and `w` and `ev` when it took health. |
| `fx` | down | a round the server ran on what a foe's spell left on the seat: `l` what lingers now, as `sv.fx`; `f`, `m` and `dmg` the fatigue, magicka and health the round took, with `w` and `ev` for the health. An empty `l` ends every marker. |
| `vit` `pl` | up | on a `vit` report: the building’s services used since the last report that filled the pools at once, at most `DECLARES_PER_REPORT`: 1 a temple’s free heal, 2 a tavern’s drink, 3 a Mages Guild’s recharge. A malformed list makes the report malformed. |
| `vit` `p` | up | on a `vit` report: the recipe of each bottle the player drank since its last report, at most `DECLARES_PER_REPORT`, each a potion recipe's key and never 0. A malformed list makes the report malformed. |
| `vit` `ph` | up | on a `vit` report: the harm the page landed itself since its last report, for the balance log alone, at most `GS_PAGE_HARMS_MAX`. Each is `k` its kind (`GS_PAGE_HARM`: 0 a foe's spell, 1 its round, 2 a foe's blow, 3 a harm no foe dealt, 4 a foe's thorns, 5 a foe's bleed) and `n` the health it took, with the foe's `t` type, `l` level, `d` damage scale, `sp` spell, `el` element, and `i` and `xs` its id, where known. A harm no foe dealt has `c`, its cause's code (`HARM_CAUSES`, 1 to 255). A malformed harm is dropped, never the report. |
| `vit` | up | the player’s vitals: `n` the report’s number, `w` the last word of the count it applied, `h` and `hm` health and its maximum, `m` and `mm` magicka, `f` and `fm` fatigue, and `u` the potions drunk since the last report (`DECLARE`: 1 health, 2 magicka, 3 other), at most `DECLARES_PER_REPORT`. `it` the templates of the tonics, candle kneels and forage foods used since, as many at most. `g` the door’s claims, at most `GS_VIT_CLAIMS_MAX`, each `[w, code, n]`: the blow’s word, a registry (1 to 5) or a step of `GS_DOOR_STEP`, and the points kept, or the registry an evasion or a save names. |
| `vit` | down | the count’s word `w`, with `c` the health cut off the player, or `d` 1: the server called this player dead. Under `GS_VITALS=all`, `cm` and `cf` cut magicka and fatigue. |
| `sneak` | up | no fields: a foe the page runs, as a quest's, checked the player's Stealth this game minute. The server counts it in its own minute. |
| `deed` | up | an act the page sees the other side of (`readGsDeed`): `k` `pp` a pocket, with `q` its number and `m` the person's mark or `i` a held foe (`xs` 1 a rest encounter); `tk` a question, `m` the person, `c` the conversation, `o` the tone (0 polite, 2 blunt); `pl` a Not Guilty plea, `c` the court, `o` 0 debate or 2 lie; `dr` a front door's lock opened, `m` the door, `sn` the picks that snapped. A malformed frame closes the socket. |
| `deed` | down | the server's roll of pocket `q` (`readGsDeedAnswer`): `ok` 1 unseen, `g` the gold, 0 to 6; `no` 1 for no attempt, as a pocket tried before or a foe out of reach. |
| `calm` | down | to the seat whose language check calmed a foe: `i` the foe (`xs` 1 a rest encounter), `m` its kind and `s` the language skill. The page says it on the HUD. |
| `gain` | down | what the player's spell gave back, or the heal of a vampiric blade's blow: `h` health, `f` fatigue and `m` magicka, each at most `GS_GAIN_MAX`. `r` a path in `GS_RIDERS` whose rider lands its bundle on the player, `rn` its magnitude. |
| `claim` | up | `w`, the room word a client says to the room's host about one container (`claimWord`): `k` the container (`loot:`, `corpse:` or `enc:` and its number, up to five digits), its terms, `h` the base's signature, `q` its takes (each `{ id, p, n, tm }`, `p` a base place, or `sp` in its place for a stored piece's id), `a` its puts, and `bq` its takes of its own bonus, each `{ id, bp, n, tm, bh }` with `bp` the place and `bh` the bonus's signature. A word with no claims is an open, which asks for this seat's bonus. A claim the server refuses, for any reason in `LOOT_REFUSALS` (`placed` among them), is answered 0, and a refused open gets no bonus. A malformed frame closes the socket (`CLOSE_BAD_FRAME`). |
| `loot` | down | `l` the room's words (`roomWord`) about the containers that changed, each with its terms and its state: `x` and `c` the takes, `s` the stored pieces and `si` their ids, and `y` the verdicts on this seat's own claims. `b` this seat's own bonus lists, each `[canon, g, pieces, h]`: `pieces` at the counts left, `h` the signature it was rolled with. `u` the ids of the pieces granted this seat, each `[claim, uid]`. `s` the containers' own lists as the server rolled them, each `[canon, g, pieces, h]`, at most `GS_LOOT_BASES_A_FRAME` a frame: a container's list goes in a frame ahead of its word or in the same one. At most `GS_LOOT_WORDS_MAX` of each other part a frame; ids and bonus lists past that ride frames ahead of the words. A seat that joins is told every container. The client leaves a malformed word, list or id out and lands the rest (`readGsLoot`). |
| `rt` | up and down | a round trip's ask: `n`, 1 to 65535. The main thread sends the same frame back at once, at most `ROUND_TRIPS_HZ` a second. A welcome with `rt` 1 says the server answers it (Measuring the feel). |
| `ping` | down | a WebSocket ping, not a frame: every `LAG_PING_MS` the main thread pings each seated socket with a count, and the browser's pong carries it back. The round trip is the seat's lag (The hold). |

Each record is one the relay's `validFoeRecord` takes. Its `g` is the relay id of the seat the foe hunts, or
empty. A foe's maximum health rides `k` once, and again on each full frame. The client reads a `harm` frame with
`readGsHarm`, which holds `dmg` and each hit to `GS_HIT_DMG_MAX`, `pt` to the poisons the relay's hits carry, and
`bp` to the body's parts (`NUMBER_BODY_PARTS`). A frame with no `bp` reads as -1, no part. It holds `sp` under
`GS_SPELL_INDEX_MAX`, `bk` under `GS_BOOK_MAX`, `bh` to 32 bits and `sl` to 1 through `FOE_LEVEL_MAX`. A frame with
both a foe's spell and a reflected one is refused, and so is an `rf` that is not 0 or 1, or that comes with no `sp`.

The server reads a `cast` with `readGsCast`. It holds `n` to `GS_CAST_N_MAX`, `k` under `GS_BOOK_MAX`, `h` to 32
bits and `e` within the world's coordinates. The aim must be between half and one and a half long, and is made a
unit. `s` must be under `GS_SPELL_INDEX_MAX`, and `m` holds one to `GS_CARRIED_EFFECTS_MAX` effects of whole
numbers. A frame may carry `s` or `m`, not both, and `a` only a relay id. An item's cast carries `it` and no `k`,
`s` or `m`: `u` 16 lower-case hex digits or `p` under `GS_PACK_MAX`, never both, and `s` under
`GS_SPELL_INDEX_MAX`. A malformed cast closes the socket with 4002. A cast from a seat with no body lands nothing.
`readGsReflect` and the client's `readGsGain` read the other two the same way. A `gain` takes `r` only from
`GS_RIDERS`, and `rn` only with an `r`.

The server reads a `vit` with `readGsVit`: `n` from 1, `w` under 2^31, each amount under `GS_VIT_MOST`, magicka and
fatigue as whole pairs or not at all, `u` from the three kinds, `it` from `GS_VIT_ITEMS`, and `pl` from
`GS_VIT_PLACES`. It reads `ph` harm by harm, and leaves out a malformed one. A malformed report closes
the socket with 4002. The client reads `vit` down with `readGsVitDown`: a cut above 0, or `d` 1 with no cut.

**A frame that throws.** `seatFrame` reads each frame inside a guard. A frame whose handling throws closes its own
seat's socket with 4002, and the thread goes on for every other seat. The log says so at most once each
`THROWN_LOG_MS`, with the count since its last line.

## How the client shows it

`src/scenes/gsFoesHost.js` is wired by `src/scenes/gsShadowHost.js`, so no host grows. While the welcome says
`foes`:

- The dungeon never steps its own layout foes: `setDungeonAuthority` is held off.
- A `foes` frame from the relay is refused. The server's frame is applied through `applyDungeonFoes` with the
  owner `GS_FOE_OWNER`, inside `applyingOwnerTm`, so the puppets ease by the server's clock.
- A blow on a layout foe or a rest encounter goes to the server as a `hit`, not to the relay's host. A companion's
  blow on one goes as an `ally` frame, and a corpse spell at its body is dropped. A blow on an owned foe still goes
  to the relay. A blow the socket refuses stays in the client's blow queue (`src/net/hitPend.js`).
- A swing at a foe the server rolls rolls nothing here (`src/scenes/gsBlowHost.js` `servedSwings`, the weapon's
  `served`): no damage, no dose, no wear, and no hit or miss played. The swing is kept, and its `hit` goes up with
  its number. The `blow` frame plays it (`landServedBlow`): a blow that took health as the hit's sound, the blood,
  the foe's cry, its thorns and a concealed foe's flash; any other as the miss's sound. The HUD's hit number is the
  server's too (`reportServedBlow`, `reportPlayerAttack`): gold for the verdict's `cr`, gold and tagged for its
  `bs`, and each strike spell's number in its `ss` first. A backstab also puts "Successful backstab!" on the HUD
  line, as the page's own roll does. A swing unanswered for `SERVED_SWING_KEPT_MS` is forgotten. The dungeon host
  gains no statement for it: its swing loop reads the served swings' door in place of the weapon's.
- This player's own shaft lands nothing on such a foe (`servedShaftHit`, called in the arrow law's place): no roll,
  no dose, no arrow left in the body. The foe is told it was struck at, and the shaft is spent. The server's shaft
  says what it did, and the hit plays on the foe the verdict names, with the bow the shot left (`sendServedShot`,
  `landServedShot`).
- A blow or a shaft that took health gives this player what its powers give for a landed blow, at the verdict
  (`src/systems/servedStrikeGifts.js` `giveServedStrikeGifts`). These are a leech line's health, the Arcane
  Conduit's magicka, the Realm Defender's magicka and health, and the Discipline's return. A path adds Savage
  Whirl's leech and the rider of Judgement or Windstrike. The page's own blow calls the same gift functions
  (`lootStrikeGifts`, `setStrikeGifts`, `martialStrike` and `martialLanded` with `giftsOnly`). The swing keeps
  what they read: its wraps, its off hand, its technique and the foe's health. An off-hand blow charges a per-blow
  gift only when it counts whole. A path's gift keeps no memory.
- From the same verdict the page keeps the stacks and counts of the items and the sets, as the seat's own on the
  server (`lootStrikeKept`, `setStrikeKept`). It gives and shows by them: the Hourlock's shot back, the Undertow's
  heal, a stack's chip. A one-blow bonus the server's roll took is spent here too (`setBlowSpent`).
- A layout foe the server's stream names wears no Unquiet mark of this page's own draw, and is in no revenant fate
  this page gave it while the page ran it (`serverOwnsFoe`). So a foe the server runs makes no revenant here, and a
  fate left over from an outage does not swallow this player's blows.
- The page checks its game files against the server's (`src/scenes/gsFileCheck.js`). It marks its own copy of each
  file the `files` frame marks, once a session, logs the ones that differ and tells the server in a `gfx` frame.
  A page reads its player's stored copy of the game's files before the site's, so the copies can differ, and then
  what the page shows is not what the server judges. The check finds this and decides nothing.
- A rest's ask goes to the server as a `rest` frame, not to the relay's host.
- A spell's release goes to the server as a `cast` frame, and the spell lands on no layout foe here (Spells, above).
- A puppet's blow at this player rolls nothing on this client. The server's `harm` frame lands through the
  dungeon's `servedFoeBlow` instead, on a layout foe, a surplus puppet or a rest encounter the server streams.
- A shot this player looses goes up as a `shot` frame, and the blow its own shaft lands is dropped. A puppet's
  shaft is only drawn (Shots).
- This player's health goes up in `vit` reports, and a cut or a death the server sends lands here (A seat's vitals).

The puppets are the room host's puppets (`Multiplayer.md`). A foe whose `g` is this player's relay id swings at
this player. When the server's `harm` frame comes, the dungeon runs it through `resolveFoeMelee`, the arm a local
blow takes: the miss or hit sound, the Dodging tally, the damage, the landing effect, the flash and the cries,
each once. A frame for a foe the dungeon does not hold, or holds dead, is dropped. So is a frame that comes while
this player is dead. When the socket closes or the room changes, the dungeon takes its foes back where they stand,
and rolls their blows itself again.

`servedRoll` stands in for the formula. It rolls nothing and does not weigh the server's number again. It puts the
client copy's own scale on it once, as the formula does (`foeDamageScaled`): an elite's, a champion's, a place's
or a hero's. The server held its own foe's scale out of that number, so the scale is put on once. The frame's `mh`
and `pt` set off the disease, paralysis and poison riders here. Then `tellPlayerStruck`, the formula's own last
step, tells what listens for a foe's blow: the full-health guard, the set powers, the champions, the revenants,
the Ring of Namira, and the Shield Widget with the part `bp` names.

## The relay in a server dungeon

`GAME_SERVER_FOES` in the relay's `[vars]` is the server's public address. With it, the relay leaves a dungeon's
layout foes to the server (`server/src/gsDungeons.js` `gsRunsLayout`), but only in a room the server builds. That
is a room keyed `dungeon:m<id>` whose tag names the size the online world draws for the id: no tag for the whole
dungeon, `.m` for medium, `.s` for small. The draw is the client's own (`src/world/dungeonSizeDraw.js`
`onlineSizeOfId`). The id's low 20 bits are under 500,000, and its lane is at most `MAPS_LANE_MAX`.

An instance of such a room, `<room>.i<owner>.<epoch>`, is the server's at the same reach (`gsDrawnInstanceRoom`).
Online every dungeon but the shared castles and the undercroft is one (`bible/11-Multiplayer/Instances.md`). The
server builds it as it builds the public room, under the instance's key (`levels.js` `dungeonLevel`). A whole instance
of a dungeon drawn smaller is the server's only where `GS_REACH` holds `dungeons`.

Seven kinds of dungeon the port makes are the server's too (`src/net/madeDungeonIds.js`). A Bay spawn's id is the
spawns' lane over a Bay pixel's id. A spawn past the Bay's is in the world's spawn lane, with the bit no Bay pixel's
id carries (`isSpawnWorldId`). A lair's is the lairs' lane, that bit and its cell (`lairCellOfId`). A spawn's or a lair's room with a curated block's tag (`.c<n>`) is its drawn build, the server's
at any size tag. Its room without that tag is its whole build, which the server builds at the same size
(`levels.js` `dungeonLevel`). A capital's castle is its centre's id, the capitals' lane, 0x80000 and the capital's
ordinal. A castle is laid whole, so its one room has no tag, and a guild's instance of it is its whole room too.
The arena's undercroft is `UNDERCROFT_ID`, also laid whole.

An Ocean Hole's abyss is the mod's own lane over its
pit's Bay pixel id, or the world's abyss lane with the bit no Bay pixel's id carries (`isAbyssId`). It takes its
template's size, which the relay cannot read, so its room at any size tag is the server's, but never with a block's
tag. The server builds the one size the template draws.

A Cyrodiil hall's id is the halls' lane over its world map pixel's key (`src/net/wire.js` `isHallMapId`). Its rooms
are the server's as a spawn's are (`03-World/Cyrodiil-Tiers.md`).

A lair's or a spawn's room past the Bay with a day's tag, `.d<day>` after its other tags, is the day's layout
(`03-World/Dungeon-Day-Rolls.md`). Its size is the day's roll's, so the room is the server's at any size tag. A Bay
dungeon's room with a day's tag is never the server's. The server reads the day's roll from the account service
before it builds the room (`game-server/src/dayRollReads.js`).

Every other room keeps its seat as before. That includes a building, a sea vault and a place past the
Bay that is no spawn, lair or hall. It also includes the whole room of a dungeon drawn smaller, where a lapsed
instance or a guest's quest place stands, as the server never builds it. A dungeon too small to shrink, or kept
whole by a guard, is built whole under a smaller draw, and the relay cannot tell it from those. Of MAPS.BSA's
4,232 dungeons, 3,095 are the server's. The other 1,137, built whole under a smaller draw, keep their seat. In a server dungeon:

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
  server on the first welcome that names one. A `?gs=` on the page wins when it names a realm's own game server or
  one on this machine (`src/net/realmHosts.js` `isRealmServer`). The host hands that server the player's sign-in, so
  a `?gs=` that names any other is read as none. The page keeps its first address, so a changed one takes a reload.
- Both addresses go through `gsAddressOf`: a `ws:` or `wss:` host with no credentials, path, query or hash. An
  address it refuses starts nothing, and the page logs it once.

So a client that leaves the server out gains nothing through the relay. Its own copy of the layout, and the kills
on it, stay on its own screen. A relay with no `GAME_SERVER_FOES`, as on live, does as `Multiplayer.md` says.

## A big boss's blows

The relay holds a big boss's fight: his body, his health, his telegraphs and the referee of reach and pace. It holds
no character's sheet, so it cannot roll a blow. The relay setting `BOSS_BLOWS` (`src/net/relayCfg.js`) says who
does. `page`, the default, lands the page's number as before. `log` lands the page's number and asks the game server
for its own roll beside it, and the room logs both sums for each character every 25 blows. `server` lands the game
server's roll alone. Dagon's Breach is the first fight on it: the Warden, his crystals and his host
(`server/src/gateBlows.js`).

The bridge is the judge's own door on 127.0.0.1, `/v1/boss`, behind `GS_JUDGE_KEY` (`game-server/src/actJudge.js`).
The room reaches it as a home reaches the judge: the `JUDGE` binding, or `GS_JUDGE_URL`. The ask and the answer are
read by one pure module, `src/net/bossBlowLaw.js`. The room's door (`server/src/bossDoor.js`) keeps one ask in
flight. Blows and counts that come meanwhile go in the next ask, so a full court asks no more often than the server
answers.

The game server rolls on the character's own record (`game-server/src/bossBlows.js`). The room asks the character's
home for the record (`rec`, no seat named) and hands its save with the character's first blow. The game server folds
it as it folds a seat's sheet, under the character's sky, and keeps the fold by its revision. A fold the server let go
is answered `need`, and the room hands the record with the next blow.

**The home tells the court its revision.** A room's read names the room and layer where the character's socket plays
(`rm`). The home keeps the newest `BOSS_ROOMS_MOST` such rooms. Each time the record the game server reads moves (a
page's save, a fold, a gain), the home tells each kept room the new revision, unawaited (`server/src/bossRev.js`,
`BOSS_REV_PATH`). The room keeps the newest revision told per character, and its door reads the record again before
its next ask only when that revision is not the one it last read against. So a piece sold stops landing with the next
blow, and a save that moved nothing tells nothing. A tell that was lost is caught by a safety net: a record read
more than `BOSS_REC_FRESH_MS` (30 seconds) ago is read again by its revision.

**A star inside the fight.** No save carries the sky, so the revision a boss's room keeps covers both, the save's own
and the tree (`bossRevOf`). A star taken or given back is then a new revision under the same save, told and read as any
other. The game server runs no room there whose events would have the home read the sky again, so a boss's room's read
does (`characterHome.js` `_bossRecord`), at most once a minute. So a star counts within about a minute and a half, and
a respec with the next blow after its act comes back. The caster's magicka follows (`bossBlows.js` `poolRecordMoved`):
its maximum moves by what the stars changed, at the pool's fraction, and the regeneration is read again. The count of
health is told in shares of the whole, so it needs no move. The next room lays the new layer on it.

A swing is rolled with the record's right-hand weapon against the body's stand-in, the one the page rolls on
(`src/world/gate/gateBoss.js`), with the Warden's traits. A blow on his back is a backstab, as the relay's
referee judges the back. A shaft is rolled with the bow in the record's hands, else the best bow its pack holds, its
draw the time since its last shaft. A spell is the one the frame names, its place and key in the record's book
(`sp`), counted on the stand-in as the page counts it. Each kind keeps the record's own pace: two swings banked
against the weapon's floor on each body, the shot bank, the cast bank. A blow past it rolls nothing.

A swing names its way (`sw`), the off hand of a pair (`oh`) and a technique with its press (`tc`, `tu`), as a swing
at a held foe does (`src/net/bossBlowLaw.js` readBossTerms). Each is held to the record as a seat's is
(`game-server/src/seatSwing.js`): an off hand the record does not hold, or a technique its weapon and its path do not
carry, rolls as a plain swing. A technique keeps its cooldown on the character's own clock. A weapon's or a bow's Cast
When Strikes spell rides its blow, counted on the stand-in and added to the blow's number.

A swing also names the piece it struck with (`hw` its template and material, `hu` its id, or `hb` the bare hand), as
a hit on a held foe does (`game-server/src/seatHand.js` handWeapon). The server rolls the named piece where the
record's pack holds it. A piece the pack does not hold rolls nothing and is marked for asking again (below).

A blow the fold may be too old for is answered as nothing and named in the answer's `st`: a piece the pack does not
hold, a spell the book does not hold, an item's cast from a piece it lacks, a shaft with no bow or past its rounds, a
cast the pool cannot pay. Nothing is spent for it: no bank, round, wear or magicka. Where the home told a revision
since the door's last read, or the safety net's time passed, the door asks the home once more by its revision
(`bossDoor.js`). On a newer save it asks the blow once more, with that save, so a piece drawn or a spell learnt since
the save lands as itself. Otherwise the blow lands nothing and reads nothing. One read a character is in flight at a
time.

A shaft names the technique its bow loosed it by and its press (`tc`, `tu`), as the shaft that met the body carries
them (`src/combat/arrowFlight.js` struckShaft). Only a Volley or a Piercing Shot looses shafts, and the server reads
the technique from the record's bow as a seat's is read (`game-server/src/shots.js` shotTechnique). The first shaft
of a press opens it after its cooldown. A Volley's later shafts fly with it up to its shaft count and spend no
round. A Piercing Shot's meet each body once. Such a shaft is weighed by its technique and is not stamped with the
bow's draw, as the page looses it. It leaves the bow's BOW-FAST stacks alone, and a plain shaft counts them as a
seat's shot does. A technique the bow does not carry, one before its cooldown, or a shaft past its press rolls as a
plain shaft.

Each fight's room tells the body's share of its health with each blow (`hs`, bossBlowLaw.js bodyShareOf) while the
body is hurt. The stand-in wears that share for that roll alone, so a power that reads a wound, such as Headsman's
Chop, sees it as the page's stand-in sees the room's. A blow that lands also carries the loot's follow-ups the record
wears, such as Open Hand's second blow on a fist (`game-server/src/seatPowers.js` bodyFollowUps). A follow-up that
needs a foe record, such as an arc or a quake, lands nothing on a relay's body, on the page as well.

The room also names the striker's Renown with each blow (`lv`, bossBlowLaw.js strikerRenown), as its token signed it,
and the record's sigils and sets wake at it. A body's stand-in is kept from one fight to the next, so First Blood
counts a body the character left `BODY_FORGOT_MS` ago as one it has struck no blow yet.

An item's cast names its piece (`it`: its id or its place, and the spell's index), and the game server casts the
spell only when the record's piece casts it when used. A spell's lasting harm is kept on the game server for each
character and body. The page tells each of its rounds as `rd`, ticked on its own clock's minutes, one game minute
of the shared world. The server counts the rounds owed from the cast on its own clock alone (`roundOn`): one at once,
then one a round, with half a round's give for the wire. It ticks every round owed and not yet ticked, so a page
clock that runs off the server's loses none. A recast keeps the count. A round asked early, or on a body the
character laid nothing on, rolls nothing.

The answer's number then goes through the brain's referee as the page's number went: the fight, the ward, the blow
rate, the pose the striker stood at when the blow came, the reach, the cap and the bucket. A blow with no answer
lands nothing and is not asked again: the next blow is asked. A blow from a guest, a blow on a body no longer
standing, and a spell the frame does not name land nothing under `server`.

Under `server` the court's welcome says `bb`. The page then sends every blow that reached a body, a miss as `d` 0,
since the game server rolls the to-hit too (`src/scenes/gate/bossBlowTerms.js`). This holds for the Warden, a crystal
and one of his host, swing and shaft alike. A spell goes out named, an item's by its piece, a round as a round. A
weapon's Cast When Strikes spell goes out with its blow, never on its own; the page keeps only its rounds.

The boss's blows go the other way. The room's body count (`src/net/bossBody.js`) still judges his blows, the
fighters' mends and their new lives. Each beat, under `server`, each change it made to a fighter since the last beat
goes to the game server: a fall of the count a share off, a mend a share back, a new life whole. The game server's
count of the character takes them (`counts` in `bossBlows.js`). It starts from the count the character's carries hold
for its next room (`game-server/src/bossCarry.js`, `vitalsCarry.js`), or whole on its record when they hold none,
and it is written back to them. A character that came in hurt therefore falls sooner than the room's count alone
would have it.

When the game server's count reaches nothing, the character is dead there once, and the room falls
the fighter by it and tells its game (`bd`), whether or not its page ever said its body. The dead strike nothing by
the game server's count. A change with no answer goes with the next beat's.

### The Shattered Hour

The Abyss Dungeon's last fight is the second on the setting (`server/src/sdBlows.js`). A blow on the Brass Remnant
(`r`), an Echo of the Dragon Break (`e`, by its number) or a Heart of the Reset (`h`, by its number) is asked as a
blow on the Warden is. The game server rolls it on the stand-in the page makes (`SD_STAND_INS` in `bossBlows.js`,
pinned to `src/scenes/superDungeon/sdRemnant.js`): an Iron Atronach's look, the Remnant with the two traits its page
gives it. The Remnant's own law then judges the number (`src/net/superDungeon/sdRemnant.js`): the fight, the hand,
the purse, the pose, the reach and the stun's weight. A body not standing, or a striker with no fresh pose, is never
asked. Each fight the realm numbers has its own door (`sd:<slot>.<fight>`).

The realm's welcome says `bb` as the court's does, and the page sends a miss, the terms and a named spell the same
way. Each fight registers its own word of who rolls (`setBossServed` with its key), so the court's word and the
Hour's never mix. The body count goes to the game server's after each beat (`server/src/bossFights.js`
bossCountsTold), and a death there is the Hour's one life: the realm marks the fighter fallen as its own count's
fall does.

### The Dwarven Dragon

The dragon is the third fight on the setting (`server/src/dragonBlows.js`). A blow on it is asked as body `d`, one
door a fight in the cell (`dragon:<fight>`). The game server rolls it on the dragon's own stand-in: its mobile,
its row as every page installs it, and no traits (`DRAGON_STAND_IN_NAME` in `bossBlows.js`). The dragon's law then
judges the number as it judged the page's (`DRAGON_SEAM.hit`): its ward, the pace, the pose, its mode, its reach,
the cap and the purse. A landed blow earns its use as before. The answer to a fighter's `in` says `bb`; the page's
link keeps it for that watch, and the page sends a miss, a swing's terms and a named spell or round. The body
count goes to the game server's after each beat, and a death there is the fighter's.

### The Sky Ketch

The Ketch is the fourth fight on the setting (`server/src/ketchBlows.js`), one door a voyage (`kt:<room>`). A blow on
the Tonal Warden (`w`), one of her forks (`f`, by its number) or a construct (`k`, by its kind) is asked before the
voyage's law hears it, a construct by its own number too. Only a crewmate of the voyage is asked, and a blow on the
Warden or a fork only from one in her fight. The game server rolls it on the stand-in the page makes (`KT_STAND_INS` in `bossBlows.js`,
pinned to `src/scenes/ketch/ketchFight.js`): the Warden with the traits her page gives her, an unarmoured fork, each
construct's look. Each construct has its own stand-in, by its own number. The Warden's traits are rolled on her key
(`KW_TRAITS_KEY` in `src/net/ketch/ketchWarden.js`), on the page and the server alike, never on her name in the
player's language.

The answer then goes through the voyage's own law as the page's number did: the pace, the purse,
the ward, the reach and the bridge. The ship's welcome says `bb`, and the page sends a miss, a swing's terms and a
named spell or round to all three. The crew's body counts go to the game server's after each beat.

### A Delve's pieces

A blow on a Delve's Wellsprings source or seal is the fifth on the setting (`server/src/delveBlows.js`), one door a
dungeon room (`dv:<room>`). It is asked as body `p`, by its kind and its own number, and rolled on the crystal
stand-in the page makes (`DELVE_STAND_IN` in `bossBlows.js`). The site's law (`delvePieceReaches`, `foldDelveHit`)
judges it before the ask and folds the answer: the party, the ward, the reach, the hand and the purse. A swing or a
shaft that reached a piece goes out even when it missed on the page, as nothing, so the game server rolls the
to-hit once (`src/scenes/delve/delveHost.js` sets the word; the dungeon's crystal seam sends the miss). A swing
names its way, its technique and its hand as a swing on the Warden does.

### A siege's own fighters

A blow on a siege's town guard, rebel or Rebel Captain is the sixth on the setting (`server/src/siegeBlows.js`), one
door a siege room (`sg:<room>`). It is asked as body `n`, by its kind's code and its own number. The game server rolls
it as the page does, as a blow between players on the neutral stand-in (`game-server/src/siegeBlows.js`,
`src/combat/duelCombat.js`), with the record's lead weapon or bow. The referee judges where it came from before the
ask (`siegeBlowReaches`) and clips the answer as it clipped the page's number.

A swing names its way (`sw`) and the
off hand of a pair (`oh`), and the relay names its piece from the frame's template and material, so the server rolls
it as the page's own blow between players. A cast on one names its spell's place and key in the book (`sp`), and only
such a cast is asked. The relay judges its reach first (`siegeCastReaches`). The server pays its cost from the
character's magicka, counts its harm on the neutral stand-in as the page does (`siegeCast`), and the referee judges
the answer as a cast.

### The sea serpent

A hand's own shaft or spell on the sea serpent is the seventh on the setting (`server/src/serpentBlows.js`), one door
a fight in the cell (`serpent:<fight>`). It is asked as body `s` and rolled on the stand-in the page makes
(`SERPENT_STAND_IN` in `bossBlows.js`): the Dreugh's look, a hide no armour turns, nothing dodging. The answer to a
fighter's `in` says `bb`. The page then sends each blow alone, at once, with its kind (`h`), a shaft's miss too and a
spell named, in place of its gathered word. The serpent's law (`serpentHandReaches`, `applySerpentHit`) judges the
pose before the ask and lands the answer on the hand's purse.

A ship's balls go the same way under `server`, as kind `Gun` (`game-server/src/bossGuns.js`). The page names each
ball as the sea's law names a volley (`src/scenes/naval/seaFightHeld.js` named): the record's ship, her side, the
load, the volley and the captain's stars. It sends them one word a zone, each word up to eight volleys (`gn`, `gp`).
The game server rolls each ball by the sea fight's law (`seaShot` in `src/systems/naval/seaFight.js`): a ship the
record holds, no more balls a volley than her guns there, a new volley no sooner than her reload at the men aboard,
the harm her bore's on a hull, weighed by her refit and the stars held to their bounds. The ship's purse then clips
it. A gathered sum with no volley named lands nothing, and a ship the record lacks makes the room ask the home again.

### An Elite Breach's bodies

A blow on a Spire lord, an add of the legion or a struck object is the eighth on the setting (`server/src/egBlows.js`),
one door a breach (`eg:<breach>`). A lord is body `l`, by its number and its twin's part, rolled on its page's
stand-in with the two traits its page gives it. An add is body `g`, by the mobile its kind wears in the hall's band.
An object is body `o`, an unarmoured crystal. The breach's law judges the pose before the ask (`egBlowReaches`,
`egBodyReaches`) and lands the answer through `egBlow`: the hand, the purse, the lord's weight and the relay's
Vestiges. The welcome says `bb`, and the page sends a miss, a swing's terms and a named spell.

The relay lays the
holder's own Vestiges on the roll as the page lays them on its number (`egHeldOn`, `egVestige.js` egHolderBlow):
Searing Edge's fire on a swing, Momentum's stacks on one body, Bloodied Fury while the room's count of the member is
under half, Overcharge on a spell. Only a blow the server landed builds a stack, and a miss stays nothing. A round of
a lasting harm takes and builds none. An Arcane Echo is never asked. It lands its share of a damage spell's roll
that the cast named, once a cast on each body the cast met, and only for a member who holds it. The relay's own die
says whether the cast echoes, at the Vestige's chance, once for the whole cast (`egEchoed`). The page offers each
cast's Echo and its own roll says nothing.

### What a boss's blow spends

The game server spends what the record would spend for the blow. A cast is paid from the count's magicka, by the
seat's cost (`calculateCastCost`) and the seat's pool law (`seatVitals.js` poolAccrued, poolTaken): its regen, its
bank and its round gifts. The pool starts from the carries' magicka when a count heard it, else from the record's
saved magicka, and is written back to the carries, so the next room goes on from it. A cast the pool cannot pay rolls
nothing.

A cast from a piece spends its wear: the record's condition, less 10 a use, as a seat's `_use` counts it. A
shaft spends one of the rounds the record holds for its bow, real or conjured. A new record folded starts both counts
again from what it holds. Each fall of a piece's wear goes to the character's home as it is spent, through the home
feed (`spent`: the piece's id, the record's wear and the wear left), and the home holds the page's next save to it
(Server-Character.md, Wear a big boss spent). A piece with no id tells nothing. A round spent is not told: it reaches
the home through the page's save and the shaft the page tells as loosed.

A magicka potion drunk where the game server rolls the blows asks the page's save soon
(`src/scenes/gate/bossBlowTerms.js` bossSaves). A newer record that holds fewer magicka bottles than the last fold
credits the pool a seat's declared potion for each (`PVP_VITALS.mpPotion`), up to its most (`bottlesMoved`). A
record that holds more bottles than the last fold takes one credited bottle's magicka back for each, from the pool
and then as a debt the next bottle gone pays first. So a bottle sold and bought back is credited once. A cast the
pool cannot pay asks the home again, as above, and is cast when a newer save's bottles pay it. A cast that comes
before the save reaches the home lands nothing.

### Judged first, and one body of several

Before the game server is asked, each fight's own law judges where the striker stood (`gateReaches`, `sdReaches`,
`dragonReaches`, `ktReaches`): on the floor or the deck, in the court that body stands in, and a swing within reach
of it. A blow the law refuses is never rolled, so a refused cast spends nothing and lays no lasting harm. A round is
still asked: its clock runs on the game server. A body one of several shares a stand-in with carries its own number
(`i`): a host's, a construct's, the Reckoning or song a crystal, Heart or fork belongs to. A lasting harm is kept on
that body alone.

### A new life

A death on the game server's count is a new life there only for a cause the fight's law knows. In the court and at
the dragon, it is the fighter back in on a socket that joined since the death. On the Ketch, it is a Resurrect the
voyage heard since. In the Hour, it is the realm letting the fighter back in. A living pose alone is none: the count's
death stands, and the room's count falls by it (`bodiesTold` in `gateBlows.js`).

## Measuring the feel

`?perf=combat` measures what this player feels of a fight and shows it in a small panel at the top left. Reading
`window.__DF_COMBAT_FEEL` in the console turns on the same measures with no panel, and answers them as one object.
Without either, nothing runs. `src/net/combatFeel.js` keeps each measure over the last 60 s, at most 2,048 samples,
and gives its p50, p95 and p99. `src/scenes/combatFeelHost.js` feeds it and `src/ui/combatFeelReadout.js` draws it.
The load harness's bots feed the same module, so a bot and a page measure one way.

The panel's first line says whether the game server runs the foes (`server`) or a room host does
(`room host`). It adds `fighting` after a blow, a harm or a foe hunting this player in the last 5 s. Each other
line is p50/p95/p99:

- `round trip`: an `rt` frame to the game server and back, once a second. A room host's page has none.
- `blow`: a melee `hit` sent, until a `foes` frame shows that foe's health lower. A drop answers the newest
  blow on that foe sent most of a round trip before. A miss lowers nothing: it counts as unanswered after 1.5 s, or
  once a later blow on that foe shows. With a room host, the blow starts where the page tells the relay.
- `shot` and `cast`: the loose or the release, until the foe it struck shows lower health.
- `take`: a claim sent, until the `loot` frame with its verdict. A refused take is counted apart.
- `foe blow`: from where a foe's wind-up at this player lands on this page's clock, until its `harm`. It is the
  hold plus the trip down.
- `foes every`: the gap between two `foes` frames. The server sends one on every other tick (`GS_FOES_MS`) while
  a foe changes. A tick that the clock stamps a hair early still sends (`FOES_DUE_MS`).
- `snap`: how far each record moves a puppet from where the page led it. Past 3 m the puppet jumps (`far`).
- `fixes` and `cuts`: the `fix` frames, with how far each moved the body, and the health the server cut. In
  measure mode the cuts stay 0.
- `frame`: the frame time while fighting, at p50 and the 1% slowest.

The server's side of the same fight is each worker's feel line (`Hosting.md`, The game server).

## Rules

| Rule | DFU | Here |
|---|---|---|
| The roster | `RDBLayout.cs` `AddFixedEnemies` and `AddRandomEnemies` (:352) | Kept, through `collectDungeonEnemies`, on the tables the online client's mods pick. The room's roster is drawn at the first seat's level. A client at another level rebuilds a foe whose species differs (`t`). |
| The mods | A mod loads where the player enabled it | Kept as online has it: the server installs Daggerfall Enemy Expansion and MUDEX at the switches the online lane forces (`installRoomMods`). Foraging and the Items mod are installed at import, before any room (`lootRolls.js`), as the page installs them before the enemy mods. They change a foe's kit, so the server's kit is the page's. |
| A foe's marks | None: our own champions and elites | **Departure.** The server picks the room's once (`mark`) and streams them. Its own foe wears them by the client's rule (`wearDungeonMarks`). A client built at another level takes them over its own picks. |
| A boss trait | None: our own elites' traits | Kept from the client's two doors, on the server's foe (`bossStrikeAt`, `bossTakeAt`). **Departure.** A blow's thorns are its striker's client's. |
| A room left empty | None: a level unloads with its player | **Departure.** A dropped dungeon room keeps its dead and its loot for the respawn time (`roomKeep.js`), and its next build takes them back. |
| The foe's motor and swing | `EnemyMotor.cs`, `EnemyAttack.cs` `FixedUpdate`, `MeleeAnimation`, `ResetMeleeTimer` | Kept: the same modules, stepped at the server's 20 Hz, each step clamped by `foeFrameDt`. Its sight aims at the hunted seat's replayed height. Detection is the page's, with the seat's senses (`senseBag`). **Departure:** a seat on the stock sheet is found within 25 m, through walls. |
| Whom a foe hunts | One player | **Departure.** Several seats: the last to strike it within `STRUCK_BY_MS`, else the nearest, held unless another is `TARGET_SWITCH_M` nearer. |
| Melee reach | `WeaponManager.cs` reach 2.25 (:35) and sphere cast 0.25 (:51) | **Departure.** `WEAPON_REACH` plus `MELEE_SLACK_M` across the ground from the believed body, along the foe's trail, with a clear line. The slack and the trail pay for the time between the client's swing and the server's judgement. |
| Swing rate | The weapon animation's frames | **Departure.** A bank of `SWING_BANK` swings a foe, refilled every `SWING_FLOOR_S`, or `SWING_PAIR_FLOOR_S` for a pair. The character's own swing time is only watched (The swing watch). |
| Damage | `FormulaHelper.CalculateAttackDamage` | Kept, rolled on the server from the seat's sheet: the record's, or the raised or the stock sheet (The seat's sheet). |
| A sheet with no record | None: every DFU player has its own entity | **Departure.** A fresh character at the level the judge trusts, every skill at the rule `EnemyEntity.cs` `SetEnemyCareer` gives a class foe of that level, with Strength, Agility and Luck of 50, the other attributes 0 and no armour. The hello's claim may lower it, and its weapon stands at Iron within the signed arms. A judged character whose read is refused stands on the stock sheet at level 1. |
| Waking | `EnemyMotor.MakeEnemyHostileToAttacker` (:186-214), `GameManager.MakeEnemiesHostile` | Kept. |
| A companion's damage | `EnemyAttack.cs` `ApplyDamageToNonPlayer`: `FormulaHelper.CalculateAttackDamage` from the companion's own entity | **Departure.** Rolled on the server from a stand-in: the species at the record's level, with the server's own kit roll. A sworn revenant's rank, stars, devotion and kit are laid on it from the save. It has no place's scale and no mentor's level. A client host lands its client's number, held only under `HIT_DMG_MAX`. |
| Whom a companion's foe turns on | `ApplyDamageToNonPlayer` turns the foe on the companion | **Departure.** The blow lands as the seat's own: the foe turns on the seat, and the kill, the fighters, the wrath's clock and the loot's killer are the seat's. A client host turns the foe on the companion, and credits the kill to its player. The striker's half of a boss trait resists the blow, where a client host's applies none. |
| A companion's reach and pace | The companion's own motor and attack frames | **Departure.** The feet are the client's word, held to the leash round the believed body. The reach, the clear line and a swing bank at the species' quickest attack are the server's, inside the seat's `HIT_HZ_MAX`. A client host holds only the relay's rate. |
| Which companions | The companion's own entity | **Departure.** Only a species the record holds as a companion, at most `COMPANION_SLOTS` at once. A seat with no record lands none. |
| A corpse spell | None in DFU: our Enemy Expansion bodies rise or burn by their prefab | **Departure.** Dropped: the server runs no corpse prefab, so a body of its foes never rises. |
| A quest's foes | `Questing/Actions/CreateFoe.cs` and `PlaceFoe.cs`: the player's own game spawns them | The quest's owner spawns and steps them on its own lane, beside the server's foes. **Departure.** The server runs no brain of theirs, and holds their health, their blows and their bodies (Held foes). |
| A respawn | None. A dead foe stays dead while its level stands, and a save keeps it dead. | **Departure**, the one a client host makes online: a dead layout foe stands again after the dungeon's respawn time, through `sweepRespawns`. The server rebuilds it at the room's level, where a client host rebuilds it at its own. |
| When a foe's blow lands | `EnemyAttack.cs` `MeleeDamage`, at the sprite's damage frame | Kept on the server's own `MobileUnit`. **Departure.** The server's sprite rolls its own attack frames, and the client lands the blow when the `harm` frame comes, not at its puppet's damage frame. |
| A foe's reach | `EnemyAttack.MeleeDamage`: in sight, within 0.25, or within `MeleeDistance` and the hit yaw | Kept, through `foeMeleeReaches`. **Departure.** It is measured to the body the server believes, not to the client's own. |
| A foe's damage | `FormulaHelper.CalculateAttackDamage` on the player's entity | **Departure.** Rolled on the server on the seat's sheet, the record's or the raised or the stock sheet: what changed since the last save, and mentor mode, are not in it. The armour that wears is the server's copy. |
| A foe's weight | One player | **Departure.** `partyFoeHits` by the seats that landed a blow on the foe on the server, and no fewer than the group its room stands for. A landed wind-up's shape weighs it once (`blowScaled`). |
| A telegraphed blow | None in DFU: our brain winds up at the player its host notes (`Tactics-Arc.md`) | Kept for each seat: the server notes the seat a foe hunts, at its believed body and its view's yaw (`noteSeat`). The shapes, the timing and the record's fields are the client's. |
| A wind-up's landing | None in DFU: our brain judges where its target's feet stand at the landing, and online each client judges its own | **Departure.** The server judges the seat's body where it stood when its own screen showed the landing: it holds the verdict for the seat's round trip and `HOLD_MARGIN_MS`, at most `HOLD_MAX_MS` (The hold). A round trip past 175 ms is held no longer, so that seat must leave the mark sooner by the rest (Open). |
| A seat's lag | None in DFU: one player, no server | **Departure.** The median of a seat's last round trips to a socket ping, which the browser answers by itself. A seat with none measured is not held. A lag is no time unless it is a finite count of ms, 0 or more. |
| A seat's back | None in DFU: our ring lets a waiting foe in when its target turns its back | Kept, from the yaw of the seat's last batch. |
| A blow on a wind-up | None in DFU: our poise breaks a wind-up, and the first blow on an overreached foe staggers it | **Departure.** A seat's blow on the server's foe fills no poise and staggers nothing (Open). |
| A foe's empty fatigue | `DaggerfallEntity.SetFatigue` raises `OnExhausted`, which only `PlayerEntity` answers | **Departure.** Kept: a seat's fatigue spell that leaves the server's foe with none staggers it (`src/characters/enemy/foeFatigue.js`), with the client's guards and second wind. A held foe is staggered on its page (Held foes). |
| A foe's scale | None: our elite, champion, place and hero scales set a foe's `damageScale` | **Departure.** The server's foe wears its marks' scale, and its roll at a seat holds it out (`rollAtSeat`). The client puts its own copy's `damageScale` on the served number once, so the scaling is the client copy's. A foe's spell on another foe takes the server's scale. |
| A foe's accuracy | None: our hero's accuracy cuts a foe's chance to miss a high-level player | **Departure.** The server rolls the blow at the struck seat's own cut (`rollAtSeat`, `answersSeatHero`). |
| A foe's riders | `EnemyAttack.cs` `OnMonsterHit` per hit, `FormulaHelper.InflictPoison` | **Departure.** The server says which hits set off a rider and which poison its blade dosed. The client rolls each rider's own chances. |
| A blow under a window | `GameManager.PauseGame`: an open window stops the world | **Departure.** The server's world does not pause, so a foe's blow lands while this player has a window open. |
| Melee tokens | None in DFU: our brain keeps `TACT.MELEE_TOKENS` on a board for each player a host's foes hunt | Kept for each seat: a foe takes its token on the board of the seat it hunts (`withTacticsScope`). |
| A rest's encounter | `PlayerEntity.cs` `IntermittentEnemySpawn` (:610): the resting player's own spawner stands the foe | **Departure.** The asker's client rolls it, and the server stands it by the asker's feet, where every seat fights it. |
| The encounter's species | `RandomEncounters.cs` `ChooseRandomEnemy` (:1334) at the player's level | Kept, rolled on the server on the dungeon's own table. **Departure.** The client's species is only checked against that table. **Departure.** The server rolls at the record's level. A client's own rest rolls at its effective level: a mentor's group level (`effectiveLevel`), and a Super dungeon's top band. |
| The encounter's spot | `FoeSpawner.cs` `PlaceFoeFreely`, tried again each frame until it finds one | **Departure.** The server's own search round the believed body, up to `REST_SEARCH_TRIES` tries. It reads no client's spot. None inside a fire's ward, our own rule online. |
| The encounter's level | The player's level | **Departure**, the room host's rule: the room's level, as a host builds an asked encounter at its own. |
| An ask | None: one player, one rest | **Departure.** One ask a `REST_ASK_GAP_MS` for each account, its feet by the believed body, none before the layout stands. At most `ASKER_STANDING_MAX` of an account's and `SHARED_FOES_MAX` of the room's held. |
| A dead encounter | Stays dead | Kept. The respawn sweep reads only the layout's foes. **Departure.** Past `SHARED_FOES_MAX` the room forgets the body that died first, once a frame has told its death. |
| A player's shot | `DaggerfallMissile.cs`: the player's own game flies the shaft and rolls what it strikes | **Departure.** The server flies it on the client's missile law and rolls it with the client's shaft formula on the seat's sheet. The client's own shaft is drawn, and its blow is dropped. |
| The shot's bow | The bow in the player's hand | **Departure.** BOW-HELD: a bow of the named template in the record's pack, or for a seat with no record a bow its token signs, at Iron at most. |
| The shot's point and rate | The bow hand by the camera, one shot a release | **Departure.** Within `SHOT_FROM_SLACK_M` of the believed eye, with a clear line, and a bank of `SHOT_BANK` refilled every `SHOT_FLOOR_S`. |
| The draw | The player's own draw timer | **Departure.** The claimed draw, held to the server's clock since the seat's last shot, plus `SHOT_CLOCK_SLACK_MS`. A technique's is 0, as the client's machine is cut for it, and it starts the clock again. BOW-FAST's stacks count on the server's own gap, less the same slack and any lead owed, for a bow's own shot alone. |
| A technique's shot | None in DFU: our techniques, run by the player's game | **Departure.** The server judges the technique by the client's key and its cooldown on its own clock, flies a Volley's fall and a Piercing Shot's lane, and weighs each shaft. |
| The shot's swing terms | None in DFU: the game reads the bow's live swing terms when its shaft lands | **Departure.** The resting bow's terms, since the server never sees the live state. |
| Where a shot meets a foe | The foe's collider where it stands | **Departure.** A player's shot: the foe's place or any of its last `TRAIL_TICKS` places, since a client shoots the puppet it sees. The nearest contact along a step is struck first. |
| A foe's shaft | `EnemyAttack.cs` `BowDamage` on the player it was loosed at | Kept, rolled on the server on the seat's sheet and weighed by `partyFoeHits`. **Departure.** The shaft is tested as a swept step each tick, where a client tests its point each frame. It meets a foe where the foe stands now. |
| The rounds | The quiver empties, and the last arrow ends the shooting | **Departure.** The server counts a record seat's real rounds, with the ones foes' shafts and its takes gave it, the ones a shelf sold it, and its shafts taken back from the walls, and only a shaft that spent one lodges. A shot past them is logged and flown as conjured. It refuses none. |
| A conjured arrow | `WeaponManager.cs` `isArrowSummoned`: a conjured arrow vanishes and lodges in no foe | Kept. **Departure.** A shaft the client calls conjured spends one of the record's conjured rounds and lodges none. |
| A shot's hand | None in DFU: our pair looses from either hand | **Departure.** The client's word (`oh`), honoured where the record holds a pair. A client that hides it lands its off hand at the lead hand's terms. |
| BOW-BLOOM | None in DFU: our bloom turns a quick shot's aim | **Departure.** The shot's aim is the client's word, and the server rolls no bloom. |
| Cover | None in DFU: our Enhanced AI, which online turns on, stands flats as cover on the client's collider (`collider.cover`) | **Departure.** The server's walls carry no cover, so a shaft the client's cover would stop flies on (Open). |
| A seat's paths | None in DFU: our paths weigh the player's blows and spells | Kept: a seat's swing, shaft and spell landing roll on the server with its paths, in that seat's own memory of them (`asSeat`, `rollAsSeat`). |
| A seat's items, sets and sigil | None in DFU: the loot's powers, the sets and the sigil weigh the player's blows | Kept: rolled on the server from the record's pieces at the seat's Renown, in that seat's own memory (A seat's items and sets). |
| A seat's shot clocks | None: one player | Kept by account and character for `SHOT_MEMORY_MS`, at most `SHOT_MEMORY_MOST` a room. |
| A player's spell on a foe | `EntityEffectManager.cs` `CastReadySpell` and `AssignBundle`, `FormulaHelper.SavingThrow` | Kept, rolled on the server on its own foe through the client's `applySpell`, from the record's book. |
| A seat with no record | None: every DFU player has its own spellbook | **Departure.** It casts nothing on the server. |
| The record's book | `PlayerEntity.SpellbookSpells`, written only by the game itself | **Departure.** A known spell stands as its copy; any other is held to the spell maker's limits or dropped, and a spell that is no spell is dropped. |
| A spell past the record | None: DFU's book is live | **Departure.** The seat casts its record's book, read at each hello, and read again while a cast of a spell made or bought since waits. Of a spell a `cast` frame carries, it takes only a curse's stock spell the shops sell, logged and counted. |
| The caster's own power | `FormulaHelper` on the player's own entity | Kept: the record's sheet is its player's own on the online lane (`ownPowers`). Its spells, blows and arrows take the gear, the paths and the skills past 100 its client gives. **Departure.** A power that keeps memory in its module, or reads the account's state, is the client's alone. |
| A Transfer's caster half and a path's rider | `TransferEffect` heals its caster at once | Kept, on the server's foe. **Departure.** What either gives its caster reaches the player in a `gain` frame, which the client lands. |
| The cast's pace | The cast animation | **Departure.** A bank of `CAST_BANK` casts a seat, refilled every `CAST_FLOOR_S`. |
| Magicka and fatigue | `CastReadySpell` refuses a spell the caster cannot pay; the player's entity holds both pools | **Departure.** The server counts both from the client's reports, and takes each cast's cost and swing's fatigue off them. A cast's cost is the server's: the page is told it and pays it. Under `enforce` a cast the count cannot pay is refused. A rise is paid from what the server sees, and one past it is counted, not cut. |
| A player's health | `PlayerEntity` holds it; every blow and heal lands there, on the player's own machine | **Departure.** The server counts it (`RoomVitals`): a served blow comes off it, what the client's door kept off goes back as far as the record's powers reach, and a rise is paid from credit it can see. Under `GS_VITALS=enforce` a rise past that is cut, and a count at 0 is a death. Its unseen regen bank, the claims' bounds, the potion count and the rest's slack are our own. |
| The door's chances | `Temple.cs` `AvoidDeath` rolls Stendarr's mercy on the player's machine; the evasions of the paths and the Raven are our own | **Departure.** On a served blow each rolls the server's seed (`gsDoorRoll`), one number for each registry, so the server can check it. |
| A player's death | `PlayerDeath` on the player's machine, at its own health | **Departure.** Under `GS_VITALS=enforce` the server's count can call it; the client dies by its own death. A dead seat is out of the fight, and comes back at half its maximum, as a respawn does: when it joins again, or when its client says it rose where it fell. |
| A player's touch | `DaggerfallMissile.cs` `DoTouch`: a sphere cast from the caster, `TouchRange` long | Kept, through `pickTouchTarget`. **Departure.** It leaves from the client's eye, held within `EYE_SLACK_M` of the believed body's with no wall between, and meets a foe anywhere on its trail. A touch the client met on a body the server does not run lands on none of the server's foes. |
| An area around the caster | `DaggerfallMissile.cs` `DoAreaOfEffect`: an overlap sphere, through walls | **Departure.** The sphere meets only a body with a clear line from its middle, for a player's cast and a foe's. |
| A player's missile | `DaggerfallMissile.cs`: the player's own game flies the spell and lands it on what it strikes | **Departure.** The server flies it on the client's missile law from the judged eye, and lands it on the foe it meets. The client's own missile is drawn and lands nothing on a server foe. It is tested as a swept step each tick, where a client tests its point each frame. |
| An area at range | `DaggerfallMissile.cs` `DoCollision`: it bursts where it strikes, a body or a wall, and `DoAreaOfEffect` meets each body in the sphere | Kept: it bursts on its first contact. **Departure.** The sphere meets only a body with a clear line from the burst, which goes off `WALL_BACK_M` back from a wall. |
| A foe's missile | `DaggerfallMissile.cs`: aimed at the caster's target as it leaves, it meets the first body in its way | Kept: aimed once as it leaves, at the believed body of the seat the foe hunts. **Departure.** A single target passes the other foes by, as the client's does, and lands on the first seat it meets. The client's meets only its own player. |
| A spell over time | `EntityEffectManager.cs` `DoMagicRound`, each classic minute | Kept, through `runMagicRoundsFor` on the server's clock and dice: a round's damage is its effect's caster's. **Departure.** A drained stat's kill is the blow of the seat whose drain last took. |
| A pacify and a paralysis | The Calm effects end the foe's hostility; a paralysed entity cannot act | Kept, on the server's own brain. |
| Reflection | `EntityEffectManager.cs` `TryReflection` rolls each effect at the target's chance and sends the spell back at its caster | Kept, rolled on the server. **Departure.** A player's spell a server foe reflects comes back in a `harm` frame, and the client lands it. A foe's spell is rolled at the best chance the server sees on the seat, and its `harm` carries the verdict, which the client's chain takes. The server lands one it reflected on the foe once, at the seat's word. It counts each other word. |
| A seat's spell state | None: one player | Kept by account and character for `SPELL_MEMORY_MS` once its judged reflection ended, and for `SPELL_OWED_MS` while it is owed an Identify's passes or a Create Item's piece, at most `SPELL_MEMORY_MOST` a room. |
| A spell's `hit` | None | **Departure.** Refused: a spell lands from its `cast` alone. |
| A weapon's strike spell | `CastWhenStrikes.cs`: a hit that deals damage casts the weapon's spell on its target, saves rolled, and the weapon loses 10 | Kept, on the server's foe, from the record's weapon: the piece a melee blow names, else the right hand's, and the named bow for a shot. **Departure.** A weapon the record does not hold casts nothing. |
| An item's spell | `CastWhenUsed.cs`: a use casts the spell free and the item loses 10; a broken one casts nothing | Kept: the `cast` names the piece, and the server lands its spell free. One on its user lands on the client, and its heal or Shield is credited to the count. **Departure.** The record, or the room's grant since, must hold the piece with that spell. Its uses come off a meter from the piece's condition there that refuses nothing, and the piece does not wear. |
| Soul Trap | `SoulTrap.cs`, `EnemyEntity.cs`: the trap is rolled when the foe dies, whoever struck, and fills its caster's gem | Kept: the server rolls the trap at the kill and the trapper's home fills its gem; with no home, the record's settled roll fills the client's own. **Departure.** No trap holds a foe at 1 health for want of a gem: the server's foe dies, and the client says it has no empty gem. |
| A foe's cast | `EnemyMotor.cs` `DoTouchSpell` and `CanCastRangedSpell` | Kept: the client's `EnemyCaster`, deciding on the server, its cost priced from the seat's sheet as a client prices it from its player. |
| A foe's touch | `DaggerfallMissile.cs` `DoTouch`, a sphere cast | Kept: the server casts it at the seat's capsule. The client flies a foe's touch as a short missile. |
| A foe's area | `DoAreaOfEffect` on every entity in the sphere | Kept: it lands on each seat and each other foe in it, under the wall rule above. |
| A foe's spell on a player | `EntityEffectManager.cs` on the player's own entity | **Departure.** The server decides it and spends the foe's magicka. Under `GS_FOE_SPELLS=page` the client rolls its landing on its own player, from the `harm` frame, and its loss reaches the count in the client's report. Under `server` the server lands it on its own target for the seat, and the client shows it. A missile is drawn on every client and lands nothing there. |
| A paralysed player | `PlayerMotor.cs` and `WeaponManager.cs`: no input moves it, and its weapon is held | Kept on the page. **Departure.** Under `GS_FOE_SPELLS=server` the server holds the seat as well, for its own rounds: no blow, no shot, and no movement of its own. A cast is not held, as in DFU. |
| A body's and a pile's list | `EnemyEntity.cs` `SetEnemyCareer` rolls a body's items when it spawns (`GenerateItems`, :328), and `DaggerfallLoot.GenerateItems` a pile's, for one player | **Departure**, the room's rule online: one base for the room, rolled on the container's own dice after the foe dies, by the server and every client alike (`rollContainerBase`). The server mints the terms. |
| The terms' level | The player's level | **Departure.** The level over every seat in the room (`roomBaseLevel`), and in a player's own copy of a dungeon no more than its foes' level, where a client host reads itself and its party. |
| A container's generation | None: a container lives once, and a save keeps it | **Departure.** `g` is the server's wall clock at the mint. A pile left empty past the dungeon's respawn time since its last take is minted again, one its room's keep brought back too. |
| A take | The inventory window moves a piece out of the container's items, at the player's word | **Departure.** A claim the server judges by the room's rule (`judgeRoomClaim`), in the seat's own name and at a metered rate. The seat must stand where the server trusts it, `SETTLE_MS` past a jump, within the activation distance (`PlayerActivate.cs`, `src/player/activate.js`) plus `LOOT_REACH_SLACK_M`, with a clear line. |
| A put | The player puts any piece into a container | **Departure.** The server refuses a put into a container it owns. |
| A player's bonus | None: our own layer of Luck and Renown | Kept from the client's rule (`rollRoomBonus`), rolled on the server at the record's Luck, the token's Renown stage and the seat's level, and sent to that seat alone. **Departure.** Only a seat with a realm character gets one, once its record's read has answered. |

## Code and tests

- `game-server/src/seatFeel.js` - `ThreadFeel` and `SeatFeel`: each seat's answer, verdict, queue, hold and bytes
  in buckets, and the worker's feel line; `roundTripAnswer`, the main thread's answer to an `rt` frame.
- `src/net/combatFeel.js` - `createCombatFeel`: what one player feels of a fight, from the frames it sends and hears.
- `src/scenes/combatFeelHost.js` - `startCombatFeel`, the page's half: off until `?perf=combat` or the console.
- `game-server/src/foes.js` - `RoomFoes`: the roster and its marks, the tick, the judgement, the boss traits, a
  foe's blow and the stream.
- `game-server/src/seatSenses.js` - `senseBag`: the senses a foe's brain hunts a seat with, and its memory of each
  seat. `senseSeat`: what a foe keeps of each seat, its first contact and language check. `sneakSeat`: a `sneak`
  frame's check, in the same minute.
- `game-server/src/seatDeeds.js` - `seatDeed`: a `deed` frame's pocket rolled, within `PERSON_POCKETS` for people, and
  its talk, plea and front door counted; `test/server/gameserver_pockets.test.js`; `src/net/gsDeedLaw.js` is the frame's law and `src/systems/deedDoor.js` the page's door to it.
- `game-server/src/frontDoors.js` - `frontDoorHeld`: a front door's mark proved by MAPS.BSA, BLOCKS.BSA and the town
  packs' layout, in the seat's street.
- `game-server/src/seatConceal.js` - `concealOf`, what hides a seat as the server knows it; `unveil`, a landed blow's
  end of the normal powers; `wornConcealments`. `src/systems/skillUses.js` holds the rules the page counts by as
  well.
- `src/scenes/gsCalm.js` - the page's half of a calm foe: `calmPuppet` where a record lands, `handBackCalm`, and
  the HUD line (`calmLine`), which the page's own check says too.
- `test/server/gameserver_seatuses.test.js` - each count the server adds, pinned to the page's own rule.
- `test/server/gameserver_sensebag.test.js` - the senses and what hides a seat: a judged cast, a heard bottle, a worn
  piece, never the record's word; a blow's end of them; the carry over a room's edge.
- `test/tooling/playtour_senses.test.js` - a cast, a bottle and a ring of Invisibility by a dungeon foe, played.
- `test/server/gameserver_declared.test.js` - why a page tells a number, the wire's reading of it, `GS_DECLARED`'s two
  modes, what `refuse` backs (`ledTold.js`) and the realm stack's writing of it. `test/tooling/playtour_declared.test.js`
  plays both modes on a held orc. `test/tooling/playtour_refuse.test.js` plays `refuse`: the three kinds, a party
  of two, a held ally, a wand's missile and the Ring of Namira fell held orcs, and a page that tells numbers is
  refused. `test/scenes/gstold.test.js` - what the page sends for a number it resolved on a held foe.
- `test/server/gameserver_foecasts.test.js` - the `ally` shaft and spell, `fcast` and `charge` frames; a held ally
  shaman's area landed from the server's copy, paced and spent, its kill the asker's; a turned spell with no ward;
  a charge on foot, far off and twice; a drunk spell's credit by each source, kept under `all` and cut unsaid.
  `test/scenes/gsfoecasts.test.js` - what the page sends of a blow or a spell
  between foes, a companion's at a foe the server runs among them, and what a Transfer gives the companion. `test/tooling/playtour_strict.test.js` plays each under `refuse`: a roster's crew hand, an unlisted
  companion under both modes, a held shaman's Fire Storm, a turned spell and a rider's charge.
- `test/server/gameserver_selfheal.test.js` - a held shaman's Heal on itself landed on the server's copy, and the
  words it refuses. `test/scenes/gsselfheal.test.js` - what the page sends of it and what it lands.
  `test/tooling/playtour_unheld.test.js` plays it under `refuse`.
- `test/server/gameserver_setdamage.test.js` - each set's damage tier and stats, a sigil and each item's power with a
  memory, the same number on the page and on the server; what a hurt, a kill and a cast leave for the next blow.
  `test/server/bossblows_sets.test.js` - a boss's blow at the Renown its room names.
  `test/server/servedRecord.mjs` - a character on its page and as the server restores it, which these share.
- `test/server/gameserver_seatpowers.test.js` - Earthshaker, Open Hand and Ruhn's Cleave on a blow the server
  rolled, their reach, and the thorns and Spite on a foe's blow it counted.
  `test/server/gameserver_shotpowers.test.js` - Chain Lightning off a shaft the server flew, and the thorns on a
  foe's shaft. `test/systems/servedpowers.test.js` - the page pays no thorns or Spite on a blow the server rolled,
  and its strike's follow-ups are the server's function. `test/scenes/gsfollowup.test.js` - the page shows a `fu` by
  the power's name.
  `test/tooling/playtour_powers.test.js` plays a quake, thorns, the Cleave and Spite under `refuse`.
- `test/server/gameserver_plaintraits.test.js` - a plain foe and a mini boss stood with the traits their ask names.
  `test/server/gameserver_namedlevel.test.js` - a dungeon's foe built at the level its ask names, near its asker's.
  `test/server/gameserver_sides.test.js` - a foe stood on the side its ask names, never the players' ally's.
  `test/scenes/gsturnedallies.test.js` - a quest's bodyguard asked for as a plain ally, whatever it stood as.
  `test/tooling/playtour_unheld.test.js` plays each foe the server holds now that it once left to its page.
- `test/server/gameserver_revenant.test.js` - a held revenant's sheet, its falls, its stands, its carry, and a
  name taken as it stands: the stamp, the refusals, the `named` frame and a dungeon's class revenant unscaled.
  `test/scenes/gsrevenant.test.js` - what the page asks, tells and plays of one, a named one's kneel and spare
  among them. `test/tooling/playtour_revenants.test.js` plays a named orc and a dungeon's revenant under
  `refuse`.
- `test/server/gameserver_allyhunt.test.js` - a held ally's `swing` at a foe of the server's own, which body such
  a foe hunts, its blow at the ally, and the brain's memory of the ally. `test/scenes/gsdungeonled.test.js` asks
  and plays them from the page. `test/tooling/playtour_dungeonally.test.js` plays a summon in the starting
  dungeon under `refuse`.
- `test/server/gameserver_bookwaits.test.js` - a Heal Fatigue credited in the fatigue count's unit; a made spell's
  cast waiting for the record read again, judged on the new book or refused and its heal taken back.
- `test/server/gameserver_tongue.test.js` - the Comprehend Languages the tongue reads: a judged cast, a gift, a worn
  item, a saved entry held to what the record casts on itself, and a curse held to its own table.
- `test/server/gameserver_savedward.test.js` - a saved Spell Reflection or Comprehend Languages held to the record's
  book and the pieces it uses, a saved gift held to the same, and a mate's gift the server judged.
- `test/scenes/gscalm_host.test.js` - a calm foe through the page's hosts: `pc` on each kind of record, a refused
  frame, a companion beside a calm foe, a hand-back, the HUD line and the hand on the wire.
- `game-server/src/seats.js` - stands the room's foes on a welcome, hands each `hit`, `ally`, `rest`, `shot`,
  `cast`, `gift`, `reflect`, `claim` and `vit` to them, holds a seat out of the fight from them (`foesFor`), and
  renews the seat's relay id (`renewSeatId`). `seatFrame` reads each frame inside its guard. A seat's loot reads its
  character, its Renown and its spent places.
- `game-server/src/seatPass.js` - `seatPassOf`, the reader of the relay's pass under `GS_PASS_KEY`, and the set of
  spent tokens.
- `game-server/src/seatPassGate.js` - `openPassGate` and `holdUnpassed`: a seat no pass opened for stands out of the
  fight until one does.
- `src/net/gsPass.js` - the relay's pass: `sealGsPass` on the relay, `openGsPass` on the game server, `gsPassOf` on
  the page, and `gsPassExpiry`, when the page's own pass runs out.
- `src/scenes/gsPassAsk.js` - `createGsPassAsk`: when the page asks the relay for its pass again, and how long it
  waits between asks: none before a pass went up.
- `game-server/src/allyBlows.js` - `AllyBlows`: a companion's blow judged, its stand-in built and its blow rolled
  and landed as the seat's, its spell judged by its range (`_carries`) and its pace (`_casts`); `recordCompanions`,
  the companions a record holds; `allySwingS`, a species' swing.
- `game-server/src/swornRecords.js` - `recordSworn`, the sworn revenants a save holds; `takeCompanions`, a record's
  companions given to its seat; `swornNamed`, the one a blow names; `standSworn`, its strength on its stand-in.
- `src/systems/revenant/swornStrength.js` - `applySwornStrength`, a sworn revenant's strength on a body, for the page
  and the server. `src/scenes/gsAllyFrame.js` - `allyFrame`, the `ally` frame each of the page's three doors sends.
- `game-server/src/itemSpells.js` - `strikeCtx`, the door a weapon's strike spell lands through, and `strikeWords`,
  what its spells took on the verdict; `usedItem`, the
  piece an item's cast names; `castsWhenUsed`, `castsOnUse` and `liveTrap`.
- `game-server/src/missiles.js` - `Flights`, the flight core: a sphere flown each tick on the client's missile law,
  its walls, its bodies nearest first, its caps, `refuses` and `forget`, and a flight that throws (`_fault`).
- `game-server/src/shots.js` - `RoomShots`: the judgement of a seat's shot, `shotBow` (BOW-HELD), the rounds
  (`realRoundsOf`, `isRealRound`, `gained`) and the lodge they allow, a foe's loose, the rolls both ways and each
  character's shot clocks.
- `game-server/src/seatRolls.js` - `asSeat` and `rollAsSeat`, a seat's swing, shaft and spell rolled with its
  paths, its items and its sets, in that seat's own memory of them; `rollAtSeat`, a foe's blow at a seat with its scale held out and the
  seat's own hero miss cut put in.
- `game-server/src/seatChallenge.js` - `seatThreatOf`, a seat's hero threat, and `answersSeatHero`, whether a served
  foe is rolled at each seat's own miss cut.
- `src/systems/martialPowers.js` - `asMartialSeat` and `martialSeatMemory`, a seat's memory of its martial path.
- `src/combat/arrowFlight.js` - `playerArrowDamage` and `lodgeShaft`, the shaft formula and the lodge the client
  and the server share.
- `src/scenes/gsShots.js` - the client's door for its shots, and `gsShotOf`, the `shot` frame.
- `src/scenes/foeShaft.js` - `foeShaftOnPlayer`, a foe's shaft landed on this player, rolled here or served,
  `gsRollsFoe` and `drawnShaftStops`.
- `game-server/src/spells.js` - `RoomSpells`: a seat's cast, its landing, the rounds, a foe's cast, a missile's
  landings (`landAt`, `foeLandAt`), a seat's Spell Reflection rolled (`_wardChance`, `sheetOpened`) and each
  character's spell state.
- `game-server/src/killPay.js`, `game-server/src/downBody.js` - what a kill pays and when, and a body that may yet get
  up; `test/server/gameserver_trollbody.test.js`
- `game-server/src/unprovedKills.js` - `noteHealthLost`, what took a foe's health; `judgeUnprovedKill`, whether a held
  foe's kill pays; `STATED_KILLS` and `CALLED_KILLS`; `test/server/gameserver_unprovedkills.test.js`
- `game-server/src/allowances.js` - `takeAllowance`, a character's tries at what its page alone vouches for.
- `game-server/src/spellFlight.js` - `spellFlight`, the spells' door to the room's flights: a seat's missile, a
  foe's aimed at its seat, and an area's burst.
- `game-server/src/magicFiles.js` - `magicFiles`: SPELLS.STD and MAGIC.DEF once a thread, through the client's
  `loadMagicRegistries`, from the folder it is handed.
- `game-server/src/spellBook.js` - `heldBook`, the book the server casts from, each entry clean and a signature spell
  held to its path; `storedBook`, the book a boot answers; `carriedSpell`, a curse's stock spell a cast carries;
  `bookKey`, the key a held spell keeps.
- `game-server/src/bookWaits.js` - `BookWaits`: the casts of a spell a seat's book does not hold yet, waiting while
  its record is read again, and a self cast's heals credited as it waits.
- `game-server/src/bucket.js` - `take`, the token bucket a seat's blows, shots and casts are paced by.
- `game-server/src/loot.js` - `RoomLoot`: the room's marks, the terms, the base, each seat's bonus, the claims, the
  ledger, the rate and the four checks, the words, a fault in them, the grant feed, a pile's new terms and what a
  drop keeps. `standLootSeat` reads a seat's character and its read, and whether its welcome says `lb`.
- `game-server/src/shadow.js` - `MovementShadow`: the server's body of a seat, its placements' causes and bank, and `unsettled`,
  whether the loot may trust where the body stands. It keeps the view's yaw at the end of each batch, and stamps
  each batch by the server's clock as it arrives, for the seat's trail.
- `game-server/src/windups.js` - `noteSeat`, the seat a foe hunts noted as the brain's player, on its trail through
  a hold; `holdOf` and `holdWindup`, a wind-up held for its seat's lag; `windupWire`, a foe's wind-up on its
  record.
- `game-server/src/seatLag.js` - `LagMeter` and `pingSeat`, a socket's round trip; `noteLag`, a seat's lag;
  `SeatTrail`, where a seat's body stood as each batch arrived.
- `game-server/src/roomKeep.js` - `KeptRooms`, `keepRoom`, `restoreDead` and `settleKeptDead`: a dropped room's
  keep and its next build's dead.
- `game-server/src/roomMemory.js` - `prepareRoomMemory` and `openRoomMemory`: the keeps on disk, each worker's
  file of them, and a start's read; `memoryFromEnv`, `GS_MEMORY`.
- `game-server/src/carryMemory.js` - `readCarries` and `writeCarries`: each character's carries over a stop.
- `game-server/src/lootRolls.js` - `lootReady`, the magic tables and the books' prices from the game files, and
  `asOnlinePage`, the online page's lane a roll runs under.
- `src/scenes/roomBaseRoll.js` - `rollContainerBase`, the base roll the clients and the server share, with
  `lootPlace` and `lootPileMarkers`.
- `src/systems/loot/grantUid.js` - `grantUid`, a grant's id.
- `src/systems/loot/lifeAdds.js` - `lootBuiltOf` and `lifeAddsOf`, what reached a body alive.
- `src/scenes/gsLootHost.js` and `src/net/gsLootLane.js` - the client's half of the loot: the welcome's `loot`, the
  lane its claims go down, and a `loot` frame landed.
- `src/scenes/roomLootHost.js` - `gsJudges`, `roomOpened` and `servedGrant`, the room's loot while the server owns
  it.
- `src/scenes/gsFoeMarks.js` - `adoptGsMarks`, the room's marks off the foes stream; the dungeon's `rebuildFoe`
  stands a foe again from its record.
- `src/systems/dungeon/foeMarks.js` - `wearDungeonMarks`, the marks a dungeon foe wears, which the client's build
  and the server's call.
- `server-account/src/judge.js` - `pieceWealth`, a grant's worth.
- `game-server/src/restEncounters.js` - `RestEncounters`: a room's rest encounters, the judgement of an ask, the
  server's species roll, the spot and the fires it wards, the caps and the bodies shed.
- `game-server/src/mods.js` - `installRoomMods`, the online client's mods on the server, and `foeTexture`, the
  picture a foe is sized by.
- `src/systems/dungeon/roomEncounters.js` - the ask's reader, its gap, the host's spot check, the bounded search,
  the cap and the frame kinds, which the room's host and the server share.
- `game-server/src/rooms.js` - `RoomTable.step` ticks the brain's clock once a tick and steps each room inside its
  own guard, and `drop` keeps a dungeon's dead and loot.
- `game-server/src/pool.js` - holds each room's keep a worker posts, and hands it to the worker that next builds
  the room. A seat's measured lag goes to its worker as `LAG`.
- `src/ai/tactics.js` - `withTacticsScope`, the boards of one seat; `onTacticsBoards` for tests.
- `game-server/src/levels.js` - a dungeon level carries its location and the game files for the foes.
- `game-server/src/character.js` - `recordStats` returns the record's sheet and its spent bonus places
  (`lootSpent`); `stockSheet` is the blank one.
  `createSeatSource` keeps the newest record it read of each character, stands it only while the service is not
  reached, and hands a late answer in.
- `game-server/src/sheet.js` - `standSheet`, the seat's sheet at its welcome and an answer that comes after it;
  `sheetLevel`, `raisedSheet` and `claimedSheet` for a seat with no record, and the stock sheet for a refused one.
- `game-server/src/seatBuffs.js` - `toldOff` and `wearBuffs`: no told entry raises a seat's attribute; the server's
  own buffs stand on its sheet. `savedBuffs`, `heldBuffs` and `roundsOnArrival`: a told Fortify, a worn piece's and a
  carried one.
- `game-server/src/recordCasts.js` - `ownCasts` and `heldEffects`: the spells a record casts on itself, and what its
  worn pieces cast while held.
- `game-server/src/seatUnread.js` - `unreadStats` and `holdUnread`: a seat with no record, on the stock body's stats
  and out of the fight, asked again until its record is read.
- `game-server/src/seatHand.js` - `handWeapon`: the piece of the record's pack a melee blow names, else the record's
  right hand; the sheet's hands alone once the server holds the seat's worn set (`seatWear.js` `wornHands`).
- `game-server/src/seatLayer.js` - `wearLayer`: the online layer's health and magicka on a record's sheet, the sky's
  among them.
- `src/net/gsSheet.js` - the hello's `sheet`: `gsSheetOf`, the client's claim, and `readGsSheet`.
- `src/net/gsWire.js` - `readGsHit`, `readGsAlly`, `readGsHarm`, `readGsRest`, `readGsShot`, `readGsCast`,
  `readGsGift`, `readGsReflect`, `readGsGain`, `readGsVit`, `readGsVitDown`, `readGsClaim`, `readGsLoot`,
  `spellKey`, `carriedPart`, `usedPart`, `gsDoorRoll`, `gsRollCode`, `GS_RIDERS`, `GS_FOES_MS`, `GS_FOE_OWNER`,
  `GS_HIT_KINDS`, `GS_HIT_DMG_MAX`, `GS_HARM_HITS_MAX`, `GS_SHOT_ID_MAX`, `GS_SHOT_DRAW_MS_MAX`, `GS_CAST_N_MAX`,
  `GS_BOOK_MAX`, `GS_PACK_MAX`, `GS_SPELL_INDEX_MAX`, `GS_CARRIED_EFFECTS_MAX`, `GS_GAIN_MAX`, `GS_GIFT_MATES_MAX`,
  `GS_VIT_REPORT_MS`, `GS_VIT_MOST`, `GS_VIT_CLAIMS_MAX`, `GS_GUARD_REGISTRIES`, `GS_DOOR_STEP`,
  `GS_LOOT_WORDS_MAX` and `GS_LOOT_NUMBER_MAX`.
- `src/systems/servedCasts.js` - the door between the cast engine and the game server: a cast, an item's piece,
  a gift and an ally heal.
- `src/systems/ownPowers.js` - `ownPowers`, whose powers count; `servedRecord`, a sheet a module's memory must not
  ride.
- `src/systems/spell/spellPower.js` - `ownSpellAt`, `ownSpellOnSelf` and `schoolPotency`, which a served record's
  sheet passes.
- `src/systems/arcanePowers.js` - `pathLanded` and the acts a rider works through; `riderBundle`, a rider's bundle;
  `asArcaneSeat` and `arcaneSeatMemory`, a seat's memory of its arcane path.
- `src/systems/spell/spellMaker.js` - `soldInShops`, a spell the shops sell, for the spellbook window and the server.
- `src/scenes/gsMagicHost.js` - the client's half of spells: the `cast` frame, the spell a `harm` frame lands with
  the server's verdict, a `reflect` sent, a `gain` landed with its rider's bundle on a live player, and
  `castOneShot`, a served foe's missile drawn.
- `src/scenes/hostMagic.js` - the cast engine, which reads the door at each release and each landing on a foe. It
  picks a touch before its `cast` goes, tells an item's spell on its user (`castByItemSelf`), and its `spellVisual`
  draws a served foe's missile (`casterFoe`).
- `src/systems/worldTick.js` - `runMagicRoundsFor`, whose rounds roll each save on the caller's dice.
- `src/combat/formulas.js` - `foeDamageScaled` and `tellPlayerStruck`, the formula's scale and struck step, which
  a served blow shares.
- `src/scenes/hostCombat.js` - `foeMeleeReaches`, the reach both sides judge a foe's blow by, and `equipEnemy`.
- `src/scenes/gsFoesHost.js` - the client's half, with `servedRoll`.
- `src/systems/servedStrikeGifts.js` - `giveServedStrikeGifts`: what a served blow that landed gives this player.
- `game-server/src/seatVitals.js` - `RoomVitals`: each seat's count of health, magicka and fatigue, its credit, its
  cuts and its death.
- `game-server/src/poolCount.js` - `poolBookOf`: what a record’s powers give its pools; `itemUsesHeld`, `itemGift`.
- `game-server/src/poolDue.js` - `stepDue`: the fatigue a replayed step owes by the game’s band.
- `src/net/gsItemUses.js` - the tonics, candle kneels and forage foods a report names.
- `src/net/gsPlaceUses.js`, `game-server/src/placeUses.js` - the services of a building a report names, and what each
  gives there.
- `test/server/gameserver_placeuses.test.js` - a temple’s heal and a tavern’s drink, played through the page’s own
  service into a room that counts under `all`, in the Bay and past it.
- `test/server/gameserver_madebuildings.test.js` - a room source types a made town’s building, standing the continent.
- `game-server/src/judgedGifts.js` - `judgedGift`: a session’s hours as rounds on its seat’s count, and a cut its late
  answer gives back; `takeGifts`, the gifts kept for a join; `game-server/src/giftCarry.js` - a gift kept on the
  carries, and the gifts taken; `game-server/src/seatWords.js` - the main thread’s word for a seat: a gift or a Renown level.
- `game-server/src/seatRenown.js`, `src/net/gsRenownUp.js` - a Renown order read on the main thread, and the page’s
  half that sends it.
- `test/server/gameserver_judgedgifts.test.js` - TrainPc’s hours cut and given back, a hall’s paid, the gift’s bounds,
  and a Renown level signed mid-room, over a real socket too.
- `test/server/gameserver_pools.test.js`, `test/tooling/playpools.test.js` - the gifts, the items, the cuts under
  `all`, and the band’s dues, played by a bot that runs.
- `game-server/src/seatGuards.js` - what a record's powers keep off a blow: each claim held to its bound.
- `src/systems/doorRoll.js` - the door's chance rolls, the seed's on a served blow.
- `src/scenes/gsVitalsHost.js` - the client's half of the count: the reports and their claims, a harm's word and seed,
  the timer, a cut and a death.
- `test/server/gameserver_guards.test.js` - each claim's bound: an evasion on the seed, the shares, the whole-blow
  guards, a Shield, the saves and the mercy. The claims on the count, the seed, the bank, an honest client's own door
  never cut, and a cheat's time to death. The background tab's timer, the client's claims and door trace, the pool's
  `vt`, and the gifts told.
- `test/server/gameserver_vitals.test.js` - the table's numbers; a count's start and its cap; a blow at the client's
  scale and the full-health guard; the credit and its lapse; a reported loss; a rest; a Regenerate; potions in the
  count and past it; a forged rise; a report too fast; god mode cut and killed; honest play never cut; an ally heal;
  a rejoin, a death's rejoin and a forgotten count; the wait for the client's word; measuring; magicka and fatigue.
  Over the cemetery's foes: a dead seat refused each frame, an item's cast and a companion's blow among them, and
  hunted by none; the landing's, kill's and gain's credit, a served heal on self and on a mate, and the welcome. The
  client host, and a gift told to the server.
- `tools/mutants/gsvitals.json` - the mutants the vitals and guards tests kill.
- `server/src/gsDungeons.js` - the relay's half: the rooms the server builds, a layout blow, a frame and a memory
  without the layout or the server's loot, and the welcome's `gs` and its pass, `gp` (`gsPassFor`), sealed again on
  a page's ask (`gsPassAgain`).
- `src/world/dungeonSizeDraw.js` - `onlineSizeOfId`, the online size's draw, which the client and the relay share.
- `src/net/gsAddress.js` - `gsAddressOf`, the address check the relay, the session and the page share.
- `src/scenes/dungeonContext.js` - `servedFoeBlow`, the door a `harm` frame lands through, a spell's with its own
  landing.
- `test/server/gameserver_foes.test.js` - the roster against the client's collection, the hunt and the swing, each
  refusal of a melee blow, the trail, a kill and its killer, delta and full frames, the flag end to end over a
  socket, and the client's routing. A foe's blow: the `harm` frame's bounds, the roll on the seat's sheet and its
  weight, a miss, one frame for each damage frame, the frame down the socket, and the client host's door. The
  room table's clock and a foe that swings again and again; a class foe's kit, its blows, its poison and the part.
  Each seat's own tokens, two rooms on one table that share none, and a foe that turns or dies. A room that throws,
  logged a while apart, beside a room that steps on, and a room whose drop throws: it keeps nothing.
- `test/server/gameserver_windup.test.js` - a foe of the tier winds up at its seat, its record and a client's
  puppet, the landing judged on the seat's body, a kill, two rooms on one thread, the seat's back and an elite
  archer's aimed shot. The hold: a seat with 120 ms of lag that leaves in time on its own screen is missed, one
  with none measured or that leaves late is struck, the record through the hold, the cap against a forged lag, the
  meter, a kill or a seat gone in the hold, and the ping over a socket. The count: a held landing's harm on it
  with its seed, a seat dead on it hunted by none, and one that dies in the hold struck by nothing.
- `tools/mutants/gswindup.json` - the mutants those tests kill.
- `test/server/gameserver_allies.test.js` - the `ally` frame's bounds; a record's companions, a late record's and
  a species' swing; a blow rolled on the server and landed as the seat's, its kill and the stream; each forged
  blow refused, counted and logged; a rest encounter struck; the foe that turns on the seat, its blows on the
  seat's count, and a dead seat's companion refused; a companion's shaft and spell; a knelt revenant's species; the
  frame over a socket.
- `test/server/gameserver_allyspells.test.js` - a companion's spell on a layout foe and a rest encounter: each range
  from its own reach and none past it, a wall, a blast round a corner, its pace, a blast as one cast, a crew hand's
  and a sworn revenant's, and with the game's files every spell of every monster's kind.
- `test/server/gameserver_swornblows.test.js` - a sworn revenant's rank, stars, devotion and weapon in its roll, and
  a crew hand's roll unchanged; a page's own numbers and an unknown record ignored; one number and one swing bank a
  revenant; a record read again; the save's weapon unworn; the record's bounds and odd shapes; `rv` on the wire; a
  dungeon's arrow landed as a shaft from past a swing's reach.
- `test/scenes/gscompanions.test.js` - a companion's blow up the server's socket with its number, species and feet;
  a shaft marked as one; one from a companion no longer stood; a blow on an owned foe, and a room with no server, through the relay; the
  doors' reads; the dungeon's numbering at a first blow.
- `test/scenes/gsquestfoes.test.js` - a quest's foes beside the server's, where the server holds none: the owner's
  lane carries them, a private quest's tagged `pv`, a party member stands them and strikes through the owner, and
  the quest's doors and credit read no authority. A quest foe's Stealth check goes up as a `sneak`, once a game
  minute.
- `test/scenes/gsdungeonled.test.js` - a dungeon's loose stands the server holds (`gsDungeonLed.js`): which are
  asked for and by what number, a revenant's terms and its fall, the server's health, a swing, a shaft, a spell
  and any other damage on one, its blow at the player, its body, a companion's spell at a layout foe, an encounter
  and a held stand, and the dungeon's wiring by source. `test/net/partyloot_wire.test.js` runs the
  dungeon's own damage and loot doors over the module's door.
- `test/scenes/gsfoecast_client.test.js` - a server foe's streamed cast drawn and landing nothing here, at this
  player or at a peer, against a client host's cast at this player.
- `test/server/gameserver_strikes.test.js` - the item cast's wire and `usedPart`; a weapon's strike spell on a
  melee hit and a shot, once, its number on the verdict, and none without a held weapon or record; a swing and a
  shaft whose strike spell fells the foe told as the hit, with their on-hit powers; an item's spell free and
  metered, refused from a piece the record does not hold, and cast from a granted one; a heal wand on its user
  credited, and a strike spell's `gain` credited; Soul Trap's trapper and chance on the record; the client's item
  casts, on a foe and on its user; and the gem filled from a record.
- `tools/mutants/gsstrikes.json` - the mutants those tests kill.
- `test/characters/enemy/tact2.test.js` - two crowds in two scopes, each with its own two tokens.
- `test/scenes/gsserved_blow.test.js` - the dungeon's player arm with the server live and without it, the client
  copy's scale, a frame while dead, and a lethal served blow through the player's door.
- `test/server/gameserver_relayid.test.js` - a renewed relay id in the seat, in `g` and in `v`, over a socket and on a
  room worker; each refused change; the client's `id` frame. With the relay's key: a hello's id only on its pass, and
  each pass refused; an id another seat holds; a renewal's pass and its answer; a token spent once. A seat a run-out
  pass left unnamed, named by the relay's fresh one, and a run-out, forged or stretched one refused. The page's asks
  and their waits, none before a pass went up, the new pass sent up, a realm character's pass, and a failed mint
  tried again.
- `test/net/gspass.test.js` - a pass sealed and opened, each field that refuses it, a forged one, the key's form,
  and the spent tokens' bound.
- `test/server/gameserver_hello.test.js` - a hello welcomed, refused or replacing an older seat; a token for a
  character the realm does not hold, or an expired one, closed.
- `test/server/gameserver_workerlevel.test.js` - a room worker stands the roster of a seat with no record at the
  level its token signs: `cl` beside `wa`, never `lv`.
- `test/server/gameserver_seatlayer.test.js` - the online layer at the welcome, late and read again, and none
  without Renown or a record.
- `test/server/gameserver_buffs.test.js` - a forged Fortify, ceiling and poison's gain read as nothing; a self cast's
  Fortify on the sheet, carried to the next room and ended by its rounds.
- `test/server/gameserver_ownbuffs.test.js` - a player's own buffs under `GS_FOE_SPELLS=page`: a self cast, an area's
  caster, a mate's gift, a worn piece, a told Fortify, a carried one and the pace under one.
- `test/server/gameserver_sky.test.js` - the sky on a record: the fold and motor stats, the guards, the kill heal and
  regeneration, the cast's price, the layer, and the seat source's reads from the home and the service.
- `test/server/gameserver_unread.test.js` - a seat with no record on the stock body's stats, out of the fight until
  a late answer or a new ask reads its record, and its page told the record's stats.
- `test/server/gameserver_hand.test.js` - the piece a melee hit names on the wire, the record's piece it rolls with,
  and the record's hand for a piece it does not hold.
- `test/server/gameserver_metal.test.js` - a told metal floor of 99 read as none; a werewolf's, a beast's and a
  vampire's floor from the curse.
- `test/tooling/playtour_sheet.test.js` - the server's sheet as its page plays it: the health and magicka allowed
  through three rooms, a sky's health and Speed, and a self cast's Fortify Strength.
- `test/server/gameserver_sheet.test.js` - the level, the raised sheet and each hold on a claim, Iron and a bow's
  arms among them; a record over a claim; a kept record only while the service is not reached; the newer of two
  saves read; a late answer of the same save, and a late record over a socket; a refused judged read on the stock
  sheet; the client's claim; a foe's blow and the seat's own on its sheet, pinned and on the real formula; a room
  worker's seat.
- `src/systems/dungeon/dungeonRespawn.js` - `sweepRespawns` and `dungeonRespawnMsAt`, the respawn rule the server
  and a client host share.
- `test/server/gameserver_respawn.test.js` - the sweep, a respawn's time, the foe that stands again and its frame,
  the burst, and a client that stands the server's respawn as it stands a room host's.
- `test/server/gameserver_madedungeons.test.js` - a Bay spawn's id and its lane; the server's spawn as the page's
  clone; no MAPS.BSA id that names a spawn; an Elite spawn's three foes at each record; a sample of spawns, where
  each room the relay leaves to the server, at either reach, is one it builds; a castle's id and its one room; the
  server's castle as the page's clone, its halls' court the page's copy, built for every capital at either reach; a
  spawn past the Bay's id and its lane; the continent installed with its fit; the server's spawn past the Bay as
  the page's clone over the page's maps, built at either reach; the sea, past the Veil and Cyrodiil's tiers refused.
- `test/server/gameserver_lairs.test.js` - a lair's id and its lane; the server's maps and heights as the page's
  boot composes them, the world host's order pinned; the server's lair as the page's place host stands it, cell for
  cell, by its id, and built at either reach; the level source waiting for the continent.
- `test/server/gameserver_undercroft.test.js` - the undercroft's id and its one room; the server's record and the
  page's list by index; a chained beast held at 1, waking nobody; no rest in the hall's reach; the pit's healers.
- `test/server/gameserver_abyss.test.js` - an abyss's pit, its online template and the relay's ids; the server's
  room as the page's, flooded; the page's foe pass by index; a destroyed foe never rises; a rest's roll, the fires
  and each container's list as the page's.
- `test/tooling/playtour_made.test.js` - a fighter and a mage in an Elite spawn, in a spawn past the Bay, in a lair
  past the Bay, in Solitude's castle and in the arena's undercroft: the server's blows, grants and skill uses, a told number and a take asked twice.
- `test/server/gameserver_mixedroom.test.js` - the relay with the switch off and on: the seat, the frame, the blow,
  the memory and the rooms that keep their seat; the rooms' keys; a walk of MAPS.BSA, where each room the relay
  leaves to the server is the one it builds; the address; the session's `gsAt`; the shadow host on the relay's
  word and the page's, and an address it refuses; a page without `?gs=` end to end; the beta's and live's
  configs, and `GS_FOES=1` alone setting the switch. A page's ask for its pass again: answered once in the wait
  with a fresh day for its own id, an ask inside the wait counted as junk, none with no key, the session keeping it,
  and no ask to a relay older than `GP_RELAY_MIN`.
- `test/server/gameserver_rest.test.js` - an ask that stands an encounter in the stream; the server's own spot,
  never the asker's; the expansion's table and species; the species the server rolls at the asker's level; the fires
  it wards; the hunt and its `harm`; each refusal and the wire's bounds; no ask before the layout; an account's cap;
  the bodies shed past the room's cap and `XF_STANDING`; refusals counted, not flooded; the number's bound; a kill
  and no respawn; the `rest` frame over a socket; and the client's ask, to the server and to the relay.
- `test/server/gameserver_mods.test.js` - the install at the lane's switches; each roster against the online
  client's collection, read in a process of its own; a stand-in's size; a rest's roll on the dungeon's own table.
- `tools/mutants/gsrest.json` - the mutants those tests kill.
- `test/server/gameserver_shots.test.js` - the `shot` frame's bounds and its technique; BOW-HELD; a true shot
  rolled on the seat's sheet, landed and lodged; a wall, a miss and the trail; each refusal and the draw on the
  server's clock; a draw of 0; the rounds; a seat's technique; a Volley's fall and its refusals; a Piercing Shot
  through its lane; a foe's loose, a hit, a miss and a body between; a stepped archer's shafts; the caps, their
  refusal and `forget`, the cost and the grid's order; a step's nearest body, a foe's shaft past a trail; BOW-FAST
  against the client's stamp and its slack, a technique and a gun left out; a Volley over a storey; a character's
  clocks across a rejoin, and the memory's bounds; a seat that left; a malformed bow; the off hand; a ranger's path,
  served and on its client; a shot over a socket.
- `test/server/gameserver_rounds.test.js` - with no game files: the real and conjured counts, a Volley's rounds and
  its uses, a shaft stuck in a wall and taken back within reach, and the shafts that never stick.
- `test/scenes/gsshots_client.test.js` - the frame the client sends, a technique's once, and the off hand's word;
  the shot to the server and the shaft's blow dropped, and the relay's way with no server; the dungeon's loose, and
  a loose foe's shaft rolled here; a drawn shaft out of its shooter at 60, 144 and 240 Hz; a served shaft landed
  once, and a local one.
- `test/server/gameserver_pcaao.test.js` - a room's import stands PCAAO's hooks, at the switches the online page
  reads.
- `test/server/gameserver_spells.test.js` - the `cast` and `harm` frames' bounds and the key; the book through the
  client's loader and a record's stock spell; a touch on the server's dice through the save chain; each refusal; an
  area's sphere and its wall; a burn's rounds and their end; a room with no effect held, measured; a paralysed foe
  held still; a caster's touch `harm` and its self spell; a spell `hit` refused and a `cast` through the seat; and
  the client with the server live, with it off, and a `harm` frame's spell landing. A seat's missile on the foe in
  line and short of a wall; an area at range's burst on a foe and on a wall; a foe's missile, its one `harm`, a
  miss and its area; the room's cap of missiles, measured; a served foe's missile drawn, and a released missile
  with the server live and off.
- `test/server/gameserver_spellguard.test.js` - the book held and a spell that is no spell dropped; a forged spell's
  cast; a copy's own price and the unsold records; a made spell whose effects share no range, cast; a frame that
  throws; a room worker with such a record; the seat's book and a curse's carried spell; the frames' bounds; the
  caster's own power against its client's; the eye past a wall; a Transfer's `gain`; a reflection sent and landed
  once, from a source the server sees; each round's caster and a drain's kill; a touch on another's body; a
  pacified foe's target, and the game files' folder.
- `test/server/gameserver_ownpowers.test.js` - a record's spells, blows and arrows against its client's, with its
  gear, two paths and skills past 100; the sky the client's alone; First Blood not served; the riders on the server
  and the client's `gain`; a reflection's sources; a record's signature spell's path; and a served foe's puppet.
- `test/server/spellRoom.mjs` - the walled room, the seat and the client's cast engine those two files share.
- `test/server/gameserver_judge.test.js` - the Spell Reflection rolled at its chance, its verdict on the wire and
  in the client's chain, a saved one's end, a recast's chance, a worn item's chance and a rejoin; a flight that
  throws, and the rounds past a throw in the shots; a worn piece with lines that are no lines; the room's cap before
  any cost; a technique's draw; the rounds a shaft may lodge, and arrows taken off a body as rounds; a never-sold
  spell carried; a record's signature spell; and a `gain` after death.
- `tools/mutants/gsjudge.json` - the mutants those tests kill.
- `test/server/gameserver_loot.test.js` - a grant's id; the wire's bounds; the base of every container on the
  server and on a client, each in a process of its own (`test/server/gsLootParity.mjs`), in a Bay dungeon and one
  past the Bay; the terms of a pile and a body, and a body that stands again; each refusal, the sight line, the
  ledger and the verdicts to the claimer alone; each seat's own bonus at its own level, one seat's claim on
  another's and an open from afar; the grant feed's record and the claimer's ids; a joiner's words, a pile's new
  terms and an encounter's body let go; a flyer's body on the floor; a word or a flush that throws; the cost; a
  claim over a socket after the body has stood; and `lb` for a realm character whose read answered or may yet.
- `test/server/gameserver_loottold.test.js` - a seat told every container with the server's list ahead of its
  word, and its bonus beside it; told once, and again at new terms; the flush's bound on rolls, and the words and
  verdicts that wait; a roll that throws; a blow's answer to every seat at once.
- `test/server/gameserver_rise.test.js` - a dead count that rises on its client's word, past the wait and at
  half; the report's `rz`; the page that says it.
- `test/server/gameserver_blowverdict.test.js` - a hit, a miss and a refusal each answered to the seat alone with
  the swing's number; the verdict ahead of the foe's record; a blade's dose spent once from the server's record;
  a hit's critical strike and backstab said, and a miss's not; the `hit`'s `q` and the `blow` frame on the wire,
  with its strike spells' numbers.
- `test/scenes/gsblow.test.js` - a swing at a served foe rolls and plays nothing; the hit and the miss played at
  the verdict; a refused blow, a dose spent, a frame the socket refused, a swing forgotten; the foes this page
  rolls left to the weapon; a shaft's verdict on a layout foe, a surplus puppet and a rest's encounter; a
  verdict's critical strike and backstab on the hit numbers and the HUD line, and its strike spells' numbers first;
  a layout foe the stream names loses the page's mark and fates.
- `test/server/gameserver_shotverdict.test.js` - a shaft's hit and its miss answered by the shot's number, and a
  shaft into a wall not; the server's marks of its game files, the `files` and `gfx` frames, and the seat's log.
- `test/scenes/gsfilecheck.test.js` - a file's mark; the files that differ logged once and told each time.
- `test/scenes/gslootlist.test.js` - a page whose own roll differs shows the server's list and takes by its
  signature; no bonus of its own roll; the `s` rows of a `loot` frame.
- `test/server/gameserver_lootclaims.test.js` - another seat's ids under any relay id; the ledger's bounds and an
  id said twice; the rate; a stack's count left and each grant's own id; `standLootSeat`; a seat with no realm
  character, and one whose read has not answered; the bonus's level held to the room's bounds; a body just placed
  or jumped to a pile, refused until it has stood there.
- `test/server/gameserver_shadow.test.js` - the `in` batch's wire, the walls and the speed, a free or anchored
  batch, a body a jump or its first placement unsettles until it has stood, but not one the bank refused, and
  a held seat's steps inside and past its hold's grace.
- `test/server/gameserver_lootkeep.test.js` - the keeps' bounds and time; a dropped room's next build, its dead on
  time, its terms and takes and its bonus places; a pile emptied before the drop, back at the first sweep past its
  time, and one whose roll throws there; and the keep across a room worker that starts again.
- `test/server/gameserver_memory.test.js` - the rooms' memory: a missing or torn file, a start's hand-out by
  worker, the lines as a dungeon changes, a crash with no drain, a drop, the file written afresh, and a room
  standing on a real worker at the stop.
- `test/server/gameserver_carrymemory.test.js` - the carries over a stop: written, read once and deleted, a torn
  line, a disk that fails, and through two real workers.
- `test/tooling/playtour_memory.test.js` - a fighter across a restart: a dungeon's dead and an emptied pile kept
  until the dungeon resets on time, and in the open country a held foe's wounds and its body's list.
- `test/server/gameserver_lootmarks.test.js` - the marks on the stream; a client at another level that takes them
  and rolls the server's lists, in a Bay dungeon and one past the Bay, and its takes granted; seven piles reached
  from where a client sees them; a foe's kit on the server and on an online page.
- `test/scenes/gsfoemarks.test.js` - `adoptGsMarks` and the foes frame that takes the marks first; the rebuild's
  `keep`, false once the old body died or another took its place.
- `test/scenes/gsfoemarks_race.test.js` - the dungeon's own rebuild: a foe killed while its marked body builds
  keeps its dead body, its corpse and its loot, and a foe left alive takes the new body.
- `test/server/gameserver_marks.test.js` - each kind of mark on the server's foe against the client's copy, both
  ways round the levels; an elite that takes its whole health; each trait's door on a swing, a shaft and a spell, a
  foe's spell unresisted, the ward on the stream and a wrath that turns; the scale held out of a swing and a shaft;
  a kept room and a risen foe that wear their marks; the traits' clock; a refused champion and an unworn elite,
  unsaid; and the loot's refusals in each seat's leave line.
- `tools/mutants/gsmarks.json` - the mutants the marks test kills.
- `test/server/gameserver_lootround.test.js` - a shaft that kills a foe, lodged in its body as a stored piece and
  its take granted; the one rule of both minters; and a body for a death by a spell, a held round, a rider and a
  blade.
- `test/server/gameserver_grantfeed.test.js` - the feed's batches, its signature for its audience, its tries, its
  bound and its copies; the rooms' `onGrant` on this thread and from a worker; and a take in a worker's room, the
  record the service writes.
- `test/server/gsLootSeats.mjs` - what the loot tests share.
- `test/server/gameserver_feel.test.js` - the feel's buckets, where each server measure starts and stops, the
  feel line, a seat's welcome, and the main thread's round trip.
- `test/net/combatfeelmeasures.test.js` - the window, and each player measure's start and stop.
- `test/scenes/combatfeelhost.test.js` - the feel off by default, its two doors, its feeds and its readout.
- `test/systems/partyloot.test.js` - the room's loot on two clients while the server owns it: no terms minted, no
  relay word landed, the claim up the socket, the verdict and the grant's id, nothing given back on a leave, the
  open once a generation and the served bonus. The server's ids, a bonus shown at the next tick by its signature,
  a new welcome's asks, and a seat the server rolls no bonus for.
- `test/net/partyloot_wire.test.js` - with the room's loot over the wire, the lane's ask again after an open the
  server refused, a while on and a few times a generation.
- `tools/mutants/gsloot.json` - the mutants the loot tests kill.

## Open

- **What `refuse` still refuses.** A power's own blow of the player's on a held foe that no blow the server rolled
  set off: the Warden's Nova, a martial path's rider, a revenant's art, and a loot follow-up or Ruhn's Cleave off a
  blow the page resolved. Each is told, and refused under `refuse`. So is a blow or a spell by a foe the
  server does not hold on one it holds: an ally that is also an elite or a champion, a champion with boss
  traits.
- **A foe of the server's own and an ally's spells.** It casts at no ally, and an ally's spell on it is its
  page's own.
- **What a blow the server rolled does not carry.** A technique's rider on a blow that landed (`martialLanded`). The
  page keeps it for its own blows alone.
- **A big boss's room and the sets.** The bridge hears no kill and no hurt for the sets. So the Rampage and No Escape
  count no kill made there. The page's own Riposte, Blood for Blood and Wrath hear no world boss's blow either. The
  Tidemail's Undertow stands at half against the sea serpent.
- **A knelt revenant.** A kneel lists its species as a companion for the rest of the seat's stay, sworn or not.

- **A technique's backstab** is judged at its press on the page and at its blow on the server (`seatSwing`). So a
  foe that turns between the two is struck from behind on one and not on the other.
- **Detection.** The seat's senses leave out a hidden staff member (`playerUnseen`) and a castle's quiet guards
  (`insideDungeonCastle`).
- **A buff the server cannot know.** A mate's Fortify given, or a potion drunk, where the server runs no room counts
  in no later room. A self cast's points are the server's own roll (`selfCast`), so a Fortify with a wide range can
  stand a few points off the page's.
- **A quest foe's Stealth is the page's word.** The server runs no quest foe's brain, so a `sneak` names none. A
  page may send one each game minute with no foe near and count what a sneak past one server foe counts.
- **What the server cannot see of a seat's uses.** The parkour moves and the climb ride free batches. A seat's
  hand is its own word: a page can say sheathed with a weapon drawn, and gain what sheathing first would give.
- **A drawn missile.** A server foe's missile is drawn from its puppet, which trails the server's foe, so the
  drawn one and the server's can part. The `harm` lands when the server's arrives, whatever the drawn one met.
- **A strike's or an item's spell reflected.** Neither names a place in the record's book, so one a foe reflects
  goes back to no one.
- **"Trap active."** A seat's Soul Trap is laid on the server, so its client does not say "Trap active." for a cast
  or a strike. The soul's line comes as the foe falls.
- **Azura's Star at a kill.** The worn Star takes a slain monster's soul with no trap only where its wearer's client
  runs the foe. A server foe's death fills no Star but by a trap.
- **An item from outside the room since the save.** The server lands an item's spell only from a piece the record
  holds or the room granted, so a piece bought, or found outside the room, since the save casts nothing on a
  server foe until the record saves again. A granted piece lasts as the granted rounds do.
- **A trap's spell on the player.** A spell a dungeon's trap readies free on the player (`DaggerfallAction.cs`
  `CastSpell`) names no piece, so it sends no `cast`. A heal or a Spell Reflection in it is the client's alone.
- **An item's uses.** A ready that is cancelled spends a use on the client, but the server's meter counts only a
  release. The meter is only counted and logged.
- **Two bows alike.** A record with two bows of one template and material shoots the first. Its strike spells are
  that bow's, whichever the client drew.
- **A foe's Transfer.** A foe's Transfer spell on a player gives the foe nothing back: the client lands it with no
  door to the server's foe.
- **The sky and Renown.** The Firmament's tree and Renown are kept in the client's modules, not in the record. The
  server reads the sky from the seat's read and lays Renown's health and magicka, its sigils and its sets (The seat's
  sheet).
- **The temple's mercy.** The rank Stendarr's mercy rolls under is the save's `guildMemberships`, which the page
  writes (`PAGE_FIELDS`). No act holds a temple's membership or a rank yet, so the server cannot vouch for it.
- **Items' powers off a blow.** An item's power that answers a blow taken, a kill, a round or a hurt keeps its memory
  on the page alone. Bedrock, the hexes and Dawnward are some. The server allows their guards and gifts from the record
  (`seatGuards.js`, `poolCount.js`). The strike listeners run only on the client's own blows (`formulas.js`).
- **The record's health and magicka.** Orc Rage, the Berserker's Frenzy, Sanguine Tide and Surge read the sheet's
  health and magicka. Those are the record's at its save, not the seat's count.
- **Two memories.** A seat's memory of its paths, such as its Conflux, its Seer marks and its martial windows and
  stacks, is kept on the server, and the client's own on the client. The two never meet, so a stack built on one
  side does not count on the other. An item's and a set's stacks from a blow the server landed count on both, and one
  from the page's own blow on the page alone.
- **A melee blow's terms.** The server rolls a seat's melee blow with no swing's terms, no backstab and no unaware
  foe. So a power at an unaware foe, such as Silent Death or Cheap Shot, never rides a served melee blow.
- **A missile on two bodies.** The `o` flag covers only a touch. A player's missile that meets a body the server
  does not run lands there on the client, and the server's copy flies on and can land on a server foe as well.
- **A Transfer of an attribute.** A player's Transfer of an attribute heals the record's sheet on the server, not
  the player: no `gain` carries it.
- **A served blow's gifts.** The page gives a served blow's gifts at its verdict, and a vampiric blade's heal comes
  back in a `gain`. The Mace of Molag Bal's drain is only credited to the count: the player gets none of it. A
  shaft's technique gives no rider, as the server credits a press from a swing alone.
- **Mentoring.** A cast's level reads mentor mode (`castingLevel`), which no save keeps, so the server casts a
  mentoring player's spells at the record's own level.
- **A curse's spell caught in a room** is cast at its stock price there, not the curse's, until the seat's next
  hello reads the book.
- **What a served cast shows.** A spell the server lands on a foe shows no hit effect or damage number on the
  caster's screen. The foe's health comes in the stream.
- **A touch past a party mate.** The server's touch pick reads only foes, so a player's touch at a party mate can
  also meet a foe behind the mate.
- **A seat with no record** casts nothing on the server, though its client spends and draws.
- **What a foe sees on a player.** A foe's caster reads the effects in the seat's record, not the live ones, so it
  can cast a spell the player already holds.
- **A technique's riders and price.** A martial path's rider on its signature's shaft (`tellTechniqueLanded`)
  runs on no server. The server does not judge a technique's fatigue. A load that clears the client's cooldowns
  does not clear the server's, so a technique the client looses then is refused.
- **A draw of 0.** The server cannot tell a drawn bow's claim of 0 from the instant shot, which claims 0 too.
  Either lands as the instant shot lands, with no draw's bonus and no short draw's cut.
- **Rounds picked up.** The server never sees an arrow conjured since the save, so it logs a shot past the
  record's count and flies it as conjured: it lodges nothing. Rounds off a shelf, a cupboard or a search go into the
  save the home holds at once (`server/src/homeRounds.js`), and so do a bow and rounds a body gave
  (`server/src/homeArrivals.js`). The home asks the seat to read its record again, as after a checkpoint: they
  lodge and train Archery once that read lands. A shot before that read is refused for no bow. A stuck shaft comes back when the seat's body is within
  `ACT_REACH_M` of it, where the page takes it by a press on its pile. The rounds a foe's shaft or a take gave a seat last while the
  room keeps its shot clocks (`SHOT_MEMORY_MS` since it was last heard of), or until its sheet changes.
- **A reflection the server cannot see.** A power puts a Spell Reflection on the client alone.
  Where the server sees none, the client rolls its own and the server refuses its word: the spell turns from the
  player but never strikes the foe. Where the server sees a weaker one, its chance stands.
- **A saved reflection's clock.** A saved Spell Reflection runs from when this worker first saw the record's
  sheet. A seat that joins another worker's room before its record saves again starts its rounds anew there.
- **A saved ward from elsewhere.** A saved Spell Reflection or Comprehend Languages counts only as far as the record
  casts one on itself. A mate's gift from before the door, a piece used up since, or a spell struck from the book
  counts at that cap, or not at all. The player then takes the foe spells, and misses the calm foes, past it, for
  the rounds the entry had left.
- **Which effect reflects.** The server rolls a spell of several effects effect by effect, as DFU does, but the
  client's chain reflects at the first effect that reaches the gate, which can be one before DFU's.
- **A reflected spell on a traited foe.** The server lands a spell a seat reflects as no seat's blow. The foe's ward
  and its curb take their part, but no trait resists it, so a flameproof foe takes the whole of a reflected
  Fireball. The wrath's clock does not start, and a kill names no seat. A client host lands it as its player's
  spell, so there a trait resists it and the kill is the player's.
- **A gift since the save.** A spell lycanthropy or vampirism gives does what a `!` spell does, and the maker cannot
  make it. So the server refuses it until the record's book holds it.
- **A foe the server does not hold.** A shot flies only against the foes the server knows. It passes through a foe
  a player owns that the server does not hold (an ally, a revenant, a stand not yet answered), where the client's
  shaft stops. So it can land on a foe behind it too. A held foe stands on the server where its page last
  reported it, five times a second, so a shaft at one that moves fast can miss there and hit on the page.
- **A dodge's lag.** The hold covers a round trip up to 175 ms. Past that, a seat must leave the mark sooner by
  the rest. A charge's run is judged on the body the server believes as it runs, a round trip behind the seat's
  screen. The trail draws a line between batches 50 ms apart, so a turn inside a batch is judged on that line. The
  room workers hear a seat's lag from the main thread, and no test runs that path end to end.
- **A held landing's look.** The record tells the landing on time, but the foe's swing, a leaper's jump and the
  `harm` come after the hold. So a struck client sees the hit about a hold after its mark landed.
- **A slow pong.** A client that answers pings late is held longer, up to `HOLD_MAX_MS`. A browser answers by
  itself, but another client can buy the cap less its round trip and `HOLD_MARGIN_MS`.
- **Two judges.** The struck client judges its own feet as well. Its dodge cue can show where the server struck,
  and a landing's push or knockdown comes only where both judged a hit.
- **Poise.** A seat's blow on the server's foe fills no poise, so it never breaks a wind-up, and the first blow on
  an overreached foe does not stagger it. An overreached foe still takes more from each blow. A seat's fatigue spell
  that empties a foe does stagger it, and only then does a record carry a stagger (`ws` 1).
- **The sheet a foe strikes.** The roll reads the record, or the sheet of a seat with none: buffs, drains and
  wounds since the last save, and mentor mode, are not in it. The armour that wears is the server's copy, and the
  client's own armour does not wear.
- **The party's toughness.** The server does not stream `n` or apply `partyFoeLoses` to a player's blow. So in a room
  all players share, a foe a party fights is no tougher on the server. In a player's own copy of a dungeon the group's
  size raises the foe's health itself (A group's dungeon).
- **A group's size and a crash.** The sizes live in the characters' carries, which a planned stop writes down and a
  crash does not. After a crash a dungeon starts at the group that stands in it.
- **The hit sound.** The client plays the hit sound for the weapon its own copy of the foe holds.
- **A blow in flight.** A `harm` frame on a socket that closes is lost.
- **A shot in flight at a death.** A shaft or a spell missile a seat loosed before its count called it dead still
  lands, with its strike spell, as it left while the seat stood. What it gives back is not sent.
- **A harm before its shaft.** A foe's `harm` goes as soon as the server's shaft strikes, and the client draws the
  shaft when the foes frame tells it of the loose. A near shaft's hurt can land before its shaft is drawn.
- **The player's other folds.** A seat's roll on the server holds its paths, its weapon mastery, its items, its
  sigils and sets, and the sky. It holds none of the champions' fold of its own blows. A seat with it lands less on
  the server than on its own client.
- **Cover.** The server's walls carry none of the client's cover, so a shaft the client sees stop on a flat can
  still land on the server.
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
- **The spawns' lane.** The relay takes every id in the Bay spawns' lane under the Bay's pixel ids for a spawn's.
  The server finds a MAPS.BSA row first, and none of MAPS.BSA's 44 ids there names a pixel the world stands a
  spawn on. A forged key of a pixel with no spawn has no foes. The abyss's lane holds one MAPS.BSA id, which is
  not a dungeon.
- **A game server without the relay's key.** One started without `GS_PASS_KEY` takes a hello's relay id on the
  client's word, so a hello can name another player's id there, and a token can open more than one seat. The beta
  sets the key.
- **Quest foes.** The server runs no quest foe's brain: its owner's client spawns and steps it, and says when it
  swings. To run one, the server must spawn it from the quest's word, send its kill and injury to the owner's
  quest, and keep it through the owner's save.
- **A spell's effects on a held stand.** The server lands a cast's damage on its copy. The lasting effects a page
  shows on its own foe (a paralysis, a slow) are that page's roll, since the page steps the foe.
- **A refused rest.** The asker's rest breaks once the socket takes its ask, as it does for the relay. If the
  server refuses the ask or finds no spot, the rest broke for nothing, and the server says nothing back.
- **The server's walls.** The server reads a dungeon's models without the client's seam patches (`patchSeams`).
  A spot or a fire by a patched model can differ from a client's.
- **A companion's stand-in.** The server rolls a companion's blow from its species at the record's level, with
  its own kit roll, and lays a sworn revenant's strength on it. It holds none of a crew hand's own kit, a place's
  scale, a mentor's level, a blade's poison, a sworn one's war cry or a wind-up's weight. So a companion can land
  another blow on a server foe than on a client host's.
- **A sworn revenant's record.** Its rank, stars, loyalty and kit are the save's, which the page writes. The server
  holds them to the page's own bounds, and judges no other way how they were earned.
- **A companion's foe.** A server foe a companion strikes turns on the companion's player, since the server holds
  no body for the companion. Its blows come off that player's count.
- **A leech's credit.** The count credits the record's leech on each landing the server makes as the seat's: a
  companion's blow, a spell and a rider among them. The client's leech heals only the player's own blows, so the
  credit is the larger. Each landing's credit is held to life steal's limit for one strike.
- **A companion since the save.** The server reads a seat's companions from its record. A companion taken since
  the last save lands nothing on the server's foes, and neither does any companion of a seat with no record. A held
  revenant that knelt since lands as a plain one of its species until the save holds it. A rank, a star or a weapon
  gained counts once the server reads a save that holds it: at the seat's next hello, or when its home asks for a
  read. A moved pack makes the home ask, and a rank or a star alone does not (`src/net/realm/ownRead.js`).
- **A companion's first blow.** The server builds a companion's stand-in at its first blow, so that blow lands only
  once the build is done.
- **A body that rises.** The server runs no corpse prefab, so a body of its foes never rises, and a spell at the
  body is dropped.
- **Other mods.** For its foes the server installs Daggerfall Enemy Expansion and MUDEX, and PCAAO's formula hooks
  stand through the world's tick at the switches the online page reads. For its loot it installs the page's loot
  hooks, Foraging and the Items mod among them (`lootRolls.js`). Roleplay & Realism's draw rule reaches the server's
  rolls through PCAAO's own copy of its two archery hooks. Its other hooks do not: a weapon material's to-hit
  (`weaponMaterials`), which is on online, bends a client's roll and not the server's (`installRoleplayRealism`).
- **A restart.** A game server that starts again has no keeps, so each dungeon's next build stands every foe and
  mints every pile again. A worker that dies loses what changed in its rooms since their last drop.
- **A search's find.** A `srch:` container stays with the relay's seat, as the server runs no search.
- **A Vampiric heal.** A Vampiric champion on the server heals by half of the roll before its scale. Its
  client's copy heals by half of the scaled blow, but the server's health is the one streamed.
- **A Super dungeon.** The server builds a MAPS.BSA dungeon's roster and a spawn's, Elite ones among them, but
  never a Super one.
- **The other dungeons the port makes.** Sea vaults and isle ruins are the open zone's.
- **The abyss after its build.** The server keeps the aquatic quota at the build alone, where its page's mod turns
  a living foe when a rest's spawn raises it. A swapped foe's gender is drawn again on each side.
- **A practice bout in the undercroft.** The sparring fighter is its page's own loose stand, never asked of the
  server, so its blows and the bout are the page's. The healers' heal is paid in the pit's ring on the page's word,
  so a page that lies is made whole there too.
- **A heal the server cannot see.** A power's heal past what the record gives, a companion's heal and a healer
  with no game server are not told to the server. Nor is an item's heal the cast bank refuses (`CAST_BANK`), such
  as a third use of a heal wand inside a cast's recovery. Their rise is paid only from the credit, so under
  `enforce` a large one is cut.
- **The Firmament.** A star taken or given back in a room counts on the server once the home has read the sky again,
  up to about a minute later, a minute and a half in a big boss's fight. The sky's magicka on a kill and its magicka
  regeneration are only counted.
- **A record that is not the live one.** The powers are read from the record's sheet. Gear swapped since the save, or
  a mentor's scale the record does not hold, can leave an honest claim past the record.
- **Two clocks.** A cooldown or a window is held with `GUARD_CLOCK_SLACK_MS`. A client whose clock strays further
  from the server's can see an honest save, ward or Reprieve refused.
- **Windows taken as open.** A client may claim the juggernaut's, the brawler's, the warden's or the Phantom
  Strike's guard while its window is shut. The claim is held to its share or its chance.
- **Dawnward's charges** are counted on the blows that took health before the guard, so the server may grant a charge
  sooner than the client does.
- **A client's scale.** A blow comes off the count at the server's foe's scale. A client copy scaled lower takes
  less, and under `enforce` the rest is cut.
- **A foe's spell.** Under `GS_FOE_SPELLS=page` the client rolls a foe's spell's landing: its magnitude, the save,
  the resistances and the reflection, on live effects the record does not hold. So its `harm` carries no word,
  and its loss reaches the count only in the client's report. A client that drops it takes nothing from a foe's
  spell. Under `server` the landing is the server's, and a ward it does not see keeps nothing off: the Hierophant's
  Sanctify, a path's rider the page lands on its player (`arcanePowers.js` `selfRider`). A held foe's cast is its
  page's under both.
- **A live maximum.** A maximum raised since the save is held to the record's at the first report after a join. A
  Renown level gained in a room raises the page's maximum there, and the server's only in the next room.
- **A rejoin after a death.** A client that joins again after the server called its death comes back at half its
  maximum in the same room, and skips the respawn's walk.
- **What fills magicka, and fatigue,** are only counted. A rise past what the server sees is logged, not cut,
  and a swing past the count is logged, not refused.
- **The open zone.** The server rolls every base outside the open zone (`wild`, `ring`). Its dungeons lie past the
  Bay, which the server does not build yet. When it does, the server's place must read the zone's ring.
- **A closed socket.** A client that the server judged keeps the room's loot the server's for the visit. While its
  socket is closed, its takes reach no judge and lapse, and the piece goes back in the list.
- **A seat with no realm character.** It gets no bonus, and its client shows none. Its grant has `ci` null. The
  grant feed records only a character's grants, so it drops this one.
- **A read that never answers.** A seat whose record's read is refused, or does not come, gets no bonus while it
  stays.
- **A read refused late.** A seat whose read is still coming is told it gets a bonus (`lb`). Should that read be
  refused, the seat gets none while it stays, and its window shows the client's own roll.
- **A free batch.** A batch the client calls free (a levitation, a climb, a swim stroke) is held to the walls, not
  to the motor. Its pace is its character's top run at the relay's headroom, plus `TIME_SLACK_S` for early frames
  (`shadow.js` `freePaceOf`). It is never less than `FREE_M_PER_S`. The pace is read again when the seat's sheet
  changes, or each `PACE_ASK_MS`. The loot trusts such a batch at once. So a client may cross open ground to a pile at
  that pace. The
  server did not step it, so it does not know whether the body crouched or swam: the walls are judged at a crouched
  body's chest, and a ceiling such a body passes under stops nothing.
- **A take, then a leave.** A take followed by a leave within one round trip loses the piece. The server granted
  it and the service holds its record, but the client's take lapsed, so no pack holds it. The grants' refill does
  not give it back: it is for a piece a save showed before its grant came. A granted piece no save shows is let go
  after `GRANT_LET_GO_S`.
- **A bonus after the open.** An open window never composes again, so a bonus that comes after a window opens
  shows at the next open.
- **The grant's id.** `grantUid` is a hash with no key, so anyone can work out a grant's id. It names a grant and
  proves nothing; the feed's signature is the proof.
- **Past the Bay.** The server lays out the dungeons it finds by their MAPS.BSA map id, the Bay's own data
  (`bayLocationOf`), the world's spawns, the lairs past the Bay, the capitals' castles and Cyrodiil's halls (`madeDungeonOf`). Any other dungeon past the Bay
  gets foes once the server builds it. A building past the Bay has no walls on the server (A building past the
  Bay), so a foe in it can be struck through its page's wall.
