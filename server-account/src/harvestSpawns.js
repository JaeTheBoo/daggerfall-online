// @ts-check
// A harvest of a character's own node (src/net/realm/spawnLaw.js). Its key names the half hour of its home's roll, and
// it carries the home's voucher that the character stood near that roll. The service checks the voucher and works out
// the roll's seed itself, so a page cannot harvest a node its home never rolled. GATHER_SPAWNS says what becomes of a
// node of the day's, which no home rolled: `off` takes it as before, `measure` takes it and logs it, `on` refuses it and
// logs it.
import { spawnSeed, spawnVoucherFresh, spawnVoucherTrue } from '../../src/net/realm/spawnLaw.js';

/** The switch's words: what the service does with a node of the day's. */
export const SPAWNS_MODES = Object.freeze(['off', 'measure', 'on']);

/** The switch as `env` sets it, `off` unless it names another mode. @param {any} env @returns {'off' | 'measure' | 'on'} */
export function spawnsModeOf(env) {
  const mode = String(env?.GATHER_SPAWNS ?? '').trim();
  return mode === 'measure' || mode === 'on' ? mode : 'off';
}

/**
 * Why voucher `voucher` does not stand for a harvest of `node` at second `at`, or null when it does: `none` sent,
 * `unsigned` when its signature is not the home's for this account's character (`told` null), `another roll` when it
 * is another pixel's, day's or half hour's, `stale` when it was signed too long before.
 * @param {unknown} voucher @param {{ x: number, y: number, d: number, w: number, t: number } | null} told
 * @param {{ x: number, y: number, day: number, w?: number }} node @param {number} at
 * @returns {'none' | 'unsigned' | 'another roll' | 'stale' | null}
 */
function voucherFault(voucher, told, node, at) {
  if (!told) return voucher === undefined || voucher === null ? 'none' : 'unsigned';
  const sameRoll = told.x === node.x && told.y === node.y && told.d === node.day && told.w === node.w;
  if (!sameRoll) return 'another roll';
  return spawnVoucherFresh(told.t, at) ? null : 'stale';
}

/**
 * The seed a harvest's node on the land rolls with: `{ seed }`, or `{ error }`. A node of the day's rolls with the day,
 * refused `prof-spawn` under `on` and logged. A node of a home's roll needs a voucher the home signed for this account's
 * character `character` and that very roll, signed at most SPAWN_VOUCH_LIFE_S before the harvest's time `at`, else
 * `prof-vouch`, its cause logged. `shares` is what the tools equipped at the roll gave it of Rare spawns. @param {any} env @param {{ id: string }} player @param {string} character
 * @param {{ kind: string, x: number, y: number, day: number, w?: number }} node @param {unknown} voucher @param {number} at
 * @returns {Promise<{ seed: number, shares?: number[] } | { error: string }>}
 */
export async function harvestSeed(env, player, character, node, voucher, at) {
  if (node.w === undefined) {
    const mode = spawnsModeOf(env);
    if (mode === 'on') {
      console.log(`spawns: ${player.id} refused a day's ${node.kind}`);
      return { error: 'prof-spawn' };
    }
    if (mode === 'measure') console.log(`spawns: ${player.id} took a day's ${node.kind}`);
    return { seed: node.day };
  }
  const told = await spawnVoucherTrue(env?.VAULT_KEY, player.id, character, voucher);
  const fault = voucherFault(voucher, told, node, at);
  if (fault) {
    console.log(`spawns: ${player.id} voucher refused (${fault}) for a ${node.kind} at ${node.x},${node.y}`);
    return { error: 'prof-vouch' };
  }
  const seed = await spawnSeed(env?.VAULT_KEY, character, node.x, node.y, node.day, node.w);
  return seed === null ? { error: 'prof-vouch' } : { seed, shares: told?.s };
}
