// @ts-check
// An account's own standing, and its appeal. A banned or muted account sees what stands against it and may appeal
// that sanction once, in its own words; staff answer it in the panel, and granting it lifts the sanction through the
// same act every other door uses. These doors open to a banned account: they are how it is heard.
import { mintId, displayName, overRate, clearRate } from './accounts.js';
import { verifyPassword } from './passwordPepper.js';
import { modAct } from './safety.js';
import { isBanned, bannedUntil, HISTORY_MAX } from './sanctions.js';
import { sendCard, md } from './discord.js';
import { siteUrl } from './discordSite.js';
import { visibleText } from '../../src/net/wire.js';

/** An appeal's fewest and most characters. */
export const APPEAL_MIN = 20;
export const APPEAL_MAX = 1500;
/** A staff answer's most characters. */
export const APPEAL_ANSWER_MAX = 500;
/** Appeals one account may file in a window, whatever becomes of them. The window is half a day: a rate row is kept a day. */
export const APPEALS_A_WINDOW = 2;
export const APPEAL_WINDOW_S = 12 * 3600;
/** Appeals one page of the panel's list holds, and the clock tells the moderators' channel a firing. */
export const APPEALS_PAGE = 25;
export const APPEALS_TOLD_A_FIRING = 3;

export { APPEAL_ROUTES, APPEAL_STATUS } from './siteRoutes.js';

/** Whether appeals are taken: the `APPEALS` switch. @param {any} env */
export const appealsOn = (env) => env?.APPEALS === 'on';

const mutedUntil = (/** @type {any} */ row) => (Number.isSafeInteger(row?.muted_until) ? row.muted_until : 0);

/** An appeal's words as kept: what a player's words may carry, each run of white space one space, line breaks kept. @param {unknown} text */
export function appealText(text) {
  if (typeof text !== 'string') return '';
  return text
    .slice(0, APPEAL_MAX * 4)
    .split(/\r?\n/)
    .map((line) => visibleText(line).replace(/\s+/g, ' ').trim())
    .join('\n')
    .replace(/\n{3,}/g, '\n\n')
    .trim();
}

/** The sanction that stands against an account now: a ban before a mute, or null. @param {any} player @param {number} nowS */
export function standingSanction(player, nowS) {
  if (isBanned(player, nowS)) return { kind: 'ban', until: bannedUntil(player), reason: player.ban_reason ?? null };
  if (mutedUntil(player) > nowS) return { kind: 'mute', until: mutedUntil(player), reason: null };
  return null;
}

const appealShown = (/** @type {any} */ row) =>
  row ? { id: row.id, kind: row.kind, status: row.status, text: row.text, createdAt: row.created_at, answer: row.answer ?? null, answeredAt: row.answered_at ?? null } : null;

/** The newest act of `kind` against an account: the sanction an appeal answers. */
const lastAction = (/** @type {any} */ db, /** @type {string} */ playerId, /** @type {string} */ kind) =>
  db.prepare('SELECT id, at FROM mod_actions WHERE target = ? AND kind = ? AND void_at IS NULL ORDER BY id DESC LIMIT 1').bind(playerId, kind).first();

/**
 * An account's standing, for its own eyes: what stands against it, its record without the names of who acted, its
 * newest appeal, whether it may appeal now, and whether it asked to be deleted.
 * @param {any} ctx @param {any} env @param {any} player
 */
export async function standingOf(ctx, env, player) {
  const { db, nowS } = ctx;
  const [history, appeal, deletion] = await db.batch([
    db.prepare("SELECT kind, at, until, reason FROM mod_actions WHERE target = ? AND void_at IS NULL AND kind != 'dismiss' ORDER BY id DESC LIMIT ?").bind(player.id, HISTORY_MAX),
    db.prepare('SELECT * FROM appeals WHERE player_id = ? ORDER BY created_at DESC LIMIT 1').bind(player.id),
    db.prepare('SELECT due_at FROM account_deletions WHERE player_id = ? AND erased_at IS NULL').bind(player.id),
  ]);
  const stands = standingSanction(player, nowS);
  const newest = appeal?.results?.[0] ?? null;
  const action = stands && appealsOn(env) ? await lastAction(db, player.id, stands.kind) : null;
  const answered = !!newest && newest.action_id != null && newest.action_id === (action?.id ?? null);
  return {
    sanction: stands,
    history: (history?.results ?? []).map((/** @type {any} */ row) => ({ kind: row.kind, at: row.at, until: row.until ?? null, reason: row.reason ?? null })),
    appeal: appealShown(newest),
    appeals: appealsOn(env),
    canAppeal: appealsOn(env) && !!stands && newest?.status !== 'open' && !answered,
    deletion: deletion?.results?.[0] ? { dueAt: deletion.results[0].due_at } : null,
  };
}

