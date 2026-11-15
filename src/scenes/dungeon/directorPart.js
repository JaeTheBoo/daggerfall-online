// The director part of the dungeon engine: drives the dungeon's own foes by their motors' doors. A fight's noise sends
// the foes it reaches walking to look; a few foes walk their rounds near the player; a foe that sees the player brings
// its kin. Every walk it starts it also ends: on arrival, on a blow, on sight of the player, or when it has gone on too
// long - and the foe's own senses take it from there. It runs only where this machine runs the foes (the room's host,
// or offline), and it holds a due respawn while a player could watch it.
import { getPref } from '../../systems/uiPrefs.js';
import { canSeeTarget } from '../../characters/enemy/enemyMotor.js';
import { enemyCareerIndex } from '../../characters/enemy/enemyBasics.js';
import { enemyEntityGroup } from '../../combat/enemyGroups.js';
import { findPath } from '../../ai/nav/navmesh.js';
import {
  DIRECTOR_PREF,
  KIN_M,
  PATROL_PACE,
  PATROL_AWAKE_M,
  WAKE_WALK_S,
  patrolRoutes,
  noiseReaches,
  respawnWatched,
} from '../../systems/dungeon/directorLaw.js';

/** A walk ends once the foe can see the player this near (m), or the player stands this near in the open (m): the
 *  foe's own senses decide from there. */
const MEETS_M = 15;
const NEAR_M = 6;
/** At most this many noises are followed a frame, and one place is not heard twice inside this long (s). */
const NOISES_MAX = 2;
const NOISE_QUIET_S = 3;

