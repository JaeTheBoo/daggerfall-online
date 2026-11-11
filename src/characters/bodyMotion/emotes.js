// @ts-check
// THE EMOTES: gestures the third-person body plays through its motion layer - a wave, a bow, a taunt, a shopkeeper
// rubbing their hands. Morrowind's clips hold no gesture, so each emote is our own choreography: a few keyed poses of
// the hands, the trunk, the head, the hips and (for a kneel or a sit) the feet, eased between on the minimum-jerk path
// a reaching hand takes. A hand key is where the wrist goes off its own shoulder in arm lengths, in the chest's frame
// [right, forward, up] - so a long arm and a short one, a male body and a beast, make the same gesture - with the elbow's
// way, and the fingers' and the palm's. The fingers keep the clip's own shape (bodySolve.js). Pure: the motion layer
// (bodyMotion.js) owns the clock and lays the pose on.

import { algebra, clamp01, smooth, RAD } from './bodyKit.js';
import { minJerk, standingSpot } from './gait.js';

const { add, scale, sub, dot, norm, lerp, lerp3, inFrame } = algebra;

/** The eases (seconds): an emote stopped part-way (a blow, a step, a draw) lets go over `stop` (an exponential's time
 *  constant), a whole-body one over `stopBody`, slower, so a kneeling body stands rather than snaps up. */
export const EMOTE_EASE = Object.freeze({ rise: 0.3, fall: 0.35, stop: 0.07, stopBody: 0.14 });

/** A whole-body emote (a bow, a kneel, a dance) ends once the body moves faster than this (metres a second): the legs
 *  are the gait's again. An arm's gesture plays on through a walk. */
export const EMOTE_MOVE = 0.35;

const v3 = (x, y, z) => Object.freeze([x, y, z]);
const dir = (x, y, z) => Object.freeze(norm([x, y, z]));

/**
 * A HAND KEY: the wrist `at` (arm lengths off its shoulder), the elbow's way `pole`, the fingers' way and the palm's
 * (the way the palm faces), each in the chest's frame. Authored for the right hand; `mir` makes the left's.
 * @param {number[]} at @param {number[]} pole @param {number[]} fingers @param {number[]} palm
 */
const hand = (at, pole, fingers, palm) =>
  Object.freeze({ at: v3(at[0], at[1], at[2]), pole: dir(pole[0], pole[1], pole[2]), fingers: dir(fingers[0], fingers[1], fingers[2]), palm: dir(palm[0], palm[1], palm[2]) });
/** The other side's hand: the key reflected across the body's middle. */
const mirV = (v) => v3(-v[0], v[1], v[2]);
const mir = (h) => (h ? Object.freeze({ at: mirV(h.at), pole: mirV(h.pole), fingers: mirV(h.fingers), palm: mirV(h.palm) }) : null);

const CHANNELS = Object.freeze(['R', 'L', 'chest', 'head', 'hip', 'feet']);
const ZERO3 = v3(0, 0, 0);
const HIP0 = Object.freeze({ drop: 0, fwd: 0, side: 0, yaw: 0, roll: 0, pitch: 0 });

/** An emote's spec, its keys made whole: each channel a key leaves out held from the key before (or, before its first
 *  mention, the first key that has it), a hip's or a foot's fields filled the same way.
 *  @param {{ kind: string, hand?: string, body?: boolean, hold?: boolean, loop?: { from: number, to: number, times: number } | null, rise?: number, fall?: number, keys: any[] }} o */
function emote({ kind, hand: hands = 'one', body = false, hold = false, loop = null, rise = EMOTE_EASE.rise, fall = EMOTE_EASE.fall, keys }) {
  const first = {};
  for (const ch of CHANNELS) first[ch] = keys.find((k) => k[ch] !== undefined)?.[ch];
  const whole = [];
  let prev = null;
  for (const k of keys) {
    const out = { t: k.t };
    for (const ch of CHANNELS) {
      const own = k[ch];
      const held = prev ? prev[ch] : (first[ch] ?? null);
      if (ch === 'hip') out.hip = Object.freeze({ ...HIP0, ...(prev ? prev.hip : first.hip), ...(own ?? {}) });
      else if (ch === 'feet') out.feet = own || held ? Object.freeze({ ...(held ?? {}), ...(own ?? {}) }) : null;
      else if (ch === 'chest' || ch === 'head') out[ch] = own ? v3(own[0], own[1], own[2]) : (held ?? ZERO3);
      else out[ch] = own !== undefined ? own : held;
    }
    whole.push(Object.freeze(out));
    prev = out;
  }
  const last = whole[whole.length - 1].t;
  const length = last + (loop ? (loop.to - loop.from) * (loop.times - 1) : 0);
  return Object.freeze({ kind, hand: hands, body, hold, loop: loop ? Object.freeze({ ...loop }) : null, rise, fall, keys: Object.freeze(whole), length });
}

// The hands the gestures share, each a right hand (the free carry's hang, a hand on the heart, on the hip, at the chin).
const HANG = hand([0.08, 0.04, -0.98], [0.1, -1, 0.05], [0, 0.08, -1], [-1, 0, 0]);
const HEART = hand([-0.44, 0.3, -0.36], [0.75, -0.25, -0.6], [-0.95, 0.1, 0.25], [0, -1, 0]);
const HIP = hand([0.16, -0.02, -0.8], [0.95, -0.3, 0.05], [-0.3, 0.55, -0.78], [-1, 0, 0]);
const BACK = hand([-0.36, -0.3, -0.74], [0.6, -0.55, -0.5], [-1, 0, 0.15], [0, -1, 0]);
const CHIN = hand([-0.26, 0.34, 0.12], [0.15, 0.35, -0.92], [-0.25, 0.2, 0.95], [-0.5, -0.85, 0]);

