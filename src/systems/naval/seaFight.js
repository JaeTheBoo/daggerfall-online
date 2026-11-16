// @ts-check
// A sea fight the server counts where it holds the fleet. A ship of the sea is met by its act where the seat sails, a
// class the sea sends at the server's level there, her hull, canvas and men in the record (`seaFights`). Each ball of
// mine is its act: from a battery of a record ship, no sooner than its reload at her men aboard, its harm rolled on the
// home's seed. Struck by that count she is taken once (her hold into the pack) and claimed once (into the record's
// ships); sunk, each cask is hauled once. A legend ended pays her purse and piece once a rising. The captain's stars
// and the Captain's Due are the page's word, held to the most the sky and the set allow. Pure.
import { seededRolls } from '../seededRolls.js';
import { sessionSeed } from '../../net/realm/actKinds.js';
import { SEA_FIGHTS_MOST, YARD_SHIPS_MOST } from '../../net/realm/saveOwners.js';
import { sharedClassicMinutes } from '../../net/wire.js';
import { addItem, isGoldPieces } from '../inventory.js';
import { addGold } from '../court.js';
import { liveStat } from '../statMods.js';
import { markStolen } from '../stolenGoods.js';
import { t } from '../textManager.js';
import { actPlaceOf } from '../actPlace.js';
import { yardShipOf, yardShipsOf, yardRecOf, yardCrewOf, hullCrew, seatNear } from '../yardActs.js';
import { rollElthericPiece, elthericChance } from '../aetheric.js';
import { refitOf } from '../fleet.js';
import { SHIP_CLASSES, GUNS, SIDES, NAVAL_FACTIONS, SHIP_TOUGHNESS, batteryOf, playerBatteryWeight } from './navalShips.js';
import { shotDamage, ballMen, fireOf, STRUCK_AT, FIRE_CHANCE, FIRE_SAIL, FIRE_CREW_S } from './navalDamage.js';
import { reloadSeconds, loadOf } from './navalGunnery.js';
import { SHOT_ORDER, shotGun, shotFireChance, shotRigFire } from './shotKinds.js';
import { CAPTAIN_STARS, CAPTAIN_LEVEL_MAX, RELOAD_LEAST, captainShot, starPoints, statScale } from './captainTree.js';
import { holdKeys, flotsamKeys, holdTier, strongboxesOf, prizeDeedValue } from './navalPlunder.js';
import { LEGENDS, HAUNT_PX, legendOfClass, hauntOf, legendSails } from './etherShips.js';
import { seaTaskEnded, seaTasksOf, TASK_KINDS, TASK_STATE } from './seaTasks.js';
import { seaWatersAt } from './seaWaters.js';
import { LANE_LEVEL } from './seaLanes.js';
import { holdLots } from './holdLots.js';
import { DEEP_LEVEL, DEEP_TIER } from './navalDirector.js';
import { inEther, etherBandAt, BANDS } from '../../world/ethericSea.js';

/** A ball's zone as the act names it, and a battery's side. */
export const FIGHT_ZONES = Object.freeze(['hull', 'holed', 'rig']);
export const FIGHT_SIDES = SIDES;
/** The most guns the Captain's Due adds to a ball's harm (sigilSets.js the Eltheric set's top tier, 30%). */
export const DUE_GUNS_MOST = 1.3;
/** How far a ball's act may come before its battery's reload is done, for the way between the page and the judge. */
export const RELOAD_SLACK_MS = 1000;
/** A row's state: afloat, struck, sunk, taken. */
export const FIGHT_STATE = Object.freeze({ afloat: 0, struck: 1, sunk: 2, taken: 3 });
/** A taken row's bit once she is claimed into the record's ships, past her casks' bits. */
export const FIGHT_CLAIMED = 0x80;

