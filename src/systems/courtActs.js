// @ts-check
// The court's two acts where the server holds the legal standing (`law:server`; net/realm/lawBook.js), run on the
// save the home holds by the court's own law (court.js, standing.js). The home hands each one its word: the seat the
// court sits at (`at`), the crime it kept and where (`c`, `cs`), the trial it opened (`t`) and a seed (`r`), and `lh`
// to say the standing is held. The page's own run carries none of them, so it is refused: the court is the server's.
// Every exit but an execution refills the character (`fill`), and a sentence's days and the release's hours are the
// minutes it spends (`court.m`), which the home puts on the held clock.
import {
  CRIMES, lowerRepForCrime, startCourt, guildRescue, pleaGuilty, pleaNotGuilty, resolveGuiltyVerdict, raiseRepForSentence,
  legalRepOf,
} from './court.js';
import { sentenceMends, knownCriminal, warningDue, banishmentEnd } from './standing.js';
import { guildOfFaction, membershipOf, activeMemberships } from './guild/guilds.js';
import { actPlaceOf } from './actPlace.js';
import { seededRolls } from './seededRolls.js';
import { lawCrimeOk, lawSeatOk, lawTrialOf } from '../net/realm/lawBook.js';
import { lawRefused, lawHomeSaid, bookOnSheet } from './lawActs.js';

/** ReleaseFromPrison's RaiseTime: four hours on every release (scenes/arrestFlow.js RELEASE_MINUTES). */
export const COURT_RELEASE_MINUTES = 240;
/** The pleas: guilty, Not Guilty by debate (Etiquette), Not Guilty by a lie (Streetwise). */
export const PLEAS = Object.freeze({ guilty: 0, debate: 1, lie: 2 });

const refused = lawRefused;

/** A member's rank in the guild of `factionId`, or null for none (GuildManager.GetGuild(...).IsMember()/Rank). @param {any} entity */
const rankOf = (entity) => (/** @type {number} */ factionId) => {
  const g = guildOfFaction(factionId);
  const m = g ? membershipOf(activeMemberships(entity), g) : null;
  return m ? (m.rank ?? 0) : null;
};

/** The region both seats stand in, or null when either is no place or they stand in two. @param {any} a @param {string} seat */
function regionOf(a, seat) {
  const court = actPlaceOf(a);
  const done = actPlaceOf({ at: seat });
  if (!court || !done || court.regionIndex !== done.regionIndex) return null;
  return court.regionIndex;
}

/** What a court's seat and seed must be: the home's. */
const homeSaid = lawHomeSaid;

/**
 * The arrest: the crime the home kept charged on its region's standing, or with none kept a name below the watch's line
 * charged a Criminal Conspiracy, and the court's record. Answers `court` for the page and `trial` for the home; a
 * guild's rescue answers its release instead, and a trial already open is answered again as it stands. `v` 1 says the
 * character yielded, which a chase with a watchman fallen needs. @param {any} entity @param {any} a
 */
export function courtArrest(entity, a) {
  if (!homeSaid(a)) return refused();
  bookOnSheet(entity, a);
  const open = a.t === undefined ? null : lawTrialOf(a.t);
  if (a.t !== undefined && !open) return refused();
  if (open) {
    const region = regionOf(a, open.s);
    if (region == null) return refused();
    return { ok: true, text: '', court: { c: open.c, y: open.y, f: open.f, d: open.d, fr: open.fr }, trial: open };
  }
  // a watchman fell in this chase: the watch takes only a criminal who yields (`v`; court.js surrenderToCityGuards)
  if (a.w === 1 && a.v !== 1) return refused();
  let crime = a.c;
  let seat = a.cs;
  if (crime === undefined) {
    // no crime on record: the watch stops a name it knows, and the stop's charge is the one tried
    const at = actPlaceOf(a);
    if (!at || !knownCriminal(entity, at.regionIndex, { worldNow: a.wn })) return refused();
    crime = CRIMES.Criminal_Conspiracy;
    seat = a.at;
  } else if (!lawCrimeOk(crime) || !lawSeatOk(seat)) return refused();
  const region = regionOf(a, seat);
  if (region == null) return refused();
  // the watch's first word for a first minor offence (`wa`, standing.js warningDue): charged and let go; with none due
  // nothing is done, and the watch's own box comes
  if (a.wa === 1) return warningDue(entity, region, crime, { worldNow: a.wn }) ? warned(entity, region, crime) : refused();
  const rolls = seededRolls(`court:${a.r}`);
  const from = legalRepOf(entity, region);
  lowerRepForCrime(entity, region, crime);
  const court = startCourt(entity, region, crime, { rolls, dfRand: () => Math.floor(rolls() * 0x8000) });
  if (!court) return refused();
  Object.assign(court, { factor: 1, from });
  const rescue = guildRescue(court, { guildRankOf: /** @type {any} */ (rankOf(entity)), roll: rolls });
  if (rescue) {
    raiseRepForSentence(entity, court);
    const told = { o: 'rescued', c: crime, y: court.punishmentType, f: court.fine, d: court.daysInPrison, fr: from, x: rescue.textId, m: COURT_RELEASE_MINUTES };
    return { ok: true, text: '', court: told, fill: 1 };
  }
  const trial = { n: 0, c: crime, s: seat, y: court.punishmentType, f: court.fine, d: court.daysInPrison, fr: from };
  return { ok: true, text: '', court: { c: crime, y: trial.y, f: trial.f, d: trial.d, fr: from }, trial };
}