// THE TABLE. Each emote: `kind` (greet, taunt, social, idle, work); `hand` ('one': the right, or the left while the
// right holds a weapon; 'both'; 'none'); `body` (moving ends it); `hold` (the last key holds until the body moves);
// `loop` ({ from, to, times } seconds); `rise`, `fall` (the weight in and out); and `keys` at `t` seconds: `R`, `L`
// (hand keys), `chest` and `head` ([yaw, roll, pitch] degrees, + the left, the right side down, forward; the chest's
// over the hips', the head's over the chest's), `hip` ({ drop, fwd, side } legs; { yaw, roll, pitch } degrees), `feet`
// ({ L, R }: { at } legs off the foot's standing place, `pitch` degrees toes up, `knee` its way). A key leaves out what
// it does not change. Wire order is EMOTE_WIRE's.
export const EMOTES = Object.freeze({
  // ---- greetings ----
  wave: emote({
    kind: 'greet',
    hand: 'one',
    loop: { from: 0.4, to: 0.9, times: 3 },
    keys: [
      { t: 0, R: hand([0.55, 0.22, 0.46], [0.6, -0.1, -0.8], [0.05, 0.1, 1], [0, 1, 0]), chest: [0, -3, 0], head: [4, 5, 0] },
      { t: 0.4, R: hand([0.74, 0.2, 0.36], [0.55, -0.1, -0.83], [0.42, 0.05, 0.9], [0.05, 1, 0]) },
      { t: 0.65, R: hand([0.42, 0.24, 0.5], [0.55, -0.1, -0.83], [-0.32, 0.08, 0.94], [-0.05, 1, 0]) },
      { t: 0.9, R: hand([0.74, 0.2, 0.36], [0.55, -0.1, -0.83], [0.42, 0.05, 0.9], [0.05, 1, 0]) },
      { t: 1.2, R: hand([0.55, 0.22, 0.46], [0.6, -0.1, -0.8], [0.05, 0.1, 1], [0, 1, 0]) },
    ],
  }),
  bow: emote({
    kind: 'greet',
    hand: 'both',
    body: true,
    keys: [
      { t: 0, R: HEART, L: mir(BACK), hip: { pitch: 0 }, chest: [0, 0, 0], head: [0, 0, 0] },
      { t: 0.55, hip: { pitch: 22, fwd: -0.05 }, chest: [0, 0, 24], head: [0, 0, 8] },
      { t: 1.15, hip: { pitch: 22, fwd: -0.05 }, chest: [0, 0, 24], head: [0, 0, 8] },
      { t: 1.75, hip: { pitch: 0, fwd: 0 }, chest: [0, 0, 0], head: [0, 0, 0] },
      { t: 2.0 },
    ],
  }),
  nod: emote({
    kind: 'greet',
    hand: 'none',
    rise: 0.1,
    fall: 0.15,
    keys: [
      { t: 0, head: [0, 0, 0] },
      { t: 0.22, head: [0, 0, 16] },
      { t: 0.42, head: [0, 0, -2] },
      { t: 0.62, head: [0, 0, 12] },
      { t: 0.9, head: [0, 0, 0] },
    ],
  }),
  salute: emote({
    kind: 'greet',
    hand: 'one',
    rise: 0.22,
    keys: [
      { t: 0, R: hand([0.02, 0.3, 0.3], [0.95, 0.1, -0.3], [-0.85, 0.3, 0.45], [0.05, 0.55, -0.83]), chest: [0, 0, -4], head: [0, 0, -4] },
      { t: 1.1 },
      { t: 1.26, R: hand([0.28, 0.42, -0.2], [0.7, -0.3, -0.65], [0.1, 0.9, -0.4], [-0.4, 0, -0.9]) },
      { t: 1.45, R: HANG, chest: [0, 0, -2], head: [0, 0, -2] },
      { t: 1.65 },
    ],
  }),
  greet: emote({
    kind: 'greet',
    hand: 'both',
    keys: [
      { t: 0, R: hand([0.42, 0.5, -0.62], [0.4, -0.6, -0.7], [0.4, 0.8, -0.3], [0, 0.4, 0.92]), L: mir(hand([0.42, 0.5, -0.62], [0.4, -0.6, -0.7], [0.4, 0.8, -0.3], [0, 0.4, 0.92])), chest: [0, 0, 0], head: [0, 0, 0] },
      { t: 0.45, R: hand([0.68, 0.5, -0.44], [0.35, -0.6, -0.72], [0.65, 0.7, 0], [0, 0.35, 0.94]), L: mir(hand([0.68, 0.5, -0.44], [0.35, -0.6, -0.72], [0.65, 0.7, 0], [0, 0.35, 0.94])), chest: [0, 0, -5], head: [0, 0, -4] },
      { t: 1.25 },
      { t: 1.6, R: hand([0.5, 0.4, -0.55], [0.4, -0.6, -0.7], [0.4, 0.7, -0.4], [0, 0.4, 0.92]), L: mir(hand([0.5, 0.4, -0.55], [0.4, -0.6, -0.7], [0.4, 0.7, -0.4], [0, 0.4, 0.92])), chest: [0, 0, 0], head: [0, 0, 0] },
    ],
  }),
  beckon: emote({
    kind: 'greet',
    hand: 'one',
    loop: { from: 0.35, to: 0.95, times: 2 },
    keys: [
      { t: 0, R: hand([0.22, 0.78, -0.28], [0.3, -0.35, -0.88], [0.02, 0.95, 0.3], [0, 0.1, 1]), head: [0, 5, 0] },
      { t: 0.35, R: hand([0.22, 0.78, -0.28], [0.3, -0.35, -0.88], [0.02, 0.95, 0.3], [0, 0.1, 1]) },
      { t: 0.65, R: hand([0.2, 0.45, -0.08], [0.3, -0.35, -0.88], [0, 0.25, 0.97], [0, -0.85, 0.5]) },
      { t: 0.95, R: hand([0.22, 0.78, -0.28], [0.3, -0.35, -0.88], [0.02, 0.95, 0.3], [0, 0.1, 1]) },
      { t: 1.25 },
    ],
  }),
  // ---- taunts ----
  taunt: emote({
    kind: 'taunt',
    hand: 'both',
    loop: { from: 0.3, to: 0.75, times: 3 },
    keys: [
      { t: 0, R: hand([0.36, 0.68, -0.34], [0.35, -0.3, -0.88], [0.15, 0.95, 0.25], [0, 0.1, 1]), L: mir(hand([0.36, 0.68, -0.34], [0.35, -0.3, -0.88], [0.15, 0.95, 0.25], [0, 0.1, 1])), chest: [0, 0, -6], head: [0, 0, -8], hip: { fwd: 0.02 } },
      { t: 0.3 },
      { t: 0.52, R: hand([0.3, 0.42, -0.08], [0.35, -0.3, -0.88], [0.05, 0.3, 0.95], [0, -0.85, 0.5]), L: mir(hand([0.3, 0.42, -0.08], [0.35, -0.3, -0.88], [0.05, 0.3, 0.95], [0, -0.85, 0.5])) },
      { t: 0.75, R: hand([0.36, 0.68, -0.34], [0.35, -0.3, -0.88], [0.15, 0.95, 0.25], [0, 0.1, 1]), L: mir(hand([0.36, 0.68, -0.34], [0.35, -0.3, -0.88], [0.15, 0.95, 0.25], [0, 0.1, 1])) },
      { t: 1.05 },
    ],
  }),
  challenge: emote({
    kind: 'taunt',
    hand: 'one',
    keys: [
      { t: 0, R: hand([-0.24, 0.56, -0.24], [0.85, -0.2, -0.5], [-0.5, 0.25, -0.83], [0, -1, 0]), chest: [0, 0, -2], head: [0, 0, -3] },
      { t: 0.2, R: hand([-0.38, 0.3, -0.3], [0.85, -0.2, -0.5], [-0.5, 0.2, -0.84], [0, -1, 0]), chest: [0, 0, -6] },
      { t: 0.38, R: hand([-0.24, 0.56, -0.24], [0.85, -0.2, -0.5], [-0.5, 0.25, -0.83], [0, -1, 0]), chest: [0, 0, -3] },
      { t: 0.56, R: hand([-0.38, 0.3, -0.3], [0.85, -0.2, -0.5], [-0.5, 0.2, -0.84], [0, -1, 0]), chest: [0, 0, -6] },
      { t: 0.95, R: hand([0.1, 0.96, 0.08], [0.45, -0.2, -0.87], [0, 1, 0.1], [-0.5, 0, -0.86]), chest: [8, 0, -4], head: [-6, 0, -5] },
      { t: 1.8 },
      { t: 2.1, R: HANG, chest: [0, 0, 0], head: [0, 0, 0] },
    ],
  }),
  scoff: emote({
    kind: 'taunt',
    hand: 'one',
    keys: [
      { t: 0, R: hand([-0.08, 0.58, -0.22], [0.6, -0.3, -0.75], [-0.2, 0.9, 0.3], [0, -0.3, -0.95]), head: [0, 0, 0], chest: [0, 0, 0] },
      { t: 0.18, head: [18, -4, -10], chest: [6, 0, -2] },
      { t: 0.38, R: hand([0.6, 0.42, -0.42], [0.55, -0.35, -0.75], [0.8, 0.5, -0.3], [0.3, -0.2, -0.93]) },
      { t: 0.9, head: [24, -4, -12] },
      { t: 1.25, R: HANG, head: [0, 0, 0], chest: [0, 0, 0] },
    ],
  }),
  flex: emote({
    kind: 'taunt',
    hand: 'both',
    loop: { from: 0.5, to: 1.0, times: 2 },
    keys: [
      { t: 0, R: hand([0.44, 0.06, 0.46], [0.75, -0.1, -0.65], [-0.15, 0.1, 1], [-1, 0, 0.1]), L: mir(hand([0.44, 0.06, 0.46], [0.75, -0.1, -0.65], [-0.15, 0.1, 1], [-1, 0, 0.1])), chest: [0, 0, -7], head: [0, 0, -5] },
      { t: 0.5 },
      { t: 0.75, R: hand([0.38, 0.08, 0.52], [0.8, -0.1, -0.6], [-0.3, 0.1, 0.95], [-1, 0, 0.2]), L: mir(hand([0.38, 0.08, 0.52], [0.8, -0.1, -0.6], [-0.3, 0.1, 0.95], [-1, 0, 0.2])), chest: [0, 0, -9] },
      { t: 1.0, R: hand([0.44, 0.06, 0.46], [0.75, -0.1, -0.65], [-0.15, 0.1, 1], [-1, 0, 0.1]), L: mir(hand([0.44, 0.06, 0.46], [0.75, -0.1, -0.65], [-0.15, 0.1, 1], [-1, 0, 0.1])), chest: [0, 0, -7] },
      { t: 1.6 },
    ],
  }),
  shakefist: emote({
    kind: 'taunt',
    hand: 'one',
    loop: { from: 0.3, to: 0.6, times: 3 },
    keys: [
      { t: 0, R: hand([0.22, 0.38, 0.72], [0.6, -0.2, -0.78], [0, 0.35, 0.94], [-0.9, 0.4, 0]), chest: [0, 0, -3], head: [0, 0, -8] },
      { t: 0.3 },
      { t: 0.45, R: hand([0.24, 0.42, 0.6], [0.6, -0.2, -0.78], [0, 0.55, 0.84], [-0.9, 0.4, 0]) },
      { t: 0.6, R: hand([0.22, 0.38, 0.72], [0.6, -0.2, -0.78], [0, 0.35, 0.94], [-0.9, 0.4, 0]) },
      { t: 0.9 },
    ],
  }),
  // ---- social ----
  laugh: emote({
    kind: 'social',
    hand: 'both',
    loop: { from: 0.3, to: 0.66, times: 3 },
    keys: [
      { t: 0, R: hand([-0.12, 0.34, -0.66], [0.85, -0.35, -0.4], [-0.9, 0.25, -0.3], [0, -1, 0]), L: mir(hand([-0.12, 0.34, -0.66], [0.85, -0.35, -0.4], [-0.9, 0.25, -0.3], [0, -1, 0])), chest: [0, 0, -6], head: [0, 0, -14] },
      { t: 0.3 },
      { t: 0.48, chest: [0, 0, -1], head: [0, 0, -8] },
      { t: 0.66, chest: [0, 0, -6], head: [0, 0, -14] },
      { t: 1.2, chest: [0, 0, 14], head: [0, 0, 6] },
      { t: 1.55, chest: [0, 0, 0], head: [0, 0, 0] },
    ],
  }),
  shrug: emote({
    kind: 'social',
    hand: 'both',
    keys: [
      { t: 0, R: HANG, L: mir(HANG), head: [0, 0, 0] },
      { t: 0.32, R: hand([0.44, 0.36, -0.56], [0.3, -0.9, -0.3], [0.5, 0.78, 0.2], [0.1, 0.1, 1]), L: mir(hand([0.44, 0.36, -0.56], [0.3, -0.9, -0.3], [0.5, 0.78, 0.2], [0.1, 0.1, 1])), head: [0, 10, -3] },
      { t: 0.9 },
      { t: 1.25, R: HANG, L: mir(HANG), head: [0, 0, 0] },
    ],
  }),
  clap: emote({
    kind: 'social',
    hand: 'both',
    loop: { from: 0.3, to: 0.62, times: 4 },
    keys: [
      { t: 0, R: hand([-0.06, 0.58, -0.24], [0.8, -0.3, -0.52], [-0.1, 0.85, 0.5], [-1, 0, 0]), L: mir(hand([-0.06, 0.58, -0.24], [0.8, -0.3, -0.52], [-0.1, 0.85, 0.5], [-1, 0, 0])) },
      { t: 0.3 },
      { t: 0.46, R: hand([-0.29, 0.6, -0.24], [0.8, -0.3, -0.52], [-0.15, 0.85, 0.5], [-1, 0, 0]), L: mir(hand([-0.29, 0.6, -0.24], [0.8, -0.3, -0.52], [-0.15, 0.85, 0.5], [-1, 0, 0])) },
      { t: 0.62, R: hand([-0.06, 0.58, -0.24], [0.8, -0.3, -0.52], [-0.1, 0.85, 0.5], [-1, 0, 0]), L: mir(hand([-0.06, 0.58, -0.24], [0.8, -0.3, -0.52], [-0.1, 0.85, 0.5], [-1, 0, 0])) },
      { t: 0.8 },
    ],
  }),
  cheer: emote({
    kind: 'social',
    hand: 'both',
    loop: { from: 0.35, to: 0.85, times: 3 },
    keys: [
      { t: 0, R: hand([0.3, 0.12, 0.92], [0.7, -0.2, -0.68], [0.25, 0.15, 0.96], [-0.7, 0.7, 0]), L: mir(hand([0.3, 0.12, 0.92], [0.7, -0.2, -0.68], [0.25, 0.15, 0.96], [-0.7, 0.7, 0])), chest: [0, 0, -6], head: [0, 0, -12] },
      { t: 0.35 },
      { t: 0.6, R: hand([0.42, 0.08, 0.6], [0.8, -0.2, -0.56], [0.15, 0.1, 0.98], [-0.7, 0.7, 0]), L: mir(hand([0.42, 0.08, 0.6], [0.8, -0.2, -0.56], [0.15, 0.1, 0.98], [-0.7, 0.7, 0])) },
      { t: 0.85, R: hand([0.3, 0.12, 0.92], [0.7, -0.2, -0.68], [0.25, 0.15, 0.96], [-0.7, 0.7, 0]), L: mir(hand([0.3, 0.12, 0.92], [0.7, -0.2, -0.68], [0.25, 0.15, 0.96], [-0.7, 0.7, 0])) },
      { t: 1.1 },
    ],
  }),
  facepalm: emote({
    kind: 'social',
    hand: 'one',
    loop: { from: 0.5, to: 1.3, times: 2 },
    keys: [
      { t: 0, R: hand([-0.24, 0.36, 0.16], [0.3, 0.05, -0.95], [-0.25, -0.05, 0.97], [0, -1, 0]), head: [0, 0, 18], chest: [0, 0, 6] },
      { t: 0.5 },
      { t: 0.9, head: [9, 0, 18] },
      { t: 1.3, head: [-9, 0, 18] },
      { t: 1.6, head: [0, 0, 18] },
    ],
  }),
  point: emote({
    kind: 'social',
    hand: 'one',
    keys: [
      { t: 0, R: hand([0.1, 0.96, 0.12], [0.45, -0.2, -0.87], [0, 1, 0.12], [-0.5, 0, -0.86]), chest: [6, 0, 0], head: [-4, 0, 0] },
      { t: 1.3 },
    ],
  }),
  thank: emote({
    kind: 'social',
    hand: 'one',
    keys: [
      { t: 0, R: HEART, chest: [0, 0, 0], head: [0, 0, 0] },
      { t: 0.45, chest: [0, 0, 9], head: [0, 0, 12] },
      { t: 1.0 },
      { t: 1.35, chest: [0, 0, 0], head: [0, 0, 0] },
    ],
  }),
  cry: emote({
    kind: 'social',
    hand: 'both',
    loop: { from: 0.5, to: 0.9, times: 4 },
    keys: [
      { t: 0, R: hand([-0.22, 0.36, 0.16], [0.45, 0, -0.9], [-0.15, 0, 1], [0, -1, 0]), L: mir(hand([-0.22, 0.36, 0.16], [0.45, 0, -0.9], [-0.15, 0, 1], [0, -1, 0])), chest: [0, 0, 14], head: [0, 0, 22] },
      { t: 0.5 },
      { t: 0.7, chest: [0, 0, 18], head: [0, 0, 26] },
      { t: 0.9, chest: [0, 0, 14], head: [0, 0, 22] },
      { t: 1.2 },
    ],
  }),
  sigh: emote({
    kind: 'social',
    hand: 'none',
    keys: [
      { t: 0, chest: [0, 0, 0], head: [0, 0, 0] },
      { t: 0.55, chest: [0, 0, -5], head: [0, 0, -6] },
      { t: 1.25, chest: [0, 0, 9], head: [0, 0, 16] },
      { t: 1.7 },
      { t: 2.1, chest: [0, 0, 0], head: [0, 0, 0] },
    ],
  }),
  smile: emote({
    kind: 'social',
    hand: 'none',
    keys: [
      { t: 0, head: [0, 0, 0] },
      { t: 0.3, head: [0, 9, 5] },
      { t: 0.75 },
      { t: 1.0, head: [0, 0, 0] },
    ],
  }),
  dance: emote({
    kind: 'social',
    hand: 'both',
    body: true,
    loop: { from: 0.3, to: 1.1, times: 6 },
    keys: [
      { t: 0, R: HANG, L: mir(HANG), hip: { drop: 0, side: 0, roll: 0 }, chest: [0, 0, 0], head: [0, 0, 0] },
      { t: 0.3, R: hand([0.3, 0.3, 0.6], [0.8, -0.2, -0.56], [0.1, 0.2, 0.97], [-0.8, 0.5, 0]), L: mir(hand([0.4, 0.3, -0.62], [0.6, -0.5, -0.6], [0.3, 0.6, -0.7], [-0.5, 0, 0.85])), hip: { drop: 0.05, side: 0.05, roll: -4 }, chest: [8, 4, 0], head: [-6, -5, 0] },
      { t: 0.5, hip: { drop: 0.015 } },
      { t: 0.7, R: hand([0.4, 0.3, -0.62], [0.6, -0.5, -0.6], [0.3, 0.6, -0.7], [-0.5, 0, 0.85]), L: mir(hand([0.3, 0.3, 0.6], [0.8, -0.2, -0.56], [0.1, 0.2, 0.97], [-0.8, 0.5, 0])), hip: { drop: 0.05, side: -0.05, roll: 4 }, chest: [-8, -4, 0], head: [6, 5, 0] },
      { t: 0.9, hip: { drop: 0.015 } },
      { t: 1.1, R: hand([0.3, 0.3, 0.6], [0.8, -0.2, -0.56], [0.1, 0.2, 0.97], [-0.8, 0.5, 0]), L: mir(hand([0.4, 0.3, -0.62], [0.6, -0.5, -0.6], [0.3, 0.6, -0.7], [-0.5, 0, 0.85])), hip: { drop: 0.05, side: 0.05, roll: -4 }, chest: [8, 4, 0], head: [-6, -5, 0] },
      { t: 1.45, R: HANG, L: mir(HANG), hip: { drop: 0, side: 0, roll: 0 }, chest: [0, 0, 0], head: [0, 0, 0] },
    ],
  }),
  kneel: emote({
    kind: 'social',
    hand: 'both',
    body: true,
    hold: true,
    rise: 0.12,
    keys: [
      { t: 0, R: HANG, L: mir(HANG), hip: { drop: 0, fwd: 0 }, feet: { L: { at: [0, 0, 0], pitch: 0 }, R: { at: [0, 0, 0], pitch: 0 } }, chest: [0, 0, 0], head: [0, 0, 0] },
      { t: 0.45, hip: { drop: 0.3, fwd: 0.02 }, feet: { L: { at: [0, 0.3, 0], pitch: 0 }, R: { at: [0, -0.25, 0.05], pitch: -35 } }, chest: [0, 0, 6] },
      { t: 0.9, R: hand([0.1, 0.12, -0.95], [0.2, -1, 0], [0, 0.15, -1], [-1, 0, 0]), L: mir(hand([-0.05, 0.78, -0.55], [0.6, -0.4, -0.7], [0.05, 0.9, -0.42], [0, 0, -1])), hip: { drop: 0.53, fwd: 0, pitch: 0 }, feet: { L: { at: [0, 0.42, 0], pitch: 0 }, R: { at: [0, -0.5, 0.07], pitch: -68 } }, chest: [0, 0, 10], head: [0, 0, 14] },
    ],
  }),
  sit: emote({
    kind: 'social',
    hand: 'both',
    body: true,
    hold: true,
    rise: 0.12,
    keys: [
      { t: 0, R: HANG, L: mir(HANG), hip: { drop: 0, fwd: 0, pitch: 0 }, feet: { L: { at: [0, 0, 0], pitch: 0 }, R: { at: [0, 0, 0], pitch: 0 } }, chest: [0, 0, 0], head: [0, 0, 0] },
      { t: 0.55, hip: { drop: 0.5, fwd: -0.12, pitch: 10 }, feet: { L: { at: [0, 0.1, 0], pitch: 0, knee: [-0.12, 1, 0.4] }, R: { at: [0, 0.1, 0], pitch: 0, knee: [0.12, 1, 0.4] } }, chest: [0, 0, 20] },
      { t: 1.2, R: hand([-0.18, 0.5, -0.4], [0.75, -0.3, -0.6], [-0.7, 0.5, -0.5], [0, -0.5, -0.85]), L: mir(hand([-0.18, 0.5, -0.4], [0.75, -0.3, -0.6], [-0.7, 0.5, -0.5], [0, -0.5, -0.85])), hip: { drop: 0.92, fwd: -0.1, pitch: -14 }, feet: { L: { at: [-0.02, 0.52, 0], pitch: 18, knee: [-0.12, 0.25, 1] }, R: { at: [0.02, 0.5, 0], pitch: 18, knee: [0.12, 0.25, 1] } }, chest: [0, 0, 24], head: [0, 0, -12] },
    ],
  }),
  pray: emote({
    kind: 'social',
    hand: 'both',
    keys: [
      { t: 0, R: hand([-0.3, 0.44, -0.24], [0.8, -0.3, -0.52], [-0.05, 0.3, 0.95], [-1, 0, 0]), L: mir(hand([-0.3, 0.44, -0.24], [0.8, -0.3, -0.52], [-0.05, 0.3, 0.95], [-1, 0, 0])), chest: [0, 0, 4], head: [0, 0, 24] },
      { t: 2.6 },
    ],
  }),
  // ---- idle and work: what the town's people do with their hands ----
  stretch: emote({
    kind: 'idle',
    hand: 'both',
    keys: [
      { t: 0, R: hand([0.12, 0.06, 0.98], [0.6, -0.1, -0.79], [0.05, 0.1, 1], [0, 1, 0.1]), L: mir(hand([0.12, 0.06, 0.98], [0.6, -0.1, -0.79], [0.05, 0.1, 1], [0, 1, 0.1])), chest: [0, 0, -7], head: [0, 0, -14] },
      { t: 1.0 },
      { t: 1.55, R: hand([0.92, 0.12, 0.25], [0.2, -0.9, -0.4], [1, 0.1, 0.2], [0, 1, 0]), L: mir(hand([0.92, 0.12, 0.25], [0.2, -0.9, -0.4], [1, 0.1, 0.2], [0, 1, 0])), chest: [0, 0, -3], head: [0, 0, -4] },
      { t: 2.0, R: HANG, L: mir(HANG), chest: [0, 0, 0], head: [0, 0, 0] },
    ],
  }),
  think: emote({
    kind: 'idle',
    hand: 'both',
    loop: { from: 0.6, to: 1.8, times: 2 },
    keys: [
      { t: 0, R: CHIN, L: mir(hand([-0.58, 0.36, -0.66], [0.6, -0.4, -0.7], [-1, 0.1, 0], [0, 0, 1])), head: [5, 5, 6] },
      { t: 0.6 },
      { t: 1.2, head: [-4, 7, 8] },
      { t: 1.8, head: [5, 5, 6] },
      { t: 2.4 },
    ],
  }),
  crossarms: emote({
    kind: 'idle',
    hand: 'both',
    keys: [
      { t: 0, R: hand([-0.54, 0.3, -0.4], [0.7, -0.4, -0.6], [-1, -0.1, 0.15], [0, -0.2, -0.98]), L: mir(hand([-0.52, 0.24, -0.48], [0.7, -0.4, -0.6], [-1, -0.1, 0.2], [0, 0.2, 0.98])), chest: [0, 0, -2], head: [0, 0, -2] },
      { t: 3.2 },
    ],
  }),
  akimbo: emote({
    kind: 'idle',
    hand: 'both',
    keys: [
      { t: 0, R: HIP, L: mir(HIP), chest: [0, 0, -3], head: [0, 0, -3] },
      { t: 3.0 },
    ],
  }),
  lookaround: emote({
    kind: 'idle',
    hand: 'none',
    keys: [
      { t: 0, head: [0, 0, 0], chest: [0, 0, 0] },
      { t: 0.55, head: [34, 0, -2], chest: [8, 0, 0] },
      { t: 1.15 },
      { t: 1.75, head: [-34, 0, -2], chest: [-8, 0, 0] },
      { t: 2.3 },
      { t: 2.8, head: [0, 0, 0], chest: [0, 0, 0] },
    ],
  }),
  scratch: emote({
    kind: 'idle',
    hand: 'one',
    loop: { from: 0.45, to: 0.8, times: 3 },
    keys: [
      { t: 0, R: hand([-0.14, 0.05, 0.56], [0.9, 0, -0.4], [-0.75, -0.25, 0.6], [-0.3, 0, -0.95]), head: [0, -7, 8] },
      { t: 0.45 },
      { t: 0.62, R: hand([-0.2, 0.02, 0.58], [0.9, 0, -0.4], [-0.75, -0.3, 0.6], [-0.3, 0, -0.95]) },
      { t: 0.8, R: hand([-0.14, 0.05, 0.56], [0.9, 0, -0.4], [-0.75, -0.25, 0.6], [-0.3, 0, -0.95]) },
      { t: 1.0 },
    ],
  }),
  rubhands: emote({
    kind: 'work',
    hand: 'both',
    loop: { from: 0.3, to: 0.7, times: 4 },
    keys: [
      { t: 0, R: hand([-0.26, 0.44, -0.52], [0.8, -0.3, -0.52], [-0.45, 0.8, 0.4], [-0.9, -0.2, 0.3]), L: mir(hand([-0.26, 0.4, -0.52], [0.8, -0.3, -0.52], [-0.45, 0.8, 0.4], [-0.9, -0.2, 0.3])), head: [0, 4, 6], chest: [0, 0, 4] },
      { t: 0.3 },
      { t: 0.5, R: hand([-0.26, 0.38, -0.5], [0.8, -0.3, -0.52], [-0.45, 0.8, 0.4], [-0.9, -0.2, 0.3]), L: mir(hand([-0.26, 0.46, -0.54], [0.8, -0.3, -0.52], [-0.45, 0.8, 0.4], [-0.9, -0.2, 0.3])) },
      { t: 0.7, R: hand([-0.26, 0.44, -0.52], [0.8, -0.3, -0.52], [-0.45, 0.8, 0.4], [-0.9, -0.2, 0.3]), L: mir(hand([-0.26, 0.4, -0.52], [0.8, -0.3, -0.52], [-0.45, 0.8, 0.4], [-0.9, -0.2, 0.3])) },
      { t: 0.95 },
    ],
  }),
  present: emote({
    kind: 'work',
    hand: 'one',
    keys: [
      { t: 0, R: hand([0.02, 0.62, -0.36], [0.5, -0.4, -0.75], [0.3, 0.9, 0.1], [0, 0.2, 0.98]), chest: [0, 0, 3], head: [0, 0, 4] },
      { t: 0.6, R: hand([0.82, 0.42, -0.24], [0.35, -0.6, -0.72], [0.8, 0.55, 0.1], [0, 0.2, 0.98]), chest: [-10, 0, 5], head: [-22, 0, 6] },
      { t: 1.4 },
      { t: 1.8, R: HANG, chest: [0, 0, 0], head: [0, 0, 0] },
    ],
  }),
  wipe: emote({
    kind: 'work',
    hand: 'one',
    loop: { from: 0.4, to: 1.2, times: 3 },
    keys: [
      { t: 0, R: hand([-0.02, 0.62, -0.62], [0.6, -0.4, -0.7], [-0.05, 1, -0.1], [0, 0, -1]), chest: [0, 0, 16], head: [0, 0, 14] },
      { t: 0.4 },
      { t: 0.6, R: hand([0.1, 0.7, -0.6], [0.6, -0.4, -0.7], [0.1, 1, -0.1], [0, 0, -1]) },
      { t: 0.8, R: hand([-0.02, 0.8, -0.56], [0.6, -0.4, -0.7], [-0.05, 1, -0.1], [0, 0, -1]) },
      { t: 1.0, R: hand([-0.14, 0.7, -0.62], [0.6, -0.4, -0.7], [-0.2, 1, -0.1], [0, 0, -1]) },
      { t: 1.2, R: hand([-0.02, 0.62, -0.62], [0.6, -0.4, -0.7], [-0.05, 1, -0.1], [0, 0, -1]) },
      { t: 1.5, R: HANG, chest: [0, 0, 0], head: [0, 0, 0] },
    ],
  }),
  toast: emote({
    kind: 'work',
    hand: 'one',
    keys: [
      { t: 0, R: hand([0.12, 0.62, 0.36], [0.6, -0.2, -0.78], [-0.2, 0.3, 0.93], [-1, 0, 0.1]), head: [0, 0, -4] },
      { t: 0.9 },
      { t: 1.35, R: hand([-0.22, 0.36, 0.2], [0.75, 0.1, -0.65], [-0.5, 0.2, 0.84], [-0.6, -0.8, 0]), head: [0, 0, -16] },
      { t: 1.9 },
      { t: 2.3, R: HANG, head: [0, 0, 0] },
    ],
  }),
  bless: emote({
    kind: 'work',
    hand: 'both',
    keys: [
      { t: 0, R: hand([0.14, 0.62, 0.3], [0.6, -0.3, -0.74], [0, 0.2, 1], [0, 1, 0]), L: mir(hand([-0.3, 0.38, -0.52], [0.8, -0.3, -0.5], [-0.9, 0.4, 0], [0, 0, 1])), head: [0, 0, 6] },
      { t: 0.55 },
      { t: 0.95, R: hand([0.14, 0.64, -0.06], [0.6, -0.3, -0.74], [0, 0.4, 0.92], [0, 1, 0]) },
      { t: 1.3, R: hand([0.14, 0.62, 0.16], [0.6, -0.3, -0.74], [0, 0.3, 0.95], [0, 1, 0]) },
      { t: 1.6, R: hand([-0.1, 0.62, 0.16], [0.6, -0.3, -0.74], [-0.1, 0.3, 0.95], [0, 1, 0]) },
      { t: 1.95, R: hand([0.36, 0.6, 0.16], [0.6, -0.3, -0.74], [0.1, 0.3, 0.95], [0, 1, 0]) },
      { t: 2.3, R: hand([0.14, 0.62, 0.3], [0.6, -0.3, -0.74], [0, 0.2, 1], [0, 1, 0]) },
      { t: 2.6 },
    ],
  }),
  attention: emote({
    kind: 'idle',
    hand: 'both',
    keys: [
      { t: 0, R: hand([0.05, 0, -0.99], [0, -1, 0.05], [0, 0, -1], [-1, 0, 0]), L: mir(hand([0.05, 0, -0.99], [0, -1, 0.05], [0, 0, -1], [-1, 0, 0])), chest: [0, 0, -5], head: [0, 0, -4], hip: { pitch: -2 } },
      { t: 3.2 },
    ],
  }),
  inspect: emote({
    kind: 'work',
    hand: 'both',
    loop: { from: 0.5, to: 1.5, times: 2 },
    keys: [
      { t: 0, R: hand([-0.2, 0.56, 0.06], [0.75, -0.2, -0.63], [-0.5, 0.55, 0.67], [-0.7, -0.3, -0.6]), L: mir(hand([-0.2, 0.56, 0.06], [0.75, -0.2, -0.63], [-0.5, 0.55, 0.67], [-0.7, -0.3, -0.6])), head: [0, 0, 12] },
      { t: 0.5 },
      { t: 1.0, R: hand([-0.18, 0.58, 0.1], [0.75, -0.2, -0.63], [-0.4, 0.6, 0.7], [-0.6, -0.5, -0.6]), head: [0, 8, 12] },
      { t: 1.5, R: hand([-0.2, 0.56, 0.06], [0.75, -0.2, -0.63], [-0.5, 0.55, 0.67], [-0.7, -0.3, -0.6]), head: [0, -6, 12] },
      { t: 1.9, head: [0, 0, 12] },
    ],
  }),
  write: emote({
    kind: 'work',
    hand: 'both',
    loop: { from: 0.4, to: 1.0, times: 3 },
    keys: [
      { t: 0, R: hand([-0.2, 0.5, -0.4], [0.75, -0.25, -0.6], [-0.5, 0.8, -0.3], [0, 0, -1]), L: mir(hand([-0.42, 0.44, -0.46], [0.75, -0.3, -0.6], [-0.3, 0.95, 0], [0, 0, 1])), head: [0, 0, 26], chest: [0, 0, 6] },
      { t: 0.4 },
      { t: 0.7, R: hand([-0.12, 0.5, -0.4], [0.75, -0.25, -0.6], [-0.4, 0.85, -0.3], [0, 0, -1]) },
      { t: 1.0, R: hand([-0.2, 0.5, -0.4], [0.75, -0.25, -0.6], [-0.5, 0.8, -0.3], [0, 0, -1]) },
      { t: 1.3 },
    ],
  }),
});

