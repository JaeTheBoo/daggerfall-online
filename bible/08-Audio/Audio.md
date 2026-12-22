# Audio

Audio is everything the player hears: Daggerfall's own sound effects from DAGGER.SND, its music from MIDI.BSA played by
our own synthesiser, the ambience of towns, dungeons, wind, sea and wild, footsteps, horses, and the volume sliders that
control them. The data path follows DFU's call sites, clip indices and volumes; the engine that plays them is our own
WebAudio code.

## How it works

### The engine (`src/systems/audio.js`)

- `src/formats/sndFile.js` reads DAGGER.SND (459 sounds). Records decode lazily from 8-bit unsigned PCM
  (`pcm8ToFloat32`) and cache by index. `src/systems/soundClips.js` carries the SoundClips DFU uses, indices verbatim,
  with DFU's swing-pitch and hit-sound families.
- `AudioEngine` plays one-shots, positional sounds (HRTF `PannerNode`s with the camera as listener) and loops. The
  context starts suspended and resumes on the first pointer, key or touch; until then every play is a silent no-op.
- **Handedness.** The scene is DFU's left-handed frame and WebAudio is right-handed, so every listener and source
  position is turned once at the audio door (`audioFrame`, negating z). Callers speak scene coordinates.
- **Voice cap.** One-shots take one of `REAL_VOICES` (32). At the bound a positional shot plays only if it reaches the
  ear at least as loud as the quietest sounding one, which fades out over `VOICE_FADE_S`; a flat shot always plays. Every
  finished chain is let go (`releaseNodes`). Loops and beds are not counted.
- **Limiter.** Every bus reaches the speakers through one stage (`_limiter`): a compressor as a limiter (`LIMITER`, -3 dB,
  20:1), a trim that cancels its make-up gain, and a soft ceiling (`limitAmplitude`) so nothing passes 0.98. Everything
  under -3 dBFS plays exactly as before.

### Sound sources

- **Actions:** an RDB action plays its sound on every Play, from the mover's live position.
- **Torches and animals:** dungeon torch flats burn audibly; town animal flats (dogs, cats, pigs, cows) bark and call
  (`src/systems/animalAmbience.js`).
- **Scene ambience:** DFU's `AmbientEffectsPlayer` presets (dungeon drips and moans, bird calls by day, crickets at night,
  rain and thunder) are ported in `src/systems/ambientEffects.js` (`presetForExterior`).
- **Footsteps:** DFU's player footsteps by ground; Immersive Footsteps' surfaces (`src/systems/immersiveFootsteps.js`).
- **Foes:** DFU's EnemySounds attract loop and attack sounds, at the monster volume (`src/systems/monsterVolume.js`).
- **Better Ambience** (`src/systems/betterAmbience.js`): the mod's ambient layers, including rain through the walls.

### Music (`src/systems/music.js`, `src/systems/song/`)

- MIDI.BSA's HMI songs are decoded byte-exactly (`src/formats/hmiFile.js`; the HMI tick is 1/BPM of a second, sixty to
  the quarter) and scheduled on the WebAudio clock with a lookahead (`src/systems/song/songPlayer.js`).
- DFU renders its pre-converted MIDI with a vendored synth and SoundFont that are DFU's own assets, so the sound is ours:
  a synthesised voice bank (`src/systems/gmSynth.js`), with two-operator FM voices, the synthesis the game's songs were
  arranged for. `src/systems/song/songManager.js` carries DFU's playlists verbatim, FM lists included; the sandstorm
  plays DFU's default arm and the ashfall plays overcast's songs.
- **Music tags** (`src/systems/song/musicTags.js`): a song plays where its tags say. A tag set names values at some of
  eight levels, lowest first: weather, time of day, region, climate, place type, the dungeon's main enemies, combat or
  exploration, and a named location. A level left open matches any place. Among the sets that match, the one naming
  the highest level wins, then the next level down, so Hammerfell/Mountain/Dungeon/Daedra/Combat beats Combat alone,
  and Combat alone beats Hammerfell/Mountain/Dungeon/Daedra. A region tag names a region or a whole province. A
  special tag (the court, the title, the main menu, a made score) plays only in its moment.
