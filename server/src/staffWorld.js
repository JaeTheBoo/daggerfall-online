// @ts-check
// The staff page's look at the world's other events, read on the staff events look (staffEvents.js) and handed back
// through the law door: what only the hub knows (each lane's Abyss Dungeon, where players agree a gate or the serpent
// stands and whether it fell, the wild dragons that have landed, the Elite Breaches live, the day's raids when the towns
// table is pinned) and every clock-run event's instants from its own law. The page may not load the relay's laws, so the
// hub reads them for it. A wild dragon is said only once it has landed (the dragon law's own rule), as players see it.
// It also raises an Abyss Dungeon on an Admin's order, through the hub's own director's record, save and fan.
import { gateAt, GATE_LANES_OPEN } from '../../src/net/gate/gateLaw.js';
import { agreedGateSite } from '../../src/net/gate/gateHerald.js';
import { serpentAt } from '../../src/net/serpent/serpentLaw.js';
import { agreedSerpentSite } from '../../src/net/serpent/serpentHerald.js';
import { ketchVoyageAt, KT_THEATRES, KT_STATION_CITIES } from '../../src/net/ketch/ketchLaw.js';
import { starfallRuns, starNightAt, starInWindow, starTimes, starLaneOf, STAR_PER_NIGHT, STAR_LANES } from '../../src/net/starfall/starfallLaw.js';
import { festivalNext } from '../../src/net/festivalLaw.js';
import { sdPhase, sdRiseNotBefore, sdStaffRise, sdFirst, sdGone, pickSdRegion, SD_LANES, SD_LANE_SPAN } from '../../src/net/superDungeon/sdLaw.js';
import { dragonWatchesAbout, dragonCandidates, isDragonOmen, dragonSeedTold, dragonTimes, dragonCellOf, dragonLookOf, DRAGON_CELL_PX, DRAGON_CLIMB_MS } from '../../src/net/dragon/dragonLaw.js';
import { raidDayIds, RAID_DAY_MINUTES, RAID_WINDOW_MINUTES } from '../../src/net/raid/raidLaw.js';
import { ABYSS_BY_CENSUS } from '../../src/net/staffEvent/staffEventLaw.js';
import { sharedClassicMinutes, wallMsForClassicMinutes, mapPixelOfWire } from '../../src/net/wire.js';
import { dragonOmenOf } from './dragonFights.js';

/** How far ahead the look lists a raid, ms: the next three hours. */
export const WORLD_RAIDS_AHEAD_MS = 3 * 3600 * 1000;

/** A part of the look the hub could not read is left out rather than failing the rest. @template T @param {() => Promise<T>} read @returns {Promise<T|null>} */
async function part(read) {
  try {
    return await read();
  } catch (error) {
    console.warn('[staff world]', /** @type {any} */ (error)?.message ?? error);
    return null;
  }
}

/** Each open lane's Dagon's Breach: its instants, the site players agree it stands at, and whether it fell. @param {any} room @param {number} now */
async function gatesOf(room, now) {
  const fells = (await room._gateFellsOf()) ?? [];
  const out = [];
  for (const lane of GATE_LANES_OPEN) {
    const times = gateAt(now, lane);
    const site = agreedGateSite(await room._gateSiteOf(lane), times.day);
    out.push({
      lane,
      n: times.day,
      omenAt: times.omenAt,
      riseAt: times.riseAt,
      openAt: times.openAt,
      sealAt: times.sealAt,
      wrathAt: times.wrathAt,
      site: site ? { px: site.px, py: site.py, nm: site.pl } : null,
      fell: fells.some((fell) => fell?.d === times.day),
    });
  }
  return out;
}

