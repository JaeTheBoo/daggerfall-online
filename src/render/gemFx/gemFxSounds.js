// @ts-check
// What is heard of the special gems' looks and of the six gem techniques. Some sounds are found recordings that ship
// with the game (public/sfx/SOURCES.md and the About screen name who made them). Some are cut here, when first heard,
// out of the player's own Daggerfall sounds, which never ship. The rest are a spell's own hit (spellImpactSound.js).
// Each is placed where its picture is, at the moment that the picture shows it.
import { SAMPLE_RATE } from '../../formats/sndFile.js';
import { addVoice } from '../../systems/arena/arenaSound.js';
import { enhancedSoundsOn } from '../../systems/enhancedSounds.js';
import { createClipInstaller } from '../../systems/soundscape/clipInstall.js';
import { scapeSfxUrl } from '../../systems/soundscape/soundscapeSfx.js';
import { IMPACT_CAST_IDS } from '../../systems/spell/spellImpactSound.js';
import { FLAME_DARTS_S, NEXT_STAR_S, SPLIT_FLIES_S, STAR_FALLS_S } from './looks/bodyLooks.js';
import { SHIELD_CLOSES_S } from './looks/crystalShield.js';
import { STONE_LANDS_S } from './looks/guardLooks.js';

/** @typedef {import('./gemLooks.js').Show} Show */
/** @typedef {import('./gemPainter.js').Place} Place */

/** The found recordings: each one's key on the bus, and its file under public/sfx. */
export const GEM_FX_SFX_FILES = Object.freeze({
  'gemfx:tornado': 'gem-tornado.wav',
  'gemfx:fireTornado': 'gem-fire-tornado.wav',
  'gemfx:dragon': 'gem-dragon.wav',
  'gemfx:basalt': 'gem-basalt.wav',
  'gemfx:stoneGaze': 'gem-stone-gaze.wav',
  'gemfx:smoke': 'gem-smoke.wav',
  'gemfx:hail': 'gem-hail.wav',
  'gemfx:vines': 'gem-vines.wav',
  'gemfx:blades': 'gem-blades.wav',
  'gemfx:pounce': 'gem-pounce.wav',
  'gemfx:wave': 'gem-wave.wav',
  'gemfx:ringing': 'gem-ringing.wav',
  'gemfx:skyStep': 'gem-sky-step.wav',
  'gemfx:timeSlows': 'gem-time-slows.wav',
  'gemfx:reserve': 'gem-reserve.wav',
  'gemfx:shieldMade': 'gem-shield-made.wav',
  'gemfx:shieldBroken': 'gem-shield-broken.wav',
  'gemfx:stoneRises': 'gem-stone-rises.wav',
  'gemfx:stoneHits': 'gem-stone-hits.wav',
  'gemfx:starLights': 'gem-star-lights.wav',
  'gemfx:starFalls': 'gem-star-falls.wav',
});

/**
 * @typedef {object} Cut a piece of one of the player's own Daggerfall sounds, by its place in the archive, in seconds
 * @property {number} record @property {number} from @property {number} to @property {number} [speed]
 * @property {number} [opens] how long it takes to swell @property {number} [closes] and to die away
 * @property {number} [at] when it starts in the clip @property {number} [level] beside the clip's other pieces
 * @property {number} [drive] how hard its quiet parts are brought up
 */
/** The crackle of each of the first four charges, later and faster each time. @param {number} index @returns {Cut} */
const crackle = (index) => ({
  ...{ record: 351, from: 0.62 + 0.12 * index, to: 0.76 + 0.12 * index, speed: 1 + 0.1 * index },
  ...{ opens: 0.004, closes: 0.08 },
});
/** The clips cut out of the player's own sounds, by key. @type {Readonly<Record<string, readonly Cut[]>>} */
const CUTS = Object.freeze({
  'gemfx:charge0': [crackle(0)],
  'gemfx:charge1': [crackle(1)],
  'gemfx:charge2': [crackle(2)],
  'gemfx:charge3': [crackle(3)],
  'gemfx:chargeWave': [{ record: 348, from: 0.1, to: 2.45, closes: 0.7 }],
  'gemfx:arcaneSkin': [{ record: 83, from: 0.08, to: 0.6, speed: 1.1, opens: 0.02, closes: 0.35 }],
  'gemfx:coins': [{ record: 361, from: 0, to: 0.99, closes: 0.2, drive: 2.5 }],
  'gemfx:ghost': [{ record: 185, from: 0, to: 1.03, speed: 0.85, opens: 0.05, closes: 0.3 }],
  'gemfx:starHits': [{ record: 86, from: 0.08, to: 0.3, closes: 0.18 }],
  'gemfx:giant': [
    { record: 165, from: 0, to: 0.72, opens: 0.02, closes: 0.1 },
    { record: 163, from: 0.6, to: 1.35, opens: 0.01, closes: 0.3, at: 0.72, level: 0.6 },
  ],
  'gemfx:parry': [{ record: 430, from: 0, to: 0.64, closes: 0.1 }],
});
/** How long Lingering Ground sounds, in seconds, and how much of each turn of the cast's sound the next one covers. */
const LINGERS_S = 4;
const TURNS_COVER = 0.35;

