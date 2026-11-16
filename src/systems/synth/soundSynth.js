// @ts-check
// THE SYNTH: Daggerfall Online's own sound for every clip Daggerfall's DAGGER.SND held, made in code from a few numbers measured
// off each (soundTable.js: its length, and over 32 windows its loudness, noisiness, pitch and brightness) and the role its
// name in DFU's SoundClips gives it (a footstep, a door, a blow, a spell, water, a creature, a chirp). Each window is a
// tone at its pitch and a noise of its brightness, mixed by its noisiness and set to its loudness; a role adds its own
// turn (a voice's vibrato, a door's creak, a cricket's chirp, a blow's crack). Mono at 11,025 samples a second, the same
// on every client. Never a sample of the classic clip.
import { SOUND_TABLE } from './soundTable.js';

/** The clips' rate, DAGGER.SND's own. */
export const SYNTH_RATE = 11025;
const WINDOWS = 32;

/** The roles, first match wins, each by whole words of a clip's name (a plural matches its word). A voice is tested
 *  before the wind and the ambience, so a crowd or a fire creature is never heard as air; the wind's moan is air. */
const ROLES = /** @type {Array<[string, string]>} */ ([
  ['step', 'footstep step walk run clop cart'],
  ['door', 'door gate chest lock unlock slam'],
  ['water', 'splash water swim swimming drip rain raining bubble potion'],
  ['chirp', 'cricket bird owl insect'],
  ['swing', 'swing swish whoosh shoot draw'],
  ['blow', 'hit parry bash punch thud body fall'],
  ['spell', 'spell magic cast teleport levitate shimmer'],
  ['tick', 'click button coin gold piece bell book page paper parchment scratching gear ratchet dice equip item beep'],
  ['air', 'wind storm thunder lightning'],
  [
    'voice',
    'enemy scream growl roar laugh groan howl bark hiss gasp snoring imp rat bat wolf bear spider skeleton zombie ghost ' +
      'wraith mummy vampire lich orc centaur giant harpy gargoyle daedra daemon atronach dragon horse animal monster ' +
      'creature people male female ghoul hound minotaur golem goblin lizard troll homonculus spriggan tiger nymph eel ' +
      'werewolf wereboar scorpion seducer dreugh lamia human pain halt thief race vengeance',
  ],
  ['air', 'fire burn burning lava ambient grind rumble ignite spooky wail'],
]).map(([role, words]) => /** @type {[string, Set<string>]} */ ([role, new Set(words.split(' '))]));

/** A clip's role, by the words of its name (camel case split, digits apart). @param {string} name */
export function roleOf(name) {
  const words = (name.match(/[A-Z]+(?![a-z])|[A-Z]?[a-z]+|\d+/g) ?? []).map((word) => word.toLowerCase());
  for (const [role, set] of ROLES)
    if (words.some((word) => set.has(word) || (word.endsWith('s') && set.has(word.slice(0, -1))))) return role;
  return 'any';
}

/** A seeded generator in [0, 1). */
function seeded(seed) {
  let state = seed >>> 0 || 1;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let mixed = state;
    mixed = Math.imul(mixed ^ (mixed >>> 15), mixed | 1);
    mixed ^= mixed + Math.imul(mixed ^ (mixed >>> 7), mixed | 61);
    return ((mixed ^ (mixed >>> 14)) >>> 0) / 4294967296;
  };
}

/** The clip's numbers, by name: its id, name, length and windows. @param {number} index */
export function clipMeasure(index) {
  const row = SOUND_TABLE[index];
  if (!row) return null;
  const [id, name, length, ...rest] = row;
  const windows = Array.from({ length: rest.length / 4 }, (_, k) => ({
    loud: rest[k * 4],
    noisy: rest[k * 4 + 1],
    period: rest[k * 4 + 2],
    bright: rest[k * 4 + 3],
  }));
  return { id, name, length, windows };
}

/** @type {Map<number, Float32Array | null>} the clips made and kept, by index */
const made = new Map();

/**
 * THE CLIP for a DAGGER.SND index: its samples in [-1, 1] at SYNTH_RATE, or null where none was measured (an empty
 * record). Made once and kept, since a clip costs up to tens of milliseconds: every caller shares the array, so none
 * writes it, and one that hands its buffer away copies it first. `keep` false hands the clip over and lets the
 * Synth's copy go, for a caller that keeps its own (the engine's buffer).
 * @param {number} index @param {boolean} [keep]
 */
export function synthClip(index, keep = true) {
  const clip = made.has(index) ? /** @type {Float32Array | null} */ (made.get(index)) : makeClip(index);
  if (keep) made.set(index, clip);
  else made.delete(index);
  return clip;
}

