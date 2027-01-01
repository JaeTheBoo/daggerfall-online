# The server's character

Where the server decides what a realm character holds. Each field of a realm save has an **owner**. The server's
fields move only by an act the game server's judge ran or by the home's own rule, and a checkpoint keeps the home's
values of them. Today they are the character's makeup (race, class, reflexes, biography, masteries and
specialisations), its level, attributes and maximum health, its spellbook, its five motion skills, its two clocks,
its last night, its held clock, its bank, deeds and ship, and its imprints from before they were gems. The fields of the systems not under the server yet still take the page's word, in a list that only
shrinks.

A character's home (`Character-Home.md`) also keeps an **owned copy** of its save's values beside the save. Only what
a server saw moves the copy: the game server's events, and the acts the vault ran under the home's lease. Each value
group runs in a **mode**. Under `page` the home commits the page's values as they come. Under `measure` it commits the
same values, and logs where they differ from the copy.

Daggerfall Unity has no server: the player's own entity tallies its skill uses (`PlayerEntity.TallySkill`) and
writes its own save. Here the game server counts the uses it sees by the page's own rules, and the home keeps the
count. That is a departure the multiplayer game needs, and every rule it counts by is the page's.

## The save's owners

`src/net/realm/saveOwners.js` places each top-level field of a realm save. It holds no game rule.

| Owner | Fields | At a checkpoint |
| --- | --- | --- |
| `client` | where the character stands and looks, what it has seen, its settings (`CLIENT_FIELDS`) | The page's value is kept. |
| `server` | the makeup and its markers, the level, the clocks and the night (`SERVER_FIELDS`), and any field in no list | The home's value stands, unless the field's rule lets the page's in. |
| `page` | the systems not under the server yet (`PAGE_FIELDS`) | The page's value is kept. The list only shrinks (`tools/serverFieldsBaseline.json`). |

**A server field's rule.** `act`: race, race id, class index, career, reflexes, the six biography modifiers,
`masteredSkills`, `arcanePath` and `martialPath`, the level's fields (`level`, `stats`, `maxHealth`, the two
level-up skill sums, `levelingSystem`, `levelProgress` and `levelRollUp`), `lastMadeIndex`, the index the spell
maker gave last, `swappedFrom`, the lists a skill swap gave up, and the bank's, the deeds' and the ship's fields
(Gold, the bank and the ship), and the imprints held (`imprintCharges`). Only an act or the boot moves them. `once`:
`characterId`, `legacyChoice`, `pathPrompted` and `martialPrompted`. The page may set one that is unset, and never
clear it. `rises`: the five gift markers and `oghmaRead`. The page may raise one, as a whole number,
and never lower it. A field the server holds no value for takes an empty value from the page: null, false, an empty
list or record.

**The clocks.** `clock`: `classicMinutes`, the character's clock, and `worldMinutes`, the world's minute the save left
at. The home runs this rule alone, with no judge. A sane clock is a number from 0 to under 2^31, as an offline copy's
(`saneSaveClock`). The home floors a sane clock to its whole minute and keeps it without a word, since a host that
saves a fraction is no cheat. A clock below the home's keeps the home's minute, and the page is told. `worldMinutes`
never passes the realm's minute at the checkpoint (`sharedClassicMinutes`): past it, the home writes the realm's
minute and tells the page. The character's clock has no ceiling yet, so journeys, sentences, quests and cures still
move it on the page's word. The page moves a told clock only forward, and a told world minute is the lowest its next
saves stamp (`src/systems/serverFields.js`).

The page did not live the minutes a told clock moves, so their magic rounds run shielded, as a fast travel's do
(`syntheticTimeIncrease`). Effects still age over them, but the sun and holy ground burn nothing in them.

**The held clock.** `held` is an `act` field that only the home writes (`src/net/realm/heldClock.js`). It counts
game minutes the server vouches for: 12 for each real minute the home holds the character on a live socket, and
during the 30 seconds it waits after a socket drops. Each night the home takes adds 480. Its marks say where the last
night and training read it, and `ts` counts the sessions it judged. A checkout that finds none starts
one at 0, the home's commits carry it to the next checkout, and the boot leaves it. A newborn carries none. The home
keeps its own against any the page sends, and tells the page.

**When it counts.** The home counts held time at the hello, at each checkpoint, at a bye and when a socket closes,
but none from before a restart. A let-go commits the count into a save a page stamped. A save no page stamped stays
as it stands: the page's next hello finds such a save by its sequence (`Character-Home.md`, The stamp).

**A night.** `night`: `restNightAt`, the end of the last night slept on the character's clock (`stampNight`). The
home takes a later stamp, no later than the character's clock, once 600 live seconds have passed on the held clock
since the last night it took. Each night it takes adds 480 held minutes. A rest broken after its first hour stamps a
night too, and the home cannot tell it from a whole one, so it adds 480 as well. Otherwise the home keeps its own
stamp and tells the page, and takes the page's at a later checkpoint once the wait is over.

**The held waits.** With `ready` and each `ckd` and `did` the home tells `w`: the real seconds of live play before the
held clock opens a night or training. A wait left out is open, and a socket that has not said hello hears
none. The page counts them down between answers (`src/systems/heldWaits.js`). It sleeps a night only when one is due
and the night's wait is over, and a told `restNightAt` that would open a night again is not set
(`06-Systems/Rest-Arc.md`).

**The book is the page's to trim.** `spells` has the rule `book`. The page may take spells out of the book and move
the rest: at a checkpoint each entry must be one of the home's, in any order (`bookWithin`). So a delete, a swap and a
sort pass. A spell added, changed or written twice is an act's work, and the home keeps its own book and says so.

**The rooms only end.** `rentedRooms` has the rule `falls`. At a checkpoint the page's list stands when each room is a
different one of the home's: the same room in every part but its end and its nights, ending no later, with no more
nights (`fallsWithin`). A sweep, a night slept and a room let go pass. A room added, moved or lengthened is the room
act's work, and the home keeps its own list and says so. A room from before the night count may say up to 350 nights.

**The level's latches are the page's.** `readyToLevelUp`, `pendingLevel` and `pendingBonusPool` grant nothing. The
judge works the owed level out from the skill sums on every act, so a latch the page sets asks for nothing.

**A field in no list is the server's.** The merge drops a field the page adds that no list names, and keeps one the home
holds that the page left out. A field the page leaves out is one its build never writes, so it is not said as a cheat.
Two tests walk the fields a checkpoint carries: those `src/systems/save/save.js` writes, the spoils the pack holds
(`realmHeld`) and the page's stamp. They fail on one in no list (`test/net/saveowners.test.js`). The career carries two
mirrors of the paths, for an older build that drops a path key it never knew. The save writes them from its own fields
(`careerWithMirrors`), and so does the home after a merge, so a mirror is never the page's word.

## The skills the server keeps

**The slots.** `skills`, `skillUses` and `skillProgress` have an owner for each of their 35 slots (`SLOT_FIELDS`).
Jumping, Stealth, Swimming, Climbing and Running (`SERVER_SKILL_SLOTS`) are the server's, and the other thirty slots
are the page's. A checkpoint keeps the home's value, uses and progress of a server slot. Their uses move only by the
game server's events, an act, or the page's practice taken within its pace. `lastSkillCheckTime` and
`timeOfLastSkillTraining` are `act` fields, which the raise and a session write. `practice`, the page's count of each
skill's uses while it plays through its home, and `lessons`, the quest lessons it owes, are the page's
(`CLIENT_FIELDS`). So is `minMetalToHit`, since
the game server takes the metal a blow needs from the record's curse (`curseMetal`). `PAGE_FIELDS` holds 58.

**Every slot the server's.** Under `ownMode` `skills:server` all 35 slots are the server's (`holdAllSkills`,
`server/src/homeSkills.js`). `SERVER_SKILL_SLOTS` is a live list that the merge, the home's folds and the page's writes
all read. The game server's uses of every skill fold into the save, and so do the referees' credits, as the copy
weighed them. A checkpoint keeps the home's value, uses and progress of each slot, so a skill the page writes never
stands, and a level is owed only on the server's skills (`heldSum` reads the save the home holds). Each answer says it
(`ss`: the ready, each `ckd` and `did`). The page then tallies no skill it does not practise for its home
(`serverCounts`): it shows what the home tells it.

**The page's own skills, measured.** Under `ownMode` `skills:measure` the home measures the thirty page skills
against paces of their own at each checkpoint (`src/net/realm/skillPace.js`, `server/src/homeSkillPace.js`). It
keeps the page's word and logs a `skills:` line: each skill whose practice rose, the held seconds since the last
checkpoint, and what a pace would hold back. Thirteen skills have a pace. A weapon skill, Archery and Critical
Strike take a pair's swing floor each, 0.2 s (`SWING_PAIR_FLOOR_S`). A school takes a third of a cast's
0.35 s, since a spell holds three effects. Each lane has room for the held time since the last checkpoint and a bank
of 27 uses (`HOME_SWING_BANK`). A pupil goes at its factor. The other seventeen have no timer in play: a talk window
opened again, a trade confirmed, a foe met, a bandage used. Their counts are only logged. The held clock keeps the
record (`sp`).

**The acts the home judges.** Under `skills:server` the home gives the uses of acts it judges itself
(`server/src/homeSkills.js`). A night it takes on the held clock earns Medical once for each of its eight hours, as
DFU's rest window tallies a rested hour (`nightUses`). A buy it prices earns Mercantile once, in the pack frame that
took the pieces (`boughtUses`). A sale earns it once in the pack frame the home paid it in (`soldUses`), or, where
the home pays a sale by its claim, once for that claim (`saleUses`). These go to the page as numbered
changes, as the game server's uses do (`judgedCredit`). A realism kit's bandage used goes in a pack frame, an offer
marked `used`: the home lets it go for nowhere and gives Medical once for each it held (`bandageUsed`). With claims
`off` none of these reaches the home, so none earns.

**The acts the page sees the other side of.** In a room the game server runs, the page sends a `deed` frame
(`src/net/gsDeedLaw.js`, `game-server/src/seatDeeds.js`). A pocket waits for the server's roll: the chance on the
record's Pickpocket and level, as `PlayerActivate.Pickpocket` rolls it, then DFU's gold or nothing. The page shows
that roll, and nothing when none comes (`src/systems/deedDoor.js`). The coin goes to the character's home as the
rooms' loot does, and the page adds none. Where the server counts every skill, the home pays a `pick` gold claim
nothing under claims `on` (`picksUnjudged`). A held class foe's purse
is the server's whole: the foe, its reach and its level.

**A person's pocket.** The server holds no townsfolk, so the person is the page's word. A person is tried once a room.
Each character also has an allowance of people (`PERSON_POCKETS`, kept as `Server-Combat.md` "An allowance" says),
which comes back one at a time. Past it a pocket is refused as no attempt: no use, no roll and no coin. It is counted
as `cheat.pockets`. A thief who works through a town stays inside it.

**A pocket the home rolls.** Under `skills:server` the page rolls no pocket of its own. Where the game server rolls
none (its socket not open, a room it does not run, a foe it does not hold), the page sends the home a `pocket` frame:
its mark for the person or the foe, and a foe's level (`src/net/realm/pocketLaw.js`, `server/src/homePocket.js`). The
home tallies Pickpocket, rolls on the save's Pickpocket and level as `PlayerActivate.Pickpocket` does, and pays the
coin into the copy. A person's failed pocket is Pickpocketing where the home holds the law. A mark is tried once
while the home holds the character. The page shows the answer, and nothing when none comes (`src/systems/pocketHome.js`).

A question's tone counts Etiquette or Streetwise once a tone
a conversation, a Not Guilty plea once a court, and a front door's lock Lockpicking once a door, with its snapped
picks. A door must be one the game's files hold in that street (`game-server/src/frontDoors.js`). The person, the
conversation and the court are the page's word, as a `sneak` frame's foe is: talk and a plea count once a mark.

**A held foe's meeting.** A held foe's brain is its page's, so only the page sees it first detect the player. Under
`skills:server` the page sends a `deed` `tg` naming the foe and rolls nothing itself (`src/systems/tongueDoor.js`).
The game server rolls the foe's language check on its own dice and the record's skill, once a body and character, as
it rolls a meeting with its own foes (`heldTongue`, `seatSenses.js heldMeet`). A foe talked down stands calm on the
server too, so its swing clock stops. The answer carries the roll, and the page shows it: the foe calmed and the HUD's
line, or nothing. A meeting told again, of a foe out of a foe's sight (about 110 m), of a foe the server senses itself
(a dungeon's layout foe), or of no foe, is no roll. Under the five the page rolls as before.

**Thefts the stock judges.** Under `skills:server` a theft at a counter or from a stranger's cupboard goes to the
home as a `steal` frame (`src/net/realm/theftLaw.js`, `server/src/homeTheft.js`). The stock judges it on the
character's own copy of each list (`game-server/src/stockTheft.js`), with the shop's quality that day and the saved
Pickpocket. A counter's basket must still stand on the copy: the stock rolls `shopliftAttempt`, and an unseen thief
gets the pieces for nothing, each let in once by the next pack frame. A cupboard's theft is the pieces its copy gave
up that no theft was judged of, rolled by `privatePropertyTheft`. Pickpocket comes as DFU tallies it: every counter
attempt, and an unseen cupboard theft. The windows act out the answer (`src/systems/stockTheft.js`). The lot leaves
the basket while it waits, so a window shut meanwhile still moves it: into the pack unseen, back on the shelf
caught or with no answer.

**What the server does not see yet.** Under `skills:server` a use only the page sees counts nothing. A collapse
trains Medical only under `GS_VITALS=all` (Server-Combat's "The collapse"). A plain watchman is a held foe,
so his blows, a dodge of his and his first meeting (`tg`) are the server's. One met before his page hears that hold,
or one the server refused, stays the page's. In a duel, the Wild Zone and the arena the referees credit a weapon's
blow and its Critical Strike alone. A gate's and a breach's blows on a player are judged on the player's machine and
earn no Dodging. So is every use outside a room the game server runs. A cargo's trade at an exchange trains no
Mercantile on the page either. `skills:measure` logs where the page's count and the server's part, and keeps the
page's.

**Renown.** Under `skills:server` the home also tells the vault, under the checkout it holds, each kill the game
server credited its character with: the foe's level and the party it paid for, `p` (`renownKills`,
`VAULT_RENOWN_PATH`). A seat whose blow struck the foe within 30 seconds but did not fell it is told the kill too
(`as`), as each page pays all who fought it (`tellAssists`). The party is the seat and each partymate the relay names
who struck the foe then (`partyOfKill`). The account service, when its own `OWN_MODE` says `skills:server`, prices
each kill with `renownKillXp` and `renownPartyXp` against its track's Renown, with no report's or hour's bound. A
grown pack's foe pays a share, in thousandths (`ps`, told as `s`). The cap and the telling's id stand
(`server-account/src/renownServed.js`). The page's `/v1/renown/xp` then only answers the track (`served`). Both
settings must say it.

**A quest's Renown.** A quest won (`quest { k: 'end', ok: 1 }`) whose steps the game server saw
(`questStepsSeen`) is told to the vault with the character's level (`qs`, `renownQuest`). The account service prices
it as the page prices a quest done (`renownQuestXp`). A quest never taken, one ended before its steps were seen, and
an end told again pay nothing: the end closes the take. A quest's guild regard is the judge's where the server holds
the guilds (`questStanding`); any other faction a quest moves is still the page's word.

**Raids, serpents and the war guild.** Each kill names the region its room stands in, `rg`
(`game-server/src/killRegion.js`): a cell's by the map at its middle, a place's by its row or its key. The home tells
the vault each kill's region (`g`), and the account service keeps the Renown it credited there for the character's
war guild, where that guild pledged a seat in the region (`creditRenown`). A raid's Renown is paid on its receipt.
Under `skills:server` a realm character is paid it only where the receipt carries `v`: the game server saw that
account strike one of the raid's party (`raidStrikeSeen`). So it needs `eventKills` at `log` or `server`; under
`page` no raid pays Renown. A serpent's receipt is the relay's own record of its fight, and pays as before.

**Whose receipt.** The page takes a receipt for a staff event's where its claims name an event's id, a text
(`staffEventSpoils.js` `staffClaims`), and for a raid's otherwise. A raid's receipt that carries `v` is still the
raid's, and goes to the raid's claim (`raidHost.js` `onRaidReceipt`).

**Numbered changes.** What the home does to a server slot goes to the page as a numbered change: `own { n, u }` for
uses the game server saw, `own { n, d }` for a shift (`src/net/realm/homeChange.js`). The page applies each once and
in order, by the tally's own rule, and its save says the last it applied (`held.tn`, `held.tl`). A page back on a new
socket hears each change after that one again, or is told to skip when the home keeps it no more. An act's uses go as
a shift on the save as it then stands, so uses heard while the judge ran stand too. Where the page's uses of a server
slot differ from the home's at a checkpoint, the difference is told back as a change of its own.

**Practice and its pace** (`src/net/realm/practicePace.js`, `src/systems/practiceDoor.js`). Through a home, each use
the page tallies of a motion skill also counts in `practice`, a count that never falls. At a checkpoint the home takes
the rise since its last take, as far as each skill's timer allows, and the rest waits for time of its own. The
timers are a run's quarter second, a swim's and a Stealth check's game minute, a climb's slip check, and a jump's air
time. A body runs, swims or climbs one at a time, and a run may jump. Stealth runs beside them, and past 100 a
mastered Stealth takes the spam counter's law. The pace is the rule's own timer: an honest page reaches it and never
passes it.

**The room.** Each skill's lane may spend the held time since the last checkpoint the home took, and the skill's own
bank: a jump's two, two uses of a mastered run, swim or climb (`MOVE_CREDIT_CAP`), and a mastered Stealth's free six
(the spam counter's own cap). Each checkpoint moves every lane up to its time, so held time no claim spent is gone,
and idle play banks nothing. A record the pace never saw starts at the checkout, with no room. The game server's uses
spend the same lanes when they fold, held to the time held, so a run in water starves no other lane. A raise and a
mastery spend the lane of each skill they reset.

**In a served room** the game server counts Running, Swimming, Jumping and Stealth, so there the page tallies none of
them, save the motion of a batch it sends free. The game server never steps such a batch, as under a buff it does not
model (`src/scenes/gsShadowHost.js` `unmodelled`). The page claims that run, swim and jump within each skill's pace,
as outside served rooms. Stealth there is the server's alone: a foe the page runs, as a quest's, sends its check up
as a `sneak` frame (`Server-Combat.md`). The climb is not served, so its claims go on. A seat puts no claim off.

**The raise, a session and a lesson are acts** (`src/systems/skillActs.js`). `raise` runs DFU's pass (`raiseSkills`)
on the save's own clock, with no wait: DFU's six hours since the last check hold offline only (`advancement.js`
`raiseGateHolds`). It is refused before creation's end and under the virtue rules, and never spends a level. `train { g, k, f, x }` asks hall `g` for skill `k` at band `f`. It is refused for a skill the
hall does not teach, a guild's hall for a stranger, a skill past training's cap, within twelve hours, and in a
building that is not the hall's (A paid session). `lesson { k }` is
a quest's lesson: a session's uses with no hall and no cap. Each waits for the page's checkpoint to land (`landed`),
and the page writes the answer before it shows anything (`SET_FIRST`).

**The held gates.** Before the judge, the home asks the held clock. A session and a lesson share training's gate, 720
minutes since the last. A raise has no gate. A kept session or lesson stamps training's mark, adds 180 minutes for its
three hours, and counts one more session (`ts`). A gate that is shut answers `soon`, with the waits. A kept journey
moves training's mark on by its minutes, so the gate counts live time and nights alone. A session's and a lesson's roll is seeded by the home: an HMAC of the
act, the character and `ts` under the vault's key (`server/src/homeActs.js` `seededArgs`), written over any seed the
page sends. So waiting, moving a clock or practising rolls nothing again.

**A loiter.** A page tells the home the whole hours a loiter passed (`loiter { h }`, `server/src/homeLoiter.js`),
one to twelve. They pass on the held clock (`heldLoitered`), so training's gate counts them, as DFU's clock does; the night's wait is live time, which no loiter moves. A loiter takes real seconds to play, so one told sooner after the
last than its hours could have run answers `soon` and moves nothing (`loiterHeldOpen`). The answer tells the
waits anew. Online the page shows Skills ready whenever a skill has earned its rise, and the Stats page's line says
the same (`src/systems/advancement.js` `countReadyToImprove`).

**A paid session** is a money act. The judge prices it as the hall's window does: DFU's 100 a level for a member and
400 for a stranger, times the chapter's band, or Refined Training's cost when the room's rules hold it. `x` asks the
mod's intensive session: five times the cost and the level's due, offered only more than four points below the cap.
It adds four points to the skill's permanent value. The seat must be an interior whose building is the hall's
faction, or a temple for a divine. Where the game's files name the building's type but not its guild, a guild hall or
a temple takes the page's word for its hall (Departures). The band must be the chapter sheet's (`Chapters-Arc.md`). The gold comes from the
save, coin first, as the home's change.

**Owed uses.** A held clock may hold uses a raise still owes (`held.ro`). The next raise kept first runs a pass on
those uses, or fewer where a skill holds fewer now, then its own pass on the uses since (`skillActs.js` `owedPass`),
and the clock lets them go (`heldRaised`). The home writes `ro` over any the page sends (`homeActs.js` `actArgs`).

**On the page.** A rest's end or a journey's arrival asks the raise (`src/systems/raiseAct.js`). The page shows what
the answer moved in the pass's order: each raise, a milestone past 100 or a primary's mastery on 100, then the
level-up. A refusal is silent, and an ask the realm did not keep is asked once more. A hall's window says it is asking
the realm until the answer comes. On a yes the page spends the fatigue and the three hours, and an intensive session's four days more on its own
clock. The gold it shows is the home's change. A told wait
answers "too soon" before a price. A quest's lesson is owed in the save while the gate is shut, and asked once it
opens (`src/systems/trainAct.js`).

**The level the realm trusts** (`server-account/src/verdict.js` `trustedLevel`) rises at most one level each 300
seconds of play. Where homes run, only a home's commit moves it, and a tab's save around the home leaves it as it
stands. Where no home runs, the tab is the only writer, and its save moves it.

## A newborn

A character's first save passes the first save's law (`server-account/src/realm.js` `firstSaveRefusal`) before the
vault keeps it. It names its own character: its `characterId` is its row's id, which seeds the level roll. Its makeup
must be what creation makes (`src/net/realm/birthMakeup.js`), and so must its class, its attributes, its maximum
health and its leveling (`src/net/realm/birthClass.js` `birthClassRefusal`):
- A stock class equals its row in `src/net/realm/stockClassTable.js`. `tools/stockClassTable.mjs` writes that table
  from the game's class files, and only the numbers enter the repo.
- A custom class is built again from its picks with the creator's own functions, and must come out the same.
- Each attribute is one that creation's rolls and points can reach. Maximum health is 25 plus the class's hit points
  a level. Leveling is classic, with nothing banked.
- A Legacy heir may carry its blood and the class its realm parent kept. A founder, and a member no realm parent
  bore, get the plain law.
- Each skill is one creation's rolls give (`birthMakeup.js` `birthSkillsRefusal`). A skill outside the class is 3 to
  6. A class skill is at least its group's floor of 28, 18 or 13 and rolls up to 3 over it, and each group's pool of 6
  goes on any of its skills. An heir may carry up to 3 more on each of its realm parent's primary and major skills, now
  or in lists a swap gave up.
- The skill check was stamped at creation, at most six hours back, and so was a training mark. There is no progress
  past 100. The motion skills' uses are at most their pace since the check, and the page's own are whole counts within
  the tally's clamp.

Every character the creator makes passes, and a refused newborn gets `realm-birth`.

**Customs is closed.** No offline character crosses into the realm (Mac). The customs door answers `customs-closed`,
and a first save under a customs row is refused. Players come over from the live server at the cutover, and a
character whose numbers creation and levels could not give starts over.

## Acts

The page asks the home `do { n, k, a, m }`, and the game server's judge runs the act's rule on the save the home
holds (`src/net/realm/actKinds.js`). The rules are the page's own (`src/systems/realmActRules.js`), so the page and
the judge cannot disagree on what an act does. `m` is the page's mark, 16 hex digits made at each boot: a page's act
numbers start again with it.

| Act | Arguments | Server fields it moves | Rule |
| --- | --- | --- | --- |
| `master` | `id`, a skill's slot | `masteredSkills`, and the slot's uses, which it drops | `masterSkill` |
| `arcanePath` | `id`, a path's id | `arcanePath` | `choosePath` |
| `martialPath` | `id`, a path's id | `martialPath` | `chooseMartialPath` |
| `specReset` | `family`, `arcane` or `martial` | both paths and both prompts | `resetSpec` |
| `skillSwap` | `out`, `inn`, two skill slots | `career`, both level-up sums and `swappedFrom` | `swapSkill` |
| `levelUp` | `s`, eight attribute points from 0 to 5, and `to`, the level asked for | `level`, `maxHealth`, `stats` and the held sum | `levelUpAct` |
| `oghma` | `s`, eight attribute points from 0 to 30 | `stats` and `oghmaRead` | `oghmaAct` |
| `spellBuy` | `s`, a spell's index; `q`, the shop's quality; `f`, the hall's band; `g`, the hall's key; `i` | `spells` | `buySpell` |
| `spellMake` | `e`, one to three effects of 13 numbers; `r` and `l`, the range and element; `m` and `c`, the name and icon; `f`; `g`; `i` | `spells`, `lastMadeIndex` | `makeSpell` |
| `spellEdit` | `x`, a book entry; `m`, a name, `i`, an icon, or `o`, the icon hidden (1) or shown (0) | `spells` | `editSpell` |
| `curseSpells` | none | `spells` | `curseSpells` |
| `raise` | `o`, the home's owed uses | the skills, their uses and progress, `lastSkillCheckTime` and the current level-up sum | `raiseRule` |
| `train` | `g`, a hall's key; `k`, a skill's slot; `f`, the hall's band; `x`, 1 for an intensive session; `r`, the home's seed; `u`, the home's mentor level; `i` | `skillUses`, `timeOfLastSkillTraining`, `skills` | `trainRule` |
| `lesson` | `k`, a skill's slot; `r`, the home's seed; `u`, the home's mentor level | `skillUses` | `lessonRule` |

**The home's door for acts** (`server/src/characterHome.js` `_do`, `server/src/homeActs.js`). It takes 30 acts a
minute a character, in frames of 512 characters at most. It holds one act at a time, from its check until its answer
is written, so the next act is judged on a save with this one in it. It asks the judge outside its queue, so a
checkpoint or an event meanwhile waits for nothing. It writes the judge's answer into the save as it then stands,
commits it within seconds, and answers `did { n, m, ok, set }`. A judge's answer that names a field the act may not
move is not believed. A refusal says why: the rule's words, or a short code. The home's codes are `hello`, `shape`,
`held`, `leaving`, `busy`, and for a money act `again` and `seat`. Asking the judge can answer `judge`, `shape`,
`save`, `size` or `error`.

**Did the home keep it?** An answer after the judge goes to the socket that asked and, for an act with a mark, to
each socket that has said hello. The home keeps the last act it kept, with its mark, in its record. A page whose act
timed out asks `last { m, n }`. The home says that act's `did` again when it is the last one kept for that mark, and
`unkept` when it is not. While the act is between its check and its write, the home says nothing: the act's own
`did` comes. A socket hears each act's answer once. A reloaded page has a new mark, so it never takes an answer meant
for the page before it.

**A home that let the character go.** After the page was away more than 30 seconds, the home may have let the
character go. It no longer knows the act and says `unkept`. The server's fields still reach the page with the next
checkpoint's answer, but the page's own half, such as the gold a reset costs, does not run.

**The page** (`src/systems/realmHome.js` `act`, `src/systems/realmActs.js` `doAct`). One act waits at a time: the
pressed button says "Asking the realm...", and every act button stands down until the answer. The page sends its
checkpoint, then the act, so the judge reads its newest save. The act's own clock, 8 seconds, starts once nothing is
ahead of its frame: when the home has answered that checkpoint. Each ask's whole wait is bound at 23 seconds. An act
asked again has a bound of its own, so a press can wait longer. On `did` the page runs the rule itself too, for the
parts no server owns yet, and writes the server's fields in. This runs before the next act's checkpoint, so a second
act pays from what the first one left. Offline the page runs the rule alone.

**An act the realm did not keep.** A short code says the act was not kept, and so does a socket that was away before
the frame went (`offline`). The page asks again on `offline` and on the codes that can change by the next ask:
`hello`, `held`, `leaving`, `busy` and `judge`. It asks up to three times, after about 1, 2 and 4 seconds, then says
the realm did not answer. A frame, a save or a size the judge refused gets the same code again, so `shape`, `save`,
`size` and `error` are asked once. A refusal in words is final. A yes whose rule the page cannot run still writes the
server's fields: the page logs it and says part of the change could not be applied. A late `did` whose fields a
checkpoint's answer brought first is such a case.

**An act with no answer.** An act whose frame went and whose answer did not come is a timeout, a drop after the frame
went included. It is never asked again, since the home may have kept it. The page says "The realm has not answered
yet." and sends no act until the home says whether it kept this one. It asks `last` at once and after each hello,
and again after waits of about 1, 2, 4 and 8 seconds, then every 15 seconds. Meanwhile every act button waits, and a
press is refused with "Wait for the realm to answer your last change." The session holds an act behind it 23 seconds
at most, then refuses that act unsent. The late `did` runs the page's half, and `unkept` lets the next act go.

**Where the answer is said.** The window that asked says it while it stands, a late answer too; once it has closed,
the HUD's line says it. The level-up box (`src/scenes/shared.js` `raisePlayerSkills`) marks a choice as asked only
once it is decided: a Yes the realm kept, or a No. A Yes the realm did not keep ends its line with where to choose
it, and a later pass asks again.

**The level-up screens** (`src/ui/charsheet.js`, `src/ui/enhanced/enhancedLevelUp.js`). While the realm answers a
level-up, the screen says "Asking the realm..." and its presses and buttons wait. Escape leaves at once, and so does
Tab on the enhanced skin. The answer still lands: the HUD's line says it, and the level owed is worked out from it.
After a refusal the level stays owed, and the next opening offers it again. A late yes is shown in the window that
asked while it stands, with the level and the health it took, and the next press closes the window. Ascend asks
nothing while an act's answer has not come. A window whose level was taken under it shows that level and asks
nothing, and the judge refuses an act for a level already taken. A refusal box never covers a window opened while the
realm answered.

**No judge, no homes.** Homes that are on ask the judge for every act and every record they boot, and with no judge
they refuse them all. The judge is `GS_JUDGE_KEY` with a `JUDGE` binding (`RELAY_JUDGE`) or `GS_JUDGE_URL`. The
beta's deploy (`infra/realm/realm-stack.sh`) checks the relay it is about to start, before it stops or restarts any
unit (`infra/realm/relayPreflight.mjs`). With the homes on and no judge to ask, it stops there and names what is
missing, never a value. The homes' own switch never needs the judge.

**The tile.** The home writes a checkpoint's summary with the level, the class's name and the race of the save it
keeps (`summaryOwned` in `saveOwners.js`). The vault's row, the Online door's tiles and the token's level never take
the page's word for them. The face and gender stay the page's.

## The spellbook

The four spell acts' rules are in `src/systems/spell/spellActs.js`, and the prices in `spellPrices.js`. The save keeps
a stock spell as its SPELLS.STD index and any other spell whole: a made one, a renamed copy, a mod's or a curse's. A
book holds 1,024 spells at most (`GS_BOOK_MAX`), as many as a cast can name. A full book takes no sale and no made
spell until the player deletes one.

**A sale** (`spellBuy`). The shop must offer the spell (`offeredSpell`): a SPELLS.STD or mod record the shops sell,
online the ready-made Resurrection and Shared Cartography, or the character's own path's signature spell. The price is
the shop's: the cast cost times four, halved in the Witches Festival, haggled, then banded by the hall's chapter. The
band is a chapter's own price or 1. The character needs a spellbook in the pack and the price in gold. Through a home the sale and the maker are money
acts asked in a building. The hall the page names must be the building's faction, a shop's quality the building's,
where the game's files name them, and the band the chapter sheet's.

**A made spell** (`spellMake`). The act carries the maker's numbers as the page set them. Each is a whole number from
1, where every spinner starts, to its spinner's most. One outside is refused, never moved (`withinSpinners`,
`madeSpell.js` `madeByMaker`). The effects are ones the maker offers, with a range and an element they allow. Where
they share no range, any range stands, since the maker keeps the one it had. The name is 1 to 31 characters. The
spell takes the next made index (`nextMadeIndex`): one below the lowest the book holds and the last the maker gave
(`lastMadeIndex`), so a deleted spell's index is never given again.

**An edit** (`spellEdit`). An entry of the book takes a new name of 1 to 64 characters, an icon from 0 to 68, or its
icon hidden or shown. A delete, a swap and a sort are no acts: the book rule takes them at the checkpoint.

**While a book act waits.** An act's yes writes the server's whole book, read before the act, so a delete, a swap or
a sort made meanwhile would come back. Both spellbook windows hold each one while a book act waits for the realm, or
any act's late answer, and say so (`bookActs.js`). A sale's or a made spell's yes, on time or late, asks for a
checkpoint at once, so the realm's save holds the gold it cost beside the spell.

**A curse's spells** (`curseSpells`). When a vampire's or a werebeast's curse starts or ends, the page asks this act
(`curseBookAsk.js`). The book takes the live curse's grant (`curseBookOf`): each of its spells the book lacks is added,
another curse's spells go, and the rest stay as they stand. A realm that does not answer is asked again. A cure's
shorter book is written at once, since the book rule takes it. New spells wait for the realm, or for the next boot.

**The boot's book.** A checkout's boot answers the book the server keeps (`game-server/src/spellBook.js`
`storedBook`), with the live curse's spells. It writes each entry back clean, as an honest book holds it: the live
curse's copy of its record, a record's copy, a known spell's copy, or a made spell held to the maker's limits in the
maker's own shape. Only a name of 1 to 64 characters, an icon and the copy's marks come from the entry, so no entry
keeps a price or a mark of its own. A spell no shop sells stands only as the live curse's. A spell that is none is
dropped, and so are a made one no maker could make and an index no record answers. A made number may be 0 here, as
in the mod's Knock. The boot keeps 1,024 spells at most.

**A made spell's index on the boot.** The hotbar and the readied spell name a spell by its index, so each made spell
keeps an index no other entry holds (`ownMadeIndices`). A made spell numbered in a ready-made band, or under an index
that a stock spell, a known spell or an earlier made spell holds, takes the next made index (`nextMadeIndex`). The
first made spell under an index keeps it. The boot's `lastMadeIndex` goes down to the lowest index given, so the maker
never gives it again. The seat's book (`heldBook`) numbers them the same way.

**The judge's records.** Each judge thread reads SPELLS.STD and the mods' spells off the game's files once
(`judgeSetup`), where the rules read them, as a page's loader does. A thread without them answers a spell act 503
`files`, and its boot leaves the book out. A shop reads the calendar at the sky's law for the server's clock
(`setShopSky`), as a page reads its sky.

**A newborn's book.** Online, creation hands each character the starting spellbook of Roleplay & Realism: Items for
its career's primary and major skills, for a stock class or a custom one (`rriSpells.js` `assignSkillSpellbook`). The
first save's law (`server-account/src/realm.js` `firstSaveRefusal`) holds a founder's or an heir's book to that list
(`src/net/realm/birthBook.js` `birthBookRefusal`). Fewer of its spells pass, in any order. A copy holds the mod's
record's fields and no other, in its effects too. Its name may be 1 to 64 characters, its icon 0 to 68, and its
`custom` and `noIcon` marks true or false. Any other spell, a second copy, a changed number, a curse's tag or a field
of its own is refused `book`, and the first save with it `realm-birth`. The law reads no game file. The fixtures'
newborn (`tools/lib/lawfulBirth.mjs`) has Thaumaturgy as a major skill, so creation hands it Buoyancy, the cheat bots'
spell.

## Gold, the bank and the ship

**Gold as a numbered change.** What the server does to a character's gold goes to the page as a numbered change, as
the skills' uses do: `own { n, c }` for coin and `own { n, p }` for paper, the letters of credit
(`src/net/realm/homeChange.js`). Coin in goes to the purse. Coin out comes from the purse, then from coin piles. Paper
in is one letter at the front of the pack, and paper out draws the pack's letters down in order, as a payment does
(`court.js` `deductGold`). `countGold` counts a save's coin and paper apart, over every list the character holds.

**The game server's coin.** A `loot { gold }` event waits in the home's copy (`pc`), goes to the page as `own { n, c }`
and folds into the save at the next checkpoint, as a use does. Coin heard while no character is held waits with the
late uses, and the next checkout places it once. An event writes no save.

**A death's toll.** Where the home holds the rules (claims `log` or `on`), a `death` event takes a tenth of the
purse the home holds, rounded down, at once (`characterHome.js` `_deathToll`, `src/net/realm/deathToll.js`). That
purse is the save's coin with the coin that waits, less the gold paid out that the save does not show yet
(`heldPurse`). The toll goes to the page as `own { n, c, dl }`, `dl` the gold it took, the copy keeps it as gold
paid out (`pd`), and the copy is stored at once. A second death pays a tenth of what is left. A Casual character
pays nothing, and with claims `off` the home takes nothing. Coin piles and letters of credit are never taken.

**A Resurrect's give-back.** A `raised` event gives the last death's toll back once, as `own { n, c, dr }`, as a
Resurrect spares the gold offline. The log says each toll and give-back: `deaths: <id> died, took N gold` or
`deaths: <id> raised, given back N gold`.

**The page's side of a death.** Under a home that holds the rules the page takes no toll of its own
(`src/systems/deathPenalty.js` `setDeathHome`, set by `realmHomeHost.js`). Its death screen shows what the home
told it took, 0 until it tells (`deathLossShown`), and its respawn takes nothing. A toll told within
`DEATH_TOLL_LATE_MS` after the respawn is said in a line, and a give-back is said as the Resurrect's own line. A
death the server did not hear tells no toll, so it costs nothing. Under no home, or claims `off`, the page takes
its own tenth at the respawn, as offline.

**A checkpoint's `ca`.** A checkpoint says the last change the page applied. The home places each change told after it
in the checkpoint's save, as the page will place it, so a change that crosses a queued checkpoint is never lost and
never taken twice. The home tells a change again until a checkpoint's `ca` says the page holds it.

**Money acts** (`ACT_KINDS` `gold: true`): `specReset`, `skillSwap`, the six bank acts, the two ship acts, the two
decor acts, `train`, `spellBuy`, `spellMake`, `journey` and `journeyBack`, the three paid services and the station's fee and refund. The page mints an id for each ask, `i`, 16 hex digits. The judge answers `own { c, p }`, the gold the act
moved. The home places it as a numbered change, so the page's own run of the rule moves no gold that stands
(`realmActs.js` `lined`). The home keeps the 32 newest answers by id (`held.ma`). An ask again with a kept id gets the
kept answer, and the act runs once. A checkpoint that spent the coin while the judge ran leaves the save short: the
home answers `again`, and the page asks again on the save as it stands.

**While the judge runs.** A checkpoint is answered, never refused `busy`. A `lend` waits for the act's write, so the
record it lends holds the act.

| Act | Arguments | Server fields it moves |
| --- | --- | --- |
| `deposit`, `withdraw`, `letter` | `r`, a region from 0 to 70; `g`, the gold; `i` | `bankAccounts` |
| `depositLetters` | `r`, `i` | `bankAccounts` |
| `repay` | `r`, `g`, `i` | `bankAccounts`, `loanHeldDue` |
| `borrow` | `r`, `g`, `i`; the home adds `m`, the held minutes, and `c`, the sky's minutes | `bankAccounts`, `loanHeldDue` |
| `shipBuy` | `r`, `s` the ship's type, `p` the port flag, `i` | `bankAccounts`, `ownedShip`, `shipCrossed` |
| `shipSell` | `r`, `p`, `i` | `bankAccounts`, `ownedShip`, `shipCrossed`, `sceneDecorPaid` |
| `decorPay` | `w` the room; `p` the pieces, each `[now, was]` or `[now, was, station]`; `i` | `bankAccounts`, `sceneDecorPaid` |
| `decorBack` | `w`; `g`, the gold asked back; `s` 1 for a sale; `i` | `bankAccounts`, `sceneDecorPaid` |
| `journey` | `to` and `o` map pixels, `sp`, `inn`, `ship`, `w` the way, `rd` riders aboard, `i`; the home adds `rp` | none; the gold, and `hm` |
| `journeyBack` | `i` | none; the gold the last journey took |

**A station's free work** (`server-account/src/stationVouchers.js` `freeAt`). A station that asks no fee is free
only in a room the account service's records hold for the character: the account's home, a hall of its guild, or
the palace its guild holds, with a piece made that station. The work names the room, `free: [map, key]`
(`src/net/stationLaw.js` `freeRoomOk`). The page names the home, hall or palace it stands in, and only where that
station stands free there (`src/scenes/stationFeeHost.js` `stationRoomOf`). The service refuses any other room
`voucher`, and tells a bare `free: 1` from an older page `reload`. A craft's chain works each name their own
station's word: a chain's work at a station the room does not hold pays that station's fee.

**A station in a room the save keeps** (`server/src/stationActs.js` `ownRoomHoldsStation`). The service's records hold
no caravan, cabin or deed's house. At a free station in one of those, the page asks its fee with `own: 1`. The page
checks no fee against its purse first (`src/systems/stationFeeActs.js`), so a purse short of the station's fee still
reaches the home. The home reads the save's scene cache. Where a room of the character's own holds that station, the
home signs the voucher at fee 0 (`OWN_STATION_FEE`) and takes no coin. Otherwise it takes the station's fee.

**A station in a caravan the character visits** (`server/src/caravanStations.js`). The visitor's save holds no
station of that caravan, so the ask adds `cv`, the caravan's park key (`src/scenes/stationFeeHost.js`
`visitedCaravanOf`). Where the save holds no such station, the home asks that caravan's room over
`CARAVAN_STATION_PATH`. The room says yes where a socket of the asking character sits in it and its owner's decor
document holds that station. The room forgets that document `PARK_TTL_MS` after its owner last said it. A yes signs
the voucher at fee 0. A no, or no answer within `CARAVAN_STATION_WAIT_MS`, takes the station's fee.

