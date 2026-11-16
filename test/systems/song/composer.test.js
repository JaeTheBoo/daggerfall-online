// The Composer: every song MIDI.BSA held, written in code from its measure - its length, its key, each channel's
// instrument, range and share of notes - the same song on every client, in the HMI song's shape the player plays.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SONG_TABLE } from '../../../src/systems/song/songTable.js';
import { composeSong, composedSong, songMeasure, roleOfChannel, hasComposedSong } from '../../../src/systems/song/composer.js';

const NAMES = Object.keys(SONG_TABLE);
const notesOf = (song, channel) => song.events.filter((event) => event.type === 'noteOn' && event.channel === channel);

test('the Composer writes every measured song in the player\'s shape, at its length and tempo, the same every time', () => {
  assert.equal(NAMES.length, 131, 'every song of the archive');
  for (const name of NAMES) {
    const song = composeSong(name);
    const measure = songMeasure(name);
    assert.equal(song.name, name);
    assert.equal(song.durationTicks, measure.ticks, `${name}: its loop`);
    assert.equal(song.secondsPerTick, 60 / (measure.bpm * 60), `${name}: its tempo`);
    for (let k = 1; k < song.events.length; k++) assert.ok(song.events[k].tick >= song.events[k - 1].tick, `${name}: tick-ordered`);
    for (const event of song.events) {
      if (event.type !== 'noteOn') continue;
      assert.ok(event.velocity >= 1 && event.velocity <= 127 && event.duration >= 1, `${name}: a note`);
      assert.ok(event.tick + event.duration <= measure.end, `${name}: within its last note's end`);
    }
    assert.deepEqual(composeSong(name), song, `${name}: the same on every client`);
  }
  assert.equal(composeSong('NOT A SONG'), null);
  assert.equal(hasComposedSong('D1.HMI'), true);
  assert.equal(hasComposedSong('5STRONG.HMI'), false);
  assert.equal(composedSong('D1.HMI'), composedSong('D1.HMI'), 'written once');
});

test('each channel plays its measured instrument, level and pan, in its range, at about its measured share of notes', () => {
  const ratios = [];
  for (const name of NAMES) {
    const song = composeSong(name);
    for (const part of songMeasure(name).channels) {
      const at = (type, field, value) =>
        song.events.some((event) => event.tick === 0 && event.type === type && event.channel === part.channel && event[field] === value);
      assert.ok(at('programChange', 'program', part.program), `${name} ${part.channel}: its instrument`);
      assert.ok(song.events.some((event) => event.type === 'controller' && event.channel === part.channel && event.controller === 7 && event.value === part.volume));
      assert.ok(song.events.some((event) => event.type === 'controller' && event.channel === part.channel && event.controller === 10 && event.value === part.pan));
      const notes = notesOf(song, part.channel);
      for (const event of notes) assert.ok(event.note >= part.low && event.note <= part.high, `${name} ${part.channel}: ${event.note} in ${part.low}-${part.high}`);
      assert.ok(notes.length <= Math.round(part.notes * 1.25), `${name} ${part.channel}: ${notes.length} past ${part.notes}`);
      if (part.notes >= 20) {
        assert.ok(notes.length >= part.notes * 0.3, `${name} ${part.channel}: ${notes.length} of ${part.notes}`);
        ratios.push(notes.length / part.notes);
      }
    }
  }
  ratios.sort((a, b) => a - b);
  const middle = ratios[ratios.length >> 1];
  assert.ok(middle > 0.8 && middle < 1.3, `half the channels near their share: ${middle.toFixed(2)}`);
});

test('a song keeps its key: every note of a channel that spans an octave is in the measured scale', () => {
  const SCALES = [
    [0, 2, 4, 5, 7, 9, 11],
    [0, 2, 3, 5, 7, 8, 10, 11],
  ];
  for (const name of NAMES) {
    const measure = songMeasure(name);
    const scale = SCALES[measure.mode].map((pitch) => (pitch + measure.tonic) % 12);
    const song = composeSong(name);
    for (const part of measure.channels)
      if (part.channel !== 9 && part.high - part.low >= 12)
        for (const event of notesOf(song, part.channel)) assert.ok(scale.includes(event.note % 12), `${name} ${part.channel}: ${event.note}`);
  }
});

test('a channel\'s role is read off its measure, and the busiest high part leads', () => {
  const part = (over) => ({ channel: 0, program: 0, notes: 50, low: 40, high: 80, mean: 60, velocity: 90, length: 30, volume: 100, pan: 64, ...over });
  assert.equal(roleOfChannel(part({ channel: 9 })), 'kit');
  assert.equal(roleOfChannel(part({ program: 47 })), 'hit');
  assert.equal(roleOfChannel(part({ program: 116 })), 'hit');
  assert.equal(roleOfChannel(part({ mean: 40 })), 'bass');
  assert.equal(roleOfChannel(part({ length: 300 })), 'pad');
  assert.equal(roleOfChannel(part({})), 'arp');
  const roles = new Map();
  for (const name of NAMES) for (const one of songMeasure(name).channels) roles.set(roleOfChannel(one), (roles.get(roleOfChannel(one)) ?? 0) + 1);
  for (const role of ['kit', 'hit', 'bass', 'pad', 'arp']) assert.ok(roles.get(role) >= 20, `${role}: ${roles.get(role)}`);
});
