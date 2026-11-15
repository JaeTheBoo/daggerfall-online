// @ts-check
// The welcome card: a picture of a new member, their avatar in a ring beside the server's words in Jacquard 12, drawn
// in the Worker with the account service's drawing kit (server-account/src/journalArt.js). Its address carries its
// words and a signature, so the bot draws only the cards it handed out; Discord fetches each once and keeps it.

import {
  blend,
  canvas,
  disc,
  encodeRgba,
  fbm,
  fitWords,
  hmac256,
  ink,
  journalFont,
  ring,
  sha256,
} from '../../server-account/src/journalArt.js';
import { decodePng } from './botPng.js';

/** Where cards are served. */
export const CARD_PATH = '/v1/card/welcome.png';
/** A card's size: wide, as Discord draws a message's large picture. */
export const CARD_W = 960;
export const CARD_H = 320;
/** The longest words one line of a card carries. */
export const CARD_WORDS_MAX = 80;
/** The largest avatar file the card reads. */
export const AVATAR_BYTES_MAX = 2_000_000;
/** Cards drawn in this isolate, kept by address: the newest few. */
export const CARDS_KEPT = 16;

/** @typedef {{ t: string, n: string, u: string, a: string, c: string, b: string }} CardWords */

const utf8 = (/** @type {string} */ text) => new TextEncoder().encode(text);
/** @type {Map<string, Uint8Array>} */
const keys = new Map();
/**
 * The key card addresses are signed with: the deploy's own CARD_SIGNING_KEY, kept for good so a token rotated never
 * breaks a card already posted; drawn from the bot's token only where that key is not set yet.
 * @param {any} env
 */
