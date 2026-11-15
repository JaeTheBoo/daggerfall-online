// @ts-check
// A raid's kills as the game server tells them (src/net/eventKillLaw.js), handed to the raided town's cell by the
// room's door (eventKills.js). A raider's tag is its raid's key, so a kill is folded into every live ledger this
// cell keeps under that key: the day rolls one. Under `server` the kill is the ledger's credit: its count, its
// killer's deaths, the strike of everyone the server saw strike the raider, and the cleanse at the target. Under
// `log` it is counted beside the page's credit and the two are compared.
import { raidLedgerId, foldRaidKill, raidCleansed, raidLedgerState, raidPartyKind, raidDeathCounts, RAID_ACCOUNTS_MAX } from '../../src/net/raid/raidLaw.js';
import { eventKillFresh, eventTally, eventDisagreement } from '../../src/net/eventKillLaw.js';
import { RAID_LEDGER_PREFIX, worldRoom } from './relay.js';
import { eventKillsMode } from './eventKillsMode.js';

/** Where a cell keeps the kills of a raid no ledger here has been made for yet, by the raid's key. */
const KEPT_PREFIX = 'raidkills:';
/** The most kills kept for one raid, and how long each waits for its ledger: a raid's first word comes within a
 *  moment of its first raider, and a raid lasts less than this. */
export const RAID_KILLS_KEPT_MAX = 256;
export const RAID_KILLS_KEPT_MS = 2 * 3_600_000;

/** Whether this cell keeps any ledger of raid `key` in cell `cell`, live or over. @param {any} room @param {string} key @param {string} cell */
async function ledgerMade(room, key, cell) {
  for (const [, v] of await room.state.storage.list({ prefix: RAID_LEDGER_PREFIX })) if (v?.key === key && worldRoom(v.px, v.py) === cell) return true;
  return false;
}

/**
 * The kills of raid `key` told before any player's word made its ledger here: kept, each with its batch's producer,
 * until the ledger is made (raidKeptFold). Answers how many were kept.
 * @param {any} room @param {string} key @param {string} producer @param {any[]} kills @param {number} now
 */
async function keepKills(room, key, producer, kills, now) {
  const at = `${KEPT_PREFIX}${key}`;
  const kept = ((await room.state.storage.get(at)) ?? []).filter((/** @type {any} */ e) => now - e.at < RAID_KILLS_KEPT_MS);
  for (const kill of kills) if (!kept.some((/** @type {any} */ e) => e.p === producer && e.kill.ci === kill.ci && e.kill.s === kill.s)) kept.push({ p: producer, at: now, kill });
  await room.state.storage.put(at, kept.slice(-RAID_KILLS_KEPT_MAX));
  return kills.length;
}

/**
 * A raid's ledger just made by a word from its town (index.js): the kills told before it are folded into it by the
 * setting, as raidKills folds them, and forgotten. Answers how many were credited.
 * @param {any} room the cell's Room @param {any} led @param {number} now
 */
export async function raidKeptFold(room, led, now) {
  const at = `${KEPT_PREFIX}${led.key}`;
  const kept = await room.state.storage.get(at);
  if (!Array.isArray(kept) || !kept.length) return 0;
  await room.state.storage.delete(at);
  const mode = await eventKillsMode(room.env, now);
  let credited = 0;
  for (const { p, at: told, kill } of kept) {
    if (now - told >= RAID_KILLS_KEPT_MS || mode === 'page' || !eventKillFresh(led, p, kill)) continue;
    if (mode === 'server') credited += foldRaidKill(led, kill).credited;
    else logKill(led, kill);
  }
  return credited;
}

/** The live ledgers this cell keeps for raid `key` in cell `cell`: the instance's copy of each, kept from here.
 *  @param {any} room @param {string} key @param {string} cell @param {number} now */
