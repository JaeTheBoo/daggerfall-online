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

  const typeOf = (mob) => mob.retypedTo ?? mob.mobileType ?? mob.src?.mobileType;
  const groupOf = (mob) => enemyEntityGroup(enemyCareerIndex(typeOf(mob)));
  /** A foe this part may move: alive, its motor this machine's, of the layout or the room, and nobody else's walk. */
  const mine = (mob) =>
    !!mob?.ai && !mob.dead && !api.isPuppetFoe?.(mob) && !mob.src?.allied && mob.src?.reaction !== 'passive' && !mob.questBehaviour && !mob._delve
    && !mob.entity?.revenant && mob.src?.arenaChained == null && !mob.src?.heartGuardian;
  /** Idle: hunting nothing, and no walk of anyone's under way. */
  const idle = (mob) => !mob.ai.detected && !(mob.ai.giveUpTimer > 0) && !mob.ai.walkGoal;
  const walk = (mob, to, kind, pace, extra = {}) => {
    mob.ai.walkTo(to, { pace });
    walks.set(mob, { kind, t: clock, leg: 0, ...extra });
  };
  const end = (mob) => {
    if (walks.get(mob) && mob.ai?.walkGoal) mob.ai.walkGoal = null;
    walks.delete(mob);
  };
  const sight = (mob, feet) => {
    const apart = Math.hypot(mob.ai.feet[0] - feet[0], mob.ai.feet[2] - feet[2]);
    if (apart <= NEAR_M && Math.abs(mob.ai.feet[1] - feet[1]) < 3 && openAir(mob.ai.feet, feet)) return true;
    return apart <= MEETS_M && !!canSeeTarget(collider(), mob.ai.feet, mob.ai.yaw, mob.ai.height, feet);
  };
  const pathTo = () => {
    const chf = api.navMesh?.() ?? null;
    return chf ? (a, b) => findPath(chf, a, b) : null;
  };
  const openAir = (a, b) => {
    const from = [a[0], a[1] + 1, a[2]];
    const ray = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    const len = Math.hypot(...ray);
    return !(len > 0) || !(collider()?.raycast?.(from, ray.map((axis) => axis / len), len, { only: ['dungeon'] }) < len - 0.2);
  };

  /** A noise at `at`: the idle foes it reaches walk there to look. */
  function hear(at, by) {
    if (heard.some((noise) => clock - noise[3] < NOISE_QUIET_S && Math.hypot(noise[0] - at[0], noise[1] - at[1], noise[2] - at[2]) < 2)) return;
    heard.push([at[0], at[1], at[2], clock]);
    if (heard.length > 16) heard.shift();
    const reach = { pathTo: pathTo(), openAir };
    for (const other of api.foes) {
      if (other === by || !mine(other) || !idle(other)) continue;
      if (noiseReaches(at, other.ai.feet, reach)) walk(other, at, 'wake', 1);
    }
  }
  /** A foe has seen the player: its kin near by come to it. */
  function rally(mob) {
    const group = groupOf(mob);
    for (const other of api.foes) {
      if (other === mob || !mine(other) || !idle(other) || groupOf(other) !== group) continue;
      if (Math.hypot(other.ai.feet[0] - mob.ai.feet[0], other.ai.feet[2] - mob.ai.feet[2]) <= KIN_M) walk(other, mob.ai.feet, 'wake', 1);
    }
  }

  return {
    name: 'director',
    frame(dt, feet) {
      if (!feet) return;
      lastFeet = feet;
      if (!on() || !runsFoes()) {
        for (const mob of [...walks.keys()]) end(mob);
        return;
      }
      clock += dt || 0;
      routes ??= patrolRoutes(engine.plan, api.foes.map((mob) => mob?.src ?? null), blocks);
      // what happened since the last frame: a blow, a death, a foe that saw the player
      const noises = [];
      for (const mob of api.foes) {
        if (!mob?.entity) continue;
        const was = seen.get(mob);
        const now = { health: mob.entity.health, dead: !!mob.dead, detected: !!mob.ai?.detected };
        seen.set(mob, now);
        if (!was || !mob.ai) continue;
        if (now.health < was.health || (now.dead && !was.dead)) {
          if (walks.has(mob)) end(mob);
          noises.push([mob, mob.ai.feet]);
        } else if (now.detected && !was.detected && mine(mob)) {
          noises.push([mob, mob.ai.feet]);
          rally(mob);
        }
      }
      for (const [mob, at] of noises.slice(0, NOISES_MAX)) hear(at, mob);
      // the walks under way: ended on arrival, on sight of the player, or when gone on too long
      for (const [mob, w] of [...walks]) {
        if (!mine(mob)) {
          walks.delete(mob);
          continue;
        }
        if (sight(mob, feet)) {
          end(mob);
          continue;
        }
        if (!mob.ai.walkGoal) {
          if (w.kind === 'patrol' && mob.ai.walkArrived) {
            w.leg = (w.leg + 1) % w.route.length;
            mob.ai.walkTo(w.route[w.leg], { pace: PATROL_PACE });
            w.t = clock;
          } else walks.delete(mob);
          continue;
        }
        if (w.kind === 'wake' && clock - w.t > WAKE_WALK_S) end(mob);
      }
      // the rounds: a patrol near the player that is idle sets out
      for (const { foe, route } of routes) {
        const mob = api.foes[foe];
        if (!mine(mob) || walks.has(mob) || !idle(mob)) continue;
        const at = mob.ai.feet;
        if (Math.hypot(at[0] - feet[0], at[2] - feet[2]) > PATROL_AWAKE_M || Math.abs(at[1] - feet[1]) > 8) continue;
        walk(mob, route[1], 'patrol', PATROL_PACE, { route, leg: 1 });
      }
    },
    /** Does a player hold this due foe's respawn? This machine's own player, and the room's others where it hears them. */
    respawnHeld(mob) {
      if (!on() || !mob?.src) return false;
      const players = [lastFeet, ...(engine.ctx.peers?.() ?? []).map((peer) => peer?.feet)].filter((feetAt) => Array.isArray(feetAt) && feetAt.length === 3);
      return respawnWatched([mob.src.x, mob.src.y, mob.src.z], players, blocks, (a, b) => openAir([a[0], a[1] - 1, a[2]], b));
    },
    /** For a test: the walks under way and the rounds. */
    state: () => ({ walks: [...walks].map(([mob, w]) => [api.foes.indexOf(mob), w.kind]), routes }),
    destroy() {
      for (const mob of [...walks.keys()]) end(mob);
    },
  };
}