/** The loudest a sample is, from 0. @param {ArrayLike<number>} samples */
function peakOf(samples) {
  let most = 0;
  for (let at = 0; at < samples.length; at++) most = Math.max(most, Math.abs(samples[at]));
  return most;
}
/** Brings the quiet parts of a piece up towards its loudest. @param {Float32Array} piece @param {number} [drive] */
function driven(piece, drive = 0) {
  if (!drive) return piece;
  const most = peakOf(piece) || 1;
  return piece.map((sample) => Math.tanh((sample / most) * drive) / Math.tanh(drive));
}
/** Makes a clip as loud as it can be. @param {Float32Array} clip */
function levelled(clip) {
  const most = peakOf(clip);
  return most > 0 ? clip.map((sample) => sample / most) : clip;
}

/**
 * Cuts a clip. Null when the player's archive lacks one of its sounds.
 * @param {readonly Cut[]} cuts @param {(record: number) => Float32Array | null} samplesOf
 */
export function cutClip(cuts, samplesOf) {
  const pieces = cuts.map(({ record, from, to, ...how }) => {
    const whole = samplesOf(record);
    const piece = whole?.subarray(Math.floor(from * SAMPLE_RATE), Math.floor(to * SAMPLE_RATE));
    return piece?.length ? { ...how, piece: driven(piece, how.drive) } : null;
  });
  const kept = pieces.filter((piece) => piece !== null);
  if (kept.length < pieces.length) return null;
  const endOf = ({ piece, at = 0, speed = 1 }) => Math.ceil(at * SAMPLE_RATE + piece.length / speed);
  const clip = new Float32Array(Math.max(...kept.map(endOf)));
  for (const { piece, at = 0, speed = 1, level = 1, opens = 0.002, closes = 0.05 } of kept) {
    const gain = level / (peakOf(piece) || 1);
    addVoice(clip, SAMPLE_RATE, piece, SAMPLE_RATE, { ratio: speed, offset: at, gain, fadeIn: opens, fadeOut: closes });
  }
  return levelled(clip);
}

/** An element's own cast, over and over while a spell stays on the ground. @param {Float32Array | null} cast */
export function lingeringClip(cast) {
  if (!cast?.length) return null;
  const clip = new Float32Array(LINGERS_S * SAMPLE_RATE);
  const every = (cast.length / SAMPLE_RATE) * (1 - TURNS_COVER);
  const fade = every * TURNS_COVER;
  for (let offset = 0; offset < LINGERS_S; offset += every)
    addVoice(clip, SAMPLE_RATE, cast, SAMPLE_RATE, { offset, fadeIn: fade, fadeOut: fade });
  const closes = 0.7 * SAMPLE_RATE;
  return levelled(clip.map((sample, at) => sample * Math.min(1, (clip.length - at) / closes)));
}

/**
 * @typedef {object} Cue one sound of a look
 * @property {string} [clip] a clip's key @property {string} [hit] or an element, for its spell's own hit
 * @property {number} volume @property {number} [pitch] @property {number} [after] seconds after the look began
 * @property {any} [on] the enemy it is at, by its record: else where the show is, else at the player
 */
