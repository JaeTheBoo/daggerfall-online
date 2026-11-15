// DEATH PENALTY (2026-09-24, Mac: "add deathpenalty 25% of the gold you
// have with you" - "online mode only ofc").
//
// WHY A RESPAWN IS THE WHOLE SHAPE. A death that ends the run
// (endRunToTitleMenu: the video, then the title, or F11 for the last
// save) leaves no continuing purse to take from. A death that RESPAWNS
// you - online (D-ONLINE1), half health, the nearest safe place - was
// free, which is the gap this closes: the fall now costs a tenth of the
// coin you were carrying (a quarter until 2026-10-03, Mac: "Reduce gold
// loss on death").
//
// BAL4 (2026-10-10, bible/05-Combat/Balance-Arc.md section 6; Mac: "Do
// everything", of "a real cost for dying offline"): IT WAS ONLINE ONLY
// UNTIL OFFLINE RESPAWNED TOO. LEGACY2 (2026-10-05) gave Project
// Legacy's Enduring member an offline rise - the same respawn - and it
// cost nothing but Arkay's years (and nothing at all to the ageless).
// An offline rise now takes the same tenth, stated on the death screen
// (ui/deathScreen.js `rises`) as online. A death with no rise (Legacy
// off, Bloodline's fall, the fixed city) still takes nothing.
//
// "WITH YOU" IS THE PURSE. player.goldPieces is the counter (systems/
// inventory.js, E4). Not the bank account (the bank is where a careful
// player keeps it - that is the trade-off the penalty exists to create),
// and not letters of credit (paper, and deductGold's own order treats it
// separately).
//
// ROUNDED DOWN, in the player's favour: 9 gold loses nothing, 100 loses 10.
// There is no switch: a rule the player could turn off would be no rule.
// Offline it stands wherever a death respawns - Project Legacy's own
// switch decides that (off, the run ends, and nothing is taken).
import { goldPiecesOf } from './inventory.js';
import { isCasual } from './legacy/casual.js'; // CASUAL-LIFE: a Casual character's death takes nothing
import { DEATH_GOLD_DIVISOR, deathGoldLoss, tollTold, refundTold } from '../net/realm/deathToll.js';
import { popupMessage } from './notify.js';
import { RESURRECT_TEXT } from './resurrect.js';

export { DEATH_GOLD_DIVISOR, deathGoldLoss };
export const DEATH_GOLD_FRACTION = 1 / DEATH_GOLD_DIVISOR;

/**
 * AUDIT 28 B5: THE LOSS THE DEATH SCREEN SAID. The screen reads it once, as the player falls; the respawn takes THAT -
 * never a share of a purse that grew while the player lay dead (a party mate's bounty clear pays the dead too) -
 * capped at what the purse holds. A Resurrect spares it: the screen's word is for the respawn, and a rescue is none.
 * One player a page, so one statement a page; null when no screen has spoken since the last respawn.
 */
let _stated = null;
/** The death screen's word - or null to withdraw it (a Resurrect). */
export function stateDeathLoss(lost) {
  _stated = Number.isSafeInteger(lost) && lost >= 0 ? lost : null;
  // a new death's screen: the home's toll that comes now is this death's, held for the screen and the respawn
  if (_stated != null) _lateUntil = -Infinity;
  // a rescue: the toll the home took stays taken until the home gives it back, and its give-back is said then
  else _toll = null;
}
/** What the screen said, if it has spoken since the last respawn (a test's seam, and the Resurrect's line). Where a
 *  home holds the purse the page states nothing: only the home's give-back spares the toll. */
export const statedDeathLoss = () => (_home != null ? null : _stated);

/** How long after a respawn the home's toll, if it comes, is said as it comes rather than held for a screen. */
export const DEATH_TOLL_LATE_MS = 30_000;
/** The session of the home that holds the purse (realmHomeHost.js), or null: its toll is the death's cost, and the page
 *  takes none. */
