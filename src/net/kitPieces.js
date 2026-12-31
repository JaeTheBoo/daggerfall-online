// @ts-check
// A character's pieces as the account service's judge reads them for a kit's might (net/kitMight.js): the lines a piece
// carries, and the most that pieces worn at once sum to. It imports only what the account Worker bundles.
import { EQUIP_SLOTS } from '../characters/paperdoll/paperdoll.js';
import { equipTableOf, getEquipSlot } from '../systems/equip.js';
import { readLines, validAffix } from '../systems/loot/lootRarity.js';

/** @param {number[]} numbers */
export const sumOf = (numbers) => numbers.reduce((sum, number) => sum + number, 0);

/** A piece's valid lines of kind `id`, as its card reads them. @param {any} piece @param {string} id @returns {any[]} */
export const kindLinesOf = (piece, id) => readLines(piece).filter((line) => validAffix(line) && line.id === id);

/** The places a piece is worn in, as the equip table chooses them: none, one, or a pair's two (rings, bracers).
 *  @param {any} piece @returns {number[]} */
export function placesOf(piece) {
  const wearer = {};
  const first = getEquipSlot(wearer, piece);
  if (!Number.isInteger(first) || first === EQUIP_SLOTS.None) return [];
  equipTableOf(wearer)[first] = piece;
  const second = getEquipSlot(wearer, piece);
  return Number.isInteger(second) && second !== EQUIP_SLOTS.None && second !== first ? [first, second] : [first];
}

/**
 * The most that `valueOf` sums to over pieces worn at once: in each place its best pieces, as many as it holds, and a
 * Legendary once. Each place is read apart, so this is never under what one kit wears.
 * @param {any[]} pieces @param {(piece: any) => number} valueOf
 */
export function wornBest(pieces, valueOf) {
  /** @type {Map<string, { places: number, rows: { value: number, piece: any }[] }>} */
  const byPlace = new Map();
  for (const piece of pieces) {
    const places = placesOf(piece);
    const value = valueOf(piece);
    if (!places.length || !(value > 0)) continue;
    const key = places.join(',');
    const row = byPlace.get(key) ?? { places: places.length, rows: [] };
    row.rows.push({ value, piece });
    byPlace.set(key, row);
  }
  let total = 0;
  for (const { places, rows } of byPlace.values()) {
    const seen = new Set();
    let taken = 0;
    for (const { value, piece } of rows.sort((a, b) => b.value - a.value)) {
      const legendary = piece?.rarity === 'legendary' ? piece.legendary : null;
      if (taken >= places || (legendary && seen.has(legendary))) continue;
      if (legendary) seen.add(legendary);
      total += value;
      taken++;
    }
  }
  return total;
}