- **The place's facts** (`src/systems/song/musicPlace.js`, wired by `src/scenes/musicPlaceHost.js`). The world host
  reads them each frame. A Bay region is tagged with its own name and its province's; past the Bay the province's
  region names the province. The climate is the map's at the player's pixel. A dungeon's enemies are the family most
  of its encounter table belongs to, a mod's table where one is on, and a tie goes to the rarer family. DFU's enemy
  groups set the families; the atronachs, which those groups leave out, count as Daedra. Combat lasts while a foe is
  alerted to the player or a duel, bout or hostile ship holds them, and six seconds after. The location is the
  town's name inside its bounds, a dungeon's inside it, and a building's beside its town's.
- **Two layers** (`src/systems/song/musicPlaylists.js`). The player's own tag sets come first and the game's second,
  so a player's Hammerfell song plays all over Hammerfell, its taverns and dungeons too. The game's sets are DFU's
  playlists, each tagged where AssignPlaylist plays it: with nothing of the player's, every place plays DFU's list.
  Sets of the same rank play together, and a game song the player takes out of a place leaves that place only.
- **Songs in turn** (`src/systems/song/taggedSongManager.js`). A new playlist, day or location starts on DFU's pick.
  When a song ends, the next song of its playlist plays, and the list goes round. A playlist of one song loops.
- **Loops** belong to a song in one of the player's tag sets. A looping song plays on and on, or stops after 1 to 10
  times through: End lets the last one end, and Fade out starts a ten-second fade after it. The playlist's next other
  song follows. Where there is none, the place is silent until its playlist, the day, the location or the player's music
  changes. The manager counts the times through each frame (`music.passesOf`), so a change to a loop is heard at once.
  A moment's score loops its own songs.
- **The player's own music** (`src/systems/song/playerMusicStore.js`, `src/systems/song/playerSongs.js`). It is kept in
  this browser and never sent online: song files of the player's own (OGG, MP3, M4A, FLAC or WAV, at most 64 MB), the
  tag sets given to any song, the places a game song was taken out of, and a song of the player's played in place of a
  game song. A change plays at once, the pause menu open or not: the director picks again, and the song sounding fades
  over to a new file or moment song (`followPlayerSongs` in `src/systems/music.js`). A player's file goes ahead of a
  replacement pack's.
- **Moments** (`src/systems/song/musicMoments.js`). A song tagged with a moment's special tag plays in place of the
  moment's own songs, one of the player's for each of the moment's in turn. The main menu has no songs of these: it
  plays the main theme, and a song file of the player's tagged for the main menu plays in its place
  (`src/systems/song/playerMusicRows.js`, read before the rest of the music loads).
- **The main theme** (`src/systems/introTheme.js`, `src/assets/intro/theme.mp3`). The front door plays it, looped, from
  the moment the main menu opens until a game is chosen, at 0.82 of the Music slider, and follows the slider. A browser
  plays no sound before the player's first press, so there it starts on the first click or key; the desktop app plays it
  at once. It stops before the scene or the classic start's video makes a sound.
- **The Music page** (`src/ui/musicPane.js`) sits beside Replacements on the title screen and the pause menu. Game songs
  lists every song, named by its music-box tune, with where the game plays it; Your songs and Moments follow. A song
  takes tag sets from an editor and leaves each of the game's places by Take out. A field that suggests songs as the
  player types puts a song of theirs in a game song's place, or gives a song to a moment, and a song a moment names
  opens on its own tab. Each tag set has Loop this song, with Fade out or End after a number of loops under it, one at
  most. Reset song forgets one song's changes, Reset all every change; both ask first. Listen waits until the game's
  music has loaded, stops when another song or tab is picked, and gives back the song it stopped.
- A music replacement pack plays at its own level on the Music slider.
- Songs we make in code (the Warden's score, the Hour's, the arena's, the sea's) are registered by name, play on the
  same player and bank, and can be replaced by a pack. At a helm the sea's six songs play
  (`src/systems/soundscape/seaScore.js`); DFU's playlists know no ship.
- **MIDI out.** Settings, Audio, Music has a **MIDI out** row (`midiOut`): it asks the browser for MIDI only on the
  first click, then steps through connected devices and Off. Safari has no Web MIDI and the row says so.

### Enhanced sounds (`src/systems/enhancedSounds.js`)

Our own sounds on the enhanced skin, laid over DFU's ambience, never instead of it:

- **Wind** (`src/systems/wind/windAudio.js`): a bed made in code that rises and falls with the wind's strength and goes
  quiet indoors, not DFU's dungeon moan clips on a loop.
