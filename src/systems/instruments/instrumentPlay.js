// @ts-check
// Playing an instrument. Use raises it into both hands and puts the weapon away; Use
// again lowers it. While it is up, the arrows play its low four notes and Shift with an arrow its high four, the keypad
// and the eight quick keys (the quickslots' four and the hotbar's 5 to 8, as the player has bound them) play all eight
// (noteKeys.js), the ninth opens the songbook and the tenth stops a song; the attack button plays the last note again. While a song is played each note is judged against its part (performance.js). The hands' frames
// are the forge's (tools/sprite-forge/fpinstruments.py), drawn by the tools' own art (combat/toolArt.js). A weapon
// drawn, a spell readied, a climb, an act's tool or the instrument leaving the pack lowers it.
import { audio } from '../audio.js';
import { HOTBAR_SLOT_ACTIONS } from '../inputActions.js';
import { instrumentKind, INSTRUMENT_FRAMES, INSTRUMENT_KINDS } from './instrumentIds.js';
export { INSTRUMENT_FRAMES };
import { registeredVoice, warmVoices, NOTES, TAMBOURINE_STROKES } from './instrumentVoices.js';
export { warmVoices };
import { createPerformance, judgePress, sweepMisses, performanceQuality, performanceDone } from './performance.js';
import { songIndexOf, SONG_PARTS } from './songScores.js';
import { sharedNowMs } from '../../net/sharedClock.js';
import { POSE_SONG_TS_MOD } from '../../net/wire.js';

/** The registry actions that are the eight notes, in order: the hotbar's first eight slots. */
export const NOTE_ACTIONS = Object.freeze(HOTBAR_SLOT_ACTIONS.slice(0, NOTES));
/** The hotbar's ninth and tenth slots while an instrument is up: the songbook, and a song stopped. */
export const SONGBOOK_ACTION = HOTBAR_SLOT_ACTIONS[NOTES];
export const STOP_ACTION = HOTBAR_SLOT_ACTIONS[NOTES + 1];
/** The key numbers past the notes: 9 the songbook, 10 the stop. */
export const SONGBOOK_KEY = NOTES + 1;
export const STOP_KEY = NOTES + 2;

/** Frames a second of a pluck, a stroke and a shake. */
export const PLAY_FPS = 12;
/** How long a pipe's fingering is held after its note starts, seconds: the note's own length, less its fade. */
export const FINGERING_S = 0.6;
/** How loud a note is against the game's other sounds. */
export const NOTE_VOLUME = 0.8;

const nowS = () => (globalThis.performance?.now?.() ?? Date.now()) / 1000;

/** @type {{ kind: string, item: any, note: number, at: number, sheathe: boolean } | null} */
let held = null;
/** The song being played, or null (performance.js createPerformance). */
let perf = /** @type {any} */ (null);
/** Free notes played and the last of them, for the others to hear each one (the pose's `in`). A song's notes are not
 *  counted: the others play its part from its score. The count only grows, so no two notes say the same `in`; it is
 *  said only once a note is played since the raise or the song (`freeSaid`), so no note is said twice. */
let freeCount = 0,
  freeNote = 1,
  freeSaid = false;
/** The words for the songbook's and the stop's keys as bound (ui/songStage.js sets them; the defaults before it does). */
let keyWords = () => ({ book: '9', stop: '0' });
export const setInstrumentKeyWords = (/** @type {() => { book: string, stop: string }} */ fn) => {
  if (typeof fn === 'function') keyWords = fn;
};
export const instrumentKeyWords = () => keyWords();
/** The songbook's door while it is open: it takes the keys, and the arrows move its pick (ui/songStage.js). */
let menu = /** @type {{ open: () => boolean, key: (n: number) => boolean, nav?: (dir: string) => boolean } | null} */ (null);

/** The instrument up, or null. */
export const heldInstrument = () => held;
/** Whether the note keys are the instrument's now. */
export const instrumentHoldsKeys = () => held != null;

