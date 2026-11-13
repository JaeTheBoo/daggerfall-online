// @ts-check
// The herald's cards, posted as the bot. The relay seals each card (server/src/heraldBotLaw.js) and hands it to this door
// in place of the channel's webhook. The bot posts it to the channel or thread the relay names, with the Courier's map
// (journalMap.js) marking where the event is. A card is posted once, however often the relay sends it (herald_posts).
// When the bot is off or Discord refuses, the answer says so and the relay posts through its webhook, so no card is lost.
import { openHeraldPost } from '../../server/src/heraldBotLaw.js';
import { gatePublicKey } from './signing.js';
import { botOn, discordApi, discordUpload } from './pdaDiscordApi.js';
import { pinPlace, drawMap } from './pdaMap.js';

/** How long a posted card's id is kept, s: longer than the relay owes any card. */
export const HERALD_KEEP_S = 30 * 86400;
/** Old rows one post sweeps at most. */
export const HERALD_SWEEP_ROWS = 50;
/** The map's file name on the message. */
export const HERALD_MAP_NAME = 'map.png';
/** The answer's status for each refusal: the relay posts through its webhook on any of them. */
export const HERALD_STATUS = Object.freeze({
  'herald-signature': 401,
  'herald-shape': 400,
  'herald-stale': 400,
  'herald-closed': 503,
  'herald-no-bot': 503,
  'herald-down': 503,
  'herald-refused': 502,
});

/**
 * The card's one pin, as the Courier's map draws pins: the event where the map places it, numbered 1. Null when the
 * post names no place, or one the map cannot place.
 * @param {{ family: string, pin: null | { lane: number, px?: number, py?: number, station?: string } }} post
 */
export function heraldPins(post) {
  if (!post.pin) return null;
  const { lane, px, py, station } = post.pin;
  const e = /** @type {any} */ ({ family: post.family, lane, px, py, station, live: true });
  const place = pinPlace(e);
  return place ? [{ n: 1, e, x: place.x, y: place.y, exact: place.exact, live: true }] : null;
}

/** Whom the post may ping: the one role its content names, or no one, whatever the card's own allowed_mentions say. */
export function heraldMentions(/** @type {{ content?: string }} */ card) {
  const role = /<@&(\d{15,21})>/.exec(String(card.content ?? ''))?.[1];
  return role ? { roles: [role] } : { parse: [] };
}

/**
 * A SEALED CARD IN: posted as the bot with its map, once - `{ ok, posted }` (`posted` false for a card already posted),
 * or `{ error }` (HERALD_STATUS's words).
 * @param {{ db: any, nowS: number, subtle: SubtleCrypto }} ctx @param {any} env @param {Uint8Array} bytes @param {unknown} sig
 * @param {{ fetchFn?: (url: string, init: any) => Promise<Response> }} [io]
 */
export async function takeHeraldPost(ctx, env, bytes, sig, options = {}) {
  const opened = await openHeraldPost(bytes, sig, await gatePublicKey(env, ctx.subtle), {
    subtle: ctx.subtle,
    nowMs: ctx.nowS * 1000,
  });
  if ('error' in opened) return opened;
  const post = opened.post;
  if (!botOn(env)) return { error: 'herald-no-bot' };
  if (await ctx.db.prepare('SELECT 1 AS y FROM herald_posts WHERE id = ?1').bind(post.id).first())
    return { ok: true, posted: false };
  const fetchFn = options.fetchFn ?? ((url, init) => globalThis.fetch(url, init));
  const pins = heraldPins(post);
  /** @type {Uint8Array|null} */
  let png = null;
  try {
    png = pins ? await drawMap(pins) : null;
  } catch (e) {
    console.warn('[herald] the map', /** @type {any} */ (e)?.message ?? e); // the card goes without it
  }
  const embed = { ...post.card.embeds[0], ...(png ? { image: { url: `attachment://${HERALD_MAP_NAME}` } } : {}) };
  const message = {
    ...(post.card.content ? { content: post.card.content } : {}),
    embeds: [embed],
    allowed_mentions: heraldMentions(post.card),
  };
  const path = `/channels/${post.channel}/messages`;
  const sent = png
    ? await discordUpload(env, fetchFn, path, { ...message, attachments: [{ id: 0, filename: HERALD_MAP_NAME }] }, [
        { name: HERALD_MAP_NAME, type: 'image/png', bytes: png },
      ])
    : await discordApi(env, fetchFn, 'POST', path, message);
  if (!sent.ok) return { error: sent.down ? 'herald-down' : 'herald-refused' };
  await ctx.db.batch([
    ctx.db
      .prepare('INSERT OR IGNORE INTO herald_posts (id, at, channel, message) VALUES (?1, ?2, ?3, ?4)')
      .bind(post.id, ctx.nowS, post.channel, String(sent.json?.id ?? '')),
    ctx.db
      .prepare('DELETE FROM herald_posts WHERE id IN (SELECT id FROM herald_posts WHERE at < ?1 LIMIT ?2)')
      .bind(ctx.nowS - HERALD_KEEP_S, HERALD_SWEEP_ROWS),
  ]);
  return { ok: true, posted: true };
}
