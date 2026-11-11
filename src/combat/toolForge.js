// @ts-check
// The life skills' tools in first person: the forge's own frames of each tool (tools/sprite-forge/fptools.py), drawn
// in the hand while its act plays. The Wood-Axe and the Pick-Axe move as the battleaxe and the warhammer they stood in
// for move, frame for frame; the Sickle and the Skinning Knife stand where the tanto's and the dagger's idles stood; the
// Spade, the Basket and the Fishing Rod move as their own acts do. Each state's frames share one canvas, anchored at
// the screen's bottom right as a weapon's frames are. Until a tool's frames land, a tool Daggerfall drew as a weapon
// is drawn as that weapon still. The gathering hand is the Basket's free hand, reaching for each find.
import { FLY_S } from '../systems/fishAct.js';
import { BASKET_REACH_S } from '../systems/herbAct.js';
import { INSTRUMENT_FRAMES } from '../systems/instruments/instrumentIds.js';

/** Where the frames are served from: a folder a tool, `<state>-<frame>.png` in it. */
export const TOOL_FORGE_DIR = 'art/tools/';

/** Each tool's states and their frame counts. */
export const TOOL_FORGE = Object.freeze({
  woodaxe: Object.freeze({ Idle: 1, StrikeDownRight: 5 }),
  pickaxe: Object.freeze({ Idle: 1, StrikeDown: 5 }),
  knife: Object.freeze({ Idle: 1, Cut: 5 }),
  sickle: Object.freeze({ Idle: 1, Reap: 5 }),
  spade: Object.freeze({ Idle: 1, Dig: 5 }),
  basket: Object.freeze({ Idle: 1, Take: 4 }),
  rod: Object.freeze({ Idle: 1, Wind: 4, Fly: 4, Wait: 2, Tug: 3, Haul: 4 }),
  gather: Object.freeze({ Reach: 5 }),
  ...INSTRUMENT_FRAMES,   // the bard's instruments in both hands (systems/instruments/instrumentPlay.js)
});

/** The tools drawn in the gauntlets worn: the instruments, rendered again in each armour set beside the bare hands. */
export const ARMOURED_TOOLS = Object.freeze(Object.keys(INSTRUMENT_FRAMES));

/** How large a tool's frames stand against the canvas its table gives them: the instruments are drawn smaller than
 *  they were forged, so the Lute no longer spans the screen and the Tambourine no longer fills its height. Every other
 *  tool stands at its forged size. */
export const TOOL_SCALE = Object.freeze({ lute: 0.6, flute: 0.78, recorder: 0.85, tambourine: 0.58 });
/** A tool's scale on the screen, 1 for one that names none. */
export const toolScale = (tool) => TOOL_SCALE[/** @type {keyof typeof TOOL_SCALE} */ (tool)] ?? 1;
/** Where on the 320 x 200 screen's bottom edge a smaller tool shrinks toward, its x: one point for all its states, so it
 *  never jumps as it moves, and on the side an arm leaves the screen, so no sleeve ends in a cut. The Lute's right arm
 *  leaves at the right edge, the Tambourine's left hand at the left; the rest leave by the bottom and shrink toward the
 *  middle. */
export const TOOL_ANCHOR_X = Object.freeze({ lute: 320, tambourine: 0 });
/** A tool's anchor on the screen's bottom edge, the middle for one that names none. */
export const toolAnchorX = (tool) => TOOL_ANCHOR_X[/** @type {keyof typeof TOOL_ANCHOR_X} */ (tool)] ?? 160;

/** A tool's frame `k` of `state`, as served: `set` an armour set's own (`_Daedric`), none the bare hands'. */
export const toolFrameFile = (tool, state, k, set = null) => `${TOOL_FORGE_DIR}${tool}/${state}-${k}${set ? `_${set}` : ''}.png`;

/** A tool's table (tools/sprite-forge/fptools.py): where each state's canvas stands on the 320 x 200 screen, and where
 *  each frame's working point lands. */
export const toolTableFile = (tool) => `${TOOL_FORGE_DIR}${tool}/frames.json`;
/** Every tool's table, as served. */
export const toolTableFiles = () => Object.keys(TOOL_FORGE).map(toolTableFile);

