// The player's own music: the keyed store it is kept in, the songs they add, tag, take out of play and put in place of
// the game's, the moments' songs their tags stand in for, and the music service playing all of it ahead of a pack.
import test from 'node:test';
import assert from 'node:assert/strict';

import { memoryKeyedStore, browserKeyedStore } from '../../src/systems/keyedBrowserStore.js';
import {
  usePlayerMusicStore, readPlayerMusic, addOwnSong, removeOwnSong, removeReplacement, setSongTags, setSongWithheld,
  resetPlayerMusic, registerPlayerMusic, onPlayerMusicChange, songRefusal, OWN_SONG_PREFIX, OWN_SONG_MAX_BYTES,
  SONG_TAG_SETS_MAX,
} from '../../src/systems/song/playerMusicStore.js';
import { hasPlayerSong, playerSongBytes, playerSongInstead } from '../../src/systems/song/playerSongs.js';
import { playlistForPlace, gameTagSets, playerMusicGeneration } from '../../src/systems/song/musicPlaylists.js';
import { MOMENT_SONGS, TITLE_SONGS } from '../../src/systems/song/musicMoments.js';
import { SPECIAL_TAGS } from '../../src/systems/song/musicTags.js';
import { SEA_SONGS } from '../../src/systems/soundscape/seaScore.js';
import { TAVERN_SONGS } from '../../src/systems/song/songManager.js';
import { fadingService } from '../fakeMusicService.mjs';

/** A song file as a picker hands it: a Blob with a name. */
const songFile = (name, bytes = [1, 2, 3]) => Object.assign(new Blob([new Uint8Array(bytes)]), { name });

/** A tavern on a quiet day in the Bay, as the tags read it. */
const TAVERN = { weather: 'sunny', time: 'day', region: ['Daggerfall', 'High Rock'], type: 'tavern', mode: 'exploration' };

/** A fresh store in memory for each test, the music put in play from it. */
async function freshStore() {
  usePlayerMusicStore(memoryKeyedStore());
  await registerPlayerMusic();
}

test.after(() => usePlayerMusicStore(null));

test('the keyed store: a memory store keeps by key, and a browser store whose database will not open keeps in memory', async () => {
  const memory = memoryKeyedStore();
  await memory.put('a', { one: 1 });
  assert.deepEqual(await memory.get('a'), { one: 1 });
  assert.equal(await memory.get('b'), null);
  await memory.remove('a');
  assert.deepEqual(await memory.entries(), []);
  const refusing = {
    open: () => {
      const request = /** @type {any} */ ({ error: new Error('refused') });
      setTimeout(() => request.onerror());
      return request;
    },
  };
  const warn = console.warn;
  console.warn = () => {};
  try {
    const store = browserKeyedStore({ database: 'test', store: 'rows', label: 'test', factory: /** @type {any} */ (refusing) });
    await store.put('k', 'v');
    assert.deepEqual(await store.entries(), [['k', 'v']], 'kept for the tab');
  } finally {
    console.warn = warn;
  }
});

test('a song file is kept when the game can play its kind, it is not empty and not too large', () => {
  assert.equal(songRefusal({ name: 'tune.ogg', size: 10 }), null);
  assert.equal(songRefusal({ name: 'Tune.MP3', size: 10 }), null);
  assert.equal(songRefusal({ name: 'tune.mid', size: 10 }), 'kind');
  assert.equal(songRefusal({ name: 'tune', size: 10 }), 'kind');
  assert.equal(songRefusal({ name: 'tune.ogg', size: 0 }), 'empty');
  assert.equal(songRefusal({ name: 'tune.ogg', size: OWN_SONG_MAX_BYTES + 1 }), 'size');
});

test('a song of the player\'s: added, tagged for taverns it plays there before the game\'s songs; removed, its tags go too', async () => {
  await freshStore();
  let changes = 0;
  const stop = onPlayerMusicChange(() => changes++);
  try {
    const added = await addOwnSong(songFile('My Tavern Tune.ogg'));
    assert.ok('song' in added);
    const { song } = added;
    assert.ok(song.name.startsWith(OWN_SONG_PREFIX));
    assert.equal(song.title, 'My Tavern Tune');
    assert.equal(hasPlayerSong(song.name), true);
    assert.equal(playlistForPlace(TAVERN)?.layer, 'game', 'untagged, it plays nowhere yet');
    const before = playerMusicGeneration();
    await setSongTags(song.name, [{ type: ['tavern'] }, { type: ['tavern'] }, { bogus: ['x'] }]);
    assert.ok(playerMusicGeneration() > before, 'a director asks again');
    assert.deepEqual((await readPlayerMusic()).tags[song.name], [{ type: ['tavern'] }], 'one set kept, normalised');
    assert.deepEqual(playlistForPlace(TAVERN), { playlist: [song.name], layer: 'player' });
    assert.deepEqual([...new Uint8Array(/** @type {Uint8Array} */ (await playerSongBytes(song.name)))], [1, 2, 3]);
    await removeOwnSong(song.name);
    assert.deepEqual(await readPlayerMusic(), { songs: [], tags: {}, withheld: [] });
    assert.equal(playlistForPlace(TAVERN)?.layer, 'game');
    assert.equal(hasPlayerSong(song.name), false);
    assert.equal(changes, 3, 'each change told');
  } finally {
    stop();
  }
});

