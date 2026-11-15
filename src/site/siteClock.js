// @ts-check
// The world's shared clock, as the site reads it. Every row is a pure answer of the game's own laws to the time now:
// the same functions the game and its servers run, so the site cannot show a time the game does not keep. What a
// law cannot say without the running world (where a breach stands, whether its boss has fallen) is not shown.
import { t } from '../systems/textManager.js';
import { gateAt, gateTimes, gatePhase, GATE_EVERY_DAYS, gameDayAt, GATE_DAY_MINUTES } from '../net/gate/gateLaw.js';
import { serpentAt, serpentTimes, serpentPhase, serpentBossOf, SERPENT_EVERY_DAYS } from '../net/serpent/serpentLaw.js';
import { ketchVoyageAt, ketchVoyageOf, KT_THEATRES, KT_STATION_CITIES, KT_EVERY_MS } from '../net/ketch/ketchLaw.js';
import { seatWeekOf, seatWeekStartMs, seatPhaseOf, SEAT_RECKONING_MS } from '../net/townSeatLaw.js';
import { wallMsForClassicMinutes } from '../net/wire.js';

const DAY_MS = 86_400_000;

/**
 * A row of the clock. `id` is stable for one event; `name` and `note` are in the reader's language; `place` is the
 * city it stands over, where the clock alone decides it. `live` is under way now, and then `at` is its end;
 * otherwise `at` is its start.
 * @typedef {{ id: string, kind: 'gate'|'serpent'|'ketch'|'seat'|'reset', name: string, note: string, place: string|null, live: boolean, at: number }} ClockRow
 */

/** Dagon's Breach: the gate of the day in hand, and the next once this one is under way. @param {number} now @returns {ClockRow[]} */
export function gateRows(now) {
  const gate = gateAt(now);
  const phase = gatePhase(gate, now, null);
  const name = t('site.clock.gate', "Dagon's Breach");
  const next = () => ({
    id: `gate:${gate.day + GATE_EVERY_DAYS}`,
    kind: /** @type {const} */ ('gate'),
    name: t('site.clock.gateNext', "The next Dagon's Breach"),
    note: t('site.clock.gateNextNote', 'Opens when this runs out.'),
    place: null,
    live: false,
    at: gateTimes(gate.day + GATE_EVERY_DAYS).openAt,
  });
  const row = (/** @type {boolean} */ live, /** @type {number} */ at, /** @type {string} */ note) => ({ id: `gate:${gate.day}`, kind: /** @type {const} */ ('gate'), name, note, place: null, live, at });
  if (phase === 'quiet') return [row(false, gate.openAt, t('site.clock.gateQuiet', 'Its omen burns in the sky 15 minutes before it opens.'))];
  if (phase === 'omen' || phase === 'rising' || phase === 'sealed') return [row(false, gate.openAt, t('site.clock.gateOmen', 'The omen is in the sky. Follow it to the gate.')), next()];
  if (phase === 'open') return [row(true, gate.sealAt, t('site.clock.gateOpen', 'The gate is open. It seals when this runs out.')), next()];
  if (phase === 'closed') return [row(true, gate.wrathAt, t('site.clock.gateShut', 'The gate is sealed. It collapses when this runs out.')), next()];
  return [next()];
}

/** The sea serpent of the day in hand, and the next once this one is under way. @param {number} now @returns {ClockRow[]} */
export function serpentRows(now) {
  const hunt = serpentAt(now);
  const phase = serpentPhase(hunt, now, null);
  const boss = serpentBossOf(hunt.day).name;
  const name = t('site.clock.serpent', '{boss}, the sea serpent', { boss });
  const next = () => ({
    id: `serpent:${hunt.day + SERPENT_EVERY_DAYS}`,
    kind: /** @type {const} */ ('serpent'),
    name: t('site.clock.serpentNext', 'The next sea serpent'),
    note: t('site.clock.serpentNextNote', 'Rises when this runs out.'),
    place: null,
    live: false,
    at: serpentTimes(hunt.day + SERPENT_EVERY_DAYS).riseAt,
  });
  const row = (/** @type {boolean} */ live, /** @type {number} */ at, /** @type {string} */ note) => ({ id: `serpent:${hunt.day}`, kind: /** @type {const} */ ('serpent'), name, note, place: null, live, at });
  if (phase === 'quiet') return [row(false, hunt.riseAt, t('site.clock.serpentQuiet', 'The harbour bells ring 15 minutes before it rises.'))];
  if (phase === 'omen') return [row(false, hunt.riseAt, t('site.clock.serpentOmen', 'The harbour bells are ringing. Its waters are circled on your map.')), next()];
  if (phase === 'rising' || phase === 'hunt' || phase === 'late') return [row(true, hunt.soundAt, t('site.clock.serpentHunt', 'It hunts now. It dives when this runs out.')), next()];
  return [next()];
}

/**
 * The Sky-Ketch at each of her stations: boarding open, sighted, or the next arrival. One row a station.
 * @param {number} now @returns {ClockRow[]}
 */
