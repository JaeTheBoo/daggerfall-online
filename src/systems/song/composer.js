// @ts-check
// THE COMPOSER: DFO Online's own song for every song MIDI.BSA held, written in code from a few numbers measured off each
// (songTable.js: its length, the tick its last note ends, its key, how its notes spread over eight sections, and each
// channel's instrument, range, note count, velocity, length, volume and pan). A song is harmony in its key, a chord to
// a bar or more, in four-chord phrases (A A B A); each channel takes a role from its measure (a lead, a bass, a pad, an
// arpeggio, a hit or the kit) and writes its own notes at its measured density, in its range, on its instrument. The
// seed is the song's name, so every client hears the same song. Never a note of the classic song.
import { SONG_TABLE } from './songTable.js';

const TPQ = 60;
const BAR = 4 * TPQ;
const DRUMS = 9;
const SCALES = [
  [0, 2, 4, 5, 7, 9, 11],
  [0, 2, 3, 5, 7, 8, 10],
];
/** The chords that may follow each degree (0 the tonic), major then minor. */
const NEXT = [
  [[3, 4, 5, 1], [4, 3], [5, 3], [4, 0, 1], [0, 5], [1, 3, 4], [0]],
  [[3, 5, 6, 4], [4], [5, 3], [4, 0, 6], [0, 5], [3, 6, 2], [2, 0]],
];
/** Rhythm cells for a bar, in beats, by how busy a part is. */
const CELLS = [
  [[4], [2, 2], [3, 1]],
  [
    [2, 1, 1],
    [1, 1, 2],
    [1.5, 0.5, 2],
    [2, 2],
  ],
  [
    [1, 1, 1, 1],
    [1, 0.5, 0.5, 1, 1],
    [1.5, 0.5, 1, 1],
  ],
  [
    [0.5, 0.5, 1, 0.5, 0.5, 1],
    [1, 0.5, 0.5, 0.5, 0.5, 1],
    [0.5, 0.5, 0.5, 0.5, 1, 1],
  ],
  [
    [0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5],
    [0.25, 0.25, 0.5, 0.5, 0.5, 1, 1],
  ],
  [new Array(16).fill(0.25), [0.5, 0.25, 0.25, 0.5, 0.25, 0.25, 0.5, 0.25, 0.25, 0.5, 0.5]],
];
/** GM's kit, by the part each piece plays. */
const KIT = [
  [35, 36],
  [38, 40, 37, 39],
  [42, 44, 46, 51, 53, 54, 56, 69, 70, 75, 76, 77, 80, 81, 82],
  [41, 43, 45, 47, 48, 50, 60, 61, 62, 63, 64, 65, 66, 67, 68, 71, 72, 73, 74, 78, 79],
  [49, 52, 55, 57],
];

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

/** A string's seed. @param {string} text */
const seedOf = (text) =>
  [...text].reduce((hash, letter) => Math.imul(hash ^ letter.charCodeAt(0), 16777619), 2166136261);

/** The song's measure, named. @param {string} name */
export function songMeasure(name) {
  const row = SONG_TABLE[name];
  if (!row) return null;
  const [bpm, ticks, end, tonic, mode, sections, channels] = row;
  return {
    bpm,
    ticks,
    end,
    tonic,
    mode,
    sections,
    channels: channels.map(([channel, program, notes, low, high, mean, velocity, length, volume, pan]) => ({
      channel,
      program,
      notes,
      low,
      high,
      mean,
      velocity,
      length,
      volume,
      pan,
    })),
  };
}

/** A channel's role, by its measure: `kit` on GM's drum channel, `hit` for a struck drum on another, `bass` low,
 *  `pad` held long, else `lead` (the busiest high part, chosen by the song) or `arp`. */
export function roleOfChannel(part) {
  if (part.channel === DRUMS) return 'kit';
  if (part.program === 47 || (part.program >= 112 && part.program <= 119)) return 'hit';
  if (part.mean < 48) return 'bass';
  if (part.length >= 2 * TPQ) return 'pad';
  return 'arp';
}

/**
 * THE SONG for a MIDI.BSA name, in the HMI song's shape (formats/hmiFile.js: tick-ordered `events`, `secondsPerTick`,
 * `durationTicks`), or null for a name no song was measured for. Its length and loop are its measure's.
 * @param {string} name
 */
