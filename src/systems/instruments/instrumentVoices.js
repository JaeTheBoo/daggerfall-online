// @ts-check
// The instruments' voices, made as samples (systems/audio.js registerSamples) as the wind is: no recording ships and
// nothing is asked of the player. Each key is one note of D Dorian, the old ballads' mode, in the instrument's own
// register; the Tambourine's are strokes. Noise is seeded, so a note sounds alike for everyone and a test can hold it.
// The Lute is a plucked string (Karplus-Strong) in courses of two a hair apart. The Flute is breathy, a soft vibrato
// coming in; the Recorder hollower, its odd partials stronger, with its windway's chiff. The Tambourine is a skin's
// thump falling in pitch and the brass jingles' bright partials rattling on after it.

export const VOICE_RATE = 22050;

/** D Dorian (D E F G A B C D), MIDI notes, the eight keys in order: the Lute's an octave under the pipes', the Recorder
 *  an octave over the Flute, as a descant sits over a tenor. */
const DORIAN = Object.freeze([0, 2, 3, 5, 7, 9, 10, 12]);
export const NOTE_SCALES = Object.freeze({
  lute: Object.freeze(DORIAN.map((step) => 50 + step)),
  flute: Object.freeze(DORIAN.map((step) => 62 + step)),
  recorder: Object.freeze(DORIAN.map((step) => 74 + step)),
});
export const NOTES = 8;

/** The Tambourine's eight strokes: how hard the skin is struck (`skin`), how loud the jingles ring (`jingle`), how many
 *  times they rattle on (`rattle`), and a shake's length in seconds (`shake`, 0 for a stroke). */
export const TAMBOURINE_STROKES = Object.freeze([
  Object.freeze({ skin: 1.0, jingle: 0.7, rattle: 3, shake: 0 }),     // a full stroke in the middle
  Object.freeze({ skin: 0.6, jingle: 1.0, rattle: 4, shake: 0 }),     // a stroke near the rim, brighter
  Object.freeze({ skin: 0.25, jingle: 0.45, rattle: 2, shake: 0 }),   // a light tap
  Object.freeze({ skin: 0.35, jingle: 0.8, rattle: 3, shake: 0 }),    // a tap at the rim
  Object.freeze({ skin: 1.0, jingle: 0.4, rattle: 1, shake: 0 }),     // a damped stroke, the jingles held
  Object.freeze({ skin: 0.0, jingle: 0.9, rattle: 5, shake: 0 }),     // the jingles alone, the drum flicked
  Object.freeze({ skin: 0.0, jingle: 0.8, rattle: 0, shake: 0.45 }),  // a short shake
  Object.freeze({ skin: 0.0, jingle: 0.8, rattle: 0, shake: 1.0 }),   // a long shake
]);

/** A note's frequency: A440 at MIDI 69. */
export const noteHz = (midi) => 440 * 2 ** ((midi - 69) / 12);

/** The registered sample's key for a note (`audio.playOneShot(key)`). */
export const voiceKey = (kind, note) => `instrument:${kind}:${note}`;

/** How long a note's sample runs, seconds. */
export function voiceSeconds(kind, note) {
  if (kind === 'lute') return 2.2;
  if (kind === 'flute') return 0.95;
  if (kind === 'recorder') return 0.75;
  if (kind === 'tambourine') return 0.55 + (TAMBOURINE_STROKES[note - 1]?.shake ?? 0);
  return 0;
}

/** A small seeded generator (mulberry32): the same noise every time for the same seed. */
function seeded(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let mix = a;
    mix = Math.imul(mix ^ (mix >>> 15), mix | 1);
    mix ^= mix + Math.imul(mix ^ (mix >>> 7), mix | 61);
    return ((mix ^ (mix >>> 14)) >>> 0) / 4294967296;
  };
}

/** A string plucked at `pitchHz`: the loop's delay is the period less the averaging filter's half sample, read between
 *  samples so a high note keeps its pitch. `damp` is how much each round keeps. */