let _home = /** @type {unknown} */ (null);
/** What the home told it took for the death the page lies in, not yet said: null when it told none. */
let _toll = /** @type {number | null} */ (null);
/** Until when a toll that comes is said at once, since the respawn it was for came first. */
let _lateUntil = -Infinity;
const nowMs = () => globalThis.performance?.now?.() ?? Date.now();

/** The home session that holds this page's purse, or null for none. @param {unknown} session */
export function setDeathHome(session) {
  _home = session ?? null;
  _toll = null;
  _lateUntil = -Infinity;
}
/** `session` has ended: a later session's word stands. @param {unknown} session */
export function deathHomeLeft(session) {
  if (_home != null && _home === session) setDeathHome(null);
}
/** Whether a home holds the purse, so a death costs what the home takes. */
export const deathHomeHeld = () => _home != null;

/** The respawn's word under a home: what it told it took, the purse untouched, and a toll still to come said as it comes. */
function tollSpent() {
  const lost = _toll ?? 0;
  _lateUntil = _toll == null ? nowMs() + DEATH_TOLL_LATE_MS : -Infinity;
  _toll = null;
  _stated = null;
  return lost;
}

/**
 * A change the home told and the page placed (homeChange.js placeChange): a death's toll is held for the death screen
 * and the respawn, or said at once when its respawn came first; a Resurrect's give-back is said as it comes.
 * @param {any} ch @param {(text: string) => unknown} [say]
 */
export function deathChangeTold(ch, say = popupMessage) {
  const took = tollTold(ch);
  if (took && nowMs() < _lateUntil) {
    _lateUntil = -Infinity;
    say(deathPenaltyText(took));
  } else if (took) _toll = (_toll ?? 0) + took;
  const back = refundTold(ch);
  if (!back) return;
  _toll = null;
  say(RESURRECT_TEXT.spared(back));
}

/** The loss a death screen shows: the page's own figure, or under a home what the home told it took (0 until it tells). @param {number} figure */
export const deathLossShown = (figure) => (_home != null ? (_toll ?? 0) : figure);

/** Takes the penalty off the player's purse - the loss the death screen said, if it spoke, else a tenth of the purse
 *  now - never more than the purse holds. Returns the gold lost (0 when there was none to take). */
export function applyDeathPenalty(player) {
  if (!player) return 0;
  if (_home != null) return tollSpent();
  if (isCasual(player)) {
    _stated = null;
    return 0;
  } // CASUAL-LIFE: spent all the same - the next death speaks for itself
  const purse = goldPiecesOf(player);
  const lost = Math.max(0, Math.min(purse, _stated ?? deathGoldLoss(purse)));
  _stated = null; // spent: the next death speaks for itself
  if (lost > 0) player.goldPieces = purse - lost;
  return lost;
}

/** The line the respawn says after the flavour text; empty when nothing was lost. */
export const deathPenaltyText = (lost) => (lost > 0 ? `Death claimed ${lost} gold from your purse.` : '');

/** The death screen's lines about the loss (Mac's own wording) - one is drawn per death, and every one
 *  carries the amount. Each is a function of the count so a line can say "coin" or "coins" properly. */
export const DEATH_PENALTY_LINES = Object.freeze([
  (n) => `Dropped in the dirt, your ${n} gold feeds the shadows.`,
  (n, raw) => `${n} ${raw === 1 ? 'coin scatters' : 'coins scatter'} into the void, leaving only your corpse behind.`,
  (n) => `The reaper collects his toll in gold, not blood: ${n} gold.`,
  (n) => `Your fortune of ${n} gold vanished into the abyss where you fell.`,
]);

/** One of the lines above for a loss of `lost` gold; empty when nothing was lost. `roll` is Math.random's shape,
 *  so a test can pick a line. The caller draws ONCE per death (a screen redraws every frame). */
export function deathPenaltyLine(lost, roll = Math.random) {
  if (!(lost > 0)) return '';
  const pool = DEATH_PENALTY_LINES;
  return pool[Math.min(pool.length - 1, Math.floor(roll() * pool.length))](lost.toLocaleString('en-US'), lost);
}
