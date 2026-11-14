// What hides a seat from the foes the server runs: an Invisibility, a Chameleon or a Shadow the server itself knows
// of. A self cast it judged and a bottle it heard stand on its own target for the seat (seatMagic.js selfCast); a
// worn piece that casts one while held is read from the record. Nothing the page says of itself counts. A blow the
// seat lands ends the normal powers, as its page's own blow ends them (systems/concealment.js): a cast's or a
// bottle's goes, and a worn piece's stands again a few rounds after the last blow (WORN_CONCEAL_BACK_ROUNDS).
import { buffKind, isInvisible, isBlending, isAShade, breakNormalPowerConcealment, NORMAL_POWER_CONCEALMENTS } from '../../src/systems/effects.js';
import { itemEnchantments, ENCHANTMENT_TYPES, WORN_CONCEAL_BACK_ROUNDS } from '../../src/systems/enchantments.js';
import { equipTableOf } from '../../src/systems/equip.js';
import { ROUND_MS } from './spells.js';

/** Whether an entry of `kind` hides its holder, by the page's own three readings of an entity. */
function concealing(/** @type {string | null} */ kind) {
  if (!kind) return false;
  const one = { activeEffects: [{ kind }] };
  return isInvisible(one) || isBlending(one) || isAShade(one);
}

/** Whether a spell's effect is a concealment: an Invisibility, a Chameleon or a Shadow, normal or true. */
export const hides = (/** @type {any} */ e) => !!e && concealing(buffKind(e));

/** Whether a live entry on a target is a concealment the seat carries over a room's edge with its rounds. */
export const hidingEntry = (/** @type {any} */ a) => !!a && concealing(a.kind) && !a.ended && !a.permanent && a.roundsRemaining > 0;

/** The concealments the record's worn pieces cast while held, by kind: a broken piece casts none. */
export function wornConcealments(/** @type {any} */ sheet, /** @type {Map<number, any> | null | undefined} */ std) {
  const out = [];
  for (const item of sheet?.equip ? equipTableOf(sheet) : []) {
    if (!item || item.currentCondition <= 0) continue;
    for (const e of itemEnchantments(item) ?? []) {
      if (e?.type !== ENCHANTMENT_TYPES.CastWhenHeld) continue;
      for (const fx of std?.get(e.param)?.effects ?? []) if (hides(fx)) out.push(buffKind(fx));
    }
  }
  return out;
}

/** Each seat's last landed blow, from which a worn piece's normal power is down. @type {WeakMap<object, number>} */
const struckAt = new WeakMap();
/** Each seat's concealment as read at one step, so the foes of a room read it once. @type {WeakMap<object, any>} */
const read = new WeakMap();

/**
 * The seat's own blow landed damage: its normal powers end, as its page's end. A cast's and a bottle's go from the
 * server's target; a worn piece's is down for WORN_CONCEAL_BACK_ROUNDS rounds from this blow.
 * @param {any} room the foes' room @param {any} seat @param {number} nowMs
 */
export function unveil(room, seat, nowMs) {
  if (!seat) return;
  struckAt.set(seat, nowMs);
  read.delete(seat);
  const t = room?.spells?.magic?.targetOf?.(seat);
  if (t?.activeEffects?.length) breakNormalPowerConcealment(t);
}

/**
 * What hides the seat at `nowMs`, as the server knows it: `{ invisible, blending, shade }`, from its target's live
 * entries and its worn pieces.
 * @param {any} room the foes' room @param {any} seat @param {number} nowMs
 */
export function concealOf(room, seat, nowMs) {
  const had = read.get(seat);
  if (had?.at === nowMs) return had.is;
  const t = room?.spells?.magic?.targetOf?.(seat) ?? null;
  const back = (struckAt.get(seat) ?? -Infinity) + WORN_CONCEAL_BACK_ROUNDS * ROUND_MS;
  const worn = wornConcealments(seat.sheet, room?.spells?.book).filter((kind) => nowMs >= back || !NORMAL_POWER_CONCEALMENTS.includes(kind));
  const one = { activeEffects: [...(t?.activeEffects ?? []), ...worn.map((kind) => ({ kind }))] };
  const is = Object.freeze({ invisible: isInvisible(one), blending: isBlending(one), shade: isAShade(one) });
  read.set(seat, { at: nowMs, is });
  return is;
}
