# A character's home

The classic MMO split for a realm character. The account service becomes **the vault**: it keeps sign-in, tokens, the
database and the saves. While a player plays, their character lives in **its home**, a Durable Object in the relay
that holds the save in memory and sends it back to the vault to keep it. Today the page writes its own save and the
account service judges it. With homes, the page tells its home, and the home commits.

The vault and the homes each run behind a switch, and each is off by default. Steps a, b and c are built: the vault's
API, the home that takes a checkpoint and commits in groups, and the page that sends its checkpoints to its home and
borrows the home's lease for its acts. A page goes through its home behind `?charhome=1`, or when the account service
refuses its join with `home`. Where homes run, the homes' door says what may still go around a home.

## The numbers it is built on

At about 1,300 load bots on the beta (`Hosting.md`):

| Measure | Value |
| --- | --- |
| The account service's CPU at peak | 0.3 of a core |
| Its requests | about 150 to 200 a second |
| The account store's ceiling | about 900 heartbeats a second |
| The ping between the dedicated box and the VPS | 1 ms at its lowest, about 18 ms on average under load |

So the vault is not short of speed, and a hop to the VPS costs little. The home buys two things. **Authority:** what
a character holds is what its home holds, not what a page says. **Fewer requests:** many characters' commits go in
one request and one transaction.

Checkpoints are a small part of today's load. The page checkpoints every five minutes (`ONLINE_CHECKPOINT_MS`) and
before each act, about 4 a second at 1,300 players. Most requests come from the page's other clocks: the heartbeat
and its parts, the yards and the board each minute, Renown each minute for a fighter, mail every three minutes
(`tools/loadHarness.mjs` `accountClocks`). The requests fall when step d folds those clocks into the home's socket.

## How it works

### The vault

The vault's routes (`server-account/src/vault.js`, wire in `src/net/realm/vaultWire.js`) answer only a request that
carries `VAULT_KEY`. A service without the key answers 404 on all four.

- **Checkout** `{ tok, id, force? }`: the player's identity token must name that very realm character: `rc` 1 and `ci`
  for one in play, or `ri` for one at rest (`homeCharacterOf`). The mint signs `ri`, beside an `rc` of 0, when the page
  asks `{ character, home: true }` for a living character with no lease. So a character boots again after a `bye`, and
  the world never seats a character the token only lets a home take.
  The vault takes the character as a join takes it (`realm.js` `joinRealm`): a new lease, the next **epoch**, the
  account's other characters let go. It answers `{ id, player, lease, epoch, seq, door, save, summary }`. An account may
  check out 30 times a minute. While another of the account's characters is in its home, it answers 409 `others`
  with their ids and takes nothing, unless the body says `force: true`.
- **Commit** `{ entries }`: up to 64 characters and 16 MiB of saves (`VAULT_GROUP_BYTES_MAX`). Each entry is `{ player,
  id, lease, epoch, seq, save, summary }`, at the vault's sequence plus one. The answers come one an entry, in order:
  `{ id, ok, seq, tradeHeld, locked }` or `{ id, error }`. A bad entry is refused alone, `body` or `too-large`.
- **Release** `{ player, id, lease, epoch }`: the lease given up, if that checkout still holds it.
- **Peek** `{ player, id, lease, epoch }`: the record under that checkout, `{ id, seq, save, summary }`. A death held
  for a Resurrect answers `{ id, seq, dead: true }`.

**The epoch is the fence.** Every join counts `lease_epoch` up (migration 0212), whether a tab's join or a home's
checkout. A commit lands only while its lease and its epoch both still stand. So a tab that joins, a staff rollback,
a seizure or a second checkout leaves an older home's commit refused `stale`, and that home lets the character go.

**The service's last move.** Some writes are the service's own: an act that pays or costs gold, a trade, a seizure,
a sea wreck, and a staff take or rollback. Each sets the record's `svc_seq` to the sequence it wrote (`realm.js`
`prepareRealmRecord`, `realmTrade.js`, `review.js`). A home's commit does not. Such a write keeps the save's stamp
(The stamp, below), so only `svc_seq` says it came after a page's save. The checkout and the peek answer it as `svc`.

