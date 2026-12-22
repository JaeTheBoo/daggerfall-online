// What the Music page lists and says: every song the game has, where the game plays each, the moments' songs, the
// ladder's words, the made scores a preview makes, and the main theme's song read before the rest of the music loads.
import test from 'node:test';
import assert from 'node:assert/strict';

import { GAME_SONGS, gamePlacesOfSong, gameSongsOfMoment, momentsOfSong, regionNamed } from '../../src/systems/song/musicCatalog.js';
import { SONG_FILES, songFileToRecordName } from '../../src/systems/song/songFiles.js';
import { gameTagSets } from '../../src/systems/song/musicPlaylists.js';
import { MOMENT_SONGS, TITLE_SONGS, madeMomentSongs } from '../../src/systems/song/musicMoments.js';
import {
  MUSIC_TAG_LEVELS, SPECIAL_TAGS, WEATHER_TAGS, TIME_TAGS, CLIMATE_TAGS, TYPE_TAGS, ENEMY_TAGS, MODE_TAGS,
} from '../../src/systems/song/musicTags.js';
import { INTRO_MOMENT, introSongFile, withIntroSong } from '../../src/systems/song/playerMusicRows.js';
import { addOwnSong, setSongTags, usePlayerMusicStore } from '../../src/systems/song/playerMusicStore.js';
import { levelWord, valueWord, momentWord, tagSetWords } from '../../src/ui/musicWords.js';
import { MusicService } from '../../src/systems/music.js';
import { songFile, freshPlayerMusic } from '../playerMusicFixtures.mjs';

test.after(() => usePlayerMusicStore(null));

test('the game songs: every archive song and every made score once; the main menu plays a recording, not one of them', () => {
  const archive = SONG_FILES.filter((name) => name !== 'song_none').map(songFileToRecordName);
  assert.deepEqual(GAME_SONGS.slice(0, archive.length), archive);
  assert.equal(new Set(GAME_SONGS).size, GAME_SONGS.length);
  assert.deepEqual(MOMENT_SONGS[INTRO_MOMENT], [], 'no game song is the main menu\'s');
  for (const songs of Object.values(MOMENT_SONGS)) for (const song of songs) assert.ok(GAME_SONGS.includes(song), song);
  for (const set of [...gameTagSets(false), ...gameTagSets(true)])
    for (const song of set.songs) assert.ok(GAME_SONGS.includes(song), `${song} of ${set.id} is listed`);
});

test('where the game plays a song: its tag sets once for General MIDI and FM, and the moments it belongs to', () => {
  assert.deepEqual(gamePlacesOfSong('GDAY___D.HMI').map((tags) => tags.weather), [['sunny'], ['cloudy']]);
  const court = gameTagSets(false).find((set) => set.tags.special === 'court');
  assert.deepEqual(gameSongsOfMoment('court'), [...new Set([...court.songs, ...gameTagSets(true).find((set) => set.tags.special === 'court').songs])]);
  assert.deepEqual(momentsOfSong(court.songs[0]), ['court']);
  assert.deepEqual(gameSongsOfMoment('title'), [...TITLE_SONGS]);
  assert.deepEqual(gameSongsOfMoment(INTRO_MOMENT), [], 'the main menu plays its own recording');
  assert.deepEqual(gamePlacesOfSong('GATEWAR1.HMI'), []);
  assert.deepEqual(momentsOfSong('GATEWAR1.HMI'), ['oblivionGate']);
});

test('a typed region is read as the map spells it, past the Bay too', () => {
  assert.equal(regionNamed('  hammerfell '), 'Hammerfell');
  assert.equal(regionNamed('BLACK MARSH'), 'Black Marsh');
  assert.equal(regionNamed('Daggerfall'), 'Daggerfall');
  assert.equal(regionNamed('Atlantis'), null);
});

test('the ladder in words: every level, value and moment has its own word, and a set reads from the bottom', () => {
  for (const level of MUSIC_TAG_LEVELS) assert.notEqual(levelWord(level), level, level);
  const valuesByLevel = { weather: WEATHER_TAGS, time: TIME_TAGS, climate: CLIMATE_TAGS, type: TYPE_TAGS, enemies: ENEMY_TAGS, mode: MODE_TAGS };
  for (const [level, values] of Object.entries(valuesByLevel))
    for (const value of values) assert.notEqual(valueWord(level, value), value, `${level} ${value}`);
  for (const moment of SPECIAL_TAGS) assert.notEqual(momentWord(moment), moment, moment);
  assert.equal(valueWord('region', 'Hammerfell'), 'Hammerfell', 'a name is spelled as it is');
  const tags = { region: ['Hammerfell'], climate: ['mountain'], type: ['dungeonInterior'], enemies: ['daedra'], mode: ['combat'] };
  assert.equal(tagSetWords(tags), 'Hammerfell / Mountain / Dungeon / Daedra / Combat');
  assert.equal(tagSetWords({ special: 'sea', location: ['Sentinel', 'Daggerfall'] }), 'At sea / Sentinel, Daggerfall');
});

test('the made scores a preview makes: every moment song the archive does not hold, each once', () => {
  const made = madeMomentSongs().map((song) => song.name);
  assert.equal(new Set(made).size, made.length);
  const wanted = Object.entries(MOMENT_SONGS)
    .filter(([moment]) => moment !== 'title' && moment !== INTRO_MOMENT)
    .flatMap(([, songs]) => songs);
  assert.deepEqual([...made].sort(), [...new Set(wanted)].sort());
  const service = new MusicService();
  assert.equal(service.hasMadeSong(made[0]), false);
  service.registerSong(made[0], madeMomentSongs()[0]);
  assert.equal(service.hasMadeSong(made[0]), true);
});

test("the main theme's song: the first song of the player's own tagged for it, read before the rest of the music", async () => {
  await freshPlayerMusic();
  assert.equal(await introSongFile(), null);
  const fetched = [];
  const fetcher = async (url) => (fetched.push(url), new Response(new Uint8Array([9])));
  await withIntroSong(fetcher)('theme.mp3');
  assert.deepEqual(fetched, ['theme.mp3'], 'none tagged: the game\'s own theme');
  await setSongTags(GAME_SONGS[0], [{ special: INTRO_MOMENT }]);
  assert.equal(await introSongFile(), null, 'a game song cannot play in the theme\'s place');
  const shanty = await addOwnSong(songFile('shanty.ogg', [7]));
  await setSongTags(shanty.song.name, [{ special: 'sea' }]);
  assert.equal(await introSongFile(), null, "another moment's song is not the main menu's");
  const { song } = await addOwnSong(songFile('overture.ogg', [4, 5, 6]));
  await setSongTags(song.name, [{ mode: ['combat'] }, { special: INTRO_MOMENT }]);
  assert.deepEqual([...new Uint8Array(await introSongFile())], [4, 5, 6]);
  const answer = await withIntroSong(fetcher)('theme.mp3');
  assert.deepEqual([...new Uint8Array(await answer.arrayBuffer())], [4, 5, 6]);
  assert.equal(fetched.length, 1, 'the theme is not fetched');
});
