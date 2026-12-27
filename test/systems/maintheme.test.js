// @ts-check
// The main theme: the recording the front door plays (src/assets/intro/theme.mp3) and the session that plays it
// (src/systems/introTheme.js). The recording is the owner's, encoded once and pinned by hash. The session asks the
// browser for sound inside the call, plays one looping source at its share of Music Volume, follows the slider and
// lets everything go when a game is chosen.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { MainTheme, THEME_GAIN, THEME_URL } from '../../src/systems/introTheme.js';

const readBytes = (/** @type {string} */ repoPath) => readFileSync(new URL(`../../${repoPath}`, import.meta.url));
/** The recording's sha256: the owner's WAV encoded to MP3 once, its tag holding only the title. */
const THEME_SHA256 = '8f8bbce412b7ea303f5ea1a8a1b870d6d406903137e5fd8b0ad3555bb33c3783';

/** The size of an ID3v2 tag from its synchsafe header, header included. */
function id3TagLength(/** @type {Buffer} */ bytes) {
  return 10 + (((bytes[6] & 0x7f) << 21) | ((bytes[7] & 0x7f) << 14) | ((bytes[8] & 0x7f) << 7) | (bytes[9] & 0x7f));
}

test('MAIN-THEME: the recording is the owner\'s, byte for byte, an MP3 that names itself by the product and no older name', () => {
  const track = readBytes('src/assets/intro/theme.mp3');
  assert.equal(createHash('sha256').update(track).digest('hex'), THEME_SHA256);
  assert.ok(THEME_URL.endsWith('/assets/intro/theme.mp3'), 'the file the session fetches');
  assert.equal(track.toString('latin1', 0, 3), 'ID3');
  const tagLength = id3TagLength(track);
  assert.equal(track[tagLength], 0xff, 'an MPEG frame right after the tag');
  assert.equal(track[tagLength + 1] & 0xe0, 0xe0, 'its sync bits');
  const header = track.subarray(0, tagLength).toString('latin1');
  assert.ok(header.includes('Daggerfall Online Main Theme'), 'the track titles itself by the product\'s name');
  // spelled in parts, so this assertion is not itself a surface the name sweeps must read
  const parts = ['Daggerfall', 'JS', 'JavaScript', 'Enhanced', 'D', 'FO'];
  for (const name of [`${parts[0]} ${parts[1]}`, `${parts[0]}${parts[1]}`, `${parts[0]} ${parts[2]}`, `${parts[0]} ${parts[3]}`, `${parts[4]}${parts[5]} `]) {
    assert.ok(!header.includes(name), `an old name in the ID3 tag: ${name}`);
  }
});

/**
 * A Web Audio stand-in that records what is asked of it, and a theme on it.
 * @param {{ volume?: number }} [options]
 */
function audioRig({ volume = 0.5 } = {}) {
  /** @type {Array<Array<string | number>>} */
  const events = [];
  /** @type {any[]} */
  const sources = [];
  let musicVolume = volume;
  /** @type {((section: string, key: string) => void) | null} */
  let listener = null;
  const gain = {
    value: 1,
    cancelAndHoldAtTime(/** @type {number} */ at) { events.push(['hold', at]); },
    linearRampToValueAtTime(/** @type {number} */ value, /** @type {number} */ at) { events.push(['ramp', value, at]); gain.value = value; },
  };
  const context = {
    currentTime: 10, state: 'suspended', destination: {},
    createGain: () => ({ gain, connect: () => events.push(['connectGain']), disconnect: () => events.push(['disconnectGain']) }),
    decodeAudioData: async () => ({ duration: 156 }),
    resume() { events.push(['resume']); context.state = 'running'; return Promise.resolve(); },
    suspend() { events.push(['suspend']); context.state = 'suspended'; return Promise.resolve(); },
    close() { events.push(['close']); context.state = 'closed'; return Promise.resolve(); },
    createBufferSource() {
      const source = {
        loop: false, buffer: null,
        connect: () => {},
        start: (/** @type {number} */ at) => events.push(['start', at]),
        stop: () => events.push(['stop']),
        disconnect: () => events.push(['disconnectSource']),
      };
      sources.push(source);
      return source;
    },
  };
  const theme = new MainTheme(/** @type {any} */ ({
    makeContext: () => context,
    readVolume: () => musicVolume,
    fetcher: async () => ({ ok: true, arrayBuffer: async () => new ArrayBuffer(1) }),
    subscribe: (/** @type {(section: string, key: string) => void} */ onChange) => {
      listener = onChange;
      return () => { listener = null; events.push(['unsubscribe']); };
    },
  }));
  /** Move the player's Music Volume slider. */
  const setVolume = (/** @type {number} */ value) => { musicVolume = value; listener?.('Controls', 'MusicVolume'); };
  return { theme, context, gain, events, sources, setVolume };
}

