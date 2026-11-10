// The machine one crossbow fires on: the smallest that can be judged. A crossbow is not a sword - WeaponManager's six
// directional strikes and the drag-to-swing gesture have nothing to say to it - so it keeps the two things the classic
// machine has that matter: a hit frame the damage lands on (FPSWeapon.GetHitFrame) and a one-shot that cannot be
// interrupted (FPSWeapon.OnAttackDirection's rule). A departure (Ledger A): DFU has no crossbow.

import { CROSSBOW_FEEL } from './crossbowFeel.js';

/**
 * THE CYCLE: Idle -> Firing (frames 0..frames-1 at `fps`) -> Cooling (`cooldownMs`, the bolt laid) -> Idle. `trigger`
 * held fires again as soon as it is Idle.
 */
export function createCrossbowMachine({
  fps = CROSSBOW_FEEL.fps,
  cooldownMs = CROSSBOW_FEEL.reloadMs,
  hitFrame = CROSSBOW_FEEL.hitFrame,
  frames = CROSSBOW_FEEL.frames,
} = {}) {
  const m = {
    state: 'Idle',
    frame: 0,
    fps,
    cooldownMs,
    hitFrame,
    frames,
    trigger: false,
    shots: 0,
    _t: 0,
    _cool: 0,
    _hitThisShot: false,
    /** How far into the reload we are, in ms - what a caller needs to land a sound on it. Zero outside Cooling. */
    get cooledMs() {
      return m.state === 'Cooling' ? m._cool : 0;
    },
  };
  m.fire = () => {
    if (m.state !== 'Idle') return false; // the one-shot cannot be replaced
    m.state = 'Firing';
    m.frame = 0;
    m._t = 0;
    m._hitThisShot = false;
    m.shots++;
    return true;
  };
  /** Answers the event this step produced: 'hit' on the hit frame, 'ready' when the reload ends, null otherwise. */
  m.step = (dt) => {
    let event = null;
    if (m.state === 'Firing') {
      m._t += dt;
      const adv = Math.floor(m._t * m.fps + 1e-9); // a frame's edge read on its later side - sixty 1/60s sum a hair short of 1
      m.frame = Math.min(adv, m.frames - 1);
      if (!m._hitThisShot && m.frame >= m.hitFrame) {
        m._hitThisShot = true;
        event = 'hit';
      }
      if (adv >= m.frames) {
        m.state = 'Cooling';
        m._cool = 0;
        m.frame = 0;
      }
    } else if (m.state === 'Cooling') {
      m._cool += dt * 1000;
      if (m._cool >= m.cooldownMs) {
        m.state = 'Idle';
        event = 'ready';
      }
    } else if (m.trigger) {
      m.fire();
    }
    return event;
  };
  return m;
}