**A staff act lets the character go at once.** A staff Hold, Remove, Revoke, Release, purge of copies or Remove gold
clears the record's lease, so the home's next commit is refused, and until then its player plays on with what staff
took. So after such an act on a row that held a lease, the account service signs a `svcmove` order: the account, the
character and the sequence the act wrote (`server-account/src/liveMove.js`). The relay's law door hands it to the
character's home, never the hub (`server/src/staffMove.js`). A home holding that player's character at an older
sequence lets it go: `lost` with `moved`, close 4410, and the page goes to the title screen
(`server/src/homeServiceMove.js`). The next join reads the record as staff left it. Any other order moves nothing.

**A commit is a checkpoint.** `realm.js` splits `checkpointRealm` into its reads (`checkpointReads`), its judgement
and object (`planCheckpoint`) and its settling (`settleCheckpoint`). The tab's checkpoint and the vault's commit both
run them, so the judge, the ledger, the budget, the first save's law, the ban and the freeze stand the same for both.

### The home

**One a character.** The `Character` class (`server/src/characterHome.js`, wire in `src/net/realm/charHome.js`) is
keyed by the realm id. The page opens a socket to `/char/<realm id>` on the relay.

| Frame | From | What it says |
| --- | --- | --- |
| `hello { tok, hv, ca }` | page | The player's identity token, the page's law (`HOME_LAW_V`) and the last numbered change it applied. The home takes each token once. |
| `ready { seq, svc, summary, door }` | home | The save, in parts, the service's last move on the record, and the homes' door. |
| `copy { g, kept }` | page | The boot played the device's copy over the save: the value groups it changes, and `kept` true. The home logs it once a socket. |
| `ck { n, summary, ca }` | page | A checkpoint, in parts, and the last numbered change the page applied. |
| `ckd { n, set, tk }` | home | That checkpoint is kept in the home's storage. `set`, when there is one: the server's fields the home kept against the page, with the home's values (`Server-Character.md`, The save's owners). `tk`: a voucher for each put-in into the Stores the save still marks. |
| `do { n, k, a, m }` | page | An act the server judges: its kind, its arguments (`src/net/realm/actKinds.js`) and the page's mark. |
| `did { n, m, ok, set }` or `did { n, m, ok, why }` | home | The act ran: the server's fields it changed. Or it was refused, and why. It carries the act's mark, and for a money act its id `i` and `own`, the numbered change of its gold. A station's fee carries its voucher, `v`. |
| `own { n, u, d, c, p }` | home | A numbered change: uses, a shift, coin or paper the server moved (`Server-Character.md`, Gold, the bank and the ship). |
| `last { m, n }` | page | Did the home keep act `n` of mark `m`? The home says its `did` again, or `did { why: unkept }`, once a socket an act. It says nothing while the act is still judged or written (`Server-Character.md`, Acts). |
| `saved { seq, held, why, locked }` | home | A commit landed: the judge's hold and the locked pieces. |
| `no { why, n }` | home | A frame or a save refused. `parts`: send that checkpoint again from its first part. `too-large`: past the vault's bound in bytes. `leaving`: the home is letting the character go. |
| `lend { n }` | page | The page asks for the lease to run an act. |
| `lent { n, lease, seq }` | home | What waited is committed. The act runs under this lease and sequence. |
| `acted { n, seq }` | page | The act is over, at the sequence it answered. |
| `back { n, seq }` | home | The home read the record again and holds it at `seq`. |
| `own { on }` | page | The socket asks for the game server's events (`on` true), or stops them. The page asks for none yet. |
| `own { evs }` | home | The game server's events the home just applied to its owned copy (`Server-Character.md`), to each socket that asked. |
| `spawn` | page | Asks for the character's own gathering nodes in sight. |
| `spawns { at, r }` | home | The map pixel the character stands in, and each roll in sight as `[x, y, day, half hour, seed]` (Gathering nodes, below). Sent when the rolls in sight change, and to a `spawn`. |
| `vouch { q, x, y, d, w }` | page | Asks for a voucher for a roll in sight, for a harvest. |
| `vouched { q, v }` or `vouched { q, why }` | home | The voucher, or why not: `hello`, `shape`, `gone` (no such roll in sight) or `key` (no vault key). |
| `lost { why }` | home | A newer checkout, a death or a ban took the character, or `elsewhere`: the player took another character. Close 4410. |
| `bye` | both | The page leaves. The home commits, gives the lease back, says `bye` and closes 1000. |