/** Each star stat's least and most over a whole sky: its stars' negatives, and its best stars' sum to a captain's points. */
const STAR_BOUNDS = (() => {
  /** @type {Record<string, number[]>} */ const by = {};
  for (const s of CAPTAIN_STARS) for (const [k, v] of Object.entries(s.stats)) (by[k] ??= []).push(Number(v) || 0);
  const points = starPoints(CAPTAIN_LEVEL_MAX);
  /** @type {Record<string, [number, number]>} */ const out = {};
  for (const [k, vs] of Object.entries(by)) {
    const up = vs.filter((v) => v > 0).sort((a, b) => b - a).slice(0, points);
    out[k] = [vs.filter((v) => v < 0).reduce((n, v) => n + v, 0), up.reduce((n, v) => n + v, 0)];
  }
  return out;
})();
/** A star stat the page says, held to the sky's bounds. @param {string} k @param {unknown} v */
const starHeld = (k, v) => {
  const [lo, hi] = STAR_BOUNDS[k] ?? [0, 0];
  const n = Number(v);
  return Number.isFinite(n) ? Math.min(hi, Math.max(lo, n)) : 0;
};
/** A star stat the page says, held as seaShot holds it: the sea serpent's guns read the same (game-server/src/bossGuns.js). */
export const seaStarHeld = starHeld;
/** The most and least a ball's harm comes to over its refit: the sky's harm and the Due's guns. */
export const HARM_MOST = statScale({ harm: STAR_BOUNDS.harm?.[1] ?? 0 }, 'harm') * DUE_GUNS_MOST;
export const HARM_LEAST = statScale({ harm: STAR_BOUNDS.harm?.[0] ?? 0 }, 'harm');

/** A fight's row: her seed, her class's place in SHIP_CLASSES, her hull, canvas and men, her state, the map pixel she
 *  was met at, her casks hauled (a bit each), her waters (0 the coast's, 1 the deep's, 2 on a band of the Eltheric
 *  Ocean), the fires set in her and her meeting's number. @typedef {[number, number, number, number, number, number, number, number, number, number, number, number]} FightRow */
/** A battery's clock: its side, when it is loaded (ms), its volley and the balls of it struck. @typedef {[number, number, number, number]} GunRow */
/** A legend's end: her place in LEGENDS and the judge's day it came. @typedef {[number, number]} LegendRow */

const DONE = Object.freeze({ ok: true, text: '' });
const refused = () => ({ ok: false, text: t('realm.act.refused', 'The realm refused this change. Try again later.') });
const noFight = () => ({ ok: false, text: t('sea.fight.none', 'The realm saw no such fight.') });
const notHeld = () => ({ ok: false, text: t('sea.fight.unrecorded', 'The realm holds no record of this ship, so her shots do not count.') });
const tooFar = () => ({ ok: false, text: t('sea.fight.far', 'The realm does not see you near that ship.') });
const unloaded = () => ({ ok: false, text: t('sea.fight.reload', 'Your guns are not loaded yet.') });
const noPrize = () => ({ ok: false, text: t('sea.prize.none', 'The realm saw no such prize.') });

/** The record's fights, gun clocks and legends' ends, fresh. @param {any} entity @returns {{ f: FightRow[], g: GunRow[], l: LegendRow[] }} */
export function seaFightsOf(entity) {
  const v = entity?.seaFights;
  const f = Array.isArray(v?.f) ? v.f.map((/** @type {FightRow} */ r) => /** @type {FightRow} */ ([...r])) : [];
  const g = Array.isArray(v?.g) ? v.g.map((/** @type {GunRow} */ r) => /** @type {GunRow} */ ([...r])) : [];
  const l = Array.isArray(v?.l) ? v.l.map((/** @type {LegendRow} */ r) => /** @type {LegendRow} */ ([...r])) : [];
  return { f, g, l };
}
/** The record's fights written back, its legends' ends kept where any are. @param {any} entity @param {{ f: FightRow[], g: GunRow[], l: LegendRow[] }} v */
const kept = (entity, { f, g, l }) => {
  const { l: _was, ...rest } = entity.seaFights ?? {};
  entity.seaFights = { ...rest, f, g, ...(l.length ? { l } : {}) };
};
/** The judge's day, as the world's turns. */
const today = () => Math.floor(sharedClassicMinutes(Date.now()) / 1440);
/** Whether the legend of class `cls` sails by the record: not ended by its count these LEGEND_RISE_DAYS. @param {any} cls @param {LegendRow[]} l */
const legendRisen = (cls, l) => legendSails(l.find((r) => r[0] === LEGENDS.indexOf(/** @type {any} */ (legendOfClass(cls.id))))?.[1] ?? NaN, today());
/** The record's row of the ship of seed `s`, or null. @param {any} entity @param {unknown} s */
export const fightRowOf = (entity, s) => seaFightsOf(entity).f.find((r) => r[0] === s) ?? null;

/** Whether the act's seat sails by map pixel `x`, `y`: a world cell or a town about it, or no seat (the page's own run). @param {any} a @param {number} x @param {number} y */
function seatedNear(a, x, y) {
  const place = actPlaceOf(a);
  if (place === null) return true;
  return !!place && (place.kind === 'world' || place.kind === 'town') && seatNear(place, { x, y });
}
/**
 * Whether the sea sends a ship of class `cls` at pixel `x`, `y` in waters `w`, as the director draws her: a pirate at
 * the level, the deep's DEEP_LEVEL above it and a band's own; a lawful ship as a lane's packet or a quay's ship, at
 * LANE_LEVEL for every captain; a bounty's quarry to the captain holding it; a legend in her haunt.
 * @param {any} entity @param {any} cls @param {number} level @param {number} x @param {number} y @param {number} w
 */
