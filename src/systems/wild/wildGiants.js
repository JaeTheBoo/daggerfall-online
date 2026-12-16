// @ts-check
// THE GREATER GIANTS OF CYRODIIL'S TIERS: two to a tier, each WANDERING. A giant's place is a pure function of the time
// (the relay's clock, as the halls read it) and the tiers' mask, so every client sees it in the same place. Each day it
// keeps a HOME, the lowest of a few free cells of its tier, and walks straight LEGS of WILD_GIANT_LEG_MS between free
// cells within WILD_GIANT_ROAM_PX of it. `free`, the host's ground test, is asked only of the cells a home or a leg
// draws. A giant killed is the hub's word (net/wild/wildLaw.js), down for WILD_GIANT_RESPAWN_MS for everyone.
import { t } from '../textManager.js';
import { WILD_RINGS } from './wildZone.js';
import { maskWorld, ringOfCell, wildInside } from './wildMask.js';
import { noteOwnerMark } from '../foeStrength.js';

/** Daggerfall's Giant (MobileTypes 16): a Greater Giant is one, four times its size in the open country. */
export const WILD_GIANT = 16;
export const WILD_GIANT_SIZE = 4;
/** A Greater Giant stands ten times a giant's health and four times its blows, over its tier's share. */
export const WILD_GIANT_HEALTH_MULT = 10;
export const WILD_GIANT_DAMAGE_MULT = 4;
/** A body's size over its sprite's: a Greater Giant's four, anyone else's one. */
export const wildGiantSize = (entity) => (entity?.wildGiant ? WILD_GIANT_SIZE : 1);
/** A Greater Giant stood by its owner: its flag, its index `g`, and WILD_GIANT_HEALTH_MULT times its health and
 *  WILD_GIANT_DAMAGE_MULT its blows, over what its tier already stood (four times, times the tier's share). A puppet's
 *  are its owner's word (the foe pool's `gg`). */
export function applyGreaterGiant(entity, g) {
  markGreaterGiant(entity, g);
  entity.maxHealth = Math.max(1, Math.round((entity.maxHealth || 1) * WILD_GIANT_HEALTH_MULT));
  entity.health = entity.maxHealth;
  entity.healthMult = (entity.healthMult ?? 1) * WILD_GIANT_HEALTH_MULT;
  const prior = Number.isFinite(entity.damageScale) && entity.damageScale > 0 ? entity.damageScale : 1;
  entity.damageScale = prior * WILD_GIANT_DAMAGE_MULT;
}
/**
 * A puppet its owner's record names a Greater Giant (the foe pool's `gg`): its flag and its index, and its owner's
 * WILD_GIANT_DAMAGE_MULT on its blows, once, as its blows at me are judged on this copy. Its maximum is its owner's
 * word, so the giant's health share is only noted for its strength.
 * @param {any} entity the puppet's entity @param {number} g the giant's index
 */
export function standPuppetGiant(entity, g) {
  markGreaterGiant(entity, g);
  if (entity._ggBlows) return;
  entity._ggBlows = true;
  const prior = Number.isFinite(entity.damageScale) && entity.damageScale > 0 ? entity.damageScale : 1;
  entity.damageScale = prior * WILD_GIANT_DAMAGE_MULT;
  noteOwnerMark(entity, { health: WILD_GIANT_HEALTH_MULT });
}
/** A Greater Giant's name, in the language of the moment. */
export const greaterGiantName = () => t('cyrodiil.giant.name', 'Greater Giant');
/** A body known for a Greater Giant - its owner's stand, or a puppet its owner's record names: its flag, its index and
 *  the name its plate wears (systems/foeTitle.js reads it). */
export function markGreaterGiant(entity, g) {
  entity.wildGiant = true;
  entity.zoneGiant = g;
  entity.wildGiantName = greaterGiantName();
}
/** Its call: at half its health, once a life, GREATER_GIANT_CALL giants of the ordinary kind about it. */
export const GREATER_GIANT_CALL = 10;
export const GREATER_GIANT_CALL_AT = 0.5;

export const WILD_GIANTS_PER_RING = 2;
export const WILD_GIANT_COUNT = WILD_GIANTS_PER_RING * WILD_RINGS;
/** One leg of a giant's walk (real milliseconds). */
export const WILD_GIANT_LEG_MS = 20 * 60_000;
/** How far from its day's home a giant roams (map pixels - a cell at the least). */
export const WILD_GIANT_ROAM_PX = 5;
/** How many cells a home's draw asks the ground of - the lowest free one is the home. */
export const WILD_GIANT_HOME_DRAWS = 8;
/** A killed giant is down this long for everyone. */
export const WILD_GIANT_RESPAWN_MS = 30 * 60_000;
/** A giant is stood in the world (out of its path, onto the ground) once the player is this near its place (metres). */
export const WILD_GIANT_STAND_M = 320;
/**
 * THE GROUND A GIANT IS STOOD ON IS CLEAR OF SOLIDS. The height map alone finds flat ground, and rocks stand on flat
 * ground too, so a giant four times its size would be stood inside one. A spot is refused where any solid of the world
 * collider lies within GIANT_CLEAR_R of the giant's lower body (GIANT_CLEAR_LIFT over its feet) - the collider's own
 * open-space test, as DFU's CreateFoe places a foe freely - or holds it inside. The ground is the height map's and never
 * a solid, so open ground answers clear.
 */
