// The Events tab's world: every other world event the hub's look carries (server/src/staffWorld.js) and the seats'
// battles the service reads, each turned into a row with its kind, its place where one can be known, its timer and its
// details. Pure: the clock and the towns are arguments. The hub reads each event's own law, so the page only says it.
import { REGION_NAMES, BAY_REGION_COUNT } from '../../src/formats/mapsTables.js';
import { durationWords } from './eventsModel.js';

/** The world's event kinds the tab shows, each with its words and its colour on the map. */
export const WORLD_KINDS = Object.freeze([
  { key: 'gate', words: "Dagon's Breach", colour: '#ff5c5c' },
  { key: 'serpent', words: 'Sea Serpent', colour: '#3fb6d8' },
  { key: 'ketch', words: 'Ketch', colour: '#c9a26b' },
  { key: 'abyss', words: 'Abyss Dungeon', colour: '#9f6bff' },
  { key: 'wilddragon', words: 'Dwarven Dragon', colour: '#ff9f40' },
  { key: 'raid', words: 'Town raid', colour: '#d0d0d0' },
  { key: 'seat', words: 'Siege, tourney or revolt', colour: '#5ee0a0' },
  { key: 'starfall', words: 'Starfall', colour: '#f5f0a0' },
  { key: 'elite', words: 'Elite Breaches', colour: '#ff7ad1' },
]);
const KIND_OF = new Map(WORLD_KINDS.map((kind) => [kind.key, kind]));
/** A kind's colour on the map. @param {string} kind */
export const worldColour = (kind) => KIND_OF.get(kind)?.colour ?? '#8b97a6';

/** A lane's words: the Bay's, or its province's (a province's region past the Bay is 61 + its lane). @param {number} lane */
export const laneWords = (lane) => (lane === 0 ? 'the Iliac Bay' : (REGION_NAMES[BAY_REGION_COUNT - 1 + lane] ?? `lane ${lane}`));

/** A wait's words, or `now` once it has come. @param {number} atMs @param {number} nowMs */
const inWords = (atMs, nowMs) => (atMs > nowMs ? `in ${durationWords(atMs - nowMs)}` : 'now');

/** Where a gate stands in its night at `nowMs`. @param {any} gate @param {number} nowMs */
export function gateTimer(gate, nowMs) {
  if (gate.fell && nowMs < gate.wrathAt) return { phase: 'fallen', words: `its lord fell, the gate closes ${inWords(gate.wrathAt, nowMs)}` };
  if (nowMs < gate.omenAt) return { phase: 'quiet', words: `its omen ${inWords(gate.omenAt, nowMs)}` };
  if (nowMs < gate.riseAt) return { phase: 'omen', words: `omen seen, it rises ${inWords(gate.riseAt, nowMs)}` };
  if (nowMs < gate.openAt) return { phase: 'rising', words: `rising, it opens ${inWords(gate.openAt, nowMs)}` };
  if (nowMs < gate.sealAt) return { phase: 'open', words: `open, it seals ${inWords(gate.sealAt, nowMs)}` };
  if (nowMs < gate.wrathAt) return { phase: 'sealed', words: `sealed, its wrath ${inWords(gate.wrathAt, nowMs)}` };
  return { phase: 'gone', words: 'gone' };
}

/** Where the serpent stands in its day at `nowMs`. @param {any} serpent @param {number} nowMs */
export function serpentTimer(serpent, nowMs) {
  if (serpent.fell && nowMs < serpent.soundAt) return { phase: 'slain', words: 'slain' };
  if (nowMs < serpent.omenAt) return { phase: 'quiet', words: `its omen ${inWords(serpent.omenAt, nowMs)}` };
  if (nowMs < serpent.riseAt) return { phase: 'omen', words: `omen seen, it rises ${inWords(serpent.riseAt, nowMs)}` };
  if (nowMs < serpent.sealAt) return { phase: 'hunt', words: `hunting, the storm breaks ${inWords(serpent.sealAt, nowMs)}` };
  if (nowMs < serpent.soundAt) return { phase: 'late', words: `the last of the hunt, it sounds ${inWords(serpent.soundAt, nowMs)}` };
  return { phase: 'gone', words: 'gone' };
}

