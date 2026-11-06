// @ts-check
// The life skills' tools in first person: the forge's own frames of each tool (tools/sprite-forge/fptools.py), drawn
// in the hand while its act plays. The Wood-Axe and the Pick-Axe move as the battleaxe and the warhammer they stood in
// for move, frame for frame; the Sickle and the Skinning Knife stand where the tanto's and the dagger's idles stood; the
// Spade, the Basket and the Fishing Rod move as their own acts do. Each state's frames share one canvas, anchored at
// the screen's bottom right as a weapon's frames are. Until a tool's frames land, a tool Daggerfall drew as a weapon
// is drawn as that weapon still.
import { FLY_S } from '../systems/fishAct.js';

/** Where the frames are served from: a folder a tool, `<state>-<frame>.png` in it. */
export const TOOL_FORGE_DIR = 'art/tools/';

/** Each tool's states and their frame counts. */
export const TOOL_FORGE = Object.freeze({
  woodaxe: Object.freeze({ Idle: 1, StrikeDownRight: 5 }),
  pickaxe: Object.freeze({ Idle: 1, StrikeDown: 5 }),
  knife: Object.freeze({ Idle: 1 }),
  sickle: Object.freeze({ Idle: 1 }),
  spade: Object.freeze({ Idle: 1, Dig: 5 }),
  basket: Object.freeze({ Idle: 1, Take: 4 }),
  rod: Object.freeze({ Idle: 1, Wind: 4, Fly: 4, Wait: 2, Tug: 3, Haul: 4 }),
});

/** A tool's frame `k` of `state`, as served. */
export const toolFrameFile = (tool, state, k) => `${TOOL_FORGE_DIR}${tool}/${state}-${k}.png`;

/** Every forged frame, as served. */
export const toolForgeFiles = () =>
  Object.entries(TOOL_FORGE).flatMap(([tool, states]) =>
    Object.entries(states).flatMap(([state, n]) => Array.from({ length: n }, (_, k) => toolFrameFile(tool, state, k))),
  );

const clamp = (k, n) => Math.max(0, Math.min(n - 1, Number.isFinite(k) ? Math.floor(k) : 0));

/** The frame of a tool's state at `share` (0 to 1) through it. */
export const toolFrameAt = (tool, state, share) => clamp(share * (TOOL_FORGE[tool]?.[state] ?? 1), TOOL_FORGE[tool]?.[state] ?? 1);

/** How fast the rod nods while it waits, and how fast it fights the fish on the haul, frames a second. */
export const ROD_WAIT_FPS = 1.2;
export const ROD_HAUL_FPS = 5;

/**
 * The rod in the hand for a fishing act's state (systems/fishAct.js): drawn back as the wind is held, snapped forward
 * as the line flies, nodding while it waits, snatched down at the tug and bowed against the fish on the haul.
 * @param {any} st the act's state
 * @returns {{ tool: string, state: string, frame: number }}
 */
export function rodHand(st) {
  const hand = (state, frame) => ({ tool: 'rod', state, frame });
  switch (st?.phase) {
    case 'wind':
      return hand('Wind', toolFrameAt('rod', 'Wind', st.wind ?? 0));
    case 'fly':
      return hand('Fly', toolFrameAt('rod', 'Fly', (st.t ?? 0) / FLY_S));
    case 'wait':
      return hand('Wait', Math.floor(Math.max(0, (st.waitS ?? 0) - (st.waitLeft ?? 0)) * ROD_WAIT_FPS) % TOOL_FORGE.rod.Wait);
    case 'tug':
      return hand('Tug', toolFrameAt('rod', 'Tug', st.tugS ? 1 - (st.tugLeft ?? 0) / st.tugS : 0));
    case 'haul':
      return hand('Haul', Math.floor((st.haulS ?? 0) * ROD_HAUL_FPS) % TOOL_FORGE.rod.Haul);
    default:
      return hand('Idle', 0);
  }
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

/** Each Basket search's last count of finds and when it last rose. */
const takes = new WeakMap();
/**
 * The Basket in the hand while it searches (systems/herbAct.js `finds`): at rest, and its take played once each time a
 * find goes in. `now` in seconds.
 * @param {any} st @param {number} now
 */
export function basketHand(st, now) {
  if (!st || typeof st !== 'object') return { tool: 'basket', state: 'Idle', frame: 0 };
  let seen = takes.get(st);
  if (!seen) takes.set(st, (seen = { finds: st?.finds ?? 0, at: -Infinity }));
  if ((st?.finds ?? 0) > seen.finds) Object.assign(seen, { finds: st.finds, at: now });
  const k = clipFrame('basket', 'Take', now - seen.at);
  return k == null ? { tool: 'basket', state: 'Idle', frame: 0 } : { tool: 'basket', state: 'Take', frame: k };
}

/** The one clip playing in the first-person view: a tool used with no act to hold it (the Spade's dig). */
let clip = /** @type {{ tool: string, state: string, at: number } | null} */ (null);
const nowS = () => (globalThis.performance?.now?.() ?? Date.now()) / 1000;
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
