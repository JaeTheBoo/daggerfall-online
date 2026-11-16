# Synth

The Synth (`src/systems/synth/soundSynth.js`) makes Daggerfall Online's own sound for every clip DAGGER.SND held: 458 clips,
made in code from each classic clip's measure. The sound engine reads no sound file, and the browser stores none.

## The measure

`tools/soundMeasure.mjs` reads a few numbers off each clip into `src/systems/synth/soundTable.js`: its record id, its
name in DFU's SoundClips, its length at 11,025 samples a second, and over 32 even windows its loudness, its noisiness
(the share of samples that cross zero), its pitch (the period a window best matches itself at, 0 for none) and its
brightness. The names come from `--names SoundClips.cs`, or else from the table as it stands; a `--names` file that
is not there stops the tool. `test/systems/synth/soundSynth_arena2.test.js` holds the table to a fresh measure.

## How a clip is made

- Each window is a tone at its pitch and a noise of its brightness, mixed by its noisiness and eased into the next.
  The tone takes more partials as it brightens; the noise runs through a low pass as dark as the window.
- A role read off the clip's name adds its own turn: a voice's vibrato, a door's creak, a cricket's chirp, the crack of
  a blow or a step, water's bubble, a spell's shimmer. A clip with no role keeps its measure alone.
- The role comes from whole words of the name, split at its capitals: `ActivateRatchet` is no rat. A voice is tested
  before the ambience, so the ten `AmbientPeople` clips are voices, and the wind's own words come before both.
- Each window is set to its measured loudness, and the clip eased in and out over up to 64 samples, so none starts or
  stops on a click.
- The seed is the clip's index: every client hears the same samples.

## In the engine

A clip costs up to tens of milliseconds to make, and all of them most of a second, so none is made twice and none
waits for its first play. `synthClip` keeps each clip it makes. `AudioEngine` (`src/systems/audio.js`) makes every
clip's buffer in the page's idle time from boot (`warmClips`), a slice at a time, and keeps it by index; a clip
played before its turn is made then. A phone or tablet, where all of them would hold some 30 MB, makes each clip at its
first play instead. The buffer then holds the only copy. `samplesOf` hands a copy of a clip to the
sounds built from clips (the Arena's crowd, the town's murmur and tavern, the spell impacts), so a caller may hand it
to the sound worker.

`soundIndexForId` finds a record id's index off the table, the first record for an id two records carry, as DFU's
`GetRecordIndex` does. `ensure` turns sound on with no file, and the front door boots it for the menu's clicks. A
player's sound pack still plays over a clip (`src/systems/soundReplacer.js`).

## Rules

- A clip keeps its classic clip's length and its loudness window by window, so every caller's timing holds.
- Never a copy: no clip's waveform moves with its classic clip's past 0.9, and half move under a tenth. A steady tone at
  the measured pitch can line up by its phase, never by its samples.
- The tests check each clip by its measure, not by ear.

## Code and tests

- `src/systems/synth/soundSynth.js` - the clips and the ids; `test/systems/synth/soundSynth.test.js`
- `src/systems/synth/soundTable.js`, `tools/soundMeasure.mjs` - the measures; `test/systems/synth/soundSynth_arena2.test.js`
- `tools/mutants/synth.json` - the mutants
