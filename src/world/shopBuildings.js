// @ts-check
// Which buildings are shops. A leaf: a building's hours and its people ask, and the map's workers reach both without the
// shops' stock behind them.
import { BUILDING_TYPES } from './buildingNames.js';

/** RMBLayout.IsShop, verbatim (the nine stocked storefronts). @param {number} buildingType a BUILDING_TYPES value */
export function isShop(buildingType) {
  return (
    buildingType === BUILDING_TYPES.Alchemist ||
    buildingType === BUILDING_TYPES.Armorer ||
    buildingType === BUILDING_TYPES.Bookseller ||
    buildingType === BUILDING_TYPES.ClothingStore ||
    buildingType === BUILDING_TYPES.FurnitureStore ||
    buildingType === BUILDING_TYPES.GemStore ||
    buildingType === BUILDING_TYPES.GeneralStore ||
    buildingType === BUILDING_TYPES.PawnShop ||
    buildingType === BUILDING_TYPES.WeaponSmith
  );
}
