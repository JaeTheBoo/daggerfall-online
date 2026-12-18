// A number a page told on a held foe (ledFoes.js ledDeclared), as GS_DECLARED=refuse judges it: it stands only where
// the server backs it with what it holds itself, whatever reason the page names. The server rolls the seat's own
// swings, shafts and spells, a mate's blows from the mate's own seat, a held foe's blow at another and a companion's
// swing (`ally`), so a number for any of those is refused, as is a round, another foe's or the seat's other blow.
// Two stand: a fall, as the fall the server saw, and a quest's kill of its own quest's foe.
import { FALL_DAMAGE_THRESHOLD, FALL_HP_PER_METRE } from '../../src/player/motor.js';
import { tell } from './measure.js';
import { BLOW_REFUSALS } from './refusalTally.js';

/** How long a held foe's reported feet are kept for its falls, in milliseconds: the longest fall, and the reports' lag. */
export const FALL_SEEN_MS = 4000;
/** The most reports of one foe's feet kept: twice the window at the page's report pace. */
export const FALL_SAMPLES = 40;

/** A held foe's reported height is kept for its falls (ledFoes.js ledMoved, after each move). */
export function noteLedHeight(/** @type {any} */ f, /** @type {number} */ nowMs) {
  const seen = (f.ledHeights ??= []);
  seen.push(nowMs, f.ai.feet[1]);
  while (seen.length > 2 * FALL_SAMPLES || (seen.length > 2 && nowMs - seen[0] > FALL_SEEN_MS)) seen.splice(0, 2);
}

/** The drop the server saw a held foe take: the highest feet reported within FALL_SEEN_MS, less where they are now, in metres. */
export function ledDropSeen(/** @type {any} */ f, /** @type {number} */ nowMs) {
  let top = f.ai.feet[1];
  const seen = f.ledHeights ?? [];
  for (let k = 0; k < seen.length; k += 2) if (nowMs - seen[k] <= FALL_SEEN_MS) top = Math.max(top, seen[k + 1]);
  return Math.max(0, top - f.ai.feet[1]);
}

/** The damage a fall of `drop` metres deals a foe, by the pools' own rule (exteriorFoes.js, EnemyMotor's fall damage). */
export const fallDamage = (/** @type {number} */ drop) => (drop > FALL_DAMAGE_THRESHOLD ? Math.trunc(FALL_HP_PER_METRE * (drop - FALL_DAMAGE_THRESHOLD)) : 0);

/**
 * What a told number lands under `refuse`, or null to refuse it. A fall (`fl`) lands the fall the server saw by the
 * pools' rule, never more than the page told: a page that saw a smaller drop is taken at its word. The drop is then
 * spent. A quest's kill (`qk`) takes the whole health of a foe this seat's account asked for as a quest's. Both are
 * nobody's blow, as on the page.
 * @param {any} f @param {any} seat @param {{ dmg: number, wy?: string, fl?: 1, qk?: 1 }} hit @param {number} nowMs
 * @returns {{ dmg: number, how: { kind: string, weapon: null, whole?: true }, as: string } | null}
 */
export function toldBacked(f, seat, hit, nowMs) {
  if (hit.wy !== 'world') return null;
  if (hit.fl === 1) {
    const dmg = Math.min(hit.dmg, fallDamage(ledDropSeen(f, nowMs)));
    if (!(dmg > 0)) return null;
    f.ledHeights = [];
    return { dmg, how: { kind: 'melee', weapon: null }, as: `the fall it saw, ${dmg}` };
  }
  if (hit.qk === 1 && f.quest === true && f.asker === (seat.account ?? seat)) return { dmg: f.entity.health, how: { kind: 'melee', weapon: null, whole: true }, as: 'its quest’s kill' };
  return null;
}

/**
 * A told number under `refuse` (ledFoes.js ledDeclared, past its rate): logged with its kind and its reason, then
 * landed where the server backs it, as nobody's blow, or refused. Answers the damage that landed, or null.
 * @param {any} room the room's foes @param {any} f @param {any} seat @param {any} s the seat's tally @param {any} hit @param {number} nowMs
 */
export function toldUnderRefuse(room, f, seat, s, hit, nowMs) {
  const backed = toldBacked(f, seat, hit, nowMs);
  const said = hit.wy == null ? `its own ${hit.kind}` : `${hit.kind} (${hit.wy})`;
  room.log?.(`declared: ${seat.name ?? '?'} in ${room.key} told ${hit.dmg} on led foe ${f.i} as ${said}: ${backed ? `stands as ${backed.as}` : 'refused'}`);
  if (!backed) tell('cheat', 'blow-number', seat, { told: hit.dmg });
  if (!backed) return room._refuse(seat, s, BLOW_REFUSALS.unbackedNumber, nowMs);
  s.declared = (s.declared ?? 0) + backed.dmg;
  s.landed++;
  return room._land(f, null, backed.dmg, nowMs, backed.how, { told: hit.wy ?? 'own' });
}