/** Every forged frame, as served: with `set`, the armoured tools' frames in that set. */
export const toolForgeFiles = (set = null) =>
  Object.entries(TOOL_FORGE)
    .filter(([tool]) => !set || ARMOURED_TOOLS.includes(tool))
    .flatMap(([tool, states]) =>
      Object.entries(states).flatMap(([state, n]) => Array.from({ length: n }, (_, k) => toolFrameFile(tool, state, k, set))),
    );

const clamp = (k, n) => Math.max(0, Math.min(n - 1, Number.isFinite(k) ? Math.floor(k) : 0));

/** The frame of a tool's state at `share` (0 to 1) through it. */
export const toolFrameAt = (tool, state, share) => clamp(share * (TOOL_FORGE[tool]?.[state] ?? 1), TOOL_FORGE[tool]?.[state] ?? 1);

/** The Sickle through the steady hand's act (systems/herbAct.js `progress`, 0 to 1), over a patch of `plants`: at rest
 *  until it begins, then each plant in turn hooked round its stems and drawn back toward the hand (`plant`, which). */
export function sickleHandFrame(progress, plants = 1) {
  if (!(progress > 0)) return { state: 'Idle', frame: 0, plant: -1 };
  const n = Math.max(1, plants | 0), at = Math.min(1, progress) * n;
  const plant = Math.min(n - 1, Math.floor(at));
  return { state: 'Reap', frame: toolFrameAt('sickle', 'Reap', at - plant), plant };
}
/** How far through its reap a plant falls: the hook has drawn its stems back to the hand. */
export const REAP_CUT = 0.8;
/** How many of a patch's `plants` the Sickle has cut at `progress`. */
export const plantsCut = (progress, plants) => {
  const n = Math.max(1, plants | 0);
  return Math.max(0, Math.min(n, Math.floor(Math.max(0, progress) * n + (1 - REAP_CUT))));
};
/** The Skinning Knife through the trace (systems/traceAct.js `progress`): at rest until the cut begins (`tracing`), then
 *  slid along the body as the trace passes its points. */
export const knifeHandFrame = (progress, tracing = false) =>
  progress > 0 || tracing ? { state: 'Cut', frame: toolFrameAt('knife', 'Cut', progress) } : { state: 'Idle', frame: 0 };

/** Seconds, the page's own clock. */
const nowS = () => (globalThis.performance?.now?.() ?? Date.now()) / 1000;

/** How fast the rod nods while it waits, and how fast it fights the fish on the haul, frames a second. */
export const ROD_WAIT_FPS = 1.2;
export const ROD_HAUL_FPS = 5;

/**
 * The rod in the hand for a fishing act's state (systems/fishAct.js): drawn back as the wind is held, snapped forward
 * as the line flies, nodding while it waits and twitching at a nibble, snatched down at the bite and bowed against the
 * fish on the haul - the harder the line strains, the harder it bucks.
 * @param {any} state the act's state
 * @returns {{ tool: string, state: string, frame: number }}
 */
export function rodHand(state, cast = null, now = nowS()) {
  const line = floatOf(state, cast, now);
  const hand = (state, frame) => ({ tool: 'rod', state, frame, line });
  switch (state?.phase) {
    case 'wind':
      return hand('Wind', toolFrameAt('rod', 'Wind', state.wind ?? 0));
    case 'fly':
      return hand('Fly', toolFrameAt('rod', 'Fly', (state.t ?? 0) / FLY_S));
    case 'wait':
      if ((state.nibble ?? 0) > 0.3) return hand('Tug', 0);
      return hand('Wait', Math.floor(Math.max(0, (state.waitS ?? 0) - (state.waitLeft ?? 0)) * ROD_WAIT_FPS) % TOOL_FORGE.rod.Wait);
    case 'tug':
      return hand('Tug', toolFrameAt('rod', 'Tug', state.tugS ? 1 - (state.tugLeft ?? 0) / state.tugS : 0));
    case 'haul':
      return hand('Haul', Math.floor((state.buck ?? 0) * ROD_HAUL_FPS) % TOOL_FORGE.rod.Haul);
    default:
      return hand('Idle', 0);
  }
}

