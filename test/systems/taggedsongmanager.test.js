// The tagged song manager: DFU's first pick, then each song of the playlist in turn as the one before it ends; a
// playlist of one song loops, and so does a song the player set to loop there, until it has played the times they
// chose. And the music service carrying those wishes to the players and counting the times.
import test from 'node:test';
import assert from 'node:assert/strict';

import { LOOP_FADE_SECONDS, TaggedSongManager } from '../../src/systems/song/taggedSongManager.js';
import { setPlayerMusic } from '../../src/systems/song/musicPlaylists.js';
import { selectSong, dungeonKey, DUNGEON_SONGS, TEMPLE_GOOD_SONGS, SUNNY_SONGS } from '../../src/systems/song/songManager.js';
import { createMusicDirector } from '../../src/scenes/shared.js';
import { fadingService } from '../fakeMusicService.mjs';

/** A manager whose sinks write down what it asked for. */
function recordingManager(options = {}) {
  const asked = [];
  let stops = 0;
  const manager = new TaggedSongManager({
    play: (name, { loop }) => asked.push({ name, loop }),
    stop: () => { stops++; },
    ...options,
  });
  return { manager, asked, stops: () => stops };
}

const DUNGEON = { environment: 'dungeonInterior', gameDays: 12, locationIndex: 4, dungeonKey: dungeonKey(0x1234, 17) };

test('a new playlist starts on DFU\'s pick, plays it once, and each song that ends gives way to the next, round again', () => {
  const { manager, asked } = recordingManager();
  manager.update(DUNGEON);
  const first = selectSong(DUNGEON_SONGS, { dungeonKey: DUNGEON.dungeonKey });
  assert.deepEqual(asked, [{ name: first?.name, loop: false }], 'SelectCurrentSong\'s dungeon arm, played once');

  manager.update(DUNGEON);
  assert.equal(asked.length, 1, 'nothing more while it sounds');
  for (let step = 1; step <= DUNGEON_SONGS.length; step++) manager.update(DUNGEON, { songEnded: true, songFinished: true });
  const order = asked.map((entry) => entry.name);
  const expected = Array.from({ length: DUNGEON_SONGS.length + 1 }, (_, i) => DUNGEON_SONGS[((first?.index ?? 0) + i) % DUNGEON_SONGS.length]);
  assert.deepEqual(order, expected, 'in the playlist\'s order, wrapping at its end');
});

test('a song that never got going (no sound before the first click) is asked for again, not passed over', () => {
  const { manager, asked } = recordingManager();
  manager.update(DUNGEON, { songEnded: true });
  manager.update(DUNGEON, { songEnded: true });
  manager.update(DUNGEON, { songEnded: true });
  assert.equal(new Set(asked.map((entry) => entry.name)).size, 1, 'the same first pick each frame');
  assert.equal(asked.length, 3);
});

test('a playlist of one song loops it, as every song did before', () => {
  const { manager, asked } = recordingManager();
  manager.update({ environment: 'templeGood', locationIndex: 2 });
  assert.deepEqual(asked, [{ name: TEMPLE_GOOD_SONGS[0], loop: true }]);
});

/** A manager over one playlist, the player's loops in it, how often each song has played through, and the fades asked. */
function loopingManager(playlist) {
  const state = { loops: new Map(), playlist, passes: /** @type {number | null} */ (0), generation: 0 };
  const fades = [];
  const { manager, asked, stops } = recordingManager({
    random: () => 0,
    fadeOut: (seconds) => fades.push(seconds),
    passesOf: () => state.passes,
    generation: () => state.generation,
    playlistFor: () => ({ playlist: state.playlist, layer: 'player', loops: state.loops }),
  });
  /** Change the player's loops, as a tick on the Music page does. */
  const setLoops = (entries) => { state.loops = new Map(entries); state.generation++; };
  const sound = (passes) => { state.passes = passes; manager.update(HALL); };
  /** The song sounding stops, as one that ended does. */
  const end = () => { state.passes = 0; return manager.update(HALL, { songEnded: true, songFinished: true }); };
  const rest = () => manager.update(HALL, { songEnded: true });
  return { manager, asked, fades, stops, state, setLoops, sound, end, rest };
}
/** A place whose unseeded pick is always its first song. */
const HALL = { environment: 'magesGuild', locationIndex: 1 };