/** Raise `item` into both hands, or lower it if it is the one already up. Answers the kind now held, or null. */
export function raiseInstrument(item) {
  const kind = instrumentKind(item?.templateIndex);
  if (!kind) return null;
  if (held && held.item === item) {
    lowerInstrument();
    return null;
  }
  held = { kind, item, note: 0, at: -Infinity, sheathe: true };
  perf = null;   // a song is the instrument's that began it: another raised takes the hands, and the song stops
  freeSaid = false;
  warmVoices(kind);
  return kind;
}

export function lowerInstrument() {
  held = null;
  perf = null;
}

/** The song being played, or null. */
export const currentPerformance = () => perf;

/**
 * Begin playing the held instrument's part of song `key` from `startMs` (shared ms), judged from bar `fromBar`. False
 * with no instrument up or no such song.
 */
export function startPerformance(/** @type {string} */ key, /** @type {number} */ startMs, fromBar = 0) {
  if (!held || songIndexOf(key) < 0) return false;
  perf = createPerformance({ song: key, part: held.kind, startMs, fromBar });
  freeSaid = false;   // the song's notes are the score's: a free note said again only once one is played after it
  return perf != null;
}
/** Stop the song (the instrument stays up). Whether one was playing. */
export function stopPerformance() {
  const was = perf != null;
  perf = null;
  return was;
}
/** Each frame: misses swept, and a song played to its end let go. Answers the performance that ended, or null. */
export function keepPerformance(now = sharedNowMs()) {
  if (!perf) return null;
  sweepMisses(perf, now);
  if (!performanceDone(perf, now)) return null;
  const done = perf;
  perf = null;
  return done;
}

/** The songbook's door: set while it is open, null to close it. */
export const setInstrumentMenu = (/** @type {typeof menu} */ door) => {
  menu = door;
};

/**
 * What the pose says of the instrument (net/wire.js validPose): `ik` the kind up, `in` the free notes played (a count
 * times 16 and the last note), and the song played - `ps` its index + 1, `pp` the part + 1, `pt` its start in shared
 * ms modulo the wire's POSE_SONG_TS_MOD, `pq` its quality in per cent. Each absent at none.
 */
export function instrumentPose() {
  if (!held) return {};
  const kindCode = INSTRUMENT_KINDS.indexOf(held.kind) + 1;
  if (perf) {
    return {
      ik: kindCode,
      ps: songIndexOf(perf.song.key) + 1,
      pp: SONG_PARTS.indexOf(perf.part) + 1,
      pt: ((perf.startMs % POSE_SONG_TS_MOD) + POSE_SONG_TS_MOD) % POSE_SONG_TS_MOD,
      pq: Math.round(performanceQuality(perf) * 10) * 10,   // in tens: news to the others when it moves, not every note
    };
  }
  return freeSaid ? { ik: kindCode, in: (((freeCount - 1) % 255) + 1) * 16 + freeNote } : { ik: kindCode };
}

/** The sound a note makes: its samples made once and registered with the game's audio, then played flat at the ear. */
export function soundNote(kind, note) {
  const voice = registeredVoice(kind, note, audio);
  return voice ? audio.playOneShot(voice, NOTE_VOLUME) : undefined;
}

/** Play note `note` (1 to 8) on the instrument up: sounded, and judged against the song while one is played. False
 *  with none up or no such note. */
export function playNote(note, now = nowS(), sound = soundNote, shared = sharedNowMs) {
  if (!held || !Number.isInteger(note) || note < 1 || note > NOTES) return false;
  held.note = note;
  held.at = now;
  sound(held.kind, note);
  if (perf) judgePress(perf, note, shared());
  else {
    freeCount++;
    freeNote = note;
    freeSaid = true;
  }
  return true;
}

/** The note an action is, 1 to 8, or 0. */
export const noteOfAction = (action) => NOTE_ACTIONS.indexOf(action) + 1;
/** The key an action is while an instrument is up, 1 to 10 (the notes, the songbook, the stop), or 0. */
export const instrumentKeyOfAction = (action) =>
  noteOfAction(action) || (action === SONGBOOK_ACTION ? SONGBOOK_KEY : action === STOP_ACTION ? STOP_KEY : 0);

