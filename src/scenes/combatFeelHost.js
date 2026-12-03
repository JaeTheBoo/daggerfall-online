// The page's half of the combat feel (net/combatFeel.js). With `?perf=combat`, or once a tester reads
// `window.__DF_COMBAT_FEEL` in the console, it measures what this player feels of a fight: the game server's frames
// through the shadow host, a room host's foes through the dungeon's door, this player's blows through the session's,
// and each drawn frame through an animation loop of its own. Until then it does nothing, so play pays nothing.
import { createCombatFeel } from '../net/combatFeel.js';
import { GS_FOE_OWNER } from '../net/gsWire.js';
import { layoutBlow, encounterBlow } from './gsFoesHost.js';
import { mountCombatFeelReadout } from '../ui/combatFeelReadout.js';

/** The console's name for the measures. */
export const COMBAT_FEEL_GLOBAL = '__DF_COMBAT_FEEL';

/** `?perf=combat`: the measures run from the page's start, and the readout shows them. */
export function perfCombat(search = globalThis.location?.search ?? '') {
  try {
    return /[?&]perf=combat\b/.test(search);
  } catch {
    return false;
  }
}

/**
 * `session()` is the online session, read each frame; `modes` the world's mode machine, whose foes door is watched. `win`
 * takes the console's getter, `raf` drives the frame loop, and `mount` shows the readout.
 * @param {{ motor?: any, session: () => any, modes?: any, search?: string, win?: any, raf?: ((step: (stamp: number) => void) => any) | null, now?: () => number, mount?: (read: () => any) => any }} deps
 */
export function startCombatFeel({
  motor = null,
  session,
  modes = null,
  search = undefined,
  win = globalThis.window,
  raf = typeof requestAnimationFrame === 'function' ? requestAnimationFrame : null,
  now = () => performance.now(),
  mount = mountCombatFeelReadout,
}) {
  /** @type {ReturnType<typeof createCombatFeel> | null} */
  let feel = null;
  let noting = false;
  let lastStamp = null;

  /** This player's blows on the room's foes, noted once however many hands wrapped the session's door since. */
  const route = (relay) => {
    if (!relay || typeof relay.sendHit !== 'function' || relay.sendHit.feels) return;
    const own = relay.sendHit.bind(relay);
    const noted = (data) => {
      if (noting) return own(data);
      noting = true;
      try {
        if (layoutBlow(data) || encounterBlow(data)) feel?.blowLanded(data.i, data.xs === 1, data.kind ?? 'melee');
        return own(data);
      } finally {
        noting = false;
      }
    };
    noted.feels = true;
    relay.sendHit = noted;
  };

  const step = (stamp) => {
    if (lastStamp != null) feel.frame(stamp - lastStamp);
    lastStamp = stamp;
    route(session());
    raf(step);
  };

  const on = () => {
    if (feel) return feel;
    feel = createCombatFeel({ now, rid: () => session()?.id ?? null, pos: () => motor?.pos ?? null });
    // A room host's stream comes through the dungeon's door; the game server's is heard on its own socket.
    if (typeof modes?.applyDungeonFoes === 'function') {
      const own = modes.applyDungeonFoes.bind(modes);
      modes.applyDungeonFoes = (id, data) => {
        if (id !== GS_FOE_OWNER && !feel.served && modes.mode === 'dungeon') feel.foesFrame(data);
        return own(id, data);
      };
    }
    if (raf) raf(step);
    return feel;
  };

  if (win) Object.defineProperty(win, COMBAT_FEEL_GLOBAL, { configurable: true, get: () => on().snapshot() });
  if (perfCombat(search)) mount(on().snapshot);

  return {
    get feel() {
      return feel;
    },
    /** A frame this page sent the game server. */
    said(frame) {
      feel?.said(frame);
    },
    /** A frame the game server sent this page. */
    heard(frame) {
      feel?.heard(frame);
    },
    /** The round trip's ask goes up `send` when one is due. */
    pump(send) {
      const ask = feel?.due();
      if (ask) send(ask);
    },
  };
}
