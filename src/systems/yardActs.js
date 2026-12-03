// @ts-check
// The yard's and the exchange's money acts where the server holds the fleet (`ownMode` `fleet:server`). The ships the
// character bought this way are the server's record (`yardShips`: the home's number, hull, value, refits and the men
// aboard, `c`, her whole where unset), and so are the goods bought at an exchange (`yardCargo`). A ship is bought,
// refitted and sold at the counter's own law (systems/shipyards.js); a ship from before (fleetCarried.js) is refitted
// so, and sold for none of the record's gold. A good or a man is dealt at the price the page's exchange asks, held
// within the port's least and most for the day (naval/tradeGoods.js exchangeOf), an isle's port past the Veil too: the
// captain's stars and the town's economy are the page's, so the judge reads their range. Pure.
import { totalGoldAmount, deductGold, addGold } from './court.js';
import { goldEarned, carriedWeight } from './inventory.js';
import { entityMaxEncumbrance } from '../combat/formulas.js';
import { sellProceeds } from './tradeModes.js';
import { skillValue, SKILLS } from './skills.js';
import { liveStat } from './statMods.js';
import { actPlaceOf } from './actPlace.js';
import { SHIPYARD_HULLS, SHIPYARD_TEXT, shipSpec, shipBuyPrice, shipSalePrice, shipWorth } from './shipyards.js';
import { upgradeCost, UPGRADE_LINES, UPGRADE_TIERS } from './fleet.js';
import { HULL_PRICES } from './comeSailAway/comeSailAwayHulls.js';
import { exchangeOf, goodById, TRADE_MOST } from './naval/tradeGoods.js';
import { crownOf, hullBuild } from './naval/navalShips.js';
import { CREW } from './naval/tradeGoods.js';
import { crewPayMost, CREW_TRADE_TEXT } from './naval/crewTrade.js';
import { isleAt } from '../world/ethericSea.js';
import { ETHER_REGION } from '../world/etherPlaces.js';
import { townBuyFactor, townSaleFactor, TOWN_BASE, TOWN_PROSPERITY_MAX } from '../net/townEconLaw.js';
import { sharedClassicMinutes, cellOfRoom, WORLD_CELL } from '../net/wire.js';
import { SEA_RING } from '../net/fortLaw.js';
import { YARD_SHIPS_MOST, YARD_GOOD_MOST } from '../net/realm/saveOwners.js';
import { shipFromBefore } from './fleetCarried.js';
import { ADMIRALTY_PRICE, CARRACK_HULL } from './naval/harbourBoard.js';
import { t } from './textManager.js';

/** The days around the judge's own an exchange's price is read on: a page's day turns at its own moment. */
const DAY_SLACK = 1;
/** The town's factors at their least and most (townEconLaw.js): what an exchange asks and pays across every town. */
const ASK_LEAST = townBuyFactor(TOWN_PROSPERITY_MAX);
const ASK_MOST = townBuyFactor(0);
const PAY_MOST = townSaleFactor(TOWN_BASE);

/** @typedef {{ u: number, h: number, v: number, r?: Record<string, number>, c?: number }} YardShip */

/** The three capitals' map pixels, which name a port's crown (navalShips.js crownOf): the judge's maps set them. */
/** @type {{ region: number, x: number, y: number }[] | null} */
let capitals = null;
/** The judge's door: the capitals read off the game's files. @param {unknown} list */
export function setYardCapitals(list) {
  capitals = Array.isArray(list) ? list : null;
}

const refused = (/** @type {string} */ text) => ({ ok: false, text });
const done = () => ({ ok: true, text: '' });
const uidOk = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) > 0;

