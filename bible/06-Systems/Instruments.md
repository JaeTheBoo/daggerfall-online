# Instruments

The bard's instruments: the Lute, the Flute, the Recorder and the Tambourine. They are the four instruments
Daggerfall's own musicians play in its townsfolk's pictures (TEXTURE.182: the lutenist with his foot on a chest, the
flautist, the green-clad piper and the tambourine player), built in the woods, gut, bone and brass those pictures paint.
The player buys one, raises it into both hands and plays its eight notes on the arrows. The first-person art is the
forge's own (`07-Rendering/First-Person-Forge.md`).

## How it works

**The items** (`src/systems/instruments/instrumentItems.js`). Four custom templates past DFU's table, 566 to 569
(`src/systems/instruments/instrumentIds.js`), filed in the miscellany (UselessItems2). The General Store's and the Pawn
Shop's shelves stock them through DFU's own custom-item loop, gated by each row's rarity (`src/systems/shopStock.js`):
the Lute is the rarest and found only in better shops. None stacks. Each has its own words under its name
(`INSTRUMENT_LORE`) and its own picture in the pack, archive 566 a record a kind, which exists only as the forge's art.

**Wielding** (`src/systems/instruments/instrumentPlay.js`). Use, from the pack, the hotbar or a quick slot, raises the
instrument into both hands and closes the pack; the HUD says how to play it. Use again lowers it, and another
instrument's Use takes its place. The weapon rig keeps it up each frame (`src/combat/weapon/weaponRig.js`
`keepInstrument`): it puts the weapon away once, silently, as the instrument rises. Readying a weapon, readying a spell,
a climb, a profession's act or the instrument leaving the pack lowers it. It may be raised in the saddle, as DFU draws a
weapon over the horse: both hands hold it, so the reins' hands are not drawn (`src/systems/horse/rideHands.js`).

**Playing** (`src/systems/instruments/noteKeys.js`). While it is up, the four arrows play its low four notes, left to
right, and Shift with an arrow plays the high four, as a rhythm game lays them out. The keypad's 1 to 8 play all eight,
and so do the first eight hotbar keys as bound (`NOTE_ACTIONS`). The ninth and tenth keys, and the keypad's 9 and 0,
are the songbook and the stop (`SONGBOOK_ACTION`, `STOP_ACTION`). The player's bindings come first: a key bound to a
hotbar slot plays that slot, and a key bound to walking walks. The attack button plays the last note again.

**The keys' listener** (`src/ui/instrumentKeys.js`). It takes the keys on the window's capture and stops them, and the
hotbar, the quickslots and the action ladder stand aside for them (`instrumentHoldsKeys`). Nothing is taken while a
window is up, while text is typed, or while a window's button or list has the focus. The enhanced hotbar is not shown
while one is up: the instrument lies across its place, and a song's lane names the keys. It still shows under the
pack, where items are dropped on it.

**A musician strolls.** With an instrument up the minute's fatigue band is a step lighter: nothing at a walk, and the
walk's price at a run (`src/systems/worldTick.js`). A climb and a swim keep their own: in the water, a run with one up
is priced as a swim.

**The notes** (`src/systems/instruments/instrumentVoices.js`). Each key is one note of D Dorian: the Lute from D3, the
Flute from D4, the Recorder from D5. The Tambourine's eight are strokes: two full strokes, two taps, a damped stroke,
the jingles alone, and a short and a long shake (`TAMBOURINE_STROKES`). Each voice is made as samples, as the wind is,
and played flat on the sound effects' bus (`src/systems/audio.js` `registerSamples`). The Lute is a plucked string in
doubled courses; the Flute a breathy tone with a vibrato coming in; the Recorder a hollower tone with its windway's
chiff; the Tambourine a skin's falling thump and its brass jingles rattling after it. Their noise is seeded, so a note
sounds the same every time. A kind's eight voices are made one a tick before its first note (`warmVoices`): when it is
raised, and when a musician of that kind first plays near (`src/systems/instruments/liveMusic.js` `setMusicSource`).

