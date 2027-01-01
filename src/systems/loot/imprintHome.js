// @ts-check
// Which pieces can hold an imprint gem's power: a Rare, and an older Master's work. Both have no Legendary power of their
// own, so a piece has one at most. A leaf beside the ladder: the item law, the powers worn, the judge and the screens
// read this one answer.

/** Whether a piece is an older Master's work: a Legendary of no record, made (its provenance the service's). A newer one
 *  is a Rare like any other. @param {any} item */
export const isMasterWork = (item) =>
  item?.rarity === 'legendary' && !item.legendary && typeof item.provenance === 'string';

/** Whether a piece is of a kind that takes an imprint gem, whatever its group, its sockets and the gem's power.
 *  @param {any} item */
export const takesImprint = (item) => item?.rarity === 'rare' || isMasterWork(item);