**The first hello checks out.** The home asks the vault with the hello's token and keeps the lease, the epoch, the
sequence, `svc` and the save. A later hello for the same player takes the same checkout. The newest socket holds the
character: an older one is closed 4409, and nothing it sends counts. A save rides in parts of 256 Ki characters. A
frame may be twice a part and a little more (`HOME_FRAME_MAX`), since a save's quotes are escaped in it. A hello the
vault could not check out yet, or one that met another join, is closed 1013 to try again.

**The home's law.** A hello names the page's law (`hv`). A page older than the home's reads gold its own way, so the
home closes its hello with `reload` and checks nothing out for it. The page reloads to the new build. The law is 2:
a page from before it pays a session, a spell, a service, a journey and a station's fee itself.

**Where the character sits.** The relay tells the home each place room the character sits in or leaves, its world
cell outdoors (the newest one, at most once each 2 seconds a socket), and each fall
the Wild signs, over an internal ask with the vault's key (`server/src/homeSeats.js`). The home keeps the 8 newest
rooms in the owned copy, for the acts with a place, and files a fall's gold with the vault.

**Gathering nodes.** The relay tells the home each map pixel the character stands in on the road, at most once each 2
seconds a socket (`homeSeats.js`). The home rolls that pixel and the 8 around it (`server/src/homeSpawns.js`, its law
`src/net/realm/spawnLaw.js`). A roll stays while its pixel stays in reach, or for a half hour after it was made. A
pixel that comes back into reach after that rolls again. A roll of an earlier UTC day lapses, and a `spawn` rolls
anew at the day's turn. The page sees each roll within 2 pixels. The home writes its ledger to its own storage
(`home:spawns`) at each stand. So a home the relay let sleep wakes with its rolls and its budget, and reads its held
character before it rolls the road's stand.

**A roll's seed and its voucher.** The seed is a signature of the character, the pixel, the day and the half hour,
with a key derived from the vault's. So a page cannot know a roll's nodes before the home makes it, and a home that
forgot its rolls makes the same seeds again in that half hour. New rolls come from a budget of 45 that gets one roll
back each 3 seconds, so a body that leaps the map rolls no faster than a rider. A voucher names the account, the
character, the roll and the second the home signed it, for a roll in sight.

**An act's seat.** Each act with a place names the kind of seat it needs (`SEAT_OF` in `src/net/realm/actKinds.js`).
The home reads it off the rooms it keeps (`actSeatOf` in `server/src/homeSeats.js`). With no room told, the home
answers `again` and the page asks again. A seat of the wrong kind is refused with `seat`. The Item Maker's enchant and
the Spell Maker's spell read the newest seat, as a station's fee does. A building is their place, and a dungeon or a
street is refused. A station in a house, a caravan or a ship's cabin opens them. The relay never seats those rooms,
and a ship at sea rides its world cell, so no seat or a cell means no place. A spell made with no place costs ×1, as
no hall's chapter stands there: the home drops any band or hall the page names (`actArgs` in
`server/src/homeActs.js`).

**A station's fee is the home's own act.** `stationFee` and `stationRefund` (`server/src/stationActs.js`) are money
acts the home works out itself, with no judge (`homeKind`). Under claims `on` a fee is refused where the newest seat
holds no such station: a dungeon, or a street for any station but the joinery's workbench
(`server/src/homeStationSeat.js`). The home places the coin it heard, then takes the
fee from the save it holds: coin first, then the pack's letters, as a numbered change. It takes one fee a work (`w`)
and keeps the 16 newest in the held clock (`held.sv`). A fee asked `own: 1` is 0 where the save's scene cache holds
that station in the character's caravan, a cabin or a deed's house (`ownRoomHoldsStation`). A fee asked with `cv`,
a visited caravan's park key, is also 0 where that caravan's room seats the character and its owner placed that
station there (`caravanHoldsStation`, `server/src/caravanStations.js`).

