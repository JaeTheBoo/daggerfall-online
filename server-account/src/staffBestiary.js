// @ts-check
// The staff page's Bestiary (staff/app/bestiaryTab.js): every enemy's drops, metals and strength as the build measured
// them (tools/bestiary/buildBestiary.mjs). It holds no player's data. It is a staff door all the same, so the exact
// rates stay with the members whose grant names it (staffAccess.js).

export const BESTIARY_ROUTES = Object.freeze(['/v1/staff/bestiary']);

/** @type {Promise<any> | null} */
let loading = null;

/** The build's file, read once an isolate, on the first request that asks for it. */
export function staffBestiary() {
  loading ??= import('./staffBestiaryData.json', { with: { type: 'json' } }).then((module) => module.default);
  return loading;
}
