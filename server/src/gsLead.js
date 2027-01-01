// @ts-check
// The relay's door for the game server's ask of the level a party's packs grow by (src/net/gsLeadLaw.js), and the hub's
// half of it. The hub answers the level each member's page last said in its pose (net/social.js `cl`), the leader's
// apart. That is a page's own word: it sets only how large its own party's packs are, which pay by their size.
import { bodyUpTo } from '../../src/net/bodyUpTo.js';
import { GS_LEAD_MAX_BYTES, GS_LEAD_SIG_HEADER, openGsLead } from '../../src/net/gsLeadLaw.js';
import { askHubParty } from './gsKin.js';
import { gsPassKeyOf } from './gsPassKey.js';

/** How long the door waits on the hub: under the game server's own wait, whose dungeon stands meanwhile. */
const LEAD_HUB_MS = 1000;

const json = (/** @type {unknown} */ body, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

/** @typedef {{ lead: number | null, rest: number[] }} PartyLevels
 * `lead` the leader's level, null in no party or where the leader said none, and `rest` the other members' */

/**
 * The levels of the party of `account`, on the hub.
 * @param {any} hub the hub's Room (index.js) @param {string} account
 * @returns {Promise<PartyLevels>}
 */
export async function partyLevels(hub, account) {
  const now = Date.now();
  const record = await hub._acct(account);
  const party = record ? (await hub._myParty(account, record, now))[0] : null;
  if (!party) return { lead: null, rest: [] };
  const { members } = hub._partyView(party, await hub._accts(party.members), now);
  /** @type {(member: any) => number | null} */
  const levelOf = (member) => (member.online && Number.isInteger(member.p?.cl) ? member.p.cl : null);
  const rest = members.filter((/** @type {any} */ member) => member.acct !== party.leader).map(levelOf);
  return {
    lead: levelOf(members.find((/** @type {any} */ member) => member.acct === party.leader) ?? {}),
    rest: rest.filter((/** @type {number | null} */ level) => level !== null),
  };
}

/**
 * The door: an ask sealed under GS_PASS_KEY, answered `{ ok, lead, rest }` (PartyLevels).
 * @param {Request} request @param {any} env
 */
export async function gsLeadDoor(request, env) {
  if (request.method !== 'POST') return json({ error: 'method' }, 405);
  const key = await gsPassKeyOf(env);
  if (!key) return json({ error: 'no such room' }, 404);
  const raw = await bodyUpTo(request, GS_LEAD_MAX_BYTES);
  if (!raw) return json({ error: 'body' }, 413);
  const ask = await openGsLead(key, raw, request.headers.get(GS_LEAD_SIG_HEADER), Date.now());
  if (!ask) return json({ error: 'gs-lead' }, 403);
  const levels = await askHubParty(env, { lead: ask.s }, LEAD_HUB_MS);
  return Array.isArray(levels?.rest) ? json({ ok: true, ...levels }) : json({ error: 'hub' }, 503);
}