function watersAllow(entity, cls, level, x, y, w) {
  const ether = inEther(x, y);
  const band = ether ? etherBandAt(x) : null;
  if (ether ? w !== 2 + BANDS.indexOf(/** @type {any} */ (band)) : w > 1) return false;
  if (cls.fisher || (cls.legend && !ether)) return false;
  if (cls.legend) return hauntHolds(cls, x, y);
  if (cls.minLevel <= level + (w === 1 ? DEEP_LEVEL : 0) + (band?.level ?? 0)) return true;
  if (cls.faction !== 'pirate') return cls.minLevel <= LANE_LEVEL;
  const c = SHIP_CLASSES.indexOf(cls);
  return seaTasksOf(entity).some((r) => r[5] === TASK_STATE.open && TASK_KINDS[r[1]] === 'bounty' && r[11] === c);
}
/** Whether map pixel `x`, `y` lies in the haunt of the legend of class `cls` (etherShips.js legendAt). @param {any} cls @param {number} x @param {number} y */
function hauntHolds(cls, x, y) {
  const legend = legendOfClass(cls.id);
  const h = legend ? hauntOf(legend) : null;
  return !!h && Math.max(Math.abs(h.px - x), Math.abs(h.py - y)) <= HAUNT_PX;
}
/** The tier a row's hold and casks are rolled richer by: the deep's, or her band's. @param {FightRow} r @param {boolean} cask */
const watersTier = (r, cask) => (r[9] === 0 ? 0 : cask || r[9] === 1 ? DEEP_TIER : (BANDS[r[9] - 2]?.tier ?? 0));

/** `rows` with `row` added: past SEA_FIGHTS_MOST a finished fight's row goes first, the oldest of them. @param {FightRow[]} rows @param {FightRow} row */
function fightsWith(rows, row) {
  const out = [...rows, row];
  while (out.length > SEA_FIGHTS_MOST) {
    const i = out.findIndex((r) => r[5] === FIGHT_STATE.taken || r[5] === FIGHT_STATE.sunk);
    out.splice(i >= 0 ? i : 0, 1);
  }
  return out;
}

/**
 * A ship of the sea met: seed `s` of class `c` at map pixel `x`, `y`. Her numbers are her class's whole. Her waters are
 * the map's where the judge reads it, the sea's and its depth there, `w` the page's only on its own run. Met again,
 * she is as the record holds her.
 * @param {any} entity @param {any} a
 */
function seaMeet(entity, a) {
  const cls = SHIP_CLASSES[a.c];
  if (!cls) return noFight();
  if (!seatedNear(a, a.x, a.y)) return tooFar();
  const level = Math.max(1, Math.floor(Number(entity.level) || 1));
  const waters = seaWatersAt(a.x, a.y);
  if (waters && !waters.sea) return noFight();
  const w = waters ? waters.w : a.w;
  if (!watersAllow(entity, cls, level, a.x, a.y, w)) return noFight();
  const { f, g, l } = seaFightsOf(entity);
  if (f.some((r) => r[0] === a.s >>> 0)) return DONE;
  if (cls.legend && !legendRisen(cls, l)) return noFight();
  const n = (Math.max(0, Math.floor(Number(entity.seaFights?.n) || 0)) + 1) >>> 0;
  kept(entity, { f: fightsWith(f, [a.s >>> 0, a.c, cls.hullHp, cls.sailHp, cls.crew, FIGHT_STATE.afloat, a.x, a.y, 0, w, 0, n]), g, l });
  entity.seaFights.n = n;
  return DONE;
}

/** The harm a fire set in her does over its life, laid at once: `{ hull, sail, crew }`. @param {string | boolean} kind @param {() => number} roll */
function fireHarm(kind, roll) {
  const f = fireOf(kind);
  return { hull: f.hp * f.t, sail: FIRE_SAIL * f.t, crew: Math.floor(f.t / FIRE_CREW_S / SHIP_TOUGHNESS + roll()) };
}

/**
 * Balls of a volley struck her: seed `s`, fired by ship `u` of the record from side `d` loaded with `l`, volley `v`,
 * each ball's zone in `z`; `p` the page's harm, grape, chain and heated stars. A volley's first ball waits on the
 * battery's reload at the men the record holds aboard, the quickest a crew's spirits and stars make it; its balls are
 * no more than her guns there. A barrel's blast is its stern's one ball.
 * @param {any} entity @param {any} a
 */