/** The emotes in wire order: the pose's `em` is an index into this list, plus one. It only ever grows at its end - a
 *  reader on an older build reads a new emote as none. */
export const EMOTE_WIRE = Object.freeze([
  'wave', 'bow', 'nod', 'salute', 'greet', 'beckon',
  'taunt', 'challenge', 'scoff', 'flex', 'shakefist',
  'laugh', 'shrug', 'clap', 'cheer', 'facepalm', 'point', 'thank', 'cry', 'sigh', 'smile', 'dance', 'kneel', 'sit', 'pray',
  'stretch', 'think', 'crossarms', 'akimbo', 'lookaround', 'scratch',
  'rubhands', 'present', 'wipe', 'toast', 'bless', 'attention', 'inspect', 'write',
]);
/** An emote's wire code (0: none), and the emote a code names (null: none, or one this build does not know). */
export const emoteCode = (name) => EMOTE_WIRE.indexOf(name) + 1;
export const emoteOfCode = (code) => (Number.isInteger(code) && code > 0 ? (EMOTE_WIRE[code - 1] ?? null) : null);

// ---- building and sampling --------------------------------------------------------------------------------------

/** The time on the keys at `c` seconds into the emote: the loop's span played its times over, the hold's last key held. */
export function keyTime(spec, c) {
  const L = spec.loop;
  const t = Math.max(0, c);
  if (!L) return Math.min(t, spec.keys[spec.keys.length - 1].t);
  if (t < L.to) return t;
  const span = L.to - L.from,
    extra = span * (L.times - 1);
  if (t < L.to + extra) return L.from + ((t - L.from) % span);
  return Math.min(t - extra, spec.keys[spec.keys.length - 1].t);
}

