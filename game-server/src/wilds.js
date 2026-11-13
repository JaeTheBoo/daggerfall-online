// The wilderness, as the game server reads it for a foe it holds in a cell of the open world. The street's own build
// makes a foe of the wilds tougher by the place, the hour, its kind and its player's standing
// (scenes/exteriorFoes.js spawnFoe). The server works the same scaling out from what it holds: the asker's record,
// the sky's clock and the game's own maps. On a location's own ground, a town's or a city's, no foe is scaled.
import { longitudeLatitudeToMapPixel } from '../../src/formats/mapsFile.js';
import { locationWorldRect, isInLocationRect } from '../../src/world/streamingWorld.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { mapPixelOfWire } from '../../src/net/wire.js';
import { STEP_UNITS_PER_M } from '../../src/net/realm/stepLaw.js';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';
import { isNight } from '../../src/world/worldClock.js';
import { progressionScaling, combatStanding, wildernessShare, foeShare, placeVeteran, wildernessThreat } from '../../src/systems/skillSoftcap.js';
import { heroThreat } from '../../src/systems/heroThreat.js';
import { effectiveLevel } from '../../src/systems/mentorMode.js';
import { standingOf } from './seatChallenge.js';

/** Each map pixel of the Bay that holds a location, to its region and its row there, read once a set of maps. */
const indexes = new WeakMap();
function placesOf(/** @type {any} */ maps) {
  let index = indexes.get(maps);
  if (index) return index;
  index = new Map();
  // BAY-OWN: MAPS.BSA's own regions and rows, each at the Bay pixel its own longitude and latitude name
  for (let region = 0; region < maps.regionCount; region++) {
    (maps.getRegion(region)?.mapTable ?? []).forEach((/** @type {any} */ row, /** @type {number} */ i) => {
      const at = longitudeLatitudeToMapPixel(row.longitude, row.latitude);
      index.set(`${at.x},${at.y}`, [region, i]);
    });
  }
  indexes.set(maps, index);
  return index;
}

/**
 * Whether a body in a cell stands on a location's own ground: inside the footprint of the location in its map pixel,
 * widened by a city block, as the page reads it for its player (world/streamingWorld.js isInLocationRect). `body` is
 * in the room's frame, the world's metres. Null where the server holds no map of the ground: past the Bay.
 * @param {any} maps @param {ArrayLike<number>|null} body @returns {boolean|null}
 */
export function onLocationGround(maps, body) {
  if (!maps || !body) return null;
  const x = body[0] * STEP_UNITS_PER_M;
  const z = body[2] * STEP_UNITS_PER_M;
  const [px, py] = mapPixelOfWire(x, z);
  if (!inBay(px, py)) return null;
  const row = placesOf(maps).get(`${px},${py}`);
  const location = row ? maps.getLocation(row[0], row[1]) : null;
  return location?.exterior?.exteriorData ? isInLocationRect(x, z, locationWorldRect(location, px, py)) : false;
}

/** The hero's threat a seat's foes answer (systems/heroThreat.js heroThreatOf): its level and its Renown, or null
 *  where neither pays. A mentor's Renown pays nothing. */
function heroOf(/** @type {any} */ seat) {
  const tally = seat.events?.tally ?? null;
  const threat = heroThreat(tally ? effectiveLevel(tally) : (seat.level ?? 1), tally?._mentor ? null : (seat.renown ?? null));
  return threat.damage > 1 || threat.health > 1 ? threat : null;
}

/**
 * The terms a foe asked for in a cell is scaled by, or null for one that is not: the asker's standing, the hour and
 * the hero's threat. The ground is the server's own reading of where the asker's body stands. Past the Bay it has
 * none, and takes the page's word (`ask.wild`). `wallMs` is the wall clock, which the sky is read off.
 * @param {any} level the room's level @param {any} seat @param {{ wild?: boolean }} ask @param {number} wallMs
 */
export function wildsTermsOf(level, seat, ask, wallMs) {
  const body = level?.field && seat?.shadow?.anchored ? seat.shadow.motor?.pos : null;
  if (!body) return null;
  const ground = onLocationGround(level.maps, body);
  const wild = ground == null ? ask.wild === true : !ground;
  if (!wild) return null;
  const standing = seat.events ? standingOf(seat.events) : seat.sheet ? combatStanding(seat.sheet) : null;
  return { standing, night: isNight(skyClassicMinutes(wallMs)), hero: heroOf(seat) };
}

/**
 * The scaling of one foe of the wilds, as its page's build works it out: the wilderness's share by the hour, the
 * foe's own share, the place's veteran and the hero's threat. Null where nothing scales it.
 * @param {any} entity @param {any} basics the kind's row @param {{ standing: any, night: boolean, hero: any }} terms
 */
export function wildsScalingOf(entity, basics, terms) {
  return progressionScaling(terms.standing, wildernessShare(terms.night), foeShare(basics?.level ?? entity.level, entity.isClass === true), placeVeteran(wildernessThreat(terms.night)), terms.hero);
}
