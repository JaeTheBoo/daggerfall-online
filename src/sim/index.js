// @ts-check
// The game's rules with no renderer, UI, scene host or browser globals. The browser runs
// them for offline play and prediction; the game server runs them as the authority.
// test/sim/boundary.test.js holds the boundary.

/** The simulation's fixed step. */
export const SIM_TICK_HZ = 20;
export const SIM_TICK_MS = 1000 / SIM_TICK_HZ;
