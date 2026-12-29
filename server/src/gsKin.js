// @ts-check
// The relay's door for the game server's ask about its seats' partners (src/net/gsKinLaw.js). One ask of the hub reads
// every seat's party. For each seat the door keeps the partners in it, and tells the seat's home the pupil state that
// leaves (characterHome.js _relayed): the seat's owed level and the highest partner's that mentors it, 0 for none. A
// home that holds that state already, as the ask says, is not told again. The answer names the state the home holds, so
// the game server says it at the next ask. The game server lays the same partners on the seat
// (game-server/src/seatKin.js). A seat whose party the hub does not say is answered null, and its home hears nothing.
// A room answers a home's ask for a pupil outside the game server's rooms the same way (pupilNear.js).
import { openGsKin, GS_KIN_SIG_HEADER, GS_KIN_MAX_BYTES } from '../../src/net/gsKinLaw.js';
import { mentorEngages, pupilMentorLevel } from '../../src/systems/mentorMode.js';
import { GATE_INTERNAL_PARTY, SOCIAL_ROOM } from '../../src/net/wire.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { armsOk } from '../../src/net/siege/siegeRef.js';
import { bodyUpTo } from '../../src/net/bodyUpTo.js';
import { askHome } from './characterHome.js';
import { gsPassKeyOf } from './gsPassKey.js';

/** How long the door waits on the hub for one party. */
export const KIN_HUB_MS = 2000;
/** How long a room waits on the hub for a pupil's party, within its home's wait (pupilNear.js NEAR_WAIT_MS). */
export const NEAR_HUB_MS = 1500;

const json = (/** @type {unknown} */ body, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

/**
 * The hub's answer to `ask` about parties (index.js _gatePartyInternal) within `waitMs`, or null where it gives none.
 * @param {any} env @param {object} ask @param {number} waitMs
 */
export async function askHubParty(env, ask, waitMs) {
  const rooms = env?.ROOMS;
  if (!rooms?.idFromName || !rooms?.get) return null;
  try {
    const res = await rooms.get(rooms.idFromName(SOCIAL_ROOM)).fetch(
      new Request(`https://relay.internal${GATE_INTERNAL_PARTY}`, {
        method: 'POST',
        body: JSON.stringify(ask),
        signal: AbortSignal.timeout(waitMs),
      }),
    );
    return res?.ok ? await res.json() : null;
  } catch {
    return null;
  }
}

/**
 * The accounts in the party of each of `accounts` on the hub, read in one ask of it within `waitMs`: none for an
 * account the hub does not say.
 * @param {any} env @param {string[]} accounts @param {number} [waitMs]
 */
async function partiesOf(env, accounts, waitMs = KIN_HUB_MS) {
  /** @type {Map<string, string[]>} */
  const parties = new Map();
  const ms = (await askHubParty(env, { as: accounts }, waitMs))?.ms;
  if (Array.isArray(ms))
    accounts.forEach((s, i) => Array.isArray(ms[i]) && parties.set(s, ms[i].filter((/** @type {unknown} */ x) => typeof x === 'string')));
  return parties;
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
  const raw = await bodyUpTo(request, GS_KIN_MAX_BYTES);
  if (!raw) return json({ error: 'body' }, 413);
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

/**
 * The level a socket's token signs for a realm character its judge has seen, as the game server reads a seat's
 * (game-server/src/sheet.js sheetLevel), else null. @param {any} b a socket's attachment
 */
const signedLevel = (b) => (b?.ci && armsOk(b.wa) && Number.isSafeInteger(b.cl) && b.cl >= 1 ? b.cl : null);

/**
 * A home's ask of the room its page stands in (pupilNear.js): whether character `ci`'s socket stands here in cell or
 * place `wr`, and the highest level of the others here in its party on the hub that mentors it, 0 for none. Each level
 * is the one its token signs. The hub is asked only when one here could mentor the pupil.
 * @param {any} room the Room (index.js) @param {Request} request
 */
export async function pupilNearInternal(room, request) {
  const body = await request.json().catch(() => null);
  const ci = body?.ci;
  const wr = body?.wr;
  if (typeof ci !== 'string' || !REALM_CHARACTER_RE.test(ci) || typeof wr !== 'string') return json({ error: 'ask' }, 400);
  /** @type {any} */
  let me = null;
  /** @type {any[]} */
  const others = [];
  for (const [ws, b] of room._reals()) {
    if (b?.key !== wr || typeof b.sub !== 'string' || b.hid || room._dead?.has(ws) || room._gone?.has(ws)) continue;
    if (signedLevel(b) == null) continue;
    if (b.ci === ci) me ??= b;
    else others.push(b);
  }
  if (!me) return json({ ok: true, here: false, ml: 0 });
  const pl = /** @type {number} */ (signedLevel(me));
  const able = others.filter((b) => b.sub !== me.sub && mentorEngages(signedLevel(b), pl));
  if (!able.length) return json({ ok: true, here: true, pl, ml: 0 });
  const party = (await partiesOf(room.env, [me.sub], NEAR_HUB_MS)).get(me.sub) ?? [];
  const ml = pupilMentorLevel(pl, able.filter((b) => party.includes(b.sub)).map(signedLevel)) ?? 0;
  return json({ ok: true, here: true, pl, ml });
}
