// The tagged song manager: DFU's first pick, then each song of the playlist in turn as the one before it ends; a
// playlist of one song loops. And the music service carrying that wish to the players.
import test from 'node:test';
import assert from 'node:assert/strict';

import { TaggedSongManager } from '../../src/systems/song/taggedSongManager.js';
import { setPlayerMusic } from '../../src/systems/song/musicPlaylists.js';
import { selectSong, dungeonKey, DUNGEON_SONGS, TEMPLE_GOOD_SONGS, SUNNY_SONGS } from '../../src/systems/song/songManager.js';
import { createMusicDirector } from '../../src/scenes/shared.js';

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

test('a replacement track can be told to loop or end while it sounds', async () => {
  const { AudioSongPlayer } = await import('../../src/systems/song/songPlayer.js');
  const player = new AudioSongPlayer(null);
  player._source = { loop: true };
  player.setLoop(false);
  assert.equal(player.loop, false);
  assert.equal(player._source.loop, false);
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