**Where a fee is paid** (`server/src/homeStationSeat.js`). The home reads the newest seat it knows. A station stands
in a building, in a caravan's, a cabin's or a private house's room (which the relay seats nowhere), or in a cell at sea
(a ship's cabin). The joinery's workbench stands in a town's street. Under claims `on` a fee asked from a dungeon, or
from a street for any station but that workbench, is refused `seat`. No voucher goes out, so the service makes no work
for it. Under `log` the fee is logged and paid as before.

**The bank online** (`src/systems/bankActs.js`, `banking.js`). Every act takes any of Tamriel's 71 regions, and online
the gold moves in the Empire's account (region 17). The Empire lends a tenth of the classic cap: the level times 5,000.
A character holds one loan. A loan falls due 518,400 held minutes after it is taken, a year of 360 days on the held
clock (`loanHeldDue`). The row's `loanDueDate` shows that day on the sky's clock. A repayment past what is owed pays the
loan off and is a yes. A defaulter's deposit goes to the Empire (the garnish). The bank's refusals are its own words,
in the bank's window, and the page refuses nothing before it asks.

**Where a bank stands.** An act stands only in a building of the account's region that the judge types as a bank, in a
classic town, a town pack's layout or a made town. A building of no type, a dungeon, a temple or another region's
account is refused.

**The boot's loan pass** (`game-server/src/actVerdict.js` `bootBank`, `bootLoans`). At each checkout the judge runs the
amnesty once, folds every branch's gold into the Empire's account, and crosses the deeds once (below). A loan from
before the held clock falls due as many held minutes on as it had sky minutes left. The Empire calls in what it would
not lend now: from the accounts, then the purse, then its letters. A loan past its held due date is settled from every
account, else defaulted. The boot's gold goes into the save the page is handed. Through a home the page's own boot
runs neither the amnesty nor the fold (`src/scenes/world.js`), so it says no line a checkpoint would take back.

**Where an act is asked.** The relay tells each realm character's home where it sits (`server/src/homeSeats.js`):
`seat { room, on }` for each place room it sits in or leaves, and outdoors for its world cell, `world:cx,cy`, past
the Bay too. The home keeps the 8 newest. A socket tells a new cell at most once each `SEAT_CELL_MS`, 2 seconds,
and a leave unseats only the cell that socket told.

**A place room's seat is its hello's.** A room takes a socket in before its hello says who it is, so the room
tells the home when the hello names the socket's player (`seatSaid`), never as the socket is taken in. A leave
tells nothing while another socket of the character sits in the room: a page back on a new socket before its
old one closed stays seated. `test/server/homeseats_hello.test.js` drives both through the real Room.

**The road's cells.** A page keeps a socket open to each node near it, and promotes one in place as it crosses. Each
socket is seated in the cell it told last. A tell names the cell the socket told before (`was`), and the home lets
that one go. The home keeps the newest `SEAT_CELLS_MAX`, 4, so a cell whose leave it never heard falls off. A
journey sets out from the seated cell that holds its origin (`journeySeat`). The tells are made in the pose handler,
never on the tick.

**The page says its place.** A lone page's pose waits a minute and a still page's for its heartbeat, so the relay's
cell can trail the page. Before each ask of a journey or of its fare back, the page says its pose down its own
cell's socket (`sayWhere` in `src/net/online.js`). The judge answers `again` to a journey whose origin stands
outside the cell the home holds. The page asks again after about 1, 2 and 4 seconds, and says its place each time.
A forged origin is asked again and never paid.

**The seat an act needs.** Each act with a place names its seat (`actKinds.js` `SEAT_OF`): a ship a town, training, the spell acts, a donation
and a room a building, a summoning a building or a dungeon, a journey and its fare given back any seat. The watch's
acts (the arrest, the plea, the fine) take a street: a town, a building, or the road's cell, since the world seats
a town's street in a cell. With no seat told the home answers `again`, and with none of its kind `seat`. The page
says "You must be there to do that." The home hands the judge the room it read as `at` and strikes the page's own.
A seat left while the judge runs makes the act ask again.

**A street act on the road's cell** names the page's map pixel (`o`, from the pose the relay reads the cell from),
as a journey does. A cell spans many towns and often two regions, so the judge reads the place and region under that
pixel (`actPlace.js` `actStreetPlaceOf`). A pixel outside the seated cell is answered `again`.

**What the judge reads of a building** (`game-server/src/judgePlaces.js` `buildingOf`). A building in a town laid
out from its classic blocks gives its type from its block, and the Order of the Raven's block is a guild hall. Its
guild and quality are the town's draw (`talkTopics.js` `mergeNamedBuildings`), so they stay unread (`null`). A
building the reader cannot read gives no type, and a rule reads that as its own rule says: the bank refuses it, most
others take the page's word.

**A building a town pack lays out, or past the Bay** (`game-server/src/judgeLaidPlaces.js`). A building in a town
pack's layout gives the type of its block under the packs its key's tag names. A building of a town the port made past
the Bay (a capital, an Arena place, a country place) gives its made town's type, and a capital and an Arena place are
found by the pixel their id names. Both are the game server's own room's type. Each is read with its packs set up for
that read alone, so a thread types a building the same whatever it read before. A wrong type there would stock a shop
as no shop: every shelf empty.

**A journey** (`src/systems/travel/journeyAct.js`, `06-Systems/Travel-Options.md`) takes any seat: a place room, or the
world cell the relay told. The judge prices it from that seat, never the page's pixel. Each thread reads the places and
the ground once off the game's files (`game-server/src/judgePlaces.js`). The judge answers the trip's minutes as `hm`,
from 0 to 8,388,608; the home believes no answer past that. It adds them to the held clock as it keeps the gold, so
loans and rooms count the trip, and moves the raise's and training's marks on by the same, so the gates do not. A wagon
rider's `rp` is the home's alone: the page's is struck, and the hub's word sets it (`server/src/journeyRide.js`). A
journey costs at most one internal ask of the hub, off the room tick.

**A journey's fare given back** (`server/src/journeyBack.js`). The home keeps the last journey it took a fare for
(`held.jv`): its id, the gold, its minutes, the seat it left from and the time. When a party's arrival fails, the
page goes back where it stood and asks `journeyBack` (`src/scenes/journeyFares.js` `back`). The home works it out
with no judge.

**When the fare comes back.** The home gives it back once, within `JOURNEY_BACK_MS`, 2 minutes, and only while it
still holds the seat the journey left from. With that seat gone within the time it answers `again`, since the relay
may still be telling the seat. The journey must also be the last money act the home kept: a room or a loan taken
since read the clock with the trip's minutes on it. The journey's minutes come off the held clock, and the raise's
and training's marks move back by the same. A free journey gives nothing back, and any other ask is refused `back`.

**A lent ship.** Through a home a ship a quest lends (Come Sail Away's helm, Warm Ashes' raid) is the page's own
`lentShip`, never `ownedShip`: it sails, boards and travels free as an owned ship does, no save holds it, and the bank
never buys it (`banking.js` `lendShip`, `sailingShip`).

**Deeds and decor.** `houses`, `ownedShip`, `shipCrossed` and `sceneDecorPaid` are the server's. Online a home is
bought at its door, never at the bank (`purchaseHouse` refuses). At the first checkout of this law the boot marks
every deed and the ship crossed (`crossDeeds`) and the held clock takes the mark (`held.dx`), so it happens once. A
crossed house and ship stay usable, and their sale pays nothing. Decor placed before the crossing refunds nothing:
the boot sets `sceneDecorPaid` empty.

**Decor in a room no home holds** (`src/systems/decor/decorActs.js`, `src/scenes/decor/decorRoomPay.js`). Through a
home, decor in a deed's house, the ship's or a boat's cabin, or the caravan is paid with `decorPay` and given back
with `decorBack`. The judge prices each piece by the decor law (`decorGoldMove`). It keeps half the price as the
room's refund units in `sceneDecorPaid`, under the room's scene name. A refund pays only from those units: into the
purse, or into the Empire's account for a sale. A room with no units refunds nothing, and the page asks nothing
there. A caravan's draft gives back first, then pays a frame of pieces at a time. Each answer settles its pieces, so
a draft kept in part asks only the rest.

**A sold room's decor half** (`roomSalePaid`, `roomSaleBack`). Through a home a sale takes the half from the
record, into the Empire's account. The bank's ship sale pays it in `shipSell`. A boat sold at a yard and a deed's
house ask `decorBack` first, and a refusal sells nothing. The page credits nothing and says what the record paid.

**Marks sold at the Bank** (`server-account/src/marks.js` `exchangeMarks`, `src/net/marksBook.js`). A realm
character's sale is a lent act: the service burns the Marks and pays the record's Empire account in one batch. The
page credits its own account as the act lands, never on a repeat, so a replayed sale pays once.

**An order's house** (`src/scenes/orderHouseHost.js`, `server-account/src/homes.js` `holdDeed`). Through a home
the Seneschal's grant is a lent act. The service holds the building and writes the deed into the record in the same
batch (`deedIntoSave` in `src/net/homeLaw.js`). The order's flag waits for that answer, so a refused grant leaves it
clear and takes the deed back. A held deed never sells for gold: the bank passes it by and says so (`heldDeedOffer`). An heir who takes up a fallen's deed through a home
gets it the same way (`inheritHome`): the row moves and the deed goes into the heir's record in one batch.

**A newborn's bank** (`birthMakeup.js` `bankBirthRefusal`). A first save holds blank accounts with no loan, no deed,
no ship, no decor paid and no held due date. Its amnesty is 0 or the current one (`LOAN_AMNESTY`). The refusals are
`accounts`, `deeds`, `ship` and `decor`, under `realm-birth`.

**A fall's gold.** When the Wild signs a fall, the relay tells the fallen's home (`fall { i }`). The home files the
coin and paper its save holds then with the vault (`/v1/vault/fall`, `server-account/src/fallSnap.js`). The seizure
takes the last roll's tenth from the lesser of that snapshot and the record.

**The home's law.** A page says its law's version in its hello (`hv`, `HOME_LAW_V` in `src/net/realm/charHome.js`). A
home closes a hello from an older page with `reload`, and checks nothing out for it, since that page reads gold its
own way.

**The cost** at 1,500 players. An event with coin adds one number to the copy and tells one change: no save is read
or written. A checkpoint places the changes told after its `ca`, at most `TOLD_MAX`, each O(1) for coin and O(lists)
for paper. A money act is one judge ask and one storage write of the save, as any act, plus one copy store; the vault
commits it within seconds, one commit an act. A repeat by id reads the kept list, 32 entries. The boot's loan pass
runs once a checkout on the judge's thread: a walk of 71 rows. A seat's tell is one internal ask a seat change, with
one copy store; a cell's comes at most once each 2 seconds a socket. Nothing runs on the room tick.

## Paid services

**The acts** (`src/systems/serviceActs.js`). Online a summoning, a temple's donation and a tavern's room are money
acts. A summoning needs a seat indoors, a donation and a room a seat in a building. The home adds its seed `r`, and a
room's held minutes `h`.

| Act | Arguments | Server fields it moves |
| --- | --- | --- |
| `summon` | `t`, the summoner's faction; `d`, the prince asked for; `q`, the quests the page can make: 1 the prince's, 2 Sheogorath's; `i` | `daedraSummonDay`, `daedraSummonIndex`, `rewardBook` |
| `donate` | `g`, the gold; `i` | `rewardBook` |
| `rentRoom` | `m` and `b`, the tavern's map and room key, 1 to `1 << 24` (the first building of a town's first block is keyed `1 << 24`, since no key is 0); `d`, the days; `q`, the tavern's quality the window priced at, 0 to 255; `k`, the page's word that the order's region frees a knight's room, which a judge that reads the game's files leaves unread; `i` | `rentedRooms`, `rewardBook` |
| `repair`, `identify` | `u`, the pieces by their ids, 1 to 16; `g`, the price the counter asked; `x` 1 for a lot's later part; `i` | none: the gold alone |

**The reward book** (`src/net/realm/rewardBook.js`). `rewardBook` is an `act` field. `n` counts each service's paid
asks: `s` summonings, `d` donations, `r` rooms. The home seeds a service's roll on its count (`server/src/homeActs.js`
`bookCountOf`), so each paid ask rolls anew and a refused one rolls nothing new. `k` holds each prince met through a
quest, with the event minute. `a` holds each service's last answer, which the page reads its words from. Each part
has a bound (`rewardBookOk`).

**A summoning** reads the summoner from the seat. A temple or a Mages Guild of the summoner's faction calls the prince
the player names. A building or a guild the game's files do not name takes the page's word. A coven calls its prince of the event day, drawn from a public seed of the character and the day
(`covenDraw`), and keeps the draw. Glenmoril's witches call Hircine alone. Another prince is refused unpaid: "{prince}
will not answer today." The price, the chance and Sheogorath's gatecrash are DFU's, read on the save's regard under a
clear sky (Departures). A prince whose quest the page cannot make takes nothing.
Any other answer is paid, counted and kept in the book.

**A donation** takes `g` gold from the purse at a temple, or at a building the game's files do not name, and counts
it. Its favour's roll is the seed's, 0 to 99
(`a.d`). The page raises its own regard by it, since reputation is still the page's field.