**The hands** (`instrumentHand`). The tools' art draws them (`src/combat/toolArt.js`, `src/combat/toolForge.js`
`TOOL_FORGE`): each frame snapped to the player's palette, its grey (the sleeve) dyed as iron, on the canvas its table
stands on the 320 x 200 screen, drawn smaller than forged (`TOOL_SCALE`: the Lute 0.6, the Tambourine 0.58, the Flute
0.78, the Recorder 0.85) so the Lute no longer spans the screen. Each shrinks toward one point on the screen's bottom
edge for all its frames (`TOOL_ANCHOR_X`): the side its arm leaves the screen by, so no sleeve ends in a cut - the
Lute's right edge, the Tambourine's left, the middle for the pipes. The Lute plucks through four frames and rests; a
pipe holds each note's fingering while the note sounds; the Tambourine strikes in four frames or shakes for its
stroke's length. A left-handed player's are mirrored.

**In armour.** The hands wear the gauntlets worn (`src/combat/fistArmour.js` `fistArmourOf`): each of the twelve sets
and the Thieves Guild's has its own frames of every instrument (`<state>-<frame>_<Set>.png`,
`ARMOURED_TOOLS`), its metal dyed as a punch's. Leather, chain and steel keep their own colours. With no gauntlets, or
until a set's frames are in, the bare hands are drawn.

**The art** (`tools/sprite-forge/instruments.py`, `tools/sprite-forge/fpinstruments.py`). Each instrument is made
from numbers: the Lute's bowl of narrow staves and dark spacers, its spruce belly and carved rose, its fretted neck and
bent-back pegbox; the Flute's boxwood tube with bone rings; the Recorder's pearwood pipe with its beak and window; the
Tambourine's bent-wood hoop, vellum head, brass tacks and five pairs of jingles. Both arms are the climbing hands' arm
in its glove and sleeve, the right a true mirror of the left. An open hand is set by its knuckles and its elbow, low and to its side in the eye's own space; each fingertip and thumb is
then bent onto its own mark, its hole or the wood's far side (`aim_digit`). Last the hand is settled: moved out until
its palm and forearm are clear, each digit still in the wood moved the least it must be (`settle`).

