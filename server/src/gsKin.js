// @ts-check
// The relay's door for the game server's ask about its seats' partners (src/net/gsKinLaw.js). One ask of the hub reads
// every seat's party. For each seat the door keeps the partners in it, and tells the seat's home the pupil state that
// leaves (characterHome.js _relayed): the seat's owed level and the highest partner's that mentors it, 0 for none. A
// home that holds that state already, as the ask says, is not told again. The answer names the state the home holds, so
// the game server says it at the next ask. The game server lays the same partners on the seat
// (game-server/src/seatKin.js). A seat whose party the hub does not say is answered null, and its home hears nothing.
import { openGsKin, GS_KIN_SIG_HEADER, GS_KIN_MAX_BYTES } from '../../src/net/gsKinLaw.js';
import { pupilMentorLevel } from '../../src/systems/mentorMode.js';
import { GATE_INTERNAL_PARTY, SOCIAL_ROOM } from '../../src/net/wire.js';
import { askHome } from './characterHome.js';
import { gsPassKeyOf } from './gsPassKey.js';

/** How long the door waits on the hub for one party. */
export const KIN_HUB_MS = 2000;

const json = (/** @type {unknown} */ body, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

/**
 * The accounts in the party of each of `accounts` on the hub, read in one ask of it: none for an account the hub does
 * not say.
 * @param {any} env @param {string[]} accounts
 */
async function partiesOf(env, accounts) {
  /** @type {Map<string, string[]>} */
  const parties = new Map();
  const rooms = env?.ROOMS;
  if (!rooms?.idFromName || !rooms?.get) return parties;
  try {
    const res = await rooms.get(rooms.idFromName(SOCIAL_ROOM)).fetch(
      new Request(`https://relay.internal${GATE_INTERNAL_PARTY}`, {
        method: 'POST',
        body: JSON.stringify({ as: accounts }),
        signal: AbortSignal.timeout(KIN_HUB_MS),
      }),
    );
    const ms = res?.ok ? (await res.json())?.ms : null;
    if (Array.isArray(ms))
      accounts.forEach((s, i) => Array.isArray(ms[i]) && parties.set(s, ms[i].filter((/** @type {unknown} */ x) => typeof x === 'string')));
    return parties;
  } catch {
    return parties;
  }
}

/**
 * The door: an ask sealed under GS_PASS_KEY, answered `{ ok, kin: [[ci, accounts | null, pupil state?]] }`, the state
 * named when the seat's home holds it. A stranger's post costs one HMAC and wakes no hub.
 * @param {Request} request @param {any} env
 */
export async function gsKinDoor(request, env) {
  if (request.method !== 'POST') return json({ error: 'method' }, 405);
  const key = await gsPassKeyOf(env);
  if (!key) return json({ error: 'no such room' }, 404);
  const said = Number(request.headers.get('content-length'));
  if (Number.isFinite(said) && said > GS_KIN_MAX_BYTES) return json({ error: 'body' }, 413);
  const raw = new Uint8Array(await request.arrayBuffer());
  if (raw.byteLength > GS_KIN_MAX_BYTES) return json({ error: 'body' }, 413);
  const ask = await openGsKin(key, raw, request.headers.get(GS_KIN_SIG_HEADER), Date.now());
  if (!ask) return json({ error: 'gs-kin' }, 403);
  const parties = await partiesOf(env, [...new Set(ask.asks.map((/** @type {any} */ k) => k.s))]);
  const kin = await Promise.all(
    ask.asks.map(async (/** @type {any} */ k) => {
      const party = parties.get(k.s);
      if (!party) return [k.ci, null];
      const near = k.near.filter((/** @type {any[]} */ n) => n[0] !== k.s && party.includes(n[0]));
      const accounts = near.map((/** @type {any[]} */ n) => n[0]);
      const pu = [k.pl, pupilMentorLevel(k.pl, near.map((/** @type {any[]} */ n) => n[1])) ?? 0];
      if (k.pu?.[0] === pu[0] && k.pu[1] === pu[1]) return [k.ci, accounts, pu];
      const ev = { ci: k.ci, k: 'pupil', pl: pu[0], ml: pu[1] };
      const told = env?.CHARACTERS ? await askHome(env, k.ci, { t: 'rel', evs: [ev] }) : null;
      return told?.ok && told.held !== false ? [k.ci, accounts, pu] : [k.ci, accounts];
    }),
  );
  return json({ ok: true, kin });
}
