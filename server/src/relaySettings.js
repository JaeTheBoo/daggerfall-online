// The relay's settings at run time (net/relayCfg.js), the hub's half: which values it takes, the one walk that keeps one,
// and the staff page's reading and setting of them. A developer sets one with `/relay` (the hub's `cfg` frame), and an
// Aedra on the staff page with a signed order of its own kind ('rcfg', net/identityToken.js) that the account service
// pushes through the Worker's law door; both go through setRelayCfg, so a value is taken or refused by the same law.
// A setting is refused by its consumers' own law, so one answered as now in force is one they run: a role pasted as a
// mention, or a boss line missing a part, would otherwise be kept and fall back without a word.
import { verifyOrder, RELAY_CFG_KIND } from '../../src/net/identityToken.js';
import { RELAY_CFG_KEYS, RELAY_CFG_VARS, relayCfgValue } from '../../src/net/relayCfg.js';
import { cellSeedOf } from '../../src/net/cellTree.js';
import { GRANT_MODES } from '../../src/net/grantLaw.js';
import { ownModeRefusal } from '../../src/net/realm/ownedFields.js';
import { HERALD_FAMILIES, heraldThread } from '../../src/net/herald/heraldCard.js';
import { heraldRole } from '../../src/net/gate/gateHerald.js';
import { bodyConfig, BODY_DEFAULT, BODY_LINE_MAX } from '../../src/net/bossBody.js';
import { EVENT_KILL_MODES } from '../../src/net/eventKillLaw.js';
import { BOSS_BLOWS_MODES } from '../../src/net/bossBlowLaw.js';
import { STOCK_LAW_WORDS } from '../../src/net/realm/stockBook.js';
import { tokenGate } from '../../src/net/wire.js';

/** Whether an order's kind is a relay settings order's. @param {unknown} kind */
export const isRelayCfgKind = (kind) => kind === RELAY_CFG_KIND;

/** The settings staff set a second through the page, every staff member together; a burst of four at most. */
export const RELAY_CFG_SET_HZ_MAX = 1;
export const RELAY_CFG_SET_BURST = 4;

const BODY_KEYS = ['enforce', 'body', 'hull'];
const BODY_LINE_KEYS = ['depth', 'perS'];
/** The arena's player bouts: open (the setting's own word for unset), the hall's matchmaking shut, or that and private sessions. */
const ARENA_PVP_WORDS = ['open', 'queue', 'closed'];
const onOrOff = (k, v, what) => (v === 'on' || v === 'off' ? null : `${k} is on (${what}) or off`);
const oneOf = (k, v, words, what) => (words.includes(v) ? null : `${k} is ${words.join(', ')} - ${what}`);

/**
 * Why the hub refuses a relay setting (null: it takes it), by its consumers' own law. The words go back in the hub's
 * answer (`error`), which /relay shows its developer and the staff page its Aedra.
 * @param {string} k @param {string} v
 * @returns {string|null}
 */
export function relayCfgRefusal(k, v) {
  if (k === 'egDrain') return onOrOff(k, v, "the Spire's road shut - no new breach");
  if (k === 'groundGate') return onOrOff(k, v, 'a ground room refuses a build on an older ground');
  if (k === 'grantMode') return oneOf(k, v, GRANT_MODES, 'the spawn grants measure, enforce, or are off');
  if (k === 'grantRoll') return onOrOff(k, v, "an encounter's grant rolls its species from its seed");
  if (k === 'grantStrip') return onOrOff(k, v, 'the relay drops a foe record its grant does not stand');
  if (k === 'grantDoor') return onOrOff(k, v, 'a foes room refuses a build that does not stand on spawn grants');
  if (k === 'cellSeed') return cellSeedOf(v) === undefined ? 'cellSeed is off (the cell tree fixed at L0) or the level the directory seeds it at, 1 to 4 (2: 64-pixel cells)' : null;
  if (k === 'leaseDoor') return onOrOff(k, v, 'a lease room refuses a build that hands on no lease, and hears a socket in nothing but its ping while it holds no live lease');
  if (k === 'sdCollapse') return onOrOff(k, v, 'the first party to break the Hour collapses the Abyss Dungeon for all');
  if (k === 'lootDoor') return onOrOff(k, v, 'a loot room refuses a build that reads less loot than this relay');
  if (k === 'ownMode') return ownModeRefusal(v);
  // the homes' and the rooms' own words for these; each reads anything else as its default, so it is refused here
  if (k === 'claims') return oneOf(k, v, ['log', 'on', 'off'], 'log pays and counts, on holds');
  if (k === 'moves') return oneOf(k, v, ['log', 'on', 'off'], 'log counts, on puts the body back too');
  if (k === 'eventKills') return oneOf(k, v, EVENT_KILL_MODES, "who credits a world event's kills");
  if (k === 'bossBlows') return oneOf(k, v, BOSS_BLOWS_MODES, 'who rolls blows on a big boss');
  if (k === 'arenaPvp') return oneOf(k, v, ARENA_PVP_WORDS, 'the arena hall open, its queue shut, or that and private sessions');
  if (k === 'stockLaw') return stockLawRefusal(v);
  if (Object.values(HERALD_FAMILIES).some((family) => family.thread === k))
    return heraldThread(v) === null ? `${k} is a Discord thread's id, 15 to 21 digits - not its name or its link` : null;
  if (k !== 'bossBody') return heraldRole(v) === null ? `${k} is a Discord role's id, 15 to 21 digits - not its name or its mention` : null;
  let line = null;
  try {
    line = JSON.parse(v);
  } catch {
    // refused below
  }
  const known = (x, keys) => !!x && typeof x === 'object' && !Array.isArray(x) && Object.keys(x).every((key) => keys.includes(key));
  const whole = known(line, BODY_KEYS) && ['body', 'hull'].every((part) => line[part] === undefined || known(line[part], BODY_LINE_KEYS)) && bodyConfig(v) !== BODY_DEFAULT;
  return whole ? null : `bossBody is JSON {enforce, body: {depth, perS}, hull: {depth, perS}}, each part whole, each number 0 to ${BODY_LINE_MAX}`;
}