**A room** is the seated tavern's, at its price for the days, never past 350 days. The price is at the page's quality
`q`, since the judge reads no named building's quality. A building the files do not name takes the page's word that
it is a tavern. Heart's Day is the sky's day at the
event minute. A new room's bed is drawn from the seed among the beds the place counts. The judge's reader counts
none, so a room rented through a home takes the tavern's first bed (Departures). Its end is kept twice: `expiryMinutes` on the character's own clock, which the page counts down,
and `heldEnd` on the held clock. A renewal runs on from the room's end, or from now when that has passed. A room past
either end is gone when the act reads the rooms.

**A knight's room.** A knight of the fourth rank or more rents free. So does a knight seated in his order's own
region: the judge reads the order's region from FACTION.TXT and weighs it against the seat's region. The page's `k`
stands only where no reader is set, which is the page's own run.

**A counter's repair and identification** (`src/systems/tradeActs.js`). Where the home holds every skill, the trade
window's paid repair or identification is a money act seated in a building. Each piece it names must stand in
the save, damaged and not left at a shop for a repair, unknown for an identification. The price `g` is the page's
counter law, which reads the region's index, the town's and the seat's factors and a guild's discount. The judge holds
it to a floor read off the pieces themselves: each piece's work at the files' shop quality, haggled by the best
haggler, times `SERVICE_FLOOR_SHARE` (0.15). An identification on the Witches Festival has none. The home takes `g`
as its own change and gives Mercantile once a deal (`homeSkills.js` `serviceUses`). A lot past 16 pieces goes in
parts that share the price by their cost (`src/systems/counterServiceAsk.js`), and only the first part earns the use.

**A counter's mend** (`src/net/realm/pieceBook.js` `mendsPaid`). A repair the home kept writes each named piece in
the piece book (`rp`) with its whole. The piece's next rise to that whole is the act's own: no rule speaks, and the
home keeps it even where it holds the item rules. A second rise is no mend paid. Where the home holds every skill, a
piece left at a counter (`repairData`) rises by that act alone. A rise no act paid for is refused, with the home's
wear sent back, even where the home only watches the rest of the wear.

**A piece told whole.** A piece minted with no name or no worth, a quest's letter or a looted recipe, is named and
priced by its page's field setter at the next load. That is no change of power: the home works the same fill out
from the piece's template and takes that alone (`pieceBook.js` `fieldsFilled`). Any other name or worth is still
the page's word. A stack held with no name takes its template's name as one of its own, so a row its page named
so is no row risen.

**A mend in the field** (`src/net/realm/mendLaw.js`). A piece used up to mend others is told at once as an offer of
that piece with `used` 1 and `on`, the pieces it mended (`src/systems/mendTold.js`, the pack watch's `packMended`).
The home gives the used piece up for nowhere and writes each named piece in `rp`, with the most its cause mends it
to from the wear the home holds. A repair kit gives its step to one weapon or armour piece, never past its ceiling.
Lamp oil gives one bottle's fill to a lantern, and firewood three nights to a Campfire. A Wagon Repair Kit gives a
quarter of the wagon, to 60%. A Varla Stone makes every enchanted piece named whole. A kit not held, used twice or
named to two pieces mends nothing.

**Two mends before a save.** A mend told while an earlier one of the same piece is paid and not yet told stands on that one, so two bottles poured
before a save fill twice.

**Repairs Objects.** While the held save wears an unbroken piece that repairs objects, a rise of any piece its tick
may mend is the ring's, to whole. The tick runs through rests, so it is not paced.

**The Wagon Yard's mend** (`src/systems/wagon/wagonMendAct.js`, `wagonMend`). Where the home holds the purse (claims
`on` or `log`), the yard's wright is a money act with a `street` seat: a yard stands in a town's street, which the
world seats in the road's cell. A dungeon is refused. `u` names a wagon in the held pack that is short of whole, and
`g` is the price. The judge refuses a price under the wright's own for that wagon at the yard (`mendPrice`), which
reads the wagon alone. It takes the price from the held gold, and the home writes the wagon in `rp` at its whole, as a
counter's repair. The page mends the wagon as the act's half (`src/systems/wagon/yardMend.js`).

**The page** (`src/systems/serviceAsk.js`, `src/scenes/summonAsk.js`). Online the summoning, donation and tavern
windows ask the act and pay nothing themselves. The window says "Asking the realm..." and then the realm's answer.
The gold it names is the home's change, and the prince who answered and the favour's roll come from the book. A
summoning asks with Sheogorath's quest first and the named prince's last, and the one who answered is offered again
with the answer. A coven names its prince from the same seed and writes no draw. Offline the windows pay as DFU's do.

**A newborn's services** (`birthMakeup.js` `serviceBirthRefusal`). A first save holds no coven's draw, no rooms and an
empty book. The refusals are `summon`, `rooms` and `book`, under `realm-birth`.

## Crafts

**The acts** (`src/systems/item/itemActs.js`). Where acts go through a home, the crafts the page once rolled are money
acts. The Reforge's hone, reforge, imbue and its making of an imprint gem, a temple's curse lift and the Item Maker's
enchant need a seat in a building. An imprint gem set in a piece, the old imprints turned into gems, the return of a
piece's ordinary gems, a salvage, a fletching, the classic potion maker's mix that makes a potion and a raw food cooked
at a fire need none. The home adds its seed `r`. Each rule is the craft's own function, run by the judge on the home's
copy of the character and rolled on that seed, so no page knows the roll ahead.

| Act | Arguments |
| --- | --- |
| `hone`, `reforge` | `u`, the piece by its id; `x`, the line |
| `imbue`, `curseLift` | `u` |
| `gemReturn` | `u`, the piece whose set gems all go back to the pack |
| `salvage` | `u`, the pieces by their ids, 1 to 16 |
| `fletch` | `t`, the wood's template; `w`, its list: `i` the pack, `w` the cart, `b` the Materials Bag |
| `enchant` | `u`, the piece, or `k`, a stack's key; `e`, the picks, each `[effect, setting, list]`; `nm`, a new name. The home writes `d`, the rank's share off, and `m`, the classic minute |
| `potionMix` | `c`, the cauldron's units, each `[template, group]`, 1 to 8 |
| `cook` | `t`, `g` and `s`, the raw food's template, group and stage; `w`, `i` or `b` |
| `imprintMake` | `u`, the Legendary to destroy; `g`, the kind of gem its power goes in |
| `imprintSet` | `u`, the Rare or Master's work; `g`, the imprint gem, each by its id |
| `imprintTurn` | none: the imprints held as a count, 32 at a time |

**The answer's pieces** (`src/net/realm/craftBook.js`). The judge reads the character's lists before and after the
rule and answers what moved as `pc`: the single pieces gone (`x`), the ones changed (`b`, whole), the ones made (`n`),
and each stacking kind's count moved in a list (`s`, with the record that rose). The home lays it on the save it holds
at once (`server/src/homeCrafts.js` `craftOnSave`). Each new piece goes in under an id the home mints, and a made
piece must pass the item law. A rise never joins a worn piece. The home lets go of any arrival or change it recorded
for those pieces before. A piece or a count the answer names that the save no longer holds lays nothing, and the act
answers `again`. The `did` carries `pc` as laid, and the page lays the same answer. So the next frame and checkpoint
find the result held.

**A piece with no id.** With `claims` off the home gives single pieces no id, so no act can name them. The page then
works a craft on such a piece itself, as offline (`src/systems/homeClaims.js` `homeNamesPieces`): the Reforge's
presses, the pack's gem and salvage presses, and the Item Maker's enchant. Under `off` a checkpoint takes the page's
pack and purse as they come, so the result stands. A piece with an id is still asked of the realm. Under `on` or `log`
a piece with no id waits for the id the home gives it. The judge counts a piece with no id as made only past as many
of its record as the lists held before the rule ran (`craftMoved`). The pieces a craft never touched are not laid a
second time, and an answer stays within its 32 pieces.

**The enchant** takes the window's picks again as its pickers take them (`enchantPicked`). Each must be offered by its
list's picker over the piece's kept rows and the picks before it, and a bound soul brings its forced rows from a gem
the pack holds. The price and the piece's room are the window's (`enchantDecision`). The page takes the piece off the
paperdoll, as DFU's enchant does.

**The enchant's share and minute** are the home's (`server/src/homeEnchant.js`). At each enchant the home asks the
account service for the share its Enchanting track gives (`VAULT_ENCHANT_PATH`,
`server-account/src/enchantServed.js`): 10 at Journeyman, 20 at Master, 5 more as an Efficient. The ask carries the
home's lease and epoch, so it names only the character the home holds. The share is none while the professions are shut
for the account. The page's `d` is dropped. If the service does not answer, the enchant answers `again` and nothing is
taken. The page still shows its own price, and the home's price is the one paid. The minute the rows are laid at is
the save's classic minutes, never the page's `m`.

**The imprints from before** are a count in the save, `imprintCharges`, under `act` (`06-Systems/Imprint-Gems.md`).
`imprintTurn` turns them into bound gems and answers what is left of the count as `set`, which the page lays. A count
the page sends is never taken. A save with no count gets one imprint of each Legendary its codex found, at its boot
(`src/systems/save/save.js` `restorePlayer`). The codex is the page's record in the save. A home with no count yet tells
the page none, and the page keeps the count its own load made.

**The page** (`src/systems/item/craftAsk.js`). The Reforge's window, the pack's gem and salvage presses, the Item
Maker, the potion maker and the camp's cooking list ask the realm when acts go through a home. Each asks the craft's
own refusal first, on what the page holds. They reach the asks through a leaf that the home's host sets
(`src/systems/item/craftDoor.js`), so loading a window never loads the acts' graph. Offline each runs the craft's own
function, as before. A mix that no recipe answers spends its units on the page, since a fall is free. A station's mix
is the account service's. The pack's batch salvage ends its choosing when its Salvage is pressed, before the realm
answers. If the realm breaks none, the pack shows the realm's words.

**Served pieces.** A soul trapped on a held foe and an item a Create Item spell makes are the game server's, laid by
the home (`server/src/homeServedPieces.js`, Server-Combat's Soul Trap and Create Item). Where the home holds the rules,
a gem the page fills itself is a change of power, and a piece it conjures itself arrives from nothing: both are put
back. A numbered change may add a piece (`m`), which the page lays (`src/net/realm/servedPieceLaw.js`
`servedPiecesAdded`).

**Known pieces.** Whether a piece is known (`isIdentified`) is the home's where it holds the rules and every skill
(`claims` `on`, `skills:server`). A counter's paid identification is an act the judge runs, and its answer carries the
pieces known (`tradeActs.js`, `actKinds.js` `piecesAnswered`). An Identify spell's pass is rolled by the game server
(Server-Combat's Identify). A checkpoint whose piece is known where the save's copy is not is the page's own word: the
piece is known no more, told as a numbered change (`server/src/homeIdentified.js`). Under `log` it is only counted. A
piece the save does not hold yet is the arrival law's.

## The judge

The game server judges the acts a realm page asks of its home (`src/net/realm/actKinds.js`, the table above). The home
asks over HTTP and sends its copy of the save. The judge runs the
act's rule on that save (`src/systems/realmActRules.js`, the page's own rule) and answers the server fields the act
changed (`game-server/src/actJudge.js`). It listens on `127.0.0.1` alone, at `GS_JUDGE_PORT` (8791), and only when
`GS_JUDGE_KEY` is set. It hears only a `POST /v1/judge` that carries the key in `x-dfo-judge-key`, checked in constant
time. Anything else is answered 404 with an empty body. The relay reaches it through its `JUDGE` binding
(`RELAY_JUDGE`).

The request is JSON, `{ id, k, a, save }`: an id for the log, the act's kind, its arguments, and the save as an
object. The kind may also be `boot`, the home's own ask at a checkout.

| Answer | Why |
| --- | --- |
| 200 `{ ok: true, set }` | The rule allowed the act. `set` holds the act's own fields (`ACT_KINDS`) as the sheet saves them after it. |
| 200 `{ ok: true, set, own, report }` to `boot` | `set` holds every server field the save writes, as this build restores and saves it, after the loan pass. `own` is the gold the pass moved, and `report` what it did. |
| 200 `{ ok: false, why }` | The rule refused. `why` is its text for the player. |
| 400 `shape` | Not JSON, no save object, a kind the judge does not know, or arguments of the wrong shape. |
| 400 `save` | The save does not restore. |
| 413 `size` | Past `JUDGE_BODY_MAX`, by its length or by the bytes read. |
| 500 `error` | The rule threw, or its thread ran past 3 seconds or was lost. |
| 503 `files` | A spell act, on a thread that read no spell records. |
| 503 `busy` | 64 acts wait already, the act waited 4 seconds unrun, or the judge is closing. |

**A pixel's ground.** The account service asks the same door `{ k: 'ground', px, py }`, with no save
(`src/net/realm/groundLaw.js`), at each harvest of a node on a map pixel. The judge answers
`{ ok: true, climate, region, jungle }` from its maps, composed as the page composes them, and the continent's jungle
zones (`game-server/src/groundJudge.js`). `region` is null at sea. A thread without the game's files, or without the
continent for a pixel past the Bay, answers `{ ok: false, why: 'files' }`. The service reaches the judge through its
own `JUDGE` binding (`ACCOUNT_JUDGE_URL`).

**A dungeon's ground.** The service asks `{ k: 'dungeonground', id }`, with no save, at a dungeon vein's harvest and
for the dungeon a page stands in. The id is the one the professions key a dungeon by (`src/systems/discovery.js`
`discoveryKeyOf`): a Bay location's map pixel, else the whole id of a place past the Bay. The judge answers
`{ ok: true, climate, region }` for that place's pixel (`game-server/src/judgePlaces.js` `dungeonGround`). An id that
names no place answers `{ ok: false, why: 'unknown' }`. A thread without the game's files, or without the continent for
an id past the Bay, answers `{ ok: false, why: 'files' }`.

**A region's land and the day's Motherlodes.** The service asks the same door `{ k: 'land', region }` and
`{ k: 'lodes', day }`, with no save (`src/net/realm/landLaw.js`). The judge reads the continent's maps once a thread,
every eighth pixel each way, by region and climate (`game-server/src/landJudge.js`). `land` answers
`{ ok: true, climates }`, the climates the region stands on, for its Court writs. `lodes` answers `{ ok: true, sites }`,
the day's three Motherlode sites on mountains and deserts, picked by `src/net/motherlodeLaw.js` `motherlodeSites`. A
thread that has not installed the continent answers `{ ok: false, why: 'files' }`.

**How it judges** (`actVerdict.js`). The save is restored onto a fresh sheet, as a seat's record is
(`character.js` `restoredSheet`): an online character, as its page is, with its own powers counted. The rule runs on
the sheet, and the sheet is saved again. An act answers its own fields alone, and a boot every server field. The
judge never answers a page field. A money act's answer carries `own`, the gold it moved, which the home tells as a
numbered change. A field the act emptied is answered empty. Every restore, rule and boot runs as an online page
(`asOnlinePage`), so a worker reads the online numbers.

**The boot.** At a checkout, and at a page load on a character it still holds, the home asks `k: 'boot'`. It writes
the answer's `act` fields and book into the record before the page reads it, so an older build's makeup is read on
the server. The `once` and `rises` fields stay as the record holds them. The page's restore moves them together
with page fields, such as a gift's item and its marker, and their rules take the page's word. A boot the judge
refuses is asked again with the server's fields alone. Refused twice at a checkout, the record never plays: the
home closes the hello `unbooted` and gives the lease back. A judge away or busy leaves the record as the vault
holds it, and the home says so in its log.

**Its threads** (`actPool.js`). The acts run on `GS_JUDGE_WORKERS` threads of their own, 2 unless set, never on the
main thread or a room worker. Each thread loads the rules and the game's magic files once. An act takes about a
millisecond on a small save and a few on a large one. An act waits in a queue for a free thread, and a thread past 3
seconds on an act is ended and started again. Each act refused or failed is one log line: its kind, its id and why.
A rule's refusal says `refused`, never its text, and no line holds the save.

## The owned copy

`src/net/realm/ownedFields.js` holds the copy's shape and its arithmetic, with no game rule in it. `ownOf` reads a
copy off a save:

| Group | What the copy holds | Its keys in the log |
| --- | --- | --- |
| `gold` | the purse, and the sum of the bank accounts | `purse`, `bank` |
| `items` | every piece the save possesses, counted | a piece's ledger key, or `t<template>:<material>` for a plain piece |
| `skills` | each skill's value and its uses toward the next raise | `v<slot>` a value, `u<slot>` its uses |
| `level` | the level, the maximum health and the eight attributes | `level`, `hp`, `s.<attribute>` |
| `spells` | the spellbook | `i<index>` a book spell, `c<hash>` a made one |
| `standing` | each faction's reputation | `f<faction id>` |

Beside the groups, `seen` counts the kills and deaths the server credited, which the save keeps nowhere.

**When it moves.** The home reads a fresh copy off the record each time it checks the character out. It keeps the
copy under its own storage key, so a store writes the copy alone. An event moves it (`applyOwn`). An act moves it
by what the act changed: when the home lends its lease it reads the record, and when the act is over it reads the
record again, and the difference goes on the copy (`ownShift`). A checkpoint never moves it.

**When it is stored.** The copy is stored with the last sequence applied from each producer. An event moves it in
memory, and the home stores it when the feed's mark asks (The feed on disk), when any group is measured, and at a
checkout, a lend and an act's end. So a seat that fights costs its home about one store a minute, not one an event.
An event from a feed that sends no mark is stored as it comes.

## The game server's events

The game server tells each realm character's home what it saw (`game-server/src/seatEvents.js`,
`game-server/src/homeFeed.js`). A seat with no realm character sends nothing. The relay adds two kinds of its own: the
uses its referees counted, and the pupil state it verified.

| Event | When it goes | What makes it |
| --- | --- | --- |
| `loot { gold }` or `loot { item }` | at once | each take the room grants (`lootEventOf`) |
| `use { u, w, n, m, sw }` | at most once a second for a seat, and when it leaves | the skill uses below: `u` the count for each skill, `w` the value and mastery it was weighed at, `n` the seat's nonce, `m` the time it went, and `sw` the swings that counted |
| `use { u, r, m, c, x }` | from the relay, `REFEREE_SEND_MS` after a believed blow | the blows the relay's referees believed, marked `r` 1: `c` each blow's weapon skill and its target's level, `x` each cast's, dodge's and backstab's skill and level (The relay's referees) |
| `join { n }` | once, when the seat stands on its record | the seat of nonce `n` plays the character |
| `leave { n }` | when a seat that joined leaves, after its last uses | that seat plays it no more |
| `pupil { pl, ml }` | from the relay, when it answers the game server's ask for the seat with a state the home did not take last | the seat's owed level and its mentor's, 0 for none (Mentor mode) |
| `kill { t, l, hm, tg }` | at once | a foe the seat is credited with: its kind and its level, `hm` 1 for a hunter's mark, and `tg` the gold its worn Tributes pay (Spoils). A Troll that can still rise is told when its body burns |
| `death` | at once | the seat's count calls its death, or under `GS_RISE=refuse` calls a refused rise dead again, under `GS_VITALS=enforce` only (A death's toll) |
| `raised` | at once | a dead count rises by a Resurrect the server heard, under `GS_VITALS=enforce` only |
| `crime { c, w }` | at once | a crime the room saw the seat do, and `w` 1 when a watchman fell to it (`game-server/src/seatCrimes.js`) |
| `soul { t, ok }` | at once | a foe the seat's trap held fell: its kind, and `ok` 1 when the roll took the soul |
| `conj { x, r }` | when the seat's picker names a piece | a Create Item the server saw land: the row picked and the rounds it lasts |
| `idfy { u, y }` | when the seat's Identify window takes a pass | the pieces staged and the ones the roll took |

**One seat a character.** The main thread keeps one seat for each realm character, whatever room or worker holds it
(`game-server/src/rooms.js` `CharacterSeats`). A hello for a character that holds a seat makes that seat leave at
once and closes its socket with `CLOSE_REPLACED`. A socket being closed is read no more, though its client never
answers. Each seat mints a nonce, and its record read carries the nonce to the home, sealed (The record the game
server reads). The home folds only the uses of the seat that read the record last, and those the seat before it sent
before that read (`src/net/realm/ownSeats.js` `seatEventTakes`). A copy no seat has read takes the first seat it
hears. A join, a leave and a pupil state are kept beside the owned copy and move no value. The leave of the seat
that plays the copy takes its pupil state away.

**The pupil state is the playing seat's.** A new seat's read takes it away too, since it was the seat before's. So
does the playing seat unheard for `SEAT_QUIET_MS` (five minutes), as when its game server stops and its leave never
comes (`ownSeats.js` `seatQuiet`). The home hears that seat by its uses, its join, its read and a pupil state the
relay tells. A seat that does anything sends its uses each second. A quiet seat's marks stay, so its uses still fold
if they come late. The home checks the bound each time it reads the state.

**The uses** are counted as the page counts them. An accepted melee blow and each arrow loosed count the weapon's
skill and Critical Strike (`hostCombat.js` `tallySwingSkills`), Archery for a bow. One that lands from behind counts
Backstabbing. A foe's blow in reach of the seat, or its arrow on the seat, counts Dodging, hit or miss. A cast counts
the school of each effect the cost table knows (`hostMagic.js` `tallyCastSkills`). The movement replay (`shadow.js`)
counts a jump, a Running use each quarter second of a run, and a Swimming use each game minute of a swim. A picked
lock counts Lockpicking with the picks that snapped on it (The picks, below). A foe counts Stealth and the languages
(`Server-Combat.md`, Skill uses). One event holds at most 10,000 uses of a skill.

**The picks.** The page counts each pick that snaps and the open. A lock opened in its window sends a `pick` frame
that names its snaps (`gsShadowHost.js`, `gsWire.js` `pickFrameOf`). A door counts when a placed body within
`ACT_REACH_M` takes its lock off by its record, and its snaps count with it if they came within `PICK_DUE_MS`. A
dungeon's chest or crate sends no record, so it counts on its frame, from within reach of a lock the server's level
gives it, the page's own lock (`levels.js` `boxLockOf`). The room keeps each character's counted locks for its life,
whatever the seat (`game-server/src/seatPicks.js`). Only the room's own relock lets a lock count again: a LockDoor, or
a CloseDoor that returns a door to its starting lock. The snaps count up to the most lockpicks a record of the
character held in the room.

**The credit.** A seat earns only what the page's own rules allow, and the server declines the credit, never the act.
A swing earns one credit each `SWING_FLOOR_S` across all its foes, melee and bow alike, with two banked for the two
hands (`src/net/refereeUses.js` `takeSwingCredit`). A record that holds a pair earns one each `SWING_PAIR_FLOOR_S`,
the pace of the page's flurry (`game-server/src/seatHands.js`). The hits of one swing on several foes in one step
count once. A jump earns one each `JUMP_FLOOR_S` of replay, two banked (`src/systems/skillUses.js` `paceJump`), and
the page paces its own jumps the same way.

**What else holds a credit.** A loose earns only from the record's own bow, on a round it spent, and a Volley a use
for each round its shafts spent, on one credit. An item's cast earns
only within its piece's condition. Under `GS_VITALS=enforce` a seat out of the fight earns none. Under `measure` a
seat the server counts at 0 still earns: only enforce closes that gap. Each refusal is
logged once a seat: `uses: <name> in <room> earned no credit for <why>`.

**The home's bank.** Each seat and each relay room paces a striker on its own, so the home paces them all again
(`src/net/realm/ownUses.js`). It keeps one bank of `HOME_SWING_BANK` swing credits a character, refilled at one a
`SWING_PAIR_FLOOR_S` on each batch's send time, held to the home's clock. A seat's batch draws its swings (`sw`), and
its swing skills shrink to what the bank gave. A relay batch draws one a credit and drops the rest.

**Before the record.** A seat whose record has not stood yet holds its uses, by skill. When its record stands, the
seat joins and its held uses are weighed on the record. A seat that leaves first sends none of them. A seat whose read
was refused stands on the stock sheet, so it holds its uses and no foe rolls its language.

**How a use is weighed.** Each use goes through the page's own rule (`skills.js` `skillUseGain`), and each event says
the value and mastery its uses were weighed at. Below 100 a pupil trains at the pupil's factor. Past 100 a mastered
skill counts a challenging foe, the spam counter, or the ground the replayed body covered. A blow or a spell notes its
foe where the page's roll does, at the tier the seat's own page copy of that foe teaches at
(`game-server/src/seatChallenge.js`), scaled by the seat's standing as its page scales the copy. That level is times
the foe's strength (`src/systems/foeStrength.js`), read off the server's own build, which every copy reads alike. A
blow's swing counts after the note, and a dodge before it. The carries live on the character's tally (`SeatTally`), never on its sheet,
and run on the server's clock.

**The carries between seats.** The game server's main thread keeps each character's carries (`game-server/src/pool.js`).
A join takes them to its room's worker, and the leave hands them back, so a seat on any worker goes on from its last
and refills nothing. A join waits for them while a worker still holds them, at most `CARRY_WAIT_MS`. Their times cross
threads on the wall clock. A seat that left holds none of them, so they keep no seat, shadow or level alive
(`seatEvents.js` `carryOut`, `carryIn`, `carryLetGo`). With `GS_WORKERS=0` the room table keeps them. They hold
the character's count too: its health, pools, death, holds and timed guards (`Server-Combat.md`, One count across rooms).

**Mentor mode.** A seat's partners are the room's other seats that the relay says share its party on the hub
(`game-server/src/seatKin.js`, `server/src/gsKin.js`). A dungeon or a building is the bound, as on the page. Both
sides read the level their skills owe (`raisePriceLevel`), held to the level the token signs (`sheet.js` `sheetLevel`),
since the skills are the page's word. The mentor's profile and the pupil's factor go on the
seat's tally, where the page's rule reads them, and the relay tells the pupil's home the state it verified. A seat asks
the relay when the seats it names change, and every `KIN_ASK_MS` while others stand beside it. An ask reads all its
seats' parties in one hub request. A room lays the profiles again only when its seats, their owed levels or a
party the relay names change. With no relay (`GS_HOME_URL`, `GS_PASS_KEY`), no seat has a partner.

**A crowded room's asks.** The relay's door reads no more than `GS_KIN_MAX_BYTES`, and thirty-two seats that
each name sixteen accounts are past it. So an ask holds at most `GS_KIN_ASKS_MAX` seats and `KIN_ASK_ROOM` bytes
of them, and a read of a room sends at most `KIN_ASKS_A_READ` asks. A seat with no room in them is asked at
the next read, with nothing of its turn spent.

**The pupil state** goes to the home only when it changes. Each ask says the state the seat's home took last, as the
relay's answer named it. The relay writes the home only when the state it verifies differs, and names it in its
answer once the home has taken it. A home also stores nothing for a state it holds already (`ownSeats.js`
`pupilHeld`). While the state it took names a mentor, the home paces the pupil's practice below 100 at the pupil's
factor, and a session and a lesson carry the mentor's level to the judge (`u`). The page's word on a mentor is never
read.

A home's copy that holds no pupil state says so in its answer to the game server's events (`pupil: false`). That is
a copy made afresh while the seat stays, or one whose playing seat left, went quiet or gave way to a new seat's
read. The main thread hands the word to the seat, by the pool where a worker holds it. The seat forgets the state it
said and asks at the next step, alone or not (`seatKin.js` `pupilLost`). The ask says no state, so the relay tells
the home again. An answer to an ask still out keeps the state forgotten. A seat that said no state asks nothing more.

**A pupil outside a served room.** While no seat plays the character, the room its page stands in speaks for it.
With each checkpoint, training and lesson the page names its relay room and layer: a cell outdoors, or a building's
or a dungeon's place (`practiceDoor.js` `practiceRoom`). The home asks that room once (`server/src/pupilNear.js`).
The room finds the character's socket and the others there whose tokens sign a judged level. It asks the hub for the
pupil's party only when one of them could mentor it (`gsKin.js` `pupilNearInternal`). The answer is the highest
partner there who mentors the pupil, 0 for none. The home holds it as a seat's state, `SEAT_QUIET_MS`, and asks no
oftener than `NEAR_ASK_MS`, 30 s, so no tick pays for it. A seat that plays the character wins: its home asks no
room and reads no answer it holds.