/** How a star sounds against the last: a whole tone up, the fourth one as it was recorded. */
const TONE = 1.122;
const FOURTH = 3;
/** The pitch of each falling star, down from the first. */
const FALLING = Object.freeze([1.498, 1.334, 1.188, 1, 0.892]);
/** How much higher and how loud a split bolt's own hit is, beside the spell's. */
const SPLIT = Object.freeze({ pitch: 1.25, volume: 0.45 });
/** When the coins reach the hand, about. */
const COINS_ARRIVE_S = 0.9;
/** When the first hailstones land, less the time that the recording takes to begin. */
const HAIL_BEGINS_S = 0.37;

/** One clip as a look begins. @param {string} clip @param {number} volume */
const once = (clip, volume) => () => [{ clip: `gemfx:${clip}`, volume }];
/** What is heard of each look, by its name, and of the effects that have a sound alone.
 *  @type {Readonly<Record<string, (show: Show, index: number) => Cue[]>>} */
const CUES = Object.freeze({
  tornado: once('tornado', 0.745),
  fireTornado: once('fireTornado', 0.512),
  dragonBreath: once('dragon', 1),
  basaltWave: once('basalt', 1),
  stoneGaze: once('stoneGaze', 0.649),
  smokescreen: once('smoke', 1),
  hailstorm: () => [{ clip: 'gemfx:hail', volume: 0.64, after: HAIL_BEGINS_S }],
  graspingVines: ({ foe }) => [{ clip: 'gemfx:vines', volume: 1, on: foe }],
  phantomBlades: ({ foe }) => [{ clip: 'gemfx:blades', volume: 0.633, on: foe }],
  pounce: ({ foe }) => [{ clip: 'gemfx:pounce', volume: 0.909, on: foe }],
  stormArc: ({ foe }) => [{ hit: 'shock', volume: 0.7, on: foe }],
  skystone: ({ foe, seconds }) => [{ hit: 'fire', volume: 0.9, on: foe, after: seconds }],
  emberBurst: () => [{ hit: 'fire', volume: 0.9 }],
  maelstrom: ({ foe }) => [{ hit: 'magic', volume: 0.7, on: foe }],
  wispFlies: ({ foe, seconds }) => [{ hit: 'magic', volume: 0.4, on: foe, after: seconds }],
  breakwater: once('wave', 0.677),
  frostNova: () => [{ hit: 'frost', volume: 0.9 }],
  ringingShield: once('ringing', 0.459),
  shatterward: once('shieldBroken', 0.622),
  overflow: () => [{ clip: 'gemfx:shieldMade', volume: 0.755, after: SHIELD_CLOSES_S }],
  shieldBreaks: once('shieldBroken', 0.622),
  skyStep: once('skyStep', 1),
  slippedMoment: once('timeSlows', 1),
  arcaneSkin: once('arcaneSkin', 0.847),
  chargeGathers: (_show, index) => [
    { clip: `gemfx:charge${Math.min(index, 3)}`, volume: [0.271, 0.398, 0.5, 0.535][Math.min(index, 3)] },
  ],
  chargeWave: once('chargeWave', 0.981),
  stoneRises: (_show, index) => [{ clip: 'gemfx:stoneRises', volume: 0.393, pitch: 1 + 0.06 * index }],
  stoneFlies: ({ foe }) => [{ clip: 'gemfx:stoneHits', volume: 0.593, on: foe, after: STONE_LANDS_S }],
  lastReserve: once('reserve', 0.455),
  coinDraw: () => [{ clip: 'gemfx:coins', volume: 0.929, after: COINS_ARRIVE_S }],
  splitBolt: ({ foes = [], element }) =>
    foes.map((on) => ({ hit: element ?? 'magic', ...SPLIT, on, after: SPLIT_FLIES_S })),
  lingeringGround: ({ element }) => [{ clip: `gemfx:lingers-${element ?? 'magic'}`, volume: 0.45, after: 0.35 }],
  restlessDead: once('ghost', 0.655),
  starLights: (_show, index) => [{ clip: 'gemfx:starLights', volume: 0.628, pitch: TONE ** (index - FOURTH) }],
  starsFall: ({ foes = [] }) =>
    FALLING.flatMap((pitch, index) => {
      const where = { on: foes[index % foes.length], after: index * NEXT_STAR_S + STAR_FALLS_S };
      return [
        { clip: 'gemfx:starFalls', volume: 0.33, pitch, ...where },
        { clip: 'gemfx:starHits', volume: 0.2, pitch: 1.2 - 0.06 * index, ...where },
      ];
    }),
  flameDarts: ({ foe }) => [{ hit: 'fire', volume: 0.35, on: foe, after: FLAME_DARTS_S }],
  giantForm: once('giant', 0.888),
  bodyguard: once('parry', 0.911),
});