**A fee's voucher and its refund.** The fee's answer carries a voucher for its work, signed with a key the stations
derive from the vault's key, apart from every other use of it (`src/net/stationLaw.js`). An ask again by its id hears
the same voucher. A refund needs the account service's signed refusal of a work the home took a fee for. It gives
back the coin and paper as they were taken, once.

**A Profession Scroll's read is a craft act.** `profScroll` takes one scroll as the judge's rule says, and the home
signs the read's voucher (`server/src/scrollActs.js`). It refuses a read with no vault key, and a read it took a scroll
for already. It keeps the 16 newest reads in the held clock (`held.ps`), so a read asked again by its id is answered
from what it kept. `profScrollBack` gives the scroll back once, on the account service's signed refusal of that read.
`masteryScroll` is a craft act with no voucher: the judge's rule undoes the mastery, takes the scroll and any levels
back, and the home lands the answer as any craft.

**What a fee costs.** A fee or a refund writes the save's parts, the record and the owned copy once each, and drops
the old parts. It asks no judge and signs or checks one HMAC. It has no vault commit of its own: the commit due within
two seconds carries it with everything else waiting. Nothing runs on the room tick.

**Each checkpoint is kept before it is answered.** The home writes the save to its own storage in parts under a new
generation, then its record, then drops the old parts. A home that wakes from storage, after a crash or a deploy,
commits what it kept under the lease it kept. It keeps a mark while a commit is out, so one cut off counts as a commit
whose answer was lost. A restart closes the sockets with no word, so a home that wakes with none starts its 30-second
wait then. It keeps the tokens it took, as digests, so none is taken twice.

**The server's fields stay the home's.** Before it keeps a checkpoint, the home merges the server's fields of the save
it holds into the page's (`mergeServerFields`). A field the page changed against its rule keeps the home's value, and
`ckd` tells the page. Only an act the game server's judge ran moves those fields (`do`, `did`), but for the two clocks,
the last night and the held clock, which the home runs by its own rules. Each `ckd` and `did` also tells the held waits.

**The home witnesses a put-in into the Stores.** A save marks each put-in not answered yet (`bagTakes`). For a mark its
own save lacks, the home counts what the pack gave up: the units it held and the arrivals it accepted since, less
those put down for others, less those the page's save still holds, chests and wagon with the pack. The count is kept on the held clock (`tk`) until the
save marks the put-in no more, and signed on every `ckd` till then. Units counted so are no more to hand to another
character (`server/src/packTakes.js`; `06-Systems/Materials-Bag.md`, The home signs for loose units).

**The boot.** At a checkout the judge boots the record once, so an older build's record is read as this build writes it. A record the
judge refuses twice, the second time from the server's fields alone, is never played. The home closes the hello 4400
`unbooted` and gives the lease back. Only a judge that is away, too slow or full leaves the record as the vault holds
it. `Server-Character.md` has the owners, the rules, the acts and the judge.

**A page load on a held character.** A player who reloads is back before the home lets go, so no checkout boots the
record. The home has the judge boot it again for that page (`server/src/homeReload.js`), with the uses and the coin
that wait folded in first. So a law that changed while the character was online, such as a made spell's limit, reaches
the record at the next page load. The home writes the save only where the boot moved it. A judge that is away, or that
refuses the record, leaves it as the home holds it: its checkout let it play. A reconnect boots nothing, since its page
plays on with the record it has.

**When it commits.** A checkpoint that changes the level, the gold or any piece's count (`urgentPrintOf`) is due in 2
seconds. So is one where the save's judge (`judge.js` `judgeSave`) finds something new, such as a piece no honest
page mints. Any other change is due in 3 minutes. A piece's wear is left out, so a fight does not make every
checkpoint urgent. A socket that closes leaves the character in its home for 30 seconds, for a reconnect. Past that,
the home commits what waits, then gives the lease back. A `bye` does the same at once. The home looks again in its
queue before it gives the lease back, so a reconnect and a checkpoint in that moment keep the character.