test('a song set to loop loops in a playlist of several, and a change to that wish is sent while it sounds', () => {
  const { asked, setLoops, sound } = loopingManager(['A', 'B']);
  sound(0);
  assert.deepEqual(asked, [{ name: 'A', loop: false }], 'one of several, played once');
  setLoops([['A', { ending: null, times: 2 }]]);
  sound(0);
  assert.deepEqual(asked.at(-1), { name: 'A', loop: true }, 'the same song, now looped');
  sound(9);
  assert.equal(asked.length, 2, 'on and on, with nothing more asked');
  setLoops([]);
  sound(9);
  assert.deepEqual(asked.at(-1), { name: 'A', loop: false });
});

test('End after 3 loops: the third is let end, and the next song of the playlist follows', () => {
  const { asked, fades, setLoops, sound, end } = loopingManager(['A', 'A', 'B']);
  setLoops([['A', { ending: 'end', times: 3 }]]);
  sound(0);
  assert.deepEqual(asked, [{ name: 'A', loop: true }]);
  sound(1);
  assert.equal(asked.length, 1, 'two more to come');
  sound(2);
  assert.deepEqual(asked.at(-1), { name: 'A', loop: false }, 'the last one ends');
  end();
  assert.deepEqual(asked.at(-1), { name: 'B', loop: false }, 'another song, not A again');
  end();
  assert.deepEqual(asked.at(-1), { name: 'A', loop: true }, 'and A comes round again, its times counted afresh');
  assert.deepEqual(fades, []);
});

test('the only song of a place ends by its loop into silence, until the music changes', () => {
  const { asked, setLoops, sound, end, rest, manager } = loopingManager(['A']);
  setLoops([['A', { ending: 'end', times: 1 }]]);
  sound(0);
  assert.deepEqual(asked, [{ name: 'A', loop: false }], 'once means once');
  assert.equal(end(), null);
  assert.equal(rest(), null);
  manager.update({ ...HALL, weather: 'rain' }, { songEnded: true });
  rest();
  assert.equal(asked.length, 1, 'silence, in any weather, while the place has the same music');
  setLoops([['A', { ending: 'end', times: 2 }]]);
  rest();
  assert.deepEqual(asked.splice(0), [{ name: 'A', loop: false }, { name: 'A', loop: true }], "a change of the player's is heard");
  end();
  assert.deepEqual(asked.splice(0), [{ name: 'A', loop: true }], 'stopped before its last time, it plays again');
  sound(1);
  end();
  asked.length = 0;
  rest();
  assert.deepEqual(asked, [], 'ended on its last time, silence');
  manager.update({ ...HALL, locationIndex: 2 }, { songEnded: true });
  assert.deepEqual(asked, [{ name: 'A', loop: true }], 'another place plays');
});

test('Fade out after 2 loops: past the second it fades, once; the place is silent after it', () => {
  const { asked, fades, setLoops, sound, end, rest } = loopingManager(['A']);
  setLoops([['A', { ending: 'fade', times: 2 }]]);
  sound(0);
  sound(1);
  assert.deepEqual(fades, []);
  sound(2);
  sound(2);
  assert.deepEqual(fades, [LOOP_FADE_SECONDS], 'one fade');
  assert.deepEqual(asked, [{ name: 'A', loop: true }], 'looping on under it');
  end();
  rest();
  assert.equal(asked.length, 1);
});

test('a loop let go during the fade brings the song back, and a preview over it is left alone', () => {
  const { asked, fades, state, setLoops, sound, manager } = loopingManager(['A']);
  setLoops([['A', { ending: 'fade', times: 1 }]]);
  sound(0);
  sound(1);
  assert.equal(fades.length, 1);
  state.passes = null;
  manager.update(HALL);
  assert.equal(asked.length, 1, 'something else sounds: nothing asked over it');
  setLoops([['A', { ending: null, times: 1 }]]);
  sound(1);
  assert.deepEqual(asked.at(-1), { name: 'A', loop: true }, 'the fading song asked for again');
  sound(1);
  assert.equal(asked.length, 2);
});