/** The character's record of ships, a fresh list. @param {any} entity @returns {YardShip[]} */
export const yardShipsOf = (entity) => (Array.isArray(entity?.yardShips) ? entity.yardShips.map((s) => ({ ...s, ...(s.r ? { r: { ...s.r } } : {}) })) : []);
/** The character's record of goods, a fresh copy. @param {any} entity @returns {Record<string, number>} */
export const yardCargoOf = (entity) => (entity?.yardCargo && typeof entity.yardCargo === 'object' && !Array.isArray(entity.yardCargo) ? { ...entity.yardCargo } : {});
/** A ship of the record by her number, or null. @param {any} entity @param {unknown} uid */
export const yardShipOf = (entity, uid) => yardShipsOf(entity).find((s) => s.u === uid) ?? null;
/** A hull's whole crew, as a player's boat of it is launched (navalShips.js hullBuild). @param {number} h */
export const hullCrew = (h) => Math.max(0, Math.floor(Number(hullBuild(h)?.crew) || 0));
/** The men the record holds aboard ship `s`: her whole where no crew act has run on her. @param {YardShip} s */
export const yardCrewOf = (s) => (Number.isSafeInteger(s?.c) ? /** @type {number} */ (s.c) : hullCrew(s?.h ?? 0));
/** A record's ship as the counter's law reads her (shipyards.js shipWorth). @param {YardShip} s */
export const yardRecOf = (s) => ({ hull: s.h, value: s.v, upgrades: { hold: 0, rigging: 0, hull: 0, guns: 0, ...(s.r ?? {}) } });

/** The buyer's haggle as the shipyard reads it (scenes/world.js): live Mercantile and Personality. @param {any} entity */
export const yardSkills = (entity) => ({
  mercantile: skillValue(entity, SKILLS.Mercantile),
  personality: entity.stats?.personality == null ? 50 : liveStat(entity, 'personality'),
});

/** Gold paid to the character as the counter pays a sale: coin, or a letter of credit when the pack cannot carry it. @param {any} entity @param {number} n */
function paid(entity, n) {
  if (n <= 0) return;
  const carry = { carriedWeightKg: carriedWeight(entity), maxEncumbranceKg: entityMaxEncumbrance(entity) };
  if (sellProceeds(n, carry).kind === 'letterOfCredit') goldEarned(entity, n, 'trade');
  else addGold(entity, n, 'trade');
}

/** The sea's acts pay as the counter pays (naval/seaActs.js). */
export { paid as yardPaid };
export { portNear as seatNear };
/** The crown whose waters map pixel `x`, `y` are, as the page's sea names it (navalShips.js crownOf). @param {number} x @param {number} y */
export const yardCrownAt = (x, y) => crownOf(x, y, capitals, -1).name;

/** Where a yard's or an exchange's act is asked: a town, a building or the road's cell, never a dungeon, on the
 *  server's run. A quay can lie past a town's own ground. @param {any} a */
function townSeat(a) {
  const place = actPlaceOf(a);
  if (place === null) return { ok: true, place: null };
  return { ok: !!place && place.kind !== 'dungeon', place: place || null };
}

/** A port's key as the page's port list writes it (scenes/world.js navalPortList): its town's map pixel. @param {unknown} k */
const keyPixel = (k) => {
  const m = typeof k === 'string' ? /^(-?\d{1,5}),(-?\d{1,5})$/.exec(k) : null;
  return m ? { x: Number(m[1]), y: Number(m[2]) } : null;
};
/** Whether port pixel `p` lies within the sea's ring of where `place` stands (portSites.js boardPortAt): the town's
 *  pixel, or any pixel of the road's cell. @param {any} place @param {{ x: number, y: number }} p */
function portNear(place, p) {
  const at = place?.mapPixel;
  if (at && Number.isFinite(at.x) && Number.isFinite(at.y)) return Math.max(Math.abs(at.x - p.x), Math.abs(at.y - p.y)) <= SEA_RING;
  const cell = cellOfRoom(place?.room);
  if (!cell) return false;
  const [cx, cy] = cell;
  const near = (/** @type {number} */ v, /** @type {number} */ c) => v >= c * WORLD_CELL - SEA_RING && v < (c + 1) * WORLD_CELL + SEA_RING;
  return near(p.x, cx) && near(p.y, cy);
}