**Another character of the player.** A checkout lets the account's other characters go. So while another of the
player's characters is in its home, the vault answers `others` and takes nothing. The new home asks each of those
homes to let go, over a request only the relay can make. Each commits what waits, tells its page `lost` with
`elsewhere`, and gives its lease back. After at most 10 seconds (`HOME_LETGO_MS`), the new home checks out with
`force`, answered or not: the newest character wins, as with a tab.

**When the vault is away**, the home tries again after 2 seconds, doubling to a minute. A commit whose answer was
lost may have landed. If the next answer is `seq` with the vault one on, that was the home's own write: it takes the
new sequence and sends its newest save after it. Any other `seq` means the record moved under the home, and the
home lets the character go. A refusal no retry clears, such as the first save's law, waits for the page's next
checkpoint.

**An act borrows the lease.** An act that pays or costs gold names the record's lease and sequence (`realm.js`
`prepareRealmRecord`). The page asks its home with `lend`. The home commits what waits, then answers `lent`. Until the
act is over, the home refuses a `ck` with `held`, as the page holds its checkpoints while an act runs. The page runs
the act on its route, as it does today, then says `acted`. The home reads the record again (`peek`) and holds what it
reads, the act's change and `svc` with it. A lease not given back within a minute is taken back the same way.

**Only the home checkpoints.** A checkout marks its lease as a home's (`lease_home`). The account service refuses a
plain checkpoint under that lease with `home`, so a page cannot go around its home. Acts, a death and a wedding still
run under it. A tab's join takes a new lease, and the mark goes with the old one.

**The owned copy.** Beside the save, the home keeps a copy of the save's values that only a server's word moves: the
game server's events, at the relay's door, and what a lent act changed on the record. In each group the relay's
`ownMode` measures, the home logs where a checkpoint differs from the copy. It still commits the page's save. An
event moves the copy in memory, and the home stores it when the game server's feed asks or a group is measured, so a
fight costs about one store a minute. `Server-Character.md` has the copy, the events, the door and the modes.

**The game server reads the save.** When a seat joins a room, the game server asks the home for the character's
record before it asks the vault (`gsRecDoor`, `POST /v1/gs/rec`). The game server's seal names the character. A
player's token reads nothing there. The home answers the save it holds and the save's revision, and leaves the save out when the
game server holds that revision. It answers none while an act is lent or the character goes. It reads outside its
queue, so a checkout or a commit never holds a seat's welcome. `Server-Character.md` has the answers.

### The page

**The switch.** A page opened with `?charhome=1` boots a realm character through its home (`src/scenes/realmHomeHost.js`).
Without it, the boot joins and the page writes its own save. If the account service refuses the join with `home`,
the boot goes through the home after all. `?charhome=0` is the default. The beta's page sets the switch beside its
relay. A page in its home never joins a character a home holds, since a join takes a new lease and fences the home.

**The boot** (`src/systems/realmHome.js` `openHomeBoot`) mints a token for the character's home (`home: true`) and
says `hello` on `/char/<realm id>`. While the character's lease stands, the token names it in play (`rc` 1, `ci` its
id). While none stands, after a `bye` or a home's wait ran out, it names the character at rest (`rc` 0, `ri` its
id). The world refuses that token at its door, so an account still plays one character. The page never joins. The
save in `ready` is read with the device's copy (The device's copy at the boot, below). A copy that plays goes to the
home as the session's first checkpoint. The home's merge judges it as it judges any, so the server's fields stay the
home's.

**The sign-in line.** The home's token is minted through the sign-in line (`mintHomeTokenInLine`), as a sign-in is.
Told `queue`, the page waits the told wait and asks again, which keeps its place. While a boot waits, the loading
screen and the window's title say the player is in line, with their place. A boot's tokens share 5 minutes of waiting in all. With its
hellos and their retries, that fits under the loading screen's 10-minute hold. Past that, the boot says the line's
word and goes back to the title. The load bots boot this way too.

