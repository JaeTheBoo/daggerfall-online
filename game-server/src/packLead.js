// @ts-check
// The level a dungeon's packs grow by (src/systems/packGrowth.js), set once as its foes first stand: the level of the
// party's leader, whoever of the party came in first, and among strangers the level of the first one in. The leader may
// not be here, so the relay is asked (server/src/gsLead.js), and a relay that does not answer in time leaves the first
// one's own. A room built again stands the packs it kept.
import { importGsPassKey } from '../../src/net/gsPass.js';
import { GS_LEAD_PATH, GS_LEAD_SIG_HEADER, sealGsLead } from '../../src/net/gsLeadLaw.js';
import { packsGrowAt } from '../../src/characters/foeCompanions.js';
import { leaderPackLevel } from '../../src/systems/packGrowth.js';
import { packLevelFor } from '../../src/systems/packLevel.js';

/** How long one ask waits on the relay: the dungeon's foes stand after it. */
export const LEAD_WAIT_MS = 1500;

/** Answers the level an account's party's packs grow by, or null for one in no party and for no answer.
 *  @typedef {(account: string) => Promise<number | null>} LeadAsker */

/**
 * The relay's asker at `url` (GS_HOME_URL) under GS_PASS_KEY `secret`, or null without either. A relay that does not
 * answer is said once until it answers again.
 * @param {{ url?: string | null, secret?: string | null, fetch?: typeof globalThis.fetch, log?: (line: string) => void }} [options]
 * @returns {Promise<LeadAsker | null>}
 */
export async function leadAskerOf({ url = null, secret = null, fetch = globalThis.fetch, log = () => {} } = {}) {
  if (!url || !secret) return null;
  const key = await importGsPassKey(secret);
  if (!key) return null;
  let said = false;
  return async (account) => {
    try {
      const { body, sig } = await sealGsLead(key, account, Date.now());
      const response = await fetch(`${url}${GS_LEAD_PATH}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', [GS_LEAD_SIG_HEADER]: sig },
        body,
        signal: globalThis.AbortSignal.timeout(LEAD_WAIT_MS),
      });
      if (!response.ok) throw new Error(`it answered ${response.status}`);
      const { lead, rest } = await response.json();
      said = false;
      return leaderPackLevel(lead, Array.isArray(rest) ? rest.filter(Number.isInteger) : []);
    } catch (e) {
      if (!said)
        log(
          `packs: the relay did not say a leader's level (${/** @type {any} */ (e)?.message ?? e}), so packs grow by the first player's`,
        );
      said = true;
      return null;
    }
  };
}

/**
 * The level the packs of the dungeon at `location` grow by, 0 where they do not grow.
 * @param {{ location: any, kept: { pack?: number } | null, account?: string | null, level: number,
 *   askLead?: LeadAsker | null }} room `kept` what the room kept at its last drop (roomKeep.js), `account` and `level`
 *   the first player's
 */
export async function roomPackLevel({ location, kept, account = null, level, askLead = null }) {
  if (!packsGrowAt(location)) return 0;
  // the dead of a kept room are known by their place among its foes, so it stands as it stood
  if (kept) return kept.pack ?? 0;
  if (!packLevelFor(level)) return 0;
  return (account && askLead ? await askLead(account) : null) ?? level;
}