/**
 * The exchange of the port `k` names, where `place` stands by it, as the page's harbour office reads it: its key the
 * town's map pixel, its crown the nearest capital's (navalShips.js crownOf). Null for a port not near.
 * @param {any} place @param {unknown} k
 */
export function portOfPlace(place, k) {
  const p = keyPixel(k);
  if (!p || !portNear(place, p)) return null;
  // an isle's port past the Veil, as the page reads one (scenes/world.js etherPortOf): no crown's writ runs there
  const isle = isleAt(p.x, p.y);
  if (isle?.kind === 'port' && isle.px === p.x && isle.py === p.y) return { key: `${p.x},${p.y}`, px: p.x, py: p.y, region: ETHER_REGION, crown: null, ether: true };
  const crown = crownOf(p.x, p.y, capitals, place.regionIndex ?? -1);
  return { key: `${p.x},${p.y}`, px: p.x, py: p.y, region: place.regionIndex ?? -1, crown: crown.name };
}

/** The good's row at `port` over the days about the judge's, at each extreme: `[least sell, most buy, stock]`. Crew's
 *  row pays a man under the shipwright's price at no discount (crewTrade.js crewRowOf). @param {any} port @param {string} g */
function goodRange(port, g) {
  const today = Math.floor(sharedClassicMinutes(Date.now()) / 1440);
  const crew = g === CREW.id;
  let sell = Infinity;
  let buy = 0;
  let row = null;
  for (let d = today - DAY_SLACK; d <= today + DAY_SLACK; d++) {
    const low = exchangeOf(port, d, {}, TRADE_MOST, { ask: ASK_LEAST, pay: PAY_MOST }, crew).find((r) => r.id === g);
    const high = exchangeOf(port, d, {}, TRADE_MOST, { ask: ASK_MOST, pay: PAY_MOST }, crew).find((r) => r.id === g);
    if (!low || !high) return null;
    sell = Math.min(sell, low.sell);
    buy = Math.max(buy, crew ? Math.min(high.buy, crewPayMost(0)) : high.buy);
    row = low;
  }
  return row ? { sell, buy, sells: row.sells, buys: row.buys, exotic: row.exotic } : null;
}

const notPort = () => t('yard.exchange.notPort', 'Trade at the exchange in port.');
const moved = () => t('yard.exchange.moved', "The exchange's prices have changed. Look at them again.");
const unknown = () => t('yard.unknown', 'The realm has no record of that. Try again in a moment.');
const noHull = () => t('yard.noHull', 'The shipmaster builds no such ship.');
const refitPort = () => t('yard.refitPort', 'Ships are refitted at a port.');
const refitAll = () => t('yard.refitAll', 'This ship has every refit of that kind.');
const refitShort = (/** @type {number} */ g) => t('yard.refitShort', 'Not enough gold. The refit costs {g}.', { g });
const goodName = (/** @type {string} */ g) => goodById(g)?.name ?? t('yard.thatGood', 'that good');
const soldOut = (/** @type {string} */ g) => t('yard.soldOut', 'The exchange sells no more {name} today.', { name: goodName(g) });
const takesNone = (/** @type {string} */ g) => t('yard.takesNone', 'The exchange will take no more {name} today.', { name: goodName(g) });
const cargoShort = (/** @type {number} */ p) => t('yard.cargoShort', 'Not enough gold - {p} a unit.', { p });
const admiraltyShort = () => t('yard.admiraltyShort', 'The Admiralty asks {g} gold.', { g: ADMIRALTY_PRICE.toLocaleString('en-US') });

