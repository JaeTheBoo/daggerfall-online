// @ts-check
// Regional tables as staff save them (src/net/regionalNodes.js regionalTablesOf), built for a test: a region's
// resources, each with its chance and climates, and the tables as the database hands them back.

/** `tables` as JSON carries them, as the database hands them back. @param {unknown} tables */
export const asSaved = (tables) => JSON.parse(JSON.stringify(tables));

/** A vein's ore or metal held at `chance` on `climates`. @param {string} material @param {number} chance @param {number[]} climates */
export const oreAt = (material, chance, climates) => ({ kind: 'vein', material, chance, climates });
/** A tree's log held at `chance` on `climates`. @param {string} material @param {number} chance @param {number[]} climates */
export const woodAt = (material, chance, climates) => ({ kind: 'tree', material, chance, climates });
/** A herb (a plant template) held at `chance` on `climates`. @param {number} herb @param {number} chance @param {number[]} climates */
export const herbAt = (herb, chance, climates) => ({ kind: 'herb', herb, chance, climates });

/**
 * Saved tables where `region` alone holds `resources`, at the Surveyor's raise `surveyor`.
 * @param {number} region @param {object[]} resources @param {number} [surveyor]
 */
export const regionHolding = (region, resources, surveyor = 2) => ({ surveyor, regions: [{ region, resources }] });

/** Saved tables where no region holds anything. @param {number} [surveyor] */
export const nothingRegional = (surveyor = 2) => ({ surveyor, regions: [] });