/** How far off each is heard, and how near it is at its loudest, in metres. */
const HEARD = Object.freeze({ refDistance: 2.5, maxDistance: 40 });
/** How loud another player's is beside the player's own. */
const OTHERS_SHARE = 0.6;
/** How high over the feet a sound is, in metres. */
const SOUND_UP_M = 1;

/** The sounds of one scene's looks. */
export class GemFxSounds {
  /** @param {any} audio the sound bus, or null
   *  @param {{ impacts: { play: (kind: string, at: number[], how: { volume?: number, pitch?: number, heard?: number }) => boolean },
   *    player: () => Place, isOn?: () => boolean, clips?: { install: (audio: any) => any } }} scene `impacts` plays a
   *   spell's own hit, and `player` says where the player stands */
  constructor(audio, { impacts, player, isOn = enhancedSoundsOn, clips = shipped }) {
    this.audio = audio;
    this.impacts = impacts;
    this.player = player;
    this.isOn = isOn;
    this.clips = clips;
    /** @type {{ cue: Cue, left: number, at: Place }[]} */
    this.waiting = [];
    /** @type {Set<string>} the clips that the player's archive cannot give */
    this.lacking = new Set();
  }

  /** Loads the found recordings, so that the first is heard. */
  install() {
    if (this.audio && this.isOn()) void this.clips.install(this.audio);
  }

  /** A look began, or the `index`th of its parts. @param {string} name @param {Show} show @param {number} [index] */
  hear = (name, show, index = 0) => {
    if (!this.audio || !this.isOn()) return;
    const at = show.at ?? this.player();
    const share = show.by ? OTHERS_SHARE : 1;
    for (const cue of CUES[name]?.(show, index) ?? [])
      this.waiting.push({ cue: { ...cue, volume: cue.volume * share }, left: cue.after ?? 0, at });
    this.step(0);
  };

  /** Lets time pass. @param {number} dt */
  step(dt) {
    if (!this.waiting.length) return;
    const due = this.waiting.filter((one) => (one.left -= dt) <= 0);
    this.waiting = this.waiting.filter((one) => !due.includes(one));
    for (const { cue, at } of due) this.#play(cue, cue.on?.ai?.feet ?? at);
  }

  /** The scene's middle moved. @param {Place} offset */
  shift(offset) {
    for (const one of this.waiting) one.at = [0, 1, 2].map((axis) => one.at[axis] + offset[axis]);
  }

  clear() {
    this.waiting = [];
  }

  /** @param {Cue} cue @param {Place} feet */
  #play({ clip, hit, volume, pitch = 1 }, feet) {
    const at = [feet[0], feet[1] + SOUND_UP_M, feet[2]];
    if (hit) this.impacts.play(hit, at, { volume, pitch, heard: HEARD.maxDistance });
    else if (clip && this.#stands(clip)) this.audio.play3d?.(clip, at, volume, { ...HEARD, pitch });
  }

  /** Whether a clip can be played: one cut from the player's sounds is made the first time. @param {string} key */
  #stands(key) {
    if (key in GEM_FX_SFX_FILES) return true;
    if (this.lacking.has(key) || !this.audio.registerSamples) return false;
    if (this.audio.buffers?.has(key)) return true;
    // the archive is not in yet: it may be the next time
    if (this.audio.snd == null) return false;
    const samples = this.#cut(key);
    if (!samples) this.lacking.add(key);
    return !!samples && this.audio.registerSamples(key, samples, SAMPLE_RATE);
  }

  /** @param {string} key */
  #cut(key) {
    const samplesOf = (/** @type {number} */ record) => this.audio.samplesOf(record);
    if (CUTS[key]) return cutClip(CUTS[key], samplesOf);
    const element = /** @type {keyof typeof IMPACT_CAST_IDS} */ (key.split('-')[1]);
    return lingeringClip(samplesOf(this.audio.soundIndexForId(IMPACT_CAST_IDS[element])));
  }
}
/** The found recordings, loaded once for every scene. */
const shipped = createClipInstaller(GEM_FX_SFX_FILES, { urlOf: scapeSfxUrl });
