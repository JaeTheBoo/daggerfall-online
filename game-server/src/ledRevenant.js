// A held revenant on the server. A revenant is a foe its page stands from its character's own record, and the
// server holds it as it holds any led foe: its sheet, its health and every blow on it and by it. Two things are
// its own. It wears its record's terms, which its page's ask names, by the rule its page's own stand wears them
// (src/systems/revenant/revenantSheet.js). And it does not die at no health: its page plays what comes next, a
// last stand, a tearing away or a kneel, so the server's copy goes DOWN and waits for its page's word (`fate`),
// or for its page to take it away (`gone`). No body is ever laid for it here.
import { isNight } from '../../src/world/worldClock.js';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';
import { serveRevenantRules, askTerms, standsMost, standHealth, stampRevenant, REVENANT_RANK_MOST } from '../../src/systems/revenant/revenantSheet.js';
import { LAST_STAND_ROAR, PHASE_TWO } from '../../src/systems/revenant/revenantFeud.js';

/** The `fate` frame's words: a last stand, and a kneel. */
export const FATE_STAND = 1;
export const FATE_KNEEL = 2;

/** Whether the sky reads night at `wallMs`, as each page's own sky reads it. */
const nightAt = (wallMs) => isNight(skyClassicMinutes(wallMs));

// What a standing revenant takes from a blow, on a saving throw and from silver, registered once in this process:
// every roll the server makes on a foe reads them (formulas.js, spells.js). The sky is the server's own.
serveRevenantRules({ isDay: () => !nightAt(Date.now()) });

/**
 * The terms a held revenant's record is built with (`street.revenant`), from its page's ask and the server's own
 * sky. The ask's terms are its page's word, each held to its bound. `named`: a body that took the name as it stood,
 * which wears only the name's stamp (revenantSheet.js stampRevenant).
 * @param {any} ask the ask's own terms (gsWire.js readGsStand `revenant`) @param {number} mobileType @param {number} wallMs
 */
export const streetRevenant = (ask, mobileType, wallMs) => ({ ...askTerms(ask, mobileType), night: nightAt(wallMs), ...(ask?.named === true ? { named: true } : {}) });

/**
 * Its asker's word that its held foe took a revenant's name as it stood (gsWire.js readGsNamed). The copy keeps its
 * health and its kind's sheet, wears the name's stamp, and from now on goes down at no health, as its page's own
 * body does. Its record carries the name over a room's edge. Taken once, from the asker, for a live led foe with
 * no name yet and no mark a revenant never wears. Answers whether it was taken.
 * @param {any} f @param {any} seat @param {any} said the frame's terms @param {number} wallMs
 */
export function revenantNamed(f, seat, said, wallMs) {
  if (!f || f.dead || f.rev || f.led !== true || f.asker !== (seat.account ?? seat)) return false;
  if (f.entity.raidLeader || f.entity.staffBoss) return false;
  const terms = streetRevenant({ ...said, named: true }, f.t, wallMs);
  stampRevenant(f.entity, terms);
  f.rev = heldRevenant(terms);
  if (f.rec) f.rec.street = { ...(f.rec.street ?? {}), revenant: terms };
  return true;
}

/** What the server keeps of a held revenant beside its sheet: its last stands so far, whether it is down and by
 *  whose kill, its roar's end, and whether phase two's blows are on it. */
export const heldRevenant = (terms) => ({ id: terms.id, rank: terms.rank, dread: terms.dread === true, stands: 0, down: 0, roarUntil: -Infinity, p2: false, knelt: false });

/** Whether no blow lands on `f` now, on it or by it: a revenant that is down. */
export const revenantDown = (f) => (f.rev?.down ?? 0) > 0;
/** Whether `f` roars: a blow is rolled and told, and takes no health. */
export const revenantRoars = (f, nowMs) => !!f.rev && nowMs < f.rev.roarUntil;

/**
 * A held revenant reached no health: it is down, not dead. 2 where the blow was its asker's own whole kill, which
 * its page lets pass the last stand and the will; 1 for any other.
 * @param {any} f @param {any} seat whose blow it was, or null @param {{ whole?: boolean }} how
 */
export function revenantFalls(f, seat, how) {
  f.rev.down = how?.whole === true && !!seat && (seat.account ?? seat) === f.asker ? 2 : 1;
  f.rev.knelt = false;
  f.ai.moving = false;
}

/**
 * Its asker's word of what its revenant did at no health (gsWire.js readGsFate). A last stand is taken only from a
 * copy that is down, of a rank that has one, with a stand left: it rises on its rank's share of its health, roars,
 * and strikes with phase two's blows from then on. The page says its rank as it is now, since a deed in this stand
 * may have raised it; a rank can only make the copy harder. A kneel keeps it down. Answers whether it was taken.
 * @param {any} f @param {any} seat @param {{ k: number, rank?: number }} fate @param {number} nowMs
 */
export function revenantFate(f, seat, fate, nowMs) {
  const rev = f?.rev;
  if (!rev || f.dead || f.asker !== (seat.account ?? seat) || !rev.down) return false;
  if (fate.k === FATE_KNEEL) {
    rev.knelt = true;
    noteOath(seat, f.t);
    return true;
  }
  const rank = Math.max(rev.rank, Math.min(REVENANT_RANK_MOST, fate.rank ?? 0));
  if (rev.stands >= standsMost(rank, rev.dread)) return false;
  const e = f.entity;
  rev.rank = rank;
  rev.stands++;
  rev.down = 0;
  e.health = standHealth(e.maxHealth, rank, rev.stands, rev.dread);
  rev.roarUntil = nowMs + LAST_STAND_ROAR * 1000;
  if (!rev.p2) {
    rev.p2 = true;
    e.damageScale = (Number.isFinite(e.damageScale) && e.damageScale > 0 ? e.damageScale : 1) * PHASE_TWO.BLOWS;
  }
  return true;
}

/** A held revenant knelt to `seat`: sworn, it walks at the seat's side before any save says so, so its species is
 *  one of the seat's companions from now on (allyBlows.js). */
export function noteOath(/** @type {any} */ seat, /** @type {number} */ species) {
  if (seat && typeof seat === 'object' && Number.isInteger(species)) (seat.oaths ??= new Set()).add(species);
}

/** What a held revenant's record says of it beside a foe's own: `dn` while it is down, and `sn` its stands so far.
 *  Its health moves with each, so the record is told again whenever either does. */
export const revenantWire = (f) => (f.rev ? { ...(f.rev.down ? { dn: f.rev.down } : {}), sn: f.rev.stands } : {});

/** A carried revenant stood again in the next room: what was kept of it, its roar spent, and phase two's blows put
 *  back on the copy built from its record. */
export function revenantCarried(foe, rev) {
  foe.rev = { ...rev, roarUntil: -Infinity };
  if (rev.p2) foe.entity.damageScale = (Number.isFinite(foe.entity.damageScale) && foe.entity.damageScale > 0 ? foe.entity.damageScale : 1) * PHASE_TWO.BLOWS;
  return foe;
}
