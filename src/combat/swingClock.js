// @ts-check
// The player's melee clock. The shared weapon machine (characters/weaponStates.js machineStep) takes one step a frame
// and drops the time left over, as DFU's FPSWeapon.AnimateWeapon does, so each step lasts whole frames and a quicker
// swing rounds to a different answer at every frame rate. A machine with a tick of its own keeps that time, so the
// player's swing is given one, and a swing begun the frame after the last one ended starts with what that one left.
// A departure from DFU for the player's melee alone: foes, bows and guns keep the clocks they had.
import { blowSchedule, getMeleeWeaponAnimTime } from '../characters/weaponStates.js';

/**
 * When the strike the player's machine stands on lands its hit and when it ends, in seconds from this frame's start,
 * less the time the machine already holds. Null for an idle machine and for a ranged weapon, as blowSchedule answers.
 * @param {any} machine the weapon machine (characters/weaponStates.js createWeaponMachine), or a copy of it
 * @param {number} liveSpeed
 * @param {any} [animCtx] who swings what (PlayerWeapon.swingCtx)
 * @returns {{ seconds: number, hitAt: number, step: number } | null}
 */
export function swingSchedule(machine, liveSpeed, animCtx = null) {
  const blow = blowSchedule(machine, liveSpeed, animCtx);
  if (!blow) return null;
  return { ...blow, seconds: blow.seconds - machine.acc, hitAt: blow.hitAt - machine.acc };
}

/** The clock of one player's melee swings: the tick each swing runs on, and the time one swing leaves the next. */
export class SwingClock {
  constructor() {
    /** Seconds the last swing left over as it ended. */
    this._left = 0;
    /** The machine's time as the last swing ended. */
    this._endedAt = -Infinity;
  }

  /**
   * Sets the tick a melee swing in flight runs on, read off the live Speed and the weapon each frame.
   * @param {any} machine
   * @param {number} liveSpeed
   * @param {any} animCtx
   */
  tune(machine, liveSpeed, animCtx) {
    machine.tick = machine.state === 'Idle' ? null : getMeleeWeaponAnimTime(liveSpeed, animCtx);
  }

  /**
   * A melee swing has just begun on the machine. One begun before the machine's next step starts with the time the last
   * swing left; after any rest it starts with none.
   * @param {any} machine
   * @param {number} liveSpeed
   * @param {any} animCtx
   */
  begin(machine, liveSpeed, animCtx) {
    this.tune(machine, liveSpeed, animCtx);
    if (machine.now === this._endedAt) machine.acc = this._left;
  }

  /**
   * A melee swing has just ended: its leftover time is kept here, and the machine rests with no swing's tick.
   * @param {any} machine
   */
  end(machine) {
    this._left = machine.acc;
    this._endedAt = machine.now;
    machine.acc = 0;
    machine.tick = null;
  }
}