function seaShot(entity, a) {
  if (!sessionSeed(a?.r)) return refused();
  const { f, g, l } = seaFightsOf(entity);
  const row = f.find((r) => r[0] === a.s >>> 0);
  if (!row || row[5] > FIGHT_STATE.struck) return noFight();
  if (!seatedNear(a, row[6], row[7])) return tooFar();
  const ship = yardShipOf(entity, a.u);
  if (!ship) return notHeld();
  const side = FIGHT_SIDES[a.d];
  const bat = batteryOf(ship.h, side);
  if (!bat || a.z.length > bat.muzzles.length) return noFight();
  const barrel = bat.gun === 'barrel';
  const load = barrel ? null : loadOf(bat.gun, SHOT_ORDER[a.l]);
  const now = Date.now();
  let clock = g.find((c) => c[0] === a.d);
  if (clock && clock[2] === a.v >>> 0) {
    if (clock[3] + a.z.length > bat.muzzles.length) return unloaded();
    clock[3] += a.z.length;
  } else {
    if (clock && now < clock[1] - RELOAD_SLACK_MS) return unloaded();
    const crew = hullCrew(ship.h);
    const reload = reloadSeconds(bat.gun, crew > 0 ? yardCrewOf(ship) / crew : 1, crew > 0, load) * (barrel ? 1 : RELOAD_LEAST);
    const ready = Math.max(clock?.[1] ?? 0, now - RELOAD_SLACK_MS) + Math.round(reload * 1000);
    if (!clock) g.push((clock = [a.d, 0, 0, 0]));
    clock[1] = ready;
    clock[2] = a.v >>> 0;
    clock[3] = a.z.length;
  }
  const roll = seededRolls(`craft:seaShot:${a.r}`);
  const stats = { grape: starHeld('grape', a.p[1]), chain: starHeld('chain', a.p[2]), heated: starHeld('heated', a.p[3]) };
  const gun = barrel ? GUNS.barrel : captainShot(bat.gun, shotGun(bat.gun, GUNS[bat.gun], load), load, stats);
  const k = barrel ? 1 : refitOf(yardRecOf(ship)).guns * Math.min(HARM_MOST, Math.max(HARM_LEAST, Number(a.p[0]) || 1));
  const weight = barrel ? 1 : playerBatteryWeight(ship.h, side);
  let hull = 0, sail = 0, men = 0;
  for (const zi of a.z) {
    const zone = barrel ? 'hull' : FIGHT_ZONES[zi];
    const hurt = shotDamage(gun, zone, { roll: roll(), weight });
    hull += Math.round(hurt.hull * k);
    sail += Math.round(hurt.sail * k);
    men += hurt.crew;
    const fire = barrel ? 'barrel' : (zone === 'hull' || (zone === 'rig' && shotRigFire(load))) && roll() < shotFireChance(load, FIRE_CHANCE, gun.fireK);
    if (fire) {
      const burn = fireHarm(fire, roll);
      hull += Math.round(burn.hull);
      sail += Math.round(burn.sail);
      men += burn.crew;
      row[10] += 1;
    }
  }
  const cls = SHIP_CLASSES[row[1]];
  row[2] = Math.max(0, row[2] - hull);
  row[3] = Math.max(0, row[3] - sail);
  row[4] = Math.max(0, row[4] - men);
  if (row[2] <= 0) row[5] = FIGHT_STATE.sunk;
  else if (row[5] === FIGHT_STATE.afloat && (row[2] <= cls.hullHp * STRUCK_AT || (cls.crew > 0 && row[4] <= 0))) row[5] = FIGHT_STATE.struck;
  if (row[5] === FIGHT_STATE.sunk) legendEnded(entity, cls, l, roll);
  kept(entity, { f, g, l });
  if (row[5] === FIGHT_STATE.sunk) seaTaskEnded(entity, row);
  return DONE;
}

/** A legend ended by the record's count, the first time since the aether raised her: her end kept, her purse paid
 *  and her piece of the Tidemail rolled on the home's seed (navalSeaSet.js legendTidemail) into the pack.
 *  @param {any} entity @param {any} cls @param {LegendRow[]} l @param {() => number} roll */