/** Where a ketch's voyage stands at `nowMs`. @param {any} ketch @param {number} nowMs */
export function ketchTimer(ketch, nowMs) {
  if (nowMs < ketch.sightAt) return { phase: 'away', words: `sighted ${inWords(ketch.sightAt, nowMs)}` };
  if (nowMs < ketch.at) return { phase: 'sighted', words: `sighted, she arrives ${inWords(ketch.at, nowMs)}` };
  if (nowMs < ketch.departAt) return { phase: 'docked', words: `boarding, she departs ${inWords(ketch.departAt, nowMs)}` };
  if (nowMs < ketch.endAt) return { phase: 'departing', words: `departing, gone ${inWords(ketch.endAt, nowMs)}` };
  return { phase: 'away', words: 'away' };
}

/** Where a lane's Abyss Dungeon stands. @param {any} abyss @param {number} nowMs */
export function abyssTimer(abyss, nowMs) {
  if (abyss.phase === 'risen') return { phase: 'risen', words: `risen, not yet found, it fades ${inWords(abyss.until, nowMs)}` };
  if (abyss.phase === 'found') return { phase: 'found', words: `found${abyss.finder ? ` by ${abyss.finder}` : ''}, it fades ${inWords(abyss.until, nowMs)}` };
  if (abyss.phase === 'fell') return { phase: 'fell', words: `its Hour broke${abyss.top ? ` to ${abyss.top}` : ''}, it collapses soon` };
  return { phase: 'gone', words: Number.isFinite(abyss.nextAt) ? `none stands, the next may rise ${inWords(abyss.nextAt, nowMs)}` : 'none stands' };
}

/** A start and an end, as raids and battles have them. @param {number} startMs @param {number} endMs @param {number} nowMs */
export function windowTimer(startMs, endMs, nowMs) {
  if (nowMs < startMs) return { phase: 'coming', words: `starts ${inWords(startMs, nowMs)}` };
  if (nowMs < endMs) return { phase: 'running', words: `under way, ends ${inWords(endMs, nowMs)}` };
  return { phase: 'over', words: 'over' };
}

/** A landed wild dragon at `nowMs` - and none before its landing, whatever the hub said. @param {any} dragon @param {number} nowMs */
export const dragonShown = (dragon, nowMs) => Number.isFinite(dragon?.landAt) && dragon.landAt <= nowMs;

/** The middle of a region's towns, for an event the hub names by region alone; null where the page has no town there. */
export function regionSpot(region, towns) {
  const inRegion = (towns ?? []).filter((town) => town.region === region);
  if (!inRegion.length) return null;
  const x = Math.round(inRegion.reduce((sum, town) => sum + town.px, 0) / inRegion.length);
  const y = Math.round(inRegion.reduce((sum, town) => sum + town.py, 0) / inRegion.length);
  return { x, y };
}

/** A town by its name, the Bay's own before the sketch's past it. @param {string|null} name @param {any[]} towns */
export function townNamed(name, towns) {
  if (!name) return null;
  const wanted = name.toLowerCase();
  const named = (towns ?? []).filter((town) => town.name.toLowerCase() === wanted);
  return named.find((town) => !town.past) ?? named[0] ?? null;
}

/**
 * Every world event as a row the tab draws: `{ id, kind, title, where, x?, y?, timer, facts }`. `x`/`y` only where its
 * place can be known; the rest are listed without a marker. `world` is the hub's look (null when the relay did not
 * answer), `seats` the service's battles, `towns` the towns the page has.
 * @param {any} world @param {any[]|null} seats @param {any[]} towns @param {number} nowMs
 */