function pluckedString(pitchHz, n, rng, damp) {
  const out = new Float32Array(n);
  const period = VOICE_RATE / pitchHz - 0.5;
  const burst = Math.max(2, Math.round(VOICE_RATE / pitchHz));
  let soft = 0;
  for (let i = 0; i < n; i++) {
    let x = 0;
    if (i < burst) {   // the pluck: noise, softened, the shape of a finger's pull
      soft += 0.45 * (rng() * 2 - 1 - soft);
      x = soft * Math.sin((Math.PI * i) / burst);
    }
    const back = i - period;
    let feedback = 0;
    if (back >= 1) {
      const k = Math.floor(back), frac = back - k;
      const a = out[k] * (1 - frac) + out[k + 1] * frac;
      const b = out[k - 1] * (1 - frac) + out[k] * frac;
      feedback = damp * 0.5 * (a + b);
    }
    out[i] = x + feedback;
  }
  return out;
}

function lute(note) {
  const pitchHz = noteHz(NOTE_SCALES.lute[note - 1]);
  const n = Math.round(voiceSeconds('lute', note) * VOICE_RATE);
  const rng = seeded(1000 + note);
  const damp = 0.9965 - 0.0006 * (note - 1);   // the higher strings fall quiet sooner
  const a = pluckedString(pitchHz * 2 ** (1.5 / 1200), n, rng, damp);
  const b = pluckedString(pitchHz * 2 ** (-1.5 / 1200), n, rng, damp);
  const out = new Float32Array(n);
  let body = 0;
  for (let i = 0; i < n; i++) {
    const both = 0.5 * (a[i] + b[i]);
    body += 0.35 * (both - body);   // the bowl's warmth: the string's sharpest highs taken off
    out[i] = 0.7 * body + 0.3 * both;
  }
  return out;
}

/** A blown pipe: `partials` [harmonic, level] over the note, a breath's noise near its pitch, the windway's chiff at
 *  the start, and a vibrato `vib` deep that comes in after the attack. */
function blown(pitchHz, seconds, rng, { partials, breath, chiff, attack, vib }) {
  const n = Math.round(seconds * VOICE_RATE);
  const out = new Float32Array(n);
  const release = 0.12;
  let turns = 0, hi = 0, lo = 0;   // the tone's phase in whole turns
  for (let i = 0; i < n; i++) {
    const time = i / VOICE_RATE;
    const rise = Math.min(1, time / attack);
    const fall = Math.min(1, Math.max(0, (seconds - time) / release));
    const env = rise * rise * (3 - 2 * rise) * fall;
    const wobble = 1 + vib * Math.sin(2 * Math.PI * 5.2 * time) * Math.min(1, Math.max(0, (time - 0.18) / 0.25));
    turns += (pitchHz * wobble) / VOICE_RATE;
    let tone = 0;
    const angle = turns * 2 * Math.PI;
    for (const [harmonic, level] of partials) tone += level * Math.sin(harmonic * angle);
    const w = rng() * 2 - 1;   // the breath: noise in a band round the note
    lo += 0.25 * (w - lo);
    hi += 0.9 * (lo - hi);
    const noise = lo - hi;
    const puff = chiff * Math.exp(-time / 0.025);
    out[i] = env * (0.55 * tone + breath * noise) + puff * noise;
  }
  return out;
}

function flute(note) {
  return blown(noteHz(NOTE_SCALES.flute[note - 1]), voiceSeconds('flute', note), seeded(2000 + note), {
    partials: [[1, 1], [2, 0.2], [3, 0.07]],
    breath: 0.22,
    chiff: 0.25,
    attack: 0.07,
    vib: 0.005,
  });
}

function recorder(note) {
  return blown(noteHz(NOTE_SCALES.recorder[note - 1]), voiceSeconds('recorder', note), seeded(3000 + note), {
    partials: [[1, 1], [2, 0.1], [3, 0.24], [5, 0.06]],
    breath: 0.12,
    chiff: 0.6,
    attack: 0.03,
    vib: 0,
  });
}

/** The jingles' partials, Hz: a brass zil rings at several frequencies that are no harmonics of each other. */
const JINGLE_HZ = Object.freeze([2730, 3910, 5140, 6280, 7790, 9150]);

