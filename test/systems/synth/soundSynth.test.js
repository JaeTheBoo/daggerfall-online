// The Synth: every clip DAGGER.SND held, made in code from its measures - its length, each window's loudness, the
// same samples on every client - and the engine plays it with no file.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { SOUND_TABLE } from '../../../src/systems/synth/soundTable.js';
import { synthClip, roleOf, synthIndexForId, SYNTH_RATE, SYNTH_INDEXES } from '../../../src/systems/synth/soundSynth.js';
import { AudioEngine, WARM_SLACK_MS } from '../../../src/systems/audio.js';

const INDEXES = Object.keys(SOUND_TABLE).map(Number);
/** A row of the table, read by its layout: [id, name, length, then each window's loudness, noisiness, pitch and
 *  brightness]. */
const clipMeasure = (index) => {
  const [id, name, length, ...rest] = SOUND_TABLE[index];
  return { id, name, length, windows: Array.from({ length: rest.length / 4 }, (_, w) => ({ loud: rest[w * 4] })) };
};

test('the Synth makes every measured clip at its length, in range, the same samples every time', () => {
  assert.equal(SYNTH_RATE, 11025);
  assert.equal(INDEXES.length, 459, 'every record of the archive');
  assert.deepEqual(SYNTH_INDEXES, INDEXES, 'the indexes the engine warms, in order');
  let made = 0;
  for (const index of INDEXES) {
    const measure = clipMeasure(index);
    const clip = synthClip(index);
    if (!measure.length) {
      assert.equal(clip, null, `${index}: an empty record makes no clip`);
      continue;
    }
    made++;
    assert.equal(clip.length, measure.length, `${index}: its length`);
    assert.ok(clip.every((value) => Number.isFinite(value) && value >= -1 && value <= 1), `${index}: in range`);
    assert.equal(Math.abs(clip[0]), 0, `${index}: eased in`);
    assert.equal(Math.abs(clip[clip.length - 1]), 0, `${index}: eased out`);
    assert.equal(synthClip(index), clip, `${index}: made once and kept`);
    assert.equal(synthClip(index, false), clip, `${index}: handed over, the Synth's copy let go`);
    const again = synthClip(index);
    assert.notEqual(again, clip, `${index}: made afresh once let go`);
    assert.deepEqual(again, clip, `${index}: the same samples on every client`);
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

const fakeContext = (made) => ({
  createBuffer: (channels, length, rate) => {
    const data = new Float32Array(length);
    const buffer = { channels, length, rate, getChannelData: () => data };
    made.push(buffer);
    return buffer;
  },
});

test('the engine plays the Synth\'s clips and reads no sound file', async () => {
  const engine = new AudioEngine();
  const own = engine.samplesOf(3);
  assert.deepEqual(own, synthClip(3));
  assert.notEqual(own, synthClip(3), 'a copy the caller owns, to keep or hand to a worker');
  own.fill(0.5);
  assert.notDeepEqual(engine.samplesOf(3), own, 'and writing it leaves the clip alone');
  assert.equal(engine.soundIndexForId(6), 3);
  const made = [];
  engine.ctx = fakeContext(made);
  const shared = synthClip(3);
  const buffer = engine._buffer(3);
  assert.equal(buffer.rate, SYNTH_RATE);
  assert.deepEqual(buffer.getChannelData(0), shared);
  assert.equal(engine._buffer(3), buffer, 'made once');
  assert.equal(made.length, 1);
  assert.notEqual(synthClip(3), shared, 'the Synth let its copy go: the buffer holds the clip');
  buffer.getChannelData(0)[100] = 0.25;
  assert.equal(engine.samplesOf(3)[100], 0.25, 'samplesOf reads the buffer back once it is made');
  assert.equal(engine.ensure.length, 0, 'the boot takes no data seam: there is nothing to read');
  await engine.ensure();
  assert.equal(engine.enabled, true);
  const source = readFileSync(new URL('../../../src/systems/audio.js', import.meta.url), 'utf8');
  assert.doesNotMatch(source, /SndFile|DAGGER\.SND'\)|fetchBytes\(|getBytes\(/, 'the engine names no sound file and fetches none');
});

test('the engine makes every clip in the page\'s idle time, a slice at a time, so no first play makes one', () => {
  const engine = new AudioEngine();
  const slices = [];
  const idle = (fn) => slices.push(fn);
  engine.warmClips(idle, true);
  assert.equal(slices.length, 0, 'a lean device makes no clip ahead of need');
  engine.warmClips(idle);
  assert.equal(slices.length, 1, 'asked for idle time');
  slices.shift()({ timeRemaining: () => 50 });
  assert.equal(engine.buffers.size, 0, 'no context, nothing made');
  assert.equal(slices.length, 0, 'and no more idle time asked');
  const made = [];
  engine.ctx = fakeContext(made);
  engine.warmClips(idle);
  let left = 3;
  slices.shift()({ timeRemaining: () => (left-- > 0 ? WARM_SLACK_MS + 1 : WARM_SLACK_MS) });
  assert.equal(made.length, 3, 'a slice stops with its slack left');
  assert.equal(slices.length, 1, 'and asks for the next');
  engine.warmClips(idle);
  assert.equal(slices.length, 1, 'one warm-up at a time');
  const played = engine._buffer(300);
  while (slices.length) slices.shift()({ timeRemaining: () => 50 });
  for (const index of INDEXES) assert.equal(engine.buffers.has(index), true, `${index}: made`);
  assert.equal(made.length, 458, 'each clip once, the one played first included');
  assert.equal(engine.buffers.get(300), played);
  assert.equal(engine.buffers.get(5), null, 'an empty record is none');
});