/** The engine part, or null where the dungeon has no foes to direct. */
export function directorPart(engine) {
  const { api, blocks } = engine.ctx;   // `peers` (read at the respawn) the room's other players' feet
  if (!api?.foes) return null;
  const on = () => getPref(DIRECTOR_PREF) !== false;   // a rule the room agrees on: its switch alone, never this screen's skin
  const runsFoes = () => api.isAuthority?.() !== false;
  const collider = () => api.collider;
  let routes = null,
    clock = 0,
    lastFeet = null;
  const walks = new Map(); // foe -> { kind: 'wake' | 'patrol', t, leg, route }
  const seen = new WeakMap(); // foe -> { health, dead, detected }
  const heard = []; // [x, y, z, t] recent noises

  const typeOf = (f) => f.retypedTo ?? f.mobileType ?? f.src?.mobileType;
  const groupOf = (f) => enemyEntityGroup(enemyCareerIndex(typeOf(f)));
  /** A foe this part may move: alive, its motor this machine's, of the layout or the room, and nobody else's walk. */
  const mine = (f) =>
    !!f?.ai && !f.dead && !api.isPuppetFoe?.(f) && !f.src?.allied && f.src?.reaction !== 'passive' && !f.questBehaviour && !f._delve
    && !f.entity?.revenant && f.src?.arenaChained == null && !f.src?.heartGuardian;
  /** Idle: hunting nothing, and no walk of anyone's under way. */
  const idle = (f) => !f.ai.detected && !(f.ai.giveUpTimer > 0) && !f.ai.walkGoal;
  const walk = (f, to, kind, pace, extra = {}) => {
    f.ai.walkTo(to, { pace });
    walks.set(f, { kind, t: clock, leg: 0, ...extra });
  };
  const end = (f) => {
    if (walks.get(f) && f.ai?.walkGoal) f.ai.walkGoal = null;
    walks.delete(f);
  };
  const sight = (f, feet) => {
    const d = Math.hypot(f.ai.feet[0] - feet[0], f.ai.feet[2] - feet[2]);
    if (d <= NEAR_M && Math.abs(f.ai.feet[1] - feet[1]) < 3 && openAir(f.ai.feet, feet)) return true;
    return d <= MEETS_M && !!canSeeTarget(collider(), f.ai.feet, f.ai.yaw, f.ai.height, feet);
  };
  const pathTo = () => {
    const chf = api.navMesh?.() ?? null;
    return chf ? (a, b) => findPath(chf, a, b) : null;
  };
  const openAir = (a, b) => {
    const from = [a[0], a[1] + 1, a[2]];
    const d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    const len = Math.hypot(...d);
    return !(len > 0) || !(collider()?.raycast?.(from, d.map((v) => v / len), len, { only: ['dungeon'] }) < len - 0.2);
  };

  /** A noise at `at`: the idle foes it reaches walk there to look. */
  function hear(at, by) {
    if (heard.some((h) => clock - h[3] < NOISE_QUIET_S && Math.hypot(h[0] - at[0], h[1] - at[1], h[2] - at[2]) < 2)) return;
    heard.push([at[0], at[1], at[2], clock]);
    if (heard.length > 16) heard.shift();
    const reach = { pathTo: pathTo(), openAir };
    for (const g of api.foes) {
      if (g === by || !mine(g) || !idle(g)) continue;
      if (noiseReaches(at, g.ai.feet, reach)) walk(g, at, 'wake', 1);
    }
  }
  /** A foe has seen the player: its kin near by come to it. */
  function rally(f) {
    const group = groupOf(f);
    for (const g of api.foes) {
      if (g === f || !mine(g) || !idle(g) || groupOf(g) !== group) continue;
      if (Math.hypot(g.ai.feet[0] - f.ai.feet[0], g.ai.feet[2] - f.ai.feet[2]) <= KIN_M) walk(g, f.ai.feet, 'wake', 1);
    }
  }

  return {
    name: 'director',
    frame(dt, feet) {
      if (!feet) return;
      lastFeet = feet;
      if (!on() || !runsFoes()) {
        for (const f of [...walks.keys()]) end(f);
        return;
      }
      clock += dt || 0;
      routes ??= patrolRoutes(engine.plan, api.foes.map((f) => f?.src ?? null), blocks);
      // what happened since the last frame: a blow, a death, a foe that saw the player
      const noises = [];
      for (const f of api.foes) {
        if (!f?.entity) continue;
        const was = seen.get(f);
        const now = { health: f.entity.health, dead: !!f.dead, detected: !!f.ai?.detected };
        seen.set(f, now);
        if (!was || !f.ai) continue;
        if (now.health < was.health || (now.dead && !was.dead)) {
          if (walks.has(f)) end(f);
          noises.push([f, f.ai.feet]);
        } else if (now.detected && !was.detected && mine(f)) {
          noises.push([f, f.ai.feet]);
          rally(f);
        }
      }
      for (const [f, at] of noises.slice(0, NOISES_MAX)) hear(at, f);
      // the walks under way: ended on arrival, on sight of the player, or when gone on too long
      for (const [f, w] of [...walks]) {
        if (!mine(f)) {
          walks.delete(f);
          continue;
        }
        if (sight(f, feet)) {
          end(f);
          continue;
        }
        if (!f.ai.walkGoal) {
          if (w.kind === 'patrol' && f.ai.walkArrived) {
            w.leg = (w.leg + 1) % w.route.length;
            f.ai.walkTo(w.route[w.leg], { pace: PATROL_PACE });
            w.t = clock;
          } else walks.delete(f);
          continue;
        }
        if (w.kind === 'wake' && clock - w.t > WAKE_WALK_S) end(f);
      }
      // the rounds: a patrol near the player that is idle sets out
      for (const { foe, route } of routes) {
        const f = api.foes[foe];
        if (!mine(f) || walks.has(f) || !idle(f)) continue;
        const at = f.ai.feet;
        if (Math.hypot(at[0] - feet[0], at[2] - feet[2]) > PATROL_AWAKE_M || Math.abs(at[1] - feet[1]) > 8) continue;
        walk(f, route[1], 'patrol', PATROL_PACE, { route, leg: 1 });
      }
    },
    /** Does a player hold this due foe's respawn? This machine's own player, and the room's others where it hears them. */
    respawnHeld(f) {
      if (!on() || !f?.src) return false;
      const players = [lastFeet, ...(engine.ctx.peers?.() ?? []).map((q) => q?.feet)].filter((p) => Array.isArray(p) && p.length === 3);
      return respawnWatched([f.src.x, f.src.y, f.src.z], players, blocks, (a, b) => openAir([a[0], a[1] - 1, a[2]], b));
    },
    /** For a test: the walks under way and the rounds. */
    state: () => ({ walks: [...walks].map(([f, w]) => [api.foes.indexOf(f), w.kind]), routes }),
    destroy() {
      for (const f of [...walks.keys()]) end(f);
    },
  };
}
