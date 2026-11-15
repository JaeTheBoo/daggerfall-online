// The director part of the dungeon engine: drives the dungeon's own foes by their motors' doors. A fight's noise sends
// the foes it reaches walking to look; a few foes walk their rounds near the player; a foe that sees the player brings
// its kin. Every walk it starts it also ends: on arrival, on a blow, on sight of the player, or when it has gone on too
// long - and the foe's own senses take it from there. It runs only where this machine runs the foes (the room's host,
// or offline), it watches every player in the room, and it holds a due respawn while any of them could watch it.
import { getPref } from '../../systems/uiPrefs.js';
import { madeLevelOf } from '../../systems/madeLevel.js';
import { isArenaFloor } from '../../world/arena/arenaFloor.js';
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
  NOISE_STRAIGHT_M,
  NOISE_FLOOR_M,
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
/** At most this many noise paths are solved a frame, for the nearest foes first; the rest hear the fight's next noise. */
const PATHS_MAX = 8;
/** A walk asks its foe's sight this often (s), the rounds are set out this often, and the room's others read this often. */
const SIGHT_EVERY_S = 0.25;
const ROUNDS_EVERY_S = 0.5;
const PEERS_EVERY_S = 0.5;
/** A foe that has seen a player sets out on no round inside this long (s): its own senses have it. */
const SEEN_REST_S = 10;

/** The engine part, or null where the dungeon has no foes to direct, or is a made level or the arena, whose foes keep
 *  their own laws. */
export function directorPart(engine) {
  const { api, blocks, location } = engine.ctx;   // `peers` the room's other players, `layoutFoes` the layout's run
  if (!api?.foes || madeLevelOf(location) != null || isArenaFloor(location)) return null;
  const on = () => getPref(DIRECTOR_PREF) !== false;   // a rule the room agrees on: its switch alone, never this screen's skin
  const runsFoes = () => api.isAuthority?.() !== false;
  const collider = () => api.collider;
  let routes = null,
    clock = 0,
    lastFeet = null,
    peersAt = -Infinity,
    peerFeet = [],
    roundsAt = 0,
    paths = 0;
  const walks = new Map(); // foe -> { kind: 'wake' | 'patrol', t, look, leg, route }
  const seen = new WeakMap(); // foe -> { health, dead, detected }
  const rested = new WeakMap(); // foe -> the clock its rounds may start again
  const heard = []; // [x, y, z, t] recent noises

  /** Every player's feet: this machine's, and the room's others as last read. */
  const everyone = () => {
    if (clock - peersAt >= PEERS_EVERY_S) {
      peersAt = clock;
      peerFeet = (engine.ctx.peers?.() ?? []).map((peer) => peer?.feet).filter((at) => Array.isArray(at) && at.length === 3);
    }
    return lastFeet ? [lastFeet, ...peerFeet] : peerFeet;
  };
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
    walks.set(mob, { kind, t: clock, look: clock, leg: 0, ...extra });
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
  const seesAnyone = (mob, players) => players.some((feet) => sight(mob, feet));
  /** The walk from a noise to a foe on the navmesh, within the frame's budget; null for none, or with the budget spent. */
  const pathTo = () => {
    const chf = api.navMesh?.() ?? null;
    return chf ? (a, b) => (paths++ < PATHS_MAX ? findPath(chf, a, b) : null) : null;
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
    const apart = (mob) => Math.hypot(mob.ai.feet[0] - at[0], mob.ai.feet[2] - at[2]);
    const near = api.foes.filter(
      (other) => other !== by && mine(other) && idle(other) && Math.abs(other.ai.feet[1] - at[1]) <= NOISE_FLOOR_M && apart(other) <= NOISE_STRAIGHT_M,
    );
    for (const other of near.sort((a, b) => apart(a) - apart(b))) if (noiseReaches(at, other.ai.feet, reach)) walk(other, at, 'wake', 1);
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
      clock += dt || 0;
      if (!on() || !runsFoes()) {
        for (const mob of [...walks.keys()]) end(mob);
        return;
      }
      paths = 0;
      // the layout's run alone: the same records on every client, and a place a respawned foe takes again
      const run = Math.min(engine.ctx.layoutFoes?.() ?? api.foes.length, api.foes.length);
      routes ??= patrolRoutes(engine.plan, api.foes.slice(0, run).map((mob) => mob?.src ?? null), blocks);
      const players = everyone();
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
      // the walks under way: ended on arrival, on sight of a player, or when gone on too long
      for (const [mob, w] of [...walks]) {
        if (!mine(mob)) {
          walks.delete(mob);
          continue;
        }
        if (clock >= w.look) {
          w.look = clock + SIGHT_EVERY_S;
          if (seesAnyone(mob, players)) {
            end(mob);
            rested.set(mob, clock + SEEN_REST_S);
            continue;
          }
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
      // the rounds: an idle patrol near a player sets out, unless a player is in its sight
      if (clock < roundsAt) return;
      roundsAt = clock + ROUNDS_EVERY_S;
      for (const { foe, route } of routes) {
        const mob = api.foes[foe];
        if (!mine(mob) || walks.has(mob) || !idle(mob) || (rested.get(mob) ?? -Infinity) > clock) continue;
        const at = mob.ai.feet;
        if (!players.some((feetAt) => Math.hypot(at[0] - feetAt[0], at[2] - feetAt[2]) <= PATROL_AWAKE_M && Math.abs(at[1] - feetAt[1]) <= 8)) continue;
        if (seesAnyone(mob, players)) rested.set(mob, clock + SEEN_REST_S);
        else walk(mob, route[1], 'patrol', PATROL_PACE, { route, leg: 1 });
      }
    },
    /** Does a player hold this due foe's respawn? This machine's own player, and the room's others where it hears them. */
    respawnHeld(mob) {
      if (!on() || !mob?.src) return false;
      return respawnWatched([mob.src.x, mob.src.y, mob.src.z], everyone(), blocks, (a, b) => openAir([a[0], a[1] - 1, a[2]], b));
    },
    /** For a test: the walks under way and the rounds. */
    state: () => ({ walks: [...walks].map(([mob, w]) => [api.foes.indexOf(mob), w.kind]), routes }),
    destroy() {
      for (const mob of [...walks.keys()]) end(mob);
    },
  };
}
