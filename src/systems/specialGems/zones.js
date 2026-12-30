// @ts-check
// The new techniques that act by themselves for a time (combat/technique/techniqueRoster.js mech 'zone'): Tornado,
// Dragon's Breath, Fire Tornado, Basalt Wave's pillars, Stone Gaze and Smokescreen. The page opens one for its player,
// and a game server for a seat, and each end strikes only the enemies it runs. How a hit is rolled is the opener's to
// say (`strike`): this module says whom it meets, when, and with what share of a hit.
import { bodyRadius } from '../../combat/technique/techniqueBlow.js';
import { techniqueById, techniqueMult } from '../../combat/technique/techniqueRoster.js';
import { registerBlowTakenMod } from '../blowTaken.js';
import { staggeredNow } from '../../ai/tactics.js';
import { TELL } from '../../ai/tells.js';
import { layWound } from '../loot/damageWounds.js';
import { apartOnGround } from '../loot/foeReach.js';
import { ownPowers } from '../ownPowers.js';
import { playerDoor } from '../playerDoor.js';
import { GEM_EFFECTS } from './effectNumbers.js';
import { foeHeldBy, foolFoe, gemNow, resistsControl, stoneFoe } from './foeHolds.js';
import { allFoesNear, gemBody, huntsPlayer, runsFoe } from './gemStage.js';
import { gemStateOf } from './gemState.js';

/** The widest an enemy's body is taken to be, in metres: a technique reaches to a body's edge, not to its middle. */
const WIDEST_BODY_M = 4;
/** How far the smoke hides its player from, in metres. */
const SMOKE_HIDES_M = 30;
/** How long the smoke keeps its hold after each look, in seconds: a little more than a game server's step. */
const SMOKE_HOLDS_S = 0.3;

/**
 * @typedef {object} ZoneHit how one hit of a technique lands
 * @property {number} times how many times a normal hit @property {boolean} quiet whether it sets nothing off
 * @property {true} bladeless no blade strikes it: it wears no weapon, spends no poison and counts in no average
 * @property {'fire' | null} element what it is made of, or null for a physical hit
 */
/** @typedef {import('./gemStage.js').GemBody} GemBody */

/** The metres from a place to an enemy's edge. @param {any} foe @param {number[]} at */
const edgeOf = (foe, at) => apartOnGround(foe.ai.feet, at) - bodyRadius(foe);

/** The enemies whose edge is within `metres` of a place, whichever end runs them. @param {number[]} at
 *  @param {number} metres */
const reached = (at, metres) => allFoesNear(at, metres + WIDEST_BODY_M).filter((foe) => edgeOf(foe, at) <= metres);

/**
 * @typedef {object} ZoneOpener how the end that opens a technique lands it
 * @property {(foe: any, hit: ZoneHit) => number} strike rolls one hit and lands it; answers the damage, 0 for a miss
 * @property {(foe: any) => void} [pass] an enemy that the other end runs was met, for the first time
 */
/** Whether an enemy stands in a cone from the feet. One at the feet is in every cone. @param {GemBody} body
 *  @param {any} foe @param {number} halfAngle in radians */
function inCone({ feet, yaw = 0 }, foe, halfAngle) {
  if (edgeOf(foe, feet) <= 0) return true;
  const [east, north] = [foe.ai.feet[0] - feet[0], foe.ai.feet[2] - feet[2]];
  return (east * Math.sin(yaw) + north * Math.cos(yaw)) / Math.hypot(east, north) >= Math.cos(halfAngle);
}

/**
 * @typedef {object} Zone
 * @property {string} id the technique's @property {any} tech its row of the roster
 * @property {number} value the power of its line, in per cent @property {number[]} at where it was opened
 * @property {number} openedAt @property {number} beats how many of its beats are done
 * @property {Set<any>} met the enemies it struck, by their entity @property {ZoneOpener} opener
 */
const isNewTo = (/** @type {Zone} */ { met }, /** @type {any} */ foe) => !met.has(foe.entity);

/** One hit of a zone on an enemy, and the burn that a hit of fire leaves. Only the first on each enemy sets anything off.
 *  @param {Zone} zone @param {any} foe @param {number} [share] of the technique's own damage */
function strikeOne(zone, foe, share = 1) {
  const { id, tech, value, met, opener } = zone;
  const quiet = !isNewTo(zone, foe);
  met.add(foe.entity);
  if (!runsFoe(foe)) {
    if (!quiet) opener.pass?.(foe);
    return;
  }
  const times = techniqueMult(tech.base * share, value);
  const dealt = opener.strike(foe, { times, quiet, bladeless: true, element: tech.element ?? null });
  if (tech.burn && dealt > 0 && !foe.dead)
    layWound(foe.entity, /** @type {'dragonBreath' | 'fireTornado'} */ (id), (dealt * tech.burn) / tech.base);
}

/** How many of its beats a zone is due, the first as it opens. @param {Zone} zone @param {number} most */
const beatsDue = ({ tech, openedAt }, most) =>
  Math.min(most, Math.floor((gemNow() - openedAt) / tech.every + 1e-6) + 1);