/** Key `n` pressed while an instrument is up: the open songbook's, else a note played, else the songbook's door's
 *  (the songbook opened, the song stopped). With no song and no songbook, the stop lowers the instrument: the hotbar's
 *  keys are its notes while it is up, so the hotbar cannot Use it again. Whether it was taken. */
export function instrumentKey(n, now = nowS(), sound = soundNote) {
  if (!held || !n) return false;
  if (menu?.open()) return menu.key(n);
  if (n <= NOTES) return playNote(n, now, sound);
  if (n === STOP_KEY && stopPerformance()) return true;
  if (menu?.key(n)) return true;
  if (n !== STOP_KEY) return false;
  lowerInstrument();
  return true;
}

/** Whether the songbook is open over the instrument: the arrows move its pick then, and play no note. */
export const instrumentMenuOpen = () => !!held && menu?.open() === true;
/** An arrow pressed while the songbook is open: 'up' and 'down' move its pick, 'choose' plays the song picked and
 *  'back' turns a page back. Whether it was taken. */
export function instrumentNav(/** @type {string} */ dir) {
  if (!instrumentMenuOpen()) return false;
  return menu?.nav?.(dir) ?? false;
}

/** An action pressed while an instrument may be up (ui/input.js routeAction): a note key plays its note and is spent;
 *  every other action passes. */
export function instrumentTakesAction(action, now = nowS(), sound = soundNote) {
  if (!held) return false;
  const n = instrumentKeyOfAction(action);
  if (!n) return false;
  instrumentKey(n, now, sound);
  return true;
}

/** The attack button while an instrument is up: the last note again, or the first. */
export const replayNote = (now = nowS(), sound = soundNote) => (held ? playNote(held.note || 1, now, sound) : false);

/**
 * Each frame, from the rig that draws the hand (combat/weapon/weaponRig.js): keep the instrument up while the hands are
 * free for it, and put the weapon away once as it is raised. Answers whether it is still up.
 * @param {{ sheathed: boolean, sheathe: () => void, spell?: boolean, climbing?: boolean, act?: boolean,
 *   carried?: boolean }} o
 */
export function keepInstrument({ sheathed, sheathe, spell = false, climbing = false, act = false, carried = true }) {
  if (!held) return false;
  if (!carried || spell || climbing || act) {
    lowerInstrument();
    return false;
  }
  if (held.sheathe) {
    held.sheathe = false;
    if (!sheathed) sheathe();
    return true;
  }
  if (!sheathed) lowerInstrument();   // a weapon drawn takes the hands back
  return held != null;
}

const clampFrame = (k, n) => Math.max(0, Math.min(n - 1, Math.floor(k)));

/**
 * The hands' frame now, for the tools' art (combat/toolArt.js draw): `{ tool, state, frame }`, or null with none up.
 * The Lute plucks and returns to rest; a pipe holds the note's fingering while it sounds; the Tambourine strikes, or
 * shakes for its stroke's length.
 */
export function instrumentHand(now = nowS()) {
  if (!held) return null;
  const { kind, note } = held;
  const since = now - held.at;
  const rest = { tool: kind, state: 'Idle', frame: 0 };
  if (!(since >= 0) || !note) return rest;
  if (kind === 'lute') {
    const k = since * PLAY_FPS;
    return k < INSTRUMENT_FRAMES.lute.Pluck ? { tool: kind, state: 'Pluck', frame: clampFrame(k, INSTRUMENT_FRAMES.lute.Pluck) } : rest;
  }
  if (kind === 'flute' || kind === 'recorder') return since < FINGERING_S ? { tool: kind, state: 'Note', frame: note - 1 } : rest;
  if (kind === 'tambourine') {
    const shake = TAMBOURINE_STROKES[note - 1]?.shake ?? 0;
    if (shake > 0) {
      const n = INSTRUMENT_FRAMES.tambourine.Shake;
      return since < shake ? { tool: kind, state: 'Shake', frame: Math.floor(since * PLAY_FPS) % n } : rest;
    }
    const k = since * PLAY_FPS;
    return k < INSTRUMENT_FRAMES.tambourine.Strike ? { tool: kind, state: 'Strike', frame: clampFrame(k, INSTRUMENT_FRAMES.tambourine.Strike) } : rest;
  }
  return rest;
}