/** The serpent the clock is about: its instants, the site players agree it lies at, and whether it was slain. @param {any} room @param {number} now */
async function serpentOf(room, now) {
  const times = serpentAt(now);
  const site = agreedSerpentSite(await room._serpentSiteOf(), times.day);
  const fells = await room._serpentFellsOf();
  const [px, py] = site ? mapPixelOfWire(site.sx, site.sz) : [null, null];
  return {
    n: times.day,
    omenAt: times.omenAt,
    riseAt: times.riseAt,
    sealAt: times.sealAt,
    soundAt: times.soundAt,
    site: site ? { px, py, nm: site.place } : null,
    fell: !!fells && fells.d === times.day && Array.isArray(fells.list) && fells.list.length > 0,
  };
}

/** Every station's ketch voyage at `now`, with the city she keeps station over. @param {number} now */
const ketchesOf = (now) =>
  KT_THEATRES.map((lane) => {
    const voyage = ketchVoyageAt(now, lane);
    return { lane, n: voyage.n, phase: voyage.phase, sightAt: voyage.sightAt, at: voyage.at, departAt: voyage.departAt, endAt: voyage.endAt, city: KT_STATION_CITIES[lane] };
  });

/** Starfall: whether the festival is open, the next one, and tonight's stars on every lane while it is. @param {number} now */
function starfallOf(now) {
  const festival = festivalNext(now);
  const runs = starfallRuns(now);
  const stars = [];
  if (runs) {
    const night = starNightAt(now);
    for (let star = 0; star < STAR_PER_NIGHT * STAR_LANES; star++) {
      if (!starInWindow(night, star)) continue;
      const times = starTimes(night, star);
      if (now < times.goneAt) stars.push({ k: star, lane: starLaneOf(star), fallAt: times.fallAt, endAt: times.endAt });
    }
  }
  return { runs, festival: festival ? { fromMs: festival.fromMs, toMs: festival.toMs } : null, stars };
}

/** Each lane's Abyss Dungeon as its record stands, and when the next may rise. @param {any} room @param {number} now */
async function abyssesOf(room, now) {
  const records = await room._sdRecs();
  return SD_LANES.map((lane, index) => {
    const record = records[index];
    if (!record) return { lane, phase: 'gone', s: 0, r: -1, nextAt: null };
    const phase = sdPhase(record, now);
    return {
      lane,
      s: record.s % SD_LANE_SPAN ? record.s : 0,
      phase,
      r: record.r,
      at: record.at,
      until: record.until,
      foundAt: record.foundAt ?? null,
      finder: record.fb ?? null,
      fellAt: record.fellAt ?? null,
      top: record.top ?? null,
      nextAt: phase === 'gone' ? sdRiseNotBefore(record, now, records) : null,
    };
  });
}

/** The wild dragons that have landed and not yet climbed away - never one before its landing. @param {any} room @param {number} now */
async function dragonsOf(room, now) {
  const out = [];
  for (const watch of dragonWatchesAbout(now)) {
    const omens = await dragonOmenOf(room, watch);
    if (!omens) continue;
    for (const omen of dragonCandidates(omens)) {
      if (!isDragonOmen(omen) || !dragonSeedTold(omen, watch, now)) continue;
      const times = dragonTimes(omen);
      if (now < times.landAt || now >= times.leaveAt + DRAGON_CLIMB_MS) continue;
      const cell = dragonCellOf(omen);
      out.push({
        w: watch,
        landAt: times.landAt,
        leaveAt: times.leaveAt,
        px: cell.cx * DRAGON_CELL_PX + Math.floor(DRAGON_CELL_PX / 2),
        py: cell.cy * DRAGON_CELL_PX + Math.floor(DRAGON_CELL_PX / 2),
        cell: DRAGON_CELL_PX,
        shiny: dragonLookOf(omen) === 1,
      });
    }
  }
  return out;
}

