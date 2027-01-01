// The sounds of the special gems' looks (src/render/gemFx/gemFxSounds.js): each one at its place and its moment, the
// found recordings that ship, the clips cut from the player's own Daggerfall sounds, and silence when the player has
// turned the game's own new sounds off.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { SAMPLE_RATE } from '../../src/formats/sndFile.js';
import { cutClip, GEM_FX_SFX_FILES, GemFxSounds, lingeringClip } from '../../src/render/gemFx/gemFxSounds.js';
import { GemFxEngine } from '../../src/render/gemFx/gemFxEngine.js';
import { foeAt, GEM_SHOWS } from '../gemShows.mjs';

/** A second and a half of a tone, as a sound of the player's own archive. */
const TONE = Float32Array.from({ length: SAMPLE_RATE * 2.5 }, (_, at) => Math.sin(at / 9) * 0.5);

/** A scene's sounds that keeps what was played. @param {any} [more] */
function heardBy(more = {}) {
  const played = [];
  const buffers = new Map();
  const audio = {
    snd: {},
    buffers,
    samplesOf: (record) => (record >= 0 ? TONE : null),
    soundIndexForId: (id) => id,
    registerSamples: (key, samples) => (buffers.set(key, samples), true),
    play3d: (clip, at, volume, { pitch }) => played.push({ clip, at, volume, pitch }),
    ...more.audio,
  };
  const impacts = { play: (hit, at, { volume, pitch }) => (played.push({ hit, at, volume, pitch }), true) };
  let installs = 0;
  const clips = { install: () => (installs++, Promise.resolve(0)) };
  const player = () => [0, 0, 0];
  const sounds = new GemFxSounds(audio, { impacts, player, isOn: () => true, clips, ...more.scene });
  return { audio, played, sounds, installs: () => installs };
}
const threeFoes = () => [foeAt(0.7, 3.2), foeAt(-1.9, 4.4), foeAt(2.7, 4.8)];

test('GEM SOUNDS: every found recording is in the tree, a mono WAV of the game’s own rate', () => {
  for (const file of Object.values(GEM_FX_SFX_FILES)) {
    const path = new URL(`../../public/sfx/${file}`, import.meta.url);
    assert.ok(existsSync(path), file);
    const wav = readFileSync(path);
    assert.equal(wav.toString('latin1', 0, 4), 'RIFF', file);
    assert.deepEqual([wav.readUInt16LE(22), wav.readUInt32LE(24), wav.readUInt16LE(34)], [1, SAMPLE_RATE, 8], file);
  }
});

test('GEM SOUNDS: over all the shows each recording is played, and nothing without a place or a volume', () => {
  const { played, sounds } = heardBy();
  for (const shows of Object.values(GEM_SHOWS)) {
    const engine = new GemFxEngine({
      bodies: { make: () => null },
      ownBody: () => ({ mobileType: 128, gender: 'male' }),
      isReduced: () => false,
      hear: sounds.hear,
    });
    engine.step(0, { feet: [0, 0, 0], yaw: 0 });
    for (const [, name, show] of shows(threeFoes())) {
      engine.play(name, show);
      engine.step(0.1, { feet: [0, 0, 0], yaw: 0 });
    }
    sounds.step(20);
  }
  const clips = new Set(played.map(({ clip }) => clip));
  for (const key of Object.keys(GEM_FX_SFX_FILES)) assert.ok(clips.has(key), key);
  for (const { clip, hit, at, volume, pitch } of played) {
    assert.ok(clip || ['fire', 'frost', 'shock', 'poison', 'magic'].includes(hit), `${clip ?? hit}`);
    assert.ok(volume > 0 && volume <= 1 && pitch > 0.5 && pitch < 2, clip ?? hit);
    assert.ok(at.length === 3 && at.every(Number.isFinite), clip ?? hit);
  }
});

test('GEM SOUNDS: a shield closes, then chimes, and a broken one is heard at once', () => {
  const { played, sounds } = heardBy();
  sounds.hear('overflow', { count: 20 });
  assert.equal(played.length, 0);
  sounds.step(1);
  assert.deepEqual(
    played.map(({ clip }) => clip),
    ['gemfx:shieldMade'],
  );
  sounds.hear('shieldBreaks', {});
  sounds.hear('shatterward', { foes: [] });
  assert.deepEqual(
    played.map(({ clip }) => clip),
    ['gemfx:shieldMade', 'gemfx:shieldBroken', 'gemfx:shieldBroken'],
  );
});

test('GEM SOUNDS: each stone and each star is higher than the last, and five stars fall one by one', () => {
  const { played, sounds } = heardBy();
  for (const index of [0, 1, 2]) sounds.hear('stoneRises', {}, index);
  for (const index of [0, 3, 4]) sounds.hear('starLights', { at: [1, 0, 1] }, index);
  const pitches = played.map(({ pitch }) => Number(pitch.toFixed(3)));
  assert.deepEqual(pitches, [1, 1.06, 1.12, Number((1.122 ** -3).toFixed(3)), 1, 1.122]);
  assert.deepEqual(played[3].at, [1, 1, 1]);
  played.length = 0;
  const foes = threeFoes();
  sounds.hear('starsFall', { foes });
  for (let frame = 0; frame < 60; frame++) sounds.step(1 / 30);
  const falls = played.filter(({ clip }) => clip === 'gemfx:starFalls');
  assert.equal(falls.length, 5);
  assert.deepEqual(falls[3].at.slice(0, 1), [foes[0].ai.feet[0]], 'the fourth falls on the first enemy again');
});

