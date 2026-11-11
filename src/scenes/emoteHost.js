// @ts-check
// The player's own gestures: a chat gesture (/wave, /bow ...) played on the player's third-person body and carried on
// the pose, so the others' bodies play it too. `ec` counts the gestures begun; `em` names the one playing - by the
// body's own word while a body stands (combat/fpArm.js emoting), else by the gesture's own length, so a player with no
// body to draw still tells the others what they do. A whole-body gesture ends when the player moves.
import { fpArm } from '../combat/fpArm.js';
import { EMOTES, emoteCode } from '../characters/bodyMotion/emotes.js';
import { POSE_EMOTE_COUNT_MAX } from '../net/wire.js';

/** How long a held gesture (a kneel, a sit) is told without a body to say when it ends, seconds. */
export const EMOTE_UNBODIED_HOLD = 20;

/**
 * @param {{ rig?: () => any, now?: () => number }} [o] `rig` the player's body (the fpArm singleton), `now` milliseconds
 */
export function createEmoteHost({ rig = () => fpArm, now = () => performance.now() } = {}) {
  let n = 0;
  /** @type {string | null} */
  let name = null;
  let until = 0;
  const specOf = (nm) => (nm && Object.hasOwn(EMOTES, nm) ? EMOTES[/** @type {keyof typeof EMOTES} */ (nm)] : null);
  const host = {
    /** Begin a gesture: on the body, and counted for the pose. False for a name with no gesture. */
    play(nm) {
      const spec = specOf(nm);
      if (!spec) return false;
      n = (n % POSE_EMOTE_COUNT_MAX) + 1;
      name = nm;
      until = now() + 1000 * (spec.hold ? spec.length + EMOTE_UNBODIED_HOLD : spec.length);
      rig()?.emote?.(nm);
      return true;
    },
    /** A chat gesture said: its body plays it, whatever the line's own send answered (`said`, handed back). */
    gesture(nm, said) {
      host.play(nm);
      return said;
    },
    /** The pose's gesture fields: none before the first, the count after, and the code while one plays. `moving` the
     *  pose's move bit - a step ends a whole-body gesture. */
    pose(moving = 0) {
      if (!n) return {};
      const spec = specOf(name);
      if (spec && moving && spec.body) name = null;
      const r = rig();
      const bodied = !!r?.builtFor?.();
      if (name && !(bodied ? r.emoting?.() === name : now() < until)) name = null;
      return name ? { em: emoteCode(name), ec: n } : { ec: n };
    },
  };
  return host;
}

/** The player's one: the world host's chat says a gesture through it and its pose carries it. */
export const playerEmotes = createEmoteHost();
