// The last fire part of the dungeon engine: online, keeps which of the dungeon's fires the player last stood by, and
// answers where a death in this dungeon wakes them. The death itself - its screen, its penalty, its resets - stays the
// world host's respawn, which asks this part (through the mode machine's dungeonWake) before it sends the player out.
import { getPref } from '../../systems/uiPrefs.js';
import { floorLanding } from '../../player/enterExit.js';
import { madeLevelOf } from '../../systems/madeLevel.js';
import { isArenaFloor } from '../../world/arena/arenaFloor.js';
import { colliderFireProbe } from '../../world/dungeon/dungeonFires.js';
import { LAST_FIRE_PREF, LAST_FIRE_HOLD_S, LAST_FIRE_WAKE_M, LAST_FIRE_TEXT, fireAt } from '../../systems/dungeon/lastFireLaw.js';

/** How far (m) the floor beside a fire may lie above or below the fire's own. */
const FLOOR_STEP_M = 0.6;

/** The engine part, or null where the dungeon has no fires, or is a made level, the arena or an Abyss Hollow, whose
 *  deaths have laws of their own. */
export function lastFirePart(engine) {
  const { api, fires, hud, location } = engine.ctx;
  if (!Array.isArray(fires) || madeLevelOf(location) != null || isArenaFloor(location) || location?.superTier === true) return null;
  // a rule the room agrees on: its switch alone, never this screen's skin; and online alone, where a death respawns
  const on = () => getPref(LAST_FIRE_PREF) !== false && !!engine.ctx.online?.();
  let near = -1,
    held = 0,
    mine = -1;
  return {
    name: 'lastFire',
    frame(dt, feet) {
      if (!feet || !on()) return;
      const i = fireAt(fires, feet);
      if (i !== near) {
        near = i;
        held = 0;
      }
      if (i < 0 || i === mine) return;
      held += dt || 0;
      if (held < LAST_FIRE_HOLD_S) return;
      mine = i;
      hud?.add?.(LAST_FIRE_TEXT.claimed());
    },
    /** Where an online death wakes the player: beside their last fire, on the first side with a floor at the fire's
     *  own level and nothing between; null for none - no fire stood by, it has gone out, or no side has floor. */
    wakeSpot() {
      if (!on() || mine < 0 || !Array.isArray(fires[mine]) || !api?.collider) return null;
      const hearth = fires[mine];
      const floor = colliderFireProbe(api.collider).floor;
      for (const [dx, dz] of [[1, 0], [0, 1], [-1, 0], [0, -1]]) {
        const from = [hearth[0], hearth[1] + 0.9, hearth[2]];
        if (api.collider.raycast?.(from, [dx, 0, dz], LAST_FIRE_WAKE_M + 0.4) < LAST_FIRE_WAKE_M + 0.4) continue;
        const x = hearth[0] + dx * LAST_FIRE_WAKE_M,
          z = hearth[2] + dz * LAST_FIRE_WAKE_M;
        const under = floor([x, hearth[1] + FLOOR_STEP_M, z]);
        if (!under || Math.abs(under.y - hearth[1]) > FLOOR_STEP_M) continue;
        hud?.add?.(LAST_FIRE_TEXT.woke());
        return floorLanding(api.collider, [x, under.y + 1.08, z]);
      }
      return null;
    },
    snapshot: () => (mine >= 0 ? { fire: mine } : null),
    restore(rec) {
      mine = Number.isInteger(rec?.fire) && rec.fire >= 0 && rec.fire < fires.length ? rec.fire : -1;
    },
    state: () => ({ mine, near, held }),
  };
}

/**
 * The world host's respawn asks this before it sends a dungeon's dead out to its door: where the player's last fire
 * wakes them, if anywhere. `player` the mode machine's, `ctx` the dungeon context, `lines` what the respawn says (the
 * penalty, a revenant's theft), `say` the HUD's. True when the player woke in the dungeon.
 */
export function wakeAtLastFire(player, ctx, lines, say) {
  const at = ctx?.wakeSpot?.() ?? null;
  if (!at) return false;
  player.spawn(at[0], at[1], at[2]);
  ctx.clearDeathOverlay?.();
  for (const line of lines ?? []) if (line) say(line);
  return true;
}
