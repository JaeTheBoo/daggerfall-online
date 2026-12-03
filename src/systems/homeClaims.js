// @ts-check
// The home's claims mode as its boot told it (realmHome.js: `on`, `log` or `off`). Under `log` the home only writes
// down what it would refuse, so a page path that serves a player differently once the home decides reads
// `homeClaimsOn`: a `log` realm then plays exactly as it did before that path existed.

/** @type {any} the home's session the mode was told with */
let held = null;
/** @type {'on' | 'log' | 'off'} */
let mode = 'off';

/** The mode `claims` a home's boot told for `session`; anything else is `off`. @param {any} session @param {unknown} claims */
export function setHomeClaims(session, claims) {
  held = session ?? null;
  mode = held && (claims === 'on' || claims === 'log') ? claims : 'off';
}

/** Whether the home the page plays through refuses what it cannot prove. */
export const homeClaimsOn = () => mode === 'on' && held != null && !held.lost;

/** Whether the home gives every single piece an id (`on` or `log`). Under `off` it gives none, so no act can name one. */
export const homeNamesPieces = () => mode !== 'off' && held != null && !held.lost;