**A hello after the boot** waits up to 5 minutes in line for its own token. After a drop, a hello still in line at
the end tries again after its backoff, so the session never ends in line. A page back from the back-forward cache
that is still in line ends the session with the line's word. The page says hello on one socket at a time: a rejoin
stops a hello from before it that is still in line or still opening its socket. A session that left or ended stops
asking the line.

**The session** (`createHomeSession`) answers every call of the realm session, so the world and its acts do not
change. A checkpoint goes in parts and is answered on `ckd`. A checkpoint with no answer in 15 seconds waits on the
device and goes with the next. So does one whose parts the home lost twice (`parts`: the first time it goes again),
one the home will never take (`too-large`), and one sent while the home lets the character go (`leaving`). `saved`
feeds the trade hold and the locked pieces.

**The idle checkpoint.** A periodic checkpoint of the save the home last kept, but for its clock and its look
(`idleKeyOf`), is answered without a send for up to 10 minutes. Its key is read off the object the save was just
written from, so the text is not parsed (`realmSaves.js` `checkpointKeyOf`). Where the object cannot give the text's
key, such as a toJSON where the key strips a record, the key is read off the text.

**The session's end.** `lost`, close 4410, close 4409 and a hello refused `unbooted` end the session. Any other close is
a drop, 1013 among them: the page says hello again after about a second, doubling to 15. A page back from the
back-forward cache says hello again on a new socket, with a fresh token. If the home closes that hello 1013, the page
tries again as after a drop, from about a second. A page that went into the cache during an act meets this: the home
lets it in once the lend is back. Only once the home lets a hello in does the page claim the device's copy back.

**The leave** waits for an act under way, sends what waits, then `bye`, and nothing after it. A page that is going,
closed or reloaded, waits for nothing. Its page-hide checkpoint goes at once, ahead of the `bye`, so the home merges
it before the `bye` commits. When the home holds that very save already, with nothing waiting, only the `bye` goes.
The device keeps a save that goes, since the browser may cut the send off. With the socket down, nothing goes, and
the copy is marked as missed. The next boot forgets the copy when the home holds it. It plays the copy only when the
home's save is this page's, or is the save the copy was built on, with no service move after the copy. Otherwise it
drops the copy, or sets it aside when it was missed.

**The stamp.** A home's checkpoint does not move the record's sequence, so the sequence cannot say whose save the home
holds. Each checkpoint's save carries `realmCk: "<page mark>.<count>"` as its last field. A hello again must find this
page's stamp, or the stamp it last heard. If not, another page played the character, and the session ends `seq`. A
save with no stamp must stand at the sequence the page last heard, or the one its own act left. A `svc` past both
ends the session `seq` too, under any stamp: the service moved the record after all this page heard.

**The device's copy at the boot** (`realmHome.js` `homeBootSave`) plays when it continues the home's save. Its stamp
names the page that stamped that save, at a higher count. Or it builds on that very save, with the record at the
copy's sequence. A copy's `base` names the save it builds on: the stamp its page last heard, or none for a save no
home stamped. A tab's copy carries the stamp on the save its join read, until a put of the tab lands. A copy at or
under the home's count is one the home holds, and is forgotten. A copy at a sequence under `svc` never plays, whatever
its stamp. Any other copy builds on a save another page replaced. Those are set aside when missed, else dropped, as
at a join (`realmSaves.js` `settleMovedCopy`). A copy that plays keeps the home's server fields.

**The Online door's sweep** (`realmSaves.js` `sweepUnsent`) drops a device's copy whose record moved past its
sequence, as the door lists the account's characters. It leaves two for the next boot: a missed copy, and a copy
built on a home's save (one with a `base`). The list holds no save, and a home's commit does not move the sequence,
so only the boot can tell whose save the record holds.

**The page's acts.** `transact`, `die`, `raise` and `wed` send `lend`, run under the lent lease, and give it back with
`acted`. The home's `back` sets the session's sequence. A lend with no answer in a minute, or one refused `busy` or
`leaving`, is given up as `offline`. The end of a fall held for a Resurrect goes through a lend too, so the home
hears the tombstone. The Roll's read and claim borrow the lease the same way (`npcRollTracker.js` `rollDoorLent`). The home lets no hello in while its lease is lent (close 1013 `lent`). A lend
runs out after a minute, past the home's 30-second wait for a page. So a page that drops during an act finds the
character let go, and its next hello checks the character out again, the act's record with it.

