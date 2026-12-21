// The player's own music: the keyed store it is kept in, the songs they add and tag, how each loops where it plays, the
// places they take a game song out of, their songs put in place of the game's, a song reset alone, the moments' songs
// their tags stand in for, and the music service playing all of it ahead of a pack.
import test from 'node:test';
import assert from 'node:assert/strict';

import { memoryKeyedStore, browserKeyedStore } from '../../src/systems/keyedBrowserStore.js';
import {
  usePlayerMusicStore, readPlayerMusic, addOwnSong, removeOwnSong, setSongReplacement, setSongTags, setPlaceWithheld,
  resetSong, resetPlayerMusic, onPlayerMusicChange, songRefusal, setSongLoop, LOOP_TIMES_DEFAULT, OWN_SONG_PREFIX,
  OWN_SONG_MAX_BYTES, SONG_TAG_SETS_MAX,
} from '../../src/systems/song/playerMusicStore.js';
import { hasPlayerSong, playerSongBytes, playerSongInstead } from '../../src/systems/song/playerSongs.js';
import { playlistForPlace, gameTagSets, playerMusicGeneration, setPlayerMusic } from '../../src/systems/song/musicPlaylists.js';
import { MOMENT_SONGS, TITLE_SONGS } from '../../src/systems/song/musicMoments.js';
import { CHOICES_ROW } from '../../src/systems/song/playerMusicRows.js';
import { SPECIAL_TAGS, tagsKey } from '../../src/systems/song/musicTags.js';
import { SEA_SONGS } from '../../src/systems/soundscape/seaScore.js';
import { TAVERN_SONGS } from '../../src/systems/song/songManager.js';
import { fadingService } from '../fakeMusicService.mjs';
import { songFile, freshPlayerMusic as freshStore } from '../playerMusicFixtures.mjs';


/** A tavern on a quiet day in the Bay, as the tags read it. */
const TAVERN = { weather: 'sunny', time: 'day', region: ['Daggerfall', 'High Rock'], type: 'tavern', mode: 'exploration' };
/** The game's tag set for taverns, by its key. */
const TAVERN_PLACE = tagsKey({ type: ['tavern'] });
/** Nothing kept. */
const NOTHING = { songs: [], tags: {}, withheld: [], replacements: {}, looping: [] };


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
    assert.deepEqual(playlistForPlace(TAVERN), { playlist: [song.name], layer: 'player', loops: new Map() });
    assert.deepEqual([...new Uint8Array(/** @type {Uint8Array} */ (await playerSongBytes(song.name)))], [1, 2, 3]);
    await removeOwnSong(song.name);
    assert.deepEqual(await readPlayerMusic(), NOTHING);
    assert.equal(playlistForPlace(TAVERN)?.layer, 'game');
    assert.equal(hasPlayerSong(song.name), false);
    assert.equal(changes, 3, 'each change told');
  } finally {
    stop();
  }
});

test('a game song: tagged by the player it joins their layer; taken out of a place it leaves it; reset puts all back', async () => {
  await freshStore();
  const [first, ...rest] = new Set(TAVERN_SONGS);
  await setPlaceWithheld(first, TAVERN_PLACE, true);
  await setPlaceWithheld(first, TAVERN_PLACE, true);
  assert.deepEqual((await readPlayerMusic()).withheld, [{ song: first, place: TAVERN_PLACE }], 'once');
  assert.ok(!playlistForPlace(TAVERN)?.playlist.includes(first), 'out of the taverns');
  assert.deepEqual([...new Set(playlistForPlace(TAVERN)?.playlist)], rest);
  await setSongTags(first, [{ region: ['High Rock'] }]);
  assert.deepEqual(playlistForPlace(TAVERN), { playlist: [first], layer: 'player', loops: new Map() }, 'and in the player\'s own places');
  const many = Array.from({ length: SONG_TAG_SETS_MAX + 3 }, (_, index) => ({ location: [`Town ${index}`] }));
  await setSongTags(first, many);
  assert.equal((await readPlayerMusic()).tags[first].length, SONG_TAG_SETS_MAX);
  await setSongTags(first, []);
  assert.equal((await readPlayerMusic()).tags[first], undefined, 'no sets: back to the game\'s places');
  await setPlaceWithheld(first, TAVERN_PLACE, false);
  assert.deepEqual((await readPlayerMusic()).withheld, [], 'put back');
  await setPlaceWithheld(first, TAVERN_PLACE, true);
  await resetPlayerMusic();
  assert.deepEqual(await readPlayerMusic(), NOTHING);
  assert.equal(playlistForPlace(TAVERN)?.playlist, gameTagSets().find((set) => set.tags.type?.includes('tavern'))?.songs, 'DFU\'s own list');
});

