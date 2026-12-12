// What a seat's enchanted gear casts on the server's foes. A weapon's Cast When Strikes spell lands when the server
// lands the seat's blow or shot with that weapon, and an item's Cast When Used spell lands from the `cast` frame that
// names the piece. Each comes from the seat's record, and a used piece may come from a take the room granted since: a
// piece neither holds casts nothing here.
import { itemEnchantments, ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { GS_STRIKE_SPELLS_MAX, GS_HIT_DMG_MAX } from '../../src/net/gsWire.js';

/** Health taken to the hundredth, as a cast's verdict tells it (spells.js `_strike`). */
const toHundredths = (/** @type {number} */ value) => Math.round(value * 100) / 100;

/**
 * The enchantment ctx a seat's blow on `foe` is rolled with (formulas.js calculateAttackDamage `enchantCtx`). The
 * weapon's Strikes payload reads its spell from the room's book and lands it on the struck foe as the seat's
 * (RoomSpells.strikeSpell). Every other door stays shut, as it was with no ctx. Each strike spell that took health
 * adds what it took to `strikeDamages`, for the blow's verdict (strikeWords).
 * @param {import('./spells.js').RoomSpells} spells @param {any} seat @param {any} foe
 * @param {number[]} [strikeDamages] the list the blow's strike spells fill
 */
export function strikeCtx(spells, seat, foe, strikeDamages = []) {
  return {
    spellsByIndex: () => spells.book,
    applySpellToTarget: (/** @type {any} */ record, /** @type {any} */ _attacker, /** @type {any} */ target) => {
      if (!record || target !== foe.entity) return;
      const healthBefore = foe.entity.health;
      spells.strikeSpell(seat, foe, record);
      const taken = toHundredths(healthBefore - foe.entity.health);
      if (taken > 0) strikeDamages.push(taken);
    },
  };
}

/**
 * A blow's verdict's word for what its strike spells took (net/gsWire.js readGsBlow): `ss`, each spell's damage in
 * the order they landed. A blow whose spells took nothing says nothing, so an older page reads its verdict unchanged.
 * @param {number[]} strikeDamages what the blow's strike spells took (strikeCtx)
 * @returns {{ ss?: number[] }}
 */
export function strikeWords(strikeDamages) {
  if (!strikeDamages.length) return {};
  return { ss: strikeDamages.slice(0, GS_STRIKE_SPELLS_MAX).map((damage) => Math.min(GS_HIT_DMG_MAX, damage)) };
}

/** Whether a piece carries a Cast When Used enchantment that casts the spell at `spellIndex`. */
export const castsWhenUsed = (/** @type {any} */ item, /** @type {number} */ spellIndex) =>
  (itemEnchantments(item) ?? []).some((e) => e?.type === ENCHANTMENT_TYPES.CastWhenUsed && e.param === spellIndex);

/** Whether a piece carries any Cast When Used enchantment. */
export const castsOnUse = (/** @type {any} */ item) => (itemEnchantments(item) ?? []).some((e) => e?.type === ENCHANTMENT_TYPES.CastWhenUsed);

/**
 * The piece an item's cast names (gsWire.js readGsCast `it`), when it casts that spell when used: the record's piece
 * with its id or at its place, else the piece with its id the room granted the seat since (`granted`, by id). Null for
 * any other, so a forged piece casts nothing.
 * @param {any} sheet @param {import('../../src/net/gsWire.js').GsUsed} it @param {((uid: string) => any)|null} [granted]
 */
export function usedItem(sheet, it, granted = null) {
  const items = Array.isArray(sheet?.items) ? sheet.items : [];
  const item = 'u' in it ? (items.find((x) => x?.uid === it.u) ?? granted?.(it.u)) : items[it.p];
  return item && castsWhenUsed(item, it.s) ? item : null;
}

/** The Soul Trap running on an entity, or null. */
export const liveTrap = (/** @type {any} */ entity) => (entity?.activeEffects ?? []).find((/** @type {any} */ a) => a?.kind === 'soulTrap' && !a.ended) ?? null;