**The acts the server judges.** A mastery, a path, a reset or a swap goes through `doAct` (`src/systems/realmActs.js`).
With no home, its rule runs on the page at once. Through a home, the page asks only what its rule allows. The session
sends what waits as a checkpoint, then `do`, and waits 8 seconds for `did`. While a lend is out, it answers `busy`
and sends nothing. On a yes, the rule runs on the page too, for the fields the page owns, such as a reset's gold.
Then the fields in the answer's `set` are written into the live character (`serverFields.js` `applyServerFields`), as
are those a `ckd` carries. On a no, the player reads the rule's words, the server's `why`, or a short line.

**The load bots** play through homes with `--home 1`, the fleet's default (`tools/loadFleet.mjs`; `tools/loadHarness.mjs`
takes it too). A kept bot boots its character through its home, as a page does. A local stand then gives the relay
`CHAR_HOME`, a throwaway `VAULT_KEY` and `VAULT_URL`, and gives the account service the key. The cheat bots boot a
kept character through its home on `--relay` (`tools/gsCheatBots.mjs`).

### The homes' door

Where homes run (`VAULT_KEY` set), the account service's `HOME_DOOR` says what it does with what goes around a home
(`vault.js` `homeDoorOf`, its words in `vaultWire.js` `HOME_DOOR_MODES`). `refuse`, the default, refuses each and
logs the refusal. `measure` lets each through and logs it. A checkout answers the door, and the home hands it to its
page in `ready`.

- **A tab's join of a character with a save.** Refused with 409 `home`, and the join takes nothing. It is logged
  `homes: <id> join by a tab refused`. Under `measure` it lands, logged `homes: <id> joined by a tab`, with how
  long a home had held the lease when one did.
- **A tab's save past the first.** A plain checkpoint past sequence 1 is refused with `home`, logged
  `homes: <id> save by a tab refused at <seq>`. Under `measure` it lands, logged `homes: <id> saved by a tab at <seq>`.
  The tab keeps the refused save on the device, and the page boots again through the home at once, which plays it
  (`realmHomeHost.js` `reloadThroughHome`). A save the player pressed says why in one line (`realmSaves.js`
  `realmRefusalText`). The tab's session storage marks that boot, which says the same line once the world stands.
  A page that is leaving, to the title or closed, does not boot again: its copy waits for the character's next boot.
- **A put-in the home did not sign for.** Goods the service never counted go into the Stores on the home's voucher
  alone. Without it they are refused, logged `homes: <id> put-in of <n> <material> refused, <m> proved`. Under
  `measure` they land, logged `homes: <id> put in <n> <material>, <m> proved`.

A device's copy goes through the home, not around it. Under either mode, a copy that continues the home's save
plays, as the session's first checkpoint. The page names the value groups it changes (`ownedFields.js`
`ownGroupsApart`) in a `copy` frame, and the home logs `own: <id> device copy played`, with the groups.

A new character's first join and first save still pass, and so does every commit of a home. The digest
(`tools/ownDigest.mjs`) reads the door's lines from the relay's journal and the account service's.

### Group commit

A **vault line** (`VaultLine`) gathers commits for one second, then sends them as one request. A relay runs 16 lines,
and a character's line is fixed by its id (`lineOf`). The vault reads every entry's rows in one batch and writes every
entry in one more: one transaction for the group. If one entry's guard refuses the group's batch, as when a tab
joined between the read and the write, each entry lands alone and only that one is refused. A group's bytes are its
entries as JSON, the way the line sends them. A character's later commit waits for its earlier one's answer, so its
commits land in order.

**A group fits one request.** The vault plans its entries in waves of at most 8 entries and 4 MiB, and counts each
statement as the cron counts them. Past 600 statements (`VAULT_STATEMENTS_MAX`), the entries left answer `busy` and
go in the next group, so a group stays inside D1's bound for one request. An entry whose plan or write failed while
its record stood answers `server`, and its object is dropped. Both are retried, never lost.

