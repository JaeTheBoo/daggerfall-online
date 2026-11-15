// @ts-check
// Pictures a server uploads for its messages: kept in the BOT_MEDIA bucket and served to anyone with the address, as
// Discord needs to fetch them. Only PNG, JPEG, GIF and WebP are kept, known by their first bytes, never by what the
// upload claims; each server is held to a number of files and a total size; every upload and removal is audited.

import { atLeast } from '../../src/bot/botAccessLaw.js';
import { fail, json, readCapped } from './botHttp.js';
import { audit } from './botStore.js';

/** Where pictures are served: `/v1/media/<id>.<ext>`. */
export const MEDIA_PATH = '/v1/media/';
/** The largest picture kept: Discord's own limit for an upload without boosts. */
export const MEDIA_BYTES_MAX = 8 * 1024 * 1024;
/** How many pictures one server may keep. */
export const MEDIA_FILES_MAX = 100;
/** How much one server may keep in all. */
export const MEDIA_GUILD_BYTES_MAX = 200 * 1024 * 1024;

/** The kinds kept, each known by its first bytes. */
const KINDS = Object.freeze([
  {
    type: 'image/png',
    ext: 'png',
    is: (/** @type {Uint8Array} */ b) => b[0] === 0x89 && b[1] === 0x50 && b[2] === 0x4e && b[3] === 0x47,
  },
  {
    type: 'image/jpeg',
    ext: 'jpg',
    is: (/** @type {Uint8Array} */ b) => b[0] === 0xff && b[1] === 0xd8 && b[2] === 0xff,
  },
  {
    type: 'image/gif',
    ext: 'gif',
    is: (/** @type {Uint8Array} */ b) =>
      String.fromCharCode(...b.subarray(0, 6)) === 'GIF89a' || String.fromCharCode(...b.subarray(0, 6)) === 'GIF87a',
  },
  {
    type: 'image/webp',
    ext: 'webp',
    is: (/** @type {Uint8Array} */ b) =>
      String.fromCharCode(...b.subarray(0, 4)) === 'RIFF' && String.fromCharCode(...b.subarray(8, 12)) === 'WEBP',
  },
]);
/** A picture's kind from its bytes, or null for anything else. @param {Uint8Array} bytes */
export const kindOf = (bytes) => (bytes.length >= 12 ? (KINDS.find((kind) => kind.is(bytes)) ?? null) : null);
/** @param {string} type */
const extOf = (type) => KINDS.find((kind) => kind.type === type)?.ext ?? 'bin';

/** A new picture's id: 128 random bits, so an address cannot be guessed. */
const newId = () =>
  Array.from(crypto.getRandomValues(new Uint8Array(16)), (b) => b.toString(16).padStart(2, '0')).join('');

/** The address a picture is served at. @param {any} env @param {string} origin @param {string} id @param {string} type */
export function mediaUrl(env, origin, id, type) {
  const own = String(env?.BOT_URL ?? '').replace(/\/+$/, '');
  return `${/^https:\/\//.test(own) ? own : origin}${MEDIA_PATH}${id}.${extOf(type)}`;
}

/**
 * The panel's pictures: GET lists them, POST uploads one (managers), DELETE .../media/<id> removes one (managers).
 * @param {import('./botPanel.js').PanelCtx} ctx @param {Request} request @param {import('./botStore.js').Snapshot} snap
 * @param {import('../../src/bot/botAccessLaw.js').Level} level @param {import('./botAuth.js').PanelUser} user
 * @param {string} id
 */
