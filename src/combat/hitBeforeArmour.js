// @ts-check
// How much larger a blow was before the struck body's armour cut it: what the combat overhaul notes went into its armour
// and came out. The loot's thorns answer the whole hit and the screen says what the armour stopped. The stock formula's
// armour turns blows aside and never cuts one, so its blows note nothing and count as they landed. A leaf.

/**
 * Notes a blow's damage as it met the armour and as it left it. A blow the armour took whole notes nothing.
 * @param {any} notes the blow's notes @param {number} before @param {number} after
 */
export function noteArmourCut(notes, before, after) {
  if (notes && before > after && after > 0) notes.armourCut = { before, after };
}

/**
 * How many times larger the hit was before armour: at least 1, and 1 for a blow no armour cut.
 * @param {{ armourCut?: { before: number, after: number } } | null | undefined} notes a blow's notes or its resolution
 * @returns {number}
 */
export function beforeArmourTimes(notes) {
  const cut = notes?.armourCut;
  return cut && cut.after > 0 ? Math.max(1, cut.before / cut.after) : 1;
}

/**
 * What armour stopped of a blow that landed `landed`, in whole points: at the foe's own scale, as the damage is.
 * @param {number} landed @param {number} times how many times larger the hit was before armour (beforeArmourTimes)
 * @returns {number}
 */
export const armourStopped = (landed, times) => (landed > 0 && times > 1 ? Math.round(landed * (times - 1)) : 0);
