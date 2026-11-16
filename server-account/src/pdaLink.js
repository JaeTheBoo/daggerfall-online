// @ts-check
// A game account linked to a Discord user. A link is a way in (the website signs an account in with it), so only
// Discord's own sign-in makes one: the website's trip (discordSite.js) or the bot's (discordOauth.js), each begun by an
// account that proved its password. Both end in writeLink.
//
// A Discord user holds one account and an account one Discord user. A Discord user another account holds is not taken;
// an account's own old link gives way to its new one. The account is told in its game mailbox each time.
import { accountKind, displayName } from './accounts.js';
import { POST_SENDER } from '../../src/net/postLaw.js';

/** Each kind of direct message, by its bit in `discord_links.dm`, with the words its switch is shown with. */
export const NOTICE_KINDS = Object.freeze({
  mail: Object.freeze({ bit: 1, label: 'Letters', hint: 'A letter arrives' }),
  post: Object.freeze({ bit: 2, label: 'Developers’ post', hint: 'A piece arrives, perhaps with an item' }),
  market: Object.freeze({ bit: 4, label: 'Market', hint: 'Something of yours sells' }),
  exp: Object.freeze({ bit: 8, label: 'Expeditions', hint: 'A revenant comes back or meets trouble' }),
  guild: Object.freeze({ bit: 16, label: 'Guild', hint: 'An invitation or a request' }),
  polls: Object.freeze({ bit: 32, label: 'Polls', hint: 'A new poll opens' }),
  feedback: Object.freeze({ bit: 64, label: 'Feedback', hint: 'The staff answer your feedback' }),
  sea: Object.freeze({ bit: 128, label: 'The sea', hint: 'Another player attacks your ship' }),
});
/** Direct messages a new link wants: every kind. Reminders of world events are asked for one by one. */
export const LINK_DM_DEFAULT = Object.values(NOTICE_KINDS).reduce((n, k) => n | k.bit, 0);
/** Whether a link wants a kind of direct message. @param {any} link @param {keyof typeof NOTICE_KINDS} kind */
export const wantsDm = (link, kind) => (Number(link?.dm) & NOTICE_KINDS[kind].bit) !== 0 && Number(link?.dm_dead) !== 1;
const SNOWFLAKE_RE = /^\d{5,25}$/;

/** Whether this service can link through Discord's own sign-in: it seals the state, and the bot runs the sign-in. @param {any} env */
export const oauthLinkOn = (env) =>
  String(env?.IDENTITY_PRIVATE_KEY ?? '').length > 0 && /^https:\/\/[^\s/]+$/.test(String(env?.BOT_URL ?? ''));

/** What the game shows of an account's link. @param {{ db: any }} ctx @param {any} player @param {any} [env] */
export async function discordLinkView({ db }, player, env) {
  const row = await db
    .prepare('SELECT discord_name, linked_at FROM discord_links WHERE player_id = ?1')
    .bind(player.id)
    .first();
  return {
    linked: !!row,
    name: row ? String(row.discord_name || '') : null,
    linkedAt: row ? Number(row.linked_at) : null,
    canLink: accountKind(player) === 'linked',
    signIn: oauthLinkOn(env),
  };
}

/** The Discord user's name as an interaction carries it: the unique username, never a nickname. @param {any} user */
export const discordNameOf = (user) => String(user?.username ?? '').slice(0, 40);

/** The in-game letter that tells an account its link changed. `afterInsert`: sent only when the statement before it in
 *  the batch changed a row, so a link that lost a race to another press is not told twice. */
function linkLetter(/** @type {any} */ db, /** @type {string} */ playerId, /** @type {string} */ batch, subject, words, nowS, afterInsert = false) {
  return db
    .prepare(
      `INSERT OR IGNORE INTO server_post (id, to_id, batch, sender, subject, body, item, sent_at, ware)
       SELECT lower(hex(randomblob(12))), ?1, ?2, ?3, ?4, ?5, NULL, ?6, NULL${afterInsert ? ' WHERE changes() = 1' : ''}`,
    )
    .bind(playerId, batch.slice(0, 48), POST_SENDER, subject, words, nowS);
}

/**
 * Link an account to the Discord user its owner signed in to Discord as, by whichever door. A Discord user another
 * account holds is refused (`discord-taken`); the account's own old link gives way, and what waited on it goes with it.
 * Answers `{ ok, player, name, was }` (`was`: the Discord user the account was linked to before, or null), or `{ error }`.
 * @param {{ db: any, nowS: number }} ctx @param {any} player @param {any} user Discord's user object
 */
