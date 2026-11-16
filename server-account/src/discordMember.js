// @ts-check
// What the bot may say of a linked member in the game's own Discord server: their character's name and their highest
// rank, for the {character} and {rank} placeholders of the bot's messages. Only for a member who chose to show their
// DFO profile, only in the game's own server, and only to the bot, through its binding.
import { RANK_TRACK_KEYS } from '../../src/net/rankLaw.js';
import { linkOf } from './pdaLink.js';
import { serverOf } from './pdaTerminal.js';
import { rankTitle } from './ranks.js';
import { listRealm } from './realm.js';
import { isBanned } from './sanctions.js';

/**
 * A linked member's character and highest rank, or `{ linked: false }`.
 * @param {{ db: any, nowS: number }} ctx @param {any} env @param {any} body `{ guildId, discordId }`
 * @param {(url: string, init: any) => Promise<Response>} fetchFn
 * @returns {Promise<{ linked: false } | { linked: true, character: string, rank: string }>}
 */
export async function memberCard(ctx, env, body, fetchFn) {
  const none = /** @type {{ linked: false }} */ ({ linked: false });
  const found = await linkOf(ctx.db, body?.discordId);
  if (!found || Number(found.link.profile_open) !== 1 || isBanned(found.player, ctx.nowS)) return none;
  if (String(body?.guildId ?? '') !== (await serverOf(ctx, env, fetchFn))) return none;
  const characters = await listRealm(ctx, found.player.id);
  const chosen = characters.find((one) => one.id === found.link.char_id) ?? characters[0] ?? null;
  const tiers = await ctx.db
    .prepare('SELECT track, tier FROM rank_tiers WHERE player_id = ?1')
    .bind(found.player.id)
    .all();
  /** @type {{ track: any, tier: number } | null} */
  let best = null;
  for (const row of tiers.results ?? []) {
    const tier = Number(row.tier);
    const order = RANK_TRACK_KEYS.indexOf(row.track);
    if (order < 0) continue;
    if (!best || tier > best.tier || (tier === best.tier && order < RANK_TRACK_KEYS.indexOf(best.track)))
      best = { track: row.track, tier };
  }
  return { linked: true, character: String(chosen?.name ?? ''), rank: best ? rankTitle(best.track, best.tier) : '' };
}
