// The last fire part of the dungeon engine: keeps which of the dungeon's fires the player last stood by, and answers
// where an online death in this dungeon wakes them. The death itself - its screen, its penalty - stays the mode
// machine's; this part only names the spot.
import { getPref } from '../../systems/uiPrefs.js';
import { floorLanding } from '../../player/enterExit.js';
import { LAST_FIRE_PREF, LAST_FIRE_HOLD_S, LAST_FIRE_WAKE_M, LAST_FIRE_TEXT, fireAt } from '../../systems/dungeon/lastFireLaw.js';

/** The engine part, or null where the dungeon has no fires. */
export function lastFirePart(engine) {
  const { api, fires, hud } = engine.ctx;
  if (!Array.isArray(fires)) return null;
  const on = () => getPref(LAST_FIRE_PREF) !== false;   // a rule the room agrees on: its switch alone, never this screen's skin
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
    /** Where an online death wakes the player: beside their last fire, on the first side with floor under it; null
     *  for none - no fire stood by, or it has gone out. */
    wakeSpot() {
      if (!on() || mine < 0 || !Array.isArray(fires[mine])) return null;
      const hearth = fires[mine];
      for (const [dx, dz] of [[1, 0], [0, 1], [-1, 0], [0, -1]]) {
        const from = [hearth[0], hearth[1] + 0.9, hearth[2]];
        if (api?.collider?.raycast?.(from, [dx, 0, dz], LAST_FIRE_WAKE_M + 0.4) < LAST_FIRE_WAKE_M + 0.4) continue;
        const at = floorLanding(api?.collider, [hearth[0] + dx * LAST_FIRE_WAKE_M, hearth[1] + 1.08, hearth[2] + dz * LAST_FIRE_WAKE_M]);
        if (at) {
          hud?.add?.(LAST_FIRE_TEXT.woke());
          return at;
        }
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