/**
 * File an appeal against the sanction that stands. Answers `{ appeal }`, or `appeals-off`, `appeal-none` (nothing
 * stands), `appeal-open` (one waits), `appeal-answered` (this sanction was appealed), `appeal-short`, `appeal-long`.
 * @param {any} ctx @param {any} env @param {any} player @param {{ text?: unknown }} body
 */
export async function fileAppeal(ctx, env, player, body) {
  const { db, nowS, rand } = ctx;
  if (!appealsOn(env)) return { error: 'appeals-off' };
  const stands = standingSanction(player, nowS);
  if (!stands) return { error: 'appeal-none' };
  const text = appealText(body?.text);
  const size = [...text].length;
  if (size < APPEAL_MIN) return { error: 'appeal-short' };
  if (size > APPEAL_MAX) return { error: 'appeal-long' };
  const action = await lastAction(db, player.id, stands.kind);
  const before = await db.prepare("SELECT status, action_id FROM appeals WHERE player_id = ? AND (status = 'open' OR action_id IS ?) LIMIT 1").bind(player.id, action?.id ?? null).first();
  if (before) return { error: before.status === 'open' ? 'appeal-open' : 'appeal-answered' };
  if (await overRate(ctx, `appeal:${player.id}`, APPEALS_A_WINDOW, APPEAL_WINDOW_S)) return { error: 'rate' };
  const id = mintId(rand);
  const kept = await db
    .prepare(
      `INSERT INTO appeals (id, player_id, kind, action_id, text, created_at) SELECT ?1, ?2, ?3, ?4, ?5, ?6
       WHERE NOT EXISTS (SELECT 1 FROM appeals WHERE player_id = ?2 AND (status = 'open' OR action_id IS ?4))`,
    )
    .bind(id, player.id, stands.kind, action?.id ?? null, text, nowS)
    .run();
  if (!kept?.meta?.changes) return { error: 'appeal-open' };
  return { appeal: { id, kind: stands.kind, status: 'open', text, createdAt: nowS, answer: null, answeredAt: null } };
}

/**
 * THE DOOR A BANNED ACCOUNT KNOCKS AT. A banned account is given no session, so it proves its username and password
 * here, as a sign-in does and under the same count of tries. Answers its standing; with `text`, files its appeal
 * first. An account that is not banned is told to sign in (`not-banned`).
 * @param {any} ctx @param {any} env @param {{ handle?: unknown, password?: unknown, text?: unknown }} body
 */
export async function bannedDoor(ctx, env, body) {
  const { db, nowS } = ctx;
  const lower = String(body?.handle ?? '').toLowerCase();
  if (await overRate(ctx, `login:${lower}`)) return { error: 'rate' };
  const player = lower ? await db.prepare('SELECT * FROM players WHERE handle_lc = ?').bind(lower).first() : null;
  const ok = await verifyPassword(body?.password, player?.password ?? null, { subtle: ctx.subtle });
  if (!player || !ok) return { error: 'bad-login' };
  await clearRate(ctx, `login:${lower}`);
  if (!isBanned(player, nowS)) return { error: 'not-banned' };
  if (body.text !== undefined) {
    const filed = await fileAppeal(ctx, env, player, body);
    if ('error' in filed) return filed;
  }
  return standingOf(ctx, env, player);
}

/**
 * THE PANEL'S APPEAL DOORS (behind a staff session, staff.js). The list is every member's to read. An answer grants
 * or upholds: granting lifts the sanction through the moderators' one act, so who may lift what is asked there.
 * @param {any} ctx @param {any} env @param {string} path @param {any} body @param {{ player: any, role: string }} who
 * @param {(act: string, target?: string|null, detail?: object|null, how?: object) => any} audit
 */