/** The emote's own weight at `c` seconds in: risen over `rise`, let go over the `fall` before its end (a hold never
 *  falls by itself). */
export function emoteWeight(spec, c) {
  const up = spec.rise > 0 ? smooth(c / spec.rise) : 1;
  if (spec.hold) return up;
  return Math.min(up, spec.fall > 0 ? smooth((spec.length - c) / spec.fall) : c < spec.length ? 1 : 0);
}

const nlerp = (a, b, s) => norm(lerp3(a, b, s));
function lerpHand(a, b, s) {
  if (!a || !b) return a ?? b ?? null;
  return { at: lerp3(a.at, b.at, s), pole: nlerp(a.pole, b.pole, s), fingers: nlerp(a.fingers, b.fingers, s), palm: nlerp(a.palm, b.palm, s) };
}
function lerpFoot(a, b, s) {
  if (!a || !b) return a ?? b ?? null;
  const knee = a.knee && b.knee ? nlerp(a.knee, b.knee, s) : (b.knee ?? a.knee ?? null);
  return { at: lerp3(a.at, b.at, s), pitch: lerp(a.pitch ?? 0, b.pitch ?? 0, s), knee };
}
const mirHand = (h) => (h ? { at: mirV(h.at), pole: mirV(h.pole), fingers: mirV(h.fingers), palm: mirV(h.palm) } : null);
const mirFoot = (f) => (f ? { ...f, at: mirV(f.at), knee: f.knee ? mirV(f.knee) : null } : null);