/** A first minor offence warned: charged on the region's standing, and let go. @param {any} entity @param {number} region @param {number} crime */
function warned(entity, region, crime) {
  lowerRepForCrime(entity, region, crime);
  return { ok: true, text: '', court: { o: 'warned', c: crime, rg: region } };
}

/**
 * The plea `p` (0 guilty, 1 debate, 2 lie) on the trial the home opened, rolled on the held skills and standing, its
 * fine taken from the purse: answered as `court` `{ o, f, d, m }`, the outcome (`free`, `prison`, `released`,
 * `banished` or `executed`), the fine as the court stands at it, the days and the minutes. @param {any} entity @param {any} a
 */
export function courtPlea(entity, a) {
  const trial = lawTrialOf(a?.t);
  if (!homeSaid(a) || !trial || !Object.values(PLEAS).includes(a.p)) return refused();
  bookOnSheet(entity, a);
  const region = regionOf(a, trial.s);
  if (region == null) return refused();
  const court = { punishmentType: trial.y, fine: trial.f, daysInPrison: trial.d, crime: trial.c, regionIndex: region, factor: 1, from: trial.fr };
  const rolls = seededRolls(`plea:${a.r}`);
  /** @type {{ outcome: string, days?: number }} */
  let result;
  if (a.p === PLEAS.guilty) result = pleaGuilty(court, entity);
  else {
    const v = pleaNotGuilty(court, entity, a.p === PLEAS.debate, { rolls });
    if (v.outcome === 'free') {
      raiseRepForSentence(entity, court, { acquitted: true });
      return answered('free', court, 0);
    }
    result = v.outcome === 'guilty' ? resolveGuiltyVerdict(court, entity) : v;
  }
  if (result.outcome === 'banished') return banishedFrom(court, region, a.wn);
  if (result.outcome === 'executed') return { ok: true, text: '', court: { o: 'executed', f: court.fine, d: 0, m: COURT_RELEASE_MINUTES } };
  const days = result.outcome === 'prison' ? (result.days ?? 0) : 0;
  // a sentence served credits the charge at its start (state 3), and mends the name once its days are done
  if (days > 0) raiseRepForSentence(entity, court);
  sentenceMends(entity, region, { from: trial.fr });
  return answered(days > 0 ? 'prison' : 'released', court, days);
}

/** A banishment, as the court's state 4: its region and its end on the world's calendar (standing.js banish) for the
 *  home's book. @param {any} court @param {number} region @param {number} wn */
function banishedFrom(court, region, wn) {
  const out = answered('banished', court, 0);
  return { ...out, court: { ...out.court, rg: region, bu: banishmentEnd(wn) } };
}

/** An exit that refills, as DFU's FillVitalSigns does at each but the execution, with the court's region `rg`, which a
 *  sentence the home passes in the prisoner's absence tells the page. @param {string} o @param {any} court @param {number} days */
const answered = (o, court, days) => ({ ok: true, text: '', court: { o, f: court.fine, d: days, m: days * 1440 + COURT_RELEASE_MINUTES, rg: court.regionIndex }, fill: 1 });

/** @type {Readonly<Record<string, (entity: any, a: any) => { ok: boolean, text: string }>>} */
export const COURT_RULES = Object.freeze({
  arrest: (entity, a) => courtArrest(entity, a),
  plea: (entity, a) => courtPlea(entity, a),
});