**The relay's referees.** A blow the relay already referees earns its striker the weapon's skill and Critical Strike:
in a duel, a siege, the Wild Zone, the arena and the dragon's fight (`server/src/refereeCredit.js`). A blow takes a
credit from one bucket a striker across all its targets, refilled at a pair's floor when its look holds a weapon in
each hand or none. A room gathers the credits by character, each with its target's level, and hands them to each home
once a `REFEREE_SEND_MS`, marked `r` 1. The home weighs each credit as the page's `skillUseGain` does: whole below
100, and past 100 by its target's level against the copy's value and mastery.

**Casts, dodges and backstabs at the relay.** In the rooms no game server seats, a siege's, a gate's and a breach's,
the referees credit more, sent beside the swings as `x` (`REFEREE_SKILLS`). A believed damaging cast earns
Destruction and a believed heal Restoration, as a damage or a heal effect's school counts on the page. They come
through one bucket a striker at the game server's cast pace (`creditCast`). A siege's own fighter whose blow lands on
a player earns that player Dodging (`creditDodge`). A melee blow on the Warden's back earns Backstabbing by the page's
eight-way rule (`backTurned`). A blow on the Warden or on a breach's bodies counts the lead hand's weapon, as the
dragon's does (`creditBossBlow`). A duel, the Wild Zone and the arena credit no cast; the dragon's cell is the game
server's, which counts a cast there itself.

**A referee's miss.** A swing that connected and missed earns as a hit does: the page sends it as a blow of 0, which
the referee judges on the same rate, reach and bucket. A swing that met no one earns nothing, as on the page. In the
arena such a whiff's frame names no weapon.

**The dragon's blow** names no weapon, so a melee one counts the weapon in the lead hand of the striker's look, the
paperdoll the relay keeps and draws for every other player (`leadWeaponOf`). A room that woke reads the look again
from its storage. A shaft counts Archery.

**What a use does.** The home adds it to the copy's uses, when it was weighed at what its skill held then (The read,
below). A use of a server slot waits in the home's copy, goes to the page as a numbered change and folds into the save
at the next checkpoint. Only the raise act turns uses into a skill. For the page's slots the page still raises its own,
and the measure compares its uses with the server's. It leaves out Stealth and the languages, which
only the server counts in a served room (`OWN_UNMEASURED_USES`). The counts stand on served rooms: the relay's
`GAME_SERVER_FOES` must send the dungeons to this server, and the beta's deploy stops when the two disagree
(`infra/realm/realmConfigs.mjs` `servedRoomsWrong`).

**The cost.** Each event costs O(1): a swing, a jump and a credit take one bucket, a held use one entry, and a note of
the foe is kept in place. The relay's referees write each fighter's home at most once a `REFEREE_SEND_MS`, 5 s. The
mentor read costs a few comparisons a seat each second. Laying the profiles again costs each seat its party, and an
ask names at most `GS_KIN_NEAR_MAX` seats. At 256 seats in one room, in parties of four, the read's median is 0.01
ms, and 0.08 ms when it asks. A seat that comes or goes lays the room again: median 0.5 ms, at most about 1.1 ms. A
room's first read lays and asks for every seat: about 1 to 2 ms.

## The door

The relay takes the events at `POST /v1/gs/ev` (`server/src/characterHome.js` `gsEvDoor`, the law in
`src/net/gsEvLaw.js`). A batch is `{ v, at, p, evs, hs }`: `p` is the producer, 16 hex digits, and each event
carries its sequence `s` and its realm character `ci`. `hs`, the marks, holds `[life, at, keep]` for each character:
the name of the home's copy the feed last heard, the last sequence that home applied, and 1 when the home is to store
its copy. The game server signs it with `GS_GRANT_KEY` over `gs-ev1`, the environment, and the body. A grant batch is
signed over `gs-grant1`, so neither passes for the other.

| Answer | Why |
| --- | --- |
| 200 `{ ok, homes, bad, r }` | A batch with marks. `r` answers each home by its character: `{ ok, applied, life, at, kept }`, `kept` the last sequence its copy held when the door last stored it or the home read it, `held: false` with no character held, `gap` for a copy behind the mark, or `{ ok: false }` when the home did not answer within 5 seconds. |
| 200 `{ ok, homes, applied, unheld, bad }` | A batch with no marks: every home named took its events. `unheld`: homes that hold no character. `bad`: events that are none. |
| 400 `gs-shape` | Not a batch, or its sequences do not rise. |
| 403 `gs-signature`, `gs-stale` | A signature that fails, or a batch signed more than 10 minutes away. `gs-stale` gives the relay's `now`. |
| 404 | Homes are off (`CHAR_HOME`). |
| 405 | Not a POST. |
| 413 `gs-shape` | Past 256 KiB. |
| 503 `gs-closed` | No public key or no audience on the relay. |
| 503 `homes` | A batch with no marks: a home did not take its events within 5 seconds. The game server sends the batch again. |

**A home applies an event once.** It keeps the last sequence it applied from each producer. It applies an event
only past that sequence, and only for the character it holds, then tells each socket that asked (`own { on }`)
`{ t: 'own', evs }`. The page asks for none yet. A home that holds no character answers `held: false` and spends the
events: the next checkout reads the vault's record afresh. A copy gets its `life`, 16 hex digits, at its first
marked event, and is stored with it at once. A home that came back from storage with its copy behind the mark of the
same life applies nothing and answers `gap`, and the feed sends again from what the stored copy holds.

## The record the game server reads

When a seat joins a room, the game server reads the character's record to stand its sheet and bound its stats
(`Server-Combat.md`, The record). It asks the character's home first, at `POST /v1/gs/rec` on the relay
(`gsRecDoor`), since the home holds the page's newest save. The vault's copy can be minutes behind it.

| Answer | Why |
| --- | --- |
| 200 `{ held: true, seq, rev, save }` | The home holds the character for the sealed read's account. `seq` is the vault's sequence the save stands on, and `rev` names the save. `save` is left out when the read named that `rev`. |
| 200 `{ held: false }` | No home holds it, an act is lent, or the character goes. The game server reads the account service's. |
| 400, 413 `body` | Not a read, or past 16 KiB. |
| 401 `seal` | A read with no good seal. A player's token is no seal. |
| 404 | Homes are off (`CHAR_HOME`), or the relay holds no `GS_PASS_KEY`. |
| 503 `homes` | The home did not answer within 5 seconds. |

**The proof.** The game server seals its read with an HMAC under `GS_PASS_KEY` (`src/net/gsRecLaw.js`): the
character, its account, the seat's nonce and the time. A sealed read names its seat, at its time held to the relay's
clock, and needs no token. One more than `GS_REC_STALE_MS` (a minute) from the relay's clock is no seal. The
door answers no other read, so a page, or a token that leaks, reads no save there and names no seat. The read reaches
only its character's home. A home names its save by the first 16 bytes of its SHA-256, and hashes each save once.

**The game server's side** (`game-server/src/character.js` `createSeatSource`) seals its read with `GS_PASS_KEY`.
Without the key, or a seat's nonce and account, it asks only the account service. It waits `SEAT_HOME_WAIT_MS`, 1.5 seconds, for the home, then reads the account service's record. It keeps a record by the home's revision, so a save
it holds is neither sent nor restored again. A seat in a player's house asks the service as well, for the pieces taken
out of the house. An answer of the service at the same sequence keeps the home's save, which is the newer.

**The read.** A home keeps what its seats read off the save it holds (`src/net/realm/ownRead.js`): each skill's
value and mastery, the pack's pieces and counts, the book, and the level with its health and attributes. So a spell
bought or made, and a level gained, reach the seat in the room it is in. It reads each save once, when the feed's
events come or a seat reads. When a checkpoint or an act moved one of them, its answer to the feed names the seat that plays the copy
(`rr`). That seat reads its record again (`game-server/src/seatReread.js`), sealed, with no token. Its uses go out
first, weighed on the old sheet, and those it makes while the read is out wait for the new one. A new sheet also
counts its rounds afresh (`shots.js`).

**A star inside a room.** No save carries the sky, so the read holds a digest of the tree beside the save's. As the
feed's events come, the home reads the sky again from the vault, at most each `FIRM_AGAIN_MS`, one minute, whether or
not a room judges steps. A respec's sky comes with the lease its act gives back. A sky that moved asks the same reread
as a save that moved. The save is then the one the game server holds, so the home answers with the tree alone and the
seat's sheet is folded again in place. The seat wears its online layer again, and its count follows
(`Server-Combat.md`, A layer that moved). A big boss's room hears a sky that moved by its revision
(`Server-Combat.md`, A star inside the fight).

**A use weighed off the record.** A moved skill keeps its value before until the seat has read the move. A seat's
use then lands only at the value its skill held when it was sent (`m`): the value before for one sent before that
read, the new one after, and either while the seat has not read it. A use at another value is dropped, and its seat
is asked to read again. So a seat cannot go on weighing its uses on a sheet the record left behind.

## The feed on disk

The game server has two feeds: the grants for the account service (`game-server/src/grantFeed.js` `createFeed`), and
the events for the homes (`game-server/src/laneFeed.js` `createLaneFeed`). Each keeps its queue in an append-only file
under `GS_FEED_DIR`: `grants.log` and `homes.log` (`game-server/src/feedLog.js`). A record is written before its first
send. A mark in `<file>.at` moves past every record up to the oldest still owed. A record done ahead of an older one
is written as a line `{ x }`, so a start sends it no more. At a start, what the file still owes goes first. The file
is emptied when nothing is owed. At 4,096 lines and four times what is owed, it is written afresh beside the old,
`FEED_LOG_STEP_BYTES` (32 KiB) a step, each step after what waits on the thread, and renamed into place. A disk that
fails is said once, and the feed goes on in memory.

**A lane for each character.** The home feed keeps each character's events apart. A lane has one post out at a time, so
its home gets its events in order, and up to `LANE_POSTS_MAX` (4) posts are out at once. A home that fails waits out its
own backoff and goes again in a post with the other failing ones, while every other lane goes on, during a drain as
well. A home that answers slowly, within the door's 5 seconds, holds its post until it does. A lane holds what its
home applied and has not stored. It asks the home to store, `keep` 1 in its mark, once it holds `LANE_HOLD_MAX` (60)
events or has held one for `LANE_HOLD_MS` (a minute), at the drain, and with what a gap sent again. A store ask
answered with no store waits out the lane's backoff.

**What leaves the file.** A record leaves it once its home stored it or did not apply it, read a new copy off the save
or held no character, and once the relay refused it or the queue's bound dropped it. `kept` can lag behind the copy as
stored, since a checkpoint or a measure stores it too: the lane then holds those events until its next store ask. The
bound, `HOME_FEED_QUEUE_MAX` (100,000), drops the oldest events not yet sent, down to 95% of it, and never one owed: one
the last run left, or one a home lost. After a post failed whole, a lane that holds events first sends the oldest alone:
the relay back may be an older one. An older relay's home stores each event it applies, so what the lane held goes again
first, and that home applies what is past its sequence.

**Sequences survive a restart.** The home feed keeps its producer and its sequence block in the mark file. It takes
sequences 10,000 at a time (`HOME_SEQ_BLOCK`), so a restart starts past every sequence the last run could have used.
What a restart sends again then applies once. Without `GS_FEED_DIR` the queues are in memory only, and a restart
loses what waits.

## Gains

A page asks its home for coin with a `gain` frame of one to sixteen claims (`src/net/realm/claimBook.js`). A claim
names a kind, an amount, an id the page mints, and a key where its kind takes one. The home answers each claim on the
claim book in memory, with no judge and no save sent. It answers `gained`, one answer a claim.

**The rules.** A kind caps one claim, by the character's level (`CLAIM_KINDS`). A key pays once while it lives: for
a set time on the held clock, or for good. Every gain together stays under a ceiling for an hour of held play
(`hourCeiling`), which drains as the clock runs. A claim over a cap or the ceiling is paid short. A claim asked again
by its id pays nothing more. A `lone` kind is its own key, whatever the page names. Starting gold (`start`) caps at
nothing: creation's purse is in the first save the vault takes (`realmnew`), so a start asked of a home has no cause.
Gold from a source nobody named (`misc`: the console's and the probes' door) caps at
nothing too, so it is paid only where the home watches.

**Kinds paid out of a server's record.** Under `claims on` a `held` kind is paid only out of what the server holds: a
quest's take, a receipt's roll for a bounty, a contract, a spoil or a deed, and a sale's room. A sale's room lasts
`SALE_ROOM_S` held seconds from the sale (`claimBook.js` `saleRoomed`). The hour's ceiling neither cuts a `held` kind
nor counts it, and its cap is that record's. The other kinds still share the ceiling, since part of each is the
page's word: `cache`, `misc`, `pick`, `prize`, `sea`, `start`, `take`, `trade` and `wager`.

**Load gifts** (`src/net/realm/giftBook.js`, `server/src/homeGifts.js`). A save from before a gift (the wallet, the
binder and its starter deck, the lockpicks, the Portal Stones, the Portal Book) is given it once as it is restored. The
page asks for each piece under the kind `gift`, by the gift's name (`src/systems/giftProofs.js`). The checkout writes
the gifts the checked-out save's marks owe into the prover's own book. The home takes in an owed gift's piece once,
and a stack by the gift's own count. A newborn's save carries every mark, so it is owed nothing.

**The Sigil Broker's wares** (`server/src/homeBroker.js`). The page asks for a ware under the kind `broker`, with its
day and slot as the proof (`sigilBroker.js` `makeBrokerSale`, `packWatch.js` `packBrokerSold`). Her stock is minted
from the day alone, so the prover mints the same ware and holds the page's to its print (`broker`). It takes
today's ware, or the day before's for `BROKER_LATE_MS` past midnight. The embers it costs go in the same read as her
payment (`br`): a used stack the home holds, let go for nowhere so they never come back, and kept as the prover's
credit. A ware spends its price of the credit (`embers` where it holds less), and each offer of a day is taken once.

**Her Panoply piece and a ware dismantled** (`homeBroker.js`, `server-account/src/panoplyServed.js`). The weekly
Panoply piece arrives as `panoply`, with its id as the proof (`packPanoplyGot`). The home mints the piece by that id and
holds the page's to its print. The account service then claims the account's sale of it, this week's or last week's, for
this character (`VAULT_PANOPLY_PATH`, `eg_sink.ci`). So one week's piece is proved into one character, once. A ware
dismantled is offered as used, marked `dm`, in the read that asks for its embers (`packDismantled`). The home lets
its own copy go for nowhere and gives the embers room by that copy's price, never the page's.

**A sigil's growth** (`server/src/homeSigil.js`). A held piece whose sigil drank Renown XP is told as a change of
the kind `sigil` (`sigil.js` `drinkSigil`, `packWatch.js` `packDrank`). The prover takes a rise of the sigil's XP
alone. The page earns that XP, and the account service bounds it at `RENOWN_XP_REPORT_MAX` a report and
`RENOWN_XP_HOUR_MAX` an hour. Each piece's rise is held to those bounds of held time, times `CATCH_UP_MULT`: a
report's worth banked, an hour's worth an hour. A rise past it is refused (`sigil`) and put back. Any other change
told with it is judged as before.

**An heir's estate** (`server/src/homeEstate.js`, `server-account/src/estateServed.js`). The estate paid at an heir's
birth is in its first save. One the line pays later (the mantle passing to a member already played) is a letter of
credit, claimed of the home as `estate`. The account service answers the estate the line's record holds for the
person the character was bound to at birth (`VAULT_ESTATE_PATH`). A home's first checkout writes that estate as paid
in the prover's own book. A claim is paid what the estate grew past the book, and the book moves to it. A character
of no line holds no estate.

**An estate claim kept.** With nothing grown the line's write may not have landed. Under `on` the claim is kept in the
prover's book (`k`, 16 at most) and answered `kept`. At the next checkpoint or seat after the write lands, the home pays
the growth once as a numbered change and marks the kept claims paid. Under `log` the page asks again.

**What it writes.** The coin is one numbered change. It waits in the owned copy, as the game server's coin does,
until a fold writes it into the save. The home stores its record and the copy in one write and leaves the save's
parts alone. The book rides the held clock as `cb`, so the vault's save holds it.

**The flags.** Each rule that spoke is counted on the home's record. The counts go out with the next commit, and
the vault files them in `claim_flags` in the same batch that moves the row, by account and character.

**The setting.** The relay setting `claims` (`CLAIMS` beneath it) is `on`, `log` or unset. Unset, the home answers
`off`. Under `log` it pays every claim whole and counts what each rule would have said, as `log-` and the rule's
name. On the beta, the stack writes `CLAIMS` into the relay's file when its caller names a value, and a run that
names none keeps what the file holds (`infra/realm/realm-stack.sh`).

**A session's mode.** A page sets up its claims features once, at its boot, from the mode its `ready` tells
(`src/scenes/realmHomeHost.js`). So the home judges each session by that mode and never harder
(`src/net/realm/claimSession.js`). A boot's hello names no change applied (`ca`). It writes the mode into the held
clock (`cm`), and the save carries it to the vault. A page booted under `off` is judged `off`. A page booted under
`log` or `on` is judged `on` only while the setting is `on` too, and `log` otherwise. A session with no boot on
record is judged as the setting says, but `log` where it says `on`.

**When the setting moves.** A setting that moves from a page's boot, other than from `on` down to `log`, leaves the
page 15 minutes under its boot's mode. Then the home ends the session with `reload` after its next kept checkpoint,
so nothing is left unsent. A session that sends none in the next 11 minutes is ended at its next frame, and its
reconnect is refused (`server/src/homeClaimSession.js`). Each end is logged as a `claims:` line. The page's reload
is a boot, judged under the new mode.

**A proof.** A claim, an arrival or a change of a piece's power may carry the server's proof of it, `pf`, of at
most 2,048 characters (`src/net/realm/proofBook.js`). Its kind picks its prover (`server/src/homeProofs.js`
`PROVERS`, one line a kind), which the home asks of every claim, arrival or change of that kind, proved or not.
The prover answers a proof's id and its coin (`c`), or a stack's count (`n`); a refusal (`no`) and its reason; or
nothing. A proved claim pays the proof's
coin, past every cap and the hour's ceiling, and answers `pv: 1`, so the page takes its own count off. A proved
arrival is the home's as a stock's piece is. Each proof is spent once by its id: the 512 newest of a kind are kept
in the held clock (`pv`), with the prover's own book (`b`, at most 4,096 characters).

**What the watching let in is marked.** Under `log` the home marks each thing it let in on the page's word alone:
a piece in the piece book (`un`, the 1,024 newest), a stacking kind's count (`uc`), and gold past what its rules
pay (`ov`): a claim paid past them, a pile not given up, a purse written higher, a marked piece's sale. The gold
mark is held to the gold the save holds, its banks and the gold that may come back with no word. Marks ride the
held clock in the save. Under `on` none is added, but where `UNPROVED` says `keep`.

