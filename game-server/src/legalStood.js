// @ts-check
// The legal standing a cause the server knows moves where the home holds it (`law:server`; server/src/homeLegal.js),
// by the page's own rules on the standing the save holds: a quest script's `legal repute` line that ran, read off the
// script and given no more often than the script says it, in the region of the seat the home read (`q`, `at`); a
// bounty contract's two points (`ct`, standing.js rewardContract); a raid's cleanse, GrantReputation's legal half (`rd`,
// raidingParties.js); and a loan's default, its crime's charge (`df`, court.js lowerRepForCrime). The cause is the
// home's word, never the page's: no page asks this kind.
import { LEGAL_KIND } from '../../src/net/realm/actKinds.js';
import { changeLegalRep, legalRepOf, lowerRepForCrime, LEGAL_REP_MIN, LEGAL_REP_MAX } from '../../src/systems/court.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { rewardContract } from '../../src/systems/standing.js';
import { RAID_LEGAL_REP } from '../../src/systems/raidingParties.js';
import { REGION_NAMES } from '../../src/formats/mapsTables.js';
import { actPlaceOf } from '../../src/systems/actPlace.js';
import { QUEST_NAME_RE, QUEST_LEGAL_MOST } from '../../src/net/realm/questBook.js';
import { legalLinesOf } from './questRegard.js';
import { questLines } from './questRolls.js';

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const regionOk = (/** @type {unknown} */ r) => Number.isInteger(r) && /** @type {number} */ (r) >= 0 && /** @type {number} */ (r) < REGION_NAMES.length;
const REFUSED = Object.freeze({ ok: false, why: 'legal' });
const SHAPE = Object.freeze({ ok: false, why: 'shape' });

/**
 * A script's line `q` (`s` the script, `v` its amount, `c` the times given before) on `player` in the region of seat
 * `at`, while the script says the line more often than it was given. Answers whether it moved.
 * @param {any} player @param {any} q @param {unknown} at
 */
function questLegal(player, q, at) {
  if (!record(q) || typeof q.s !== 'string' || !QUEST_NAME_RE.test(q.s)) return false;
  if (!Number.isSafeInteger(q.v) || q.v === 0 || Math.abs(q.v) > QUEST_LEGAL_MOST || !Number.isSafeInteger(q.c) || q.c < 0) return false;
  const lines = questLines(q.s);
  if (!lines || legalLinesOf(lines, q.v) <= q.c) return false;
  const region = /** @type {any} */ (actPlaceOf({ at }) || null)?.regionIndex;
  if (!regionOk(region)) return false;
  changeLegalRep(player, region, q.v);
  return true;
}

/** GrantReputation's legal half (raidingParties.js grantRaidReputation): +5, clamped. @param {any} player @param {number} region */
function raidLegal(player, region) {
  const rep = legalRepOf(player, region);
  changeLegalRep(player, region, Math.min(LEGAL_REP_MAX, Math.max(LEGAL_REP_MIN, rep + RAID_LEGAL_REP)) - rep);
  return true;
}

/**
 * The judge's answer to the home's ask `m` on the save it holds: the legal standing after, or `legal` where the cause
 * moved nothing. @param {any} m @param {string} id
 */
export function legalStood(m, id) {
  const a = m?.a;
  if (!record(a)) return { status: 400, body: SHAPE, k: LEGAL_KIND, id };
  const rep = record(m.save.legalRep) ? m.save.legalRep : {};
  const player = { legalRep: Object.fromEntries(Object.entries(rep).filter(([, v]) => Number.isSafeInteger(v))) };
  const before = JSON.stringify(player.legalRep);
  if (a.q !== undefined) questLegal(player, a.q, a.at);
  if (a.ct !== undefined && regionOk(a.ct)) rewardContract(player, a.ct);
  if (a.rd !== undefined && regionOk(a.rd)) raidLegal(player, a.rd);
  // the People's half of a default's charge is the guilds' (lowerRepForCrime: none on a sheet with no store)
  for (const r of Array.isArray(a.df) ? a.df.filter(regionOk) : []) lowerRepForCrime(player, r, CRIMES.LoanDefault);
  if (JSON.stringify(player.legalRep) === before) return { status: 200, body: REFUSED, k: LEGAL_KIND, id, refused: true };
  return { status: 200, body: { ok: true, set: { legalRep: player.legalRep } }, k: LEGAL_KIND, id };
}
