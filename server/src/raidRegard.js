// @ts-check
// A raid's cleanse told to the home of each character who earned it. The relay's town cell holds the count and who
// struck a raider from the town's pixel (src/net/raid/raidLaw.js raidEarned), and a character on that pixel as the
// raid is cleansed earns what Daggerfall's GrantReputation gives (src/systems/raidingParties.js), the page's own rule.
// Where the server holds the guilds the home has the judge give it on the save the home holds, so the regard is the
// server's and the page's own grant is told back over.
import { askHome, charHomesOn } from './characterHome.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { mapPixelOfWire } from '../../src/net/wire.js';
import { RAID_KEY_RE, raidLaneOfRegion } from '../../src/net/raid/raidLaw.js';

/** The raids a home remembers giving the regard of. The town cell tells a cleanse once; a tell heard again gives none. */
export const RAIDS_KEPT = 16;

/** The region a raid's key names (raidingParties.js raidKey: its first field), or -1. @param {unknown} key */
export const raidRegionOfKey = (key) => {
  const r = typeof key === 'string' && RAID_KEY_RE.test(key) ? Number(key.slice(0, key.indexOf(':'))) : -1;
  return raidLaneOfRegion(r) >= 0 ? r : -1;
};

/**
 * Tells the cleanse of ledger `led` to each realm character whose socket in the town cell `room` is an earning
 * account's (`earned`, by the token's subject) and stands on the town's pixel, once a character. Unawaited: the
 * cleanse's word goes out meanwhile, and a home that does not keep it is logged. Answers the characters told.
 * @param {any} room the town cell's Room @param {any} led @param {Array<[string, unknown]>} earned
 */
export function tellRaidRegard(room, led, earned) {
  const env = room?.env;
  if (!charHomesOn(env) || !env.CHARACTERS || raidRegionOfKey(led?.key) < 0) return [];
  const subs = new Set(earned.map(([acct]) => acct));
  /** @type {Set<string>} */
  const told = new Set();
  for (const [, b] of [...room._all()]) {
    if (typeof b?.ci !== 'string' || !REALM_CHARACTER_RE.test(b.ci) || told.has(b.ci) || !subs.has(b.sub)) continue;
    if (!Number.isFinite(b.pose?.x) || !Number.isFinite(b.pose?.z)) continue;
    const [px, py] = mapPixelOfWire(b.pose.x, b.pose.z);
    if (px !== led.px || py !== led.py) continue;
    told.add(b.ci);
    void askHome(env, b.ci, { t: 'raid', w: led.key }).then((r) => {
      if (r?.ok !== true) console.warn(`[raid] ${b.ci} regard of ${led.key} not kept: ${r?.why ?? 'no answer'}`);
    });
  }
  return [...told];
}