export async function mediaRoute(ctx, request, snap, level, user, id) {
  const bucket = ctx.env?.BOT_MEDIA;
  if (!bucket) return fail('media-off', 503, ctx.cors, 'Picture uploads are not set up yet.');
  const origin = new URL(request.url).origin;
  if (request.method === 'GET' && !id) {
    const rows = await ctx.db
      .prepare('SELECT id, type, bytes, by_user, at FROM media WHERE guild_id = ? ORDER BY at DESC LIMIT ?')
      .bind(snap.guildId, MEDIA_FILES_MAX)
      .all();
    const files = (rows.results ?? []).map((/** @type {any} */ row) => ({
      id: String(row.id),
      url: mediaUrl(ctx.env, origin, String(row.id), String(row.type)),
      bytes: Number(row.bytes),
      by: String(row.by_user),
      at: Number(row.at),
    }));
    return json({ files, filesMax: MEDIA_FILES_MAX, bytesMax: MEDIA_GUILD_BYTES_MAX }, 200, ctx.cors);
  }
  if (!atLeast(level, 'manager')) return fail('level', 403, ctx.cors, 'Managers upload and remove pictures.');
  /** @param {string} action @param {string} target @param {any} detail */
  const record = (action, target, detail) =>
    audit(ctx.db, {
      guildId: snap.guildId,
      actorId: user.id,
      actorName: user.globalName || user.username,
      source: 'panel',
      action,
      target,
      detail,
      nowS: ctx.nowS,
    });
  if (request.method === 'DELETE' && id) {
    const row = await ctx.db
      .prepare('SELECT id FROM media WHERE id = ? AND guild_id = ?')
      .bind(id, snap.guildId)
      .first();
    if (!row) return fail('media', 404, ctx.cors, 'There is no such picture.');
    await bucket.delete(`media/${id}`);
    await ctx.db.prepare('DELETE FROM media WHERE id = ?').bind(id).run();
    await record('media.remove', id, {});
    return json({ ok: true, message: 'Removed. Messages that show it will show nothing there.' }, 200, ctx.cors);
  }
  if (request.method !== 'POST' || id) return fail('route', 404, ctx.cors);
  const bytes = await readCapped(request, MEDIA_BYTES_MAX);
  if (!bytes) return fail('too-big', 413, ctx.cors, 'A picture may be at most 8 MB.');
  const kind = kindOf(bytes);
  if (!kind) return fail('kind', 415, ctx.cors, 'Only PNG, JPEG, GIF and WebP pictures are kept.');
  const held = await ctx.db
    .prepare('SELECT COUNT(*) AS n, COALESCE(SUM(bytes), 0) AS size FROM media WHERE guild_id = ?')
    .bind(snap.guildId)
    .first();
  if (Number(held?.n ?? 0) >= MEDIA_FILES_MAX)
    return fail('full', 409, ctx.cors, `This server keeps ${MEDIA_FILES_MAX} pictures at most. Remove one first.`);
  if (Number(held?.size ?? 0) + bytes.length > MEDIA_GUILD_BYTES_MAX)
    return fail('full', 409, ctx.cors, 'This server has no room left for pictures. Remove one first.');
  const fresh = newId();
  await bucket.put(`media/${fresh}`, bytes, { httpMetadata: { contentType: kind.type } });
  await ctx.db
    .prepare('INSERT INTO media (id, guild_id, type, bytes, by_user, at) VALUES (?, ?, ?, ?, ?, ?)')
    .bind(fresh, snap.guildId, kind.type, bytes.length, user.id, ctx.nowS)
    .run();
  await record('media.upload', fresh, { type: kind.type, bytes: bytes.length });
  return json({ ok: true, url: mediaUrl(ctx.env, origin, fresh, kind.type), message: 'Uploaded.' }, 200, ctx.cors);
}

/**
 * GET /v1/media/<id>.<ext>: a kept picture, to anyone with its address. It never changes under its address.
 * @param {any} env @param {string} path
 */
export async function serveMedia(env, path) {
  const found = /^\/v1\/media\/([a-f0-9]{32})\.(png|jpg|gif|webp)$/.exec(path);
  if (!found || !env?.BOT_MEDIA) return new Response('Not found', { status: 404 });
  const object = await env.BOT_MEDIA.get(`media/${found[1]}`);
  if (!object) return new Response('Not found', { status: 404 });
  const type = String(object.httpMetadata?.contentType ?? '');
  if (!KINDS.some((kind) => kind.type === type)) return new Response('Not found', { status: 404 });
  return new Response(object.body, {
    status: 200,
    headers: {
      'content-type': type,
      'cache-control': 'public, max-age=31536000, immutable',
      'access-control-allow-origin': '*',
      'x-content-type-options': 'nosniff',
      'content-security-policy': "default-src 'none'",
    },
  });
}