export function worldRows(world, seats, towns, nowMs) {
  const rows = [];
  const add = (row) => rows.push({ ...row, kindWords: KIND_OF.get(row.kind)?.words ?? row.kind });
  for (const gate of world?.gates ?? []) {
    const timer = gateTimer(gate, nowMs);
    if (timer.phase === 'gone') continue;
    add({
      id: `gate:${gate.lane}:${gate.n}`, kind: 'gate', title: `Dagon's Breach, ${laneWords(gate.lane)}`,
      where: gate.site ? `near ${gate.site.nm}` : 'each game finds its site; none agreed yet',
      ...(gate.site ? { x: gate.site.px, y: gate.site.py } : {}), timer,
      facts: [['Lane', laneWords(gate.lane)], ['Opens', inWords(gate.openAt, nowMs)], ['Seals', inWords(gate.sealAt, nowMs)], ['Its lord', gate.fell ? 'fallen' : 'standing']],
    });
  }
  const serpent = world?.serpent;
  if (serpent) {
    const timer = serpentTimer(serpent, nowMs);
    if (timer.phase !== 'gone')
      add({
        id: `serpent:${serpent.n}`, kind: 'serpent', title: 'Sea Serpent', where: serpent.site ? `near ${serpent.site.nm}` : 'each game finds its waters; none agreed yet',
        ...(serpent.site ? { x: serpent.site.px, y: serpent.site.py } : {}), timer,
        facts: [['Rises', inWords(serpent.riseAt, nowMs)], ['Sounds', inWords(serpent.soundAt, nowMs)], ['The serpent', serpent.fell ? 'slain' : 'alive']],
      });
  }
  for (const ketch of world?.ketches ?? []) {
    const town = townNamed(ketch.city, towns);
    add({
      id: `ketch:${ketch.lane}`, kind: 'ketch', title: `Ketch over ${ketch.city ?? laneWords(ketch.lane)}`, where: ketch.city ? `her station over ${ketch.city}` : laneWords(ketch.lane),
      ...(town ? { x: town.px, y: town.py } : {}), timer: ketchTimer(ketch, nowMs),
      facts: [['Lane', laneWords(ketch.lane)], ['Arrives', inWords(ketch.at, nowMs)], ['Departs', inWords(ketch.departAt, nowMs)]],
    });
  }
  // a lane at rest is one line among all of them: the soonest the next may rise
  const resting = (world?.abyss ?? []).filter((abyss) => abyss.phase === 'gone');
  if (resting.length) {
    const soonest = Math.min(...resting.map((abyss) => (Number.isFinite(abyss.nextAt) ? abyss.nextAt : Infinity)));
    add({
      id: 'abyss:resting', kind: 'abyss', title: 'Abyss Dungeons at rest', where: resting.map((abyss) => laneWords(abyss.lane)).join(', '),
      timer: { phase: 'gone', words: `none stands on ${resting.length} ${resting.length === 1 ? 'lane' : 'lanes'}${Number.isFinite(soonest) ? `, the soonest may rise ${inWords(soonest, nowMs)}` : ''}` },
      facts: resting.map((abyss) => [laneWords(abyss.lane), abyssTimer(abyss, nowMs).words]),
    });
  }
  for (const abyss of (world?.abyss ?? []).filter((standing) => standing.phase !== 'gone')) {
    const timer = abyssTimer(abyss, nowMs);
    const regionName = abyss.r >= 0 ? REGION_NAMES[abyss.r] : null;
    const spot = abyss.phase !== 'gone' && abyss.r >= 0 ? regionSpot(abyss.r, towns) : null;
    add({
      id: `abyss:${abyss.lane}`, kind: 'abyss', title: `Abyss Dungeon, ${laneWords(abyss.lane)}`,
      where: abyss.phase === 'gone' ? laneWords(abyss.lane) : regionName ? `somewhere in ${regionName}` : 'by its great cities',
      ...(spot ? spot : {}), timer,
      facts: [['Lane', laneWords(abyss.lane)], ['Region', regionName ?? (abyss.phase === 'gone' ? '-' : 'its great cities')], ['State', timer.words]],
    });
  }
  for (const dragon of world?.dragons ?? []) {
    if (!dragonShown(dragon, nowMs)) continue;
    add({
      id: `wilddragon:${dragon.w}:${dragon.px}:${dragon.py}`, kind: 'wilddragon', title: dragon.shiny ? 'The Aetherbright' : 'A Dwarven Dragon',
      where: `somewhere in this map cell, ${dragon.cell} pixels a side`, x: dragon.px, y: dragon.py,
      timer: nowMs < dragon.leaveAt ? { phase: 'landed', words: `landed, it climbs away ${inWords(dragon.leaveAt, nowMs)}` } : { phase: 'leaving', words: 'climbing away' },
      facts: [['Landed', `${durationWords(nowMs - dragon.landAt)} ago`], ['Leaves', inWords(dragon.leaveAt, nowMs)]],
    });
  }
  for (const raid of world?.raids ?? []) {
    const timer = windowTimer(raid.startAt, raid.endAt, nowMs);
    if (timer.phase === 'over') continue;
    add({
      id: `raid:${raid.key}`, kind: 'raid', title: `Town raid, ${REGION_NAMES[raid.region] ?? 'a town'}`, where: `a town of ${REGION_NAMES[raid.region] ?? 'the Bay'}`,
      x: raid.px, y: raid.py, timer, facts: [['Kills to cleanse', String(raid.target)], ['Starts', inWords(raid.startAt, nowMs)]],
    });
  }
  for (const battle of seats ?? []) {
    const timer = windowTimer(battle.startsAt * 1000, battle.endsAt * 1000, nowMs);
    if (timer.phase === 'over') continue;
    const placed = Number.isFinite(battle.px) && Number.isFinite(battle.py);
    add({
      id: `seat:${battle.key}:${battle.startsAt}`, kind: 'seat', title: `${battle.kind[0].toUpperCase()}${battle.kind.slice(1)} of ${battle.name ?? 'a seat'}`,
      where: battle.name ? `${battle.name}, ${REGION_NAMES[battle.region] ?? ''}`.replace(/, $/, '') : 'a seat no longer confirmed',
      ...(placed ? { x: battle.px, y: battle.py } : {}), timer, facts: [['Kind', `${battle.tier} ${battle.kind}`], ['Starts', inWords(battle.startsAt * 1000, nowMs)]],
    });
  }
  const starfall = world?.starfall;
  if (starfall?.runs) {
    for (const star of starfall.stars) {
      const timer = nowMs < star.fallAt ? { phase: 'coming', words: `falls ${inWords(star.fallAt, nowMs)}` } : nowMs < star.endAt ? { phase: 'fallen', words: `fallen, lost ${inWords(star.endAt, nowMs)}` } : { phase: 'over', words: 'over' };
      if (timer.phase !== 'over') add({ id: `star:${star.k}`, kind: 'starfall', title: `A falling star, ${laneWords(star.lane)}`, where: 'each game finds where it lands', timer, facts: [['Lane', laneWords(star.lane)]] });
    }
  } else if (starfall) {
    const opens = starfall.festival && starfall.festival.fromMs > nowMs ? `the next festival opens ${inWords(starfall.festival.fromMs, nowMs)}` : 'no festival is set';
    add({ id: 'starfall', kind: 'starfall', title: 'Starfall', where: "the Witches' Festival's alone", timer: { phase: 'quiet', words: `no star falls: ${opens}` }, facts: [] });
  }
  if (world?.elite) {
    const elite = world.elite;
    add({
      id: 'elite', kind: 'elite', title: 'Elite Breaches', where: 'each one instanced, with no place on the map',
      timer: { phase: elite.live ? 'live' : 'quiet', words: elite.live ? `${elite.live} live${elite.between ? ', each between trials' : ''}` : 'none live' },
      facts: [['Live', String(elite.live)], ['Last word', elite.until ? inWords(elite.until, nowMs) : '-']],
    });
  }
  return rows;
}

/** The map marker for a world row with a place, or null. @param {any} row */
export function worldMarker(row) {
  if (!Number.isFinite(row.x) || !Number.isFinite(row.y)) return null;
  return { id: `w:${row.id}`, x: row.x, y: row.y, label: row.title, colour: worldColour(row.kind), live: true, tip: [row.where, row.timer.words] };
}

/** The lanes an Aedra may raise an Abyss Dungeon on, from the hub's own list: `{ lane, words, standing }`. @param {any} world */
export const abyssLanes = (world) => (world?.abyss ?? []).map((abyss) => ({ lane: abyss.lane, words: laneWords(abyss.lane), standing: abyss.phase !== 'gone' }));

/** The regions a lane's Abyss Dungeon may be asked to rise in: the census's pick, its great cities, then its own. */
export function abyssRegions(lane) {
  const own = lane === 0 ? Array.from({ length: BAY_REGION_COUNT }, (_, region) => region) : [BAY_REGION_COUNT - 1 + lane];
  return [
    { key: -2, words: 'Where players gather now' },
    { key: -1, words: 'Its great cities' },
    ...own.filter((region) => REGION_NAMES[region]).map((region) => ({ key: region, words: REGION_NAMES[region] })),
  ];
}