export function composeSong(name) {
  const measure = songMeasure(name);
  if (!measure) return null;
  const random = seeded(seedOf(name));
  const pick = (list) => list[Math.floor(random() * list.length)];
  const { bpm, ticks, end, tonic, mode, sections, channels } = measure;
  const scale = SCALES[mode];
  const beats = Math.max(1, end / TPQ);
  const parts = channels.map((part) => ({ ...part, role: roleOfChannel(part), perBeat: part.notes / beats }));
  // The lead: the busiest part above the bass with short notes, its register breaking a tie.
  const lead = parts.filter((part) => part.role === 'arp').sort((a, b) => b.perBeat * b.mean - a.perBeat * a.mean)[0];
  if (lead) lead.role = 'lead';
  // The harmony: a chord to a bar, or as long as the pads hold theirs, in four-chord phrases A A B A.
  const held = Math.max(0, ...parts.filter((part) => part.role === 'pad').map((part) => part.length));
  const chordBars = Math.max(1, Math.min(4, Math.round(held / BAR / 2) || 1));
  const phrase = (cadence) => {
    const chords = [0];
    while (chords.length < 3) chords.push(pick(NEXT[mode][chords[chords.length - 1]]));
    chords.push(cadence);
    return chords;
  };
  const shapes = { A: phrase(4), B: phrase(0) };
  const form = ['A', 'A', 'B', 'A'];
  const bars = Math.ceil(end / BAR);
  /** The degree sounding in a bar, and the letter and place of its phrase. */
  const chordAt = (bar) => {
    const at = Math.floor(bar / chordBars);
    const letter = form[Math.floor(at / 4) % form.length];
    return { degree: shapes[letter][at % 4], letter, place: at % 4, first: bar % chordBars === 0 };
  };
  /** The pitch classes of a degree's triad: the leading tone raised for minor's dominant. */
  const triad = (degree) =>
    [0, 2, 4].map((step) => {
      const at = degree + step;
      let pitch = scale[at % 7] + 12 * Math.floor(at / 7);
      if (mode === 1 && degree === 4 && step === 2) pitch += 1;
      return (tonic + pitch) % 12;
    });
  /** The nearest note to `near` of the pitch classes `classes`, within [low, high]. */
  const nearest = (classes, near, low, high) => {
    let best = Math.max(low, Math.min(high, near)),
      off = Infinity;
    for (let note = low; note <= high; note++)
      if (classes.includes(note % 12) && Math.abs(note - near) < off) [best, off] = [note, Math.abs(note - near)];
    return best;
  };
  /** A note's step along the scale from `note`, kept in [low, high]. */
  const step = (note, by, low, high) => {
    const classes = scale.map((pitch) => (tonic + pitch) % 12);
    let at = note;
    for (let moved = 0; moved < Math.abs(by); moved++) {
      at += Math.sign(by);
      while (!classes.includes(((at % 12) + 12) % 12)) at += Math.sign(by);
    }
    return at < low || at > high ? note : at;
  };
  /** Whether a bar plays, for a part that follows the song's sections: a quiet section keeps fewer bars. */
  const plays = (bar) => {
    const share = sections[Math.min(sections.length - 1, Math.floor(((bar * BAR) / end) * sections.length))];
    return random() < Math.min(1, (share * sections.length) / 100 + 0.15);
  };
  const busy = (perBeat) =>
    perBeat < 0.3 ? 0 : perBeat < 0.7 ? 1 : perBeat < 1.3 ? 2 : perBeat < 2 ? 3 : perBeat < 3 ? 4 : 5;
  const events = [];
  /** @type {Array<{ tick: number, type: string, channel: number, note: number, velocity: number, duration: number }>} */
  let written = [];
  const note = (part, tick, length, pitch, accent = 0) => {
    if (tick >= end) return;
    const velocity = Math.max(1, Math.min(127, Math.round(part.velocity + accent + (random() - 0.5) * 10)));
    const duration = Math.max(1, Math.min(Math.round(length), end - tick));
    written.push({ tick, type: 'noteOn', channel: part.channel, note: pitch, velocity, duration });
  };
  const middle = (part) => Math.round((part.low + part.high) / 2);
  for (const part of parts) {
    written = [];
    events.push({ tick: 0, type: 'programChange', channel: part.channel, program: part.program });
    events.push({ tick: 0, type: 'controller', channel: part.channel, controller: 7, value: part.volume });
    events.push({ tick: 0, type: 'controller', channel: part.channel, controller: 10, value: part.pan });
    const cells = CELLS[busy(part.perBeat)];
    if (part.role === 'lead') {
      // A phrase's tune written once a letter, sung again where the letter comes back; its last bar varied.
      const tunes = new Map();
      let last = middle(part);
      for (let bar = 0; bar < bars; bar++) {
        const { degree, letter, place } = chordAt(bar);
        const key = `${letter}.${place}.${bar % chordBars}`;
        const again = tunes.get(key);
        const varied = place === 3 && random() < 0.5;
        if (!plays(bar)) continue;
        if (again && !varied) {
          for (const [offset, length, pitch, accent] of again) note(part, bar * BAR + offset, length, pitch, accent);
          last = again.length ? again[again.length - 1][2] : last;
          continue;
        }
        const tune = [];
        let beat = 0;
        for (const length of pick(cells)) {
          const strong = beat % 2 === 0;
          last = strong
            ? nearest(triad(degree), last + (random() < 0.5 ? -2 : 2), part.low, part.high)
            : step(last, random() < 0.5 ? -1 : 1, part.low, part.high);
          if (random() > 0.08) tune.push([Math.round(beat * TPQ), length * TPQ * 0.92, last, strong ? 8 : 0]);
          beat += length;
        }
        if (!again) tunes.set(key, tune);
        for (const [offset, length, pitch, accent] of tune) note(part, bar * BAR + offset, length, pitch, accent);
      }
    } else if (part.role === 'bass') {
      for (let bar = 0; bar < bars; bar++) {
        const { degree, first } = chordAt(bar);
        const [root, , fifth] = triad(degree);
        const low = nearest([root], part.mean, part.low, part.high);
        let beat = 0;
        for (const length of pick(cells)) {
          const pitch = beat === 0 || random() < 0.5 ? low : nearest([fifth], low + 5, part.low, part.high);
          if (beat === 0 || plays(bar))
            note(part, bar * BAR + Math.round(beat * TPQ), length * TPQ * 0.95, pitch, beat === 0 && first ? 10 : 0);
          beat += length;
        }
      }
    } else if (part.role === 'pad') {
      // Each pad holds a tone of the chord, its own by its place among the pads, for as long as the chord sounds.
      const voice = parts.filter((other) => other.role === 'pad').indexOf(part);
      const strikes = Math.max(1, Math.min(8, Math.round(part.perBeat * 4 * chordBars)));
      const span = (chordBars * BAR) / strikes;
      for (let bar = 0; bar < bars; bar += chordBars) {
        const tone = triad(chordAt(bar).degree)[(voice + 1) % 3];
        const pitch = nearest([tone], part.mean, part.low, part.high);
        for (let k = 0; k < strikes; k++)
          note(part, Math.round(bar * BAR + k * span), Math.max(span * 0.98, part.length), pitch);
      }
    } else if (part.role === 'arp') {
      for (let bar = 0; bar < bars; bar++) {
        if (!plays(bar)) continue;
        const chord = triad(chordAt(bar).degree);
        let pitch = nearest(chord, part.mean, part.low, part.high),
          beat = 0;
        const up = random() < 0.5 ? 1 : -1;
        for (const length of pick(cells)) {
          note(part, bar * BAR + Math.round(beat * TPQ), Math.min(length * TPQ, part.length * 1.5 + 4), pitch);
          const next = nearest(chord, pitch + 3 * up, part.low, part.high);
          pitch = next === pitch ? nearest(chord, pitch - 3 * up, part.low, part.high) : next;
          beat += length;
        }
      }
    } else if (part.role === 'hit') {
      for (let bar = 0; bar < bars; bar++) {
        const { degree, first } = chordAt(bar);
        const root = nearest([triad(degree)[0]], part.mean, part.low, part.high);
        let beat = 0;
        for (const length of pick(cells)) {
          if ((beat === 0 && first) || plays(bar))
            note(
              part,
              bar * BAR + Math.round(beat * TPQ),
              Math.min(length * TPQ, part.length + 4),
              root,
              beat === 0 ? 10 : 0,
            );
          beat += length;
        }
      }
    } else {
      // The kit: the pieces its measured range holds, a pattern of sixteen steps written once, a fill at a phrase's end.
      const pieces = KIT.map((group) => group.filter((key) => key >= part.low && key <= part.high));
      const any = pieces.flat();
      const voice = (k) => (pieces[k].length ? pieces[k][0] : (any[k % Math.max(1, any.length)] ?? part.mean));
      const hits = Math.max(1, Math.round(part.perBeat * 4));
      const pattern = [];
      const steps = [0, 8, 4, 12, 2, 6, 10, 14, 1, 3, 5, 7, 9, 11, 13, 15];
      for (let k = 0; k < Math.min(16, hits); k++) {
        const at = steps[k];
        pattern.push([at, at === 0 || at === 8 ? voice(0) : at === 4 || at === 12 ? voice(1) : voice(2)]);
      }
      for (let bar = 0; bar < bars; bar++) {
        if (!plays(bar)) continue;
        const fill = chordAt(bar).place === 3 && bar % chordBars === chordBars - 1 && random() < 0.6;
        for (const [at, key] of pattern) note(part, bar * BAR + (at * TPQ) / 4, TPQ / 4, key, at === 0 ? 12 : 0);
        if (fill) for (const at of [12, 13, 14, 15]) note(part, bar * BAR + (at * TPQ) / 4, TPQ / 4, voice(3), 6);
      }
    }
    // A part keeps about its measured count of notes: where it wrote more, an even share of them is kept.
    const keep = Math.round(part.notes * 1.25);
    if (written.length > keep)
      written = written.filter(
        (_, k) => Math.floor(((k + 1) * keep) / written.length) > Math.floor((k * keep) / written.length),
      );
    events.push(...written);
  }
  const rank = { programChange: 0, controller: 0, noteOn: 1 };
  events.sort((a, b) => a.tick - b.tick || rank[a.type] - rank[b.type] || a.channel - b.channel);
  return { name, press: null, beatsPerMinute: bpm, secondsPerTick: 60 / (bpm * TPQ), events, durationTicks: ticks };
}

/** @type {Map<string, ReturnType<typeof composeSong>>} */
const made = new Map();
/** A song composed once, by name, and kept. @param {string} name */
export function composedSong(name) {
  if (!made.has(name)) made.set(name, composeSong(name));
  return made.get(name);
}

/** Whether the Composer writes a song by this name. @param {string} name */
export const hasComposedSong = (name) => Object.prototype.hasOwnProperty.call(SONG_TABLE, name);
