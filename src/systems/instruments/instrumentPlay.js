// @ts-check
// Playing an instrument. Use raises it into both hands and puts the weapon away; Use
// again lowers it. While it is up, the eight quick keys (the quickslots' four and the hotbar's 5 to 8, as the player
// has bound them) are its eight notes, and the attack button plays the last note again. The hands' frames are the
// forge's (tools/sprite-forge/fpinstruments.py), drawn by the tools' own art (combat/toolArt.js). A weapon drawn, a
// spell readied, a climb, an act's tool or the instrument leaving the pack lowers it.
import { audio } from '../audio.js';
import { HOTBAR_SLOT_ACTIONS } from '../inputActions.js';
import { instrumentKind, INSTRUMENT_FRAMES } from './instrumentIds.js';
export { INSTRUMENT_FRAMES };
import { voiceSamples, voiceKey, VOICE_RATE, NOTES, TAMBOURINE_STROKES } from './instrumentVoices.js';

/** The registry actions that are the eight notes, in order: the hotbar's first eight slots. */
export const NOTE_ACTIONS = Object.freeze(HOTBAR_SLOT_ACTIONS.slice(0, NOTES));

/** Frames a second of a pluck, a stroke and a shake. */
export const PLAY_FPS = 12;
/** How long a pipe's fingering is held after its note starts, seconds: the note's own length, less its fade. */
export const FINGERING_S = 0.6;
/** How loud a note is against the game's other sounds. */
export const NOTE_VOLUME = 0.8;

const nowS = () => (globalThis.performance?.now?.() ?? Date.now()) / 1000;

/** @type {{ kind: string, item: any, note: number, at: number, sheathe: boolean } | null} */
let held = null;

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
  return kind;
}

export function lowerInstrument() {
  held = null;
}

/** The sound a note makes: its samples made once and registered with the game's audio, then played flat at the ear. */
export function soundNote(kind, note) {
  const key = voiceKey(kind, note);
  const samples = voiceSamples(kind, note);
  if (!samples || !audio.registerSamples(key, samples, VOICE_RATE)) return undefined;
  return audio.playOneShot(key, NOTE_VOLUME);
}

/** Play note `note` (1 to 8) on the instrument up. False with none up or no such note. */
export function playNote(note, now = nowS(), sound = soundNote) {
  if (!held || !Number.isInteger(note) || note < 1 || note > NOTES) return false;
  held.note = note;
  held.at = now;
  sound(held.kind, note);
  return true;
}

/** The note an action is, 1 to 8, or 0. */
export const noteOfAction = (action) => NOTE_ACTIONS.indexOf(action) + 1;

/** An action pressed while an instrument may be up (ui/input.js routeAction): a note key plays its note and is spent;
 *  every other action passes. */
export function instrumentTakesAction(action, now = nowS(), sound = soundNote) {
  if (!held) return false;
  const note = noteOfAction(action);
  if (!note) return false;
  playNote(note, now, sound);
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
