// @ts-check
// The court's two acts where the server holds the legal standing (`law:server`; net/realm/lawBook.js), run on the
// save the home holds by the court's own law (court.js, standing.js). The home hands each one its word: the seat the
// court sits at (`at`), the crime it kept and where (`c`, `cs`), the trial it opened (`t`) and a seed (`r`), and `lh`
// to say the standing is held. On the road's cell, as a town's street is one, the page names its map pixel (`o`) in
// that cell, and the court sits in its region. The page's own run carries none of the home's words, so it is refused.
// Every exit but an execution refills the character (`fill`), and a sentence's days and the release's hours are the
// minutes it spends (`court.m`), which the home puts on the held clock.
import {
  CRIMES, lowerRepForCrime, startCourt, guildRescue, pleaGuilty, pleaNotGuilty, resolveGuiltyVerdict, raiseRepForSentence,
  legalRepOf,
} from './court.js';
import { sentenceMends, knownCriminal, warningDue, banishmentEnd } from './standing.js';
import { guildOfFaction, membershipOf, activeMemberships } from './guild/guilds.js';
import { actPlaceOf, actStreetPlaceOf, placeInCell, streetTrails, SEAT_TRAILS } from './actPlace.js';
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

/** The answer to a street act whose pixel the relay has not placed in the seated cell yet: the page asks again. */
const trailing = () => ({ ok: false, text: SEAT_TRAILS });

/**
 * The region the court sits in and the crime's seat `seat` stands in, or null when either is no place or they stand in
 * two. The court's seat is read at the page's pixel on the road's cell. A crime kept with a cell is the court's own
 * where it is the court's seat, or where the court sits in a building of that cell; one kept with a building is tried
 * on its street's cell. @param {any} a @param {string} seat
 */
function regionOf(a, seat) {
  const court = actStreetPlaceOf(a);
  if (!court) return null;
  if (seat === a.at) return court.regionIndex;
  const done = actPlaceOf({ at: seat });
  if (!done) return null;
  if (done.kind === 'world') return court.kind !== 'world' && placeInCell(court, seat) ? court.regionIndex : null;
  if (court.kind === 'world' && !placeInCell(done, court.room)) return null;
  return done.regionIndex === court.regionIndex ? court.regionIndex : null;
}

/** The region of open trial `trial` the plea at `a` is asked in: the trial's own where it is asked at the trial's seat
 *  (the home's sentence in absence names no pixel), else the seat's, which must agree with it. @param {any} a @param {any} trial */
function trialRegionOf(a, trial) {
  if (trial.rg !== undefined && a.at === trial.s) return trial.rg;
  const region = regionOf(a, trial.s);
  return trial.rg === undefined || region === trial.rg ? region : null;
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
    if (a.at !== open.s && streetTrails(a)) return trailing();
    const region = trialRegionOf(a, open);
    if (region == null) return refused();
    return { ok: true, text: '', court: { c: open.c, y: open.y, f: open.f, d: open.d, fr: open.fr }, trial: open };
  }
  // a watchman fell in this chase: the watch takes only a criminal who yields (`v`; court.js surrenderToCityGuards)
  if (a.w === 1 && a.v !== 1) return refused();
  if (streetTrails(a)) return trailing();
  let crime = a.c;
  let seat = a.cs;
  if (crime === undefined) {
    // no crime on record: the watch stops a name it knows, and the stop's charge is the one tried
    const at = actStreetPlaceOf(a);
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
  const trial = { n: 0, c: crime, s: seat, rg: region, y: court.punishmentType, f: court.fine, d: court.daysInPrison, fr: from };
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
  if (a.at !== trial.s && streetTrails(a)) return trailing();
  const region = trialRegionOf(a, trial);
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
