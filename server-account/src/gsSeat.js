// The game server's read of a seat: the realm character a player's identity token names, and the
// pieces taken out of the home the player stands in. The token is the proof, so the route takes
// no session: the game server forwards the token its player joined with. A save the game server
// already holds (`seq` the same) is not sent again.
import { verifyToken, importPublicKeyB64, MAX_TTL_S } from '../../src/net/identityToken.js';
import { overRate } from './accounts.js';
import { getRealmBlob, realmSaveTextOf } from './realm.js';
import { homeHiddenOf } from './decor.js';
import { firmOf } from './vault.js';

export const GS_SEAT_PATH = '/v1/gs/seat';
/** The status each refusal answers with. */
export const GS_SEAT_STATUS = Object.freeze({ 'no-identity-key': 503, token: 401, rate: 429, body: 400 });

let keyFor = { raw: null, key: null };

/** @param {any} ctx the request's (db, subtle, nowS) with the realm's bucket @param {any} env @param {any} body */
export async function gsSeat(ctx, env, body) {
  const raw = String(env.IDENTITY_PUBLIC_KEY ?? '');
  if (!raw) return { error: 'no-identity-key' };
  if (keyFor.raw !== raw) keyFor = { raw, key: await importPublicKeyB64(raw, { subtle: ctx.subtle }) };
  if (!keyFor.key || typeof body?.tok !== 'string') return { error: 'body' };
  // the game server hands on the token its seat joined with, the game server's own (identityToken.js TOKEN_AUDIENCES)
  const r = await verifyToken(body.tok, keyFor.key, { subtle: ctx.subtle, nowS: ctx.nowS, maxTtlS: MAX_TTL_S, aud: 'gs' });
  if (!r.ok) return { error: 'token' };
  const { s, rc, ci } = r.claims;
  if (await overRate(ctx, `gs:${s}`, 60)) return { error: 'rate' };
  const home = body.home && typeof body.home === 'object' ? body.home : null;
  const hidden = home ? { hidden: await homeHiddenOf(ctx, home.mapId, home.buildingKey) } : {};
  if (rc !== 1 || typeof ci !== 'string') return { seq: null, ...hidden };
  const blob = await getRealmBlob(ctx, s, ci);
  if (!blob.ok) return { seq: null, ...hidden };
  // the character's sky beside its save, read each time: a star bought since the save moves no save
  const firm = await firmOf(ctx, env, s, ci);
  if (body.seq === blob.seq) return { seq: blob.seq, ...hidden, ...firm };
  return { seq: blob.seq, save: await realmSaveTextOf(blob.object), ...hidden, ...firm };
}

export const _resetGsSeatKey = () => {
  keyFor = { raw: null, key: null };
};