async function ledgersOf(room, key, cell, now) {
  const out = [];
  for (const [, v] of await room.state.storage.list({ prefix: RAID_LEDGER_PREFIX })) {
    if (!v || typeof v !== 'object' || v.key !== key) continue;
    const id = raidLedgerId(v);
    const led = room._raids.get(id) ?? v;
    if (!Number.isSafeInteger(led.st) || now >= room._raidEndsAt(led) || worldRoom(led.px, led.py) !== cell) continue;
    room._raidKeep(id, led);
    out.push(led);
  }
  return out;
}

/** Under `log`: the raid's count by the page's word against the game server's kills, logged once a raid when the
 *  two have stood apart. @param {any} led @param {number} now */
export function raidKillsCompared(led, now) {
  const line = eventDisagreement(led, 'count', led.n, eventTally(led).n, now);
  if (line) console.log(`[event kills] raid ${led.key}: ${line}`);
}

/** Under `log`: one of the party's deaths counted beside the page's credit, by the count's own rule. @param {any} led */
function logDeath(led) {
  const sk = eventTally(led);
  sk.fd = (sk.fd ?? 0) + 1;
  if (raidDeathCounts(led, sk.fd)) sk.n++;
}

/**
 * Under `log`: a kill of one of the party counted beside the page's credit, and each account the game server saw
 * strike it kept (`sk.s`), as `server` marks them (foldRaidKill), so a cleanse knows whose part the server saw.
 * @param {any} led @param {any} kill
 */
function logKill(led, kill) {
  if (!raidPartyKind(led.ty, kill.t)) return;
  const sk = eventTally(led);
  sk.s ??= {};
  if (!led.cl) for (const acct of [...(kill.nb === 1 ? [] : [kill.a]), ...kill.w]) if (sk.s[acct] || Object.keys(sk.s).length < RAID_ACCOUNTS_MAX) sk.s[acct] = 1;
  if (sk.n < led.tg) logDeath(led);
}

/**
 * Whether the game server saw `acct` strike one of the raid's party: every earner's part under `server`, where the
 * ledger's strikes are the server's alone, and the ones logKill kept under `log`. A skills:server realm pays a raid's
 * Renown on such a part alone (server-account/src/raids.js).
 * @param {any} led @param {string} mode @param {string} acct
 */
export const raidStrikeSeen = (led, mode, acct) => mode === 'server' || (mode === 'log' && led.sk?.s?.[acct] === 1);

/**
 * The kills of one batch that fell in `cell`, each once a ledger. Answers how many were taken.
 * @param {any} room the cell's Room (index.js) @param {string} cell @param {string} producer @param {any[]} kills
 * @param {string} mode `log` or `server` @param {number} now
 */
export async function raidKills(room, cell, producer, kills, mode, now) {
  let taken = 0;
  for (const key of new Set(kills.map((k) => k.e))) {
    // a raid no word from its town has made a ledger for yet: its kills wait here for it, never dropped
    if (!(await ledgerMade(room, key, cell))) {
      taken += await keepKills(room, key, producer, kills.filter((k) => k.e === key), now);
      continue;
    }
    for (const led of await ledgersOf(room, key, cell, now)) {
      // a cleanse being minted is said in a moment: the raid needs no more deaths
      if (room._raidCleaning.has(raidLedgerId(led))) continue;
      let credited = 0;
      let fresh = 0;
      for (const kill of kills) {
        if (kill.e !== key || !eventKillFresh(led, producer, kill)) continue;
        fresh++;
        if (mode === 'server') credited += foldRaidKill(led, kill).credited;
        else logKill(led, kill);
      }
      if (!fresh) continue;
      taken += fresh;
      if (mode === 'server' && raidCleansed(led) && !led.cl) {
        await room._raidClean(led, now);
        continue;
      }
      // compared before it is kept, so a wake neither forgets a place that differs nor logs it again
      if (mode === 'log') raidKillsCompared(led, now);
      await room._raidSave(led, now);
      if (credited > 0) room._raidFan(raidLedgerState(led));
    }
  }
  return taken;
}