export const GIANT_CLEAR_R = 2.5;
export const GIANT_CLEAR_LIFT = 3;
/** A solid's face within reach of the body (`sphereOverlaps`), or the body inside a solid whose faces are all farther off
 *  (`insideSolid` - a rock scaled up hundreds of times holds a giant with no face near it).
 *  @param {{ sphereOverlaps?: (c: number[], r: number) => boolean, insideSolid?: (p: number[]) => boolean } | null} collider
 *  @param {number} x @param {number} h @param {number} z */
export function giantGroundBlocked(collider, x, h, z) {
  if (!collider) return false;
  const c = [x, h + GIANT_CLEAR_LIFT, z];
  return !!(collider.sphereOverlaps?.(c, GIANT_CLEAR_R) || collider.insideSolid?.(c));
}
const DAY_MS = 24 * 3_600_000;

const mix = (a, b) => {
  let h = (a ^ Math.imul(b + 0x7f4a7c15, 0x9e3779b1)) >>> 0;
  h = Math.imul(h ^ (h >>> 16), 0x85ebca6b) >>> 0;
  h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35) >>> 0;
  return (h ^ (h >>> 16)) >>> 0;
};

/** A giant's tier (1..4) by its index (0..7): two a tier, the outer tier's first. */
export const wildGiantRing = (g) => Math.floor((g | 0) / WILD_GIANTS_PER_RING) + 1;

const _cells = new WeakMap();
/** A giant keeps to open fields: a home is the lowest of the free cells its draw asks (the height map's byte), and a
 *  waypoint one of the LOWER half of the cells about the home - the valleys, never the peaks. The low half is the
 *  home's own ground's, since a province's tier is too wide and too varied to rank as one. */
export const WILD_GIANT_LOW_SHARE = 0.5;
/** Each tier's cells `[{x, y}]` (the mask's grid), and the ground's answers asked so far - read once a mask. */
function cellsOf(mask, free, heightAt = null) {
  let c = _cells.get(mask);
  if (c && c.free === free && c.heightAt === heightAt) return c;
  const box = mask.box ?? { x0: 0, y0: 0, x1: mask.width - 1, y1: mask.height - 1 };
  const all = Array.from({ length: WILD_RINGS + 1 }, () => []);
  for (let y = box.y0; y <= box.y1; y++)
    for (let x = box.x0; x <= box.x1; x++) {
      const r = ringOfCell(mask, x, y);
      if (r) all[r].push({ x, y });
    }
  /** @type {Map<number, boolean>} */
  const asked = new Map();
  const mid = (p) => maskWorld(mask, p.x + 0.5, p.y + 0.5).map(Math.floor);
  const isFree = (p) => {
    const k = p.y * mask.width + p.x;
    let f = asked.get(k);
    if (f === undefined) {
      const [x, y] = mid(p);
      asked.set(k, (f = !!free(x, y)));
    }
    return f;
  };
  const low = (p) => {
    if (!heightAt) return 0;
    const [x, y] = mid(p);
    return heightAt(x, y);
  };
  c = { free, heightAt, all, isFree, low, mid, legs: new Map(), homes: new Map(), mask };
  _cells.set(mask, c);
  return c;
}

/** The giant's home on a day: the lowest free cell of WILD_GIANT_HOME_DRAWS its tier's draw asks (the second of a tier
 *  the farthest of them from the first's). */
function homeOf(c, g, day) {
  const key = `${g}:${day}`;
  let h = c.homes.get(key);
  if (h !== undefined) return h;
  const list = c.all[wildGiantRing(g)];
  const draws = list.length
    ? Array.from(
        { length: WILD_GIANT_HOME_DRAWS },
        (_, k) => list[mix(day * 31 + 7 + k * 101, g) % list.length],
      ).filter(c.isFree)
    : [];
  if (!draws.length) h = null;
  else if (g % WILD_GIANTS_PER_RING === 1 && homeOf(c, g - 1, day)) {
    const first = /** @type {{x:number,y:number}} */ (homeOf(c, g - 1, day)); // apart from its twin: the farthest
    h = draws.reduce((a, b) =>
      Math.hypot(b.x - first.x, b.y - first.y) > Math.hypot(a.x - first.x, a.y - first.y) ? b : a,
    );
  } else h = draws.reduce((a, b) => (c.low(b) < c.low(a) ? b : a));
  c.homes.set(key, h);
  if (c.homes.size > 256) c.homes.delete(c.homes.keys().next().value);
  return h;
}

