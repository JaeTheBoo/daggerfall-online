// @ts-check
// Kills no player's work is proved for. A page asks for the foes it leads, may state damage on them (ledFoes.js
// ledDeclared), and calls up allies and rival foes to fight them. All of that lands, but it is the page's word. So the
// server keeps what took each such foe's health, and a foe that lost less to blows it can lay to a player is an
// unproved kill. Honest play makes some, so each character has an allowance of them. Past it the foe still dies and
// still counts for its event, but the kill pays nobody and its body holds nothing (killPay.js, loot.js).
import { takeAllowance } from './allowances.js';
import { tell } from './measure.js';

/**
 * The kills by stated numbers a character is paid for: a spell laid just before the server took the foe over, a fall,
 * a quest's kill. Twice what the busiest honest hour and day make of packs that did not grow, as the largest packs do.
 * @type {import('./allowances.js').Allowance}
 */
export const STATED_KILLS = Object.freeze({ name: 'statedKills', most: 80, everyMs: 15 * 60_000 });
/**
 * The kills by called strikers a character is paid for: a town's defenders, a summon, foes that fight each other. Twice
 * what the busiest honest hour makes at once with packs grown to their most, and two kills a minute after that.
 * @type {import('./allowances.js').Allowance}
 */
export const CALLED_KILLS = Object.freeze({ name: 'calledKills', most: 240, everyMs: 30_000 });

/**
 * @typedef {object} HealthLost what took a foe's health
 * @property {number} stated numbers a page stated
 * @property {number} called blows of an ally or a foe its page called up, and of a companion its record does not list
 * @property {number} proved blows the server judged as a player's own, or as a companion's its record lists
 */

/** What foe `foe` lost to each, so far. @param {any} foe @returns {HealthLost} */
const healthLostOf = (foe) => foe.healthLost ?? { stated: 0, called: 0, proved: 0 };

/**
 * Which part of `HealthLost` a blow adds to, or null for a round no seat is named for (a poison's), which is weighed
 * for neither side.
 * @param {any} seat whose blow it was, or null @param {{ told?: string, called?: boolean, round?: boolean } | null} source
 * @returns {keyof HealthLost | null}
 */
function lostTo(seat, source) {
  if (source?.told != null) return 'stated';
  if (source?.called) return 'called';
  if (seat) return 'proved';
  return source?.round ? null : 'called';
}

/** A blow took `lost` of `foe`'s health: `seat` and `source` are the blow's (foes.js _land). @param {any} foe @param {any} seat @param {any} source @param {number} lost */
export function noteHealthLost(foe, seat, source, lost) {
  const part = lostTo(seat, source);
  if (!part || !(lost > 0)) return;
  foe.healthLost = { ...healthLostOf(foe), [part]: healthLostOf(foe)[part] + lost };
}

/** The allowance foe `foe`'s kill is paid from, or null where a player's own work is proved for it. @param {any} foe */
function allowanceFor(foe) {
  const { stated, called, proved } = healthLostOf(foe);
  if (proved > 0 && proved >= stated + called) return null;
  return stated > called ? STATED_KILLS : CALLED_KILLS;
}

/**
 * Whose allowance the kill of `foe` spends: the seat that stated its damage last, or where that one left, the killer or
 * the asker, so no number stated by a seat on its way out is free. Null where none of them is here.
 * @param {any} foe
 */
const spenderOf = (foe) => [foe.statedBy, foe.killedBy, foe.askSeat].find((seat) => seat && seat.left !== true) ?? null;

/**
 * Foe `foe` fell. One its page asked for, with no player's work proved for it and past its spender's allowance, is
 * marked `unpaid`, and the staff's measure and the log hear of it.
 * @param {any} room the room's foes @param {any} foe
 */
export function judgeUnprovedKill(room, foe) {
  const allowance = foe.led === true ? allowanceFor(foe) : null;
  if (!allowance) return;
  const seat = spenderOf(foe);
  if (seat && takeAllowance(seat, allowance, room.wallMs())) return;
  foe.unpaid = true;
  const { stated, called, proved } = healthLostOf(foe);
  tell('cheat', allowance === STATED_KILLS ? 'stated-kill' : 'called-kill', seat, { stated, called, proved });
  room.log(`unproved kill: ${seat?.name ?? '?'} in ${room.key} felled a ${foe.t} with ${Math.round(stated)} stated, ${Math.round(called)} called and ${Math.round(proved)} proved, past its allowance: it pays nothing`);
}

/** What the next room must know of what took a foe's health (ledCarry.js), as fields of its entry. @param {any} foe */
export const carriedHealthLost = (foe) => ({ ...(foe.healthLost ? { healthLost: { ...foe.healthLost } } : {}), ...(foe.unpaid ? { unpaid: true } : {}) });

/** What `carriedHealthLost` kept, on the foe stood again from it. @param {any} foe @param {any} carried */
export function restoreHealthLost(foe, carried) {
  if (carried.healthLost) foe.healthLost = { ...carried.healthLost };
  if (carried.unpaid) foe.unpaid = true;
}
