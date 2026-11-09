// @ts-check
// The relay's door for the game server's ask about its seats' partners (src/net/gsKinLaw.js). For each seat it asks the
// hub for the seat's party, keeps the partners in it, and tells the seat's home the pupil state that leaves
// (characterHome.js _relayed): the seat's owed level and the highest partner's that mentors it, 0 for none. The game
// server lays the same partners on the seat (game-server/src/seatKin.js). A seat whose party the hub does not say is
// answered null, and its home hears nothing.
import { importGsPassKey } from '../../src/net/gsPass.js';
import { openGsKin, GS_KIN_SIG_HEADER, GS_KIN_MAX_BYTES } from '../../src/net/gsKinLaw.js';
import { pupilMentorLevel } from '../../src/systems/mentorMode.js';
import { GATE_INTERNAL_PARTY, SOCIAL_ROOM } from '../../src/net/wire.js';
import { askHome } from './characterHome.js';

/** How long the door waits on the hub for one party. */
export const KIN_HUB_MS = 2000;

const json = (/** @type {unknown} */ body, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

/** GS_PASS_KEY imported once an isolate, as the secret it was read from. */
let held = { raw: /** @type {unknown} */ (undefined), key: /** @type {Promise<CryptoKey|null>} */ (Promise.resolve(null)) };
/** @param {any} env */
function keyOf(env) {
  const raw = env?.GS_PASS_KEY;
  if (raw !== held.raw) held = { raw, key: importGsPassKey(raw).catch(() => null) };
  return held.key;
}

/** The accounts in account `s`'s party on the hub, or null when the hub does not say. @param {any} env @param {string} s */
async function partyOf(env, s) {
  const rooms = env?.ROOMS;
  if (!rooms?.idFromName || !rooms?.get) return null;
  try {
    const res = await rooms.get(rooms.idFromName(SOCIAL_ROOM)).fetch(
      new Request(`https://relay.internal${GATE_INTERNAL_PARTY}`, {
        method: 'POST',
        body: JSON.stringify({ a: s }),
        signal: AbortSignal.timeout(KIN_HUB_MS),
      }),
    );
    const m = res?.ok ? (await res.json())?.m : null;
    return Array.isArray(m) ? m.filter((x) => typeof x === 'string') : null;
  } catch {
    return null;
  }
}

/**
 * The door: an ask sealed under GS_PASS_KEY, answered `{ ok, kin: [[ci, accounts | null]] }`. A stranger's post costs one
 * HMAC and wakes no hub.
 * @param {Request} request @param {any} env
 */
export async function gsKinDoor(request, env) {
  if (request.method !== 'POST') return json({ error: 'method' }, 405);
  const key = await keyOf(env);
  if (!key) return json({ error: 'no such room' }, 404);
  const said = Number(request.headers.get('content-length'));
  if (Number.isFinite(said) && said > GS_KIN_MAX_BYTES) return json({ error: 'body' }, 413);
  const raw = new Uint8Array(await request.arrayBuffer());
  if (raw.byteLength > GS_KIN_MAX_BYTES) return json({ error: 'body' }, 413);
  const ask = await openGsKin(key, raw, request.headers.get(GS_KIN_SIG_HEADER), Date.now());
  if (!ask) return json({ error: 'gs-kin' }, 403);
  const kin = await Promise.all(
    ask.asks.map(async (/** @type {any} */ k) => {
      const party = await partyOf(env, k.s);
      if (!party) return [k.ci, null];
      const near = k.near.filter((/** @type {any[]} */ n) => n[0] !== k.s && party.includes(n[0]));
      const ml = pupilMentorLevel(k.pl, near.map((/** @type {any[]} */ n) => n[1])) ?? 0;
      if (env?.CHARACTERS) await askHome(env, k.ci, { t: 'rel', evs: [{ ci: k.ci, k: 'pupil', pl: k.pl, ml }] });
      return [k.ci, near.map((/** @type {any[]} */ n) => n[0])];
    }),
  );
  return json({ ok: true, kin });
}