test('MAIN-THEME: the theme plays on an interactive context of the page\'s own', () => {
  /** @type {unknown[]} */
  const made = [];
  const had = globalThis.AudioContext;
  globalThis.AudioContext = /** @type {any} */ (class { constructor(/** @type {unknown} */ options) { made.push(options); } });
  try { new MainTheme({ subscribe: () => () => {} }).makeContext(); }
  finally { if (had === undefined) delete globalThis.AudioContext; else globalThis.AudioContext = had; }
  assert.deepEqual(made, [{ latencyHint: 'interactive' }]);
});

test('MAIN-THEME: unlock asks the browser inside the call; the theme starts once, looped, at its share of Music Volume, follows the slider and stays mute when muted', async () => {
  const rig = audioRig();
  const unlocked = rig.theme.unlock();
  assert.ok(rig.events.some((event) => event[0] === 'resume'), 'resume before the first await, inside the press');
  assert.equal(await unlocked, true);
  assert.equal(await rig.theme.prepare(), true);
  assert.equal(rig.theme.start(), true);
  assert.equal(rig.theme.start(), true, 'a second start is the same playing');
  assert.equal(rig.sources.length, 1);
  assert.equal(rig.sources[0].loop, true, 'the theme loops for as long as the menu stands');
  assert.equal(rig.events.filter((event) => event[0] === 'start').length, 1);
  assert.ok(Math.abs(rig.gain.value - 0.5 * THEME_GAIN) < 1e-9, 'its share of the player\'s Music Volume');
  rig.setVolume(0.2);
  assert.deepEqual(rig.events.at(-1), ['ramp', 0.2 * THEME_GAIN, 10.12], 'a glide, never a click');
  rig.setVolume(0);
  assert.equal(rig.gain.value, 0, 'mute is mute');
  rig.setVolume(4);
  assert.ok(Math.abs(rig.gain.value - THEME_GAIN) < 1e-9, 'never past its share of full volume');
  await rig.theme.dispose();
});

test('MAIN-THEME: a theme that cannot play is silent, never stuck - no context, a refused file, a browser that will not run', async () => {
  const quiet = console.warn;
  console.warn = () => {};
  try {
    const noAudio = new MainTheme({ makeContext: () => null, subscribe: () => () => {} });
    assert.equal(await noAudio.prepare(), false);
    assert.equal(await noAudio.unlock(), false);
    assert.equal(noAudio.start(), false);
    const refused = audioRig();
    refused.theme.fetcher = async () => /** @type {any} */ ({ ok: false, status: 404 });
    assert.equal(await refused.theme.prepare(), false);
    await refused.theme.unlock();
    assert.equal(refused.theme.start(), false, 'nothing decoded, nothing played');
    const held = audioRig();
    held.context.resume = () => Promise.resolve();   // a browser that keeps the context suspended until a press
    assert.equal(await held.theme.unlock(), false);
    assert.equal(await held.theme.prepare(), true);
    assert.equal(held.theme.start(), false, 'no source until the context runs');
    assert.equal(held.sources.length, 0);
  } finally { console.warn = quiet; }
});

test('MAIN-THEME: a hidden page holds the theme and unlock brings it back', async () => {
  const rig = audioRig();
  await rig.theme.unlock(); await rig.theme.prepare(); rig.theme.start();
  await rig.theme.pause();
  assert.equal(rig.context.state, 'suspended');
  assert.equal(await rig.theme.unlock(), true);
  assert.equal(rig.sources.length, 1, 'the same source plays on');
  await rig.theme.dispose();
});

test('MAIN-THEME: dispose lets go of everything once - the source, the graph, the context, the settings listener', async () => {
  const rig = audioRig();
  await rig.theme.unlock(); await rig.theme.prepare(); rig.theme.start();
  await rig.theme.dispose();
  await rig.theme.dispose();
  for (const event of ['close', 'stop', 'disconnectSource', 'disconnectGain', 'unsubscribe']) {
    assert.equal(rig.events.filter((entry) => entry[0] === event).length, 1, event);
  }
  assert.equal(rig.theme.buffer, null);
  assert.equal(rig.theme.source, null);
  assert.equal(await rig.theme.unlock(), false, 'a disposed theme asks the browser for nothing');
  assert.equal(rig.theme.start(), false);
});

test('MAIN-THEME: a game chosen while the file is still coming plays nothing late', async () => {
  const rig = audioRig();
  /** @type {(response: any) => void} */
  let finish = () => {};
  rig.theme.fetcher = () => new Promise((resolve) => { finish = resolve; });
  const loading = rig.theme.prepare();
  await rig.theme.dispose();
  finish({ ok: true, arrayBuffer: async () => new ArrayBuffer(1) });
  assert.equal(await loading, false);
  assert.equal(rig.theme.start(), false);
  assert.equal(rig.theme.buffer, null);
  assert.equal(rig.sources.length, 0);
});