/**
 * THE POSE at `c` seconds in, on the keys' own clock: each channel between the two keys about it on the minimum-jerk
 * path. `mirror` plays it on the other side (the left hand's wave): the hands and the feet swapped and reflected, every
 * yaw and roll turned the other way. Answers { R, L, chest, head, hip, feet, w }.
 * @param {any} spec @param {number} c @param {{ mirror?: boolean }} [o]
 */
export function emotePose(spec, c, { mirror = false } = {}) {
  const t = keyTime(spec, c);
  const keys = spec.keys;
  let i = 0;
  while (i < keys.length - 2 && keys[i + 1].t <= t) i++;
  const a = keys[i],
    b = keys[Math.min(i + 1, keys.length - 1)];
  const s = b.t > a.t ? minJerk((t - a.t) / (b.t - a.t)) : 1;
  const ang = (p, q) => [lerp(p[0], q[0], s), lerp(p[1], q[1], s), lerp(p[2], q[2], s)];
  const hip = {};
  for (const k of Object.keys(HIP0)) hip[k] = lerp(a.hip[k], b.hip[k], s);
  const feet = a.feet || b.feet ? { L: lerpFoot(a.feet?.L, b.feet?.L, s), R: lerpFoot(a.feet?.R, b.feet?.R, s) } : null;
  const pose = {
    R: lerpHand(a.R, b.R, s),
    L: lerpHand(a.L, b.L, s),
    chest: ang(a.chest, b.chest),
    head: ang(a.head, b.head),
    hip,
    feet,
    w: emoteWeight(spec, c),
  };
  if (!mirror) return pose;
  return {
    R: mirHand(pose.L),
    L: mirHand(pose.R),
    chest: [-pose.chest[0], -pose.chest[1], pose.chest[2]],
    head: [-pose.head[0], -pose.head[1], pose.head[2]],
    hip: { ...hip, side: -hip.side, yaw: -hip.yaw, roll: -hip.roll },
    feet: feet ? { L: mirFoot(feet.R), R: mirFoot(feet.L) } : null,
    w: pose.w,
  };
}