export function ketchRows(now) {
  const rows = [];
  for (const theatre of KT_THEATRES) {
    const place = KT_STATION_CITIES[theatre];
    if (!place) continue;
    const voyage = ketchVoyageAt(now, theatre);
    const name = t('site.clock.ketch', 'The Sky-Ketch over {city}', { city: place });
    const row = (/** @type {number} */ number, /** @type {boolean} */ live, /** @type {number} */ at, /** @type {string} */ note) =>
      rows.push({ id: `ketch:${number}`, kind: /** @type {const} */ ('ketch'), name, note, place, live, at });
    if (voyage.phase === 'docked') row(voyage.n, true, voyage.departAt, t('site.clock.ketchDocked', 'She is on station. Boarding closes when this runs out.'));
    else if (voyage.phase === 'departing') row(voyage.n + 1, false, ketchVoyageOf(voyage.n + 1).at, t('site.clock.ketchLeft', 'She has weighed anchor. She comes again when this runs out.'));
    else if (voyage.phase === 'sighted') row(voyage.n, false, voyage.at, t('site.clock.ketchSighted', 'She is in sight. Boarding opens when she arrives.'));
    else row(voyage.n, false, voyage.at, t('site.clock.ketchAway', 'She arrives when this runs out.'));
  }
  return rows.sort((a, b) => (a.live === b.live ? a.at - b.at : a.live ? -1 : 1));
}

/** The seat week: the Reckoning, when pledges lock, and the Turning, when Charters change hands. @param {number} now @returns {ClockRow[]} */
export function seatRows(now) {
  const week = seatWeekOf(now);
  const turningAt = seatWeekStartMs(week + 1);
  const reckoning =
    seatPhaseOf(now) === 'muster'
      ? { live: false, at: turningAt - SEAT_RECKONING_MS, note: t('site.clock.reckoningSoon', 'Pledges lock until the Turning.') }
      : { live: true, at: turningAt, note: t('site.clock.reckoningNow', 'Pledges are locked. It ends at the Turning.') };
  return [
    { id: `reckoning:${week}`, kind: 'seat', name: t('site.clock.reckoning', 'The Reckoning'), place: null, ...reckoning },
    { id: `turning:${week}`, kind: 'seat', name: t('site.clock.turning', 'The Turning'), note: t('site.clock.turningNote', 'Charters change hands and the weekly limits reset.'), place: null, live: false, at: turningAt },
  ];
}

/** The two resets: the event day, which brings new hunts and raids, and the day of the calendar. @param {number} now @returns {ClockRow[]} */
export function resetRows(now) {
  const eventDay = gameDayAt(now) + 1;
  return [
    {
      id: `eventday:${eventDay}`,
      kind: 'reset',
      name: t('site.clock.eventDay', 'New bounty hunts and raids'),
      note: t('site.clock.eventDayNote', 'Each settlement posts new hunts, and new town raids are set.'),
      place: null,
      live: false,
      at: Math.round(wallMsForClassicMinutes(eventDay * GATE_DAY_MINUTES)),
    },
    {
      id: `day:${Math.floor(now / DAY_MS) + 1}`,
      kind: 'reset',
      name: t('site.clock.day', 'Daily reset'),
      note: t('site.clock.dayNote', 'Gathering nodes come back and the daily limits reset, at midnight UTC.'),
      place: null,
      live: false,
      at: (Math.floor(now / DAY_MS) + 1) * DAY_MS,
    },
  ];
}

/** Every row the clock gives at `now`, by group. @param {number} now */
export function worldClock(now) {
  return { gate: gateRows(now), serpent: serpentRows(now), ketch: ketchRows(now), seat: seatRows(now), reset: resetRows(now) };
}

/** The few rows the home page shows: the breach, the serpent, the ketch's nearest moment and the Turning. @param {number} now */
export function clockHeadlines(now) {
  const clock = worldClock(now);
  return [clock.gate[0], clock.serpent[0], clock.ketch[0], clock.seat[1]].filter(Boolean);
}

/** How often the Sky-Ketch comes to one station, in hours. */
export const KETCH_EVERY_HOURS = KT_EVERY_MS / 3_600_000;

/**
 * A countdown, as the game's Timers window writes one: "2d 04h" past a day, "1:05:09" past an hour, "4:07" under it.
 * Seconds round up, so a row never reads 0:00 before its moment.
 * @param {number} span the time left, ms
 */
export function siteClockText(span) {
  const total = Math.max(0, Math.ceil(span / 1000));
  const days = Math.floor(total / 86400);
  const hours = Math.floor((total % 86400) / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const seconds = total % 60;
  const two = (/** @type {number} */ value) => String(value).padStart(2, '0');
  if (days > 0) return `${days}d ${two(hours)}h`;
  if (hours > 0) return `${hours}:${two(minutes)}:${two(seconds)}`;
  return `${minutes}:${two(seconds)}`;
}