test('a fact only the tags read moves the music: a fight brings the player\'s combat songs, its end the game\'s again', () => {
  try {
    setPlayerMusic({ songs: [{ song: 'my:fight1', tags: [{ mode: ['combat'] }] }, { song: 'my:fight2', tags: [{ mode: ['combat'] }] }] });
    const { manager, asked } = recordingManager();
    const street = { environment: 'city', weather: 'sunny', gameDays: 3, locationIndex: 9, mode: 'exploration' };
    manager.update(street);
    assert.ok(SUNNY_SONGS.includes(asked[0].name));
    manager.update({ ...street, mode: 'combat' });
    assert.ok(['my:fight1', 'my:fight2'].includes(asked[1]?.name), 'the fight\'s playlist');
    assert.equal(asked[1].loop, false);
    manager.update({ ...street, mode: 'exploration' });
    assert.equal(asked[2]?.name, asked[0].name, 'the street\'s day pick again');
  } finally {
    setPlayerMusic();
  }
});

test('a song kept across a playlist change is sent again when it should now loop', () => {
  try {
    setPlayerMusic({ songs: [{ song: 'GSHOP.HMI', tags: [{ location: ['The Hall'] }] }] });
    const { manager, asked } = recordingManager({
      playlistFor: (place) => ({ playlist: place.location ? ['GSHOP.HMI'] : ['GSHOP.HMI', 'GSHOP.HMI', 'OTHER.HMI'], layer: 'player' }),
      random: () => 0,
    });
    manager.update({ environment: 'magesGuild', locationIndex: 1 });
    assert.deepEqual(asked, [{ name: 'GSHOP.HMI', loop: false }]);
    manager.update({ environment: 'magesGuild', locationIndex: 1, location: 'The Hall' });
    assert.deepEqual(asked[1], { name: 'GSHOP.HMI', loop: true }, 'the same song, told to loop now');
  } finally {
    setPlayerMusic();
  }
});

test('a place the tags give no song is silence', () => {
  const { manager, asked, stops } = recordingManager({ playlistFor: () => null });
  assert.equal(manager.update(DUNGEON), null);
  assert.equal(asked.length, 0);
  assert.equal(stops(), 1);
  manager.update(DUNGEON, { songEnded: true, songFinished: true });
  assert.equal(asked.length, 0, 'and an ended frame plays nothing either');
});

test('the director tells a finished song from one that never sounded', () => {
  const played = [];
  let sounding = false;
  const director = createMusicDirector({
    fm: false,
    play: (name) => { played.push(name); sounding = true; },
    stop: () => { sounding = false; },
    playing: () => sounding,
  });
  const street = { inside: false, inLocationRect: true, locationType: 0, locationIndex: 1, weather: 'sunny', night: false, gameDays: 5 };
  director.update(street, null);
  sounding = false;
  director.update(street, null);
  assert.notEqual(played[1], played[0], 'it finished: the next song');
  sounding = false;
  director.update(street, null);
  assert.notEqual(played[2], played[1]);
});

/** A MusicService on fake players that write down their loop flag at each play. */
async function loopingService() {
  const { MusicService } = await import('../../src/systems/music.js');
  const songs = ['DAY', 'NIGHT'].map((name) => ({ name, events: [1] }));
  const log = [];
  const svc = new MusicService();
  svc._unsubscribe();
  svc.enabled = true;
  svc.archive = { getSongIndex: (name) => songs.findIndex((song) => song.name === name), getSong: (index) => songs[index] };
  svc.player = {
    playing: false, song: null, loop: true,
    play(song) { if (this.playing && this.song === song) return true; this.song = song; this.playing = true; log.push(`${song.name} loop=${this.loop}`); return true; },
    stop() { this.playing = false; this.song = null; },
    fadeTo() {},
  };
  svc._later = (fn) => { fn(); return 1; };
  svc._cancelLater = () => {};
  return { svc, log };
}

test('the music service plays a song once when asked, loops it otherwise, and moves the wish onto a song already sounding', async () => {
  const { svc, log } = await loopingService();
  svc.playSong('DAY', { loop: false });
  assert.deepEqual(log.splice(0), ['DAY loop=false']);
  svc.playSong('DAY');
  assert.equal(svc.player.loop, true, 'the same song asked to loop now loops, without starting again');
  assert.deepEqual(log, []);
  svc.playSong('NIGHT');
  assert.deepEqual(log.splice(0), ['NIGHT loop=true'], 'a caller with no wish gets the loop every song had');
});

