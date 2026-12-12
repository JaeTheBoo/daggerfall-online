// @ts-check
// A harvest of a character's own node (src/net/realm/spawnLaw.js). Its key names the half hour of its home's roll, and
// it carries the home's voucher that the character stood near that roll. The service checks the voucher and works out
// the roll's seed itself, so a page cannot harvest a node its home never rolled. GATHER_SPAWNS says what becomes of a
// node of the day's, which no home rolled: `off` takes it as before, `measure` takes it and logs it, `on` refuses it.
import { spawnSeed, spawnVoucherFresh, spawnVoucherTrue } from '../../src/net/realm/spawnLaw.js';

/** The switch's words: what the service does with a node of the day's. */
export const SPAWNS_MODES = Object.freeze(['off', 'measure', 'on']);

/** The switch as `env` sets it, `off` unless it names another mode. @param {any} env @returns {'off' | 'measure' | 'on'} */
export function spawnsModeOf(env) {
  const mode = String(env?.GATHER_SPAWNS ?? '').trim();
  return mode === 'measure' || mode === 'on' ? mode : 'off';
}

/**
 * The seed a harvest's node on the land rolls with: `{ seed }`, or `{ error }`. A node of the day's rolls with the day,
 * refused `prof-spawn` under `on`. A node of a home's roll needs a voucher the home signed for this account's
 * character `character` and that very roll, signed at most SPAWN_VOUCH_LIFE_S before the harvest's time `at`, else
 * `prof-vouch`. @param {any} env @param {{ id: string }} player @param {string} character
 * @param {{ kind: string, x: number, y: number, day: number, w?: number }} node @param {unknown} voucher @param {number} at
 * @returns {Promise<{ seed: number } | { error: string }>}
 */
export async function harvestSeed(env, player, character, node, voucher, at) {
  if (node.w === undefined) {
    const mode = spawnsModeOf(env);
    if (mode === 'on') return { error: 'prof-spawn' };
    if (mode === 'measure') console.log(`spawns: ${player.id} took a day's ${node.kind}`);
    return { seed: node.day };
  }
  const told = await spawnVoucherTrue(env?.VAULT_KEY, player.id, character, voucher);
  const same = told && told.x === node.x && told.y === node.y && told.d === node.day && told.w === node.w;
  if (!told || !same || !spawnVoucherFresh(told.t, at)) return { error: 'prof-vouch' };
  const seed = await spawnSeed(env?.VAULT_KEY, character, node.x, node.y, node.day, node.w);
  return seed === null ? { error: 'prof-vouch' } : { seed };
}
