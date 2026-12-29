// @ts-check
// Renown under `ownMode` `skills:server`, as this service's OWN_MODE says it.
// A realm character's Renown then comes from the kills the game server credited it with. The home that holds the
// character tells them here (VAULT_RENOWN_PATH), under the checkout it holds, and this service prices each kill
// itself, read against the Renown its own track holds (src/net/renown.js renownKillXp). The page's report credits
// nothing: it is answered with the track as it stands, so its bar and level show the server's count.
import { VAULT_RENOWN_KILLS_MAX } from '../../src/net/realm/vaultWire.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { renownKillXp, renownForXp, renownRidOf, renownPartyXp, RENOWN_XP_REPORT_MAX } from '../../src/net/renown.js';
import { renownQuestXp } from '../../src/net/renown.js';
import { killPartiesOk, killRegionsOk, killSharesOk, KILL_SHARE_WHOLE } from '../../src/net/realm/killRenown.js';
import { sharedReward } from '../../src/systems/packGrowth.js';
import { reportRenownXp, renownTrackOf, renownCharacterOk } from './renownTracks.js';
import { creditRenown } from './seatInfluence.js';

// realm.js's lease shape, as fallSnap.js restates it
const LEASE_RE = /^[0-9a-f]{32}$/;
/** The highest foe level a kill may name: past the Renown's own reading, so a level is never refused for its size. */
const KILL_LEVEL_MAX = 1000;

/**
 * The skills' mode OWN_MODE sets, read as src/net/realm/ownedFields.js ownModesOf reads it: the last word that names
 * the skills or every group with a mode it may take. Restated so the Worker does not bundle the owned copy's law.
 * @param {unknown} text
 */
export function skillsModeOf(text) {
  let mode = 'page';
  for (const w of String(text ?? '').split(',').map((x) => x.trim()).filter(Boolean)) {
    const [g, m] = w.includes(':') ? w.split(':', 2).map((x) => x.trim()) : ['*', w];
    if ((g === '*' && (m === 'page' || m === 'measure')) || (g === 'skills' && ['page', 'measure', 'server'].includes(m))) mode = m;
  }
  return mode;
}

/** Whether a realm character's Renown is the game server's here. @param {any} env */
export const renownServed = (env) => skillsModeOf(env?.OWN_MODE) === 'server';

/** Whether `c` names a realm character, the only kind a home holds. @param {unknown} c */
export const renownRealmOf = (c) => typeof c === 'string' && REALM_CHARACTER_RE.test(c);

/** What a page's report asked, within a report's bound: the villain meter is lowered by it as before. @param {unknown} xp */
export const renownAsked = (xp) => (Number.isSafeInteger(xp) && /** @type {number} */ (xp) > 0 ? Math.min(/** @type {number} */ (xp), RENOWN_XP_REPORT_MAX) : 0);

/**
 * The page's report while the Renown is the server's: nothing credited, the track answered as it stands. `served` says
 * why, so the page does not read a credit of nothing as the hour's bound.
 * @param {any} ctx `{ db }` @param {{ id: string }} player @param {unknown} character
 */
export async function renownPageReport(ctx, player, character) {
  if (!renownCharacterOk(character)) return { error: 'renown-character' };
  const xp = (await renownTrackOf(ctx, player.id, /** @type {string} */ (character)))?.xp ?? 0;
  return { character, xp, level: renownForXp(xp), credited: 0, rose: false, served: true };
}

/** A telling's quests, each the character's level when it was won: none, or some, each a whole level. @param {unknown} qs */
const questLevelsOk = (qs) =>
  qs === undefined ||
  (Array.isArray(qs) && qs.length >= 1 && qs.length <= VAULT_RENOWN_KILLS_MAX && qs.every((v) => Number.isSafeInteger(v) && v >= 1 && v <= KILL_LEVEL_MAX));