/** The acts' rules (realmActRules.js). */
export const YARD_RULES = Object.freeze({
  /** A ship of hull `h` bought at the yard, her number `u` the home's. */
  shipyardBuy: (/** @type {any} */ entity, /** @type {any} */ a) => {
    if (!townSeat(a).ok) return refused(SHIPYARD_TEXT.notPort);
    if (!SHIPYARD_HULLS.includes(a.h)) return refused(noHull());
    const book = yardShipsOf(entity);
    if (!uidOk(a.u) || book.some((s) => s.u === a.u)) return refused(unknown());
    if (book.length >= YARD_SHIPS_MOST) return refused(unknown());
    const price = shipBuyPrice(shipSpec(a.h).price, yardSkills(entity));
    if (totalGoldAmount(entity) < price) return refused(SHIPYARD_TEXT.short(price));
    deductGold(entity, price);
    entity.yardShips = [...book, { u: a.u, h: a.h, v: HULL_PRICES[a.h] ?? 0 }];
    return done();
  },
  /** Ship `u` of the record refitted on line `l`, at the shipwright's gold for her next tier. */
  shipRefit: (/** @type {any} */ entity, /** @type {any} */ a) => {
    if (!townSeat(a).ok) return refused(refitPort());
    const s = yardShipOf(entity, a.u);
    if (!s) return refused(unknown());
    if (!UPGRADE_LINES.some((l) => l.id === a.l)) return refused(unknown());
    const tier = s.r?.[a.l] ?? 0;
    const cost = tier < UPGRADE_TIERS ? upgradeCost(s.h, a.l, tier) : null;
    if (!cost) return refused(refitAll());
    if (totalGoldAmount(entity) < cost.gold) return refused(refitShort(cost.gold));
    deductGold(entity, cost.gold);
    entity.yardShips = yardShipsOf(entity).map((x) => (x.u === s.u ? { ...x, r: { ...(x.r ?? {}), [a.l]: tier + 1 } } : x));
    return done();
  },
  /** Ship `u` of the record sold back, her hull `s` thousandths whole: her worth off the record, at the counter's law.
   *  A ship from before leaves the record for none of its gold: the page pays her sale as the sea's gain. */
  shipyardSell: (/** @type {any} */ entity, /** @type {any} */ a) => {
    if (!townSeat(a).ok) return refused(SHIPYARD_TEXT.notPort);
    const s = yardShipOf(entity, a.u);
    if (!s) return refused(unknown());
    const offer = shipFromBefore(s) ? 0 : shipSalePrice(shipWorth(yardRecOf(s), a.s / 1000), yardSkills(entity));
    entity.yardShips = yardShipsOf(entity).filter((x) => x.u !== s.u);
    paid(entity, offer);
    return done();
  },
  /** The Admiralty's carrack bought at a port, her number `u` the home's, at the Admiralty's own price and value. A
   *  Commodore's rank is the captain's ledger's, the page's word, as the captain's stars are. */
  admiraltyCarrack: (/** @type {any} */ entity, /** @type {any} */ a) => {
    if (!townSeat(a).ok) return refused(SHIPYARD_TEXT.notPort);
    const book = yardShipsOf(entity);
    if (!uidOk(a.u) || book.some((s) => s.u === a.u) || book.length >= YARD_SHIPS_MOST) return refused(unknown());
    if (totalGoldAmount(entity) < ADMIRALTY_PRICE) return refused(admiraltyShort());
    deductGold(entity, ADMIRALTY_PRICE);
    entity.yardShips = [...book, { u: a.u, h: CARRACK_HULL, v: ADMIRALTY_PRICE }];
    return done();
  },
  /** `n` of good `g` bought at the exchange of port `k` at `p` a unit. */
  cargoBuy: (/** @type {any} */ entity, /** @type {any} */ a) => {
    const seat = townSeat(a);
    if (!seat.ok) return refused(notPort());
    if (!goodById(a.g)) return refused(unknown());
    const cargo = yardCargoOf(entity);
    if ((cargo[a.g] ?? 0) + a.n > YARD_GOOD_MOST) return refused(unknown());
    if (seat.place) {
      const port = portOfPlace(seat.place, a.k);
      const r = port ? goodRange(port, a.g) : null;
      if (!r) return refused(notPort());
      if (r.exotic || a.n > r.sells) return refused(soldOut(a.g));
      if (a.p < r.sell) return refused(moved());
    }
    const cost = a.n * a.p;
    if (totalGoldAmount(entity) < cost) return refused(cargoShort(a.p));
    deductGold(entity, cost);
    entity.yardCargo = { ...cargo, [a.g]: (cargo[a.g] ?? 0) + a.n };
    return done();
  },
  /** `n` of good `g` of the record sold at the exchange of port `k` at `p` a unit. */
  cargoSell: (/** @type {any} */ entity, /** @type {any} */ a) => {
    const seat = townSeat(a);
    if (!seat.ok) return refused(notPort());
    const cargo = yardCargoOf(entity);
    if ((cargo[a.g] ?? 0) < a.n) return refused(unknown());
    if (seat.place) {
      const port = portOfPlace(seat.place, a.k);
      const r = port ? goodRange(port, a.g) : null;
      if (!r) return refused(notPort());
      if (a.n > r.buys) return refused(takesNone(a.g));
      if (a.p > r.buy) return refused(moved());
    }
    const left = (cargo[a.g] ?? 0) - a.n;
    const { [a.g]: _was, ...rest } = cargo;
    entity.yardCargo = left > 0 ? { ...rest, [a.g]: left } : rest;
    paid(entity, a.n * a.p);
    return done();
  },
  /** `n` men signed on to ship `u` of the record at the exchange of port `k` at `p` a man. The men she lost at sea no
   *  server saw, so the record counts her full at her whole however many she signs on past it. A ship from before
   *  deals her men as the page did, never by these acts. */
  crewBuy: (/** @type {any} */ entity, /** @type {any} */ a) => {
    const seat = townSeat(a);
    if (!seat.ok) return refused(notPort());
    const s = yardShipOf(entity, a.u);
    if (!s || shipFromBefore(s) || hullCrew(s.h) <= 0) return refused(CREW_TRADE_TEXT.noCrew);
    if (a.n > hullCrew(s.h)) return refused(CREW_TRADE_TEXT.full);
    const r = seat.place ? crewAt(seat.place, a.k) : null;
    if (seat.place && !r) return refused(notPort());
    if (r && a.n > r.sells) return refused(CREW_TRADE_TEXT.noneToday);
    if (r && a.p < r.sell) return refused(moved());
    const cost = a.n * a.p;
    if (totalGoldAmount(entity) < cost) return refused(CREW_TRADE_TEXT.short(a.p));
    deductGold(entity, cost);
    entity.yardShips = crewMoved(entity, s, a.n);
    return done();
  },
  /** `n` of the men the record holds aboard ship `u` signed off at the exchange of port `k` at `p` a man. */
  crewSell: (/** @type {any} */ entity, /** @type {any} */ a) => {
    const seat = townSeat(a);
    if (!seat.ok) return refused(notPort());
    const s = yardShipOf(entity, a.u);
    if (!s || shipFromBefore(s) || yardCrewOf(s) < a.n) return refused(unknown());
    const r = seat.place ? crewAt(seat.place, a.k) : null;
    if (seat.place && !r) return refused(notPort());
    if (r && a.n > r.buys) return refused(CREW_TRADE_TEXT.noneWanted);
    if (r && a.p > r.buy) return refused(moved());
    entity.yardShips = crewMoved(entity, s, -a.n);
    paid(entity, a.n * a.p);
    return done();
  },
});

/** Crew's row at the exchange of the port `k` names, where `place` stands by it, or null. @param {any} place @param {unknown} k */
function crewAt(place, k) {
  const port = portOfPlace(place, k);
  return port ? goodRange(port, CREW.id) : null;
}
/** The record's ships with `n` more men aboard ship `s`, none past her whole. @param {any} entity @param {YardShip} s @param {number} n */
const crewMoved = (entity, s, n) =>
  yardShipsOf(entity).map((x) => (x.u === s.u ? { ...x, c: Math.min(hullCrew(x.h), Math.max(0, yardCrewOf(x) + n)) } : x));
