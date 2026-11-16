// The Synth: every clip DAGGER.SND held, made in code from its measures - its length, each window's loudness, the
// same samples on every client - and the engine plays it with no file.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { SOUND_TABLE } from '../../../src/systems/synth/soundTable.js';
import { synthClip, clipMeasure, roleOf, synthIndexForId, hasSynthClip, SYNTH_RATE } from '../../../src/systems/synth/soundSynth.js';
import { AudioEngine } from '../../../src/systems/audio.js';

const INDEXES = Object.keys(SOUND_TABLE).map(Number);

test('the Synth makes every measured clip at its length, in range, the same samples every time', () => {
  assert.equal(SYNTH_RATE, 11025);
  assert.equal(INDEXES.length, 459, 'every record of the archive');
  let made = 0;
  for (const index of INDEXES) {
    const measure = clipMeasure(index);
    const clip = synthClip(index);
    assert.equal(hasSynthClip(index), !!clip);
    if (!measure.length) {
      assert.equal(clip, null, `${index}: an empty record makes no clip`);
      continue;
    }
    made++;
    assert.equal(clip.length, measure.length, `${index}: its length`);
    assert.ok(clip.every((value) => Number.isFinite(value) && value >= -1 && value <= 1), `${index}: in range`);
    assert.equal(Math.abs(clip[0]), 0, `${index}: eased in`);
    assert.equal(Math.abs(clip[clip.length - 1]), 0, `${index}: eased out`);
    assert.deepEqual(synthClip(index), clip, `${index}: the same on every client`);
  }
  assert.equal(made, 458);
  assert.equal(synthClip(-1), null);
  assert.equal(synthClip(9999), null);
});

test('each clip is as loud as its measure, window by window', () => {
  for (const index of INDEXES) {
    const clip = synthClip(index);
    if (!clip) continue;
    const { windows } = clipMeasure(index);
    let off = 0,
      total = 0;
    // the first and last windows are eased, so the middle thirty are held to their measure
    for (let w = 1; w < 31; w++) {
      const from = Math.floor((w * clip.length) / 32),
        to = Math.floor(((w + 1) * clip.length) / 32);
      let energy = 0;
      for (let i = from; i < to; i++) energy += clip[i] ** 2;
      off += Math.abs(Math.sqrt(energy / Math.max(1, to - from)) - windows[w].loud);
      total += windows[w].loud;
    }
    assert.ok(off <= 0.1 * total + 1e-6, `${index}: ${(off / total).toFixed(3)} of its loudness off`);
  }
});

test('a clip\'s role is read off its name; most named clips have one', () => {
  assert.equal(roleOf('PlayerFootstepStone2'), 'step');
  assert.equal(roleOf('OpenDoor'), 'door');
  assert.equal(roleOf('SplashSmall'), 'water');
  assert.equal(roleOf('Crickets'), 'chirp');
  assert.equal(roleOf('SwingHighPitch'), 'swing');
  assert.equal(roleOf('Hit3'), 'blow');
  assert.equal(roleOf('CastSpell1'), 'spell');
  assert.equal(roleOf('AmbientGrind'), 'air');
  assert.equal(roleOf('ButtonClick'), 'tick');
  assert.equal(roleOf('WoodElfMalePain2'), 'voice');
  assert.equal(roleOf(''), 'any');
  const named = INDEXES.map((index) => clipMeasure(index).name).filter(Boolean);
  // whole words, a voice before the ambience: no word is found inside another, and a crowd is never wind
  const roleOfClip = Object.fromEntries(named.map((name) => [name, roleOf(name)]));
  for (let k = 1; k <= 10; k++) assert.equal(roleOfClip[`AmbientPeople${k}`], 'voice', `AmbientPeople${k}: the crowd and the tavern`);
  for (const name of ['AmbientDistantHowl', 'AmbientMonsterRoar', 'ArenaFireDaemon', 'SnoringByFire', 'HighPitchScream'])
    assert.equal(roleOfClip[name], 'voice', name);
  for (const kind of ['FireDaedra', 'FireAtronach'])
    for (const act of ['Move', 'Bark', 'Attack']) assert.equal(roleOfClip[`Enemy${kind}${act}`], 'voice', `Enemy${kind}${act}`);
  assert.equal(roleOfClip.ActivateRatchet, 'tick', 'a ratchet, not a rat');
  assert.equal(roleOfClip.ParchmentScratching, 'tick', 'a quill, not a rat');
  assert.equal(roleOfClip.AmbientGoldPieces, 'tick', 'coins, not wind');
  assert.equal(roleOfClip.ArrowHit, 'blow', 'an arrow landing is a blow');
  assert.equal(roleOfClip.ArrowShoot, 'swing');
  assert.equal(roleOfClip.HorseClop, 'step', 'hooves');
  for (const name of ['AmbientWindMoan', 'AmbientWindMoanDeep', 'StormThunderRoll', 'Burning', 'SpookyLow'])
    assert.equal(roleOfClip[name], 'air', name);
  assert.equal(roleOf('Owlbear'), 'any', 'a word inside another word is no match');
  assert.equal(roleOf('Bells'), 'tick', 'a plural matches its word');
  const roles = new Map();
  for (const name of named) roles.set(roleOf(name), (roles.get(roleOf(name)) ?? 0) + 1);
  for (const role of ['step', 'door', 'water', 'chirp', 'swing', 'blow', 'spell', 'air', 'tick', 'voice'])
    assert.ok(roles.get(role) >= 5, `${role}: ${roles.get(role)}`);
  assert.ok((roles.get('any') ?? 0) < named.length / 10, `${roles.get('any')} of ${named.length} with no role`);
});

test('a record id finds its index off the measured ids, as DFU\'s GetRecordIndex', () => {
  assert.equal(synthIndexForId(3), 0);
  assert.equal(synthIndexForId(6), 3);
  assert.equal(synthIndexForId(99999), -1);
  assert.equal(synthIndexForId(220), 300, 'an id two records carry finds the first');
  const first = new Map();
  for (const index of INDEXES) {
    const { id } = clipMeasure(index);
    if (!first.has(id)) first.set(id, index);
    assert.equal(synthIndexForId(id), first.get(id));
  }
  assert.equal(first.size, INDEXES.length - 1, 'one id carried twice');
});

test('the engine plays the Synth\'s clips and reads no sound file', async () => {
  const engine = new AudioEngine();
  assert.deepEqual(engine.samplesOf(3), synthClip(3));
  assert.equal(engine.soundIndexForId(6), 3);
  const made = [];
  engine.ctx = {
    createBuffer: (channels, length, rate) => {
      const data = new Float32Array(length);
      const buffer = { channels, length, rate, getChannelData: () => data };
      made.push(buffer);
      return buffer;
    },
  };
  const buffer = engine._buffer(3);
  assert.equal(buffer.rate, SYNTH_RATE);
  assert.deepEqual(buffer.getChannelData(0), synthClip(3));
  assert.equal(engine._buffer(3), buffer, 'made once');
  assert.equal(made.length, 1);
  let read = 0;
  await engine.ensure(async () => {
    read++;
    return new Uint8Array(0);
  });
  assert.equal(engine.enabled, true);
  assert.equal(read, 0, 'no file read');
  const source = readFileSync(new URL('../../../src/systems/audio.js', import.meta.url), 'utf8');
  assert.doesNotMatch(source, /SndFile|DAGGER\.SND'\)/, 'the engine names no sound file');
});
