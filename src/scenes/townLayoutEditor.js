// @ts-check
// THE TOWN LAYOUT EDITOR, IN THE WORLD: a town laid out by hand the way a strategy game lays a base, over the game's own
// world. An RTS camera looks down on the town. The palette's building follows the pointer as a ghost, green where the
// ground takes it and red where it does not, drawn up to the nearest way with its door turned to it. Buildings move,
// turn, copy and go; roads, streets and lanes are drawn on the ground; the square, walls, stalls, well, fields and docks
// are set. Each edit is a new layout (world/gen2/edit/layoutModel.js), stood in the live world as the generator lays it
// (scenes/townLayoutLive.js), so the town under the camera is the game's own. DOM-free: the mount binds the window and
// the panel (scenes/townLayoutMount.js), and the frame draws its lines through the POI editor's pass.
import { lookDir } from './decor/decorTool.js';
import { rayDirFromScreen, worldRectPx } from '../player/tapRay.js';
import { canvasPoint } from '../player/travelPick.js';
import { multiply } from '../world/mat4.js';
import { PREFABS, RAYS, generateBakedTown, townStyleOf, typeOf } from '../world/gen2/settle/settlementGen.js';
import {
  emptyLayout, layoutOfTown, placeBuilding, moveBuildings, turnBuilding, removeBuildings, changeBuilding, copyBuildings, addWay, removeWay,
  moveWayPoint, wayNear, setPlaza, setSwitch, addField, addDock, removeFeature, facingWay, snapToWays, streetSnap, ghostProblems, layoutSpec,
  layoutDocument, rayOf, LAYOUT_WAYS,
} from '../world/gen2/edit/layoutModel.js';
import { nextOrdinal } from '../world/gen2/edit/editLayers.js';
import { TERRAIN_SIZE as PIXEL_M } from '../world/terrain/terrainSampler.js';

/** The camera: its nearest and farthest (m from what it looks at), where it starts, its tilt's bounds and start (rad
 *  down from level), the wheel's step, the keys' pan (the distance a second), Run's factor, the orbit's and the tilt's
 *  rad a pixel, how fast it eases to where it is sent, and the screen's edge that pans it (px). */
export const LAYOUT_EYE = Object.freeze({ near: 12, far: 900, start: 220, pitchLo: 0.3, pitchHi: 1.48, pitch: 0.95, wheel: 1.18, pan: 0.9, fast: 3, orbit: 0.005, tilt: 0.004, ease: 12, edge: 10 });
/** A storey's height for a building's box (m). */
export const STOREY_M = 3.4;
/** The camera's actions (systems/inputActions.js): a rebind reaches the editor. */
export const LAYOUT_EYE_ACTIONS = Object.freeze(['MoveForwards', 'MoveBackwards', 'MoveLeft', 'MoveRight', 'Run']);
/** The tools and their keys. */
export const LAYOUT_TOOLS = Object.freeze({ v: 'select', r: 'road', t: 'street', l: 'lane', f: 'field', k: 'dock', x: 'erase' });
/** The undo history's length; how long the laws wait after an edit before they stand the town again (ms), and the least
 *  time between two standings (a pixel built twice at once is built once). */
export const LAYOUT_TIMING = Object.freeze({ history: 200, settle: 180, between: 700 });
/** The grid a building's centre is drawn to (m), a copy's offset (m), a field's least side (m), a draped line's step (m). */
export const LAYOUT_GRID = Object.freeze({ snap: 0.25, copy: 4, field: 6, drape: 4, lift: 0.35 });
const COLOR = Object.freeze({
  ghostOk: [0.36, 0.9, 0.48, 1], ghostBad: [0.96, 0.32, 0.3, 1], picked: [1, 1, 1, 1], flagged: [0.98, 0.64, 0.25, 1], dropped: [1, 0.36, 0.32, 1],
  way: [1, 1, 1, 0.5], wayNear: [1, 1, 1, 0.95], drawing: [1, 0.86, 0.2, 1], plaza: [0.95, 0.8, 0.45, 0.85], edge: [0.86, 0.3, 0.28, 0.8],
  field: [0.8, 0.92, 0.45, 0.9], dock: [0.6, 0.85, 1, 0.95], box: [1, 1, 1, 0.9],
});
/** @typedef {{
 *   view: () => ({ proj: Float32Array, view: Float32Array, eye: number[], fovY: number, w: number, h: number, rect?: any, canvasRect?: any } | null),
 *   translation: (px: number, py: number, out?: number[]) => number[], surfaceAt: (x: number, z: number) => number,
 *   live: ReturnType<typeof import('./townLayoutLive.js').createTownLayoutLive>,
 *   store: { read: (region: string) => any, write: (region: string, towns: any) => void },
 * }} TownLayoutWorld the frame the world last drew, its ground, the relay that stands a town and the browser's store */
const clamp = (value, lo, hi) => Math.min(hi, Math.max(lo, value));

/** A point a layout holds: two finite numbers. @param {any} point */
const pointOk = (point) => Array.isArray(point) && point.length >= 2 && Number.isFinite(point[0]) && Number.isFinite(point[1]);
/**
 * Whether a layout holds what the editor reads of one (layoutModel.js emptyLayout's shape): its square, and its ways,
 * buildings, docks and fields, each with its points. @param {any} layout
 */
export function layoutShapeOk(layout) {
  if (!layout || typeof layout !== 'object' || !(Number.isFinite(layout.plaza?.r) && layout.plaza.r > 0)) return false;
  if (!['roads', 'buildings', 'docks', 'fields'].every((list) => Array.isArray(layout[list]))) return false;
  return layout.roads.every((way) => Array.isArray(way?.pts) && way.pts.every(pointOk)) && layout.buildings.every((b) => pointOk(b?.at) && (b.dir === undefined || pointOk(b.dir)))
    && layout.docks.every((dock) => pointOk(dock?.at)) && layout.fields.every((field) => pointOk(field?.at));
}

/**
 * @param {TownLayoutWorld & { towns: () => any[], held?: (px: number, py: number) => (string | null), ordinals?: () => number[],
 *   pass?: any, viewport?: () => (ArrayLike<number> | null), actionOf?: (e: any) => (string | null),
 *   onChange?: () => void, onHover?: (why: string[]) => void, gone?: () => boolean, onGone?: () => void, now?: () => number }} deps `towns` the prototype
 *   specs (each with its `region`); `held` the name of a place that holds a pixel; `ordinals` the town ordinals given;
 *   `onHover` the ghost's problems as the pointer moves; the rest the POI editor's own (scenes/poiEditorHost.js)
 */
