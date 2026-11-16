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

/** A clip's role, by the words of its name. @param {string} name */
export function roleOf(name) {
  /** @type {Array<[RegExp, string]>} */
  const rules = [
    [/Footstep|Step|Walk|Run/i, 'step'],
    [/Door|Gate|Chest|Lock|Slam/i, 'door'],
    [/Splash|Water|Swim|Drip|Rain|Bubble|Potion/i, 'water'],
    [/Cricket|Bird|Owl|Insect/i, 'chirp'],
    [/Swing|Swish|Whoosh|Arrow|DrawWeapon/i, 'swing'],
    [/Hit|Parry|Bash|Punch|Thud|Body|Fall/i, 'blow'],
    [/Spell|Magic|Cast|Teleport|Levitate|Shimmer/i, 'spell'],
    [/Wind|Fire|Burn|Lava|Ambient|Grind|Rumble|Thunder|Lightning|Ignite|Spooky|Wail/i, 'air'],
    [/Click|Button|Coin|Gold|Bell|Book|Page|Paper|Gears|Dice|Equip|MakeItem|Beep/i, 'tick'],
    [
      /Scream|Moan|Growl|Roar|Laugh|Groan|Howl|Bark|Hiss|Imp|Rat|Bat|Wolf|Bear|Spider|Skeleton|Zombie|Ghost|Wraith|Mummy|Vampire|Lich|Orc|Centaur|Giant|Harpy|Gargoyle|Daedra|Atronach|Dragon|Horse|Animal|Monster|Creature|People|Male|Female|Ghoul|Hound|Minotaur|Golem|Goblin|Lizard|Troll|Homonculus|Spriggan|Tiger|Nymph|Eel|Wereboar|Scorpion|Seducer|Dreugh|Lamia|Human|Pain|Halt|Thief|Race|Vengeance/i,
      'voice',
    ],
  ];
  for (const [rule, role] of rules) if (rule.test(name)) return role;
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

/**
 * THE CLIP for a DAGGER.SND index: its samples in [-1, 1] at SYNTH_RATE, or null where none was measured (an empty
 * record). Deterministic: every client makes the same samples.
 * @param {number} index
 */
export function synthClip(index) {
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