function legendEnded(entity, cls, l, roll) {
  const legend = cls.legend ? legendOfClass(cls.id) : null;
  if (!legend || !legendRisen(cls, l)) return;
  const at = LEGENDS.indexOf(legend);
  const row = l.find((r) => r[0] === at);
  if (row) row[1] = today();
  else l.push([at, today()]);
  addGold(entity, legend.purse);
  const piece = rollElthericPiece(roll, elthericChance('legend', legend.band));
  if (piece) addItem(entity.items, piece);
}

/** The lots `keys` rolled for the character on the home's seed: their coin into the purse, their pieces into the pack,
 *  a lawful ship's this side of the Veil marked as her owner's. @param {any} entity @param {FightRow} row @param {[string, number][]} lots @param {string} name */
function lotsPaid(entity, row, lots, name) {
  const cls = SHIP_CLASSES[row[1]];
  const level = Math.max(1, Math.floor(Number(entity.level) || 1));
  const rolls = seededRolls(name);
  const who = { level, gender: entity.gender, luck: liveStat(entity, 'luck'), rolls };
  const stolen = row[9] < 2 && !!NAVAL_FACTIONS[cls.faction]?.lawful;
  let gold = 0;
  for (const [key, tier] of lots)
    for (const it of holdLots(key, tier, who)) {
      if (isGoldPieces(it)) gold += Math.max(0, Math.floor(Number(it.stackCount) || 0));
      else addItem(entity.items, stolen ? markStolen([it])[0] : it);
    }
  addGold(entity, gold);
}

/** A ship struck by the record's count taken, once: her hold rolled into the pack. @param {any} entity @param {any} a */
function seaTake(entity, a) {
  if (!sessionSeed(a?.r)) return refused();
  const { f, g, l } = seaFightsOf(entity);
  const row = f.find((r) => r[0] === a.s >>> 0);
  if (!row || row[5] !== FIGHT_STATE.struck) return noPrize();
  if (!seatedNear(a, row[6], row[7])) return tooFar();
  row[5] = FIGHT_STATE.taken;
  const cls = SHIP_CLASSES[row[1]];
  legendEnded(entity, cls, l, seededRolls(`craft:seaTake:legend:${a.r}`));
  kept(entity, { f, g, l });
  seaTaskEnded(entity, row);
  const keys = holdKeys(cls, row[0]);
  const boxes = strongboxesOf(cls);
  lotsPaid(entity, row, keys.map((key, i) => [key, holdTier(cls, i >= keys.length - boxes) + watersTier(row, false)]), `craft:seaTake:${a.r}`);
  return DONE;
}

/**
 * A ship taken by the record's count claimed, once: she joins the record's ships as number `u`, the page's deed's,
 * on her prize deed's value (navalPlunder.js prizeDeedValue) with no men aboard, as the page's claim lays her.
 * @param {any} entity @param {any} a
 */
function seaClaim(entity, a) {
  const { f, g, l } = seaFightsOf(entity);
  const row = f.find((r) => r[0] === a.s >>> 0);
  if (!row || row[5] !== FIGHT_STATE.taken || row[8] & FIGHT_CLAIMED) return noPrize();
  if (!seatedNear(a, row[6], row[7])) return tooFar();
  const h = SHIP_CLASSES[row[1]].hull;
  const book = yardShipsOf(entity);
  if (!(h >= 1 && h <= 4) || book.some((s) => s.u === a.u) || book.length >= YARD_SHIPS_MOST) return refused();
  row[8] |= FIGHT_CLAIMED;
  kept(entity, { f, g, l });
  entity.yardShips = [...book, { u: a.u, h, v: prizeDeedValue(h), c: 0 }];
  return DONE;
}

/** Cask `n` of a ship the record's count sank hauled, once: its lot rolled into the pack. @param {any} entity @param {any} a */
function seaCask(entity, a) {
  if (!sessionSeed(a?.r)) return refused();
  const { f, g, l } = seaFightsOf(entity);
  const row = f.find((r) => r[0] === a.s >>> 0);
  if (!row || row[5] !== FIGHT_STATE.sunk) return noPrize();
  const cls = SHIP_CLASSES[row[1]];
  const keys = flotsamKeys(cls, row[0]);
  if (a.n >= keys.length || row[8] & (1 << a.n)) return noPrize();
  if (!seatedNear(a, row[6], row[7])) return tooFar();
  row[8] |= 1 << a.n;
  kept(entity, { f, g, l });
  lotsPaid(entity, row, [[keys[a.n], holdTier(cls) + watersTier(row, true)]], `craft:seaCask:${a.r}`);
  return DONE;
}

/** The sea fight's rules (seaActs.js SEA_RULES). */
export const SEA_FIGHT_RULES = Object.freeze({ seaMeet, seaShot, seaTake, seaCask, seaClaim });