/**
 * What a telling credited, laid on its kills in their order and summed by the region each was earned in: kept for
 * the character's war guild where it pledged a seat there, as a page's report with its region was (creditRenown).
 * @param {any} ctx @param {any} env @param {string} account @param {string} character @param {number[]} each
 * @param {number[]} regions @param {number} credited
 */
async function regionShares(ctx, env, account, character, each, regions, credited) {
  /** @type {Map<number, number>} */
  const by = new Map();
  let left = credited;
  each.forEach((x, i) => {
    const take = Math.min(x, left);
    left -= take;
    if (take > 0 && regions[i] >= 0) by.set(regions[i], (by.get(regions[i]) ?? 0) + take);
  });
  if (!by.size) return;
  const player = await ctx.db.prepare('SELECT * FROM players WHERE id = ?1').bind(account).first();
  if (!player) return;
  for (const [region, xp] of by) await creditRenown(ctx, player, env, { character, region, xp: Math.min(xp, RENOWN_XP_REPORT_MAX) });
}

/**
 * THE KILLS A HOME TELLS: `{ id, lease, epoch, l, p?, g?, s?, qs?, rid }`: `l` the level of each foe the game server
 * credited, `p` the party each paid for (1 alone), `g` the region of each (-1 for none), `s` the
 * share of its Renown each pays, in thousandths, `qs` the character's level at
 * each quest won whose steps the server saw. Each is priced as the page prices it, with no bound of a report or an
 * hour; the cap and a repeat by `rid` stand. The checkout's account gets its war guild's share by `g`. Answers
 * `{ ok, credited, level, rose }` or `{ error }`: 'not-found' while the Renown is the page's, 'body', or 'stale'.
 * @param {any} ctx `{ db, nowS }` @param {any} env @param {any} body
 */
export async function vaultRenown(ctx, env, body) {
  if (!renownServed(env)) return { error: 'not-found' };
  const { id, lease, epoch, l, p, g, s, qs, rid } = body ?? {};
  if (!renownRealmOf(id) || typeof lease !== 'string' || !LEASE_RE.test(lease) || !Number.isSafeInteger(epoch) || epoch < 0)
    return { error: 'body' };
  if (!questLevelsOk(qs) || !Array.isArray(l) || !(l.length || qs) || l.length > VAULT_RENOWN_KILLS_MAX) return { error: 'body' };
  if (!l.every((v) => Number.isSafeInteger(v) && v >= 0 && v <= KILL_LEVEL_MAX) || !renownRidOf(rid)) return { error: 'body' };
  if (!killPartiesOk(p, l.length) || !killRegionsOk(g, l.length) || !killSharesOk(s, l.length)) return { error: 'body' };
  const row = await ctx.db
    .prepare('SELECT player FROM realm_characters WHERE id = ?1 AND lease = ?2 AND lease_epoch = ?3 AND lease_home = 1 AND dead_at IS NULL')
    .bind(id, lease, epoch)
    .first();
  if (!row) return { error: 'stale' };
  const player = { id: String(row.player) };
  const renown = renownForXp((await renownTrackOf(ctx, player.id, id))?.xp ?? 0);
  const each = l.map((lv, i) => sharedReward(renownPartyXp(renownKillXp(lv, renown), p?.[i] ?? 1), (s?.[i] ?? KILL_SHARE_WHOLE) / KILL_SHARE_WHOLE));
  const xp = each.reduce((n, x) => n + x, 0) + (qs ?? []).reduce((n, lv) => n + renownQuestXp(lv, renown), 0);
  if (xp < 1) return { ok: true, credited: 0 };
  const r = await reportRenownXp(ctx, player, { character: id, xp, rid, hourly: false });
  if ('error' in r) return { ok: true, credited: 0, full: true };
  if (g && r.credited > 0 && !r.repeat) await regionShares(ctx, env, player.id, id, each, g, r.credited);
  return { ok: true, credited: r.credited, level: r.level, rose: r.rose };
}