test('GEM SOUNDS: a sound goes with the enemy that it is on, and with the scene’s middle', () => {
  const { played, sounds } = heardBy();
  const foe = foeAt(3, 0);
  sounds.hear('skystone', { foe, seconds: 1 });
  sounds.hear('coinDraw', { at: [5, 0, 5], count: 9 });
  foe.ai.feet = [-7, 0, 2];
  sounds.shift([10, 0, 0]);
  sounds.step(2);
  assert.deepEqual(
    played.map(({ clip, hit, at }) => [clip ?? hit, at]),
    [
      ['fire', [-7, 1, 2]],
      ['gemfx:coins', [15, 1, 5]],
    ],
  );
  sounds.hear('coinDraw', { at: [5, 0, 5] });
  sounds.clear();
  sounds.step(5);
  assert.equal(played.length, 2, 'and none is left behind');
});

test('GEM SOUNDS: a split bolt is the spell’s own hit again on each enemy it reaches, higher and quieter', () => {
  const { played, sounds } = heardBy();
  const [foe, ...foes] = threeFoes();
  sounds.hear('splitBolt', { foe, foes, element: 'shock' });
  sounds.step(1);
  assert.deepEqual(
    played.map(({ hit, volume, pitch }) => [hit, volume, pitch]),
    [
      ['shock', 0.45, 1.25],
      ['shock', 0.45, 1.25],
    ],
  );
});

test('GEM SOUNDS: silent with the game’s own new sounds off, and with no sound at all', () => {
  const off = heardBy({ scene: { isOn: () => false } });
  off.sounds.install();
  off.sounds.hear('tornado', {});
  off.sounds.step(5);
  assert.equal(off.installs(), 0);
  assert.equal(off.played.length, 0);
  const none = new GemFxSounds(null, { impacts: { play: () => true }, player: () => [0, 0, 0], isOn: () => true });
  none.install();
  none.hear('tornado', {});
  none.step(1);
  const on = heardBy();
  on.sounds.install();
  assert.equal(on.installs(), 1);
});

test('GEM SOUNDS: a clip of the player’s own sounds is cut once, and one that their archive lacks is silent', () => {
  let cuts = 0;
  const whole = heardBy({ audio: { samplesOf: () => (cuts++, TONE) } });
  for (let time = 0; time < 3; time++) whole.sounds.hear('arcaneSkin', {});
  assert.equal(whole.played.length, 3);
  assert.equal(cuts, 1);
  const lacking = heardBy({ audio: { samplesOf: () => null } });
  for (const name of ['arcaneSkin', 'giantForm', 'lingeringGround']) lacking.sounds.hear(name, {});
  lacking.sounds.step(1);
  assert.equal(lacking.played.length, 0);
  const early = heardBy({ audio: { snd: null, samplesOf: () => null } });
  early.sounds.hear('arcaneSkin', {});
  early.audio.snd = {};
  early.audio.samplesOf = () => TONE;
  early.sounds.hear('arcaneSkin', {});
  assert.equal(early.played.length, 1, 'an archive that came in later is asked again');
});

test('GEM SOUNDS: a cut clip has its pieces in order, faded, and as loud as it can be', () => {
  const clip = cutClip(
    [
      { record: 1, from: 0, to: 0.5, opens: 0.1, closes: 0.1 },
      { record: 2, from: 0, to: 0.5, at: 0.75, level: 0.5 },
    ],
    () => TONE,
  );
  const loudest = (from, to) =>
    Math.max(...clip.subarray(from * SAMPLE_RATE, to * SAMPLE_RATE).map((sample) => Math.abs(sample)));
  assert.ok(Math.abs(clip.length - 1.25 * SAMPLE_RATE) < 2);
  assert.ok(Math.abs(loudest(0, 0.5) - 1) < 1e-6);
  assert.equal(loudest(0.55, 0.7), 0);
  assert.ok(Math.abs(loudest(0.8, 1.2) - 0.5) < 0.02);
  assert.ok(Math.abs(clip[3]) < 0.02);
  assert.equal(
    cutClip([{ record: 1, from: 9, to: 10 }], () => TONE),
    null,
  );
  assert.equal(
    cutClip([{ record: 1, from: 0, to: 1 }], () => null),
    null,
  );
});

test('GEM SOUNDS: what lies on the ground sounds as long as it lies there, and dies away', () => {
  const clip = lingeringClip(TONE.subarray(0, SAMPLE_RATE * 0.8));
  assert.equal(clip.length, 4 * SAMPLE_RATE);
  const loud = (second) =>
    Math.max(...clip.subarray(second * SAMPLE_RATE, (second + 0.4) * SAMPLE_RATE).map((sample) => Math.abs(sample)));
  for (const second of [0.3, 1.3, 2.3]) assert.ok(loud(second) > 0.4, `${second}`);
  assert.ok(Math.abs(clip.at(-1)) < 0.01);
  assert.equal(lingeringClip(null), null);
});