/** The sides an emote's hands take (its keys' own), each 'L' or 'R'. */
export function emoteSides(spec) {
  const k = spec.keys[0];
  return [...(k.R ? ['R'] : []), ...(k.L ? ['L'] : [])];
}

/**
 * THE HANDS the pose asks for on the frame the trunk now stands in (bodySolve.js `arms` ctx: body, frames): each hand key
 * as a climb hand request - the wrist off its own shoulder by its own arm's length, every way in the chest's frame, the
 * palm squared against the fingers. `w` each side's weight. Null for a side the emote leaves to the carry.
 */
export function emoteHands(pose, ctx, w = { L: 1, R: 1 }) {
  const { body, frames } = ctx;
  const out = { L: null, R: null };
  for (const side of /** @type {const} */ (['L', 'R'])) {
    const k = pose[side];
    if (!k) continue;
    const A = body.arms?.[side] ?? body.arm;
    const fingers = norm(inFrame(frames.chest, k.fingers));
    const p = inFrame(frames.chest, k.palm);
    const sq = sub(p, scale(fingers, dot(p, fingers)));
    out[side] = {
      at: add(frames.shoulder[side], scale(inFrame(frames.chest, k.at), A)),
      fingers,
      palm: norm(sq),
      pole: norm(inFrame(frames.chest, k.pole)),
      w: w[side] ?? 1,
    };
  }
  return out;
}