test('a request made before the first click keeps its loop wish for the gesture', async () => {
  const { MusicService } = await import('../../src/systems/music.js');
  const svc = new MusicService();
  svc._unsubscribe();
  assert.equal(svc.playSong('DUNGEON.HMI', { loop: false }), false, 'no player yet');
  assert.equal(svc._pending, 'DUNGEON.HMI');
  assert.equal(svc._loop, false);
});

test('a file\'s player loops or ends while it sounds, and counts the times it has played through', async () => {
  const { AudioSongPlayer } = await import('../../src/systems/song/songPlayer.js');
  const gain = () => ({ gain: { value: 0, cancelScheduledValues() {}, setValueAtTime() {}, linearRampToValueAtTime() {} }, connect() {} });
  const context = {
    currentTime: 5, destination: {}, createGain: gain,
    createBufferSource: () => ({ connect() {}, start() {}, stop() {} }),
  };
  const player = new AudioSongPlayer(/** @type {any} */ (context));
  assert.equal(player.passes, 0, 'nothing sounds');
  player.play(/** @type {any} */ ({ duration: 60 }));
  context.currentTime = 64;
  assert.equal(player.passes, 0);
  context.currentTime = 126;
  assert.equal(player.passes, 2);
  player.setLoop(false);
  assert.equal(player.loop, false);
  assert.equal(player._source.loop, false);
  player.play(/** @type {any} */ ({ duration: 60 }));
  assert.equal(player.passes, 0, 'a new track counts from its start');
});

test('the service tells a song\'s times through by the name asked, and nothing for another\'s', async () => {
  const { svc, log, flush } = await fadingService();
  assert.equal(svc.request, null);
  svc.playSong('DAY', { loop: false });
  svc.player.passes = 3;
  assert.equal(svc.passesOf('DAY'), 3);
  assert.equal(svc.passesOf('NIGHT'), null, 'another song sounds');
  assert.deepEqual(svc.request, { song: 'DAY', loop: false, exact: false });
  svc.player.playing = false;
  assert.equal(svc.request, null, 'a song that ended is not given back');
  svc.player.playing = true;
  svc.playSong('NIGHT');
  assert.equal(svc.passesOf('NIGHT'), 0, 'fading in after DAY: DAY\'s times are not its own');
  flush();
  svc.player.passes = 1;
  assert.equal(svc.passesOf('NIGHT'), 1);
  svc.playSong('NIGHT', { exact: true });
  assert.equal(svc.passesOf('NIGHT'), null, 'a preview is not the game\'s song');
  svc.playSong('NIGHT');
  svc.fadeOut(10);
  assert.equal(svc.passesOf('NIGHT'), 1, 'counted while it fades');
  assert.equal(svc.request, null, 'a song on its way out is not given back');
  log.length = 0;
  svc.playSong('RAIN');
  assert.ok(log.includes('midi fade 0 1.5'), 'a new song does not wait out a slow fade');
  flush();
  assert.equal(svc.player.song.name, 'RAIN');
});

test('an edit of the player\'s music is heard at once, and a list rebuilt with the same songs keeps its song playing', () => {
  let generation = 0;
  let playlist = ['A.HMI', 'B.HMI'];
  const { manager, asked } = recordingManager({ generation: () => generation, playlistFor: () => ({ playlist, layer: 'player' }) });
  manager.update(DUNGEON);
  manager.update(DUNGEON, { songEnded: true, songFinished: true });
  const secondSong = asked.at(-1)?.name;
  assert.notEqual(secondSong, asked[0].name, 'the list moved on to its next song');
  const asks = asked.length;
  manager.update(DUNGEON);
  assert.equal(asked.length, asks, 'nothing changed: nothing asked');
  generation += 1;
  playlist = [...playlist];
  manager.update(DUNGEON);
  assert.equal(asked.length, asks, 'the same songs rebuilt: the second song plays on, not DFU\'s first pick again');
  generation += 1;
  playlist = ['C.HMI'];
  manager.update(DUNGEON);
  assert.equal(asked.at(-1)?.name, 'C.HMI', 'the edit is heard without the place moving');
});