- **Soundscape** (`src/systems/soundscape/`): the sea under a deck with its bells and the shore's surf (`seaAir.js`),
  the wild by region and hour and a town's street, smithies and taverns (`worldAir.js`, `townBeds.js`), beds made in
  code (`soundBeds.js`, `bedDsp.js`) with CC0 recordings for animals and gulls.
- **Horse voice** (`src/systems/horse/horseVoice.js`): on DFU's own clock, each voice says the horse's mood (a whinny on
  mounting, an alarm snort with foes about, breath after a long gallop), and hooves change with the ground.
- A coin clink in the enhanced inventory, hands and boots when climbing, the tools when gathering, and another player's
  gathering heard at their act.

## Rules

- The data path stays 1:1 with DFU (indices, per-weapon and per-enemy clip choice, volumes); the WebAudio engine is an
  approved departure.
- One `AudioContext` for sound and music, so both run on one clock.
- A music switch fades: the old song fades out over `MUSIC_FADE_OUT_S` (1.5 s), then the next fades in over
  `MUSIC_FADE_IN_S` (1 s), one at a time (the owner). DFU cuts mid-note.
- Every sound is on a slider: Sound, Music, Monster (`monsterVolume`), Horse (`horseVolume`) and Animal
  (`animalVolume`), each 0 to 100%, applied live to sounds already playing.
- The soundscape uses recordings for what a synthesiser does badly and code for the rest (the owner).
- **Enhanced sounds** (`soundEnhancements`) is on by default, takes effect at once and is the player's own online.

## Daggerfall Unity

DFU plays SoundClips through Unity `AudioSource`s and renders music with a vendored synth and SoundFont. Departures,
each in the ledger: the WebAudio engine; synthesised music; music fades on a switch; the music tags, which put the
player's songs before DFU's playlists; the Music page and the player's own songs, where DFU takes songs only from a
mod's files; songs in turn, where DFU's `UpdateSong` starts the same song again; the voice
cap (DFU's 32 real voices from Unity's `AudioManager`, but a shot with no voice never starts where Unity virtualises
it); the limiter; MIDI out; and the enhanced sounds above. DFU plays nothing on building and dungeon transitions, so there is nothing to port there.

## Code and tests

- `src/formats/sndFile.js`, `src/formats/hmiFile.js` - the two archives
- `src/systems/audio.js` - `AudioEngine`, `REAL_VOICES`, `LIMITER`, `audioFrame`, `releaseNodes`
- `src/systems/soundClips.js`, `src/systems/ambientEffects.js` - DFU's clips and presets
- `src/systems/music.js`, `src/systems/song/songPlayer.js`, `src/systems/song/songManager.js`, `src/systems/gmSynth.js`
- `src/systems/song/musicTags.js`, `src/systems/song/musicPlaylists.js`, `src/systems/song/taggedSongManager.js` - the
  music tags, the two layers and the songs in turn
- `src/systems/song/musicPlace.js`, `src/scenes/musicPlaceHost.js` - the place's facts
- `src/systems/song/playerMusicStore.js`, `src/systems/song/playerMusicRows.js`, `src/systems/song/playerSongs.js`,
  `src/systems/keyedBrowserStore.js`, `src/systems/song/musicMoments.js` - the player's own music and the moments
- `src/ui/musicPane.js`, `src/ui/musicWords.js`, `src/systems/song/musicCatalog.js` - the Music page
- `src/systems/enhancedSounds.js`, `src/systems/wind/windAudio.js`, `src/systems/soundscape/`,
  `src/systems/horse/horseVoice.js`
- `src/systems/monsterVolume.js`, `src/systems/animalVolume.js` - the extra sliders
- `test/systems/audio.test.js`, `test/systems/audio3d.test.js`, `test/systems/music.test.js`,
  `test/systems/gatemix_limiter.test.js`, `test/systems/volume_sliders.test.js`, `test/systems/midiout1.test.js`,
  `test/systems/musictags.test.js`, `test/systems/taggedsongmanager.test.js`, `test/systems/musicplace.test.js`,
  `test/systems/playermusic.test.js`, `test/systems/musiccatalog.test.js`, `test/ui/music_pane.test.js`,
  `test/systems/soundscape/soundbeds.test.js`, `test/systems/horse/horsevoice.test.js`,
  `test/scenes/soundscapehost.test.js`