/** Every index the table measures, in order. */
export const SYNTH_INDEXES = Object.freeze(Object.keys(SOUND_TABLE).map(Number));

/** A clip made afresh. Deterministic: every client makes the same samples. @param {number} index */
function makeClip(index) {
  const measure = clipMeasure(index);
  if (!measure || !measure.length) return null;
  const { length, windows, name } = measure;
  const role = roleOf(name);
  const random = seeded(index * 2654435761 + 97);
  const out = new Float32Array(length);
  const at = (k) => windows[Math.max(0, Math.min(windows.length - 1, k))];
  let phase = random(),
    low = 0,
    band = 0;
  for (let i = 0; i < length; i++) {
    // Each window's numbers, eased into the next across it.
    const place = (i / length) * WINDOWS - 0.5,
      k = Math.floor(place),
      mix = place - k;
    const here = at(k),
      next = at(k + 1);
    const noisy = here.noisy + (next.noisy - here.noisy) * mix,
      bright = here.bright + (next.bright - here.bright) * mix;
    const period =
      here.period && next.period ? here.period + (next.period - here.period) * mix : here.period || next.period;
    const seconds = i / SYNTH_RATE;
    let pitch = period ? SYNTH_RATE / period : 0;
    if (role === 'voice') pitch *= 1 + Math.sin(seconds * 2 * Math.PI * 5.5) * 0.04;
    if (role === 'door') pitch *= 1 + (random() - 0.5) * 0.08;
    // The tone: a few partials of its pitch, more as it brightens. The phase is kept in turns, so it never grows.
    let tone = 0;
    if (pitch) {
      phase = (phase + pitch / SYNTH_RATE) % 1;
      const angle = phase * (2 * Math.PI);
      const partials = Math.max(1, Math.min(8, Math.round(bright * 3)));
      for (let partial = 1; partial <= partials; partial++) tone += Math.sin(angle * partial) / partial;
      if (role === 'spell') {
        const shimmer = Math.sin(seconds * 2 * Math.PI * 9);
        tone += Math.sin(angle * 7.02) * 0.3 * shimmer;
      }
    }
    // The noise: white, let through a low pass as dark as the window is, and a band for air and water.
    const white = random() * 2 - 1;
    const pass = Math.min(0.95, 0.08 + bright * 0.35 + noisy * 0.4);
    low += (white - low) * pass;
    band += (low - band) * 0.25;
    let noise = role === 'air' || role === 'water' ? low - band * 0.6 : low;
    if (role === 'water') noise *= 0.6 + 0.4 * Math.sin(seconds * 2 * Math.PI * (18 + random() * 30)) ** 2;
    const toned = pitch ? Math.max(0, 1 - noisy * 1.6) : 0;
    let sample = tone * toned * 0.5 + noise * (1 - toned * 0.7);
    if (role === 'chirp') sample *= Math.max(0, Math.sin(seconds * 2 * Math.PI * 28)) ** 4;
    if ((role === 'blow' || role === 'step') && i % Math.max(1, Math.floor(length / 3)) < 40)
      sample += (random() * 2 - 1) * 0.9;
    out[i] = sample;
  }
  // Each window set to its measured loudness.
  for (let w = 0; w < WINDOWS; w++) {
    const from = Math.floor((w * length) / WINDOWS),
      to = Math.max(from + 1, Math.floor(((w + 1) * length) / WINDOWS));
    let energy = 0;
    for (let i = from; i < to && i < length; i++) energy += out[i] ** 2;
    const rms = Math.sqrt(energy / Math.max(1, Math.min(to, length) - from));
    const gain = rms > 1e-6 ? windows[w].loud / rms : 0;
    for (let i = from; i < to && i < length; i++) out[i] = Math.max(-1, Math.min(1, out[i] * gain));
  }
  // A clip's first and last few samples eased in and out, so none starts or stops on a click.
  const ease = Math.min(64, Math.floor(length / 8));
  for (let i = 0; i < ease; i++) {
    out[i] *= i / ease;
    out[length - 1 - i] *= i / ease;
  }
  return out;
}

/** @type {Map<number, number> | null} */
let byId = null;
/** The DAGGER.SND index of a record id, or -1 - DFU's GetRecordIndex, off the measured ids: an id two records carry
 *  (220, the dice) finds the first, as the archive's own walk does. @param {number} id */
export function synthIndexForId(id) {
  if (!byId) {
    byId = new Map();
    for (const [index, row] of Object.entries(SOUND_TABLE)) if (!byId.has(row[0])) byId.set(row[0], Number(index));
  }
  return byId.get(id) ?? -1;
}

/** Whether the Synth makes a clip for this index. @param {number} index */
export const hasSynthClip = (index) => !!SOUND_TABLE[index]?.[2];
