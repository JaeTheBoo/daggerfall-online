// @ts-check
// The page's doors to its derived store, handed from dataSource.js to the kept answers (firstVisitStore.js). The kept
// answers cannot import dataSource.js, not even late: it would put the whole game into every worker that reaches one of
// their modules. A leaf, since the page's first script reaches dataSource.js.

/**
 * @typedef {{ loadDerivedValue(key: string): Promise<any>, storeDerivedValue(key: string, value: any): Promise<any>, sweepDerived(stale: (key: any) => boolean): Promise<any> }} DerivedDoors
 */
/** @type {DerivedDoors | null} */
let doors = null;

/** Hand the doors over: dataSource.js does it as it loads. @param {DerivedDoors | null} opened */
export function openDerivedDoors(opened) {
  doors = opened;
}

/** The doors, or null on a page or a worker that never loaded dataSource.js. */
export const derivedDoors = () => doors;