test('Reset song forgets one game song\'s tags, places and replacement, and leaves the others\'', async () => {
  await freshStore();
  const [first, second] = new Set(TAVERN_SONGS);
  const own = await addOwnSong(songFile('mine.ogg'));
  assert.ok('song' in own);
  for (const song of [first, second]) {
    await setSongTags(song, [{ mode: ['combat'] }]);
    await setPlaceWithheld(song, TAVERN_PLACE, true);
    await setSongReplacement(song, own.song.name);
  }
  await resetSong(first);
  const kept = await readPlayerMusic();
  assert.deepEqual(Object.keys(kept.tags), [second]);
  assert.deepEqual(kept.withheld, [{ song: second, place: TAVERN_PLACE }]);
  assert.deepEqual(kept.replacements, { [second]: own.song.name });
  assert.equal(hasPlayerSong(first), false);
  assert.equal(hasPlayerSong(second), true);
  assert.equal(kept.songs.length, 1, 'the player\'s song stays');
});

test('a song of the player\'s in place of a game song plays under the game song\'s name; a second takes its place; undone or removed, the game\'s plays', async () => {
  await freshStore();
  const [tavernSong] = TAVERN_SONGS;
  const first = await addOwnSong(songFile('first.ogg', [1]));
  const second = await addOwnSong(songFile('second.mp3', [2]));
  assert.ok('song' in first && 'song' in second);
  await setSongReplacement(tavernSong, first.song.name);
  await setSongReplacement(tavernSong, second.song.name);
  assert.deepEqual((await readPlayerMusic()).replacements, { [tavernSong]: second.song.name }, 'one song a game song');
  assert.equal(hasPlayerSong(tavernSong), true);
  assert.deepEqual([...new Uint8Array(/** @type {Uint8Array} */ (await playerSongBytes(tavernSong)))], [2]);
  assert.equal(hasPlayerSong(second.song.name), true, 'and it is still a song of its own');
  await setSongReplacement(tavernSong, null);
  assert.equal(hasPlayerSong(tavernSong), false);
  assert.deepEqual((await readPlayerMusic()).replacements, {});
  await setSongReplacement(tavernSong, first.song.name);
  await removeOwnSong(first.song.name);
  assert.deepEqual((await readPlayerMusic()).replacements, {}, 'a removed song plays in no place');
  assert.equal(hasPlayerSong(tavernSong), false);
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
    const night = await addOwnSong(songFile('my night.ogg', [5]));
    assert.ok('song' in night);
    await setSongReplacement('NIGHT', night.song.name);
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

test('a change is heard at once: a file put in the place of the song sounding, taken away again, and a moment\'s new song', async () => {
  await freshStore();
  const { audio } = await import('../../src/systems/audio.js');
  const { svc, log, flush, filePlayer } = await fadingService();
  svc._audio = filePlayer();
  const previousContext = audio.ctx;
  audio.ctx = /** @type {any} */ ({ decodeAudioData: async (bytes) => ({ name: `decoded ${new Uint8Array(bytes)[0]}` }) });
  const settle = async () => {
    for (let i = 0; i < 10; i++) await new Promise((resolve) => setImmediate(resolve));
  };
  try {
    assert.equal(svc.playSong('NIGHT'), true);
    const mine = await addOwnSong(songFile('mine.ogg', [4]));
    assert.ok('song' in mine);
    log.length = 0;
    await setSongReplacement('NIGHT', mine.song.name);
    assert.ok(log.includes('midi fade 0 1.5'), "the game's song fades out at once");
    flush();
    await settle();
    assert.ok(log.includes('pack play decoded 4'), "and the player's file comes in");
    log.length = 0;
    await setSongTags('DAY', [{ mode: ['combat'] }]);
    assert.deepEqual(log, [], 'a change elsewhere leaves it playing');
    assert.equal(svc.playSong('NIGHT'), true);
    assert.equal(svc._switch, null, 'asked again, it plays on');
    await setSongReplacement('NIGHT', null);
    svc.playSong('NIGHT');
    flush();
    await settle();
    assert.ok(log.includes('midi play NIGHT'), "the same song asked during the fade still lands on the game's own");
    svc.stop();
    await setSongTags(mine.song.name, [{ special: 'title' }]);
    assert.equal(svc.playSong(TITLE_SONGS[0]), true);
    await settle();
    const other = await addOwnSong(songFile('other.ogg', [6]));
    assert.ok('song' in other);
    log.length = 0;
    await setSongTags(other.song.name, [{ special: 'title' }]);
    await setSongTags(mine.song.name, []);
    flush();
    await settle();
    assert.ok(log.includes('pack play decoded 6'), "the moment's new song takes over");
    assert.equal(svc.current, other.song.name);
  } finally {
    svc.stop();
    audio.ctx = previousContext;
  }
});

test('a loop: kept once for a song in a tag set, heard there and nowhere else, and gone with the tag set', async () => {
  await freshStore();
  const own = await addOwnSong(songFile('round.ogg'));
  assert.ok('song' in own);
  const { name } = own.song;
  const fight = tagsKey({ mode: ['combat'] });
  const FIGHT = { ...TAVERN, mode: 'combat' };
  await setSongTags(name, [{ mode: ['combat'] }, { type: ['tavern'], mode: ['exploration'] }]);
  await setSongLoop(name, fight, { ending: null, times: 2 });
  await setSongLoop(name, fight, { ending: 'end', times: 4 });
  const kept = { song: name, place: fight, ending: 'end', times: 4 };
  assert.deepEqual((await readPlayerMusic()).looping, [kept], 'once, as last set');
  assert.deepEqual(playlistForPlace(FIGHT)?.loops.get(name), { ending: 'end', times: 4 });
  assert.equal(playlistForPlace(TAVERN)?.playlist[0], name);
  assert.equal(playlistForPlace(TAVERN)?.loops.get(name), undefined, 'its other tag set plays it once in its turn');
  await setSongReplacement(TAVERN_SONGS[0], name);
  await setPlaceWithheld(TAVERN_SONGS[1], TAVERN_PLACE, true);
  assert.deepEqual((await readPlayerMusic()).looping, [kept], 'other changes keep it');
  await setSongTags(name, [{ type: ['tavern'], mode: ['exploration'] }]);
  assert.deepEqual((await readPlayerMusic()).looping, [], 'gone with its tag set');
  await setSongLoop('DUNGEON.HMI', fight, { ending: null, times: 2 });
  await setSongTags('DUNGEON.HMI', [{ mode: ['combat'] }]);
  assert.equal((await readPlayerMusic()).looping.length, 1, "a game song's too");
  await setSongLoop('DUNGEON.HMI', fight, null);
  assert.deepEqual((await readPlayerMusic()).looping, []);
  await setSongLoop('DUNGEON.HMI', fight, { ending: 'fade', times: 3 });
  await resetSong('DUNGEON.HMI');
  assert.deepEqual((await readPlayerMusic()).looping, [], 'and with a reset');
  await setSongLoop(name, TAVERN_PLACE, { ending: 'fade', times: 3 });
  await removeOwnSong(name);
  assert.deepEqual((await readPlayerMusic()).looping, [], 'and with the song');
});

test('a loop read back with an ending or a number the page cannot give is made sound', async () => {
  const store = memoryKeyedStore();
  usePlayerMusicStore(store);
  await store.put(CHOICES_ROW, {
    looping: [
      { song: 'DUNGEON.HMI', place: 'a', ending: 'stop', times: 99 },
      { song: 'DUNGEON.HMI', place: 'a', ending: 'fade', times: 3 },
      { song: 'DUNGEON.HMI', place: 'b', ending: 'fade', times: 0 },
      { place: 'c' },
      'DUNGEON.HMI',
    ],
  });
  assert.deepEqual((await readPlayerMusic()).looping, [
    { song: 'DUNGEON.HMI', place: 'a', ending: null, times: LOOP_TIMES_DEFAULT },
    { song: 'DUNGEON.HMI', place: 'b', ending: 'fade', times: LOOP_TIMES_DEFAULT },
  ]);
});

test('songs of two tag sets that play together keep each its own loop', () => {
  try {
    const loop = { ending: /** @type {const} */ ('fade'), times: 5 };
    setPlayerMusic({
      songs: [{ song: 'my:a', tags: [{ region: ['Daggerfall'] }] }, { song: 'my:b', tags: [{ region: ['High Rock'] }] }],
      looping: [{ song: 'my:b', place: tagsKey({ region: ['High Rock'] }), ...loop }],
    });
    const music = playlistForPlace(TAVERN);
    assert.deepEqual(music?.playlist, ['my:a', 'my:b']);
    assert.deepEqual([...(music?.loops ?? [])], [['my:b', loop]]);
  } finally {
    setPlayerMusic();
  }
});