/** A tornado around the player, who carries it along. @param {Zone} zone @param {GemBody} body */
function whirl(zone, body) {
  const { radius, hits } = zone.tech;
  for (const due = beatsDue(zone, hits); zone.beats < due; zone.beats++)
    for (const foe of reached(body.feet, radius)) strikeOne(zone, foe);
  return zone.beats < hits;
}

/** Fire in a cone that follows the player's look. @param {Zone} zone @param {GemBody} body */
function breath(zone, body) {
  const { reach, arc, seconds } = zone.tech;
  for (const foe of reached(body.feet, reach))
    if (!zone.met.has(foe.entity) && inCone(body, foe, arc)) strikeOne(zone, foe);
  return gemNow() - zone.openedAt < seconds;
}

/** Fire that spreads from where it began. @param {Zone} zone */
function spread(zone) {
  const { radius, seconds } = zone.tech;
  const grown = Math.min(1, (gemNow() - zone.openedAt) / seconds);
  for (const foe of reached(zone.at, radius * grown)) if (!zone.met.has(foe.entity)) strikeOne(zone, foe);
  return grown < 1;
}

/** Pillars in bands, one after the other from the inside out: each strikes the enemies that stand in it.
 *  @param {Zone} zone */
function bands(zone) {
  const rows = zone.tech.bands;
  for (const due = beatsDue(zone, rows.length); zone.beats < due; zone.beats++) {
    const from = rows[zone.beats - 1]?.to ?? -Infinity;
    const { to, share } = rows[zone.beats];
    for (const foe of reached(zone.at, to))
      if (!zone.met.has(foe.entity) && edgeOf(foe, zone.at) > from) strikeOne(zone, foe, share);
  }
  return zone.beats < rows.length;
}

/** Turns the enemies in a cone to stone, the strong ones for less long. @param {Zone} zone @param {GemBody} body */
function gaze({ tech }, body) {
  for (const foe of reached(body.feet, tech.reach)) {
    const isStrong = foe.entity.eliteFoe === true || foe.entity.champion != null;
    if (runsFoe(foe) && inCone(body, foe, tech.arc)) stoneFoe(foe.entity, isStrong ? tech.strongStone : tech.stone);
  }
  return false;
}

/** Hides the player who stands in the smoke: every enemy that hunts them goes for where the smoke was made, a boss only
 *  at first. @param {Zone} zone @param {GemBody} body @param {any} player */
function smoke(zone, body, player) {
  const state = gemStateOf(player);
  const age = gemNow() - zone.openedAt;
  const isHidden = age < zone.tech.seconds && apartOnGround(body.feet, zone.at) <= zone.tech.radius;
  state.hiddenUntil = isHidden ? gemNow() + SMOKE_HOLDS_S : -Infinity;
  if (isHidden)
    for (const foe of playerDoor()?.foes() ?? []) {
      const isFooled = age < GEM_EFFECTS.afterimage.bossSeconds || !resistsControl(foe.entity);
      if (isFooled && runsFoe(foe) && huntsPlayer(foe) && apartOnGround(foe.ai.feet, zone.at) <= SMOKE_HIDES_M)
        foolFoe(foe.entity, zone.at, SMOKE_HOLDS_S);
    }
  return age < zone.tech.seconds;
}

/** What each kind of zone does in one step. Answers whether it goes on.
 *  @type {Readonly<Record<string, (zone: Zone, body: GemBody, player: any) => boolean>>} */
const STEPS = Object.freeze({ whirl, breath, spread, bands, gaze, smoke });

/**
 * Opens a technique's zone where the player stands, and has it act at once.
 * @param {any} player @param {string} id the technique's @param {number} value its line's power @param {ZoneOpener} opener
 */
export function openZone(player, id, value, opener) {
  const tech = techniqueById(id);
  const body = gemBody();
  if (!tech?.zone || !body) return;
  const { zones } = gemStateOf(player);
  zones.push({ id, tech, value, at: [...body.feet], openedAt: gemNow(), beats: 0, met: new Set(), opener });
  stepZones(player);
}

/** Lets time pass for a player's zones. They end with the player's life. @param {any} player */
export function stepZones(player) {
  const state = gemStateOf(player);
  if (!state.zones.length) return;
  const body = gemBody();
  const isAlive = !!body && body.health > 0;
  state.zones = state.zones.filter((zone) => isAlive && STEPS[zone.tech.zone](zone, body, player));
}

/** Whether a player strikes from their own smoke now, so that every hit is one from behind. @param {any} player */
export const strikesFromSmoke = (player) => ownPowers(player) && gemNow() < gemStateOf(player).hiddenUntil;

// stone takes as much more as a staggered enemy does, and the two never add up
registerBlowTakenMod('stone', (_attacker, target) =>
  foeHeldBy(target, 'stone') && !staggeredNow(target) ? TELL.STAGGER_TAKEN : 1,
);
