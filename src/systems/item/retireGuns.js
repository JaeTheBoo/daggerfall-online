// @ts-check
// The mend that turns a retired gun into the crossbow that replaced it, and its shot into bolts (the mapping:
// characters/retiredGuns.js). A save's lists are mended as it loads (save/save.js repairItemLists), a piece off the wire
// as it arrives (loot/loot.js wireLootItem), and the item law judges an unmended one as its mend (itemLaw.js). Each mend
// leaves a crossbow as it is, so a second run changes nothing.

import { RETIRED_GUN_ROWS, isRetiredGunTemplate, retiredGunMaterial } from '../../characters/retiredGuns.js';
import { BOLT_TEMPLATE } from '../../characters/crossbowIds.js';
import '../crossbow.js'; // the crossbow's and the bolts' rows: their names and prices
import { templateByIndex, itemBaseValue, materialValue } from './itemTemplates.js';
import { conditionMultipliersByMaterial } from '../../characters/weapons.js';
import { scaleFoundMark } from './foundMark.js';
import { socketsOf, socketCap, unsetGem, SOCKET_EMPTY } from '../loot/lootRarity.js';
import { mintGem } from '../gems.js';
import { setWireMend } from '../loot/loot.js';

/** Does this item still carry an old gun's or its shot's template? */
export const isRetiredGun = (/** @type {any} */ item) => !!item && typeof item === 'object' && isRetiredGunTemplate(item.templateIndex);

/** The old row's base price as the old mint priced it: a gun on the material ladder, its shot flat. */
const oldBase = (/** @type {any} */ row, /** @type {number} */ material) => (row.now === BOLT_TEMPLATE ? row.basePrice : materialValue(row.basePrice, material ?? 0));

/**
 * Mend one item in place: its template, its metal (the crossbow's nearest), the same share of its condition, its price
 * moved by the difference of the two bases, and its name with the new row's in the old one's place. Its tier, lines,
 * records and enchantments stay; a socket past what a crossbow holds is let go, an empty one first, and a gem it held
 * comes back loose. Answers the gems let go, or null when the item was no retired gun.
 * @param {any} item
 * @returns {any[] | null}
 */
export function retireGun(item) {
  if (!isRetiredGun(item) || !Object.isExtensible(item)) return null;
  const row = RETIRED_GUN_ROWS[item.templateIndex];
  const was = Number.isInteger(item.material) ? item.material : undefined;
  const material = retiredGunMaterial(item.templateIndex, was);
  const value = Number.isFinite(item.value) ? Math.max(0, item.value - oldBase(row, was ?? 0)) : null;
  item.templateIndex = row.now;
  item.material = material;
  const name = templateByIndex(row.now)?.name ?? null;
  if (name && typeof item.name === 'string' && item.name.includes(row.name)) item.name = item.name.replace(row.name, name);
  else if (name && item.name == null) item.name = name;
  item.value = (value ?? 0) + itemBaseValue(item);
  // the same share of its condition: a crossbow of the gun's own metal wears from the same pool, so only a metal past
  // Mithril moves it; a magic item's condition is its uses, and stays
  const from = conditionMultipliersByMaterial[was ?? 0] ?? 4,
    to = conditionMultipliersByMaterial[material] ?? 4;
  if (row.now !== BOLT_TEMPLATE && from !== to && !item.magic && !item.artifact && Number.isFinite(item.maxCondition) && item.maxCondition > 0) {
    const max = item.maxCondition,
      pool = Math.max(1, Math.round((max * to) / from));
    if (Number.isFinite(item.currentCondition)) item.currentCondition = Math.round((item.currentCondition * pool) / max);
    scaleFoundMark(item, max, pool);
    item.maxCondition = pool;
  }
  return trimSockets(item);
}

/** Let go of the sockets past what the piece now holds, an empty one before a set one; answers the gems let go. */
function trimSockets(/** @type {any} */ item) {
  const freed = [];
  for (let list = socketsOf(item), cap = socketCap(item); list.length > cap; list = socketsOf(item)) {
    const empty = list.lastIndexOf(SOCKET_EMPTY);
    const at = empty >= 0 ? empty : list.length - 1;
    if (empty < 0) {
      const gem = unsetGem(item, at);
      if (gem) freed.push(mintGem(gem));
    }
    item.sockets = socketsOf(item).filter((/** @type {any} */ _, /** @type {number} */ j) => j !== at);
    delete item.socket;
  }
  return freed.filter(Boolean);
}

/**
 * Mend every retired gun in a list, in place; a gem a socket let go is laid in the same list. Answers how many were
 * mended.
 * @param {any[]} list
 */
export function retireGuns(list) {
  if (!Array.isArray(list)) return 0;
  let n = 0;
  const freed = [];
  for (const it of list) {
    const gems = retireGun(it);
    if (gems) {
      n++;
      freed.push(...gems);
    }
  }
  list.push(...freed);
  return n;
}

/** A mended copy of a retired gun, for a reader that must not write the item (the law, the wire's copy); any other item
 *  as it is. @param {any} item */
export function retiredCopy(item) {
  if (!isRetiredGun(item)) return item;
  const copy = JSON.parse(JSON.stringify(item));
  retireGun(copy);
  return copy;
}
setWireMend(retiredCopy);
