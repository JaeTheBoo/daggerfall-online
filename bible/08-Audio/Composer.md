# Composer

The Composer (`src/systems/song/composer.js`) writes DFO Online's own song for every song MIDI.BSA held: 131 songs,
each written in code from its classic song's measure, under the classic song's name. The music service reads no music
file.

## The measure

`tools/songMeasure.mjs` reads a few numbers off each song into `src/systems/song/songTable.js`: its tempo, its length in
ticks and the tick its last note ends, its key (the tonic and mode its notes best fit, by Krumhansl and Kessler's
profiles), how its notes spread over eight sections, and for each channel its instrument, note count, lowest, highest
and mean note, mean velocity and length, volume and pan. Placeholder notes at velocity 4 or less are not counted.
`test/systems/song/composer_arena2.test.js` holds the table to a fresh measure.

## How a song is written

- The harmony is the measured key's chords, a chord to a bar, or longer where the pads hold long notes. Chords come in
  four-chord phrases in the form A A B A. An A phrase ends on the dominant and a B phrase on the tonic; minor's
  dominant takes the raised leading tone.
- Each channel takes a role from its measure: `kit` on the drum channel, `hit` for a struck drum on another channel,
  `bass` below middle C's octave, `pad` for long notes, and `arp` for the rest. The busiest high part leads.
- The lead sings a tune for each phrase and sings it again where its letter comes back, its last bar sometimes varied.
  The bass walks the chord's root and fifth, pads hold a chord tone each, arpeggios climb the chord, and the kit plays
  a sixteen-step pattern of the pieces its range holds, with fills at a phrase's end.
- Every part plays its measured instrument, level and pan, in its measured range, at about its measured share of
  notes; a quiet section keeps fewer bars. Notes end by the classic song's last note, and the song loops at its length.
- The seed is the song's name: every client hears the same song.

## In the service

`MusicService` (`src/systems/music.js`) turns music on with no file. `playSong` plays a song made in code by its own
name first (the Warden's, the Hour's, the arena's, the sea's), then the Composer's by its MIDI.BSA name, each written
once and kept. A music pack still plays over a song by name (`src/systems/musicReplacement.js`). DFU's playlists
(`src/systems/song/songManager.js`) pick the names, as before.

## Rules

- A song keeps its classic song's length, tempo, key, instruments and ranges, so every playlist and fade holds.
- Every note of a channel that spans an octave is in the measured key's scale.
- Never a copy: no song strikes a tenth of its notes on a classic note's channel, tick and pitch, and half strike under
  one in a hundred.
- The tests check each song by its measure, not by ear.

## Code and tests

- `src/systems/song/composer.js` - the songs; `test/systems/song/composer.test.js`
- `src/systems/song/songTable.js`, `tools/songMeasure.mjs` - the measures; `test/systems/song/composer_arena2.test.js`
- `tools/mutants/composer.json` - the mutants
