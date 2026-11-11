// @ts-check
// The instruments' item rows, a leaf: instrumentItems.js registers them, and the item law (systems/item/itemLaw.js)
// reads them beside the registry, as the account service loads none of the play, the voices or the pictures that the
// items' home pulls in. It imports only the instruments' numbers.
import {
  LUTE_TEMPLATE,
  FLUTE_TEMPLATE,
  RECORDER_TEMPLATE,
  TAMBOURINE_TEMPLATE,
  INSTRUMENT_ARCHIVE,
} from './instrumentIds.js';

/** A row in DFU's ItemTemplates.txt columns. Rarity gates a shelf: none below a shop of that quality, and fewer the
 *  rarer (DaggerfallLoot.cs's custom loop). */
const row = (index, name, baseWeight, basePrice, rarity, record) =>
  Object.freeze({
    index,
    name,
    baseWeight,
    hitPoints: 400,
    capacityOrTarget: 0,
    basePrice,
    enchantmentPoints: 0,
    rarity,
    variants: 0,
    drawOrderOrEffect: 0,
    isBluntWeapon: false,
    isLiquid: false,
    isOneHanded: false,
    isIngredient: false,
    worldTextureArchive: INSTRUMENT_ARCHIVE,
    worldTextureRecord: record,
    playerTextureArchive: 0,
    playerTextureRecord: 0,
    stackable: false,
  });

export const INSTRUMENT_TEMPLATES = Object.freeze([
  row(LUTE_TEMPLATE, 'Lute', 1.5, 180, 12, 0),
  row(FLUTE_TEMPLATE, 'Flute', 0.3, 60, 8, 1),
  row(RECORDER_TEMPLATE, 'Recorder', 0.2, 35, 6, 2),
  row(TAMBOURINE_TEMPLATE, 'Tambourine', 0.6, 45, 6, 3),
]);
