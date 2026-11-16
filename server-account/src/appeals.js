// @ts-check
// An account's own standing, and its appeal. A banned or muted account sees what stands against it and may appeal
// that sanction once, in its own words; staff answer it in the panel, and granting it lifts the sanction through the
// same act every other door uses. These doors open to a banned account: they are how it is heard.
import { mintId, displayName, overRate, clearRate } from './accounts.js';
import { verifyPassword } from './passwordPepper.js';
import { modAct } from './safety.js';
import { isBanned, bannedUntil, HISTORY_MAX, OWN_REASON_SQL } from './sanctions.js';
import { sendCard, md, discordOn } from './discord.js';
import { botRefused, botRefusedSaid } from './discordSite.js';
import { siteUrl } from './siteSwitches.js';
import { eraseOn } from './accountErase.js';
import { switchOn, switchWarning } from './siteSwitches.js';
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
export const appealsOn = (env) => switchOn(env, 'APPEALS');
/** Whether the moderators' channel is told of an appeal: its own switch, appeals themselves, and the channel. @param {any} env */
export function appealsToldOn(env) {
  if (!switchOn(env, 'APPEALS_DISCORD')) return false;
  if (appealsOn(env) && discordOn(env)) return true;
  switchWarning('APPEALS_DISCORD', 'it needs APPEALS on, DISCORD_MOD_CHANNEL and DISCORD_BOT_TOKEN');
  return false;
}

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
 * newest appeal, whether it may appeal now, and whether it asked to be deleted. A record's line says its reason only
 * for a ban a person made. It answers while appeals or deletion is on, since it carries the notice of both; with
 * both off it answers `appeals-off`, before it asks the database anything.
 * @param {any} ctx @param {any} env @param {any} player
 */