export function createTownLayoutEditor(deps) {
  const { view, translation, surfaceAt, live, store, pass = null, viewport = () => null, actionOf = () => null, onChange = () => {}, onHover = () => {}, gone = () => false, onGone = () => {} } = deps;
  const now = deps.now ?? (() => globalThis.performance?.now?.() ?? Date.now());
  let on = false;
  const state = {
    spec: /** @type {any} */ (null), history: /** @type {any[]} */ ([]), at: 0, preview: /** @type {any} */ (null),
    tool: 'select', place: /** @type {string|null} */ (null), turn: /** @type {number|null} */ (null), selected: new Set(), drag: /** @type {any} */ (null),
    way: /** @type {number[][]} */ ([]), hover: /** @type {number[]|null} */ (null), newTown: /** @type {any} */ (null), overlays: true,
    town: /** @type {any} */ (null), problems: /** @type {string[]} */ ([]), dropped: /** @type {string[]} */ ([]), why: new Map(), flagged: new Set(), laidMs: 0,
    due: 0, lastStood: -Infinity, note: /** @type {{ key: string, args?: any }|null} */ (null), lastClick: { time: -Infinity, at: [0, 0] },
  };
  /** @type {{ focus: number[], dist: number, yaw: number, pitch: number, aim: { focus: number[], dist: number, yaw: number, pitch: number }, keys: Set<string>, pointer: number[]|null, base: number }} */
  const eye = { focus: [0, 0], dist: LAYOUT_EYE.start, yaw: 0, pitch: LAYOUT_EYE.pitch, aim: { focus: [0, 0], dist: LAYOUT_EYE.start, yaw: 0, pitch: LAYOUT_EYE.pitch }, keys: new Set(), pointer: /** @type {number[]|null} */ (null), base: 0 };
  const layoutNow = () => state.history[state.at];
  const shown = () => state.preview ?? layoutNow();
  const changed = () => { try { onChange(); } catch (e) { console.warn('[layout] panel', e); } };
  const say = (/** @type {string} */ key, args = undefined) => { state.note = { key, args }; changed(); };

  // ── the frame: world points (map pixels, x east and y south) to the scene's and back; heights the drawn ground's
  const origin = () => translation(0, 0, [0, 0, 0]);
  const sceneXZ = (/** @type {number[]} */ at) => { const zero = origin(); return [zero[0] + at[0] * PIXEL_M, zero[2] + (1 - at[1]) * PIXEL_M]; };
  const worldOf = (/** @type {number[]} */ scene) => { const zero = origin(); return [(scene[0] - zero[0]) / PIXEL_M, 1 - (scene[2] - zero[2]) / PIXEL_M]; };
  /** The drawn ground's height at a world point (the scene's), or null where no ground is built. */
  const groundAt = (/** @type {number[]} */ at) => { const flat = sceneXZ(at), height = surfaceAt(flat[0], flat[1]); return Number.isFinite(height) ? height : null; };
  const scenePoint = (/** @type {number[]} */ at, lift = 0, height = null) => { const flat = sceneXZ(at), y = height ?? groundAt(at) ?? eye.base; return [flat[0], y + lift, flat[1]]; };
  /** A world point `along` metres down a world direction (x east, y south). */
  const outFrom = (/** @type {number[]} */ at, /** @type {number[]} */ dir, /** @type {number} */ along) => [at[0] + (dir[0] * along) / PIXEL_M, at[1] + (dir[1] * along) / PIXEL_M];
  const metresBetween = (/** @type {number[]} */ a, /** @type {number[]} */ b) => Math.hypot(a[0] - b[0], a[1] - b[1]) * PIXEL_M;
  /** A point drawn to the editor's grid, metres from the town's centre. */
  const onGrid = (/** @type {number[]} */ at) => {
    const snap = (/** @type {number} */ metres) => Math.round(metres / LAYOUT_GRID.snap) * LAYOUT_GRID.snap;
    return [state.spec.x + snap((at[0] - state.spec.x) * PIXEL_M) / PIXEL_M, state.spec.y + snap((at[1] - state.spec.y) * PIXEL_M) / PIXEL_M];
  };
  /** How near a pick or a snap reaches, map pixels: a share of the camera's distance. */
  const reach = () => Math.max(1.5, eye.dist * 0.018) / PIXEL_M;

  // ── rays
  function rayAt(/** @type {number} */ clientX, /** @type {number} */ clientY) {
    const frame = view();
    if (!frame) return null;
    const [screenX, screenY] = canvasPoint(clientX, clientY, frame.canvasRect);
    const dir = rayDirFromScreen(screenX, screenY, frame.w, frame.h, frame.proj, frame.view, frame.eye, frame.rect ?? null);
    return dir ? { from: [...frame.eye], dir } : null;
  }
  /** Where a ray meets the drawn ground (a march, then halved), as a world point - or null. */
  function groundUnder(/** @type {{ from: number[], dir: number[] }|null} */ ray) {
    if (!ray) return null;
    const { from, dir } = ray, point = (/** @type {number} */ along) => [from[0] + dir[0] * along, from[1] + dir[1] * along, from[2] + dir[2] * along];
    const below = (/** @type {number} */ along) => { const at = point(along), height = surfaceAt(at[0], at[2]); return Number.isFinite(height) && at[1] <= height; };
    let lo = 0, hi = 0;
    for (let along = 1; along < 6000; along += Math.max(1, along * 0.02)) { if (below(along)) { hi = along; break; } lo = along; }
    if (!hi) return null;
    for (let i = 0; i < 24; i++) { const mid = (lo + hi) / 2; if (below(mid)) hi = mid; else lo = mid; }
    return worldOf(point(hi));
  }
  /** The layout's building a ray meets first (its box, footprint by storeys over its ground), or null. */
  function buildingHit(/** @type {{ from: number[], dir: number[] }|null} */ ray) {
    if (!ray) return null;
    let best = null, bestAlong = Infinity;
    for (const b of layoutNow().buildings) {
      const box = boxOf(b);
      if (!box) continue;
      const rel = [ray.from[0] - box.mid[0], ray.from[2] - box.mid[2]], across = [box.dir[1], -box.dir[0]];
      const origin3 = [rel[0] * across[0] + rel[1] * across[1], ray.from[1], rel[0] * box.dir[0] + rel[1] * box.dir[1]];
      const dir3 = [ray.dir[0] * across[0] + ray.dir[2] * across[1], ray.dir[1], ray.dir[0] * box.dir[0] + ray.dir[2] * box.dir[1]];
      const lo3 = [-box.half[0], box.base, -box.half[1]], hi3 = [box.half[0], box.top, box.half[1]];
      let enter = 0, leave = Infinity;
      for (let axis = 0; axis < 3; axis++) {
        if (Math.abs(dir3[axis]) < 1e-9) { if (origin3[axis] < lo3[axis] || origin3[axis] > hi3[axis]) { enter = Infinity; break; } continue; }
        const one = (lo3[axis] - origin3[axis]) / dir3[axis], two = (hi3[axis] - origin3[axis]) / dir3[axis];
        enter = Math.max(enter, Math.min(one, two)); leave = Math.min(leave, Math.max(one, two));
      }
      if (enter <= leave && enter < bestAlong) { bestAlong = enter; best = b; }
    }
    return best;
  }
  /** A world point on the screen (CSS px in the canvas), or null behind the eye. */
  function screenOf(/** @type {number[]} */ at) {
    const frame = view();
    if (!frame) return null;
    const point = scenePoint(at), both = multiply(frame.proj, frame.view), clip = [0, 1, 2, 3].map((row) => both[row] * point[0] + both[4 + row] * point[1] + both[8 + row] * point[2] + both[12 + row]);
    if (!(clip[3] > 0)) return null;
    const rect = worldRectPx(frame.rect ?? null, frame.w, frame.h);
    return [rect.x + ((clip[0] / clip[3] + 1) / 2) * rect.w, rect.y + ((1 - clip[1] / clip[3]) / 2) * rect.h];
  }

  // ── a building's box: its footprint, its storeys, its ground (the stood building's level, else the ground's)
  function boxOf(/** @type {any} */ b) {
    const prefab = PREFABS.find((one) => one.id === b.prefab);
    if (!prefab) return null;
    const stood = state.town?.buildings.find((one) => one.genKey === `built:${b.key}`);
    const base = (groundAt(b.at) ?? eye.base) - 0.5, storeys = stood?.storeys ?? prefab.storeys ?? 1;
    const mid = scenePoint(b.at), dir = [b.dir[0], -b.dir[1]];
    return { mid, dir, half: [prefab.footprint[0] / 2, prefab.footprint[1] / 2], base, top: base + 0.5 + Math.max(1, storeys) * STOREY_M, prefab };
  }
  /** A box's edges, and a door's mark out of its front. */
  function boxLines(/** @type {any} */ box, /** @type {number[]} */ color, out = /** @type {any[]} */ ([])) {
    const across = [box.dir[1], -box.dir[0]], corner = (/** @type {number} */ a, /** @type {number} */ b, /** @type {number} */ y) => [box.mid[0] + across[0] * a * box.half[0] + box.dir[0] * b * box.half[1], y, box.mid[2] + across[1] * a * box.half[0] + box.dir[1] * b * box.half[1]];
    const ring = [[1, 1], [1, -1], [-1, -1], [-1, 1]];
    ring.forEach(([a, b], i) => {
      const [aNext, bNext] = ring[(i + 1) % 4];
      out.push({ a: corner(a, b, box.base), b: corner(aNext, bNext, box.base), color }, { a: corner(a, b, box.top), b: corner(aNext, bNext, box.top), color }, { a: corner(a, b, box.base), b: corner(a, b, box.top), color });
    });
    const door = [box.mid[0] + box.dir[0] * box.half[1], box.base + 1.2, box.mid[2] + box.dir[1] * box.half[1]];
    out.push({ a: door, b: [door[0] + box.dir[0] * 3, door[1], door[2] + box.dir[1] * 3], color });
    return out;
  }
  /** A polyline of world points draped on the drawn ground. */
  function draped(/** @type {number[][]} */ pts, /** @type {number[]} */ color, closed = false, out = /** @type {any[]} */ ([])) {
    const all = closed ? [...pts, pts[0]] : pts;
    for (let i = 1; i < all.length; i++) {
      const steps = Math.max(1, Math.ceil(metresBetween(all[i - 1], all[i]) / LAYOUT_GRID.drape));
      let last = scenePoint(all[i - 1], LAYOUT_GRID.lift);
      for (let k = 1; k <= steps; k++) {
        const at = [all[i - 1][0] + ((all[i][0] - all[i - 1][0]) * k) / steps, all[i - 1][1] + ((all[i][1] - all[i - 1][1]) * k) / steps], next = scenePoint(at, LAYOUT_GRID.lift);
        out.push({ a: last, b: next, color });
        last = next;
      }
    }
    return out;
  }
  /** An oriented rectangle's ring (world centre, a direction, [width, depth] metres), draped. */
  function rectRing(/** @type {number[]} */ at, /** @type {number[]} */ dir, /** @type {number[]} */ size, /** @type {number[]} */ color, out = /** @type {any[]} */ ([])) {
    const across = [-dir[1], dir[0]], corner = (/** @type {number} */ a, /** @type {number} */ b) => outFrom(outFrom(at, across, (a * size[0]) / 2), dir, (b * size[1]) / 2);
    return draped([corner(1, 1), corner(1, -1), corner(-1, -1), corner(-1, 1)], color, true, out);
  }

  // ── the ghost: the palette's building where the pointer is, drawn up to the nearest way unless turned by hand
  /** The ways the laws add to the designer's (a walled town's gateways, its fields' tracks), as the town last stood. */
  let lawWays = { town: null, ways: [] };
  const withLawWays = (/** @type {any} */ layout) => {
    if (lawWays.town !== state.town) lawWays = { town: state.town, ways: (state.town?.roads ?? []).filter((/** @type {any} */ way) => way.from === 'approach' || way.from === 'gateway').map((/** @type {any} */ way) => ({ kind: way.kind, width: way.width, pts: way.pts.map((/** @type {number[]} */ point) => [point[0], point[1]]) })) };
    return lawWays.ways.length ? { ...layout, roads: [...layout.roads, ...lawWays.ways] } : layout;
  };
  function ghostAt(/** @type {number[]} */ at) {
    const prefab = PREFABS.find((one) => one.id === state.place), layout = layoutNow();
    if (!prefab || !state.spec) return null;
    let spot = { at, dir: [...RAYS[state.turn ?? 0]] };
    if (state.turn === null) {
      const setback = Math.max(0.5, townStyleOf(state.spec.style)?.setback ?? 1), snap = streetSnap(state.spec, layout, prefab, at, setback, prefab.footprint[1] / 2 + setback + 6);
      if (snap) spot = snap;
      else { const dir = facingWay(layout, at); if (dir) spot = { at, dir: [...RAYS[rayOf(dir)]] }; }
    }
    const b = { key: '', role: prefab.role, prefab: prefab.id, at: onGrid(spot.at), dir: spot.dir };
    return { b, why: ghostProblems(live.regionOf(state.spec.region)?.bare, state.spec, withLawWays(layout), b) };
  }

  // ── edits, the history and the laws
  function commit(/** @type {any} */ next) {
    state.preview = null;
    if (!next || next === layoutNow()) { changed(); return; }
    state.history = [...state.history.slice(Math.max(0, state.at + 2 - LAYOUT_TIMING.history), state.at + 1), next];
    state.at = state.history.length - 1;
    keep(); standLater();
  }
  function step(/** @type {number} */ by) {
    const at = clamp(state.at + by, 0, state.history.length - 1);
    if (at === state.at) return;
    state.at = at; state.preview = null;
    const keys = new Set(layoutNow().buildings.map((b) => b.key));
    for (const key of [...state.selected]) if (!keys.has(key)) state.selected.delete(key);
    keep(); standLater();
  }
  const standLater = () => { state.due = now() + LAYOUT_TIMING.settle; changed(); };
  /** The layout stood in the world: the laws' town, its problems, the buildings it could not stand and why. */
  function standNow() {
    state.due = 0; state.lastStood = now();
    const layout = layoutNow(), got = live.stand(state.spec, layout);
    if (!got) { say('notInstalled'); return; }
    state.town = got.town; state.problems = got.problems; state.laidMs = got.ms;
    const stood = new Set(got.town.buildings.map((/** @type {any} */ b) => b.genKey));
    state.dropped = layout.buildings.filter((/** @type {any} */ b) => !stood.has(`built:${b.key}`)).map((/** @type {any} */ b) => b.key);
    state.why = new Map(state.dropped.map((key) => [key, ghostProblems(live.regionOf(state.spec.region)?.bare, state.spec, layout, layout.buildings.find((/** @type {any} */ b) => b.key === key))]));
    state.flagged = new Set(state.problems.map(keyOfProblem).filter(Boolean));
    changed();
  }
  /** The layout's key a validator's line names (an unminted building goes by its plot's key, `built:<key>`). */
  const keyOfProblem = (/** @type {string} */ line) => /^built:(\S+) /.exec(line)?.[1] ?? null;
  function keep() {
    const towns = store.read(state.spec.region) ?? {};
    towns[state.spec.id] = { spec: layoutSpec(state.spec, layoutNow()), layout: layoutNow() };
    store.write(state.spec.region, towns);
  }

  // ── towns: the prototypes the world holds, each as laid out where it was, and the new ones laid
  const installed = (/** @type {string} */ region) => !!live.regionOf(region);
  function townsHere() {
    const out = [];
    const regions = [...new Set(deps.towns().map((spec) => spec.region))].filter(installed);
    for (const region of regions) {
      const saved = store.read(region) ?? {};
      for (const spec of deps.towns().filter((one) => one.region === region)) out.push(saved[spec.id]?.spec ?? spec);
      for (const [key, entry] of Object.entries(saved)) if (!out.some((spec) => spec.id === key) && entry?.spec?.region === region) out.push(entry.spec);
    }
    return out;
  }
  /** A town opened: its layout as saved here, else as its bake serves it; the camera over it. */
  function open(/** @type {string|null} */ townId) {
    const towns = townsHere(), spec = towns.find((one) => one.id === townId) ?? towns[0];
    if (!spec) { say('noTown'); return false; }
    const kept = (store.read(spec.region) ?? {})[spec.id], saved = layoutShapeOk(kept?.layout) ? kept : null, served = live.served(spec.region, spec.id);   // a bad layout an older page stored opens its bake
    state.spec = { ...spec, layout: undefined };
    state.selected.clear(); state.preview = null; state.way = []; state.drag = null;
    const layout = saved?.layout ?? (served ? layoutOfTown(served) : layoutOfTown(generateBakedTown(live.regionOf(spec.region).bare, state.spec)));
    state.history = [layout]; state.at = 0;
    state.town = served ?? null; state.problems = []; state.dropped = []; state.flagged = new Set(); state.why = new Map();
    if (saved || !served) standNow();
    frameTown(true);
    say(saved ? 'opened' : 'ready', { name: spec.name });
    return true;
  }
  function frameTown(snap = false) {
    const town = state.town, pts = [...(town?.footprint ?? []), ...layoutNow().buildings.map((/** @type {any} */ b) => b.at)];
    const far = pts.length ? Math.max(40, ...pts.map((point) => metresBetween(point, [state.spec.x, state.spec.y]))) : 120;
    eye.aim = { focus: [state.spec.x, state.spec.y], dist: clamp(far * 2.1, LAYOUT_EYE.near, LAYOUT_EYE.far), yaw: eye.aim.yaw, pitch: LAYOUT_EYE.pitch };
    if (snap) { eye.focus = [...eye.aim.focus]; eye.dist = eye.aim.dist; eye.pitch = eye.aim.pitch; }
  }
  /** A new town founded where the ground was clicked: its square on that pixel's middle, its layout the laws' own. */
  function found(/** @type {number[]} */ at) {
    const asked = state.newTown;
    state.newTown = null;
    const px = Math.floor(at[0]), py = Math.floor(at[1]), region = [...new Set(deps.towns().map((spec) => spec.region))].find((id) => {
      const rect = live.regionOf(id)?.header.rect;
      return rect && px >= rect.x && py >= rect.y && px < rect.x + rect.w && py < rect.y + rect.h;
    });
    if (!region) { say('outsideRegions'); return; }
    const holder = deps.held?.(px, py) ?? townsHere().find((spec) => Math.floor(spec.x) === px && Math.floor(spec.y) === py)?.name ?? null;
    if (holder) { say('held', { name: holder }); return; }
    const ordinal = nextOrdinal([...(deps.ordinals?.() ?? []), ...townsHere().map((spec) => spec.ordinal)]);
    const spec = { region, ordinal, id: `set-ed-${region}-${ordinal}`, name: asked.name || `${ordinal}`, type: asked.type, style: asked.style, x: px + 0.5, y: py + 0.5, seed: deps.towns()[0]?.seed ?? 0 };
    const layout = layoutOfTown(generateBakedTown(live.regionOf(region).bare, spec)), towns = store.read(region) ?? {};
    towns[spec.id] = { spec: layoutSpec(spec, layout), layout };
    store.write(region, towns);
    open(spec.id);
  }

  // ── picking on the ground
  function cornerAt(/** @type {number[]} */ at) {
    for (const [i, way] of layoutNow().roads.entries()) for (const [j, point] of way.pts.entries()) if (Math.hypot(point[0] - at[0], point[1] - at[1]) <= reach()) return { way: i, point: j };
    return null;
  }
  function fieldAt(/** @type {number[]} */ at) {
    return layoutNow().fields.findIndex((/** @type {any} */ field) => {
      const off = [(at[0] - field.at[0]) * PIXEL_M, (at[1] - field.at[1]) * PIXEL_M];
      return Math.abs(-off[0] * field.dir[1] + off[1] * field.dir[0]) <= field.size[0] / 2 && Math.abs(off[0] * field.dir[0] + off[1] * field.dir[1]) <= field.size[1] / 2;
    });
  }
  const dockAt = (/** @type {number[]} */ at) => layoutNow().docks.findIndex((/** @type {any} */ dock) => Math.hypot(dock.at[0] - at[0], dock.at[1] - at[1]) <= reach() * 2);
  /** The way a dock runs out: the ray with the most water along it, else out from the town's centre. */
  function shoreDir(/** @type {number[]} */ at) {
    const bare = live.regionOf(state.spec.region)?.bare;
    let best = -1, bestWet = 0;
    RAYS.forEach((ray, k) => {
      let wet = 0;
      for (const along of [6, 12, 18, 24]) { const point = outFrom(at, ray, along); if (bare?.waterAt(point[0], point[1])) wet++; }
      if (wet > bestWet) { bestWet = wet; best = k; }
    });
    return best >= 0 ? [...RAYS[best]] : [...RAYS[rayOf([at[0] - state.spec.x, at[1] - state.spec.y])]];
  }
  function eraseAt(/** @type {number[]} */ at, /** @type {any} */ ray) {
    const layout = layoutNow(), b = buildingHit(ray);
    if (b) { state.selected.delete(b.key); commit(removeBuildings(layout, [b.key])); return; }
    const way = wayNear(layout, at, reach());
    if (way >= 0) { commit(removeWay(layout, way)); return; }
    const dock = dockAt(at);
    if (dock >= 0) { commit(removeFeature(layout, 'docks', dock)); return; }
    const field = fieldAt(at);
    if (field >= 0) commit(removeFeature(layout, 'fields', field));
  }
  function finishWay() {
    const pts = state.way.filter((point, n) => n === 0 || metresBetween(point, state.way[n - 1]) > 0.5);
    state.way = [];
    commit(addWay(layoutNow(), state.tool, pts));
  }

  // ── the camera's ground axes, scene x and z, and its pan in world units
  const groundFwd = () => [Math.sin(eye.yaw), Math.cos(eye.yaw)];
  const groundRight = () => [Math.cos(eye.yaw), -Math.sin(eye.yaw)];
  /** The aim's focus moved (metres along the camera's right and forward on the ground). */
  function panBy(/** @type {number} */ right, /** @type {number} */ fwd) {
    const side = groundRight(), ahead = groundFwd(), sceneX = side[0] * right + ahead[0] * fwd, sceneZ = side[1] * right + ahead[1] * fwd;
    eye.aim.focus = [eye.aim.focus[0] + sceneX / PIXEL_M, eye.aim.focus[1] - sceneZ / PIXEL_M];
  }
  /** Metres a screen pixel spans at the focus. */
  const metresPerPixel = () => { const frame = view(); return frame ? (2 * eye.dist * Math.tan((frame.fovY || 1) / 2)) / Math.max(1, frame.h) : eye.dist / 600; };

  const api = {
    active: () => on,
    worldGone: () => { if (on && gone()) { onGone(); return true; } return false; },
    collideDrafts: () => true,
    /** Open over a town (its id, or the first the world holds). */
    enter(/** @type {string|null} */ townId = null) {
      if (on) return true;
      if (!open(townId)) return false;
      // every other town laid out here stood too, so the world is the package's
      for (const spec of townsHere()) {
        const saved = (store.read(spec.region) ?? {})[spec.id];
        if (saved && spec.id !== state.spec.id) live.stand(saved.spec, saved.layout);
      }
      on = true;
      changed();
      return true;
    },
    exit() { if (!on) return; on = false; api.letGo(); changed(); },
    letGo() { eye.keys.clear(); state.drag = null; state.preview = null; },

    // ── the frame
    /** The eye this frame (the world's `cam`): eased to its aim, held above what it looks at. @param {number} dt @param {any} cam */
    cameraFrame(dt, cam) {
      if (!on) return;
      const keys = eye.keys, speed = eye.aim.dist * LAYOUT_EYE.pan * (keys.has('Run') ? LAYOUT_EYE.fast : 1) * dt;
      let right = (keys.has('MoveRight') ? 1 : 0) - (keys.has('MoveLeft') ? 1 : 0), fwd = (keys.has('MoveForwards') ? 1 : 0) - (keys.has('MoveBackwards') ? 1 : 0);
      const frame = view();
      if (eye.pointer && frame && !state.drag) {
        const edge = LAYOUT_EYE.edge, [screenX, screenY] = canvasPoint(eye.pointer[0], eye.pointer[1], frame.canvasRect);
        if (screenY <= edge) fwd += 1; else if (screenY >= frame.h - edge) fwd -= 1;
        if (screenX <= edge) right -= 1; else if (screenX >= frame.w - edge) right += 1;
      }
      if (right || fwd) panBy(right * speed, fwd * speed);
      const ease = 1 - Math.exp(-dt * LAYOUT_EYE.ease);
      eye.focus = [eye.focus[0] + (eye.aim.focus[0] - eye.focus[0]) * ease, eye.focus[1] + (eye.aim.focus[1] - eye.focus[1]) * ease];
      eye.dist += (eye.aim.dist - eye.dist) * ease; eye.yaw += (eye.aim.yaw - eye.yaw) * ease; eye.pitch += (eye.aim.pitch - eye.pitch) * ease;
      const ground = groundAt(eye.focus);
      if (ground !== null) eye.base += (ground - eye.base) * (Math.abs(ground - eye.base) > 200 ? 1 : ease);
      const flat = sceneXZ(eye.focus), look = lookDir(eye.yaw, -eye.pitch);
      cam.pos = [flat[0] - look[0] * eye.dist, eye.base - look[1] * eye.dist, flat[1] - look[2] * eye.dist];
      cam.yaw = eye.yaw; cam.pitch = -eye.pitch;
    },
    /** Each frame: the town stood again once the edits settle. */
    frame() {
      if (!on) return;
      if (state.due && now() >= state.due && now() - state.lastStood >= LAYOUT_TIMING.between) standNow();
    },
    /** This frame's lines: in the world the designer's ways, fields, docks, square and the pixel's edge, and the boxes of
     *  what is picked, flagged or not stood; over everything the ghost, the way being drawn and the box being dragged. */
    lineSets() {
      const inWorld = [], onTop = [];
      if (!on || !state.spec || !state.overlays) return { inWorld, onTop };
      const layout = shown(), near = state.hover && (state.tool === 'select' || LAYOUT_WAYS.includes(state.tool)) ? wayNear(layout, state.hover, reach() * 2) : -1;
      layout.roads.forEach((/** @type {any} */ way, /** @type {number} */ i) => draped(way.pts, i === near ? COLOR.wayNear : COLOR.way, false, inWorld));
      for (const field of layout.fields) rectRing(field.at, field.dir, field.size, COLOR.field, inWorld);
      for (const dock of layout.docks) draped([dock.at, outFrom(dock.at, dock.dir, 24)], COLOR.dock, false, inWorld);
      if (layout.plaza.r > 0) draped(RAYS.filter((_, k) => k % 2 === 0).map((ray) => outFrom([state.spec.x, state.spec.y], ray, layout.plaza.r)), COLOR.plaza, true, inWorld);
      const px = Math.floor(state.spec.x), py = Math.floor(state.spec.y);
      draped([[px, py], [px + 1, py], [px + 1, py + 1], [px, py + 1]], COLOR.edge, true, inWorld);
      for (const b of layout.buildings) {
        const moving = state.drag?.kind === 'move' && state.selected.has(b.key), picked = state.selected.has(b.key), dropped = state.dropped.includes(b.key);
        if (!moving && !picked && !dropped && !state.flagged.has(b.key)) continue;
        const box = boxOf(b);
        if (!box) continue;
        if (moving) boxLines(box, ghostProblems(live.regionOf(state.spec.region)?.bare, state.spec, withLawWays(layout), b, [...state.selected]).length ? COLOR.ghostBad : COLOR.ghostOk, onTop);
        else boxLines(box, picked ? COLOR.picked : dropped ? COLOR.dropped : COLOR.flagged, picked ? onTop : inWorld);
      }
      if (state.way.length) draped(state.hover ? [...state.way, snapToWays(layoutNow(), state.hover, reach())] : state.way, COLOR.drawing, false, onTop);
      const ghost = state.tool === 'place' && state.hover ? ghostAt(state.hover) : null;
      if (ghost) { const box = boxOf(ghost.b); if (box) boxLines(box, ghost.why.length ? COLOR.ghostBad : COLOR.ghostOk, onTop); }
      if (state.drag?.kind === 'field' && state.drag.to) {
        const a = state.drag.from, b = state.drag.to;
        draped([a, [b[0], a[1]], b, [a[0], b[1]]], COLOR.field, true, onTop);
      }
      return { inWorld, onTop };
    },
    /** Draw this frame's lines through the pass. Answers whether anything drew. */
    drawLines(/** @type {Float32Array} */ proj, /** @type {Float32Array} */ viewM) {
      if (!on || !pass) return false;
      const { inWorld, onTop } = api.lineSets(), port = viewport(), size = { vw: port ? port[2] : 0, vh: port ? port[3] : 0 };
      const a = pass.draw(proj, viewM, inWorld, { onTop: false, ...size }), b = pass.draw(proj, viewM, onTop, { onTop: true, ...size });
      return a || b;
    },

    // ── the pointer and the keys (scenes/poiEditorHost.js createPoiEditorRouter hands them here)
    pointerDown(/** @type {any} */ e) {
      if (!on) return false;
      const ray = rayAt(e.clientX, e.clientY), at = groundUnder(ray), layout = layoutNow();
      if (e.button === 1 || (e.button === 2 && e.altKey)) { state.drag = { kind: 'orbit', from: [e.clientX, e.clientY] }; return true; }
      if (e.button === 2) { state.drag = { kind: 'pan', from: [e.clientX, e.clientY], moved: false }; return true; }
      if (e.button !== 0 || !at) return true;
      if (state.newTown) { found(at); return true; }
      if (state.tool === 'place') {
        const ghost = ghostAt(at);
        if (ghost && (!ghost.why.length || e.altKey)) commit(placeBuilding(layout, ghost.b));
      } else if (LAYOUT_WAYS.includes(state.tool)) {
        // a second click soon and near the first ends the way (a pointer's press counts no clicks of its own)
        const twice = now() - state.lastClick.time < 350 && Math.hypot(e.clientX - state.lastClick.at[0], e.clientY - state.lastClick.at[1]) < 6;
        state.lastClick = { time: now(), at: [e.clientX, e.clientY] };
        if (twice && state.way.length) finishWay();
        else { state.way.push(snapToWays(layout, at, reach())); changed(); }
      } else if (state.tool === 'field') state.drag = { kind: 'field', from: at, to: at };
      else if (state.tool === 'dock') commit(addDock(layout, onGrid(at), shoreDir(at)));
      else if (state.tool === 'erase') eraseAt(at, ray);
      else {
        const corner = cornerAt(at), b = corner ? null : buildingHit(ray);
        if (corner) state.drag = { kind: 'corner', ...corner };
        else if (b) {
          if (e.shiftKey && state.selected.has(b.key)) { state.selected.delete(b.key); changed(); return true; }
          if (!state.selected.has(b.key)) { if (!e.shiftKey) state.selected.clear(); state.selected.add(b.key); }
          state.drag = { kind: 'move', from: at, moved: false };
        } else {
          if (!e.shiftKey) state.selected.clear();
          state.drag = { kind: 'box', from: [e.clientX, e.clientY], to: [e.clientX, e.clientY] };
        }
        changed();
      }
      return true;
    },
    pointerMove(/** @type {any} */ e) {
      if (!on) return false;
      eye.pointer = [e.clientX, e.clientY];
      const drag = state.drag;
      if (drag?.kind === 'pan' || drag?.kind === 'orbit') {
        const dx = e.clientX - drag.from[0], dy = e.clientY - drag.from[1];
        drag.from = [e.clientX, e.clientY];
        if (drag.kind === 'orbit') { eye.aim.yaw += dx * LAYOUT_EYE.orbit; eye.aim.pitch = clamp(eye.aim.pitch + dy * LAYOUT_EYE.tilt, LAYOUT_EYE.pitchLo, LAYOUT_EYE.pitchHi); }
        else { drag.moved = drag.moved || Math.abs(dx) + Math.abs(dy) > 2; const mpp = metresPerPixel(); panBy(-dx * mpp, (dy * mpp) / Math.max(0.3, Math.sin(eye.pitch))); }
        return true;
      }
      const at = groundUnder(rayAt(e.clientX, e.clientY));
      state.hover = at;
      if (state.tool === 'place') onHover(at ? ghostAt(at)?.why ?? [] : ['outside']);
      if (!drag || !at) return !!drag;
      if (drag.kind === 'move') {
        const off = [0, 1].map((k) => Math.round(((at[k] - drag.from[k]) * PIXEL_M) / LAYOUT_GRID.snap) * LAYOUT_GRID.snap);
        drag.moved = drag.moved || off[0] !== 0 || off[1] !== 0;
        state.preview = moveBuildings(layoutNow(), [...state.selected], off[0] / PIXEL_M, off[1] / PIXEL_M);
      } else if (drag.kind === 'corner') state.preview = moveWayPoint(layoutNow(), drag.way, drag.point, onGrid(at));
      else if (drag.kind === 'field') drag.to = at;
      else if (drag.kind === 'box') drag.to = [e.clientX, e.clientY];
      return true;
    },
    pointerUp(/** @type {any} */ e) {
      const drag = state.drag;
      state.drag = null;
      if (!on || !drag) return false;
      if (drag.kind === 'pan') { if (!drag.moved) api.stop(); return true; }
      if (drag.kind === 'orbit') return true;
      if (drag.kind === 'move' || drag.kind === 'corner') { if (state.preview && (drag.kind === 'corner' || drag.moved)) commit(state.preview); else { state.preview = null; changed(); } return true; }
      if (drag.kind === 'box') {
        const lo = [Math.min(drag.from[0], drag.to[0]), Math.min(drag.from[1], drag.to[1])], hi = [Math.max(drag.from[0], drag.to[0]), Math.max(drag.from[1], drag.to[1])];
        const frame = view(), corner = frame?.canvasRect ? [frame.canvasRect.left ?? 0, frame.canvasRect.top ?? 0] : [0, 0];
        if (hi[0] - lo[0] > 3 || hi[1] - lo[1] > 3) for (const b of layoutNow().buildings) {
          const at = screenOf(b.at);
          if (at && at[0] + corner[0] >= lo[0] && at[0] + corner[0] <= hi[0] && at[1] + corner[1] >= lo[1] && at[1] + corner[1] <= hi[1]) state.selected.add(b.key);
        }
        changed();
        return true;
      }
      if (drag.kind === 'field' && drag.to) {
        const a = drag.from, b = drag.to, size = [Math.round(Math.abs(b[0] - a[0]) * PIXEL_M), Math.round(Math.abs(b[1] - a[1]) * PIXEL_M)];
        if (size[0] >= LAYOUT_GRID.field && size[1] >= LAYOUT_GRID.field) commit(addField(layoutNow(), onGrid([(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]), size, [0, 1]));
      }
      return true;
    },
    wheel(/** @type {any} */ e) {
      if (!on) return false;
      const was = eye.aim.dist, dist = clamp(was * (e.deltaY > 0 ? LAYOUT_EYE.wheel : 1 / LAYOUT_EYE.wheel), LAYOUT_EYE.near, LAYOUT_EYE.far);
      const under = groundUnder(rayAt(e.clientX, e.clientY));
      if (under) { const share = 1 - dist / was; eye.aim.focus = [eye.aim.focus[0] + (under[0] - eye.aim.focus[0]) * share, eye.aim.focus[1] + (under[1] - eye.aim.focus[1]) * share]; }
      eye.aim.dist = dist;
      return true;
    },
    keyDown(/** @type {any} */ e) {
      if (!on) return false;
      const key = String(e.key ?? '').toLowerCase(), layout = layoutNow(), keys = [...state.selected];
      if (e.ctrlKey || e.metaKey) {
        if (key === 'z') step(e.shiftKey ? 1 : -1);
        else if (key === 'y') step(1);
        else if (key === 'a') { layout.buildings.forEach((/** @type {any} */ b) => state.selected.add(b.key)); changed(); }
        else if (key === 'd' && keys.length) { const got = copyBuildings(layout, keys, LAYOUT_GRID.copy / PIXEL_M, LAYOUT_GRID.copy / PIXEL_M); state.selected = new Set(got.keys); commit(got.layout); }
        else return false;
        return true;
      }
      if (key.startsWith('arrow') && keys.length) {
        const by = (e.shiftKey ? 2 : 0.5) / PIXEL_M, ahead = groundFwd(), side = groundRight();
        const move = { arrowleft: [-side[0], side[1]], arrowright: [side[0], -side[1]], arrowup: [ahead[0], -ahead[1]], arrowdown: [-ahead[0], ahead[1]] }[key];
        commit(moveBuildings(layout, keys, move[0] * by, move[1] * by));
        return true;
      }
      const action = actionOf(e);
      if (action && LAYOUT_EYE_ACTIONS.includes(action) && !(action === 'Run' && key !== 'shift')) { eye.keys.add(action); return true; }
      if (key === 'escape') api.stop();
      else if (key === 'home') frameTown();
      else if (key === 'enter' && LAYOUT_WAYS.includes(state.tool)) finishWay();
      else if (key === 'z' || key === 'c') eye.aim.yaw += (key === 'z' ? -1 : 1) * (Math.PI / 4);
      else if (key === 'o') { state.overlays = !state.overlays; changed(); }
      else if (key === 'q' || key === 'e') {
        const turn = (key === 'q' ? -1 : 1) * (e.shiftKey ? 12 : 1);
        if (state.tool === 'place') { const ghost = state.hover ? ghostAt(state.hover) : null; state.turn = (((rayOf(ghost?.b.dir ?? RAYS[state.turn ?? 0]) + turn) % 48) + 48) % 48; }
        else if (keys.length) commit(keys.reduce((next, one) => turnBuilding(next, one, turn), layout));
      } else if (key === 'delete' || key === 'backspace') {
        if (state.way.length) { state.way.pop(); changed(); } else if (keys.length) { state.selected.clear(); commit(removeBuildings(layout, keys)); }
      } else if (LAYOUT_TOOLS[key]) api.setTool(LAYOUT_TOOLS[key]);
      else return false;
      return true;
    },
    keyUp(/** @type {any} */ e) {
      const action = actionOf(e);
      if (action && eye.keys.has(action)) { eye.keys.delete(action); return true; }
      if (String(e.key ?? '').toLowerCase() === 'shift') eye.keys.delete('Run');
      return false;
    },

    // ── what the panel asks and sets
    setTool(/** @type {string} */ tool) {
      if (tool !== 'place') state.place = null;
      state.tool = tool; state.way = []; state.newTown = null;
      changed();
    },
    pick(/** @type {string|null} */ prefabId) { state.place = state.place === prefabId ? null : prefabId; state.turn = null; api.setTool(state.place ? 'place' : 'select'); },
    stop() { state.way = []; state.drag = null; state.preview = null; state.turn = null; state.newTown = null; api.setTool('select'); },
    undo: () => step(-1),
    redo: () => step(1),
    setPlaza: (/** @type {number} */ radius) => commit(setPlaza(layoutNow(), radius)),
    setSwitch: (/** @type {'walls'|'stalls'|'well'} */ name, /** @type {boolean} */ value) => commit(setSwitch(layoutNow(), name, value)),
    /** The picked buildings changed: a role, a prefab (its own role with it, but a house's), a yard. @param {any} patch */
    changePicked(patch) {
      const prefab = patch.prefab ? PREFABS.find((one) => one.id === patch.prefab) : null;
      commit(layoutNow().buildings.filter((/** @type {any} */ b) => state.selected.has(b.key)).reduce((/** @type {any} */ next, /** @type {any} */ b) => changeBuilding(next, b.key, prefab ? { prefab: prefab.id, role: prefab.role === 'house' ? b.role : prefab.role } : patch), layoutNow()));
    },
    /** Selected one building by its key, the camera sent to it. @param {string} key */
    focusOn(key) {
      const b = layoutNow().buildings.find((/** @type {any} */ one) => one.key === key);
      if (!b) return;
      state.selected = new Set([key]); eye.aim.focus = [...b.at]; eye.aim.dist = clamp(Math.min(eye.aim.dist, 90), LAYOUT_EYE.near, LAYOUT_EYE.far);
      changed();
    },
    /** The town's own name, type and style changed, kept with its layout. @param {{ name?: string, type?: string, style?: string }} patch */
    respec(patch) {
      state.spec = { ...state.spec, ...Object.fromEntries(Object.entries(patch).filter(([, value]) => value)) };
      keep(); standLater();
    },
    open: (/** @type {string} */ townId) => open(townId),
    /** The next click on the ground founds a town there. @param {{ name: string, type: string, style: string }} asked */
    beginNewTown(asked) { api.setTool('select'); state.newTown = asked; say('pickTown'); },
    /** The town as the generator lays it of itself; a prototype put back as its bake serves it. */
    fromGenerator() {
      const prototype = deps.towns().find((spec) => spec.id === state.spec.id);
      if (prototype && prototype.type === state.spec.type && prototype.style === state.spec.style) {
        const towns = store.read(state.spec.region) ?? {};
        delete towns[state.spec.id];
        store.write(state.spec.region, towns);
        live.restore(state.spec.region, state.spec.id);
        open(state.spec.id);
        return;
      }
      commit(layoutOfTown(generateBakedTown(live.regionOf(state.spec.region).bare, { ...state.spec, layout: undefined })));
    },
    clear() { const layout = layoutNow(); state.selected.clear(); commit({ ...emptyLayout(layout.plaza.r), walls: layout.walls, stalls: layout.stalls, well: layout.well }); },
    /** The open town's layout file. */
    layoutFile: () => ({ region: state.spec.region, spec: layoutSpec(state.spec, layoutNow()) }),
    /** Every town of the open town's region laid out here, as one World Editor document (its package's body). */
    regionDocument() {
      const saved = store.read(state.spec.region) ?? {}, specs = Object.values(saved).map((/** @type {any} */ entry) => layoutSpec(entry.spec, entry.layout));
      return layoutDocument(state.spec.region, live.basePrint(state.spec.region) ?? '', specs);
    },
    /** The print of a region's bake as served (a package's base), or null. @param {string} region */
    basePrint: (region) => live.basePrint(region),
    /** Layouts taken in (a layout file's spec, or a package's): kept, and the first opened. @param {any[]} specs */
    takeIn(specs) {
      const laid = specs.filter((spec) => layoutShapeOk(spec?.layout) && typeof spec.id === 'string' && installed(spec.region));   // checked before stored: a file the editor cannot open never reaches the store
      if (!laid.length) { say('refused'); return false; }
      for (const spec of laid) { const towns = store.read(spec.region) ?? {}; towns[spec.id] = { spec, layout: spec.layout }; store.write(spec.region, towns); }
      open(laid[0].id);
      return true;
    },
    /** What the panel shows. */
    snapshot() {
      const town = state.town, features = town?.features ?? [], count = (/** @type {string} */ kind) => features.filter((/** @type {any} */ one) => one.kind === kind).length;
      const services = (typeOf(state.spec?.type)?.services ?? []).map((/** @type {string} */ service) => {
        const role = service === 'store' ? 'shop' : service;
        return { service, have: service === 'well' ? count('well') > 0 : (town?.buildings ?? []).some((/** @type {any} */ b) => b.role === role) };
      });
      const picked = state.spec ? layoutNow().buildings.filter((/** @type {any} */ b) => state.selected.has(b.key)) : [];
      const ghost = state.tool === 'place' && state.hover ? ghostAt(state.hover) : null;
      return {
        on, spec: state.spec, towns: townsHere(), layout: state.spec ? layoutNow() : null, tool: state.tool, place: state.place, picked, overlays: state.overlays,
        counts: {
          buildings: town?.buildings.length ?? 0, dropped: state.dropped.length, stairs: count('stairs'), pads: (town?.terrainOps ?? []).filter((/** @type {any} */ terrainOp) => terrainOp.kind === 'pad').length,
          yards: count('yard'), paths: count('path'), walls: count('wall'), gates: count('gate'), fields: count('field'), docks: count('dock'), ms: Math.round(state.laidMs),
        },
        services, problems: state.problems.map((line) => ({ line, key: keyOfProblem(line) })),
        dropped: state.dropped.map((key) => ({ key, prefab: layoutNow().buildings.find((/** @type {any} */ b) => b.key === key)?.prefab ?? key, why: state.why.get(key) ?? [] })),
        ghostWhy: ghost?.why ?? [], pending: state.due > 0, note: state.note, newTown: !!state.newTown, drawing: state.way.length > 0,
        canUndo: state.at > 0, canRedo: state.at < state.history.length - 1,
      };
    },
    /** The camera's state (tests, a probe). */
    get eye() { return { focus: [...eye.focus], dist: eye.dist, yaw: eye.yaw, pitch: eye.pitch, aim: { ...eye.aim, focus: [...eye.aim.focus] } }; },
    /** A probe's hand: the layout edited as a click would (the model's edit applied to the open layout). @param {(layout: any) => any} edit */
    edit(edit) { commit(edit(layoutNow())); },
    /** The town stood now, not after the edits settle (a probe's, a test's). */
    standNow: () => standNow(),
  };
  return api;
}