test('a game song: tagged by the player it joins their layer; withheld it leaves the game\'s places; reset puts all back', async () => {
  await freshStore();
  const [first, ...rest] = new Set(TAVERN_SONGS);
  await setSongWithheld(first, true);
  assert.ok(!playlistForPlace(TAVERN)?.playlist.includes(first), 'out of the taverns');
  assert.deepEqual([...new Set(playlistForPlace(TAVERN)?.playlist)], rest);
  await setSongTags(first, [{ region: ['High Rock'] }]);
  assert.deepEqual(playlistForPlace(TAVERN), { playlist: [first], layer: 'player' }, 'and in the player\'s own places');
  const many = Array.from({ length: SONG_TAG_SETS_MAX + 3 }, (_, index) => ({ location: [`Town ${index}`] }));
  await setSongTags(first, many);
  assert.equal((await readPlayerMusic()).tags[first].length, SONG_TAG_SETS_MAX);
  await setSongTags(first, []);
  assert.equal((await readPlayerMusic()).tags[first], undefined, 'no sets: back to the game\'s places');
  await resetPlayerMusic();
  assert.deepEqual(await readPlayerMusic(), { songs: [], tags: {}, withheld: [] });
  assert.equal(playlistForPlace(TAVERN)?.playlist, gameTagSets().find((set) => set.tags.type?.includes('tavern'))?.songs, 'DFU\'s own list');
});

test('a file in place of a game song plays under the game song\'s name; a second takes the first\'s place; undone, the game\'s plays', async () => {
  await freshStore();
  const [tavernSong] = TAVERN_SONGS;
  await addOwnSong(songFile('first.ogg', [1]), { replaces: tavernSong });
  await addOwnSong(songFile('second.mp3', [2]), { replaces: tavernSong });
  const { songs } = await readPlayerMusic();
  assert.deepEqual(songs.map((song) => [song.fileName, song.replaces]), [['second.mp3', tavernSong]], 'one file a song');
  assert.equal(hasPlayerSong(tavernSong), true);
  assert.deepEqual([...new Uint8Array(/** @type {Uint8Array} */ (await playerSongBytes(tavernSong)))], [2]);
  assert.equal(hasPlayerSong(songs[0].name), false, 'a replacing file plays only in its song\'s place');
  await removeReplacement(tavernSong);
  assert.equal(hasPlayerSong(tavernSong), false);
  assert.deepEqual((await readPlayerMusic()).songs, []);
  const refused = await addOwnSong(songFile('notes.txt'));
  assert.deepEqual(refused, { refused: 'kind' });
});

test('a moment\'s songs: the player\'s songs for it stand in, each of the moment\'s songs for one of theirs in turn', async () => {
  await freshStore();
  assert.deepEqual(Object.keys(MOMENT_SONGS).sort(), SPECIAL_TAGS.filter((tag) => tag !== 'court').sort(), 'every moment but the court, which plays through the tags');
  assert.equal(MOMENT_SONGS.title, TITLE_SONGS);
  const calm = SEA_SONGS.calm;
  assert.equal(playerSongInstead(calm), calm, 'nothing tagged: the moment\'s own');
  const one = await addOwnSong(songFile('sea one.ogg'));
  const two = await addOwnSong(songFile('sea two.ogg'));
  assert.ok('song' in one && 'song' in two);
  await setSongTags(one.song.name, [{ special: 'sea' }]);
  await setSongTags(two.song.name, [{ special: 'sea' }]);
  const seaSongs = MOMENT_SONGS.sea;
  assert.deepEqual(seaSongs.map(playerSongInstead), seaSongs.map((_, index) => [one.song.name, two.song.name][index % 2]));
  assert.equal(playerSongInstead(TITLE_SONGS[0]), TITLE_SONGS[0], 'another moment keeps its own');
  assert.equal(playlistForPlace(TAVERN)?.layer, 'game', 'a moment\'s set plays in no place');
  const [tavernSong] = TAVERN_SONGS;
  await setSongTags(tavernSong, [{ special: 'title' }]);
  assert.equal(playerSongInstead(TITLE_SONGS[0]), tavernSong, 'a game song tagged for a moment plays in it');
});

test('the music service plays the player\'s file for a moment\'s song, and their replacement ahead of a pack\'s', async () => {
  await freshStore();
  const { audio } = await import('../../src/systems/audio.js');
  const { setMusicReplacements, clearMusicReplacements } = await import('../../src/systems/musicReplacement.js');
  const { setValue } = await import('../../src/systems/settings/settings.js');
  const { svc, log, filePlayer } = await fadingService();
  svc._audio = filePlayer();
  const previousContext = audio.ctx;
  audio.ctx = /** @type {any} */ ({ decodeAudioData: async (bytes) => ({ name: `decoded ${new Uint8Array(bytes)[0]}` }) });
  setValue('Enhancements', 'AssetInjection', 'True');
  setMusicReplacements(['NIGHT.ogg'], async () => new Uint8Array([9]));
  const settle = async () => {
    for (let i = 0; i < 10; i++) await new Promise((resolve) => setImmediate(resolve));
  };
  try {
    const sea = await addOwnSong(songFile('my sea.ogg', [7]));
    assert.ok('song' in sea);
    await setSongTags(sea.song.name, [{ special: 'sea' }]);
    assert.equal(svc.playSong(SEA_SONGS.storm), true);
    await settle();
    assert.ok(log.includes('pack play decoded 7'), log.join(' | '));
    svc.stop();
    log.length = 0;
    await addOwnSong(songFile('my night.ogg', [5]), { replaces: 'NIGHT' });
    svc.playSong('NIGHT');
    await settle();
    assert.ok(log.includes('pack play decoded 5'), 'the player\'s file, not the pack\'s');
    assert.ok(!log.includes('pack play decoded 9'));
  } finally {
    audio.ctx = previousContext;
    clearMusicReplacements();
    setValue('Enhancements', 'AssetInjection', 'False');
  }
});