/** The giant's waypoint at leg `leg` (a free cell of its tier near the day's home). */
function waypointOf(c, g, leg) {
  const key = `${g}:${leg}`;
  let w = c.legs.get(key);
  if (w !== undefined) return w;
  const day = Math.floor((leg * WILD_GIANT_LEG_MS) / DAY_MS);
  const home = homeOf(c, g, day);
  if (!home) {
    c.legs.set(key, null);
    return null;
  }
  // the day's first leg starts at its home; every next waypoint is one the giant can WALK to from the last in a straight
  // line without leaving its tier's ground (a bay in the border is walked round, never across) - none such, it stands
  // where it is for the leg
  const first = Math.floor(((leg - 1) * WILD_GIANT_LEG_MS) / DAY_MS) !== day;
  const prev = first ? null : waypointOf(c, g, leg - 1);
  if (first) w = home;
  else {
    const reach = Math.max(1, Math.ceil(WILD_GIANT_ROAM_PX / (c.mask.cell ?? 1))),
      ring = wildGiantRing(g);
    let near = [];
    for (let y = home.y - reach; y <= home.y + reach; y++)
      for (let x = home.x - reach; x <= home.x + reach; x++)
        if (ringOfCell(c.mask, x, y) === ring && (!prev || lineInside(c.mask, prev, { x, y }))) near.push({ x, y });
    if (c.heightAt && near.length >= 8) {
      // the low half of the ground about the home
      const hs = near.map(c.low).sort((a, b) => a - b),
        cut = hs[Math.floor((hs.length - 1) * WILD_GIANT_LOW_SHARE)];
      near = near.filter((p) => c.low(p) <= cut);
    }
    // the leg's draw, and the next ones round the window until a free cell answers
    const at = near.length ? mix(leg, g * 977 + 13) % near.length : 0;
    w = prev ?? home;
    for (let k = 0; k < near.length; k++) {
      const q = near[(at + k) % near.length];
      if (c.isFree(q)) {
        w = q;
        break;
      }
    }
  }
  c.legs.set(key, w);
  if (c.legs.size > 4096) c.legs.delete(c.legs.keys().next().value);
  return w;
}
/** A giant's place on the world at a point of the cells' grid - a cell's middle its middle pixel's (a hall's own pixel,
 *  wildDungeons.js), the walk between at the grid's scale. */
const giantWorld = (mask, cx, cy) =>
  maskWorld(mask, cx - 0.5, cy - 0.5).map((v) => v + Math.floor((mask.cell ?? 1) / 2) + 0.5);
/** Does a giant at grid point (cx, cy) stand on the ground - its cell the ground's, and the world pixel under it the
 *  ground's own: a cell whose middle is the province's may hold a pixel or two past the province's line. */
const giantIn = (mask, cx, cy) =>
  !!ringOfCell(mask, Math.floor(cx), Math.floor(cy)) && wildInside(mask, ...giantWorld(mask, cx, cy));
/** Does the straight walk from cell `a` to cell `b` (their middles) stay on the ground all the way? */
function lineInside(mask, a, b) {
  const n = Math.max(1, Math.ceil(Math.hypot(b.x - a.x, b.y - a.y) * 4));
  for (let k = 0; k <= n; k++) {
    if (!giantIn(mask, a.x + 0.5 + ((b.x - a.x) * k) / n, a.y + 0.5 + ((b.y - a.y) * k) / n)) return false;
  }
  return true;
}

/**
 * Where every giant walks at `now` (the relay's clock): `[{ g, ring, x, y, heading }]` in map pixels (a pixel's centre
 * +0.5), `heading` its way (radians on the map, 0 east). `dead` a giant down; `heightAt` the height map's byte.
 * @param {{ width:number, height:number, depth:ArrayLike<number>, maxDepth:number, box?:object, ox?:number, oy?:number, cell?:number }} mask
 * @param {(x:number, y:number) => boolean} free @param {number} now @param {(g:number) => boolean} [dead]
 * @param {((x:number, y:number) => number)|null} [heightAt]
 */
export function wildGiantsAt(mask, free, now, dead = () => false, heightAt = null) {
  if (!mask?.depth || !mask.maxDepth) return [];
  const c = cellsOf(mask, free, heightAt);
  const out = [];
  for (let g = 0; g < WILD_GIANT_COUNT; g++) {
    if (dead(g)) continue;
    const t = now + g * 157_000; // each giant's legs out of step with the others'
    const leg = Math.floor(t / WILD_GIANT_LEG_MS);
    const f = (t - leg * WILD_GIANT_LEG_MS) / WILD_GIANT_LEG_MS;
    const a = waypointOf(c, g, leg),
      b = waypointOf(c, g, leg + 1);
    if (!a || !b) continue;
    let cx = a.x + 0.5 + (b.x - a.x) * f,
      cy = a.y + 0.5 + (b.y - a.y) * f;
    // a straight line between two waypoints of its tier that cuts over the ground's edge (a bay in the border) is not
    // walked out there - the giant waits at the nearer waypoint until the line comes back in
    if (!giantIn(mask, cx, cy)) {
      const p = f < 0.5 ? a : b;
      cx = p.x + 0.5;
      cy = p.y + 0.5;
    }
    const [x, y] = giantWorld(mask, cx, cy);
    out.push({ g, ring: wildGiantRing(g), x, y, heading: Math.atan2(b.y - a.y, b.x - a.x) });
  }
  return out;
}
