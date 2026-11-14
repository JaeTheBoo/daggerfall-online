// @ts-check
// A raid's kills as the game server tells them (src/net/eventKillLaw.js), handed to the raided town's cell by the
// room's door (eventKills.js). A raider's tag is its raid's key, so a kill is folded into every live ledger this
// cell keeps under that key: the day rolls one. Under `server` the kill is the ledger's credit: its count, its
// killer's deaths, the strike of everyone the server saw strike the raider, and the cleanse at the target. Under
// `log` it is counted beside the page's credit and the two are compared.
import { raidLedgerId, foldRaidKill, raidCleansed, raidLedgerState, raidPartyKind, raidDeathCounts } from '../../src/net/raid/raidLaw.js';
import { eventKillFresh, eventTally, eventDisagreement } from '../../src/net/eventKillLaw.js';
import { RAID_LEDGER_PREFIX, worldRoom } from './relay.js';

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
 * The kills of one batch that fell in `cell`, each once a ledger. Answers how many were taken.
 * @param {any} room the cell's Room (index.js) @param {string} cell @param {string} producer @param {any[]} kills
 * @param {string} mode `log` or `server` @param {number} now
 */
export async function raidKills(room, cell, producer, kills, mode, now) {
  let taken = 0;
  for (const key of new Set(kills.map((k) => k.e))) {
    for (const led of await ledgersOf(room, key, cell, now)) {
      // a cleanse being minted is said in a moment: the raid needs no more deaths
      if (room._raidCleaning.has(raidLedgerId(led))) continue;
      let credited = 0;
      let fresh = 0;
      for (const kill of kills) {
        if (kill.e !== key || !eventKillFresh(led, producer, kill)) continue;
        fresh++;
        if (mode === 'server') credited += foldRaidKill(led, kill).credited;
        else if (eventTally(led).n < led.tg && raidPartyKind(led.ty, kill.t)) logDeath(led);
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
