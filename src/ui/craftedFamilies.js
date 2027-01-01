// @ts-check
// The families of crafted pieces as the Market and the Work tab list them, each with the words a player reads.
import { CRAFTED_FAMILIES } from '../net/marketLaw.js';
import { SOCKET_KIT_FAMILY } from '../net/recipeLaw.js';
import { t } from '../systems/textManager.js';

/** The families in the Market's order, each `[id, words]`, in the player's language as they are read.
 *  @returns {[string, string][]} */
export const craftedFamilies = () =>
  CRAFTED_FAMILIES.map(([id, words]) => [
    id,
    id === SOCKET_KIT_FAMILY ? t('prof.page.jewel.tab.kits', 'Socket Kits') : words,
  ]);