**How each is held.** As it is played, seen from the player's own eye, every thumb on the inside of its grip. The
Lute lies low and flat across the bottom of the view, the back of its bowl toward the eye, its neck out to the left.
The left forearm rises from below to fret near the nut: its thumb behind the neck, each fingertip on a string at the
first four frets (`FRETTED`). The right forearm rises from the elbow at the side and bends over the bowl's upper edge,
the hand over onto the strings (`r_elbow`, in the eye's space). The Flute's holes face away. The Recorder's beak is at
the lips, at the bottom of the view, and the pipe points straight away, its holes toward the eye. Both forearms
rise from below, each fingertip on its hole, the thumbs under the pipe.

**The Tambourine's hold.** Its head faces the eye. The left hand holds the rim at its lower left: its thumb on the
head, its fingers round behind the frame. The right hand strikes the head's right half from below, clear of the left,
and drops away for a shake.

**The fingerings.** A pipe's frame for a note lifts each finger whose hole that note leaves open: the six-holed Flute's
D Dorian, F and C cross-fingered and the octave overblown, and the Recorder's with its thumb hole
(`FLUTE_FINGERINGS`, `RECORDER_FINGERINGS`).

**The shading.** The instruments are lit as our hands are, in the climbing hands' light. Each instrument's materials
are graded on its own render onto Daggerfall's tones for their like (`fpinstruments.py` `TONES`): the Lute's staves and
the Recorder's pearwood onto the battleaxe's haft, the Lute's belly, the Flute's boxwood and the Tambourine's vellum
onto the held map's parchment. The Lute's staves and their spacers share one grade, so the spacers stay dark. Gut, bone,
brass, ebony and the rose keep their own colours for the palette snap. The icons are each instrument alone, rendered at
their own size and outlined dark as Daggerfall's are.

## In third person

The forge's two bodies play each instrument in an animation of its own (`tools/sprite-forge/playing.py`), four frames
in each of the five views, the same keys on either body. Each instrument is laid by the body's own joints and lips, and
both arms are solved onto it. Each instrument is a layer of its own, drawn in its own playing alone.

- **The Lute** (`play_lute`): against the body, its tail at the right hip and its neck rising to the left. The left
  fist frets near the nut and slides a fret; the right hand strikes down across the strings and up. The head looks down
  at the frets, and the body rocks.
- **The Flute** (`play_flute`): out to the right at the lips, both fists on it, the elbows up. The body sways, and the
  flute dips and lifts with it.
- **The Recorder** (`play_recorder`): at the lips, pointing down and ahead, the left fist over the right, the elbows
  out. The head nods it with the beat, and the knees give.
- **The Tambourine** (`play_tambourine`): raised in the left fist by its hoop at the head's height. The right hand
  strikes the head, falls to the hip while the drum is shaken, and comes back. The body steps into the stroke.

The classic outfits' gear is drawn over them (`public/art/studio/forge/layers/<body>/`).

## Rules

- **Lore-true and Daggerfall's look** (the owner): the instruments are the four Daggerfall's own musicians play, each
  wielded and played, shaded as the forge shades Daggerfall's own weapons.
- Their pictures and frames are the forge's own, rendered from numbers; no ARENA2 pixel is in them. Daggerfall's
  musicians were looked at for which instruments and how they are held, never traced.
- Their sounds are made, never recorded: nothing ships but code.

## Daggerfall Unity

Daggerfall has no instrument item and DFU none either: the musicians are flats that stand in taverns and streets. The
templates, the Use, the voices and the frames are the port's own. Their shelving is DFU's custom-item loop
(`DaggerfallLoot.cs`'s custom items), unchanged. A departure: the lighter fatigue band. DFU's minute band
(`PlayerEntity.cs`) prices a walk and a run the same whatever the hands hold.

## Code and tests

- `src/systems/instruments/instrumentIds.js` - the numbers, the kinds and their frames
- `src/systems/instruments/instrumentRows.js` - the rows, a leaf the item law reads on the account service
- `src/systems/instruments/instrumentItems.js` - the rows registered, the words, shelves, Use and pictures
- `src/systems/instruments/instrumentPlay.js` - the instrument up, its notes and the hands' frame
- `src/systems/instruments/instrumentVoices.js` - the voices
- `src/systems/instruments/noteKeys.js` - the arrows, Shift and the keypad as notes; the lane's way
- `src/ui/instrumentKeys.js` - the note keys
- `tools/sprite-forge/instruments.py`, `tools/sprite-forge/fpinstruments.py` - the models, holds and renders
- `tools/sprite-forge/playing.py` - the forge's bodies playing them, in third person
- `test/systems/instruments/instruments.test.js` - rows, Use, keys, keeping, frames, art on disk and the voices' pitch
- `test/systems/instruments/notekeys.test.js` - the arrows and Shift, the keypad, the player's bindings first, the
  listener, the lane's way, the smaller hold and its anchor, and the lighter walk

**Songs.** The ninth hotbar key opens the songbook and the tenth stops a song. A song is played on the same keys,
judged against its part, and heard by the players near (`06-Systems/Performances.md`).

## Open

- Online, other players hear every note and song, but a peer's body does not hold the instrument.
- The player's own third person is the layered body, not the forge's: it draws no instrument, and the Morrowind body
  draws none either. The notes still play. The forge's playing waits for the forge's bodies to dress the player.
- The armour sets are not drawn in the forge's playing yet: only the classic outfits' gear is.