/**
 * THE FEET the pose asks for, in the rig: each off its standing place (gait.js standingSpot) by its legs' shares, the
 * sole pitched (+ toes up) about the ankle, toes ahead - the body stands still for a whole-body emote. Null for a pose
 * that keeps the gait's feet.
 */
export function emoteFeet(pose, body) {
  if (!pose.feet) return null;
  const out = { L: null, R: null };
  for (const side of /** @type {const} */ (['L', 'R'])) {
    const f = pose.feet[side];
    if (!f) continue;
    const spot = standingSpot(side, body);
    const L = body.leg;
    const p = (f.pitch ?? 0) * RAD;
    out[side] = {
      at: [spot.p[0] + f.at[0] * L, spot.p[1] + f.at[1] * L, body.ankle + f.at[2] * L],
      toe: [0, Math.cos(p), Math.sin(p)],
      up: [0, -Math.sin(p), Math.cos(p)],
      ...(f.knee ? { pole: norm(f.knee) } : {}),
      stance: true,
      w: 1,
    };
  }
  return out;
}

/** A foot request `a` (the gait's) taken `k` of the way to `b` (the emote's). */
export function blendFoot(a, b, k) {
  if (!b || !(k > 0)) return a;
  if (!a || k >= 1) return b;
  const pole = b.pole ? (a.pole ? nlerp(a.pole, b.pole, k) : b.pole) : a.pole;
  return { ...a, at: lerp3(a.at, b.at, k), toe: nlerp(a.toe, b.toe, k), up: nlerp(a.up, b.up, k), ...(pole ? { pole } : {}) };
}

