# Performances

Songs played on the instruments (`06-Systems/Instruments.md`), alone or together. A player learns a song from its
sheet, raises an instrument and plays its part on a lane of falling notes. Players near the song hear every part in
time. Anyone with a free part may join, and listeners who hear most of a song played by players carry its buff away.
Daggerfall's musicians and the living world's minstrels play the same songs in taverns and markets.

## How it works

**The songs** (`src/systems/instruments/songScores.js` `SONGS`). Twelve songs, each in four parts: the Lute, the Flute,
the Recorder and the Tambourine. Every note is one of its instrument's eight keys (D Dorian, `instrumentVoices.js`), so
a song's notes are the keys the player presses. Each part is written as code, a step a character (`readLine`). The
Lute's line is built from the bars' chords (`chordLine`) and the Tambourine's from a beat and its fill (`drumLine`).
Every song is sixteen bars, played A A2 B A2, and lasts 24 to 40 seconds. A song's index is its name on the wire and on
its sheet, so the table only grows at its end.

**Where songs come from.** Each of the nine provinces has a song of its own (`home`), and three are anywhere's. Every
bard knows A Simple Air (`STARTER_SONG`). The songbook keeps the rest, each with the day its sheet was read
(`songbook.js`, the save's `songbook` slot). Collections lists them on the Songs page
(`src/ui/collections/gatheredPart.js`).

**The sheets** (`songSheets.js`, its drop and read shared with the music box's in `src/systems/sheetDrop.js`). A song
sheet is the music box's Sheet music item (`musicSheetRow.js`), its `message` `SONG_SHEET_BASE` (1000) plus the song's
index. The box's tunes sit below that, so one Use handler reads both (`musicBox.js`). Read, a sheet teaches its song and
is spent. If the song is known, the sheet is kept to sell. A foe of the player's own killing blow drops one at
`SONG_SHEET_CHANCE` (1 in 40). It is a song of the province the player stands in (underground, its dungeon's) or of
anywhere, and a song not yet known three times in four (`songSheetFind`).

**Playing** (`instrumentPlay.js`). With an instrument up, the ninth hotbar key opens the songbook and the tenth stops a
song. The songbook (`src/ui/songStage.js`) lists the songs near the player with a part free for the instrument held,
then every song known. The up and down arrows walk the pick through the whole book, onto the next page past a page's
last row; the right arrow plays the song picked; the left turns a page back, and on the first page closes the book.
Keys 1 to 8 choose a row and the ninth turns the page. A song begun alone starts the lane's lead (`LANE_LEAD_S`) away.
The part played is the held instrument's, and raising another instrument stops the song.

**The lane.** Each note falls to the line in its key's column as its moment comes. The lane is drawn the way the player
last played (`noteKeys.js` `noteLayout`, kept on the prefs' shelf): four arrow columns, a square mark for a plain arrow
and a round one for Shift with it, or eight number columns. A press within `HIT_GREAT_S` of its note is great, within
`HIT_GOOD_S` good, and a note past its window unpressed is a miss (`performance.js` `judgePress`). Every press sounds
its key, so a wrong key is heard as a wrong note. The quality is the hits' worth over the notes judged: a great hit
counts whole, a good one `GOOD_WORTH`. When the song ends the HUD says how well it was played.

## Together

**One song, no leader.** A song is its index and its start on the shared clock. Every part with the same two is the
same song (`liveMusic.js`). A player joins a song with their instrument's part free, and is judged from the first bar the
lane can show whole (`joinBar`). No sheet is needed to join.

**The parts, in time.** Every part but the player's own is played from its score: each note is asked for
`SCHEDULE_AHEAD_S` ahead on the audio clock, at its player's place (`audio.js` `play3d`'s `at`). Parts within
`MUSIC_EARSHOT_M` (30 m) are heard and fall off as the peers' own sounds do, through the place's scope for them (the
peer's source carries it as `heard`, `peerMusic.js`), so a place that hears the others quieter hears their songs so too.
A part played below `PATCHY_BELOW` quality is patchy to the others: its notes drop as its quality falls (`notePlayed`).
A free note, played with no song, reaches the others the moment it is struck.

**The room's music.** While a song is played within `MUSIC_HOLD_M` (20 m), the room's own music gives way. It fades once
as the song begins, and the director's song returns when it ends (`src/scenes/performanceHost.js` `songsHoldMusic`).

## The buff

**Heard to its end.** A listener within `SONG_HEAR_M` (25 m) for `SONG_HEARD_SHARE` (three quarters) of a song played by
players carries its buff away when it ends. The players count too. A song stopped early leaves nothing, and an NPC's
song gives no buff: a bard's buff is a player's to give.

**What it gives** (`songBuffs.js` `SONG_BUFFS`). Each song has its own buff, sideways of combat. It raises a non-combat
skill (Climbing, Etiquette, Mercantile, Running, Swimming, Stealth, Streetwise, Lockpicking, Jumping, Medical) or a
comfort: the cold or the heat felt less, less fatigue, a softer fall, rain soaking less, more carried. It never raises an
attribute, a blow or a guard, so it is outside the power ceiling's products. The fold `songBuffFold` lays it on the
entity's modifier channels (`src/systems/entityMods.js`).

**How long.** One part gives 120 game minutes, two 180, three 240, four 360: 10 to 30 real minutes
(`SONG_BUFF_MINUTES`). The playing's quality scales that from half to whole. More players and better playing make it last
longer, never stronger. One song's buff stands at a time: a new song's replaces it, and the same song's is renewed,
never shortened. It rides the active effects as a dish does, so it is saved, shown on the HUD and the party card, and cut
short in a duel (`src/combat/pvpBuffs.js`).

## The NPCs

**Daggerfall's musicians** (`npcMusicians.js`, `musicianIds.js` `MUSICIAN_FLATS`). The lutist (182.51), the flutist
(182.50), the flute player (182.37) and the drummer with the tambourine (182.52) stand in many interiors. Each standing
one plays its instrument's part of the room's set, its sound over its feet. The interior publishes them every frame its
flats tick (`src/scenes/interiorContext.js`). A Morrowind body never dresses one: its instrument is its picture. Every
body path asks the picture, not the role (`isMusicianFlat`: `src/characters/peopleBodies.js`, `rosterBodies.js`,
`src/world/travellerSprites.js`), so a minstrel playing keeps its picture too.

**The room's set** (`npcSongAt`). A room's NPCs begin a song every `NPC_SLOT_MS` (46 s) on the shared clock,
`NPC_LEAD_MS` into the slot, and rest after it. The song is the room's and the slot's, so every NPC in a room plays the
same song at the same bar and every player there hears the same moment. A room is named by its place's map pixel (off
the scene's door), its block and its record, as every player names it, so one block in two towns plays two sets. A band
near the player holds the room's music through its rests too. While a player's own song is played near, the band rests
and leaves the room to it.

**The minstrel.** The living world's minstrel plays its instrument, seeded by its name (`minstrelKindOf`). In its tavern
evening it plays the room's set with the room's own musicians (`src/scenes/livingWorld/livingIndoors.js`). At the market
it busks a set of its own (`src/systems/livingWorld/livingTown.js`), from 11:00 for three to five hours and done by
16:00; its tavern evening runs from 18:30 to 23:00 (`src/systems/livingWorld/dayPlan.js` `MINSTREL_BUSK_H`,
`MINSTREL_PLAY_H`). While it plays, it stands as Daggerfall's musician of its instrument. Spoken to, it offers the sheet
of a song the player neither knows nor carries, for `SONG_SHEET_PRICE` (60 gold)
(`src/scenes/livingWorld/minstrelOffer.js`). Its book holds every song, so a minstrel is how a bard far from a song's
home finds it.

## Online

**The pose** (`src/net/wire.js` `validPose`). It carries `ik` the instrument up, `in` the free notes played (a count
times 16 and the last note; the count only grows, and is said only once a note follows a raise or a song), and the song:
`ps` its index, `pp` the part, `pt` its start modulo `POSE_SONG_TS_MOD`, `pq` its quality in tens. Each is bounded and
omitted with none up. A change goes out at once (`poseChanged`), the quality's too: a listener drops a pose that says
nothing new, so a quality only on the heartbeat would never reach it. Another player's instrument is heard through
`src/net/peer/peerMusic.js`. A note before their name shows they play a song (`src/ui/nameLayer.js`).

**Held in their hands** (`src/net/peer/peerPlaying.js`). A peer drawn as a forged class sprite who stands still with an
instrument up is drawn from its class's playing archive (`src/systems/studioArt/forgePlaying.js`): the instrument in
its hands, no weapon. A song's player strums round its four frames at `PEER_STRUM_FPS`, a free note is one stroke
through them, and otherwise the first frame holds. A walk, a seat, a ride or an act is drawn as before, and the class
sprite stands until the playing archive has loaded.

**The shared clock** (`src/net/sharedClock.js`). The welcome sets it roughly. The relay then answers a ping in any room
(`clk`, the Room's `_clockFrame`), and the clock takes the median of a burst of samples, each the relay's time less the
round trip's middle (the Elite Breach's law, `src/net/eliteGates/egClock.js`). A relay before `CLOCK_RELAY_MIN` closes
the socket on `clk`, so a client sends it none. Each ping wakes the room's relay, which a quiet room is let sleep
between poses, so the pings go only while an instrument is up or another player's song is in earshot
(`setSharedClockWanted`). A new room takes fresh samples, and the corrected offset stands until they come. A welcome
more than `ROUGH_OVERRULES_MS` from it overrules it: this machine's clock has moved.

## The hosts

The songs' frame is `performanceFrame`, first in the world host's music chain (`src/scenes/world.js`), and
`songsHoldMusic` is last. The chain runs every frame of every mode before the modal return, so the street, interiors
(`src/scenes/worldModes.js`) and dungeons (`src/scenes/dungeonContext.js`) are wired through it. FLAGGED: the
standalone `?exterior` route (`src/scenes/exterior.js`) and `?dungeon` route run no scores, so no songs are heard there.

## Rules

- **Sideways, never stronger** (POWER-CEILING): a song's buff raises no attribute, blow or guard. More players and better
  playing make it last longer, never stronger.
- **One at a time** (STACK-CAP): a song's buff is renewed, never stacked and never shortened.
- **Made, never recorded**: the songs are written as code and played by the instruments' own voices.
- **Every province**: each of the nine has a song of its own, found where it is at home and sold by any minstrel.

## Daggerfall Unity

Daggerfall has no songs to play and DFU none either: its musicians are still pictures, and its taverns play the
SongManager's tracks. The songs, the lane, the buffs, the musicians' sound and the minstrel's sale are the game's own.

## Code and tests

- `src/systems/instruments/songScores.js`, `songbook.js`, `songSheets.js` - the songs, the book and the sheets
- `src/systems/instruments/performance.js` - a performance judged
- `src/systems/instruments/songBuffs.js` - the buffs
- `src/systems/instruments/liveMusic.js` - the songs near the player, their parts in time, the hearing
- `src/systems/instruments/npcMusicians.js`, `musicianIds.js` - the NPCs who play
- `src/scenes/performanceHost.js`, `src/ui/songStage.js` - the frame, the songbook and the lane
- `src/net/peer/peerMusic.js`, `src/net/sharedClock.js` - other players' instruments and the shared clock
- `src/net/peer/peerPlaying.js`, `src/systems/studioArt/forgePlaying.js` - other players drawn playing
- `test/systems/instruments/songs.test.js`, `test/systems/instruments/livemusic.test.js`,
  `test/systems/studioArt/forge_playing.test.js`

## Open

- A Morrowind body, an Eye of the Beholder set, a doll and a class the forge has not drawn playing hold no instrument
  yet: the note before their name stands for it. The mages' looks (485, 486) wait on their robes drawn playing.