export async function staffAppeals(ctx, env, path, body, who, audit) {
  const { db, nowS } = ctx;
  const me = who.player;
  if (path === '/v1/staff/appeals') {
    const all = body.all === true;
    const from = Number.isSafeInteger(body.from) && body.from > 0 ? body.from : 0;
    const rows =
      (
        await db
          .prepare(
            `SELECT a.*, p.handle, p.guest_name, p.banned_until, p.ban_reason, p.banned_by, p.muted_until, m.actor AS made_by FROM appeals a JOIN players p ON p.id = a.player_id
             LEFT JOIN mod_actions m ON m.id = a.action_id
             WHERE (?1 = 1 OR a.status = 'open') ORDER BY a.status = 'open' DESC, a.created_at DESC LIMIT ?2 OFFSET ?3`,
          )
          .bind(all ? 1 : 0, APPEALS_PAGE + 1, from)
          .all()
      )?.results ?? [];
    await audit('appeals-read', null, { all }, { onceIn: 10 * 60 }).run();
    return {
      appeals: rows.slice(0, APPEALS_PAGE).map((/** @type {any} */ row) => ({
        ...appealShown(row),
        player: row.player_id,
        name: displayName(row),
        sanction: standingSanction(row, nowS),
        mine: row.kind === 'ban' && (row.made_by ?? row.banned_by) === me.id,
        answeredBy: row.answered_name ?? null,
      })),
      next: rows.length > APPEALS_PAGE ? from + APPEALS_PAGE : null,
    };
  }
  if (path !== '/v1/staff/appeal/answer') return { error: 'not-found' };
  if (typeof body.id !== 'string' || typeof body.grant !== 'boolean') return { error: 'body' };
  const answer = appealText(body.answer).slice(0, APPEAL_ANSWER_MAX);
  const row = await db
    .prepare("SELECT a.*, p.banned_by, m.actor AS made_by FROM appeals a JOIN players p ON p.id = a.player_id LEFT JOIN mod_actions m ON m.id = a.action_id WHERE a.id = ? AND a.status = 'open'")
    .bind(body.id)
    .first();
  if (!row) return { error: 'no-appeal' };
  // The appeal answers one sanction. It is still the one in question only while no newer one of its kind stands.
  const newest = await lastAction(db, row.player_id, row.kind);
  const same = row.action_id == null || newest?.id === row.action_id;
  // An appeal is a second look: whoever made the sanction may take it back, and may not be the one to uphold it.
  const maker = row.made_by ?? (same ? row.banned_by : null);
  if (!body.grant && row.kind === 'ban' && maker === me.id) return { error: 'appeal-own' };
  const status = body.grant ? 'granted' : 'upheld';
  // The appeal is claimed before anything is lifted, so of two answers sent at once one is made and one finds none.
  const claimed = await db
    .prepare("UPDATE appeals SET status = ?2, answered_at = ?3, answered_by = ?4, answered_name = ?5, answer = ?6 WHERE id = ?1 AND status = 'open'")
    .bind(row.id, status, nowS, me.id, displayName(me), answer || null)
    .run();
  if (!claimed?.meta?.changes) return { error: 'no-appeal' };
  const lifts = body.grant && same;
  if (lifts) {
    const act = row.kind === 'ban' ? { act: /** @type {'unban'} */ ('unban') } : { act: /** @type {'mute'} */ ('mute'), minutes: 0 };
    const lifted = await modAct(ctx, me, env, { ...act, target: row.player_id, actorName: `${displayName(me)} (appeal)`, from: 'staff panel' }, { audit });
    // A sanction that ran out while the appeal waited is lifted already. Any other refusal gives the appeal back.
    if ('error' in lifted && lifted.error !== 'not-banned' && lifted.error !== 'not-muted') {
      await db
        .prepare("UPDATE appeals SET status = 'open', answered_at = NULL, answered_by = NULL, answered_name = NULL, answer = NULL WHERE id = ? AND answered_at = ? AND answered_by = ?")
        .bind(row.id, nowS, me.id)
        .run();
      return lifted;
    }
  }
  await audit('appeal-answer', row.player_id, { id: row.id, kind: row.kind, grant: body.grant, lifted: lifts }, { okIf: { sql: 'EXISTS (SELECT 1 FROM appeals WHERE id = ? AND answered_at = ? AND answered_by = ?)', args: [row.id, nowS, me.id] } }).run();
  return { ok: true, id: row.id, status, lifted: lifts };
}

/** An appeal as the moderators' channel reads it: who, against what, and where to answer. No word of the appeal's own. */
export function appealCard(/** @type {any} */ row, /** @type {string|null} */ site = null) {
  return {
    embeds: [
      {
        title: 'Appeal',
        ...(site ? { url: `${site}/staff/#/appeals` } : {}),
        description: `**${md(displayName(row))}** appealed a ${row.kind}. Read and answer it in the staff panel, under Appeals.`,
        timestamp: new Date(row.created_at * 1000).toISOString(),
      },
    ],
    allowed_mentions: { parse: [] },
  };
}

/**
 * The clock's step: tell the moderators' channel of the appeals it has not heard of, a few a firing. It runs only
 * while `APPEALS_DISCORD` is on. A card Discord refuses is not tried again; one it could not take waits.
 * @param {any} ctx @param {any} env @param {(url: string, init: any) => Promise<Response>} [fetchFn]
 */
export async function tellAppeals(ctx, env, fetchFn = (url, init) => globalThis.fetch(url, init)) {
  if (!appealsOn(env) || env?.APPEALS_DISCORD !== 'on') return 0;
  const rows =
    (await ctx.db.prepare('SELECT a.id, a.kind, a.created_at, p.handle, p.guest_name FROM appeals a JOIN players p ON p.id = a.player_id WHERE a.told = 0 ORDER BY a.created_at LIMIT ?').bind(APPEALS_TOLD_A_FIRING).all())
      ?.results ?? [];
  let told = 0;
  for (const row of rows) {
    const sent = await sendCard(env, fetchFn, appealCard(row, siteUrl(env)), null, { nonce: `appeal-${row.id}`.slice(0, 25) });
    if ('down' in sent) break;
    await ctx.db.prepare('UPDATE appeals SET told = 1 WHERE id = ?').bind(row.id).run();
    told += 1;
  }
  return told;
}