/**
 * THE PLAYER: one emote at a time on one body - its clock, its side, its weight, its end. `play` starts one (true) or
 * refuses a name it does not know; `held` starts a hold already in place (a body first seen kneeling). `step` advances
 * it on the motion's word (bodyMotion.js motionWord): a death, a recoil, a climb, a seat, a blow, a draw, the water or the
 * air stops it; so does moving, for a whole-body emote. A stopped emote lets go by its ease, never in a frame.
 */
export function createEmotePlayer() {
  /** @type {null | { name: string, spec: any, clock: number, mirror: boolean, fade: number, stopping: boolean, holdFor: number }} */
  let cur = null;
  return {
    /** @param {string} name @param {{ mirror?: boolean, held?: boolean, hold?: number }} [o] */
    play(name, { mirror = false, held = false, hold = Infinity } = {}) {
      const spec = Object.hasOwn(EMOTES, name) ? EMOTES[/** @type {keyof typeof EMOTES} */ (name)] : null;
      if (!spec) return false;
      cur = { name, spec, clock: held && spec.hold ? spec.length : 0, mirror: !!mirror, fade: 1, stopping: false, holdFor: Math.max(0, Number(hold) || 0) };
      return true;
    },
    stop() {
      if (cur) cur.stopping = true;
    },
    /** @param {number} dt @param {any} word */
    step(dt, word) {
      if (!cur) return 0;
      const d = Math.max(0, dt || 0);
      const w = word ?? {};
      const halt =
        !!w.busy || !!w.blow || !!w.equip || !!w.swimming || !!w.levitating || w.grounded === false ||
        (cur.spec.body && (Number(w.speed) || 0) > EMOTE_MOVE);
      if (halt) cur.stopping = true;
      cur.clock += d;
      if (cur.spec.hold && cur.clock - cur.spec.length > cur.holdFor) cur.stopping = true;
      if (cur.stopping) {
        const tau = cur.spec.body ? EMOTE_EASE.stopBody : EMOTE_EASE.stop;
        cur.fade *= Math.exp(-d / tau);
        if (cur.fade < 0.01) cur = null;
      } else if (!cur.spec.hold && cur.clock >= cur.spec.length) cur = null;
      return cur ? emoteWeight(cur.spec, cur.clock) * cur.fade : 0;
    },
    /** The emote now: its name, spec, side and clock, and its weight - or null. */
    now() {
      return cur ? { name: cur.name, spec: cur.spec, clock: cur.clock, mirror: cur.mirror, w: emoteWeight(cur.spec, cur.clock) * cur.fade, stopping: cur.stopping } : null;
    },
    name: () => (cur && !cur.stopping ? cur.name : null),
    reset() {
      cur = null;
    },
  };
}

/** Whether a one-handed emote should take the left hand: the right holds a weapon (its carry class) and the left is
 *  free of a torch, a shield and a readied spell. */
export function emoteMirrors(spec, { cls = 'free', torch = false, shield = false, spellHand = false } = {}) {
  return spec.hand === 'one' && (cls === 'one' || cls === 'two' || cls === 'wide' || cls === 'spear') && !torch && !shield && !spellHand;
}

/** The weight an arm takes from the emote: as far as the emote's own weight goes, for the sides it uses. */
export const emoteArmWeight = (sides, side, k) => (sides.includes(side) ? clamp01(k) : 0);