/** The stock's law: `none`, `all`, or its words joined by commas, each one the law knows. @param {string} v */
function stockLawRefusal(v) {
  const words = String(v).split(',').map((word) => word.trim());
  const known = v === 'none' || v === 'all' || (words.length > 0 && words.every((word) => STOCK_LAW_WORDS.includes(word)));
  return known ? null : `stockLaw is none, all, or any of ${STOCK_LAW_WORDS.join(', ')} joined by commas`;
}

/**
 * THE ONE WALK THAT KEEPS A SETTING, the frame's and the order's: refused in words, or kept in the hub's storage and in
 * force for the hub at once (and for a boss's room within RELAY_CFG_TTL_MS). `v` null hands the setting back to its var.
 * Answers `{ k, v }` (the value now in force, '' when neither the hub nor the var holds one) or `{ k, error }`.
 * @param {any} room the hub @param {string} k @param {string|null} v
 */
export async function setRelayCfg(room, k, v) {
  const refusal = v === null ? null : relayCfgRefusal(k, v);
  if (refusal) return { k, error: refusal };
  const cfg = { ...(await room._relayCfgOf()) };
  if (v === null) delete cfg[k];
  else cfg[k] = v;
  await room.state.storage.put('relaycfg', cfg);
  room._cfgKept(cfg, k);
  console.info('[cfg] set', k, v === null ? '(the var)' : v);
  return { k, v: relayCfgValue(cfg, room.env, k) ?? '' };
}

/**
 * Every setting as the hub stands: `held` the hub's own value (null when it holds none) and `fromVar` the Worker's var
 * beneath it (null when unset). The value in force is `held`, else `fromVar`.
 * @param {any} room the hub
 */
export async function relayCfgLook(room) {
  const cfg = await room._relayCfgOf();
  /** @type {Record<string, { held: string|null, fromVar: string|null }>} */
  const settings = {};
  for (const k of RELAY_CFG_KEYS) {
    const held = typeof cfg?.[k] === 'string' ? cfg[k] : null;
    const fromVar = room.env?.[RELAY_CFG_VARS[k]];
    settings[k] = { held, fromVar: typeof fromVar === 'string' ? fromVar : null };
  }
  return settings;
}

/**
 * A relay settings order taken at the hub's door: `look` answers `{ ok, settings }`, `set` answers `{ ok, k, v }`, a
 * refused value `{ ok: false, why: 'refused', k, error }`. A set's replay is refused, as a red line's is.
 * @param {any} room the hub @param {unknown} order @param {number} now
 */
export async function takeRelayCfgLaw(room, order, now) {
  if (typeof order !== 'string' || !order || order.length > 1024) return { ok: false };
  await room._loadKey();
  if (!room._verifyKey) return { ok: false };
  const verified = await verifyOrder(order, room._verifyKey, { subtle: crypto.subtle, nowS: Math.floor(now / 1000), kind: RELAY_CFG_KIND });
  if (!verified.ok) return { ok: false };
  const claims = verified.claims;
  if (claims.rw === 'look') return { ok: true, settings: await relayCfgLook(room) };
  const signature = order.slice(order.lastIndexOf('.') + 1);
  const spent = (room._relayCfgSaid ??= new Map());
  for (const [kept, expires] of spent) if (expires * 1000 <= now) spent.delete(kept);
  if (spent.has(signature)) return { ok: false, why: 'again' };
  const budget = tokenGate(room._relayCfgSets, now, RELAY_CFG_SET_HZ_MAX, RELAY_CFG_SET_BURST);
  room._relayCfgSets = budget.bucket;
  if (!budget.pass) return { ok: false, why: 'rate' };
  spent.set(signature, claims.e);
  const answer = await setRelayCfg(room, claims.rk, claims.rv);
  return answer.error ? { ok: false, why: 'refused', k: answer.k, error: answer.error } : { ok: true, k: answer.k, v: answer.v };
}

/**
 * The Worker's half: a relay settings order checked with the relay's key, then handed to the hub, whose answer is
 * passed back whole (a refusal's words included). A forged order wakes no room.
 * @param {string} order @param {{ key: any, hub: any, path: string, timeoutMs: number }} deps
 * @returns {Promise<Response>}
 */
export async function relayCfgAtDoor(order, { key, hub, path, timeoutMs }) {
  if (!key) return Response.json({ error: 'unavailable' }, { status: 503 });
  const verified = await verifyOrder(order, key, { subtle: crypto.subtle, nowS: Math.floor(Date.now() / 1000), kind: RELAY_CFG_KIND });
  if (!verified.ok) return Response.json({ error: 'bad law' }, { status: 403 });
  try {
    const answer = await hub.fetch(new Request(`https://relay.internal${path}`, { method: 'POST', body: JSON.stringify({ order }), signal: AbortSignal.timeout(timeoutMs) }));
    if (!answer?.ok) return Response.json({ error: 'unavailable' }, { status: 503 });
    const said = await answer.json().catch(() => null);
    if (said?.ok !== true) return Response.json({ ok: false, error: 'not taken', why: said?.why ?? null, k: said?.k ?? null, refusal: said?.error ?? null }, { status: 409 });
    return Response.json(said);
  } catch (e) {
    console.warn('[law] the hub, relay settings', e?.message ?? e);
    return Response.json({ error: 'unavailable' }, { status: 503 });
  }
}