export async function standingOf(ctx, env, player) {
  const { db, nowS } = ctx;
  if (!appealsOn(env) && !eraseOn(env)) return { error: 'appeals-off' };
  const [history, appeal, deletion] = await db.batch([
    db.prepare(`SELECT kind, at, until, ${OWN_REASON_SQL} AS reason FROM mod_actions WHERE target = ? AND void_at IS NULL AND kind != 'dismiss' ORDER BY id DESC LIMIT ?`).bind(player.id, HISTORY_MAX),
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
 * first. An account that is not banned is told to sign in (`not-banned`). While appeals are off the door answers
 * `appeals-off` and reads no password.
 * @param {any} ctx @param {any} env @param {{ handle?: unknown, password?: unknown, text?: unknown }} body
 */
export async function bannedDoor(ctx, env, body) {
  const { db, nowS } = ctx;
  if (!appealsOn(env)) return { error: 'appeals-off' };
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
 * The place a page of the list starts after: the last appeal of the page before, as the list answered it (`next`).
 * Anything else is the list's start. @param {any} from @returns {{ open: boolean, at: number, id: string }|null}
 */
function appealPlace(from) {
  if (!from || typeof from !== 'object' || typeof from.open !== 'boolean') return null;
  if (!Number.isSafeInteger(from.at) || from.at < 0 || typeof from.id !== 'string' || !from.id || from.id.length > 64) return null;
  return { open: from.open, at: from.at, id: from.id };
}

/**
 * THE PANEL'S APPEAL DOORS (behind a staff session, staff.js). Every read of the list is audited; a tally (`tally`)
 * answers the count alone and writes no row. Granting lifts the sanction through the moderators' one act, where
 * who may lift what is asked, by the id of the act appealed, in the statement that lifts it; one with no act on
 * the record, only while none of its kind was made since. A lift that fails or throws gives the appeal back.
 * @param {any} ctx @param {any} env @param {string} path @param {any} body @param {{ player: any, role: string }} who
 * @param {(act: string, target?: string|null, detail?: object|null, how?: object) => any} audit
 */
export async function staffAppeals(ctx, env, path, body, who, audit) {
  const { db, nowS } = ctx;
  const me = who.player;
  if (path === '/v1/staff/appeals') {
    if (body.tally === true) {
      const open = await db.prepare("SELECT COUNT(*) AS n FROM appeals WHERE status = 'open'").first();
      return { total: Number(open?.n ?? 0) };
    }
    const all = body.all === true;
    const after = appealPlace(body.from);
    // The open appeals first, the one that has waited longest at their head; the answered after, the newest first.
    // A page starts after the last appeal of the page before, by that appeal's own time and id: an appeal answered
    // or sent between two reads moves no later one out of the next page.
    const [listed, waiting] = await db.batch([
      db
        .prepare(
          `SELECT a.*, p.handle, p.guest_name, p.banned_until, p.ban_reason, p.banned_by, p.muted_until, m.actor AS made_by FROM appeals a JOIN players p ON p.id = a.player_id
           LEFT JOIN mod_actions m ON m.id = a.action_id
           WHERE (?1 = 1 OR a.status = 'open')
             AND (?3 IS NULL
               OR (?3 = 1 AND (a.status != 'open' OR a.created_at > ?4 OR (a.created_at = ?4 AND a.id > ?5)))
               OR (?3 = 0 AND a.status != 'open' AND (a.created_at < ?4 OR (a.created_at = ?4 AND a.id > ?5))))
           ORDER BY a.status = 'open' DESC, CASE WHEN a.status = 'open' THEN a.created_at END, a.created_at DESC, a.id LIMIT ?2`,
        )
        .bind(all ? 1 : 0, APPEALS_PAGE + 1, after ? (after.open ? 1 : 0) : null, after?.at ?? null, after?.id ?? null),
      db.prepare("SELECT COUNT(*) AS n FROM appeals WHERE status = 'open'"),
    ]);
    const rows = listed?.results ?? [];
    const last = rows.length > APPEALS_PAGE ? rows[APPEALS_PAGE - 1] : null;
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
      next: last ? { open: last.status === 'open', at: Number(last.created_at), id: String(last.id) } : null,
      total: Number(waiting?.results?.[0]?.n ?? 0),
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
  // The appeal answers one sanction. It is still the one in question only while no newer one of its kind stands:
  // the newest act is the one appealed, or, for a sanction with no act on the record, none was made since the appeal.
  const newest = await lastAction(db, row.player_id, row.kind);
  const same = row.action_id == null ? !(newest && newest.at >= row.created_at) : newest?.id === row.action_id;
  // An appeal is a second look: whoever made the sanction may take it back, and may not be the one to uphold it.
  const maker = row.made_by ?? (same ? row.banned_by : null);
  if (!body.grant && row.kind === 'ban' && maker === me.id) return { error: 'appeal-own' };
  const status = body.grant ? 'granted' : 'upheld';
  // The appeal is claimed before anything is lifted, so of two answers sent at once one is made and one finds none.
  // An answered appeal is nothing the moderators' channel is still to hear of, so it is marked as told.
  const claimed = await db
    .prepare("UPDATE appeals SET status = ?2, answered_at = ?3, answered_by = ?4, answered_name = ?5, answer = ?6, told = 1 WHERE id = ?1 AND status = 'open'")
    .bind(row.id, status, nowS, me.id, displayName(me), answer || null)
    .run();
  if (!claimed?.meta?.changes) return { error: 'no-appeal' };
  let lifts = body.grant && same;
  if (lifts) {
    // this answer's own claim undone, and only while the sanction still stands: a lift that landed keeps its grant
    const standing = row.kind === 'ban' ? 'banned_until' : 'muted_until';
    const giveBack = () =>
      db
        .prepare(
          `UPDATE appeals SET status = 'open', answered_at = NULL, answered_by = NULL, answered_name = NULL, answer = NULL, told = ?5
           WHERE id = ?1 AND answered_at = ?2 AND answered_by = ?3 AND EXISTS (SELECT 1 FROM players WHERE id = ?4 AND ${standing} > ?2)`,
        )
        .bind(row.id, nowS, me.id, row.player_id, row.told ? 1 : 0)
        .run();
    // the lift names the sanction appealed, by its act or by the appeal's time, and lands only while that is the newest
    const names = row.action_id == null ? { since: row.created_at } : { only: row.action_id };
    const act = row.kind === 'ban' ? { act: /** @type {'unban'} */ ('unban'), ...names } : { act: /** @type {'mute'} */ ('mute'), minutes: 0, ...names };
    /** @type {any} */
    let lifted;
    try {
      lifted = await modAct(ctx, me, env, { ...act, target: row.player_id, actorName: `${displayName(me)} (appeal)`, from: 'staff panel' }, { audit });
    } catch (err) {
      await giveBack().catch(() => {});
      throw err;
    }
    // A sanction that ran out while the appeal waited is lifted already. Any other refusal gives the appeal back.
    if ('error' in lifted && lifted.error !== 'not-banned' && lifted.error !== 'not-muted') {
      await giveBack();
      return lifted;
    }
    // a newer sanction fell between the read above and the lift: the appeal is answered, and that sanction stands
    if (lifted.newer) lifts = false;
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
 * The clock's step: tell the moderators' channel of the open appeals it has not heard of, a few a firing. An appeal
 * answered before the channel heard of it is never told: the switch turned on late tells of what waits, not of what
 * is done. It runs only while `APPEALS_DISCORD` is on. A card Discord could not take waits, and so does every card
 * while Discord refuses the bot itself (401, 403, or 404 for a channel that is not there): no card is at fault, the
 * step stops and says so once, and no appeal is marked told. Any other card Discord refuses is not tried again.
 * @param {any} ctx @param {any} env @param {(url: string, init: any) => Promise<Response>} [fetchFn]
 */
export async function tellAppeals(ctx, env, fetchFn = (url, init) => globalThis.fetch(url, init)) {
  if (!appealsToldOn(env)) return 0;
  const rows =
    (
      await ctx.db
        .prepare("SELECT a.id, a.kind, a.created_at, p.handle, p.guest_name FROM appeals a JOIN players p ON p.id = a.player_id WHERE a.told = 0 AND a.status = 'open' ORDER BY a.created_at LIMIT ?")
        .bind(APPEALS_TOLD_A_FIRING)
        .all()
    )?.results ?? [];
  let told = 0;
  for (const row of rows) {
    const sent = await sendCard(env, fetchFn, appealCard(row, siteUrl(env)), null, { nonce: `appeal-${row.id}`.slice(0, 25) });
    if ('down' in sent) break;
    if ('refused' in sent && botRefused(sent.refused)) {
      botRefusedSaid('APPEALS_DISCORD', sent.refused);
      break;
    }
    await ctx.db.prepare('UPDATE appeals SET told = 1 WHERE id = ?').bind(row.id).run();
    told += 1;
  }
  return told;
}