// THE FLOAT. The rod's line runs from its tip to a float the game draws in the world: where the cast lands, `throwM`
// ahead along the look, on the water. Metres and seconds.
export const FLOAT = Object.freeze({
  hang: 14,          // design texels the float dangles under the tip before the cast
  arc: 1.6,          // how high the float flies over its throw's middle
  bob: 0.025,        // its bob on the water while it waits, and how often a second
  bobHz: 0.6,
  dip: 0.07,         // how far the tug snatches it under
  reel: 0.7,         // how much of the way in a full haul draws it
  fight: 0.8,        // how far the fish pulls it across, either way
  height: 0.2,       // the float's height: drawn large, as Daggerfall draws a small thing
});

/**
 * Where a cast lands, taken once as the line leaves the rod: `throwM` ahead of the eye along the look's bearing, at the
 * water's height there (`waterY`, else a man's height under the eye). `from` is where the float leaves the rod.
 * @param {{ pos: number[], dir: number[] }} eye @param {number} throwM @param {((p: number[]) => number|null)|null} [waterY]
 */
export function castPoint(eye, throwM, waterY = null) {
  const length = Math.hypot(eye.dir[0], eye.dir[2]) || 1;
  const forwardX = eye.dir[0] / length, forwardZ = eye.dir[2] / length;
  const at = [eye.pos[0] + forwardX * throwM, 0, eye.pos[2] + forwardZ * throwM];
  const y = waterY?.(at);
  at[1] = Number.isFinite(y) ? /** @type {number} */ (y) : eye.pos[1] - 1.7;
  const near = [eye.pos[0] + forwardX * 1.5, at[1], eye.pos[2] + forwardZ * 1.5];
  return {
    at, near, from: [eye.pos[0] + forwardX * 1.2, eye.pos[1] + 0.3, eye.pos[2] + forwardZ * 1.2], side: [forwardZ, 0, -forwardX],
    origin: [eye.pos[0], eye.pos[2]], forward: [forwardX, forwardZ],
  };
}

/** Where a fish on the line is on the water: `deg` off the cast's line (to the right), `metres` from the angler. */
export function fishOnWater(cast, deg, metres) {
  const turn = (deg * Math.PI) / 180, along = Math.cos(turn), aside = Math.sin(turn);
  const [forwardX, forwardZ] = cast.forward ?? [cast.side[2] * -1, cast.side[0]];
  const [originX, originZ] = cast.origin ?? [cast.from[0] - forwardX * 1.2, cast.from[2] - forwardZ * 1.2];
  const dx = forwardX * along + cast.side[0] * aside, dz = forwardZ * along + cast.side[2] * aside;
  return [originX + dx * metres, cast.at[1], originZ + dz * metres];
}

/**
 * The float for a fishing act's state: dangling under the tip while the wind is held (`hang`), flying out in an arc as
 * the line flies, bobbing where it landed while it waits, snatched under at the tug, and drawn in under the water on
 * the haul, the fish pulling it from side to side. `sunk` 0 to 1: how much of it the water hides. Null with no act.
 * @param {any} state @param {ReturnType<typeof castPoint>|null} cast @param {number} now seconds
 */
export function floatOf(state, cast, now) {
  if (!state || state.done || state.cancelled) return null;
  if (state.phase === 'wind' || !cast) return { hang: true, at: null, sunk: 0 };
  const lerp = (a, b, share) => a.map((value, i) => value + (b[i] - value) * share);
  if (state.phase === 'fly') {
    const share = Math.min(1, Math.max(0, (state.t ?? 0) / FLY_S));
    const point = lerp(cast.from, cast.at, share);
    point[1] += FLOAT.arc * Math.sin(Math.PI * share);
    return { hang: false, at: point, sunk: 0 };
  }
  if (state.phase === 'wait') {
    const point = [...cast.at];
    const nibble = Math.max(0, Math.min(1, state.nibble ?? 0));
    point[1] += FLOAT.bob * Math.sin(2 * Math.PI * FLOAT.bobHz * now) - FLOAT.dip * 0.6 * nibble;
    return { hang: false, at: point, sunk: 0.2 + 0.45 * nibble };
  }
  if (state.phase === 'tug') return { hang: false, at: [cast.at[0], cast.at[1] - FLOAT.dip, cast.at[2]], sunk: 0.75 };
  if (state.phase === 'haul') {
    // the fish where it runs on the water, the line drawn in as it tires; a fish reeled in breaks the surface
    if (Number.isFinite(state.lineM) && state.lineM > 0) {
      const at = fishOnWater(cast, state.fishDeg ?? 0, state.lineM);
      return { hang: false, at, sunk: state.fighting ? 1 : 0.6, splash: state.fighting ? state.darting === true : true };
    }
    const point = lerp(cast.at, cast.near, FLOAT.reel * Math.min(1, Math.max(0, state.fill ?? 0)));
    return { hang: false, at: point, sunk: 1 };
  }
  return null;
}

