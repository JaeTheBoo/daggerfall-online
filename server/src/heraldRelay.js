// @ts-check
// The herald's cards through the bot, the relay's half. Each card is sealed with the relay's receipt key and sent to the
// account service's door (server-account/src/heraldBot.js) through the ACCOUNTS binding, with the channel the webhook
// posts to and where the event stands, so the bot posts it with the Courier's map. Any refusal leaves the card to the
// webhook, as before (index.js _heraldSend), so no card is lost while the bot is off.
import { sealHeraldPost, heraldPostId, heraldPinOk, HERALD_POST_V, HERALD_POST_SIG_HEADER, HERALD_POST_MS } from './heraldBotLaw.js';
import { serpentRing } from '../../src/net/serpent/serpentLaw.js';
import { agreedSerpentSite } from '../../src/net/serpent/serpentHerald.js';
import { KT_STATION_CITIES } from '../../src/net/ketch/ketchLaw.js';

const SNOWFLAKE_RE = /^\d{15,21}$/;

/** A gate's pin: its agreed site's pixel, else its theatre alone (the map rings the province). */
export const gateHeraldPin = (/** @type {number} */ lane, /** @type {any} */ site) =>
  site && Number.isFinite(site.px) && Number.isFinite(site.py) ? { lane, px: site.px + 0.5, py: site.py + 0.5 } : { lane };
/** The serpent's pin: her ring on the world's grid for the day, from the site her record agrees on; none without one. */
export function serpentHeraldPin(/** @type {any} */ rec, /** @type {number} */ day) {
  const site = agreedSerpentSite(rec, day);
  if (!site) return null;
  const ring = serpentRing(day, site.sx, site.sz);
  return Number.isFinite(ring?.gx) && Number.isFinite(ring?.gy) ? { lane: 0, px: ring.gx, py: ring.gy } : null;
}
/** An Abyss Dungeon's pin: its theatre (the herald names its region, not a place). */
export const abyssHeraldPin = (/** @type {number} */ lane) => ({ lane });
/** The Sky-Ketch's pin: her station's city, else her theatre. */
export const ketchHeraldPin = (/** @type {number} */ theatre) => {
  const city = KT_STATION_CITIES[theatre];
  return city ? { lane: theatre, station: city } : { lane: theatre };
};

/**
 * The channel a webhook posts to, read once from Discord (a webhook's own URL answers its channel without a token) and
 * kept on the room while the webhook is the same. Null when Discord does not say.
 * @param {any} room @param {string} hook
 */
export async function heraldChannelOf(room, hook) {
  if (room._heraldChannel?.hook === hook) return room._heraldChannel.id;
  try {
    const res = await fetch(hook, { method: 'GET', signal: AbortSignal.timeout(HERALD_POST_MS) });
    const id = res.ok ? String((await res.json())?.channel_id ?? '') : '';
    if (!SNOWFLAKE_RE.test(id)) return null;
    room._heraldChannel = { hook, id };
    return id;
  } catch {
    return null;
  }
}

/**
 * ONE CARD TO THE BOT: sealed and sent to HERALD_BOT_URL, into the family's thread when the herald names one, else the
 * webhook's channel. True once the service has posted it (or posted it before); false for anything else - the door
 * unset, no key, no channel, a refusal, a timeout - and the caller posts through the webhook.
 * @param {any} room @param {{ hook: string, threads?: Record<string, string|null> }} herald @param {any} card
 * @param {string} family @param {any} pin
 */
export async function heraldToBot(room, herald, card, family, pin) {
  const url = String(room.env?.HERALD_BOT_URL ?? '').trim();
  if (!/^https:\/\//.test(url)) return false;
  try {
    const channel = herald.threads?.[family] ?? (await heraldChannelOf(room, herald.hook));
    if (!channel) return false;
    const subtle = crypto.subtle;
    const post = {
      v: HERALD_POST_V,
      id: await heraldPostId(family, card, { subtle }),
      at: Date.now(),
      family,
      channel,
      card,
      pin: pin && heraldPinOk(pin) ? pin : null,
    };
    const sealed = await sealHeraldPost(post, await room._receiptKeyOf(), { subtle });
    if (!sealed) return false;
    const init = {
      method: 'POST',
      headers: { 'content-type': 'application/json', [HERALD_POST_SIG_HEADER]: sealed.sig },
      body: sealed.body,
      signal: AbortSignal.timeout(HERALD_POST_MS),
    };
    const svc = room.env?.ACCOUNTS;
    const res = typeof svc?.fetch === 'function' ? await svc.fetch(new Request(url, init)) : await fetch(url, init);
    if (!res.ok) console.warn(`[herald] the bot did not post the ${family} card (${res.status}) - posted through the webhook`);
    return res.ok;
  } catch (e) {
    console.warn(`[herald] the bot's door failed for the ${family} card`, /** @type {any} */ (e)?.message ?? e);
    return false;
  }
}