**What nothing proves may be kept.** The setting `UNPROVED` (`keep`, else refused) is read by the relay's homes
(`src/net/realm/handOverLaw.js` `unprovedKeptOf`). Under `on` it makes a home take in what its piece rules would
refuse of a plain piece: an arrival no source proves, a quest's piece its take does not hold, a change, risen wear,
a save's forged or copied piece, and a risen stack. Each is marked as under `log`, so nothing kept is handed on.
Gear is held to the rules all the same (`pieceBook.js` `gearPiece`): a weapon that is no ammunition, armour, and any
piece enchanted or rolled, and a gem that holds a soul. So are gold, a piece past the game's bounds, a prover's
refusal and whether a piece is known. The log gives each kept piece its rule's reason in words (`keep kept
unproved:`, `keep save these:`).

**Every piece has a line.** In every mode the home logs one line for each piece a page tells it of
(`server/src/homeItemLog.js`, lines that start `items: <id>`): an arrival whatever its answer (`proved` and by
what, `kept on the word of the page`, `refused`), a change, a wear risen, a piece sold, put down or used, a grant
of the game server, and each piece a save's rule spoke of. A line says the rule and its reason, the room, the
piece as the page told it and the home's own copy, each at most 480 characters. One frame or save prints at most
24 lines and then a count of the rest.

**Nothing marked is handed on.** The setting `HANDOVER` (`on`, `log`, else off), read by the relay's homes and by
the account service, gates every hand-over to another player (`src/net/realm/handOverLaw.js`). A move that hands
value on, a trade or any route that takes the record `outbound`, refuses with `piece-unproved` where a marked piece
leaves or a marked kind falls below its marked count. It refuses with `gold-unproved` where the gold left is below
the marked gold. A pile another home asks for is refused the same way. Under `log` each is only logged
(`handover: <id> log <why>`).

**A refusal and nothing.** A prover that has no word on a thing, or throws, leaves it to the rules it had before.
A refusal, a proof spent before (`spent`) among them, is refused where the home holds the rules and counted under
its reason. Where the home only watches, it is counted as `log-` and its reason, and judged as before. `wait` says
the proof may yet come: the page asks again. A prover reads its own setting for how strict it is.

**Adding a proved kind.** A module of its own (`server/src/home<Thing>.js`) exports a prover: `gold(at, claim)`,
`piece(at, arrival)` or `power(at, change, was)`, each answering a word or null, at once or as a promise. Its one
line goes in `PROVERS`. `at` holds the environment, the character, its account, its level, the held clock's
seconds, the rooms it sits in, the claims setting, the save the home holds (`save()`) and the prover's own book. On
the page, a host gives gold its proof with `gainTold(entity, c, { kind, key, pf })`. It gives a piece its proof with
`proofTold(piece, kind, pf)` (`src/systems/proofTold.js`) as the piece goes into the lists, and the pack watch sends it.

**Made goods** (`made`, `server/src/homeMade.js`). What the account service makes for the character is proved by the
service's own signed words (`src/net/realm/madeGrant.js`). A crafted piece's product record is its word. A mix, a
withdrawal from the Stores, a carried harvest, a temper, a reforge and a try for a socket answer `mw`, a word the
service signs over the work, its goods and the work's time. The page tells the goods, or the changed piece, under kind
`made` with the words as `pf: { mg }` (`src/systems/madeWords.js`). The prover verifies each word with the service's
key, holds it to this character, has the judge mint what it names (`game-server/src/madeMints.js`), and matches the
piece by its print or the stack by its kind, its Potent share and count.

**A Potent stack.** A stack's kind leaves out a potion's Potent share (`potent`), so the prover reads it beside the
kind: a plain brew's word proves no Potent potions, and a Potent word no plain ones. The page sends a made stack's
rise as the piece its word was told for (`src/systems/proofTold.js`, `src/systems/packWatch.js`), so a Potent brew
among plain potions of its recipe arrives as Potent. Once held, the share is the home's at each checkpoint too (a
stack's power, under Pieces).

**A harvest's trophy and a joiner's mark.** A harvest's word names its trophy too, carried or not: a haul's fish by
the haul's key and the climate it was cast on, and a Trophy Hunter's mount by the hide the service gave. The judge
mints the mount of each beast that hide comes from, and the name is left out of the match, since the page names it
in its own language. A Master Joiner's piece made with no maker's name is marked by the craft's answer and not by its
record. A mark with no name is none, so the judge mints that piece beside the record's.

**Card packs** (`src/systems/card/cardPackActs.js`). Where a home holds the purse and its claims are `on`, a pack is
bought and opened as crafts: `cardPackBuy` (`q`, the counter's quality) from a tavern seat, and `cardPackOpen` (`w`,
the list) anywhere. The judge runs the pack's own functions on the home's copy, the opening on the home's seed, and
the home lays the pack and its cards on its save. The page lays the answer (`src/systems/card/cardPackAsk.js`). The
page reads the mode its home's boot told (`src/systems/homeClaims.js`); under `log` and `off` it buys and opens a
pack itself, at once, as before.

**A made good once.** Each good of a word is spent once, in the prover's own book (`madeBook.js`, the 96 newest).
One let go raises a floor to its word's time, and a work asked again answers the same word with the same time. The word
goes to the character that asked for the work: the same request from another of the account is answered with none
(`server-account/src/madeWords.js` `madeWordOf`, `test/net/madeword_character.test.js`). A change the prover proved
goes in the next frame, with the wear it left: a temper keeps the share of wear the piece had (`madeWorn`), so that
rise is no mend.

**An answer the page never heard.** A pack frame's answer can be lost on its way back, by a dropped socket or a
frame past the page's wait. The page then holds the crafted piece with no id and asks for it again, its record spent
already. A crafted piece is its own by its provenance, so the home answers that ask with the id it took the piece
under, and nothing is flagged (`unheardPieceOf`, `src/net/realm/pieceBook.js`). That is a piece with no id, the print
of one taken since the last save, which the home still holds. A save that comes first keeps the piece under that id,
and it stays taken so until a save holds the id. A copy is no second piece, since an id is kept once. Once a save
holds the id, a copy's ask is `spent`.

| Line | When |
| --- | --- |
| `gains: <id> <mode> paid N: <rules>` | A frame in which a rule spoke. |
| `gains: <id> prover failed: <why>` | A prover threw: the thing is judged as before. |
| `gains: <id> <mode> pieces: made <why>` | A made word refused: `forged`, `foreign`, `unlike`, `stale` or `spent`. |

## Pieces

A page tells its home what its character's lists gained with a `pack` frame (`src/net/realm/pieceBook.js`,
`src/systems/packWatch.js`): arrivals, changes of a held piece's power, and what it put down for others or sold. The
home answers each on its piece book in memory. The book rides the held clock as `pb`, under the same setting as the
gains.

**A save is held to the book** (`packSettled`). At a checkpoint, a single piece the home does not know is dropped, an
id is kept once, and a stack is cut to the home's count. A piece whose power changed with no word is put back as the
home holds it. A piece the home holds no copy of must carry the print the home recorded for it, or it is dropped. A
piece set out in a room is held to the same rules.

**A change taken is the home's copy.** Until the next checkpoint, a change of power the home took is its copy of the
piece, ahead of the save's. A later change is judged against it, and a refused one is put back to it. The page keeps
the print it asked, so a piece that changed again while its frame was on the wire is asked again, with its proof.

**A stack's power is the home's** (`stackPowersKept`). Beyond its kind and count, a stack has a power
(`stackPowerOf`): a Potent brew's share and a conjured stack's end, which merges and splits keep. At a checkpoint,
each power's count is at most what the home's save holds of it, past the room the home gave the kind. Each record
must be one the home holds of its power, or what a split of one mints, so a raised worth is no record of the home's.
Under `on` a changed record is laid as the home's, and units past their power's count stand as a power of the kind
the save leaves unused, or are cut (`item-stack-power`). Under `log` the page's copy is kept and counted
(`log-item-stack-power`). A count put down with its record is noted by its power (`ot`), so the save gives up that
power first.

**A stack row is the home's record.** A stack whose record is one the home holds is laid as that record too: the
grant's, the stock's, the roll's, or what a split of it mints. The page keeps only its count, where it lies (worn, in
the wagon, a quiver's slot), its locked and junk marks, its look and its times. Its wear stands only where it fell, a
stolen mark only where the page set it, and its name only where a record of its shape bears it. Wear, most wear,
enchantments, another name and a counter's marks set by the page's save are the record's again. Under `on` a wear
risen or a name given is flagged (`item-stack-row`), and the rest is laid quietly. Under `log` the page's copy is
kept and counted (`log-item-stack-row`).

**What leaves with no word is gone.** A piece or a count that a save no longer holds, and that the page did not say
it put down or sold, may not come back. The piece is dropped (`gone`), and the fall gives its stack no room to rise.
Only room the home gave stands: a grant, a shelf's piece, what another home gave up, and the character's own offer
taken back. An offer whose word comes after such a save is taken out of what is gone, so the one who picks it up
still gets it.

**What is put down leaves the save at once.** After an offer, a sale or a give, the home takes those pieces and
counts out of the save it holds (`handedOut`). So an act, a trade, the market and a vault never read them there. A
piece is offered as the page put it down where that only fell from the home's copy: a poison spent since the last
save.

**What arrives goes into the save at once.** Each arrival the home takes goes into the save it holds in the same
answer (`server/src/homeArrivals.js`): a bought piece, a body's piece the server granted, a quest's piece, one
another character gave. So the record the game server reads holds it, and the moved pack asks the seat to read
again. A single piece goes in under its id, as the home holds it; never the page's word on its power. A stack goes
in up to the room the home gave its kind, and that room is given back. It never joins a worn piece. A piece goes in
worn by nothing: what is worn is the game server's word (What is worn, below). The checkpoint that carries the piece
finds it held and counts it once.

**The record laid is the server's** (`server/src/homeServedArrivals.js`). A door proves an arrival; the home then
lays the server's own record of it. A place's stock answers each take's records (`ps`). A quest's minted piece keeps
its known flag and wear on its take (`pk`). A grant, a receipt's roll and what a character puts down for others are
kept in the piece book, so a home that starts again lays the same. A page that calls a piece known, or less worn, is
answered with the record (`it`) and counted as `item-arrival`. Room given as a grant's records counts at the
checkpoint by their power. Room with no record is no power.

**The records kept.** The book keeps stack records (`sr`: a tag, the stack's record, its count) and a piece's marks
(`pm`: a tag, its id, its print, whether it is known, its wear). A grant is tagged `g`, a put-down `h`, a receipt's
slot `s:` and the slot. Records of one tag, kind and print are one. A stack goes in only as its records, oldest
first. Room a prover or a quest's take proved is kept as a grant's record of the mint's own,
with none of the page's counter marks. At most `SERVED_KEPT_MAX` records and `SERVED_CHARS_MAX` characters are kept.
A grant past them goes into the save at once; another record past them is let go. A piece with no record goes in at
the least the server stands behind: not known, at the record's wear or `LEAST_WEAR`. Under `log` the page's row is
laid.

Under `log` nothing is taken but what the item law refuses, and each rule that would have spoken is counted as
`log-item-` and its name.

**The item law judges new pieces** (`heldUnchanged`). An arrival the game could not make is refused (`law`) under
`log` too. A page sends its held pieces again at a join. A single piece the home holds under that id, with nothing
gained, is the home's own, so the law does not refuse it there. The checkpoint's law judges a held piece instead,
holds the character, and staff may excuse the finding. A held piece that came back stronger is judged as new.

**A piece taken back is told.** When the home's answer takes pieces back out of the lists, the player reads one HUD
line (`src/systems/packRefusals.js`). It names the first piece, with its count for a stack, says how many more went,
and gives the reason: the item law (`law`), gold the character did not have (`gold`), a piece that had left the pack
(`gone`), one changed after it was put down (`changed`), one its giver never let go (`wait`), or no known source.
A save's settle that drops pieces marks its change `xs`, and the page names those pieces too (`save`: the server has
no record of them in the pack). A court's seizure is told by the court.

**A worn piece taken back comes off.** Every piece the home takes back leaves the doll as it leaves the lists
(`src/systems/packWatch.js` `packChanged`), as DFU's `RemoveItem` unequips it, and its armour is given back. A save
writes the lists alone, so a worn piece left on the doll would be drawn and counted all session, then gone at the next
load with no word.

**A round loosed is told.** Each real round a shot spends is out in the world, as a thing put down is. The game's
one door for a shot's round (`inventory.js` `spendAmmoFor`) tells the pack watch (`shotTally.js` `noteLoosed`,
`packWatch.js` `packLoosed`), which offers it to the home with its next read, the shots of one kind as one word.
So the shaft picked back up from a wall or a body is the character's own again, after a save too. A conjured
round tells nothing: it is never given back.

**What is no power.** A piece's print leaves out its wear, where it is worn, the player's marks, whether the
player has identified it (`isIdentified`), how it is worn (`variant`: a hood up or down) and the mark of a quest
foe's clone (`questClone`). A page changes those with no word, and a home that holds the rules puts nothing
back. Wear and a piece known have rules of their own (Known pieces, above).

**Wear.** A piece's wear (`currentCondition`: a blade's edge, a torch's burn, a camp kit's nights) is the
home's. The pack watch reads it every `PACK_POWER_EVERY` reads and tells what moved as `ws`, a piece's id and
its wear now, with the count of the page's last save (`n`). The home keeps the last word of each piece in the
book (`wr`, `wearVerdict`) and writes no save for it. A fold lays the told wear on the save's pieces
(`wearFolded`): every batch save and the logout's commit fold first, so the vault holds what each piece has
left. A checkpoint lays the words told after its save was taken over that save (`wearLaid`, `since`).

**Wear a big boss spent.** Where the game server rolls a big boss's blows, each cast from a piece reaches the
home as a `spent` event: the piece's id, the wear the server counted from and the wear left
(`game-server/src/bossBlows.js`, `src/net/realm/pieceBook.js` `wearSpent`). The home keeps it as told wear, laid on
its own copy and never over a page's save, since the server cannot know which save the cast came after. A page
that wore the piece as the server did saves the same wear; a save that kept it whole is set back, as any rise is.
A piece the page told more worn keeps the page's wear, and a piece mended past the server's count since it read
the record keeps the mend. The event names an absolute wear, so the same word told twice moves nothing.

**The record's revision, told to a big boss's court.** A big boss room that reads the record names where the
character plays (`rm`), and the home keeps the newest few such rooms in memory. Each time it stores a change that
moves the record the game server reads, it tells each kept room the new revision and never waits on the answer
(`server/src/bossRev.js`). A room is told a revision once. A home that restarts keeps no rooms until the next read
names one (Server-Combat.md, The home tells the court its revision).

**A rise of wear.** Wear falls freely. A rise the home was not told the cause of is the page's word: a told
rise is refused and answered with the wear the home holds, which the watch sets on the piece; a save's rise is
put back (`packSettled`, `wear`). Under `log` both are taken and counted as `log-item-wear`, logged once a
home. No mend is a judged act yet (a smith's repair, firewood, lamp oil, a recharge), so every honest rise
counts today.

**What stands in the world.** A camp kit pitched and a light set down leave the pack and stay the
character's. The piece itself rides the camp's record (`gear`, `survival/camp.js`) and the dropped light
(`piece`, `scenes/droppedTorches.js`), in the save's world and in each scene it keeps (`possessedItems.js`
`standingHolders`). So the home holds it there, under its id, and no rule speaks when it leaves the pack or
comes back. The pools list their standing pieces (`systems/standingPieces.js`) and the watch tells their wear
with the pack's: a night slept spends the kit, the burn spends the torch. A camp or a light stood again from a
save takes its wear from the piece.

**An arrival waits for its proof.** The game server tells the home of a grant up to a second after its page holds
the piece, and the page's watch reads the pack each second, so the page's ask often comes first. An arrival that
nothing proves answers `wait` from its first ask until `ARRIVAL_LATE_MS` have passed (`_late`), under either
setting. The page keeps the piece and asks again each `PACK_WAIT_READS` reads. A grant heard in between makes it
the home's own. After the wait it is refused as `source`, or counted under `log`. A wait is no rule's word: it is
neither flagged nor logged, and it gives nothing.

## What is worn

**A worn set is the server's.** A page tells its game server each worn set as it changes, on the room's socket
(`src/scenes/gsWearHost.js`, `wear`): each piece by its id with its slot, and the slots that hold a piece with no
id yet (`x`). It looks again twice a second, so a piece worn before its home named it is told once named. The
server judges the set on its own copy of the character (`src/systems/wearLaw.js` `wearVerdict`): each piece of the
copy's pack, each in a slot its rule allows (`equip.js`), no piece beside one held in both hands, and nothing new
that the class may not wear. A broken piece is the inventory's own refusal and is not judged here.

**It is laid at once.** A set that passes is laid on the seat's sheet through the equip table's own act
(`game-server/src/seatWear.js`), so its armour, attributes, resistances and held powers follow as on the page, and
the next swing, shot and foe's blow read them. A slot named in `x` stays as the server holds it. The room's other
seats are told what the character wears, read off the copy (`kit`), and draw it so. The home is told the set
(`wear`, `homeFeed.js`) and lays it on the save it holds, over the page's next checkpoint and slice too
(`_wornLaid`). Only the seat that plays the record is heard.

**A piece the copy lacks waits.** A set naming a piece the copy does not hold yet, bought or taken a moment ago,
waits while the record is read again each `WEAR_REREAD_MS`. A bought or granted piece went into its home's save when
it came. A piece taken out of the character's own storage or its wagon is in the save already, but not in its pack,
so that take asks a checkpoint at once (`src/systems/item/itemTransfer.js` `applyTransfer`). Either way the next read
finds it. Past `WEAR_WAIT_MS` the set is refused (`worn`, its reason and the server's set): the page lays the
server's set back and shows one line. A seat with no realm character has no copy, and its sets are let go. A seat no
relay's pass opened for (`seatPassGate.js`) waits too, and its room is told nothing of it until one opens.

## A place's stock

What a place holds is rolled by the game server with the game's own code (`src/net/realm/stockBook.js`,
`game-server/src/stock.js`, `stockRolls.js`), on dice seeded by the list's name. A page asks its home with a `roll`
frame. The home adds the seat the relay told, the character and its level, and asks the stock on the judge's door.
A piece that arrives in a pack is the character's once the stock gives it up (`server/src/homeStock.js`). Under
`GS_MEMORY=on` the stock is kept on disk (Over a restart); with it off, a restart stocks every place anew.

**A shelf's region.** A shop's shelf is rolled with its building's region (`place.regionIndex`). An Alchemist's then
stocks each ingredient by its homes and sells Alchemy's own goods (`src/systems/alchemistStock.js`; Potion Mixing,
"An Alchemist's stock").

**Each character's copy.** A shop's shelf and a stranger's cupboard are rolled once a day on the place's own dice,
at the asking character's level and gender (`copiedSource`). Each character is handed its own copy of that roll, as
each page once stocked its own. A piece bought or taken leaves that character's copy alone; nobody else's shelf
changes. A copy keeps only its counts beside the roll, so a crowded shop stays light. The pieces the page's mods add
are drawn on the same dice, so a list rolled a second time in its day is the same list.

**A theft on a copy.** Under `skills:server` the home asks the stock to judge a theft (`theft` with the pieces as
asks, `game-server/src/stockTheft.js`). A counter's pieces must stand on the character's copy, and an unseen theft
takes them for nothing. A cupboard's are the pieces its copy gave up, each judged once: the mark is kept with the
list (`stockKeep.js`), so a restart judges none again. The quality is `shopQuality`, the stock's own, not the building's that a page
reads, so a theft's chance can differ by a few points from the one an offline page rolls.

**Over a restart.** Under `GS_MEMORY=on` the stock keeps each list in `GS_FEED_DIR/stock`
(`game-server/src/stockKeep.js`): a roll whole, and a character's copy as its counts beside the roll it copies. A
list is written when it is rolled and each time it gives a piece up, in batches `STOCK_KEEP_MS` apart on the
judge's thread, and the stop writes what waits. A file holds one sky day's lists, and goes once that day is two
days past. A start reads today's and yesterday's, the last line of each list standing. So a piece taken stays gone,
and a piece the page showed before the restart is still there to buy. A town's yards keep nothing: they never sell
out. A line that does not read is left out, and the start's one line says how many.

**Bought at the door.** A piece bought just before the character steps out reaches the home after the relay told
the leave. Its home keeps the buildings the character left in the last `STOCK_LEFT_MS` (`server/src/homeLeftRooms.js`).
A shelf's or a cupboard's take that the newest seat cannot give up is asked of those, the newest first, with the gold
the frame's other takes left. A search's find is never asked there.

**What a place holds.** A page names a list by its place among the building's shelves, cupboards or searchable
things. The stock reads those from the game's files (`game-server/src/stockPlaces.js`, `stockRolls.js`
`stockNowhere`): a Bay building's shop shelves and cupboards as its interior build sorts them, and a dungeon's
searchable things in its build's order. A list past them, of another kind, under a type the files contradict, or a
shelf where the files stand no shop is an empty list. Above ground the game searches only a graveyard's stones. A
block a town pack replaces (`packBlocks.js`), a place past the Bay and a graveyard's stones are not read: there the
page's index stands within its kind's most. A guild's shelf asks no membership yet.

**A potion seller.** A counter shelf of an Alchemist or a general store, and a hall's Buy Potions, read their seller
(`game-server/src/sellerPlaces.js`): the quality its town's draw gives the building, and the town's blocks. A Bay
town whose key names no town pack is read off the files as they stand. Any other is read under the packs its key
names, and a town past the Bay off its place host. Each seat's read is kept. Its potions are brewed at its grade
(`bible/06-Systems/Potion-Mixing.md`).

| Kind | What it is | Whose | Named by |
|---|---|---|---|
| `shelf` | a shop's shelf, paid for | each character's copy | the day |
| `house` | a stranger's cupboard, taken | each character's copy | the day |
| `guild` | a guild's shelf, paid for | each character's own | the day |
| `yard` | a town's stable and wagon yard, never sold out | everyone's | the day |
| `search` | what a search of a crate, a chest or a grave turns up, taken | each character's own | the search's period |
| `treasure` | a tavern's or a guild hall's treasure pile, taken | each character's own | the day |
| `camp` | a World of Daggerfall camp's pile, taken | each character's own | the day |
| `rite` | the casket of a broken rite, taken | each character's own, wherever it stands | its breach |

**When a list does not come.** A shelf opened before its list came is handed empty and fills when the list comes.
The page asks again every `STOCK_AGAIN_MS` while the home refuses, or answers null for a list the stock could not
roll, `STOCK_TRIES` times at most (`src/systems/stockLists.js`). When the asks end on a list the game holds, the
console says why and the player reads one line a building (`realm.stock.away`). The next open asks again. The home
logs a roll the stock did not answer, with why (`server/src/homeStock.js` `askStockWhy`), one line a minute at most
for a character. The game server logs a list that stands nowhere, with the page's type and the files' (`ft`). It
also logs a roll that failed on its thread and an ask turned away for its shape. A list that stands nowhere is kept
empty all day, so its line comes once.

**A scene's own container.** A treasure pile, a camp's pile and a rite's casket are rolled by the chain the page
rolls them with (`src/systems/loot/pileRolls.js`, `riteChest.js`), at the stock's Luck. A treasure pile stands only
at a marker the building's files hold, in a tavern or a hall of the Thieves Guild or the Dark Brotherhood. A camp
is named by its marker's site (`stockLists.js` `campStockSource`), twice the matrix under a Bounty. The page lays
the server's list (`stockPile`) and rolls its own only where no server stocks. A camp's site and its Bounty, and a
hall's guild, are the page's word, bounded by the kind's most.

**A rite's casket.** A rite's casket is one a character a breach, the same wherever it is asked. The page names the
breach by its gate number (`n`). The stock rolls a casket only while that breach's circle stands, or within a minute
after (`game-server/src/stock.js` `riteChestAskable`). Each theatre's breach is its own, so two breaches on one day
hand two caskets. The casket's pile waits, empty, for its list, and an empty list is a casket already opened
(`src/scenes/riteHost.js` `chest`).

**Coin off a list.** Gold taken off one of the server's lists is claimed by that list (`stock` with the list's
name, `src/systems/stockOrigin.js`). The home asks the stock to give that many coins up there, as it asks for a
piece, and pays what it gives up, once a claim (`server/src/homeStockCoin.js`). A claim the stock did not answer
waits, and the page asks again. Where the home only watches, it pays and counts each refusal (`log-stock-coin`).

**The stock's law.** `stockLaw` (`STOCK_LAW`) names words joined by commas, or `all`; unset, none holds. `takes`:
coin taken off a container no list names pays nothing and gives the purse no room. `wagers` and `sea`: a game's
winnings and a sea sale, which no server holds yet, pay nothing; the stake or the goods paid out come back as the
purse's own room. `prizes`: a sea fight's prize and a chart's cache pay nothing (below). `buys` and `sales` price a
counter (below). Where the home only watches, each bare claim is paid and counted (`log-no-proof`); where it holds
the rules, it is refused (`no-proof`).

**A sea fight's prize.** No server sees a sea fight: the page that stands a sea sails its ships and reports a prize.
So a taken ship's hold, a sunk ship's cask and a cache's lots are the page's word. Their gold is claimed as `prize`
(`src/systems/prizeOrigin.js`), never as a container's `take`, and goes into the purse even at the helm. A prize
ship sold at a yard is claimed so too. `prize` is a soft kind, bounded only by its ceiling and the hour's. A
treasure chart's cache is claimed as `cache` with its chart's key: paid once a chart, at the chart's own sum
(`src/systems/naval/cacheGold.js`). Whether the chart was found is the page's word. A hold's pieces are `find`
arrivals, which `claims on` refuses.

**A realm character's wagers.** A realm character plays a tavern's regulars for fun (Hold'em, Iliac Hand and The
King's Gambit: `friendly` wherever the realm acts), so no stake leaves its purse and no `wager` is claimed there. Gold
at a card table is the relay's gold table: the account service holds the stake, the relay deals, and its signed
cash-out pays the bank account. So `wagers` refuses nothing a realm character wins at cards. It does refuse the
arena bookmaker's collected winnings, which are claimed as `wager` on the page's own book.

**The character's own storage.** A cupboard of the character's own house, a placed chest, a ship's store or a
companion's pack is no stock kind. The home counts the coin in it with the purse (`homeChange.js` `countGold`).
The window that opens such a list marks it (`src/systems/ownStorage.js`), and coin taken out of it is told as moved,
claimed of nobody. A checkpoint weighs the purse and the storage together against the home's count. A page that
marks a stranger's pile as its storage is cut to that count and flagged (`purse`). A piece taken out of it into the
pack asks a checkpoint at once, as one out of the wagon does, so the game server finds it in the pack (What is worn).

**A counter's price.** A shelf's roll names its counter's terms: the shop's quality that day and the region's
index on the world's price walk (`stockRolls.js` `counterTerms`). The home's `rolled` frame carries them as `qy`
and `pa`, the page's session hands them on with the lists (`realmHome.js` `rollAnswer`), and the page lays them on
the building (`stockLists.js` `termsLaid`), so its trade window prices at them. Terms the home did not name are not
laid. Under `buys` the home names the character's Mercantile and Personality as its save holds
them, and the stock charges a shelf's piece what the window asks at them (`src/systems/counterPrice.js`), or what
the page paid past it. The roll also names the region and a guild's hall (`rg`, `gf`), so the stock reads the
holiday that region keeps on the sky's day and halves a piece where the window halves it (`stock.js` `holidayAt`).

**A restart told.** Before a deploy restarts anything it asks the relay's door `/v1/restart` with the seconds until
the restart and what restarts, under the vault's key, which only the box holds (`server/src/restartNotice.js`). The
door hands the word to the hub's bus, which sends every named socket `{ t: 'restart', s, w }`, through the shards as
any line goes. The page's link says the line in the chat (`src/net/restartSoon.js`), and the checkpoint clock asks one
checkpoint at once (`onlineCheckpointClock.js`). The deploy waits those seconds when anyone is on, and tells the door
once the restart is done (`Server-Update-Notice.md`). A caller with no key, or with a word out of the law, tells
nobody.

**Sheet music.** A foe the character struck down may drop a sheet (`src/systems/musicBox.js`). The home rolls it on
each kill the game server tells it, at the game's own chance on its own dice (`server/src/homeSheets.js`). The tune
is one the save's music box does not play and no list the save holds has a sheet of (`possessedItemLists`), picked
evenly. Once every tune is played or held, no kill drops a sheet. The sheet is minted under an id of the home's,
laid in the save's pack and told as a numbered change that adds it, with the word `sheet` for the page to say. Where
a home holds the rules the page rolls none of its own (`sheetServed.js`). Its own roll follows the same rule over the
pack, the wagon and the Materials Bag.

**Portal Stones.** A shop's keeper sells them for Welkynd Shards as a craft, `portalBuy` (`n`, how many) from a
building's seat (`src/systems/portalActs.js`): the judge runs the stone's own sale on the home's copy, so the shards
go and the stones come in one answer. The page asks it where a home holds the purse (`portalAsk.js`) and runs the
sale itself elsewhere.

**A round loosed.** A real round that leaves the pack with a shot is told to the home as a bare count gone
(`packWatch.js` `packLoosed`), and the count the watch reads against falls with it, so a shaft picked back up before
the next read is told as an arrival beside the shots. The home takes a bare count for as many as it can account for
(`pieceBook.js` `offerVerdict`): a shaft loosed, picked up and loosed again inside one read is told twice and left
once. A count sold, used or put down with its record is all or none. A checkpoint holds a stack's room to the grants'
records and to the records of what the character handed out (`homeServedArrivals.js` `servedForSave`), so a shaft that
came back in the frame that told it gone is kept at the save.

**A yard's piece.** A town's Stable and Wagon Yard stand in its streets, which are cells of the open country, so a
buyer there sits in no town's room. The page names the yard and its town with the piece it bought (`at` `yard:0` or
`yard:1`, `tn` the town's map id: `stockOrigin.js` `yardCounterNow`). The home hands the town on with its ask
(`stockBook.js` `yardAskOf`), and the stock rolls that town's yard for it wherever the buyer sits
(`game-server/src/stock.js`), at most four towns an ask. The piece is matched by its print and charged the yard's
price. Where the buyer stands is not held to the town: a yard's goods are everyone's and never sell out.

**A yard's day.** The page mints a yard's stock as its counter opens, on the sky's day (`worldModes.js`
`openYardCounter`), the day the stock rolls it on. The stock rolls the named town's yard for the day before and
the day after as well (`YARD_DAYS`), so a counter open as the day turns still sells what it shows. A horse's
price follows the player's horse care setting, so the stable holds each horse at both prices
(`game-server/src/stockRolls.js` `townYard`).

**The least a purchase costs.** The page marks a counter's piece with the price paid for one and the value it was
priced on (`tradeModes.js` `markCounterBought`). The home reads those marks on each arrival no record of its own
explains, and weighs the frame's purchases as one lot (`server/src/homeCounterFloor.js` `counterFloors`). A lot
marked under the least any counter could ask costs that least. The home does this where it only watches as well. The
least is a share of the value, `COUNTER_LEAST_SHARE` for a shop and `YARD_LEAST_SHARE` for a horse or a cart, and
never under a gold a piece. Both shares stand under every price at the best haggle, the poorest shop, the lowest
index and a festival, so no honest price is touched. Where the stock names a higher price, that one is charged.

**How the least is charged.** What the page did not pay leaves the home's count at once, coin first and then paper,
and is told as a numbered change (`counterCharged`), so a save taken before the page heard it holds it too. The
answer names what one piece came to (`paid`), and the page raises the piece's mark to it (`packWatch.js`
`chargeMarked`), so it resells for that. Where the purse is short the piece is refused for `gold`, and a stack goes
back to the count the home holds. The character's flags count each charge (`counter-floor`), and the home's log says
the sum. A piece with no counter's mark is judged by the pieces' own rules.

**A counter's sale.** Under `sales` the home asks the stock what the building's counter pays for each piece sold
there, at the newest terms or the middle ones where none came (`game-server/src/stockSale.js`). The counter is the
building the character stands in, else the last one it stood in (`server/src/homeCounter.js` `counterSeat`), since a
page tells its sold pieces a read after the sale. The home pays that price in the frame that takes the pieces, as a
numbered change (`salesPaidAtOnce`). The page's own claim for the sale is answered at once and pays nothing
(`saleClaimsAnswered`), so the page takes its own count of the coin off. The relay never prices a lot itself. A
piece no counter priced is not taken: it stays the character's, and the home's log says why. The answer names it
(`un`), and the page puts it back in the pack and tells the player (`packWatch.js` `unsoldBack`).

**A search.** The page's press asks first (`stockLists.js` `searchAsks`, `searchRoom.js` `waits`), and runs again
when the word came. The stock rolls the outcome (a foe, a find, nothing) and the find's pieces as the page's own
search does (`rollSearchOutcome`, `mintSearchFind`), at the dungeon's own tier or a Cemetery's for a graveyard.
The page acts that outcome out and shows those pieces. It rolls none. A find stands `SEARCH_PERIOD_MINUTES`, the
time the searched thing rests. It is asked at any seat: a dungeon, a building, a town or the road's cell.

**A find is its searcher's own.** The room hears nothing of a search the server answered (`searchFound`), so each
of a party searches for itself, and no partymate's crate is locked by it. A take names its list (`search:<i>`) and
only that list gives it up. A piece whose list the page lost is asked at the same seat with no name. Where no
server stocks, the search is the page's own and the room's, as before. In a Bay dungeon the kind of thing searched
and its place among the room's are held to the dungeon's own (above); elsewhere they are the page's word.

## Steps

A room judges how fast a realm character moves (`src/net/realm/stepLaw.js`, `server/src/stepWatch.js`). Each pose a
town, a building, a dungeon or a world cell takes is read against the last from that socket. An allowance fills at the
ceiling of what carries the body (on foot, riding, flying) and each step spends its length. A climb counts with the
run; a fall is never judged. A halo's socket is not watched: the cell whose cover holds the pose is.

**The character's own pace.** The ceilings are the character's own top speeds with `STEP_HEADROOM` over them
(`stepCeilings`). The judge on the game server works them out (`PACE_KIND`, `game-server/src/character.js`
`recordPace`): it restores the save the home holds, as a seat's record is restored, and runs the game's formulas on
it. So the Speed attribute, the Running skill, what the character wears, the effects on it and its powers all count,
and a skill mastered past 100 counts as the game counts it. The run on foot is `runSpeed` with Athleticism's stride
(`runStrideOf`); the gallop is the ride
base on the best horse there is. Flight and a boat have no pace of their own yet: a body that flies or stands
aboard is held to `wing`. Until a pace is known, the game's top speeds stand (`STEP_MPS`).

**The jump.** The pace carries the speed the character's jump leaves the ground at (`jump`): its Jumping,
Athleticism and a Jump spell on it. A step costs its run across the ground or its rise, the greater. A rise is
allowed as fast as the body runs, since a slope climbs so, or as fast as the jump where that is more.

**The sky.** The Firmament's tree is the account service's. The vault hands the home the tree packed, with a
checkout and with a peek, and a peek that asks for the sky alone reads no save. The home sends it to the judge beside
the save, and the judge folds the sheet again under that sky (`servedSky`, `src/systems/firmamentPowers.js`), so a
star's Speed and Running count. The home's record answer to the game server carries the tree too (`firm`), and so
does the account service's seat read, so a seat's sheet plays under the same sky (`Server-Combat.md`, The sky).

**How a pace stays fresh.** A room asks the home each `STEP_PACE_MS` while the body moves. The home answers what it
holds and never waits. It asks the judge again when its save or its sky is not the one the pace was read off, at
most each `PACE_ASK_MS`, and at each checkpoint while a room is judging. It reads the sky again from the vault at
most once a minute.

**The sheet's slice.** A buff cast or a piece put on must reach the home before the page's next save. The page
works out its own pace about once a second with the judge's formula (`src/systems/sheetPace.js`,
`src/systems/sheetWatch.js`). When it or a Fortify spell on the character moved, the page tells the home a `sheet`
frame: the pieces worn by their ids and the effects on the character (`src/net/realm/sheetSlice.js`). Both are the
page's own fields, which its save brings anyway. The home lays the slice on the save it holds, reads the sky again
and asks the judge at once. A save the page took before the slice is older than it, so the home lays the slice over
that save too. Where a game server judged what the character wears (What is worn), its set stands over the slice's.

**The hold.** A step past its allowance is not counted at once. The room holds it for `STEP_GRACE_MS`, asks the
home for the pace again (at most each `STEP_REASK_MS`) and judges the step again under the ceilings in force when
the hold ends (`stepOver`). So a step run on a buff that reached the pace in that time is not counted.

**The allowance.** It holds two seconds' run and `STEP_SLACK_M`, or the whole of a longer gap. The slack is the
allowance's, once: it is no part of each step.

**What the page says.** Each time the game itself puts the body somewhere (`PlayerMotor.spawn`: a teleport, a door,
a load, a respawn), the motor tells the page's session, which counts it. Every pose the session sends carries that
count as `jp` for `STEP_SAY_MS` after, and the top pace of an accelerated journey as `tv` for as long
(`src/net/stepSay.js`, laid on in `_poseOut`). A page with nobody near says one pose a minute, so each word is said
for longer than that. Across a gap past `STEP_SPARSE_MS` the riding ceiling stands, whatever the pose at its end
says. A server's motor has no session and says nothing.

**The verdicts.** A step within its allowance is `ok`. One past it is `fast`, or `jump` past `STEP_JUMP_M`. A pose
whose `jp` moved is `told`: a jump the page declared. A gap past `STEP_GAP_MS` starts afresh. A pose's word that it
stands aboard a boat or on a moving piece frees it of nothing.

**A journey's pace.** The pace a pose says multiplies its ceiling, but it counts for no more than the room allows
(`paceCapOf`, `src/net/realm/paceLaw.js`). That is the server's own knowledge: `STEP_PACE_MAX` in a world cell,
`TOWN_PACE` in a town's room, `IMPERIAL_PACE` in the Imperial City's, and 1 in a building or a dungeon, where no
journey runs. A held step keeps the pace its pose said, and is judged again under the cap.

**What the cap does not hold.** The world's host keeps every outdoor place in a world cell, a town's streets too,
so outdoors the cap is the game's top. The lower paces the page keeps there (off a road, on a town's streets, in
the open zone, near a foe or a stranger, under a load) are not the server's yet: it holds neither the roads, the
towns' streets, the zone's outline nor the foes.

**A body another carries.** A wagon's rider and a boat's passenger move at their carrier's pace, and their own
pages run no journey. A step past its allowance is the carrier's to answer for when another character's body in
the room stands near (`CARRY_NEAR_M` and `CARRY_LAG_S` of the step's speed), moves at least `CARRY_SPEED_SHARE` of
that speed, has no step held against it, is not put back, and was carried by nobody in the last `CARRY_ALONE_MS`
(`carriedBy`). So two bodies never explain each other, and a body that stands carries no one. The carried body's
home hears the carrier's pace beside its place for `STEP_SAY_MS` after.

**What is counted.** The room counts `told`, and `fast` and `jump` once their hold has ended, and tells the
character's home at most once each `STEP_TELL_MS`. The home keeps them as flags: `log-step-fast`, `log-step-jump`
and `log-step-told` where the rooms only watch, and `step-fast`, `step-jump`, `step-told` and `step-back` where
the rule is held.

**Putting a body back.** Where the setting is `on`, a step still over when its hold ends is one the character's
stats do not explain. The room pins the body at the last place it stood with no step held against it and says
`{ t: 'back', p }` to its socket. A pose of a pinned body is not kept by the watch and reaches nobody until one
stands within `STEP_PIN_M` of that place. The word is said again at most each `STEP_REPIN_MS`. A declared jump
does not free a pinned body.

**The page obeys.** The session keeps where the live body stood beside each pose it said (`poseTrailed`,
`src/net/stepSay.js`), less the shifts of the floating origin (`PlayerMotor.origin`). At its own room's `back` it
places the body where it stood when it said the pose nearest the one named (`stepBack`), as the game places it.
The live body is the motor that stepped last (`liveBody`), so each mode's motor is served and no host is edited.

**Declared jumps.** A page may declare `STEP_TOLD_MOST` jumps in `STEP_TOLD_MS`. One past that is judged as any
other step. A declared jump longer than `LEAP_LOCAL_M` is told to the character's home, which checks it against
what the server knows (Landings, below).

**The setting.** The relay setting `moves` (`MOVES` beneath it) is `log`, `on` or unset. Unset, no pose is judged.
`log` counts and puts nobody back. On the beta the stack writes it as it writes `CLAIMS`.

| Line | When |
| --- | --- |
| `moves: <id> <mode> in <room>: fast N, jumps N, told N, put back N, M m over, top V m/s, held to F on foot and R riding` | A room's tell that the home kept. |

## Landings

The home of a realm character keeps the map pixel the character last stood in (`src/net/realm/leapLaw.js`,
`server/src/homeLeap.js`). A landing is the server's word of where a pose stands, and the home decides whether it
knows why the character is there. What nothing explains is a warp.

**What a room tells.** Each ask of the pace says where the pose stands (`server/src/stepWatch.js`): the room, the
kind of landing and, in a world cell, the map pixel read off the pose. The kinds are `first` (a socket's first
pose, or the first after `STEP_GAP_MS`), `told` (a declared jump longer than `LEAP_LOCAL_M` in a cell, with its
metres) and `seen` (the place of a body as it moves, each `STEP_PACE_MS`, and a pose that says a death). A place
room names no pixel: the home asks the judge where the room stands (`PLACE_KIND`,
`game-server/src/actVerdict.js`), once a room for the relay's life (`askPlace`, `server/src/homePace.js`). A room
the files do not place is not judged.

**The leap book.** It rides the held clock as `lp`: the pixel the character stands in (`s`), the anchor the home
saw it lay (`a`), and with the time of each the last journey's end (`j`), the far end of the last portal it opened
(`p`) and where it last said it died (`d`). The book goes to the vault with the save, so a new sitting starts from
the pixel the last one ended in. It also keeps the land past the Bay its pixels stand on (`w`,
`src/world/tamriel/landLaw.js`). A book from an older land judges its next landing `start`, since a save from that
land is carried to a town as it loads (`Tamriel.md`).

**What explains a landing.** `landingJudged` answers one of these, in this order.

| Verdict | When |
| --- | --- |
| `start` | The home never heard a place for this character, or its book is from an older land. |
| `near` | Within `LEAP_NEAR_PX` and the ground a body covers at `LEAP_MPS` in the time since the home heard its place, at most `LEAP_GAP_MS`. A declared jump covers no ground: it is near only when no longer than `LEAP_LOCAL_M`. |
| `journey` | Within `LEAP_NEAR_PX` of the end of a journey the home kept in the last `LEAP_JOURNEY_MS`. |
| `portal` | Within `LEAP_NEAR_PX` of the far end of a portal the character opened in the last `LEAP_PORTAL_MS`, or the hub holds a portal open from where it stood to here. |
| `anchor` | Within `LEAP_NEAR_PX` of the anchor in the book. |
| `fall` | Within `LEAP_HAVEN_PX` of where it said it died in the last `LEAP_FALL_MS`. |
| `paced` | Ground covered only at the travel pace the room counted: the pose's own under the room's cap, or its carrier's. |
| `warp` | Nothing above. |

**A journey.** When the home keeps a `journey` act it keeps where the journey ends (`clockJourneyed`), so every way
that goes by that act is known: a ship's passage, the carriage, travel to a party's leader and a wagon's rider.

**A portal.** A page that spends a stone on a portal tells its home at once (`src/systems/portalSay.js`, from
`standPortal` in `src/scenes/portalStoneHost.js`): a `portal` frame with the far end's pixel and the count of the
last save it took. The portal pool itself says nothing, since the Elite Gates' call opens a portal with no stone.
Any traveller may step through another's portal, so a home with nothing else to explain a landing asks the hub.

**The stone.** The home takes one portal stone out of the save it holds, keeps the far end in the book, and tells
the hub the portal stands open from the pixel the character stands in (`server/src/portalRing.js`). A save the
page took before it spent the stone still holds it, so the stone leaves that save as the home takes it. A save
with no stone opens no portal: the home answers `stone` and counts it.

**An anchor.** The anchor is the page's field. At each save it takes, the home looks at the save's anchor
(`leapAnchored`). The first look takes it as it stands. After that a new anchor is taken only within `LEAP_NEAR_PX`
of where the character stands. One laid elsewhere is counted once, and the book keeps the last anchor it saw.

**What is counted.** A warp is the flag `log-step-warp` where the rooms only watch and `step-warp` where the rule
is held. An anchor laid elsewhere is `step-anchor`, and a portal with no stone `step-stone`, each with `log-` before
it where the rooms only watch. No body is put back for a warp under either setting.

**What the server does not know yet.** These moves are the game's own and land as warps: the Mages Guild's
teleport, a quest's teleport, the move to the character's own ship and back, the voyage to Veilhaven, a vampire's
crypt, the unstuck command outdoors and a staff member's pull. A death is the page's word. Each becomes known when
the server keeps the act behind it.

| Line | When |
| --- | --- |
| `moves: <id> <mode> landed in <room> by <verdict>: <from> to <at>, N px, <kind>` | A landing that is not `start`, `near` or `paced`. |
| `moves: <id> <mode> portal opened from <from> to <to>` | The home spent a stone for a portal. |
| `moves: <id> <mode> portal to <to> with no stone held` | A portal told with no stone in the save. |
| `moves: <id> <mode> anchor at <pixel> laid while it stood at <pixel>` | An anchor the book did not take. |

## Quests

The home decides what a quest pays (`src/net/realm/questBook.js`, `server/src/homeQuests.js`). It keeps a quest
book on the held clock (`qb`), so the book is read with the save at the hello and written with it. No act of a
quest reads or writes a store.

**A take is a live change.** A book that moved since the save's clock goes into the save at the next commit, as a
use does (`_folded`), stamped save or not. A take, the steps it saw and what it paid are then in the vault's
record. A page that goes with no checkpoint (a crash, a closed tab, a lost link) finds them at its next boot. A
reward paid before the crash is not paid again, and a take the page never made is still refused.

**The seed.** The book holds a seed and the number of the next roll. The home says both in its `ready` frame
(`qs`). A quest's items are minted on dice named by the seed, the roll, the script and the item's symbol
(`questDiceName`). The page mints on them as it parses the script (`setQuestItemDice`, `src/systems/quest/item.js`,
set by `src/systems/questHome.js`), so an offer shows the gold the home will pay. Each minted item carries its key
(`questKey`: script, roll, symbol).

**A take.** As the machine starts a quest (`startQuestImmediate`, and a shared copy's arrival), the page sends a
`quest` frame: the script, the roll, the questor's faction, the questor's guild where the character is a member,
and the region's prices. The home asks the judge to mint the script's items (`QUEST_ROLL_KIND`,
`game-server/src/questRolls.js`) on its own seed, with the level it holds. The guild counts only where the save
the home holds has the character a member, at no higher a rank than that save says (`questAskOf`). The home keeps
the take: each gold item's coin and each piece's print. Its answer carries the mint, and the page lays it over its
own items where they differ (`questMintLaid`).

**The judge's scripts.** The judge reads the pack's scripts off the disk as the page reads them: DFU's with the
port's patches, the mods', the questlines' and the starts', with the questlines' branch on (`questLines`). It makes
each `Item` line with the game's own `Item`, so the same code mints on both sides.

**Gold.** Quest gold is the gain kind `quest` with the item's key. The home pays it out of the take
(`questGoldLeft`, in `claimsWorked`): what was minted, across every claim of that item (`QUEST_GOLD_FACTOR` is 1).
A questline outcome's gold over the mint is the page's word, and is not paid. A quest's settling claims its gold as
a whole (`*`), paid only out of what is left of an item it began to pay. Gold with no key, or no take, is paid nothing. Both ways gold reaches the purse name the
key: `get item` (`questGold`) and the reward's pile (`coinTaken`, `src/systems/item/itemTransfer.js`).

**Pieces.** A piece that carries a quest's key arrives as kind `quest` (`src/systems/packWatch.js`). It is proved
when the take holds a piece of that symbol with that print (`questPieceProved`, `questArrivals`), once. The marks
a quest leaves on a piece (`questItem`, `questUID`, `questSymbol`, `questKey`, and `questClone` on one taken off
a quest foe's body) are no part of its print. A piece a quest takes out of the pack is told as put down
(`packPut`, from the world host's `removeItemFromPlayer` and `releaseQuestItem`), so one the quest hands back,
or a reward's window offers again, is the character's own when it returns.

**The end and the bounds.** The page says `end` as a quest is tombstoned, and the take is over: what it had not
paid is gone. A script is taken once at a time, on the roll the book is at or `QUEST_SEED_BACK` behind it, and a
roll of a script is taken once. A script taken again ends its old take. A book holds `QUEST_TAKES_MAX` takes.

**Quests from before.** The first time a home makes the book ready it takes in the quests the save holds as they
stand (`questsAdopted`, roll `QUEST_OLD`): each gold item not yet paid and each piece.

**The steps.** A take pays a reward the moment the server holds the steps its script asks for it
(`questStepsDone`). There is no clock. At the take the judge reads the script's tasks (`questSteps.js`) and names,
for each reward, the facts the server holds: a kill of a foe kind (`k16`), the seat the quest was taken at (`q`),
another building (`b`) or a dungeon (`d`) sat in since, and a quest piece packed (`i:_sym_`). The take keeps them
(`st`), with the kills told since (`kt`, one kill is one take's) and the seats (`tr`, `sb`, `sd`). A step the server
cannot see, such as a clock, a foe only hurt, or a `not`, asks nothing. Under `log` gold asked before its steps
pays and counts `log-quest-steps`.
A mate's kill the game server saw the character stand beside (`beside`) is a kill of the take's too.

**A quest taken late.** A new character's start quest is begun as the game starts, before the page has heard its
home, and a save may hold a quest begun so. Such a quest has no roll and its pieces no key, so the home knows no
such quest. Once a home is heard the machine has it taken (`questHome.js` `questAdopted`, each
`SPINE_CHECK_TICKS`): it draws the next roll, each piece takes the home's key, and the home's mint is laid over
them, a piece of the same print keyed too (`questMintLaid`). A quest that mints no piece draws no roll.

**A kill said.** The home's log says each kill a character with a take that counts kills was told, and the take
it counted for, the oldest that wanted its kind (`homeQuests.js` `questKillsWord`). The game server's log says
each quest foe that fell and to whom (`foes.js`).

**The questor's seat, and the end.** The questor's seat is its building, in a private copy of it too: an instance's
tag is read off both keys (`publicRoom`, `seatedAt`). A script gives its reward and ends in one task, and the page
hands the gold over as the player takes it, so the quest's end reaches the home before the gold's claim. At a won
end the gold the take never began to pay, and whose steps the record holds then, stands on the ended take with no
step left (`goldKept`); it is paid when claimed, once, and the take goes. Gold not proved by the end goes with the
take, and the home's log says which steps it waited for (`questStepsWanted`). A kill after the end pays nothing.

**Gold asked early** (`questKept.js`, `server/src/homeQuestGold.js`). Under `on` gold asked before its steps are held
answers `kept`, and the page takes its count off and asks nothing again. The home keeps the claim on its take (`kc`:
the claim's id, the reward and the coin), in the held clock, so a restart keeps it. A reward is kept once, and only
gold the take still holds. The moment the steps are held (a kill the game server tells, a seat, the piece packed) the
home pays the claim through the claim book, as the page's own ask, and tells the coin as a numbered change. There is
no wait and no count of asks. A take that ends lets its claims go, and a claim asked again by its id answers
`again`.

**A piece packed early** (`questKeptPieces.js`, `server/src/homeQuestPieces.js`). Under `on` a quest's piece packed
before its steps are held is answered an id at once, and the page asks nothing again. The home keeps the piece on
its take (`kq`) only where its print is the one the judge minted, once a symbol, so a second ask gets the same id.
The save holds none of it yet. The moment the steps are held, before any gold kept, the home spends it from the take,
lays it in the save under that id, and tells it as a numbered change (`a`) that the page places over its own copy,
or in its pack. A take that ends lets its pieces go.

**A stack packed early.** A stack has no id. It is kept on its take (`ks`) as the judge minted it, never more than it
minted, and answered `kept` with the count the page may hold, so it leaves the pack with a line that says why. The
same change brings it back when the steps are held. A piece under a take's key that the judge never minted is refused
as `source`.

**A questline's ending gear** (`server/src/homeQuestGear.js`, `game-server/src/questGear.js`). Where a home keeps
the quests, the judge mints an ending's gear at the end (`QUEST_GEAR_KIND`). It rolls the choice of three the sheet
pays (`rollRewardChoice`), fitted to the character the home's save restores, at the tier of the level the quest was
taken at (`lv`) and the ending's step, on dice the home's seed names (`questGearSeed`). It also reads the ending's
steps (`questEndingSteps`): the tasks its binding names, and the script's pay, since the page gives gear only to a
quest that paid. The take then stands for that gear alone (`questWon`, `w`), with three pieces under the symbols
`ql-0` to `ql-2`. The answer to the end carries them (`gear`), and the page offers those and never a roll of its own
(`qlLayer.js` `gearHeard`, by the machine's `questGear` hook). Under `off` the page rolls its own, as it mints a
quest's own items.

**The choice, once.** The piece chosen arrives as any quest piece and is proved by its take's print. It spends the
other two, and a named piece spends its script's name (`nm`, `questNameFree`). What the record holds at the end
leaves the steps: a piece packed, the questor's seat, a kill, a building or a dungeon sat in. A piece packed before
the rest are held is kept under its id and laid on them. A book keeps `QUEST_WON_MAX` ended takes for their gear,
never fewer than the page keeps offers waiting. Past that, the oldest that names no piece goes first.

**What no server sees of an ending.** A choice, a `not`, a clock, an act the page heard, and a task that nothing the
reader knows sets add no step, so an ending falls to the steps the server sees on the way to it. Each way must keep a
kill, a dungeon, a building other than the questor's (`b`) or a building of another town (`r`). A `remote` person is
met in a building of another town: the take marks `so` when its seat's town differs from the questor's. A quest piece
is held on the task that hands it over, since pieces are minted at the take.

**An ending with no seen way of its own** stands on the quest's own reward steps: the ways its gold and pieces are
paid on that keep such a step (`questRewardWays`), and mints at its own step. The home refuses a judge answer with an
empty way unless the judge says the ending is watched.

**Pieces held as an ending is told.** A script's `player possesses` asks pieces held (`h:` group, template and count).
The home asks it of its own copy of the pack and the wagon when the ending is told (`heldWays`). A stack counts its
size; a quest's own piece and a summoned one count nothing. A way whose pieces are not held is dropped, and with none
left the ending pays no gear.

**Watched endings.** An ending whose play and reward show the server no step is watched (`watch`). Its gear goes at
once, but only once a character for that script and ending. The quest book keeps each pair paid so (`eg`,
`questWatchedPaid`), and the mark rides the held clock. Each such mint is flagged and logged as `watch-ending-gear`,
and a second end is flagged as `watch-ending-gear-again` and pays no gear. Its gold and items pay as before. Of the
352 endings that pay gear, 321 are seen on their own steps, 4 on pieces held, 9 on the reward, and 18 are watched.

**Endings the server cannot tell apart.** Which ending the quest settled on is the page's word, held to that
ending's steps. Where every way of the claimed ending holds a way of another gear ending's (`b` met by `r`), and that
one pays a higher step, the gear is minted as that ending: its tier, its dice and its named piece (`bestOf`). Both
ask the same play, so the page's pick gives a cheat nothing an honest player does not get. This raises 34 endings by
one step, and lowers none.

**What is not the home's yet.** A step no fact shows is the page's word; so are the questor's faction, the faction's
power and the region's prices, within the game's bounds. A questline's legal reputation is the page's, and so is its
standing where the server does not hold the guilds.

| Line | When |
| --- | --- |
| `quests: <id> <mode> took <script> on roll N: gold {...}, pieces N` | The home kept a take. |
| `quests: <id> <mode> <script> ended <ending>: its gear minted, N to choose from` | The judge minted an ending's gear. |
| `quests: <id> <mode> take of <script> on roll N refused: <why>` | `stale`, `held`, `again`, `full` or `seed`. |

## Spoils

The home decides what a boss's or an event's spoils are (`src/net/realm/spoilBook.js`, `server/src/homeSpoils.js`).
The pools it serves are a gate's, a town's thanks, a staff event's, the dragon's, a serpent's, the Hour's, a
star's and a delve's vault share. It keeps a spoils book on the held clock (`sb`).

**A receipt.** Where the home holds the rules (claims `log` or `on`), the page hands its home the relay's receipt in
a `spoil` frame (`src/systems/spoilHome.js`). The home checks the signature with the relay's own key
(`GATE_SIGNING_KEY`) and that the receipt names its player. The judge rolls the pool's own list
(`SPOIL_ROLL_KIND`, `game-server/src/spoilRolls.js`) on the receipt's seed, at the level the home holds and no
higher than the receipt's. The home books one slot for each thing rolled, and the page shows the list it is given.
The same receipt asked again answers what is left of that one roll. A receipt spent answers nothing.

**A delve's vault.** The relay mints a share's receipt (`src/net/delve/delveReceipt.js`, `dv1`) as it lets an
earner open its share, once a win. It names the room, the plan, the site, the account, a seed and whether the site
is an elite's. The judge rolls the vault over the pile of the dungeon that room is laid from, as the room's own piles
are (`game-server/src/delveVaultRoll.js`): a Bay dungeon from MAPS.BSA, one past the Bay on the roll its room names.
For a rerolled dungeon's day room, the judge's main thread first reads that day's roll (`game-server/src/vaultDayRoll.js`)
and hands it to the thread. Without it the judge answers `day`, and the page asks again. The page pays the share's gold as it is told and lays the pieces in the vault
(`src/scenes/delve/delveVaultServed.js`). Under a home, a share with no receipt shows nothing.

The judge's thread finds that dungeon's location alone (`game-server/src/levels.js` `roomDungeonLocation`). It lays no
block and never puts the world-data door up, since the thread reads the type of a classic building with the door down.

**Pieces and gold.** A piece whose print an open slot holds is proved when it arrives, whatever kind the page names,
and a stacking kind by its count. Spoils gold is the gain kind `spoil` with its slot's key (`spoilGold`), paid no
more than the slot holds (`left`). Spoils gold with no key is paid nothing under `on`.

**Rewards.** A bounty's or a hunter's mark's purse (`bounty`), a contract's pay (`contract`) and a deed's gold
(`deed`: a Tribute power's, a revenant errand's haul by its slot's key) are paid the same way, only out of a slot the
home rolled, by its key (`ROLLED_KINDS`). Under `log` such a claim is paid whole and counted as `log-` and the kind,
`-left`. Under `on` a claim of these kinds that no roll holds is paid nothing.

**A Tribute.** The game server says what the seat's worn Tributes pay on each kill it credits (`tg`,
`game-server/src/seatTribute.js`), a whole number past 0. The worn pieces are read at each kill, so a Tribute put on
or taken off counts from the next. A grown pack's foe pays its share, at least 1 (`05-Combat/Harder-Enemies.md`).
Under `on` the home pays it on the kill, with the batch's coin, and tells it in the change (`tg`), and the page says
"Tribute: N gold." and adds none of its own. A `deed` claim with no key is then paid nothing. A kill told while the
home holds no character keeps its Tribute for the next checkout. Under `log` the home keeps the told gold in the book
(`tp`) and the page claims it: a claim is paid out of `tp`, and one that finds none is paid whole and counted. Nothing
waits.

**Earned rewards.** A board's bounty and a hunter's mark have no receipt (`SPOIL_EARNED`). The home keeps the kills
the game server tells it in the book (`k`, `src/net/realm/spoilKills.js`): only kills of beasts a board posts, one row
for a kind's kills on one game day. A row goes once no posting it could earn may still be claimed, once its mark's
week and the next have turned, or once spent. The judge decides from the board's own law what the named id is worth
and which kills earn it (`game-server/src/earnedRolls.js`). It spends them and books the roll by the notice slot or
the mark's week (`server/src/homeEarned.js`, Bounty-Boards.md). Under `on` an ask no kill earned yet is kept, in
memory, and answered when a kill that earns it is told. Under `log` it is refused, counted, and the page pays its own.

**A party's kills.** The game server tells one event a seat for each foe that falls. The killer is told its kill; each
other seat whose blow struck it lately is told an assist (`as`); a mate of the killer who struck none of it is told
`beside` (`game-server/src/seatEvents.js` `killBeside`). A seat is a mate when the relay's party word names each to
the other at the kill, its body is in the cell that felled the foe, and it stands within `KILL_BESIDE_M` (300 m, the
reach a cell shows another's foe). All three make kill rows, so every holder of a bounty who fought or stood in the
fight earns it, as the page paid every holder. `beside` pays no Renown and moves no count. The mark's flag (`hm`)
rides any of them only for the seat the mark was stood for, whoever felled it.

**A floor's leftovers.** What a gate's court or an Hour's floor still holds as the player leaves goes to the Lost
and Found through the home (`lost` frame, `server/src/homeLost.js`). The page sends the floor's receipt with the
pieces. The home checks the receipt (`sign`, `acct`), that the floor is the receipt's own (`day`), and that each
piece is an open slot of its roll (`source`). It sends them by the vault and spends them from the book, so none
also comes to the pack. A repeat of a send that landed is answered from the post alone. Under `log` a refusal is
counted as `log-lost-` and its name and answers `off`, and the page sends its own. A Redoubt's floor goes by its key
`eg:<breach>:<number>`, which must be the receipt's own. A floor kept from an earlier sitting is not the home's: with
`LOST_SPOILS=home` its pieces go to the pack.

**An Elite Breach.** A Redoubt's spoils (`eg`, a `w` receipt) and an end's Reliquaries (an `x` receipt) roll on what
the account service's claim decided, not on the receipt alone. The home reads the claim's rows by the vault
(`/v1/vault/eg`, `server-account/src/egServed.js`, read by `server/src/homeEgSpoils.js`): the seed the claim drew,
the passes the Panoply's pity forced, whether the week had paid that Redoubt already (then its gold alone), the
embers it paid, and an end's circles opened in the account's name. A receipt no claim recorded, and a Rehearsal's,
is refused `terms`. A guest's Redoubt is its gold alone on the receipt's own seed.

**A Tithe-Imp's tithe.** The relay gives each `tithe` word its own signed receipt as it says it (`tithe`, a `u1`
receipt, `src/net/gate/titheReceipt.js`, minted by `server/src/gateTithe.js`): the gate's day, the account, the
relay's seed and the level the fight admitted. The court hands it to the home, and the game server rolls the gold
and the gem (`titheList`) at the level the home holds. A kill's receipt is never read as a tithe's, nor a tithe's as
a kill's.

**A sworn one's errand.** No relay signs an errand, so the home books it as the page sends it (an `errand` frame,
`go` or `call`; `server/src/homeErrand.js`, kept in the spoils book as `er` and `rc`): a sworn one its save holds,
two abroad at most, the seed its own, due on the world's clock. The haul is asked as pool `errand` by the booking's
id and rolled by the game server once it is due; asked before, under `on` it is kept and answered then, under `log`
refused and counted `log-errand-early`. Each material comes as the piece the Materials Bag mints of it, a stack the home proves as it arrives. Refusals: `none` (no booking, or its sworn one gone from the save), `spent`.

**The living world's watched words.** No server holds the living world's trips. So a few of the page's words are
taken under `on` too, each counted and logged by its own name (`CLAIM_WATCHED` in `src/net/realm/claimBook.js`).
A caravan escort's pay is claimed as `escort` with its trip's id and paid once a trip (`watch-escort-pay`). A
caravan counter's pieces and purse are told as `counter` (`watch-caravan-counter`). Both are proved by
`server/src/homeWatched.js`. A road counter's price is the page's own spend. A hideout's chest and a fallen
resident's remains are pools `hideout` and `remains` (`server/src/homeSites.js`). The page names the site and its
terms (`src/net/realm/siteTerms.js`), and that word is watched (`watch-hideout-site`, `watch-remains-site`). The home
draws the seed, the game server rolls the contents at the home's level, and the slots pay and prove them, once a
character. Delete a name from the list and that word is refused.

**The road's own tables.** A watched word is held to what the road can honestly give (`src/net/realm/roadLaw.js`,
the page's own numbers). An escort pays at most a merchant's whole cycle walked at the character's level, and a
fight's most foes. A claim past it is paid that most and counted as `watch-escort-over`. A counter's purse is held
to a quality-20 purse. A counter's piece must be one a General Store's or a Pawn Shop's shelf stocks: its group,
its stack, a metal the character's level can roll, the mint's own damage, condition and worth, and a regular magic
item's own power. Any other piece is refused as `source` and counted as `watch-counter-kind`. A site's terms name at
most as many robbed parties as fill a take, a caravan's qualities, and a resident's class.

**Refusals.** A forged, expired or unsigned receipt is `sign`. Another account's is `acct`, and one spent is
`spent`. Under `on` the page then shows nothing, never its own roll. Under `log` the home counts the refusal as
`log-spoil-` and its name, and answers `off`. A home with no receipt key or no judge answers `off`, and the page
rolls its own. A receipt the home did not answer is asked again while the session lasts, the wait doubling from 2
seconds to a minute.

**What is not the home's yet.** One receipt is spent once a character, not once an account. A town's thanks count
the town held as the page says (`hd`). Spoils kept for another character than the one standing are the page's roll.
The sky ketch's share is served where its device kept the receipt. A legend's purse on the
Eltheric Ocean is the page's word, so under `on` its gold is paid nothing.

| Line | When |
| --- | --- |
| `spoils: <id> <mode> <pool> rolled at level N: N things` | The home booked a receipt's roll. |
| `spoils: <id> <mode> <pool> receipt refused: <why>` | A forgery, a lapsed receipt or another account's. |
| `spoils: <id> <mode> <pool> <reward> refused: <why>` | A bounty or a mark no kill earned, spent, or out of its law. |
| `spoils: <id> <mode> <pool> lost: N pieces to the post, N new` | The home sent a floor's leftovers. |
| `spoils: <id> <mode> <pool> lost refused: <why>` | A floor's send with a piece the roll does not hold, or not its receipt's. |

## The staff's measure

The homes tell the account service what they did, once a minute, for the staff's page (`src/net/metricsLaw.js`
holds the shapes; `server/src/homeMetrics.js` is the homes' part). Every home of one relay process shares one tally
in memory. A home adds to it where it already pays gold or raises a flag, so the measure costs a sum where a thing
happens and nothing between. It is off unless the relay's `STAFF_METRICS` is `on`; a value that is no mode is logged
once and reads as off. The relay's `METRICS` is its own point log and is never this switch.

**The send.** There is no timer. The first turn of any home's queue in a new minute closes the last one: its
counters and events go to the vault's door (`VAULT_METRICS_PATH`, `vaultAsk`) as batches whose `src` is `home`,
at most `METRIC_EVENTS_MAX` events each, the counters in the first. The send is not awaited. A batch that fails is
sent once more at the next close under the same id, then dropped and counted under `events.dropped`, as is one
whose minute is older than the service takes. A process in which no home does anything sends nothing, so the last
minute before a quiet spell waits for the next turn. Each process sends its own batches for a minute: the service
adds their rows.

**The counters.** Each key is one sum a minute, but `homes`.

| Key | What it counts |
| --- | --- |
| `gold.in.<kind>` | Coin a home paid a purse: a gain's claim by its kind, the game server's `loot` and `tribute`, an act by its name where it paid, `raised` (a toll given back), `estate`, `pocket`, and `over` where the home only watches a purse past its count. |
| `gold.out.<kind>` | Coin a home took: `buy` (a shelf's price), `spend` (what the page said it paid out), `offer` (gold put down for another), `death` (the toll), `sentence`, and an act by its name where it cost. |
| `acts.ok`, `acts.refused` | Each answer a home told a page with a yes or a no. |
| `acts.sentence` | A sentence a home passed in absence. |
| `deaths` | A death the game server called. |
| `cheat.<flag>` | A flag raised where the home holds the rules. |
| `watch.<flag>` | A flag whose name starts `log-` (the whole name) or `watch-` (the name after it). |
| `move.<step>` | A room's count of steps and a home's landings: `fast`, `jump`, `told`, `back`, `warp`, `anchor`, `stone`. |
| `homes` | A gauge: the characters this process holds when the minute closes. |
| `events.dropped` | Events past the minute's room, and the events of a batch that could not be sent. |

An act's gold is its coin and paper together, under the act's name in lower case (`gold.out.train`,
`gold.in.withdraw`). A process tallies at most `METRIC_ROWS_MAX - 16` keys a minute: a kind past them goes under
its family's `other` (`gold.in.other`), so a name a page makes up never grows a batch.

**The flags.** A home's flags are read before and after each turn of its queue (`metricsAround`, wired in
`_serial`), and each count that rose is told. So every rule that raises a flag is measured with no word of its
own. The home's record is read before the turn, so a home woken by its frame tells that frame's flags too. A flag
raised in the turn that checks a character out is not told.

**The events.** A risen flag is one event: `cheat` or `watch` as its counter, and `move` for `back`, `warp`,
`anchor` and `stone` (a step too fast and a jump are counted alone). Its `w` is the flag's name, `c` the character,
`a` the account, `r` the room the frame named or the character's newest seat, and `n` how far the count rose. A
death is an event (`death`, its detail the toll), and so is a sentence passed in absence (`watch`, `sentence`). A
frame refused for an ordinary reason raises no flag, so it is a refused act and no event. Events that are no cheat
stop at half of `METRIC_EVENTS_A_MINUTE`, so a busy minute keeps room for the cheats.

**The detail.** `d` says what the turn was about, cut to `METRIC_DETAIL_MAX`: a gain's claims as kind, sum asked,
sum paid and the rule that spoke (`cs`); a pack's words as its log line says them (`spoke`, `these`); a purse's
gold past the count (`over`); a room's metres over and top speed (`o`, `v`); a warp's two pixels and its distance
(`from`, `to`, `px`); and the answer the page was told (`t`, `why`). A room key the law's rooms do not take is cut
to the part they do, and the whole key goes in the detail (`room`).

**The pixel.** An event's `x`,`y` is the room's map pixel where the relay already keeps it (`placeKnown`,
`server/src/homePace.js`), else the pixel the leap book says the character stands in. A place room never asked is
asked of the judge then, once a minute a room, for the next event. No event waits for a place.

## The modes

The relay setting `ownMode` (`src/net/relayCfg.js`) sets each group's mode (`ownModesOf`). `page` or `measure` sets
every group. Pairs set some: `gold:measure,items:measure` measures those two, and the rest stay `page`. `server` is
for `skills` alone (`skills:server`, `OWN_SERVER_GROUPS`): the server's own count is then the skill. A developer
says it at the hub with `/relay ownMode <modes>`, and the hub refuses a mode no home reads (`ownModeRefusal`), so
`enforce` is refused until it is built. Where the hub holds none, the Worker's `OWN_MODE` stands, and a word in it the
home does not know reads as `page`. A home asks the hub again each `RELAY_CFG_TTL_MS`, so a change needs no deploy.

**The measure.** At each checkpoint, a home with a group in `measure` compares the save with its copy (`ownDiff`). It
logs a difference when it appears or changes, and again when it is gone, so a held difference is said once. Each
group lists 64 differences at most.

| Line | When |
| --- | --- |
| `own: <id> <group> <key>: the server holds X, the page Y` | A difference appears or changes. |
| `own: <id> <group>: N more differences` | A group has more than 64. |
| `own: <id> <group> <key>: agrees again` | A difference is gone. |
| `own: <id> left after N events from the game server (loot, use, kill, death), K differences open` | The home lets a character go that it measured. |

**Reading it.** `tools/ownDigest.mjs` reads those lines from the relay's journal and counts them by group, by key and
by character (`Hosting.md`, The homes' events). Under `measure`, every gain the server did not see is a difference: a
quest's reward, outdoor loot, a skill the page tallied that the game server does not count. A digest is read group by
group, against what the server can see today. Its last lines count the homes' door: the joins and saves made or
refused around a home, and the device copies played (`Character-Home.md`, The homes' door).

**The skills' three modes.** `skills:page` is the default: the page's skills stand but for the five. `skills:measure`
is the log: the page's skills still stand, the copy counts the game server's uses and the referees' credits, and
each place where the two counts part is logged as `skills u<slot>` or `skills v<slot>`. `skills:server` keeps the
server's count of every slot (The skills the server keeps). The measure is read before `server` is set.

**The held groups.** `fleet:server` and `guilds:server` (`OWN_HELD_GROUPS`, `src/net/realm/heldGroups.js`) hold a
system whole, with no count in the copy, and are off by default. The home tells the page which it holds (`hg`). Under
`fleet` the yard and the exchange go by acts (`src/systems/yardActs.js`). A ship
bought by `shipyardBuy` gets her number from the home and enters the home's record (`yardShips`, with her value and
refits). She is refitted by `shipRefit` and sold back by `shipyardSell` at that record's worth. A good bought by
`cargoBuy` at a port's exchange enters `yardCargo`, and `cargoSell` sells it out of the record at a price within the
port's least and most for the day. Each moves its gold as the home's change. The home then refuses a `trade` gain
(`trade-held`). A prize ship's sale is claimed as `prize`; any other sale no record holds is claimed as `sea`.

**The crew and the isles held.** Under `fleet` the record counts the men aboard each of its ships (`c`). A ship with
no count has her hull's whole crew. `crewBuy` signs men on at an exchange's crew row and `crewSell` signs them off, at
a price within that row's least and most. A sale is never more men than the record holds. No server sees the men a
ship loses at sea, so a buy fills her up to her whole and no further. Men the yard or a press put aboard are not in
the record, so their sale is claimed as `sea`. A port of the Eltheric isles trades its goods and its men by the same
acts: the judge knows an isle's port by its pixel (`src/world/ethericSea.js`).

**The fleet from before.** A held fleet's record starts with none of the ships a character already had. So the first
boot of a checkout's whole save carries them in, where the home holds the fleet (`src/systems/fleetCarried.js`,
`server/src/homeFleet.js`). Each ship the record lacks enters at her hull's price, with her refits and her hull's whole
crew, marked `b` 1. The home then marks the held clock (`fx`), even for a fleet of none, so a ship the page writes in
later is never carried. A boot asked again on the server's fields alone carries none and marks none. A ship from
before fights and is refitted by the record. Her sale leaves the record for none of its gold, and the page pays it as
the sea's gain. The page deals her men.

**The Admiralty's carrack.** Under `fleet` the harbour office sells her by `admiraltyCarrack`. Her number is the
home's, and her price and her value in the record are the Admiralty's (`ADMIRALTY_PRICE`). A Commodore's rank is the
captain's ledger's, the page's word.

**The guilds held.** Under `guilds:server` the memberships and the regard of the twenty-two factions a rank reads
(the guilds, the Divines and the orders: `src/net/realm/guildReps.js`) are the server's. The rest of the faction store
stays the page's, so a checkpoint takes the page's store with the home's twenty-two laid over it. The judge answers on
the home's save and clock (`src/systems/guildActs.js`). `guildJoin` runs Daggerfall's own test and writes rank 0.
`guildReview` is the hall's review, under the online ceiling of rank 7. A quest's success adds its questor's regard at
its end (`standing`, the home's own ask), and a donation's favour is rolled on the home's seed.

**The guild list compared.** The page writes the list as a store of two books, mortal and vampire, once it has
read it (`guilds.js` `activeMemberships`); a home that never held a membership holds none. The merge compares the
list by what it holds (`saveOwners.js` `guildsCompared`): no list, an empty book and two empty books are the same,
and a plain book is the mortal book. So a character in no guild is told no list back at each checkpoint, and a
guild or a rank the home does not hold is still kept.

**The guilds' other regard.** A script's own `change repute with` line is the judge's too. The page tells the home
that the line ran (`rep`). The judge gives what the script names, no more often than the script says it, to a faction
its person may stand in (`game-server/src/questRegard.js`). A questline's ending gives the standing its sheet names,
and a failure gives none. At a raid's cleanse the relay's town cell tells the home of each earner on the town's pixel
(`server/src/raidRegard.js`). The judge runs Daggerfall's GrantReputation on the home's save, once a raid.

**Every faction's regard held.** `standing:server` beside `guilds:server` holds the regard of every faction, not
only the twenty-two (`src/net/realm/standingReps.js`); alone it holds nothing, and it is off by default. A checkpoint
then takes the page's flags and powers and the home's regard. The judge's answers above are kept whole: a quest's
success through its questor's allies and tree, a script's lines, an ending, and a raid's People and order. Each week
of the world's calendar gives a regard below zero a point back, and each 112 days takes a point from one above zero
(`sd` in the held clock).

**Regard with no server cause yet.** Under `standing:server` these count nothing: a crime's People half and the
court's return of it, a town held in a raid (RAID5's People bonus), piracy's crown regard at sea, and a Bloodline
heir's share of the parent's standing. A failed quest costs no regard online, as under the guilds.

**The two guilds of invitation.** The Thieves Guild and the Dark Brotherhood have no Join at a hall, and the page asks
none. Their initiation quest's success is the door, as in Daggerfall. At that quest's end the home asks the judge to
join (`j` in a `standing` ask) only where its quest book holds the take and the steps of every reward the quest gives
(`questStepsAllDone`). The judge joins at rank 0 on the save's own date and keeps a member's rank. The end's answer
tells the page the home's memberships. A temple's or an order's hall is read through its variant
(`resolveVariantGuild`), so all eight temples and ten orders join and are reviewed.

**A quest's questor.** A take keeps the questor faction the game would hand the script to
(`game-server/src/questorFaction.js`). A script on a guild's quest list goes only to a questor of that guild group, one
on a social list to one of that social group. Any other script, a prince's summoning among them, keeps a questor
only where its success raises none of the twenty-two; no coven's does. A faction that does not fit is kept as none, and that quest's success gives
no regard.

**The Roll held.** The account service's Roll keeps the same twenty-two. Under `guilds:server` the home's save is the
word, because the home holds the character: the judge reads it for a join or a review, and the page is told it. Each
commit that lands, the home tells the vault its twenty-two (`server/src/homeRoll.js`, `VAULT_ROLL_PATH`), and the Roll
is set to them with nothing owed. A page's claim credits no regard (`server-account/src/rollServed.js`), and the page
does not lay the Roll's word on the character. What the service credits itself (a hall writ, a crafting writ, a
receipt) is also a line in `npc_roll_given`. The home lays each line on its save once (`rg` in its held clock), and
the commit that holds it lets it go.

**The law held.** Under `law:server` the legal standing (`legalRep`) is the server's. The home keeps a law book on
the held clock (`lb`, `src/net/realm/lawBook.js`, `server/src/homeLaw.js`): the crime the server saw, with the street
seat it was done at (a building, or the road's cell a town's street stands in). A graver crime takes a lighter one's
place. A theft the stock caught is the home's own sight. A townsperson's pocket that failed, a door's bash it
noticed, a blow on a watchman the game server holds and his death are the game server's `crime` events
(`game-server/src/seatCrimes.js`).

**Where a crime is kept.** A crime clears at a release, on a journey, and when the character sits down in another
town's building, a dungeon or another cell. A building and a cell do not part a crime: one done indoors moves to the
street's cell when the character walks out, and the judge tries a street's crime in a building whose town stands in
that cell. The home cannot tell a town's street from the road in the same cell. The page asks the court only for a
crime it holds, so a crime on the open road is never tried.

**The court held.** The court is two judged money acts (`src/systems/courtActs.js`). `arrest` charges the crime kept,
or a Criminal Conspiracy for a name below -10, and rolls the court and a guild's rescue on the home's seed. The trial
is kept in the book with the region its court sat in, so its plea and the home's sentence read that region. `plea` rolls the plea on the held skills and standing, takes the fine from the home's purse, and
puts the days and the release's four hours on the held clock. Every exit but an execution refills the live seat (the
judge's gift `fill`, `game-server/src/judgedGifts.js` `judgedFill`). The page's courtroom asks both and shows the
answer (`src/scenes/courtHeld.js`). A refusal ends the trial with nothing done, and the page's crime with it.

**A trial left.** Leaving the trial's town does not end the trial. When the character sits down out of the trial's
place, the home passes sentence itself (`server/src/homeSentence.js`): the judge runs a plea of guilty at the trial's
own seat, on the home's book, seed and save. The fine comes from the home's purse, the days and four hours go on the
held clock, the standing moves as the plea moves it, and the release refills the live seat. It happens once; a plea
after it finds no trial. The page is told the record (`sentenced`) and gives the court's exit on its own stores: the
People's half, the grace, a banishment's term, the refill (`courtHeld.js` `heldSentenceTold`). The page's own clock
does not serve the days.

**A trial kept.** A relay stop or a reload keeps the trial: back in the town, the watch takes the character to the
same trial, where any plea may still be made.

**The law outside the court.** The book also keeps, by region, a banishment's end, the pardons and penances paid
and the watch's warnings (`bn`, `pd`, `pn`, `wr`), and the world's minute the drift was last paid to (`dm`). The
court's banishment ends on the world's calendar. The watch's fine, a temple's penance and its pardon are money acts
(`src/systems/lawActs.js`) priced on the book and taken from the home's purse; the page shows their answers
(`src/systems/lawHeld.js`). The watch warns a first minor offence once a region (`arrest` with `wa`), on the book. A
banishment the save carries stands beside the book's. Each week of the world's calendar gives a standing below zero
a point back at the home's fold, as an absence does.

**The law's other movers.** Each is a cause the server knows, and the judge moves the standing by the page's own
rule on the home's save (`server/src/homeLegal.js`, `game-server/src/legalStood.js`). A quest script's `legal repute`
line the page says ran is given for a take the home holds, no more often than the script says it, in the region of
the newest seat. A penalty is charged at once. A gain waits on the take until the server holds its steps, then is
given (`src/net/realm/questLegal.js`). A bounty the game server's kills earned gives its board's region two points,
once. A raid's cleanse the town cell credited gives +5, once a raid. A loan the boot defaults is charged once.

**The court's confiscation.** A guilty exit, the court's or the home's own sentence, takes every stolen piece of
the home's save, pack and Materials Bag, by the page's own rule (`src/net/realm/stolenSeized.js`,
`server/src/homeLaw.js` `lawSeized`). A worn piece goes with its slot. The lit light stays on its own record, and the
bag's goods go in the pack when no bag is left. The page is told the ids dropped as numbered changes. The theft's
mark the home holds stays through a checkpoint: a page may mark a piece stolen, never clear it. A counter's piece the
stock judged stolen is marked at the home whatever the page sent.

**A door bashed.** Where the server holds the law and its game server runs the street, a weapon's swing at a
building's front door is a `deed` `bs` (`src/net/gsBashLaw.js`, `src/scenes/doorBash.js`). The game server rolls DFU's
two arms on its own dice (`game-server/src/seatBash.js`): `FailedRoll(25 - lock)` on a door not standing open, a
failure noticed 10 in 100 as Attempted Breaking and Entering; a door that gave or stood open noticed 10 in 100 as
Breaking and Entering, unless a shop's quality box defers the roll. The crime noticed is a `crime` event, and the
court tries it.

The door must be one the street's files hold. Its lock and kind are read off MAPS.BSA where the
classic file draws the whole town (`frontDoors.js` `frontDoorLock`); in a town a pack lays, the page's lock is used.
The page shows the answer, and no answer is a swing that did nothing. Elsewhere the page rolls both arms.

**What the law held leaves.** A crime only the page sees (a townsperson struck) is not tried, as the game server
holds no townsfolk. A town held in a raid (+3 more) and road reports at sea still move
only on the page, so the group stays off. A cupboard's, a caravan's or a ship's stolen piece is marked by the page
alone, and a stack carries no id, so its mark is the page's word.

## The switches

- The game server: `GS_GRANT_KEY` signs, `GS_GRANT_AUDIENCE` names the environment, and `GS_HOME_URL` is the relay's
  address. Without the key or the address, the home feed is off and says so once. `GS_FEED_DIR` keeps both queues
  on disk. With `GS_HOME_URL` it reads its seats' records from the homes first, and its start line says so.
- The relay: `CHAR_HOME = "on"`, with `GS_GRANT_PUBLIC_KEY` and `GS_GRANT_AUDIENCE` for the door, and `ownMode`
  with `OWN_MODE` beneath it. `GS_JUDGE_KEY` and the `JUDGE` binding (`RELAY_JUDGE`) reach the judge. Without them a
  home refuses every act with `judge` and boots nothing.
- The account service: `HOME_DOOR`, `refuse` unless it says `measure`, where homes run. It sets what may go around a home: a
  tab's join and save (`Character-Home.md`, The homes' door).
- The judge: `GS_JUDGE_KEY` opens it on the game server, at `GS_JUDGE_PORT` with `GS_JUDGE_WORKERS` threads. The
  relay's `RELAY_JUDGE` (`relayConfig.mjs --judge`) binds `JUDGE` to it, and the relay's env file holds the same key.
  With no key there is no judge, and a relay with no address has no `JUDGE`.
  `infra/realm/realm-stack.sh` mints the key into both env files and never prints it.
- The relay's `stockLaw` (`STOCK_LAW`): the stock's law past what the stock proves, `takes`, `sales`, `buys`,
  `wagers`, `sea` and `prizes`, or `all`. Unset, none holds (A place's stock).
- The relay's `STAFF_METRICS`: `on` has the homes tell the account service their measure each minute (The staff's
  measure). Unset or `off`, a home tallies nothing and sends nothing.

## Code and tests

- `src/net/realm/saveOwners.js` - the save's owners and their rules: `mergeServerFields`, `withServerSet`,
  `careerWithMirrors`.
- `src/net/realm/actKinds.js` - the acts, the fields each may move, and `actSetOf`, which checks a judge's answer.
- `src/systems/realmActRules.js` - each act's rule, which the page and the judge both run.
- `server/src/homeSkills.js` - the skill slots a home holds under `skills:server`, the referees' credits it folds,
  and the kills it tells the vault. `server-account/src/renownServed.js` - the Renown from those kills, and the
  page's report answered. `test/server/homeskills.test.js`, `test/server/homerenown.test.js` and
  `test/tooling/playtour_skills.test.js` - a fighter's, a ranger's and a mage's own skill from the server.
- `server/src/homeActs.js` - the home's ask of the judge, and its gate of acts a minute.
- `server/src/homeLaw.js`, `src/net/realm/lawBook.js` - the law book; `src/systems/courtActs.js` - the court's acts;
  `game-server/src/seatCrimes.js` - the crimes the game server sees; `src/scenes/courtHeld.js` - the page's courtroom.
  `test/server/homecourt.test.js`, `test/server/homecourt_street.test.js`, `test/scenes/courtheld.test.js`,
  `test/tooling/playtour_court.test.js`.
- `src/systems/guildActs.js` - the guilds' rules on the judge: the join, the review, a success's, a line's, an
  ending's and a raid's regard. `game-server/src/questRegard.js` - which regard a script's line or an ending gives.
  `server/src/raidRegard.js` - a raid's cleanse told to its earners' homes. `server/src/homeRoll.js` and
  `server-account/src/rollServed.js` - the Roll following the home. `test/server/homeguilds.test.js`,
  `test/server/homeraid.test.js` and `test/server/homeroll.test.js`.
- `src/net/realm/birthMakeup.js` - a newborn's makeup and bank at its first save, which the first save's law asks.
- `src/systems/bankActs.js` - the bank's and the ship's act rules. `server/src/homeSeats.js` - the seats and falls the
  relay tells a home. `src/net/realm/homeChange.js` - gold as coin and paper (`countGold`, `placeChange`).
- `src/systems/fleetCarried.js` - the fleet from before carried into the record. `server/src/homeFleet.js` - the
  boot's ask for it and its mark. `test/server/homefleet.test.js` and `test/server/charhome_fields.test.js` - the
  carry, the mark, a ship from before at the yard and the Admiralty's carrack. Mutants: `tools/mutants/fleetbefore.json`.
- `test/server/charhome_changes.test.js` - the home's gold changes, money acts by id and the seat check.
- `test/server/homecrafts.test.js` - the crafts as acts under `claims` `on`: each honest craft kept, each cheat refused, and the windows asking the realm.
- `test/server/craftunnamed.test.js` - a craft beside single pieces with no id: answered within its bounds and laid, no piece laid twice.
- `test/systems/packwatch_worn.test.js` - a worn piece the home takes back comes off the doll, and a save's take-back
  is named.
- `server/src/homeBroker.js` - the Sigil Broker's prover, her payment, her Panoply piece and a ware dismantled.
  `test/server/homebroker.test.js` - an honest sale and a dismantle through the page's watch, and a ware unpaid,
  bought twice, forged or of another day refused. `server-account/src/panoplyServed.js`,
  `test/server/homepanoply.test.js` - the week's piece claimed once, a forged piece, a copy and another's week
  refused. Mutants: `tools/mutants/brokerproof.json`.
- `server/src/homeSigil.js` - a sigil's rise. `test/server/homesigil.test.js` - a drink kept, a rise past the bank
  put back, a drink on the wire asked again, a save keeping it. `server/src/homeVault.js` - the vault's door.
  `server/src/homeEnchant.js` and `server-account/src/enchantServed.js` - an enchant's share and minute, the home's.
  `test/server/homeenchantshare.test.js` - each rank's share paid, a forged share or minute not read, the service away.
  `test/systems/bankacts.test.js` - each bank kind through the judge with no `location`, the cap, the due date, the
  garnish and the call-in. Mutants: `tools/mutants/homechanges.json`, `tools/mutants/bankacts.json`.
- `src/systems/serviceActs.js` - the summoning's, the donation's and the room's rules. `src/net/realm/rewardBook.js` -
  the reward book. `src/systems/serviceAsk.js`, `src/scenes/summonAsk.js` - the windows' asks.
  `test/systems/serviceacts.test.js` - each kind through the judge, the three ways a summoner calls, the count, the
  falls rule and the windows. Mutants: `tools/mutants/pr7b_services.json`.
- `src/net/realm/birthClass.js` - a newborn's class, attributes, maximum health and leveling, against
  `src/net/realm/stockClassTable.js` and the creator's own rebuild.
- `test/net/birthmakeup.test.js` - creation's makeup passing, each refusal, and the first save's law.
- `test/net/birthclass.test.js` and `test/net/birthclass_creator.test.js` - each stock class and the creator's honest
  paths passing, and each forged number refused. `test/server/customsclosed.test.js` - customs closed on every door.
- `src/net/realm/birthBook.js` - a newborn's book at its first save. `src/systems/roleplayRealismItems/rriSpells.js`
  holds the mod's nine spells and its starting spellbook by skill, a leaf the account service reads.
- `test/net/birthbook.test.js` - creation's books passing, each refusal, the first save's law over every stock class's
  newborn, a founder's, an heir's and the headless start's, and the leaf the account service reads.
- `src/systems/spell/spellActs.js` - the spell acts' rules: `offeredSpell`, `nextMadeIndex` and `curseBookOf`.
  `spellPrices.js` holds the shop's and the maker's prices, `madeSpell.js` `madeByMaker`, `bookActs.js` the book's
  acts and their wait, and `curseBookAsk.js` a curse's spells asked of the realm until it answers.
- `game-server/src/spellBook.js` - `storedBook`, the book a boot answers, each entry written back clean, and the book
  a seat casts from.
- `test/systems/spell/spellacts.test.js` - every spell move an honest player makes, through the page's door to the
  judge, each refusal on both sides, a made spell's index and floor, the full book, the clean entries, a vampire's
  bought copy, a clan's name, the edits held while an act waits, and the prices.
- `test/ui/enhanced/spellbookhold.test.js` - the enhanced book's delete and rename held while an online act waits, and
  an offline act at once.
- `test/server/gameserver_spellacts.test.js` - the judge's spell records off the files, the shop's calendar, the
  boot's book, a newborn's mod spells, and a boot, the acts and the seat's book over hostile books and effect lists.
- `tools/mutants/spells.json` - the book rule, each spell act's checks, the judge's records and the newborn's book.
- `test/net/saveowners.test.js` - every field placed, the page's list only shrinking, each rule, the mirrors, and a
  judge's answer past its act.
- `test/server/charhome_fields.test.js` - over the real vault: a checkpoint's makeup kept and told, the rules at a
  checkpoint, an act judged and committed, its refusals, one act at a time, and the boot.
- `src/net/realm/ownedFields.js` - the owned copy: `ownOf`, `applyOwn`, `ownShift`, `ownDiff` and `ownModesOf`, and
  `ownEventValid`, which the door and the game server's feed both ask. `ownGroupsApart` names the groups a device's
  copy changes.
- `server-account/src/vault.js` `homeDoorOf`, and `realm.js` `joinRealm` and `planCheckpoint` - the homes' door at the
  account service.
- `src/systems/realmHome.js` `homeBootSave` - which save a home's boot plays: the home's, or a device's copy that
  continues it.
- `src/net/gsEvLaw.js` - a batch of events, its marks (`gsEvMarkValid`) and its signature: `sealGsEvs` on the game
  server, `openGsEvs` on the relay.
- `server/src/characterHome.js` - `gsEvDoor`, the home's `_events`, `_tellOwn` and `_measure`, and `ownModesNow`;
  `gsRecDoor` and the home's `_record`.
- `game-server/src/character.js` - `createSeatSource`, which reads a seat's record from its home, then the service,
  and `restoredSheet`, the sheet a record and a judged save are restored onto.
- `src/net/realm/actKinds.js` - the acts, the fields each may change and the shape of its arguments, and the judge's
  path, header and bound. `src/systems/realmActRules.js` - each act's rule, which the page and the judge both run.
- `game-server/src/actJudge.js` - the judge's door: its key, its bound, and its start from the environment.
- `game-server/src/actPool.js` and `actWorker.js` - the judge's threads: the queue, a stale act, a stuck thread.
- `game-server/src/actVerdict.js` - one act judged: the save restored, the rule run, and the fields answered.
- `game-server/src/seatEvents.js` - what a seat's character does, counted on the seat and sent: the credit, the
  held uses, a seat's join and leave, and the carries a worker takes in and hands back.
- `game-server/src/seatChallenge.js` - the tier a served foe teaches a seat at past 100, its own page copy's.
- `game-server/src/seatPicks.js` - each character's picks on its room: `picksOf`, `snapsOwed` and `relocked`.
  `game-server/src/acts.js` `ActGate.pick` counts a chest's or a crate's pick and holds a door's snaps.
- `game-server/src/seatKin.js` - mentor mode on the seats, on the relay's word: `mentorSeats` and `kinAskerOf`.
- `server/src/gsKin.js` and `src/net/gsKinLaw.js` - the relay's door for the game server's ask about its seats'
  parties, and the ask's seal.
- `src/net/realm/ownSeats.js` - what a home keeps of the seats that play its character: `seatEventTakes`, and
  whether a seat plays it (`seatPlays`).
- `server/src/pupilNear.js` - a home's ask of the room its page names, for a pupil outside a served room. The room's
  answer is `gsKin.js` `pupilNearInternal`.
- `src/net/realm/ownRead.js` - what a home keeps of the save its seats read, a moved skill's value before, and which
  uses land. `game-server/src/seatReread.js` - a seat's read again, its uses held meanwhile.
- `test/net/ownread.test.js` - a save's read, a move kept until its seat reads it, and the uses that land.
- `test/server/gameserver_reread.test.js` - a seat's read again, the uses before it and meanwhile, and the ask's road
  from the feed through the main thread and the pool, with a home's word that it holds no pupil state.
- `src/net/gsRecLaw.js` - the seal on the game server's record read. `test/net/gsreclaw.test.js` - a seal under
  another key, over other fields, or past its time names nothing.
- `server/src/refereeCredit.js` and `src/net/refereeUses.js` - the uses the relay's referees count, and the swing
  credit both servers take.
- `src/net/realm/ownUses.js` - the home's swing bank and its weighing of the relay's credits.
- `game-server/src/homeFeed.js` - the homes' feed: its producer, its sequences, its bound and `lootEventOf`.
- `game-server/src/laneFeed.js` - `createLaneFeed`, the homes' feed's engine: a lane for each character, its mark,
  the stores it asks for, what it sends again, and the bound that drops none owed.
- `game-server/src/grantFeed.js` - `createFeed`, the grants' feed's engine, and the waits both feeds share.
- `game-server/src/feedLog.js` - `openFeedLog`, the file a feed keeps its queue in, written afresh a step at a time.
- `tools/ownDigest.mjs` - the measure's digest.
- `test/net/ownedfields.test.js` - a save read group by group, each event, each difference and its cap, an act's
  change, the modes read from the setting, and the hub's refusal.
- `test/net/ownmode_hub.test.js` - the setting said at the hub through real rooms, refused or taken, and answered.
- `test/net/gsevlaw.test.js` - a batch's signature for its environment, a grant batch that does not pass for one, and
  a batch's shape.
- `test/server/charhome_events.test.js` - over the real vault: the door, an event applied once, a forged batch, the
  measure's lines and the digest that reads them, an act's change, a restart, and the home feed against the door.
  The `own` frame to a socket that asked alone. The copy's stores under `page` before and after the marks, and a
  home that restarted losing no event, and what went again stored. A home that does not answer sent its events again
  alone, each character's in order. An `own` asked while a hello checks out. A raise and a pack moved by a
  checkpoint, the read asked and answered, and a copy kept with no read. A copy that holds no pupil state says so,
  and the feed hands that to the seat. A new seat's read and a quiet seat end the state at the home.
- `src/systems/wearLaw.js` - the worn set: its slots, `wearVerdict`, `layWorn`. `src/net/gsWear.js` - `wear`, `worn`
  and `kit`. `game-server/src/seatWear.js` - the seat's wear: judged, laid, waited on, told. `src/scenes/gsWearHost.js`
  - the page's side. `test/systems/wearlaw.test.js`, `test/scenes/gswearhost.test.js` and
  `test/tooling/playwear.test.js` - the law, the host, and bots on a real server: a blade, plate and an amulet worn at
  once, the next blow, another player told, a bought piece, a made-up piece refused. `charhome_events.test.js` - the
  set laid on the save and over a checkpoint, and another seat's let be. `storage_take_checkpoint.test.js` - a piece
  taken out of the character's own chest or wagon asks a checkpoint, and a body's piece or coin asks none. Mutants:
  `tools/mutants/equip.json`.
- `test/server/charhome_record.test.js` - over the real vault: the record door's answers and refusals, a revision not
  sent twice, and the game server's read from the home, from the service, and in a player's house. A read the page
  forged names no seat, and a sealed one needs no token. A seat's read again, with no token.
- `test/server/gameserver_hello.test.js` - one seat a character: a replaced seat leaves at once, though its client
  never answers the close, and reads no frame after.
- `test/server/gameserver_seatevents.test.js` - each use a seat counts, the send's beat, a kill and a death, a real
  replay's run and jump, the events from a room worker, the credit, the carries and the held uses.
- `test/server/deathtoll.test.js` - a death's toll: the deaths and rises the server tells, the home's toll on its
  own copy under each claims mode, a second death, a Resurrect's give-back once, a Casual character, a stored toll
  across a restart, and the page's real host over a real home: its screen shows the home's toll and its respawn takes
  none. `test/tooling/playtour_deathtoll.test.js` - bots on a real server die twice, and a rise refused under
  `GS_RISE=refuse` is a death that pays again. Mutants: `tools/mutants/deathtoll.json`.
- `test/server/gameserver_carries.test.js` - the carries on the wall clock, a worker's take and hand-back, a left
  seat that holds none, a join that waits for them, a stuck or lost worker, and a reseat across two real workers.
- `game-server/src/stockKeep.js` - `openStockKeep`: the places' stock on disk, a file a sky day.
  `test/server/gameserver_stockkeep.test.js` - arrows and a bow a page showed before a restart, bought after it; a
  cupboard's taken piece not given again, the rest and another character's copy whole; a torn file and a day past.
- `test/server/stock_rollrepeats.test.js` - every kind of list, at every building type, rolled twice under one name:
  the same list both times, the mods' pieces among it.
- `test/server/containers_played.test.js` - a tavern's treasure pile, a camp's pile and a rite's casket, each the
  server's for its character, their pieces and coin kept once; a take from afar, a hall that stands none, another's
  pile, a coin the list never held; the law's bare take, sea sale and wager, and the stake's room.
- `test/server/stock_ritebreach.test.js` - a rite's casket one a breach: the same breach's wherever it is asked,
  another breach's its own on the same day, and none for a breach whose circle does not stand.
  `test/server/counter_played.test.js` - a counter's buy and sale at the server's price, a page that says it paid
  one gold or sold at the piece's worth, one short of gold, the law off, and the page laying the terms.
- `test/server/gameserver_challenge.test.js` - a served foe's tier past 100, against a page copy the page scaled.
- `test/server/gameserver_picks.test.js` - a lock once a character in a room's life, the room's own relock, the
  snaps and their bound, a chest's pick, and a reseat that counts nothing again. `test/scenes/gspick_host.test.js` -
  the window naming its snaps, the `pick` frame, and the shadow host sending it.
- `test/net/ownseats.test.js` - a use's marks, a join, a leave and a pupil state, and two seats in two rooms. The
  pupil state taken by a new seat's read, and by its seat unheard past the bound, and what is heard.
- `test/server/gskin.test.js` - the ask's seal, the relay's door against the hub's party, one hub request an ask, a
  pupil state told only on a change, and the game server's asker.
- `test/server/pupilnear.test.js` - a room's answer from its sockets and one hub request, the levels the tokens sign,
  the home's ask of a place or a cell, its floor and hold, a seat that plays, and a room that never answers. The home's
  pace and a lesson's mentor on that answer are in `charhome_changes.test.js` and `charhome_fields.test.js`.
- `test/server/refereecredit.test.js` - one bucket a striker across its targets, a pair's floor, the targets' levels,
  a room's gathering, and a duel's strike.
- `test/net/ownuses.test.js` - the home's bank across seats and the relay, and a credit weighed as the page weighs a
  use.
- `test/scenes/gsdoorsave.test.js` - a page entering a served dungeon asks a checkpoint, and a building none.
- `test/server/gameserver_homefeed.test.js` - the producer and its sequences across a restart, a grant's loot event,
  the door's answer, and the feed off.
- `test/server/gameserver_lanefeed.test.js` - the lane feed against a relay the test plays: a store ask answered with
  no store, a restart that owes 45,000 events, the bound's batches, a gap's resend stored, a slow trickle, a home's
  name past the law, and a relay rolled back.
- `test/server/gameserver_feedlog.test.js` - the file's order and mark across a restart, a record done ahead of an
  older one named so no restart sends it, a cut line, the rewrite a step at a time with records added and taken
  meanwhile, a disk that fails, and the grant feed over it.
- `test/server/gameserver_actjudge.test.js` - each act allowed and refused on a built save, a boot, a shape refused,
  and the door: its key, its bound, a full queue, a stale act and a stuck thread.
- `test/tooling/owndigest.test.js` - the digest's states, its caps, the door's lines and its command line.
- `test/server/homedoor.test.js` - over the real service and vault: the door's modes, a tab's join and save logged
  and refused, a new character's first save, a home's commit under `refuse`, and the home's `ready` and `copy`.
- `test/systems/realmHome.test.js` - among the page's home tests: the join refused `home` and the boot through the
  home, a tab's save refused `home` and the boot again, the page-hide checkpoint ahead of the `bye`, and a device's
  copy played, forgotten or set aside, and one from before a service move never played.
- `server/src/homeMetrics.js` - the homes' part of the staff's measure: the process's tally, the minute's send and
  its second try, a turn's flags told, and the gold a home pays and takes. `test/server/homemetrics.test.js` - a
  forged claim counted and told, gold under its keys, steps and a warp, the room's pixel, a failed send, a crowded
  minute, an ordinary refusal, and the switch off.

## Departures

- **An off-hand blow** counts whole on the server, and it counts the right hand's weapon skill: a melee `hit` names
  no hand, so a left-hand dagger never trains Short Blade here. The page weighs an off-hand blow as a fraction of a
  swing, of its own hand's skill. The melee frame names the hand when weapon skills move to the server.
- **A swing's hits across a step.** The hits of one swing that the server takes in two steps take two credits, which
  the swing bank bounds.
- **A shot that earns nothing.** A shot past the rounds the server counts, and one from a seat not yet on its record,
  earn no Archery, where the page counts each loose. The record holds no arrow bought or conjured since the save. A
  shaft stuck in a wall counts again once the seat's body is within `ACT_REACH_M` of it, where the page needs a press.
- **A lock** counts once a character in a room's life. A pick that snaps counts only with its lock's open, where
  the page counts it at once, so a lock left after a snap counts nothing here. The snaps count up to the most
  lockpicks a record held in the room, so picks bought since the record do not count. A zone hall's chest counts
  nothing: its lock turns with the hall's reset, which the server does not hold.
- **The parkour moves and the climb** (the vault, the leap, the mantle, a climb's check) are not counted. The replay
  takes them as free movement, which it places but does not step. The page paces its vault and leap with its jumps.
- **A mentor's partners** count at once. The page waits to take a partner (`MENTOR_JOIN_MS`), to let one go
  (`MENTOR_LEAVE_MS`) and through a fight (`MENTOR_FIGHT_HOLD_MS`), and the server waits for none. It hears of a
  party joined or left at the seat's next ask, up to `KIN_ASK_MS` later. In a room of more than `GS_KIN_NEAR_MAX`
  others, a seat names them in turns, so finding its party can take a few asks.
- **A moved skill** lands at either value until its seat has read the move, and within `OWN_READ_SLACK_MS` of that
  read, since the relay holds a read's time to its own clock. A seat whose record a home answers `held: false` reads
  nothing new and is asked again. With no `GS_PASS_KEY` a seat never reads again, and a moved skill lands at either.
- **A copy kept with no read** weighs nothing until its seat has read the record once.
- **The uses a seat makes while its record is read again** are lost when it leaves before the answer.
- **The carries** (the fractions, the spam counter, the last challenge, the Stealth minute, the swing and jump banks)
  of a seat whose worker died, or did not hand them back in `CARRY_WAIT_MS`, are lost. The character's next seat goes
  on from the carries that seat's join took.
- **Held uses** are weighed on the record when it stands, at its values then. A seat that leaves first loses them.
- **A saved Comprehend Languages** counts only as far as the record casts one on itself, from its book or a piece it
  holds that casts one when used. A mate's gift from before the door, a piece used up since or a spell struck from
  the book counts at that cap, or not at all. The player misses the calm foes past it, for the rounds it had left.
- **The relay's referees** test reach on the pages' poses with no wall between.
- **The dragon's blow** counts the lead hand's weapon from the striker's look, not the hand that struck: a pair's
  off-hand blow counts the lead weapon's skill. A miss on the dragon never reaches its referee and counts nothing.
- **A relay credit** takes no pupil's factor below 100, and past 100 the home's spam counter stands apart from a
  seat's. Where the relay holds no character level for a struck player (a siege, the arena's player bouts), the
  Renown level its token signed stands in.
- **The home's bank** refills at a pair's floor for every character, a quarter faster than one weapon allows: a seat
  and a relay room do not share which hands they saw.
- **A foe's first contact** is its first detection of the seat it hunts. A detecting foe's ear is asked once a game
  minute for each seat, where the page asks it each frame while its foe detects its player.
- **A kill** is counted only, unless the Renown is the server's (The skills the server keeps, Renown). Then its
  foe's level goes to the vault, and the account service prices it.
- **A death** goes only under `GS_VITALS=enforce`. Under `measure` the page's word stands, and where the home holds
  the rules a death costs no gold, since no toll is told.
- **Events do not hasten a commit.** A home commits on the page's checkpoints, as `Character-Home.md` says.
- **The Oghma Infinium** is read once by a character while items are the page's word (`oghmaRead`), so a forged book
  gives its points once (Mac). DFU has no such limit.
- **A shop's price online** is the cast cost without the port's cast-cost powers (sets, Legendary powers, free casts).
  DFU has none of them, and the server cannot read them, so the page and the judge price alike.
- **A book entry's new name** may run to 64 characters, past the maker's 31: the box opens on the name in the player's
  language, which can be longer.
- **A book holds 1,024 spells.** DFU's book has no bound. Past 1,024 a sale and a made spell wait for a delete, and a
  boot keeps the first 1,024.
- **A run stops on a climb.** A climb begun at a run counts the climb alone, where DFU tallies both: one body lane.
- **A journey's swim** counts its real minutes, as its run does, not each game minute the journey passes.
- **A failed journey's fare.** Only a party's arrival that fails asks its fare back. Any other journey that throws
  keeps its fare and its minutes, as it does offline. A free journey that fails keeps its minutes too, since it has
  no fare to ask back.
- **Intensive training is the room's.** Online the room's rules hold Refined Training's intensive session, so it is
  offered as the hall's window offers it. Its four days pass on the page's own clock. The held clock counts one
  session's three hours, so the twelve-hour gate opens as after any session.
- **A temple trains for any divine.** A temple's building names a child faction of its divine, so the judge takes
  any divine's key at a temple. A building the game's files give no type, such as a pack-laid interior, is no hall:
  a session there trains nothing (`untypedSeat`).
- **A building the game's files do not name takes the page's word.** Online the town packs lay out most towns, and
  the judge reads no pack layout and no building past the Bay. There a room, a donation, a named summoning and a spell
  take the page's word for the building, and a session is refused. A classic block gives the type alone: a named
  building's guild and quality are the town's draw, which the judge does not make. So a summoning at any guild hall
  or temple names its summoner, and a room is priced at the page's `q`. The judge reads the page's layouts when
  places move to the server (phase 5).
- **A summoning reads a clear sky.** The judge's thread reads no weather yet, and the page's own run reads none
  either, so a prince who favours rain or thunder answers as under a clear sky.
- **A pupil outside a served room** is vouched for by the relay room its page names. That room is the bound, so a
  partner in sight in the next cell does not count. The room reads the level each token signs, not the level the
  skills owe. Its answer at a checkpoint paces the whole span since the last one, and holds five minutes. A home
  keeps an answer `NEAR_ASK_MS`, wherever the page stands meanwhile, and a partner counts at once, as on a seat.
- **A mastered motion skill's claims** count whole uses at the pace, where past 100 the page's rule counts only the
  ground the body covered (`skillSoftcap.js`). A page that claims steadily while it stands still earns a runner's
  uses. In a served room the game server counts by the ground.
- **The page's word on the foe, the water and the wall.** A Stealth claim needs no foe near, a swim no water and a
  climb no wall: the home reads only the pace.
- **Guild membership for `train`** is the page's word until guilds move to the server.
- **A quest foe's Stealth in a served room is the page's word.** The game server stands no quest foe, so it counts
  the page's `sneak` with no foe to see, once a game minute with its own foes' checks.
- **A quest's lesson shares training's gate** and its three hours, where DFU's TrainPc has no wait. It is owed in the
  save while the gate is shut, so none is lost.
- **A quest's lesson stays free.** It is the session's free twin: it asks no hall, pays nothing and has no training
  cap, so a page may ask one each twelve held hours.
- **Under `skills:server` a lesson is refused** before the judge (`lessonUnowed`, answered `lesson`). Only a quest's
  word owes one, and the server judges no quest's end yet, so its uses would be the page's own. No quest the game
  ships names `train pc`, so no honest page asks one.
- **A loan falls due on the held clock**, 518,400 held minutes after it is taken. DFU counts a year on the sky's clock,
  which a journey or a sentence moves on the page's word.
- **A ship is bought or sold from any seat in a town or a building.** The home does not match the seat to a port:
  the port flag `p` is the page's word.
- **The bank sells no house online.** A home is bought at its door (`purchaseHouse` refuses online).
- **A crossed deed or ship sells for nothing**, and decor placed before the crossing refunds nothing.
- **A default's reputation drop** does not run through a home: the judge has no faction table.
- **A newborn's uses** may hold what its first minutes gave before the first save, at their pace, where DFU starts at
  0.
- **The services' reputations stay the page's.** The judge reads the save's regard and flags for a summoning's price
  and chance. The page raises a donation's favour and records a prince met, until reputation moves to the server.
- **A prince met before greets, and the gold is spent,** as in DFU. "Finish the task you were given first" is not
  said: the judge does not read the quest log.
- **A room's bed is the tavern's first.** The rule draws a bed among the beds the place counts, and the judge's
  reader counts none: it reads no interior's rest markers. Every room rented through a home takes bed 0. Offline the
  bed is drawn among the tavern's rest markers.
- **A new room's end** on the character's clock starts from the save's minute, which may trail the page's by a
  checkpoint.
- **A free station in another character's house pays its fee online.** The house is not in the visitor's save, and
  the home asks a room only for a caravan. Offline it is free.
- **The relay does not check who enters a caravan's room.** The page keeps a private caravan to its owner's choice of
  visitors. A client of its own could sit in any parked caravan and work its stations for no fee.
- **A station placed since the last checkpoint** is not yet in the home's save. Until the next checkpoint, its works
  pay the station's fee, or are refused where the purse cannot pay it.
- **A station of the character's own is not tied to where the player stands.** The home checks that a room in the save
  holds the station. A character whose caravan holds an alchemy station could ask `own: 1` at a shop's and pay nothing.
- **A free station's work is not tied to where the player stands.** The service checks that the room named holds
  the station and is the character's. A character whose home holds a forge can name it from a smith's shop and save
  the smith's fee.
- **A chain's works each pay their own station's fee online**, or work free where the room holds that station.
  Offline they ride the craft's fee. The service cannot tie a work to the craft it serves.
- **A room carries no town layout.** It is honoured at any inn of its town, as a page's room is (`findRentedRoom`).

## Open

- **The purse is still the page's word at a checkpoint.** A money act's gold and the game server's loot coin are the
  home's changes, but a checkpoint keeps the page's purse and letters. The comparison with the home's count comes later.
- **An order's house is granted on the page's word.** The order's rank and flag are guild membership, the page's
  until guilds move to the server. The service holds the building and writes the deed, but it does not check the rank.
- **The page's other gold moves** (a shop, a fine, a quest's reward) are not acts yet. A credit to an account outside
  a bank act is overwritten by the home's accounts, unless the service paid it into the record as well.
- **A Marks sale kept unanswered from before this law** settles as a repeat: the record never took its gold, and the
  page's credit through a home is overwritten.
- **A yard's purchase** has no act yet.
- **The Broker's proof does not ask where the character stands.** The home cannot tell whether her cage is open, so
  a ware is held to its day, its slot and its embers alone.
- **A sigil's rise is held to time, not to kills.** The home sees neither the kills nor a set's reach, so any piece
  may grow at the catch-up's pace of the account's hourly Renown bound.
- **A piece's price is the page's word** within the decor law's bounds, since the judge cannot measure a model. A
  piece paid low gives back as little, so no gold is made.
- **A cell seat trails by up to 2 seconds.** A page that crosses two cells faster is seated in the first until its
  next pose. A journey asked then is asked again, about a second later, once the page has said its place.
- **An act's cost and its tests are still the page's word.** A reset and a swap pay gold, and gold is the page's
  until its group comes under the server. A mastery asks for a skill at 100, and skills are the page's too. The judge
  reads both off the page's checkpoint. Each closes when its group moves to `server`.
- **Most skills still earn levels on the page's word.** A level is owed from the skill sums, and thirty skills are the
  page's until their groups move. A cheater who raises them is owed levels, one an act, never past an honest level
  45's level, attributes and health. The account service's `trustedLevel` (one level each 300 seconds of play) stays
  until the last skill moves (Mac).
- **A raise reads the page's uses of its thirty slots.** The judge's pass weighs them as the checkpoint said.
- **The climb's timer is its slip check**, about three times a steady climb, so a page at the climb's pace earns
  that much more.
- **A restart** gives the pace back the time the home could not hold, at most `RESTART_ROOM_MS` (a checkpoint's
  period and the wait after a drop). The held clock gains none of it, so the held gates open that much later.
- **A pupil's seat quiet for five minutes** loses its pupil state until its next use, when the home says it holds
  none and the relay tells it again. In that gap the relay room its page names speaks for it, as outside a served
  room.
- **Practice made while the socket is down** counts only as far as the held clock ran, which is 30 seconds past a
  drop.
- **Owed lessons** are asked only while the page is open.
- **A spell's price and the spellbook it needs are the page's word.** A sale and a made spell pay gold, and a sale
  needs a spellbook in the pack. The price's other inputs are the page's too: the shop's quality `q`, the hall's band
  `f`, and the guild, for `spellMake` asks no membership. Gold, items and guilds are the page's until their groups
  move.
- **A curse is the page's word.** The curse whose spells the book holds is read from `activeEffects`, the page's until
  the effects' group moves, and a boot's repair makes a curse from a curse spell's tag. So a page that writes a curse
  gets its spells at the curse's price until then.
- **The Witches Festival's edge.** The page prices by its own sky, and the judge by the sky's law at its own clock. In
  the festival's first or last minute the two can price a sale on either side of it.
- **The home's word has no digest yet.** A checkpoint kept against the page logs `fields: <id> kept <fields>`, and a
  refused act logs `acts: <id> <act> refused: <why>`, in the relay's journal. `tools/gsDigest.mjs` reads only the game
  server's journal.
- A home that answers slowly, within the door's 5 seconds, holds the other lanes in its post until it does. A batch
  with no marks waits on it too, and one home that does not answer makes the door answer 503, so the game server
  sends the whole batch again. The other homes apply nothing twice.
- A checkout reads a fresh copy and forgets the producers' sequences. An event sent again after the character came
  back applies a second time. Only an event no answer reached is sent again, so this is rare.
- A difference carries no reason. The page's change log, with a reason for each change, comes with the record's
  groups (phase 3).
- Under `page` and `measure` a home answers the game server the page's save, so a seat's record is as the page wrote
  it. Under `enforce` it is to answer the owned copy's values.
- **The checkpoint at the door.** A page entering a served dungeon asks a checkpoint, so the record carries what it
  did at the door, such as a Comprehend Languages cast there. The seat's record read can come first, and then the
  server reads the record before it.
- `ownMode` has no row in `RELAY_CFG_KEY_MIN`, since the relay's version did not move with it. A page says it to any
  relay that takes settings, and an older relay closes the hub link on it.

## The phases

| Phase | What | State |
| --- | --- | --- |
| 1 | Identity: the relay's pass for a seat's relay id, one seat a token, private credit frames | built |
| 2 | One writer: the event door, the owned copy, the modes and the feed on disk | built |
| 2 | One writer: the game server reads the seat's record from the home, and the homes' door measures or refuses the bypasses | built |
| 3 | The save's owners, the act door and the judge; the makeup under the server | built |
| 3 | Level, attributes and maximum health; the newborn's class; customs closed | built |
| 3 | The spells: the book's rule, the four spell acts, the boot's book and the newborn's book | built |
| 3 | The clocks, the held clock and the five motion skills: numbered changes, practice at its pace, the raise, training and lessons, the newborn's skills | built |
| 3 | Gold: coin and paper as numbered changes, money acts by id, the bank and the ship as acts, the deeds and decor, the boot's loan pass | built |
| 3 | The other skills, then the rest of gold, then items, then standing, crime, ranks and quests, each under the server | later |
| 4 | Health and fights between players from the server's numbers | later |
| 5 | The places: the rest of the dungeons, buildings, and the world's cells | later |