/** A clip played once on a tool, its frames a second: the Basket's take as a find goes in, the Spade's dig. */
export const TOOL_CLIP_FPS = 10;

/**
 * A once-through clip's frame: `at` seconds since it began, or null once it has run out (the tool at rest again).
 * @param {string} tool @param {string} state @param {number} at
 */
export function clipFrame(tool, state, at) {
  const n = TOOL_FORGE[tool]?.[state] ?? 0;
  const k = Math.floor(at * TOOL_CLIP_FPS);
  return at >= 0 && k < n ? k : null;
}

/** The gathering hand over a find (systems/herbAct.js BASKET_REACH_S), its Reach frames and how long each is drawn,
 *  seconds: in from under the screen, open over the find, closed on it, and carried to the Basket's mouth. It lets the
 *  find go there, and sinks away for the rest of the reach while the Basket takes it. */
export const GATHER_REACH = Object.freeze([
  Object.freeze([0, 0.05]),
  Object.freeze([1, 0.06]),
  Object.freeze([2, 0.1]),
  Object.freeze([3, 0.08]),
  Object.freeze([4, 0.13]),
]);

/**
 * The Basket in the hand while it searches (systems/herbAct.js): at rest; and over each find the free hand reaching for
 * it where it lies (`spotAt(i)`, the world place of spot `i`), taking it and laying it in, the Basket's take played as
 * it does. The act's own clock (`reach`) runs it, past the act's end for its last find.
 * @param {any} state @param {(spot: number) => number[]|null} [spotAt]
 */
export function basketHand(state, spotAt = () => null) {
  const rest = { tool: 'basket', state: 'Idle', frame: 0 };
  if (!state || typeof state !== 'object' || !(state.reach > 0)) return rest;
  const untilReach = (Number(state.takeS) || BASKET_REACH_S) - state.reach;
  let at = 0,
    k = 0;
  for (; k < GATHER_REACH.length && untilReach >= at + GATHER_REACH[k][1]; k++) at += GATHER_REACH[k][1];
  const laid = k >= GATHER_REACH.length;   // the find let go into the Basket
  const frame = laid ? GATHER_REACH[GATHER_REACH.length - 1][0] : GATHER_REACH[k][0];
  const home = frame === GATHER_REACH[GATHER_REACH.length - 1][0];
  const free = {
    tool: 'gather',
    state: 'Reach',
    frame,
    ...(home ? { home: true } : { target: { at: spotAt(state.reachSpot) } }),
    sink: laid ? Math.min(1, (untilReach - at) / Math.max(0.01, BASKET_REACH_S - at)) : 0,
  };
  const take = laid ? clipFrame('basket', 'Take', untilReach - at) : null;
  return { ...(take == null ? rest : { tool: 'basket', state: 'Take', frame: take }), free };
}

/** The one clip playing in the first-person view: a tool used with no act to hold it (the Spade's dig). */
let clip = /** @type {{ tool: string, state: string, at: number } | null} */ (null);
/** Play a tool's clip once, from now (foraging/foragingInstall.js: the Spade's Use that digs). */
export function playToolClip(tool, state, now = nowS()) {
  clip = { tool, state, at: now };
}
/** The clip's hand now, or null once it has run out. */
export function toolClipHand(now = nowS()) {
  const k = clip ? clipFrame(clip.tool, clip.state, now - clip.at) : null;
  if (k == null) clip = null;
  return clip && k != null ? { tool: clip.tool, state: clip.state, frame: k } : null;
}
