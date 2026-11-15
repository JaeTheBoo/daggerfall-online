// @ts-check
// The panel's test of a message: the message as the composer holds it, filled with the person's own name and this
// server's, sent to them by direct message or posted in one of this server's text channels. A test pings no one, goes
// to the audit log, and a person may send only a few a minute.

import { atLeast } from '../../src/bot/botAccessLaw.js';
import { referencedIds, validate } from '../../src/bot/botConfigLaw.js';
import { moduleOf } from '../../src/bot/botModules.js';
import { LINK_SLOTS, messageField, messagePayload, payloadEmpty } from '../../src/bot/messageLaw.js';
import { fail, json, readJson } from './botHttp.js';
import { directMessage, postTo } from './botKit.js';
import { slotsFor } from './botSlots.js';
import { readConfig } from './botStore.js';

/** How many tests one person may send in one server a minute. */
export const TESTS_A_MINUTE = 6;
/** What a test's level placeholder says, where a real post says the level reached. */
export const TEST_LEVEL = '5';
/** A test is sent as the person sees it: every link placeholder any message may use is filled for them. */
const TEST_SCHEMA = Object.freeze({ message: messageField('Test', { vars: [...LINK_SLOTS] }) });
/** The channel kinds a test may be posted in: text and announcement channels. */
const POSTABLE = new Set([0, 5]);

/** A button can show only an emoji the bot can: this server's own. */
export const EMOJI_REFUSAL = "A button's emoji is not one of this server's own.";
/** The first of `ids` that is not one of the server's emoji, or null. @param {import('./botStore.js').Snapshot} snap @param {string[]} ids */
export const emojiOutside = (snap, ids) => {
  const own = new Set((snap.emojis ?? []).map((emoji) => emoji.id));
  return ids.find((id) => !own.has(id)) ?? null;
};

/** Every placeholder a module's message settings may use. @param {import('../../src/bot/botConfigLaw.js').Schema} schema */
export function messageVarsOf(schema) {
  const found = new Set();
  /** @param {import('../../src/bot/botConfigLaw.js').Field} field */
  const walk = (field) => {
    if (field.type === 'message') field.vars.forEach((name) => found.add(name));
    else if (field.type === 'list') walk(field.of);
    else if (field.type === 'group') Object.values(field.fields).forEach(walk);
  };
  Object.values(schema).forEach(walk);
  return found;
}

/**
 * What a module page's previews fill the placeholders only the bot can with, for the person signed in: their welcome
 * card's address and their own game character and rank. Asked for only where the module's messages may use them.
 * `config` is the module's settings as just read or saved, so a card drawn after a save shows the new look.
 * @param {import('./botPanel.js').PanelCtx} ctx @param {import('./botStore.js').Snapshot} snap
 * @param {import('../../src/bot/botModules.js').BotModule} mod @param {import('./botAuth.js').PanelUser} user
 * @param {any} config
 */
export async function messagePreview(ctx, snap, mod, user, config) {
  const vars = messageVarsOf(mod.schema);
  const wanted = ['welcome_card', 'rank', 'character'].filter((name) => vars.has(name));
  if (!wanted.length) return {};
  const person = { id: user.id, username: user.username, global_name: user.globalName, avatar: user.avatar };
  const slots = wanted.map((name) => `{${name}}`).join(' ');
  const filled = await slotsFor(
    ctx.bot,
    snap.guildId,
    person,
    slots,
    {},
    mod.id === 'welcome' ? config?.card : undefined,
  );
  return {
    ...(vars.has('welcome_card') ? { cardUrl: filled.welcome_card ?? '' } : {}),
    ...(vars.has('rank') ? { game: { rank: filled.rank ?? '', character: filled.character ?? '' } } : {}),
  };
}

/**
 * POST .../test-message {module, message, to}: `to` is 'me' or one of this server's text channels.
 * @param {import('./botPanel.js').PanelCtx} ctx @param {Request} request @param {import('./botStore.js').Snapshot} snap
 * @param {import('../../src/bot/botAccessLaw.js').Level} level @param {import('./botAuth.js').PanelUser} user
 */
export async function testMessage(ctx, request, snap, level, user) {
  const body = await readJson(request);
  const mod = moduleOf(String(body?.module ?? ''));
  if (!mod) return fail('module', 404, ctx.cors);
  if (!atLeast(level, mod.edit)) return fail('level', 403, ctx.cors, 'Your level cannot change this module.');
  const checked = validate(TEST_SCHEMA, { message: body?.message });
  if (!checked.ok) return json({ error: 'invalid', errors: checked.errors }, 400, ctx.cors);
  const strange = emojiOutside(snap, referencedIds(TEST_SCHEMA, checked.value).emojis);
  if (strange) return json({ error: 'emoji', emoji: strange, message: EMOJI_REFUSAL }, 403, ctx.cors);
  const to = String(body?.to ?? 'me');
  const channel = to === 'me' ? null : snap.channels.find((one) => one.id === to && POSTABLE.has(one.type));
  if (to !== 'me' && !channel)
    return fail('channel', 403, ctx.cors, 'A test can go to you, or to a text channel of this server.');
  const person = { id: user.id, username: user.username, global_name: user.globalName, avatar: user.avatar };
  const message = checked.value.message;
  const welcome = (await readConfig(ctx.db, snap.guildId, 'welcome', snap))?.config;
  const vars = await slotsFor(ctx.bot, snap.guildId, person, message, { level: TEST_LEVEL }, welcome?.card);
  const payload = messagePayload(message, vars, ctx.nowMs);
  if (payloadEmpty(payload)) return fail('empty', 400, ctx.cors, 'The message is empty.');
  const target = channel ? channel.id : 'dm';
  // the test's audit row is its place in the minute: written only while there is room, in one statement, so tests
  // pressed together cannot all see room
  const claim = await ctx.db
    .prepare(
      `INSERT INTO audit_log (guild_id, at, actor_id, actor_name, source, action, target, detail)
       SELECT ?, ?, ?, ?, 'panel', 'message.test', ?, ?
       WHERE (SELECT COUNT(*) FROM audit_log WHERE guild_id = ? AND actor_id = ? AND action = 'message.test' AND at > ?) < ?`,
    )
    .bind(
      snap.guildId,
      ctx.nowS,
      user.id,
      String(user.globalName || user.username).slice(0, 100),
      target,
      JSON.stringify({ module: mod.id, ok: false }),
      snap.guildId,
      user.id,
      ctx.nowS - 60,
      TESTS_A_MINUTE,
    )
    .run();
  if (claim.meta?.changes !== 1)
    return fail('rate', 429, ctx.cors, 'That is enough tests for a minute. Try again shortly.');
  const sent = channel ? await postTo(ctx.rest, channel.id, payload) : await directMessage(ctx.rest, user.id, payload);
  if (sent)
    await ctx.db
      .prepare('UPDATE audit_log SET detail = ? WHERE id = ?')
      .bind(JSON.stringify({ module: mod.id, ok: true }), claim.meta.last_row_id)
      .run();
  if (!sent) {
    const why = channel
      ? `The bot could not post in #${channel.name}.`
      : 'Discord did not deliver it. Your direct messages may be closed to this server.';
    return fail('discord', 502, ctx.cors, why);
  }
  const done = channel ? `A test was posted in #${channel.name}.` : 'A test was sent to you by direct message.';
  return json({ ok: true, message: done }, 200, ctx.cors);
}