export async function writeLink(ctx, player, user) {
  const discordId = String(user?.id ?? '');
  if (!SNOWFLAKE_RE.test(discordId)) return { error: 'discord' };
  const name = discordNameOf(user);
  const before = await ctx.db
    .prepare('SELECT discord_id, player_id FROM discord_links WHERE discord_id = ?1 OR player_id = ?2')
    .bind(discordId, player.id)
    .all();
  const rows = before?.results ?? [];
  if (rows.some((r) => r.discord_id === discordId && r.player_id !== player.id)) return { error: 'discord-taken' };
  const old = rows.find((r) => r.player_id === player.id && r.discord_id !== discordId)?.discord_id ?? null;
  await ctx.db.batch([
    // the old link gives way only where the new one can stand: one another account took meanwhile moves nothing
    ctx.db
      .prepare(
        'DELETE FROM discord_links WHERE player_id = ?1 AND discord_id != ?2 AND NOT EXISTS (SELECT 1 FROM discord_links WHERE discord_id = ?2 AND player_id != ?1)',
      )
      .bind(player.id, discordId),
    ctx.db
      .prepare(
        `INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at, dm, mail_seen, post_seen, sale_seen, invite_seen)
         VALUES (?1, ?2, ?3, ?4, ?5, ?4, ?4, ?4, ?4) ON CONFLICT DO NOTHING`,
      )
      .bind(discordId, player.id, name, ctx.nowS, LINK_DM_DEFAULT),
    linkLetter(
      ctx.db,
      player.id,
      `discord-link-${discordId}-${ctx.nowS}`,
      'Linked to Discord',
      `Your account is now linked to the Discord user ${name || discordId}. If this was not you, unlink it from Account, then change your password.`,
      ctx.nowS,
      true,
    ),
    ctx.db.prepare('UPDATE discord_links SET discord_name = ?3 WHERE discord_id = ?1 AND player_id = ?2').bind(discordId, player.id, name),
  ]);
  const stands = await ctx.db
    .prepare('SELECT 1 AS one FROM discord_links WHERE discord_id = ?1 AND player_id = ?2')
    .bind(discordId, player.id)
    .first();
  if (!stands) return { error: 'discord-taken' };
  // a notice queued for the old pairing would tell the wrong person; reminders are a Discord user's own
  if (old) {
    await ctx.db.batch([
      ctx.db.prepare('DELETE FROM discord_notices WHERE discord_id = ?1 AND sent_at IS NULL').bind(old),
      ctx.db.prepare('DELETE FROM discord_reminders WHERE discord_id = ?1').bind(old),
    ]);
  }
  return { ok: true, player, name, was: old };
}

/** The account linked to a Discord user, its player row whole, with the link's own columns beside it. @param {any} db @param {unknown} discordId */
export async function linkOf(db, discordId) {
  const id = String(discordId ?? '');
  if (!SNOWFLAKE_RE.test(id)) return null;
  const link = await db.prepare('SELECT * FROM discord_links WHERE discord_id = ?1').bind(id).first();
  if (!link) return null;
  const player = await db.prepare('SELECT * FROM players WHERE id = ?1').bind(link.player_id).first();
  return player ? { link, player } : null;
}

/** The Discord user linked to an account, or null. @param {any} db @param {string} playerId */
export async function discordOfPlayer(db, playerId) {
  return db.prepare('SELECT * FROM discord_links WHERE player_id = ?1').bind(playerId).first();
}

/** Unlinked from either side: the game's account page or the PDA's settings. @param {{ db: any, nowS: number }} ctx @param {string} playerId */
export async function unlinkDiscord(ctx, playerId) {
  const gone = await ctx.db
    .prepare('DELETE FROM discord_links WHERE player_id = ?1 RETURNING discord_id')
    .bind(playerId)
    .first();
  if (!gone) return { error: 'not-linked' };
  await ctx.db.prepare('DELETE FROM discord_notices WHERE discord_id = ?1 AND sent_at IS NULL').bind(gone.discord_id).run();
  await ctx.db.prepare('DELETE FROM discord_reminders WHERE discord_id = ?1').bind(gone.discord_id).run();
  return { ok: true, discordId: String(gone.discord_id) };
}

/** A name shown for a linked account. */
export const linkedName = (/** @type {any} */ player) => displayName(player);