function tambourine(note) {
  const stroke = TAMBOURINE_STROKES[note - 1];
  const seconds = voiceSeconds('tambourine', note);
  const n = Math.round(seconds * VOICE_RATE);
  const out = new Float32Array(n);
  const rng = seeded(4000 + note);
  // when the jingles strike: the stroke and its rattles after it, or a shake's even beats
  const hits = [];
  if (stroke.shake > 0) {
    for (let when = 0, k = 0; when < stroke.shake; when += 0.055, k++) hits.push([when + 0.008 * rng(), 0.55 + 0.45 * ((k % 2) ? rng() : 1)]);
  } else {
    hits.push([0, 1]);
    for (let k = 1; k <= stroke.rattle; k++) hits.push([0.012 * k + 0.01 * rng() + 0.004 * k * k, 0.6 / k]);
  }
  const phases = JINGLE_HZ.map(() => rng() * 2 * Math.PI);
  let skinTurns = 0, highs = 0, prev = 0;   // the skin's phase in whole turns
  for (let i = 0; i < n; i++) {
    const time = i / VOICE_RATE;
    // the skin: a thump falling from 210 to 140 Hz, quickly gone
    const skinHz = 140 + 70 * Math.exp(-time / 0.03);
    skinTurns += skinHz / VOICE_RATE;
    const skin = stroke.skin * Math.sin(2 * Math.PI * skinTurns) * Math.exp(-time / 0.07);
    // the jingles: each strike rings the partials and a bright noise, each dying at its own rate
    let ring = 0;
    for (const [at, level] of hits) {
      const dt = time - at;
      if (dt < 0) continue;
      for (let partial = 0; partial < JINGLE_HZ.length; partial++) {
        const angle = JINGLE_HZ[partial] * dt * 2 * Math.PI + phases[partial];
        ring += level * Math.sin(angle) * Math.exp(-dt / (0.06 + 0.035 * (JINGLE_HZ.length - partial)));
      }
    }
    const w = rng() * 2 - 1;
    highs = 0.6 * (highs + w - prev);   // the noise's highs alone: the brass's hiss
    prev = w;
    let hiss = 0;
    for (const [at, level] of hits) if (time >= at) hiss += level * Math.exp(-(time - at) / 0.04);
    const end = Math.min(1, (seconds - time) / 0.05);
    out[i] = end * (0.8 * skin + stroke.jingle * (0.09 * ring + 0.25 * highs * hiss));
  }
  return out;
}

const MAKE = Object.freeze({ lute, flute, recorder, tambourine });
const _made = new Map();

/** A note's samples (mono, VOICE_RATE), made once and kept: its peak laid at 0.7, so every instrument and note sits at
 *  one level under the game's other sounds. Null for a kind or note there is none of. */
export function voiceSamples(kind, note) {
  if (!Object.hasOwn(MAKE, kind) || !Number.isInteger(note) || note < 1 || note > NOTES) return null;
  const key = voiceKey(kind, note);
  if (!_made.has(key)) {
    const samples = MAKE[kind](note);
    let peak = 0;
    for (let i = 0; i < samples.length; i++) peak = Math.max(peak, Math.abs(samples[i]));
    if (peak > 0) for (let i = 0; i < samples.length; i++) samples[i] *= 0.7 / peak;
    _made.set(key, samples);
  }
  return _made.get(key);
}

/** A kind's eight voices made one a tick, ahead of their first note: made in a keydown or a band's first bar, a note's
 *  samples came late on the beat (a shaken Tambourine's is a fifth of a second). A kind is warmed once. */
const _warmed = new Set();
export function warmVoices(kind, later = (fn) => setTimeout(fn, 0)) {
  if (!Object.hasOwn(MAKE, kind) || _warmed.has(kind)) return;
  _warmed.add(kind);
  let note = 0;
  const next = () => {
    if (++note > NOTES) return;
    voiceSamples(kind, note);
    later(next);
  };
  later(next);
}

/** A note's voice made and registered with `sounds` (the game's audio): its key to play it by, or null. */
export function registeredVoice(kind, note, /** @type {any} */ sounds) {
  const key = voiceKey(kind, note);
  const samples = voiceSamples(kind, note);
  return samples && sounds?.registerSamples(key, samples, VOICE_RATE) ? key : null;
}