### On our boxes

The relay has three namespaces: `ROOMS`, `CHARACTERS` and `VAULT_LINES` (`infra/relay/relayConfig.mjs`). A process
owns the objects of each whose id hashes to it, and a peer's door names the namespace (`x-dfo-room-ns`). A change of
the count re-lays every namespace the state holds, rooms and homes alike (`relayMigrate.mjs --to <state> --procs <n>`).
A home left at its old process would wake there under a checkout the new owner replaced, and lose what it kept.

### The switches

- The relay: `CHAR_HOME = "on"` and the `VAULT_KEY` secret. Off, `/char/` answers 404. It reaches the vault through
  its `ACCOUNTS` binding, or `VAULT_URL` where it has none.
- The account service: the same `VAULT_KEY` secret, and `IDENTITY_PUBLIC_KEY` to verify a checkout's token.
  `HOME_DOOR` sets the homes' door, `refuse` unless it says `measure`. The beta's comes from `vault-stack.sh`.
- The page: `?charhome=1` on its address boots through the home first. Without it, the page goes to its home when
  the service refuses its join with `home`.
- The door for the game server's events: `GS_GRANT_PUBLIC_KEY` and `GS_GRANT_AUDIENCE` on the relay. Without them
  it answers `gs-closed`. The relay setting `ownMode` puts groups in `measure` (`Server-Character.md`).

## The steps

| Step | What | State |
| --- | --- | --- |
| a | The vault's API: checkout, commit, release, the lease and its epoch | built |
| b | The home: it takes the checkpoint, keeps it and commits in groups | built |
| c | The page sends its checkpoint to its home and stops writing its own save | built: behind `?charhome=1`, or when the homes' door refuses a join |
| d | The heartbeat, yards, board, mail and Renown clocks ride the home's socket, answered from caches on the box | later |
| e | The vault moves to the VPS, behind WireGuard | later |

**Step c** moves the page's checkpoint and its acts to the home. An act borrows the home's lease, as above, and runs
on the route it runs on today. The home runs the save's judge only to hasten a commit. It refuses nothing: the vault
judges every commit, and a finding holds trade there. The ledger and the budget stay with the vault, which holds their
rows.

## Open

- Under the door's `measure`, a page opened without `?charhome=1` joins its character, and the join fences any home
  that holds it. That join plays a device copy at the record's sequence, so a home page's copy can play over what its
  home committed since.
- The hand-off's mark rides the tab's session storage. Where that storage is blocked, the boot after a hand-off says
  the restore's line, as though the player had left.
- The page does not read `door` in `ready`. The home still logs `set aside` for a `copy` with `kept` false, which only
  older cached pages send.
- A home's save that does not parse ends the boot with no save, and the device's copy waits. The vault and the home
  take only saves that parse.
- A page that is going sends no act that waits. A `do` already sent still runs, and the page applies nothing before
  `did`.
- A copy kept while the page's own act had not come back carries the sequence before the act. That act moved `svc`
  past it, so the next boot drops the copy, or sets it aside when missed.
- A home's `ready` carries no `origin`, so a boot through a home does not give a customs character's kept pieces
  back (`realmCustoms.js` `reclaimFromDevice`).
- A commit carries no session. Signing out everywhere or a new password stops a tab's saves, but a home keeps
  committing until a join takes the character. A ban or a freeze still stops it.
- A tab's join still lets the account's other characters go without asking their homes, and what those homes had
  not sent is lost. Under `refuse`, only a new character's first join does. A page in its home never joins as a tab.
- A home's storage is one more copy of the save. A box lost before a commit loses up to 2 seconds of gold and items,
  and up to 3 minutes of the rest.
- The address rate limit counts every route from one address. The box's internal site names no address for the
  relay's and the game server's calls (`realm-stack.sh`), as Cloudflare's bindings named none, so no one address
  limit counts every home's commit together.
- Saves go plain between the home and the vault. Packing them comes with step e, when the hop leaves the box.
