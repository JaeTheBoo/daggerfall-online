// @ts-check
// A body's gesture off its pose (a peer's from the wire, a person's from their actor): `ec` counts the gestures begun and
// `em` names the one playing, by the wire's code (characters/bodyMotion/emotes.js EMOTE_WIRE). A new count plays it. A
// body first meeting someone mid-kneel or mid-sit takes the hold already in place, and a hold whose `em` is gone is let
// go. A count met out of sight is followed, never replayed: a wave nobody saw is not waved again on waking.
import { EMOTES, emoteOfCode } from '../../characters/bodyMotion/emotes.js';

const holds = (name) => !!name && !!EMOTES[/** @type {keyof typeof EMOTES} */ (name)]?.hold;

/**
 * Step one body's gesture: `state` the body's own record ({ n } - the count last seen, null before the first sight),
 * `shown` its pose, `rig` its fpArm. Answers the gesture begun this step, or null.
 * @param {{ n: number | null }} state @param {any} shown @param {any} rig
 */
export function peerEmote(state, shown, rig) {
  const n = shown?.ec | 0;
  const name = emoteOfCode(shown?.em | 0);
  if (state.n == null) {
    state.n = n;
    if (!holds(name)) return null;
    rig?.emote?.(name, { held: true });
    return name;
  }
  if (n !== state.n) {
    state.n = n;
    if (name && rig?.emote?.(name)) return name;
    return null;
  }
  const playing = rig?.emoting?.() ?? null;
  if (holds(playing) && name !== playing) rig?.stopEmote?.();
  return null;
}

/** Follow the count without playing it (a body out of sight, or dead). */
export function peerEmoteFollow(state, shown) {
  if (state && state.n != null) state.n = shown?.ec | 0;
}