function cardKey(env) {
  const own = String(env?.CARD_SIGNING_KEY ?? '');
  const root = own.length >= 32 ? `key\n${own}` : String(env?.DISCORD_BOT_TOKEN ?? '');
  if (!root) return null;
  if (!keys.has(root)) keys.set(root, sha256(utf8(`dfo-bot-card1\n${root}`)));
  return keys.get(root) ?? null;
}
const b64url = (/** @type {Uint8Array} */ bytes) =>
  globalThis
    .btoa(String.fromCharCode(...bytes))
    .replace(/\+/g, '-')
    .replace(/\//g, '_')
    .replace(/=+$/, '');
const fromB64url = (/** @type {string} */ text) =>
  Uint8Array.from(globalThis.atob(text.replace(/-/g, '+').replace(/_/g, '/')), (letter) => letter.charCodeAt(0));
/** @param {any} env @param {string} words */
function sign(env, words) {
  const key = cardKey(env);
  return key ? b64url(hmac256(key, utf8(`welcome\n${words}`)).subarray(0, 16)) : null;
}
/** @param {unknown} hex @param {string} fallback */
const colourOr = (hex, fallback) => (/^#[0-9a-fA-F]{6}$/.test(String(hex)) ? String(hex) : fallback);

/**
 * A card's address, its words signed, or '' with no key to sign or no https address of the bot's own.
 * @param {any} env @param {Partial<CardWords>} words
 */
export function cardUrl(env, words) {
  const base = String(env?.BOT_URL ?? '').replace(/\/+$/, '');
  if (!/^https:\/\/[^\s/]+$/.test(base)) return '';
  /** @param {unknown} text */
  const line = (text) =>
    String(text ?? '')
      .replace(/\s+/g, ' ')
      .trim()
      .slice(0, CARD_WORDS_MAX);
  /** @type {CardWords} */
  const clean = {
    t: line(words.t),
    n: line(words.n),
    u: line(words.u),
    a: /^https:\/\/cdn\.discordapp\.com\/\S+$/.test(String(words.a ?? '')) ? String(words.a) : '',
    c: colourOr(words.c, '#d9a33c'),
    b: colourOr(words.b, '#1b1d22'),
  };
  const packed = b64url(utf8(JSON.stringify(clean)));
  const signature = sign(env, packed);
  return signature ? `${base}${CARD_PATH}?p=${packed}&s=${signature}` : '';
}

/**
 * The words of a signed card address, or null for one the bot did not sign.
 * @param {any} env @param {string} packed @param {string} signature @returns {CardWords | null}
 */
export function cardWords(env, packed, signature) {
  if (typeof packed !== 'string' || typeof signature !== 'string' || packed.length > 1600) return null;
  const want = sign(env, packed);
  if (!want || want.length !== signature.length) return null;
  let diff = 0;
  for (let i = 0; i < want.length; i++) diff |= want.charCodeAt(i) ^ signature.charCodeAt(i);
  if (diff) return null;
  try {
    const words = JSON.parse(new TextDecoder().decode(fromB64url(packed)));
    return words && typeof words === 'object' && !Array.isArray(words) ? words : null;
  } catch {
    return null;
  }
}

/** `#rrggbb` as a number. @param {string} hex */
const colourNumber = (hex) => parseInt(hex.slice(1), 16);
/** A colour darkened or lightened by `k`. @param {number} colour @param {number} k */
const shade = (colour, k) => {
  const part = (/** @type {number} */ shift) => Math.max(0, Math.min(255, Math.round(((colour >> shift) & 255) * k)));
  return (part(16) << 16) | (part(8) << 8) | part(0);
};

/**
 * The member's avatar, read from Discord's own address, or null when it cannot be read.
 * @param {string} url @param {(url: string, init?: any) => Promise<Response>} fetchFn
 */
async function avatarOf(url, fetchFn) {
  if (!url) return null;
  try {
    const res = await fetchFn(url.replace(/\.(webp|gif|jpg)\b/, '.png'), { cf: { cacheTtl: 86_400 } });
    if (!res.ok) return null;
    const bytes = new Uint8Array(await res.arrayBuffer());
    return bytes.length > AVATAR_BYTES_MAX ? null : await decodePng(bytes);
  } catch {
    return null;
  }
}

/**
 * A picture laid in a disc: sampled smoothly from its square middle, its edge soft.
 * @param {import('../../server-account/src/journalArt.js').Canvas} card @param {{ w: number, h: number, d: Uint8ClampedArray }} picture
 * @param {number} centreX @param {number} centreY @param {number} radius
 */
function pictureDisc(card, picture, centreX, centreY, radius) {
  const side = Math.min(picture.w, picture.h);
  const x0 = (picture.w - side) / 2;
  const y0 = (picture.h - side) / 2;
  const scale = side / (radius * 2);
  /** @param {number} x @param {number} y @param {number} channel */
  const at = (x, y, channel) => {
    const px = Math.max(0, Math.min(picture.w - 1, x));
    const py = Math.max(0, Math.min(picture.h - 1, y));
    return picture.d[(py * picture.w + px) * 4 + channel];
  };
  for (let y = Math.floor(centreY - radius); y <= Math.ceil(centreY + radius); y++)
    for (let x = Math.floor(centreX - radius); x <= Math.ceil(centreX + radius); x++) {
      const cover = Math.min(1, Math.max(0, radius - Math.hypot(x + 0.5 - centreX, y + 0.5 - centreY) + 0.5));
      if (cover <= 0) continue;
      const sourceX = x0 + (x + 0.5 - (centreX - radius)) * scale - 0.5;
      const sourceY = y0 + (y + 0.5 - (centreY - radius)) * scale - 0.5;
      const cellX = Math.floor(sourceX);
      const cellY = Math.floor(sourceY);
      const partX = sourceX - cellX;
      const partY = sourceY - cellY;
      /** @param {number} channel */
      const mix = (channel) =>
        (at(cellX, cellY, channel) * (1 - partX) + at(cellX + 1, cellY, channel) * partX) * (1 - partY) +
        (at(cellX, cellY + 1, channel) * (1 - partX) + at(cellX + 1, cellY + 1, channel) * partX) * partY;
      const colour = (Math.round(mix(0)) << 16) | (Math.round(mix(1)) << 8) | Math.round(mix(2));
      blend(card, x, y, colour, (cover * mix(3)) / 255);
    }
}

/**
 * A card's picture, as PNG bytes: the background in the server's colour with a soft grain and a darkened rim, a frame
 * in the accent, the avatar in a ring, and three lines of words.
 * @param {CardWords} words @param {(url: string, init?: any) => Promise<Response>} fetchFn
 */
export async function drawCard(words, fetchFn) {
  const font = await journalFont();
  const card = canvas(CARD_W, CARD_H);
  const base = colourNumber(colourOr(words.b, '#1b1d22'));
  const accent = colourNumber(colourOr(words.c, '#d9a33c'));
  for (let y = 0; y < CARD_H; y++)
    for (let x = 0; x < CARD_W; x++) {
      const dx = x / CARD_W - 0.5;
      const dy = y / CARD_H - 0.5;
      const light = (0.82 + 0.3 * fbm(x / 160, y / 160, 11, 3)) * (1 - 0.55 * (dx * dx + dy * dy * 1.6));
      const colour = shade(base, light);
      const i = (y * CARD_W + x) * 4;
      card.d[i] = (colour >> 16) & 255;
      card.d[i + 1] = (colour >> 8) & 255;
      card.d[i + 2] = colour & 255;
      card.d[i + 3] = 255;
    }
  for (const inset of [12, 18]) {
    const width = inset === 12 ? 2 : 1;
    for (let x = inset; x < CARD_W - inset; x++)
      for (let k = 0; k < width; k++) {
        blend(card, x, inset + k, accent, 0.8);
        blend(card, x, CARD_H - inset - 1 - k, accent, 0.8);
      }
    for (let y = inset; y < CARD_H - inset; y++)
      for (let k = 0; k < width; k++) {
        blend(card, inset + k, y, accent, 0.8);
        blend(card, CARD_W - inset - 1 - k, y, accent, 0.8);
      }
  }
  const centreX = 168;
  const centreY = CARD_H / 2;
  const radius = 104;
  disc(card, centreX, centreY, radius + 10, { color: shade(base, 0.55), alpha: 1 });
  const avatar = await avatarOf(words.a, fetchFn);
  /** Only the characters the font draws, so a name in another script never leaves a gap. @param {string} text */
  const drawable = (text) =>
    [...text]
      .filter((letter) => letter === ' ' || font.map.has(letter.codePointAt(0) ?? 0))
      .join('')
      .trim();
  const name = drawable(words.n) || 'New member';
  if (avatar) pictureDisc(card, avatar, centreX, centreY, radius);
  else {
    disc(card, centreX, centreY, radius, { color: shade(accent, 0.45), alpha: 1 });
    ink(card, font, name.slice(0, 1).toUpperCase(), centreX, centreY + 34, {
      px: 110,
      color: 0xf2e9d8,
      align: 'center',
      alpha: 1,
    });
  }
  ring(card, centreX, centreY, radius + 5, { width: 6, color: accent, alpha: 1 });
  const left = 312;
  const room = CARD_W - left - 48;
  const title = drawable(words.t);
  const under = drawable(words.u);
  if (title) ink(card, font, fitWords(font, title, 52, room), left, 112, { px: 52, color: accent, alpha: 1 });
  ink(card, font, fitWords(font, name, 72, room), left, 196, { px: 72, color: 0xf2e9d8, alpha: 1 });
  if (under) ink(card, font, fitWords(font, under, 34, room), left, 256, { px: 34, color: 0xb8ab92, alpha: 1 });
  return encodeRgba(card);
}

/** @type {Map<string, Uint8Array>} */
const drawn = new Map();
/** For tests: a fresh isolate. */
export const resetCards = () => drawn.clear();

/**
 * GET /v1/card/welcome.png?p=&s=: a card the bot signed, drawn once an isolate and kept by Discord and the edge.
 * @param {any} env @param {URL} url @param {(url: string, init?: any) => Promise<Response>} fetchFn
 */
export async function cardRoute(env, url, fetchFn) {
  const packed = url.searchParams.get('p') ?? '';
  const words = cardWords(env, packed, url.searchParams.get('s') ?? '');
  if (!words) return new Response('Not found', { status: 404 });
  let bytes = drawn.get(packed);
  if (!bytes) {
    bytes = await drawCard(words, fetchFn);
    drawn.set(packed, bytes);
    while (drawn.size > CARDS_KEPT) drawn.delete(drawn.keys().next().value ?? '');
  }
  return new Response(bytes, {
    status: 200,
    headers: {
      'content-type': 'image/png',
      // the words are in the address, so the picture never changes under it
      'cache-control': 'public, max-age=31536000, immutable',
      'access-control-allow-origin': '*',
      'x-content-type-options': 'nosniff',
    },
  });
}
