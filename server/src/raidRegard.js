// @ts-check
// A raid's cleanse told to the home of each character who earned it. The relay's town cell holds the count and who
// struck a raider from the town's pixel (src/net/raid/raidLaw.js raidEarned), and a character on that pixel as the
// raid is cleansed earns what Daggerfall's GrantReputation gives (src/systems/raidingParties.js), the page's own rule.
// Where the server holds the guilds the home has the judge give it on the save the home holds, so the regard is the
// server's and the page's own grant is told back over. The homes still owed the tell ride the cleansed ledger (`ho`),
// and each word the cell hears on that raid tells them again until each home keeps it.
import { askHome, charHomesOn } from './characterHome.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { mapPixelOfWire } from '../../src/net/wire.js';
import { RAID_KEY_RE, raidLaneOfRegion } from '../../src/net/raid/raidLaw.js';
import { RAIDS_HELD, heldOf, newHeld } from '../../src/net/realm/heldClock.js';

/** The raids a home remembers giving the regard of, on its held clock (`rd`). */
export const RAIDS_KEPT = RAIDS_HELD;
/** The raids home `h` gave the regard of. @param {any} h @returns {string[]} */
export const raidsGiven = (h) => /** @type {any} */ (heldOf(h?.heldClock))?.rd ?? [];
/** Held clock `held` with raid `key` given. @param {unknown} held @param {string} key */
export const clockRaided = (held, key) => {
  const clock = /** @type {any} */ (heldOf(held) ?? newHeld());
  return { ...clock, rd: [...(clock.rd ?? []), key].slice(-RAIDS_KEPT) };
};

/** The region a raid's key names (raidingParties.js raidKey: its first field), or -1. @param {unknown} key */
export const raidRegionOfKey = (key) => {
  const r = typeof key === 'string' && RAID_KEY_RE.test(key) ? Number(key.slice(0, key.indexOf(':'))) : -1;
  return raidLaneOfRegion(r) >= 0 ? r : -1;
};

/** The tells in flight, by ledger key and character: a word heard meanwhile asks no second time. */
const asking = new Set();
/**
 * Raid `led`'s tell asked of character `ci`'s home: kept (a home that gave it, or had), the character leaves the
 * ledger's owed homes, and the room keeps the ledger so. Unawaited by the cleanse's word.
 * @param {any} room @param {any} led @param {string} ci
 */
function tellOne(room, led, ci) {
  const k = `${led.key}|${ci}`;
  if (asking.has(k)) return;
  asking.add(k);
  void askHome(room.env, ci, { t: 'raid', w: led.key })
    .then(async (r) => {
      if (r?.ok !== true) {
        console.warn(`[raid] ${ci} regard of ${led.key} not kept: ${r?.why ?? 'no answer'}; told again at its next word`);
        return;
      }
      led.ho = (led.ho ?? []).filter((/** @type {string} */ x) => x !== ci);
      if (typeof room._raidSave === 'function') await room._raidSave(led, Date.now());
    })
    .catch((e) => console.warn(`[raid] ${ci} regard of ${led.key}: ${e?.message ?? e}`))
    .finally(() => asking.delete(k));
}

/**
 * Tells the cleanse of ledger `led` to each realm character whose socket in the town cell `room` is an earning
 * account's (`earned`, by the token's subject) and stands on the town's pixel, once a character. Each is owed the tell
 * on the ledger (`ho`) until its home keeps it. Answers the characters told.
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
  }
  led.ho = [...new Set([...(led.ho ?? []), ...told])];
  // kept with the ledger at once, so a relay that stops before any home answers still owes them
  if (told.size && typeof room._raidSave === 'function') void room._raidSave(led, Date.now());
  for (const ci of told) tellOne(room, led, ci);
  return [...told];
}

/** A word the town cell heard on cleansed raid `led`: each home still owed its tell is told again. Answers them.
 *  @param {any} room @param {any} led */
export function raidRegardOwed(room, led) {
  if (!led?.cl || !Array.isArray(led.ho) || !led.ho.length || !charHomesOn(room?.env) || !room.env.CHARACTERS) return [];
  const owed = led.ho.filter((/** @type {unknown} */ ci) => typeof ci === 'string' && REALM_CHARACTER_RE.test(ci));
  for (const ci of owed) tellOne(room, led, ci);
  return owed;
}
