// A rider's charge into a held foe (`charge`). A mount at a run that meets a foe knocks it back and strikes it once,
// as Enhanced Riding's HandleCharge has it (systems/roleplayRealism/rrRidingHost.js). The page names the foe its
// mount ran into; the server rolls the blow from the seat's own sheet by that rule (rrRealism.js rrChargeDamage),
// once a foe, and lands it as the seat's. It takes the charge only where what it holds says one happened: the seat's
// body went faster lately than its own feet can carry it, which only a mount explains, and passed within the mount's
// reach of the foe. The page's knockback and the rider's spent fatigue stay its own.
import { rrChargeDamage } from '../../src/systems/roleplayRealism/rrRealism.js';
import { RR_TRAMPLE_REACH } from '../../src/systems/roleplayRealism/rrRidingHost.js';
import { handToHandMinDamage, handToHandMaxDamage } from '../../src/combat/formulas.js';
import { skillValue, SKILLS } from '../../src/systems/skills.js';
import { liveStat } from '../../src/systems/statMods.js';
import { paceOfSheet } from '../../src/systems/sheetPace.js';
import { LED_UP_M } from './ledFoes.js';
import { unveil } from './seatConceal.js';

/** How far past the mount's reach a charged foe may be reported, in metres: the reports' lag at a gallop. */
export const CHARGE_SLACK_M = 2;
/** How long a seat's body is looked back on for its pace and its pass by the foe, in milliseconds: its trail's span. */
export const CHARGE_SEEN_MS = 1000;
/** How much faster than its feet a body must have gone to be on a mount: a running foot's own pace past its sheet. */
export const CHARGE_PACE_SLACK = 1.05;
/** The shortest span a pace is read over, in milliseconds, so one batch's jitter is no gallop. */
const PACE_SPAN_MS = 150;

/** The trail's notes within CHARGE_SEEN_MS of `nowMs`, oldest first: `[atMs, x, y, z]`. */
function recent(trail, nowMs) {
  const out = [];
  if (!trail?.n) return out;
  for (let i = 0; i < trail.n; i++) {
    const k = (trail.head - trail.n + i + trail.size) % trail.size;
    if (nowMs - trail.at[k] <= CHARGE_SEEN_MS) out.push([trail.at[k], trail.pos[k * 3], trail.pos[k * 3 + 1], trail.pos[k * 3 + 2]]);
  }
  return out;
}

/** The fastest a seat's body went over the ground lately, in metres a second, by its trail's notes. */
export function paceSeen(trail, nowMs) {
  const notes = recent(trail, nowMs);
  let best = 0;
  for (let a = 0; a < notes.length; a++)
    for (let b = a + 1; b < notes.length; b++) {
      const span = notes[b][0] - notes[a][0];
      if (span >= PACE_SPAN_MS) best = Math.max(best, Math.hypot(notes[b][1] - notes[a][1], notes[b][3] - notes[a][3]) / (span / 1000));
    }
  return best;
}

/** Whether a seat's body passed within the mount's reach of `feet` lately: at its trail's notes, or where it is now. */
function passed(trail, body, feet, nowMs) {
  const near = (x, y, z) => Math.hypot(x - feet[0], z - feet[2]) <= RR_TRAMPLE_REACH + CHARGE_SLACK_M && Math.abs(y - feet[1]) <= LED_UP_M;
  return near(body.pos[0], body.pos[1], body.pos[2]) || recent(trail, nowMs).some(([, x, y, z]) => near(x, y, z));
}

/**
 * A seat's word that its mount charged held foe `charge.i` (gsWire.js readGsCharge). Answers the damage that landed,
 * or null for a charge refused: a foe not held or charged before, a seat with no body or none faster lately than its
 * feet, or one that passed nowhere near the foe.
 * @param {any} room the room's foes @param {any} seat @param {{ i: number }} charge @param {number} nowMs
 */
export function chargeAt(room, seat, charge, nowMs) {
  const f = room.rest.get(charge.i);
  const body = seat.shadow?.anchored ? seat.shadow.motor : null;
  if (!f?.led || f.dead || f.charged || !body || !seat.sheet) return null;
  if (!(paceSeen(seat.trail, nowMs) > paceOfSheet(seat.sheet).foot * CHARGE_PACE_SLACK) || !passed(seat.trail, body, f.ai.feet, nowMs)) return null;
  // once a foe, as the page's own latch has it
  f.charged = true;
  const sheet = seat.sheet;
  const h2h = skillValue(sheet, SKILLS.HandToHand);
  const dmg = rrChargeDamage({ minBase: handToHandMinDamage(h2h), maxBase: handToHandMaxDamage(h2h), agility: liveStat(sheet, 'agility'), willpower: liveStat(sheet, 'willpower'), roll: room.rolls() });
  unveil(room, seat, nowMs);
  return room._land(f, seat, Math.max(0, dmg), nowMs, { kind: 'melee', weapon: null }, { charge: true });
}
