// The Discord PDA's test rig: the account service on a fresh database, registered players linked to Discord users, and
// the interactions Discord would send for a press, a menu choice, a submitted form or an Apps command - answered by the
// service's own discordInteraction. A fake Discord API keeps every call the bot makes.
import assert from 'node:assert/strict';
import { standService } from './accountDb.mjs';
import { discordInteraction } from '../server-account/src/discord.js';
import { countComponents, textLength, LIMITS, C } from '../server-account/src/pdaUi.js';
import { redeemLinkCode, mintLinkCode } from '../server-account/src/pdaLink.js';

const { subtle } = globalThis.crypto;
let snow = 100_000_000_000_000_000n;
/** A fresh Discord id. */
export const snowflake = () => String(++snow);

/**
 * A Discord API that answers each call by `routes` (method and path, a function or a fixed answer) and keeps them all.
 * Unrouted calls answer 200 with `{ id }` a fresh snowflake, as a post does.
 */
export function fakeDiscord(routes = {}) {
  const calls = [];
  const fetchFn = async (url, init = {}) => {
    const path = String(url).replace('https://discord.com/api/v10', '');
    const method = init.method ?? 'GET';
    const payload = init.body ? JSON.parse(init.body) : undefined;
    calls.push({ method, path, payload, headers: init.headers });
    const key = `${method} ${path}`;
    const route = Object.entries(routes).find(([k]) => (k.endsWith('*') ? key.startsWith(k.slice(0, -1)) : k === key));
    let answer = route ? (typeof route[1] === 'function' ? route[1](payload, path) : route[1]) : { status: 200, json: { id: snowflake() } };
    if (answer && answer.status === undefined) answer = { status: 200, json: answer };
    const status = answer?.status ?? 200;
    const text = answer?.json === undefined ? '' : JSON.stringify(answer.json);
    return { ok: status >= 200 && status < 300, status, text: async () => text, json: async () => (text ? JSON.parse(text) : null) };
  };
  return { fetchFn, calls, called: (method, prefix) => calls.filter((c) => c.method === method && c.path.startsWith(prefix)) };
}

/** The service and a way to drive it from Discord. */
export async function pdaRig(extra = {}) {
  const s = await standService({ DISCORD_PUBLIC_KEY: 'ab'.repeat(32), DISCORD_BOT_TOKEN: 'bot-token', DISCORD_MOD_CHANNEL: '900000000000000001', ...extra });
  const discord = fakeDiscord();
  const nowS = () => Math.floor(Date.now() / 1000);
  const ctx = () => ({ db: s.env.DB, primary: s.env.DB, subtle, rand: (b) => crypto.getRandomValues(b), nowS: nowS(), bucket: s.env.SAVES, self: 'https://accounts.invalid' });
  const later = [];

  /** A registered player linked to a fresh Discord user. */
  const linked = async (handle, opts = {}) => {
    const who = await (opts.seated ? s.seated(handle, opts) : s.registered(handle, opts));
    const player = s.env.DB._raw.prepare('SELECT * FROM players WHERE id = ?').get(who.id);
    const minted = await mintLinkCode(ctx(), player);
    assert.ok(minted.ok, `${handle} mints a code`);
    const user = { id: snowflake(), username: handle.toLowerCase() };
    const r = await redeemLinkCode(ctx(), user, minted.code);
    assert.ok(r.ok, `${handle} links`);
    return { ...who, user, discordId: user.id };
  };

  const send = async (body) => {
    const answer = await discordInteraction(ctx(), s.env, { application_id: '700000000000000001', token: 'tok', id: snowflake(), ...body }, { fetchFn: discord.fetchFn, later: (p) => later.push(p) });
    await Promise.all(later.splice(0));
    return answer;
  };
  const userOf = (u) => (u.user ? u.user : u);
  /** A button pressed on an ephemeral PDA screen (or `message` given). */
  const press = (u, customId, { message = { flags: 64 | (1 << 15) }, values } = {}) =>
    send({ type: 3, member: { user: userOf(u) }, message, data: { custom_id: customId, component_type: values ? 3 : 2, ...(values ? { values } : {}) } });
  /** A menu choice. */
  const choose = (u, customId, values, opts = {}) => press(u, customId, { ...opts, values });
  /** A form submitted. `fields` its values by custom id. */
  const submit = (u, customId, fields, { message = { flags: 64 | (1 << 15) } } = {}) =>
    send({
      type: 5,
      member: { user: userOf(u) },
      ...(message ? { message } : {}),
      data: { custom_id: customId, components: Object.entries(fields).map(([k, v]) => ({ type: 18, component: { type: Array.isArray(v) ? 3 : 4, custom_id: k, ...(Array.isArray(v) ? { values: v } : { value: v }) } })) },
    });
  /** The Apps menu's user command. */
  const command = (u, name, targetId) => send({ type: 2, member: { user: userOf(u) }, data: { type: 2, name, target_id: targetId } });

  return { ...s, s, discord, ctx, nowS, linked, send, press, choose, submit, command, raw: s.env.DB._raw };
}

/** Every text a screen draws, joined. */
export function screenText(answer) {
  const out = [];
  const walk = (list) => {
    for (const c of list ?? []) {
      if (c.type === C.TEXT) out.push(c.content);
      if (c.components) walk(c.components);
      if (c.accessory?.label) out.push(`[${c.accessory.label}]`);
      if (c.type === C.BUTTON) out.push(`[${c.label}]`);
      if (c.type === C.SELECT) out.push(...c.options.map((o) => `<${o.label}>`));
    }
  };
  walk(answer?.data?.components ?? answer?.components ?? []);
  return out.join('\n');
}

/** Every custom id a screen carries. */
export function customIds(answer) {
  const out = [];
  const walk = (list) => {
    for (const c of list ?? []) {
      if (c.custom_id) out.push(c.custom_id);
      if (c.accessory?.custom_id) out.push(c.accessory.custom_id);
      if (c.component?.custom_id) out.push(c.component.custom_id);
      if (c.components) walk(c.components);
    }
  };
  walk(answer?.data?.components ?? []);
  return out;
}

/** A screen within Discord's bounds: its components, its text, every custom id, every select's options. */
export function assertScreenOk(answer, what = 'screen') {
  assert.ok(answer && typeof answer.type === 'number', `${what}: an answer`);
  if (answer.type === 9) {
    assert.ok(answer.data.title.length <= LIMITS.MODAL_TITLE, `${what}: modal title`);
    assert.ok(answer.data.components.length >= 1 && answer.data.components.length <= 5, `${what}: modal fields`);
    return answer;
  }
  if (answer.type === 6 || answer.type === 5) return answer;
  const comps = answer.data?.components ?? [];
  assert.ok(answer.data.flags & (1 << 15), `${what}: layout components`);
  assert.ok(countComponents(comps) <= LIMITS.COMPONENTS, `${what}: ${countComponents(comps)} components`);
  assert.ok(textLength(comps) <= LIMITS.TEXT, `${what}: ${textLength(comps)} characters`);
  for (const id of customIds(answer)) assert.ok(id.length >= 1 && id.length <= LIMITS.CUSTOM_ID, `${what}: custom id ${id}`);
  assert.deepEqual(answer.data.allowed_mentions, { parse: [] }, `${what}: pings nobody`);
  return answer;
}