/** The Bay's raids of the next hours, where the operator pinned the towns table; null where it is not pinned. @param {any} room @param {number} now */
async function raidsOf(room, now) {
  const regions = await room._raidTowns();
  if (!regions) return null;
  const today = Math.floor(sharedClassicMinutes(now) / RAID_DAY_MINUTES);
  const out = [];
  for (const day of [today - 1, today, today + 1]) {
    for (const id of raidDayIds(day, regions)) {
      // a ledger's id: `region:town:day|start.target.party.px.py` (raidLaw.js raidLedgerId)
      const [key, sig] = id.split('|');
      const [start, target, party, px, py] = sig.split('.').map(Number);
      const startAt = Math.round(wallMsForClassicMinutes(start));
      const endAt = Math.round(wallMsForClassicMinutes(start + RAID_WINDOW_MINUTES));
      if (endAt <= now || startAt > now + WORLD_RAIDS_AHEAD_MS) continue;
      out.push({ key, region: Number(key.split(':')[0]), startAt, endAt, target, party, px, py });
    }
  }
  return out.sort((first, second) => first.startAt - second.startAt);
}

/** The Elite Breaches live, as the hub's own live list says them: how many, whether every one stands between trials,
 *  and the longest's last word. No world place: each is instanced. @param {any} room */
async function eliteOf(room) {
  const said = await room._egLiveSay();
  return { live: Number(said?.live) || 0, between: said?.between === true || said?.between === 1, until: Number(said?.until) > 0 ? Number(said.until) : null };
}

/**
 * THE WORLD BLOCK of the staff events look: every part the hub could read, each null where it could not.
 * @param {any} room the hub @param {number} now
 */
export async function worldLook(room, now) {
  const [gates, serpent, abyss, dragons, raids, elite] = await Promise.all([
    part(() => gatesOf(room, now)),
    part(() => serpentOf(room, now)),
    part(() => abyssesOf(room, now)),
    part(() => dragonsOf(room, now)),
    part(() => raidsOf(room, now)),
    part(() => eliteOf(room)),
  ]);
  return { at: now, gates, serpent, ketches: ketchesOf(now), starfall: starfallOf(now), abyss, dragons, raids, elite };
}

/**
 * AN ABYSS DUNGEON RAISED NOW on an Admin's order (`ask` the order's `{ ln, rg }`, staffEventLaw.js staffAbyssAsk): on a
 * lane with none standing, in the region named or the census's pick (ABYSS_BY_CENSUS), as the director would raise it -
 * kept, fanned to everyone online, and the hub's alarm armed. Answers `{ ok, why?, record? }`; `why` is `lane`,
 * `standing` or `region`.
 * @param {any} room the hub @param {{ ln: number, rg: number }} ask @param {number} now
 */
export async function raiseAbyss(room, ask, now) {
  const lane = ask.ln;
  if (!SD_LANES.includes(lane)) return { ok: false, why: 'lane' };
  const current = await room._sdOf(lane);
  const highest = await room._sdHwOf(lane);
  // the slot runs on from the highest the lane ever raised, as the director's does after a record was lost
  const base = current ?? sdFirst(now, lane);
  const previous = { ...base, s: Math.max(base.s, highest, lane * SD_LANE_SPAN) };
  if (current && sdPhase(current, now) !== 'gone') return { ok: false, why: 'standing' };
  let region = ask.rg;
  if (region === ABYSS_BY_CENSUS) {
    const counts = await room._sdCensus(lane);
    region = pickSdRegion(previous.s + 1, counts, current && current.s % SD_LANE_SPAN ? current.r : -1);
  }
  const risen = sdStaffRise(previous, now, region, lane);
  if (!risen) return { ok: false, why: current && current.ph === 'found' ? 'standing' : 'region' };
  // a Hollow whose time ran out but was never said gone is said gone first, as the director's beat says it
  const ended = current ? sdGone(current, now) : null;
  if (ended) {
    await room._sdSave(ended);
    room._sdFan(ended);
  }
  await room._sdSave(risen);
  room._sdFan(risen);
  await room._hubArm(now);
  return { ok: true, record: risen };
}
