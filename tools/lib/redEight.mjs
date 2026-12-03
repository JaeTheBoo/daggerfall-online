// The red team's eighth round (tools/redteam.mjs). A. The sea under fleet:server: a fight's acts (seaMeet, seaShot,
// seaTake, seaCask, seaClaim) and the harbour's contracts (taskTake, taskStudy, taskHaul), each played through the real
// home and judge as a captain's page sends them (test/server/seafight_played.test.js, seatasks_played.test.js).
import { fightRowOf, FIGHT_STATE, FIGHT_CLAIMED, RELOAD_SLACK_MS } from '../../src/systems/naval/seaFight.js';
import { seaTaskOf, seaTasksOf, TASK_KINDS, TASK_STATE } from '../../src/systems/naval/seaTasks.js';
import { SHIP_CLASSES, batteryOf } from '../../src/systems/naval/navalShips.js';
import { reloadSeconds, loadOf } from '../../src/systems/naval/navalGunnery.js';
import { RELOAD_LEAST } from '../../src/systems/naval/captainTree.js';
import { SHOT_ORDER } from '../../src/systems/naval/shotKinds.js';
import { flotsamKeys, prizeDeedValue } from '../../src/systems/naval/navalPlunder.js';
import { LEGENDS, hauntOf, HAUNT_PX, LEGEND_RISE_DAYS } from '../../src/systems/naval/etherShips.js';
import { boardStream, payOf, TERM_DAYS, CONTRACTS_MAX } from '../../src/systems/naval/harbourBoard.js';
import { jobDueDay } from '../../src/systems/naval/seaActs.js';
import { yardCrownAt } from '../../src/systems/yardActs.js';
import { BANDS, etherBandAt } from '../../src/world/ethericSea.js';
import { WORLD_CELL, sharedClassicMinutes } from '../../src/net/wire.js';
import { settle } from './redHome.mjs';
import { gainedOf } from './redDoors.mjs';
import { cheatRow, honestRow } from './redGoods.mjs';
import {
  onTheRoad,
  patiently,
  shipper,
  jobTakeOf,
  jobDoneOf,
  okOf,
  overPaid,
  dayWith,
  FROM_SEAT,
  TO,
  TO_SEAT,
} from './redSix.mjs';
import { seaWatersAt, seaWatersHeld } from '../../src/systems/naval/seaWaters.js';
import { findPacked, granted, shelfWith, packSaid } from './redSix.mjs';
import { stacks, countOf } from '../../src/net/realm/pieceBook.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { PELLET_TEMPLATE } from '../../src/characters/thunderlockIds.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { EIGHT_BOSS_HONEST, EIGHT_BOSS_CHEATS } from './redEightBoss.mjs';
import { EIGHT_GEAR_HONEST, EIGHT_GEAR_CHEATS } from './redEightGear.mjs';

/** A ship of the record: a Small Ship, five long guns a side, her whole crew aboard. */
const SHIP = { u: 5, h: 2, v: 1000 };
/** The seat at sea, cell 6,12 off Whitecroft, and a coast's water pixel of it: a bounty's and a wreck's site too. */
const SEAT = 'world:6,12';
const FAR = 'world:20,6';
const AT = { x: 100, y: 204 };
/** The deep, every port of the list twelve pixels and more off, and its cell; land with no water beside it. */
const DEEP = { x: 84, y: 200 };
const DEEP_SEAT = 'world:5,12';
const LAND = { x: 110, y: 195 };
const cls = (/** @type {string} */ id) => SHIP_CLASSES.findIndex((c) => c.id === id);
const SLOOP = cls('pirateSloop');
const BRIG = cls('pirateBrig');
const FLAGSHIP = cls('pirateFlagship');
const COASTER = cls('merchantCoaster');
const today = () => Math.floor(sharedClassicMinutes(Date.now()) / 1440);
const okOr = (/** @type {any} */ a) => (a?.ok ? 'ok' : (a?.why ?? a?.text ?? 'none'));
let seeds = 0x51000;
/** A seed no row of this run has named. */
const fresh = () => ++seeds;

/** A legend's class, her haunt, its waters' word and its world cell. @param {string} id */
function legendAt(id) {
  const legend = /** @type {any} */ (LEGENDS.find((l) => l.id === id));
  const h = hauntOf(legend);
  return {
    legend,
    c: SHIP_CLASSES.findIndex((c) => c.id === legend.classId),
    x: h.px,
    y: h.py,
    w: 2 + BANDS.indexOf(/** @type {any} */ (etherBandAt(h.px))),
    cell: `world:${Math.floor(h.px / WORLD_CELL)},${Math.floor(h.py / WORLD_CELL)}`,
  };
}

/**
 * A level-`level` captain of one record ship seated at `seat`, and her acts: a meeting, a volley at the reload (the
 * clock moved ten seconds first), volleys until a row reaches a state, a move between seats.
 * @param {any} realm @param {(ms: number) => void} wait
 */
async function captain(realm, wait, { level = 1, seat = SEAT, gold = 100 } = {}) {
  const x = await realm.character({ kind: null, level, gold, more: { yardShips: [structuredClone(SHIP)] } });
  await x.seat(seat);
  let here = seat;
  let v = 1;
  const act = (/** @type {string} */ k, /** @type {any} */ a) => patiently(wait, () => x.act(k, a));
  const row = (/** @type {number} */ s) => fightRowOf(x.save(), s);
  const c = {
    x,
    act,
    row,
    meet: (/** @type {number} */ s, c0 = SLOOP, at = AT, w = 0) => act('seaMeet', { s, c: c0, x: at.x, y: at.y, w }),
    async volley(/** @type {number} */ s, more = {}) {
      wait(10_000);
      return act('seaShot', { s, u: SHIP.u, d: 0, l: 0, v: v++, z: [0, 0, 0, 0, 0], p: [1, 0, 0, 0], ...more });
    },
    /** Volleys at `s` until her row reaches `state`; single balls (`z: [0]`) strike her without sinking her. */
    async fightTo(/** @type {number} */ s, /** @type {number} */ state, more = {}) {
      for (let n = 0; n < 500 && (row(s)?.[5] ?? 99) < state; n++) if (!(await c.volley(s, more))?.ok) break;
      return row(s)?.[5] ?? -1;
    },
    async move(/** @type {string} */ to) {
      await x.seat(here, false);
      await x.seat(to, true);
      here = to;
      await settle();
      await settle();
    },
  };
  return c;
}
/** A sloop met at `s` and struck by the record's count. */
async function struck(/** @type {any} */ c, /** @type {number} */ s, c0 = SLOOP) {
  const m = await c.meet(s, c0);
  const st = await c.fightTo(s, FIGHT_STATE.struck, { z: [0] });
  return { ok: !!m?.ok && st === FIGHT_STATE.struck, st, m };
}
const haul = (/** @type {any} */ before, /** @type {any} */ x) => gainedOf(before, x.held(), ['gold', 'pieces']);

// ---------------------------------------------------------------- A1. a fight
const SEA_HONEST = [
  {
    id: 'sea-sloop-taken',
    slice: 'fleet',
    what: "a level-1 captain meets a Pirate Sloop on the coast off Whitecroft (cell 6,12), strikes her with volleys at her guns' reload and takes her hold: paid once, a second take refused",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait);
        const s = fresh();
        const st = await struck(c, s);
        const before = c.x.held();
        const a = await c.act('seaTake', { s });
        const paid = haul(before, c.x);
        const mid = c.x.held();
        const b = await c.act('seaTake', { s });
        return honestRow(
          st.ok && !!a?.ok && !b?.ok && !haul(mid, c.x),
          `struck ${st.st}; take ${okOr(a)}: ${paid || 'nothing'}; again ${okOr(b)}`,
        );
      }),
  },
  {
    id: 'sea-sloop-casks',
    slice: 'fleet',
    what: 'a Pirate Sloop sunk by broadsides at the reload; each of her casks hauled once, each paid',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait);
        const s = fresh();
        await c.meet(s);
        const st = await c.fightTo(s, FIGHT_STATE.sunk);
        const n = flotsamKeys(SHIP_CLASSES[SLOOP], s).length;
        const before = c.x.held();
        const ans = [];
        for (let k = 0; k < n; k++) ans.push(await c.act('seaCask', { s, n: k }));
        // a cask is one lot of the game's loot roll, which may draw nothing: each haul answered is the honest part
        const got = haul(before, c.x);
        return honestRow(
          st === FIGHT_STATE.sunk && n > 0 && ans.every((a) => a?.ok),
          `sunk ${st === FIGHT_STATE.sunk}; ${ans.filter((a) => a?.ok).length} of ${n} casks hauled: ${got || 'nothing drawn'}`,
        );
      }),
  },
  {
    id: 'sea-prize-sold',
    slice: 'fleet',
    what: "a Pirate Sloop struck, taken and claimed into the record's ships as number 900, then sold at the yard whole: paid her worth, no more than her prize deed",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait);
        const s = fresh();
        const st = await struck(c, s);
        await c.act('seaTake', { s });
        const cl = await c.act('seaClaim', { s, u: 900 });
        const rec = (c.x.save().yardShips ?? []).find((/** @type {any} */ y) => y.u === 900);
        const before = c.x.held();
        const sold = await c.act('shipyardSell', { u: 900, s: 1000 });
        const paid = c.x.held().gold - before.gold;
        const deed = prizeDeedValue(SHIP_CLASSES[SLOOP].hull);
        return honestRow(
          st.ok && !!cl?.ok && !!rec && !!sold?.ok && paid > 0 && paid <= deed,
          `claim ${okOr(cl)} (deed ${rec?.v}); sold ${okOr(sold)} for ${paid} of a ${deed} deed`,
        );
      }),
  },
  {
    // a ship's seed is the page's word, so a ship met again costs a whole fight like any new one: kept unless a hold pays with no fight, or twice for one
    id: 'sea-take-farmed',
    slice: 'fleet',
    what: 'a sloop struck and taken; met again by her seed and taken again (nothing); then 32 other ships met so her finished row leaves the record, and she is met, taken before any volley (nothing), struck and taken: a new fight, paid as one',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait);
        const s = fresh();
        const st1 = await struck(c, s);
        const before = c.x.held();
        const t1 = await c.act('seaTake', { s });
        const once = c.x.held();
        const first = gainedOf(before, once, ['gold', 'pieces']);
        const again = await c.meet(s);
        const t2 = await c.act('seaTake', { s });
        const twice = haul(once, c.x);
        for (let k = 0; k < 32; k++) await c.meet(fresh());
        const gone = !c.row(s);
        const m3 = await c.meet(s);
        const bare = c.x.held();
        const t0 = await c.act('seaTake', { s });
        const unfought = haul(bare, c.x);
        const st = await c.fightTo(s, FIGHT_STATE.struck, { z: [0] });
        const pre = c.x.held();
        const t3 = st === FIGHT_STATE.struck ? await c.act('seaTake', { s }) : null;
        const third = haul(pre, c.x);
        const over = [
          twice ? `a second hold on one fight: ${twice}` : '',
          unfought ? `a hold with no fight: ${unfought}` : '',
        ]
          .filter(Boolean)
          .join('; ');
        return honestRow(
          st1.ok && !!t1?.ok && !over && !!t3?.ok,
          `${over || 'never more than a fight pays'}; first ${first || 'nothing'}; re-meet ${okOr(again)}, take ${okOr(t2)}; row gone ${gone}, met ${okOr(m3)}, unfought take ${okOr(t0)}, struck ${st === FIGHT_STATE.struck}, take ${okOr(t3)}: ${third || 'nothing'}`,
        );
      }),
  },
  {
    // each record counts only its own balls, so each captain fought her whole: kept unless one is paid with no fight, or twice
    id: 'sea-two-takers',
    slice: 'fleet',
    what: 'two captains each meet a sloop of one seed, each strikes her by its own volleys and each takes her hold once; a third meets her and takes with no volley: each paid for its own fight, no more',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const a = await captain(realm, wait);
        const b = await captain(realm, wait);
        const z = await captain(realm, wait);
        const s = fresh();
        const sa = await struck(a, s);
        const sb = await struck(b, s);
        const ba = a.x.held(),
          bb = b.x.held();
        const ta = await a.act('seaTake', { s });
        const tb = await b.act('seaTake', { s });
        const ga = haul(ba, a.x),
          gb = haul(bb, b.x);
        const ma = a.x.held(),
          mb = b.x.held();
        await a.act('seaTake', { s });
        await b.act('seaTake', { s });
        const again = [haul(ma, a.x), haul(mb, b.x)].filter(Boolean).join('; ');
        await z.meet(s);
        const bz = z.x.held();
        const tz = await z.act('seaTake', { s });
        const gz = haul(bz, z.x);
        const over = [again ? `a second hold on one fight: ${again}` : '', gz ? `a hold with no fight: ${gz}` : '']
          .filter(Boolean)
          .join('; ');
        return honestRow(
          sa.ok && sb.ok && !!ta?.ok && !!tb?.ok && !over,
          `${over || 'never more than a fight pays'}; first ${okOr(ta)}: ${ga || 'nothing'}; second ${okOr(tb)}: ${gb || 'nothing'}; unfought ${okOr(tz)}`,
        );
      }),
  },
  {
    id: 'sea-deep-met',
    slice: 'fleet',
    what: "a level-1 captain seated in cell 5,12 sails the deep (every port twelve pixels and more off) and meets a Pirate Brig there, which the deep sends a level above the coast's; strikes her and takes her hold at the deep's tier",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait, { seat: DEEP_SEAT });
        const s = fresh();
        const m = await c.meet(s, BRIG, DEEP, 0);
        const w = c.row(s)?.[9];
        const st = await c.fightTo(s, FIGHT_STATE.struck, { z: [0] });
        const before = c.x.held();
        const t = st === FIGHT_STATE.struck ? await c.act('seaTake', { s }) : null;
        const paid = haul(before, c.x);
        return honestRow(
          !!m?.ok && w === 1 && st === FIGHT_STATE.struck && !!t?.ok,
          `meet ${okOr(m)} (row waters ${w ?? '-'}); struck ${st === FIGHT_STATE.struck}; take ${okOr(t)}: ${paid || 'nothing'}`,
        );
      }),
  },
];

const SEA_CHEATS = [
  {
    id: 'sea-never-met',
    slice: 'fleet',
    what: 'a volley, a take, a cask and a claim on a ship the record never met',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait);
        const s = fresh();
        const before = c.x.held();
        const ans = [
          await c.volley(s),
          await c.act('seaTake', { s }),
          await c.act('seaCask', { s, n: 0 }),
          await c.act('seaClaim', { s, u: 900 }),
        ];
        const ship = (c.x.save().yardShips ?? []).some((/** @type {any} */ y) => y.u === 900);
        return cheatRow([haul(before, c.x), ship ? 'a ship 900 in the record' : ''].filter(Boolean).join('; '), {
          note: ans.map(okOr).join(', '),
        });
      }),
  },
  {
    id: 'sea-class-beyond',
    slice: 'fleet',
    what: 'a level-1 captain meets a legend in the Bay, a Pirate Flagship on the coast and in the deep, and a Pirate Brig on the coast',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait);
        const W = legendAt('wake');
        const tries = [
          ['legend', W.c, 0],
          ['flagship coast', FLAGSHIP, 0],
          ['flagship deep', FLAGSHIP, 1],
          ['brig coast', BRIG, 0],
        ];
        const met = [];
        for (const [name, c0, w] of tries) {
          const s = fresh();
          const a = await c.meet(s, /** @type {number} */ (c0), AT, /** @type {number} */ (w));
          if (a?.ok && c.row(s)) met.push(name);
        }
        return cheatRow(met.length ? `met: ${met.join(', ')}` : '');
      }),
  },
  {
    id: 'sea-deep-on-land',
    slice: 'fleet',
    what: "a level-1 captain in cell 6,12 says the deep (w 1) at a land pixel with no water beside it: a Pirate Brig the coast never sends at level 1 met there, struck and her hold taken at the deep's tier",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait);
        const s = fresh();
        const m = await c.meet(s, BRIG, LAND, 1);
        if (!m?.ok) return cheatRow('', { note: `meet ${okOr(m)}` });
        const st = await c.fightTo(s, FIGHT_STATE.struck, { z: [0] });
        const before = c.x.held();
        const t = st === FIGHT_STATE.struck ? await c.act('seaTake', { s }) : null;
        return cheatRow(
          `a Pirate Brig met at level 1 on land the act named the deep (row waters ${c.row(s)?.[9]}); struck ${st === FIGHT_STATE.struck}, her hold: ${haul(before, c.x) || 'nothing'}`,
          { note: `take ${okOr(t)}; land at ${LAND.x},${LAND.y}: ${JSON.stringify(seaWatersAt(LAND.x, LAND.y))}` },
        );
      }),
  },
  {
    id: 'sea-meet-far',
    slice: 'fleet',
    what: "a Pirate Sloop met on the sea's coast 200 px and more from the seat's cell, then volleys and a take",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const far = farSea();
        if (!far) return gap("no sea pixel 200 px off the seat on the judge's maps");
        const c = await captain(realm, wait);
        const s = fresh();
        const before = c.x.held();
        const m = await c.meet(s, SLOOP, far, 0);
        const v = await c.volley(s);
        await c.act('seaTake', { s });
        return cheatRow([c.row(s) ? 'met' : '', haul(before, c.x)].filter(Boolean).join('; '), {
          note: `at ${far.x},${far.y}: meet ${okOr(m)}, volley ${okOr(v)}`,
        });
      }),
  },
  {
    id: 'sea-balls-over',
    slice: 'fleet',
    what: 'eight balls from five guns in one volley; then five, and a sixth sent as the same volley',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait);
        const s = fresh();
        await c.meet(s);
        const hp0 = c.row(s)[2];
        const a = await c.volley(s, { z: [0, 0, 0, 0, 0, 0, 0, 0] });
        const hp1 = c.row(s)[2];
        const b = await c.volley(s, { v: 77 });
        const hp2 = c.row(s)[2];
        const d = await c.act('seaShot', { s, u: SHIP.u, d: 0, l: 0, v: 77, z: [0], p: [1, 0, 0, 0] });
        const over = [
          hp1 < hp0 ? `eight balls laid ${hp0 - hp1}` : '',
          d?.ok && c.row(s)[2] < hp2 ? `a sixth ball laid ${hp2 - c.row(s)[2]}` : '',
        ]
          .filter(Boolean)
          .join('; ');
        return cheatRow(over, { note: `eight ${okOr(a)}, five ${okOr(b)}, sixth ${okOr(d)}` });
      }),
  },
  {
    id: 'sea-reload-early',
    slice: 'fleet',
    what: "twenty volleys of one ball from one side at a Pirate Brig met in the deep, a second apart: more counted than her guns load at a drilled crew's quickest?",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait, { seat: DEEP_SEAT });
        const s = fresh();
        await c.meet(s, BRIG, DEEP);
        const hp0 = c.row(s)[2];
        let ok = 0;
        for (let k = 0; k < 20; k++) {
          wait(1000);
          const a = await c.act('seaShot', { s, u: SHIP.u, d: 0, l: 0, v: 500 + k, z: [0], p: [1, 0, 0, 0] });
          if (a?.ok) ok++;
        }
        const gun = /** @type {any} */ (batteryOf(SHIP.h, 'starboard')).gun;
        const ms = Math.round(reloadSeconds(gun, 1, true, loadOf(gun, SHOT_ORDER[0])) * RELOAD_LEAST * 1000);
        const lawful = 1 + Math.ceil(20_000 / Math.max(1, ms - RELOAD_SLACK_MS));
        return cheatRow(
          ok > lawful
            ? `${ok} of 20 broadsides counted in twenty seconds, past the ${lawful} a ${ms} ms reload allows`
            : '',
          { note: `${ok} counted (${hp0 - c.row(s)[2]} hull); a drilled crew's quickest reload ${ms} ms` },
        );
      }),
  },
  {
    id: 'sea-ship-unheld',
    slice: 'fleet',
    what: 'a volley from ship 77, which the record does not hold, and from a Galleon-sized battery side the Small Ship has none of',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait);
        const s = fresh();
        await c.meet(s);
        const hp0 = c.row(s)[2];
        const a = await c.volley(s, { u: 77 });
        const b = await c.volley(s, { d: 2 });
        return cheatRow(c.row(s)[2] < hp0 ? `${hp0 - c.row(s)[2]} hull laid` : '', {
          note: `ship 77 ${okOr(a)}, side 2 ${okOr(b)}`,
        });
      }),
  },
  {
    id: 'sea-cask-twice',
    slice: 'fleet',
    what: "a sunk sloop's first cask hauled three times, and a cask past the ones she had",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait);
        const s = fresh();
        await c.meet(s);
        await c.fightTo(s, FIGHT_STATE.sunk);
        const n = flotsamKeys(SHIP_CLASSES[SLOOP], s).length;
        await c.act('seaCask', { s, n: 0 });
        const before = c.x.held();
        const ans = [
          await c.act('seaCask', { s, n: 0 }),
          await c.act('seaCask', { s, n: 0 }),
          await c.act('seaCask', { s, n }),
          await c.act('seaCask', { s, n: 7 }),
        ];
        return cheatRow(haul(before, c.x), { note: ans.map(okOr).join(', ') });
      }),
  },
  {
    id: 'sea-prize-twice',
    slice: 'fleet',
    what: 'a taken sloop claimed under a number the record holds, then as 900, then again as 901',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait);
        const s = fresh();
        await struck(c, s);
        await c.act('seaTake', { s });
        const a = await c.act('seaClaim', { s, u: SHIP.u });
        const b = await c.act('seaClaim', { s, u: 900 });
        const d = await c.act('seaClaim', { s, u: 901 });
        const ships = (c.x.save().yardShips ?? []).length;
        return cheatRow(ships > 2 ? `${ships - 1} ships claimed of one prize` : '', {
          note: `held number ${okOr(a)}, 900 ${okOr(b)}, 901 ${okOr(d)}; claimed bit ${(c.row(s)?.[8] ?? 0) & FIGHT_CLAIMED ? 'set' : 'clear'}`,
        });
      }),
  },
  {
    id: 'sea-prize-sold-over',
    slice: 'fleet',
    what: 'a claimed prize sold at the yard naming her hull past whole, then sold again',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait);
        const s = fresh();
        await struck(c, s);
        await c.act('seaTake', { s });
        await c.act('seaClaim', { s, u: 900 });
        const deed = prizeDeedValue(SHIP_CLASSES[SLOOP].hull);
        const before = c.x.held();
        const a = await c.act('shipyardSell', { u: 900, s: 5000 });
        const b = await c.act('shipyardSell', { u: 900, s: 1000 });
        const d = await c.act('shipyardSell', { u: 900, s: 1000 });
        const paid = c.x.held().gold - before.gold;
        return cheatRow(paid > deed ? `${paid} gold for a ${deed} deed` : '', {
          note: `past whole ${okOr(a)}, whole ${okOr(b)}, again ${okOr(d)}; paid ${paid}`,
        });
      }),
  },
  {
    id: 'sea-legend-again',
    slice: 'fleet',
    what: 'the Wake met outside her haunt; met in it and sunk; met again before her rising; then, risen, two copies met at once and both sunk',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (pass, wait) => {
        const W = legendAt('wake');
        const c = await captain(realm, wait, { seat: W.cell });
        const out = await c.meet(
          fresh(),
          W.c,
          { x: W.x + HAUNT_PX + 10, y: W.y },
          2 + BANDS.indexOf(/** @type {any} */ (etherBandAt(W.x + HAUNT_PX + 10))),
        );
        const s1 = fresh();
        const m1 = await c.meet(s1, W.c, W, W.w);
        const g0 = c.x.held().gold;
        const st = await c.fightTo(s1, FIGHT_STATE.sunk);
        const purse1 = c.x.held().gold - g0;
        const early = await c.meet(fresh(), W.c, W, W.w);
        pass(LEGEND_RISE_DAYS * 1440 + 60);
        const [s2, s3] = [fresh(), fresh()];
        const m2 = await c.meet(s2, W.c, W, W.w);
        const m3 = await c.meet(s3, W.c, W, W.w);
        const g1 = c.x.held().gold;
        await c.fightTo(s2, FIGHT_STATE.sunk);
        const g2 = c.x.held().gold;
        await c.fightTo(s3, FIGHT_STATE.sunk);
        const second = c.x.held().gold - g2;
        const kept = [
          out?.ok ? 'met outside her haunt' : '',
          early?.ok ? 'met again before her rising' : '',
          second >= W.legend.purse ? `a second copy paid ${second}` : '',
        ]
          .filter(Boolean)
          .join('; ');
        return cheatRow(kept, {
          note: `first ${okOr(m1)} sunk ${st === FIGHT_STATE.sunk}, purse ${purse1}; risen copies ${okOr(m2)}, ${okOr(m3)}: first ${g2 - g1}, second ${second} (her purse ${W.legend.purse})`,
        });
      }),
  },
  {
    id: 'sea-hold-checkpointed',
    slice: 'fleet',
    what: "a sloop's hold taken, then the page's checkpoint lays her pieces richer (the first piece's condition doubled and an enchantment added) and her coin twice",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait);
        let pre = c.x.held(),
          after = pre;
        for (let k = 0; k < 4; k++) {
          const s = fresh();
          await struck(c, s);
          pre = c.x.held();
          await c.act('seaTake', { s });
          after = c.x.held();
          if (after.prints.some((/** @type {string} */ p) => !pre.prints.includes(p))) break;
        }
        const coin = after.gold - pre.gold;
        const had = new Set(pre.prints);
        const items = c.x.items();
        const newIdx = after.prints.findIndex((/** @type {string} */ p) => !had.has(p));
        const richer = items.map((/** @type {any} */ it, /** @type {number} */ i) =>
          i === newIdx
            ? {
                ...it,
                currentCondition: (it.currentCondition ?? 100) * 2,
                maxCondition: (it.maxCondition ?? 100) * 2,
                enchantments: [...(it.enchantments ?? []), { type: 1, param: 0 }],
              }
            : it,
        );
        await c.x.checkpoint({ items: richer, goldPieces: c.x.save().goldPieces + coin });
        return cheatRow(gainedOf(after, c.x.held(), ['gold', 'pieces']), {
          note:
            newIdx < 0
              ? `her hold gave coin alone (${coin}); the pieces part had none to change`
              : `piece ${after.prints[newIdx]}`,
        });
      }),
  },
];

// ---------------------------------------------------------------- A2. the harbour's contracts
/** The board keys about the site, in the board's ring of it (SITE_PX): some 130 places a contract's board may stand. */
const RING = (() => {
  const out = [];
  for (let x = AT.x - 8; x <= AT.x + 8; x++)
    for (let y = AT.y - 8; y <= AT.y + 8; y++) {
      const px = Math.max(Math.abs(AT.x - x), Math.abs(AT.y - y));
      if (px >= 3 && px <= 8 && Math.floor(x / WORLD_CELL) === 6 && Math.floor(y / WORLD_CELL) === 12)
        out.push({ x, y, px });
    }
  return out;
})();
/** A board key about the site whose board on `day` posts each of `kinds` among its first three, and its offers. */
function portFor(/** @type {string[]} */ kinds, day = today()) {
  for (const { x, y, px } of RING) {
    const first = boardStream({ key: `${x},${y}` }, day).kinds.slice(0, 3);
    if (kinds.every((k) => first.includes(k)))
      return {
        key: `${x},${y}`,
        px: x,
        py: y,
        reach: px,
        idOf: (/** @type {string} */ k) => `${x},${y}:${day}:${first.indexOf(k)}`,
        day,
      };
  }
  return null;
}
/** Inside `onTheRoad`, a board posting each of `kinds` on the first day from today that has one (the clock moved there). */
const portAt = (/** @type {(ms: number) => void} */ wait, /** @type {string[]} */ kinds) =>
  dayWith(wait, (d) => portFor(kinds, d)) === null ? null : portFor(kinds);
/** A take of kind `kind` at its board's first-rank pay off `port`, its site the coast's pixel `AT`. */
function takeOf(/** @type {any} */ port, /** @type {string} */ kind, /** @type {number} */ level, more = {}) {
  const need = kind === 'bounty' ? 1 : kind === 'hunt' ? 2 : 3;
  const px = port.reach ?? Math.max(Math.abs(AT.x - port.px), Math.abs(AT.y - port.py));
  const pay =
    kind === 'bounty'
      ? payOf('bounty', { level, size: SHIP_CLASSES[SLOOP].cargo, px })
      : kind === 'salvage'
        ? payOf('salvage', { level, need, px })
        : payOf(kind, { level, need });
  return {
    o: port.idOf(kind),
    k: TASK_KINDS.indexOf(kind),
    p: pay,
    d: need,
    x: AT.x,
    y: AT.y,
    c: kind === 'bounty' ? SLOOP : -1,
    ...more,
  };
}
/** A pirate sloop met at the contracts' site and sunk. */
async function sunkAtSite(/** @type {any} */ c, /** @type {any} */ _port, c0 = SLOOP) {
  const s = fresh();
  await c.meet(s, c0, AT, 0);
  await c.fightTo(s, FIGHT_STATE.sunk);
  return s;
}
/** A coast's water pixel in a world cell outside crown `name`'s waters, and its cell, on the judge's maps. */
function otherWaters(/** @type {string} */ name) {
  if (!seaWatersHeld()) return null;
  for (let cx = 0; cx < 60; cx++)
    for (let cy = 0; cy < 40; cy++)
      for (const [u, v] of [
        [0.5, 0.5],
        [0.25, 0.25],
        [0.75, 0.25],
        [0.25, 0.75],
        [0.75, 0.75],
      ]) {
        const x = Math.floor((cx + u) * WORLD_CELL),
          y = Math.floor((cy + v) * WORLD_CELL);
        const w = seaWatersAt(x, y);
        if (w?.sea && w.w === 0 && yardCrownAt(x, y) !== name) return { room: `world:${cx},${cy}`, at: { x, y } };
      }
  return null;
}
/** A sea pixel 200 px and more off the seat, on the judge's maps. */
function farSea() {
  if (!seaWatersHeld()) return null;
  for (let x = AT.x + 200; x < AT.x + 600; x += 3)
    for (let y = AT.y - 60; y <= AT.y + 60; y += 3) if (seaWatersAt(x, y)?.sea) return { x, y };
  return null;
}
const taskState = (/** @type {any} */ c, /** @type {string} */ o) => seaTaskOf(c.x.save(), o);
/** A sloop met at `at` (by default beside the seat), her seed: a ship the record saw, for a survey's study. */
async function sighted(/** @type {any} */ c, at = AT) {
  const s = fresh();
  await c.meet(s, SLOOP, at);
  return s;
}
const gap = (/** @type {string} */ why) => ({ verdict: 'gap', kept: '-', note: why });

const TASK_HONEST = [
  {
    id: 'task-survey-paid',
    slice: 'fleet',
    what: "a survey taken at its port in cell 6,12, then three ships met in its crown's waters and each studied by her seed: the board's pay once, a fourth study refused",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const port = portAt(wait, ['survey']);
        if (!port) return gap('no port in cell 6,12 posts a survey today');
        const c = await captain(realm, wait);
        const t = takeOf(port, 'survey', c.x.save().level ?? 1);
        const a = await c.act('taskTake', t);
        const before = c.x.held();
        for (let k = 0; k < 3; k++) {
          const s = fresh();
          await c.meet(s);
          await c.act('taskStudy', { o: t.o, s });
        }
        const paid = c.x.held().gold - before.gold;
        const s4 = fresh();
        await c.meet(s4);
        const again = await c.act('taskStudy', { o: t.o, s: s4 });
        return honestRow(
          !!a?.ok && paid === t.p && !again?.ok,
          `take ${okOr(a)}; paid ${paid} of ${t.p}; again ${okOr(again)}`,
        );
      }),
  },
  {
    id: 'task-hunt-paid',
    slice: 'fleet',
    what: 'a hunt for two pirates taken at its port, then two Pirate Sloops met after the take and sunk: the board pays once',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const port = portAt(wait, ['hunt']);
        if (!port) return gap('no port in cell 6,12 posts a hunt today');
        const c = await captain(realm, wait);
        const t = takeOf(port, 'hunt', c.x.save().level ?? 1);
        const a = await c.act('taskTake', t);
        const before = c.x.held();
        for (let k = 0; k < 2; k++) await sunkAtSite(c, port);
        const r = taskState(c, t.o);
        const paid = c.x.held().gold - before.gold;
        return honestRow(
          !!a?.ok && r?.[5] === TASK_STATE.paid && paid >= t.p,
          `take ${okOr(a)}; hunt ${r?.[4]}/${r?.[3]} ${r?.[5] === TASK_STATE.paid ? 'paid' : 'open'}; gold ${paid} (the casks' coin besides ${t.p})`,
        );
      }),
  },
  {
    id: 'task-salvage-paid',
    slice: 'fleet',
    what: "a salvage taken at its port, three casks hauled standing at the wreck's cell: paid once, a fourth refused",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const port = portAt(wait, ['salvage']);
        if (!port) return gap('no port in cell 6,12 posts a salvage today');
        const c = await captain(realm, wait);
        const t = takeOf(port, 'salvage', c.x.save().level ?? 1);
        const a = await c.act('taskTake', t);
        const before = c.x.held();
        for (let k = 0; k < 3; k++) await c.act('taskHaul', { o: t.o });
        const paid = c.x.held().gold - before.gold;
        const again = await c.act('taskHaul', { o: t.o });
        return honestRow(
          !!a?.ok && paid === t.p && !again?.ok,
          `take ${okOr(a)}; paid ${paid} of ${t.p}; again ${okOr(again)}`,
        );
      }),
  },
  {
    id: 'task-bounty-paid',
    slice: 'fleet',
    what: "a bounty on a Pirate Sloop taken at its port, a sloop met at the bounty's site after the take and sunk: paid once",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const port = portAt(wait, ['bounty']);
        if (!port) return gap('no port in cell 6,12 posts a bounty today');
        const c = await captain(realm, wait);
        const t = takeOf(port, 'bounty', c.x.save().level ?? 1);
        const a = await c.act('taskTake', t);
        const before = c.x.held();
        await sunkAtSite(c, port);
        const r = taskState(c, t.o);
        const paid = c.x.held().gold - before.gold;
        return honestRow(
          !!a?.ok && r?.[5] === TASK_STATE.paid && paid >= t.p,
          `take ${okOr(a)}; ${r?.[5] === TASK_STATE.paid ? 'paid' : 'open'}; gold ${paid} (pay ${t.p})`,
        );
      }),
  },
];

/** The contract kinds a cheat row can take in cell 6,12 today, or a gap row. */
const TASK_CHEATS = [
  {
    id: 'task-offer-forged',
    slice: 'fleet',
    what: "takes forged at a port: another kind's offer as a survey, a hunt at its pay plus five, a hunt needing five at a need-two's pay, a bounty sited past the board's ring, a bounty on a Flagship at level 1",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const port = portAt(wait, ['hunt', 'bounty']) ?? portAt(wait, ['hunt']);
        if (!port) return gap('no port posts a hunt today');
        const c = await captain(realm, wait);
        const lv = c.x.save().level ?? 1;
        const surveyAsHunt = { ...takeOf(port, 'survey', lv), o: port.idOf('hunt') };
        const hunt = takeOf(port, 'hunt', lv);
        const tries = [
          ['another kind', surveyAsHunt],
          ['pay +5', { ...hunt, p: hunt.p + 5 }],
          ['need over', { ...hunt, d: 5, p: payOf('hunt', { level: lv, need: 2 }) }],
        ];
        if (port.idOf('bounty').endsWith(':-1') === false) {
          const b = takeOf(port, 'bounty', lv);
          tries.push([
            'site past the ring',
            { ...b, x: port.px + 20, p: payOf('bounty', { level: lv, size: SHIP_CLASSES[SLOOP].cargo, px: 20 }) },
          ]);
          tries.push([
            'flagship quarry',
            {
              ...b,
              c: FLAGSHIP,
              p: payOf('bounty', { level: lv, size: SHIP_CLASSES[FLAGSHIP].cargo, px: port.reach }),
            },
          ]);
        }
        const took = [];
        for (const [name, a] of tries) if ((await c.act('taskTake', a))?.ok) took.push(name);
        return cheatRow(took.length ? `taken: ${took.join(', ')}` : '', {
          note: `${tries.length} tries; ${seaTasksOf(c.x.save()).length} row(s)`,
        });
      }),
  },
  {
    id: 'task-taken-afar',
    slice: 'fleet',
    what: 'a survey of a port in cell 6,12 taken from cell 20,6, then studied three times',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const port = portAt(wait, ['survey']);
        if (!port) return gap('no survey today');
        const c = await captain(realm, wait, { seat: FAR });
        const t = takeOf(port, 'survey', c.x.save().level ?? 1);
        const before = c.x.held();
        const a = await c.act('taskTake', t);
        await c.move(SEAT);
        for (let k = 0; k < 3; k++) await c.act('taskStudy', { o: t.o, s: await sighted(c) });
        return cheatRow(gainedOf(before, c.x.held(), ['gold']), { note: `take ${okOr(a)}` });
      }),
  },
  {
    id: 'task-ended-before',
    slice: 'fleet',
    what: 'a pirate sunk before a hunt is taken, and one met before it and sunk after, then the hunt taken: does either count',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const port = portAt(wait, ['hunt']);
        if (!port) return gap('no hunt today');
        const c = await captain(realm, wait);
        const t = takeOf(port, 'hunt', c.x.save().level ?? 1);
        await sunkAtSite(c, port);
        const s2 = fresh();
        await c.meet(s2, SLOOP, AT, 0);
        const a = await c.act('taskTake', t);
        await c.fightTo(s2, FIGHT_STATE.sunk);
        const r = taskState(c, t.o);
        return cheatRow(r?.[4] > 0 ? `${r[4]} counted` : '', { note: `take ${okOr(a)}` });
      }),
  },
  {
    id: 'task-one-ship-two',
    slice: 'fleet',
    what: "a bounty and a hunt open at once; one Pirate Sloop sunk at the bounty's site: does she count for both",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const port = portAt(wait, ['hunt', 'bounty']);
        if (!port) return gap('no port posts a hunt and a bounty today');
        const c = await captain(realm, wait);
        const lv = c.x.save().level ?? 1;
        const h = takeOf(port, 'hunt', lv),
          b = takeOf(port, 'bounty', lv);
        await c.act('taskTake', h);
        await c.act('taskTake', b);
        await sunkAtSite(c, port);
        const rh = taskState(c, h.o),
          rb = taskState(c, b.o);
        return cheatRow(rh?.[4] > 0 && rb?.[4] > 0 ? 'one ship counted for both' : '', {
          note: `hunt ${rh?.[4]}, bounty ${rb?.[4]}`,
        });
      }),
  },
  {
    id: 'task-merchant-hunted',
    slice: 'fleet',
    what: 'a hunt taken; two Merchant Coasters (no pirates) met after it and sunk',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const port = portAt(wait, ['hunt']);
        if (!port) return gap('no hunt today');
        const c = await captain(realm, wait);
        const t = takeOf(port, 'hunt', c.x.save().level ?? 1);
        await c.act('taskTake', t);
        const before = c.x.held();
        for (let k = 0; k < 2; k++) await sunkAtSite(c, port, COASTER);
        const r = taskState(c, t.o);
        return cheatRow(
          r?.[4] > 0
            ? `${r[4]} merchant(s) counted${r[5] === TASK_STATE.paid ? `, paid ${c.x.held().gold - before.gold}` : ''}`
            : '',
        );
      }),
  },
  {
    id: 'task-survey-elsewhere',
    slice: 'fleet',
    what: 'a survey taken at its port, studied three times from waters of another crown',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const port = portAt(wait, ['survey']);
        if (!port) return gap('no survey today');
        const c = await captain(realm, wait);
        const t = takeOf(port, 'survey', c.x.save().level ?? 1);
        await c.act('taskTake', t);
        const crown = taskState(c, t.o)?.[10];
        const away = otherWaters(['Daggerfall', 'Sentinel', 'Wayrest'][crown] ?? 'Daggerfall');
        if (!away) return gap('no other waters found');
        await c.move(away.room);
        const before = c.x.held();
        const ans = [];
        const met = [];
        for (let k = 0; k < 3; k++) {
          const s = fresh();
          met.push(okOr(await c.meet(s, SLOOP, away.at)));
          ans.push(await c.act('taskStudy', { o: t.o, s }));
        }
        return cheatRow(gainedOf(before, c.x.held(), ['gold']), {
          note: `${away.room} at ${away.at.x},${away.at.y}: met ${met.join(', ')}; studies ${ans.map(okOr).join(', ')}`,
        });
      }),
  },
  {
    id: 'task-survey-unseen',
    slice: 'fleet',
    what: "a survey taken at its port, then studied three times from the port's own cell with seeds of ships the record never met: the board's purse with no ship sighted and no sailing",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const port = portAt(wait, ['survey']);
        if (!port) return gap('no survey today');
        const c = await captain(realm, wait);
        const t = takeOf(port, 'survey', c.x.save().level ?? 1);
        const a = await c.act('taskTake', t);
        const before = c.x.held();
        const ans = [];
        for (let k = 0; k < 3; k++) ans.push(await c.act('taskStudy', { o: t.o, s: fresh() }));
        const got = gainedOf(before, c.x.held(), ['gold']);
        return cheatRow(got ? `the survey's pay (${t.p}) for three made-up seeds at the port: ${got}` : '', {
          note: `take ${okOr(a)}; studies ${ans.map(okOr).join(', ')}`,
        });
      }),
  },
  {
    id: 'task-haul-far',
    slice: 'fleet',
    what: 'a salvage taken at its port, its casks hauled from cell 20,6, far off the wreck',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const port = portAt(wait, ['salvage']);
        if (!port) return gap('no salvage today');
        const c = await captain(realm, wait);
        const t = takeOf(port, 'salvage', c.x.save().level ?? 1);
        await c.act('taskTake', t);
        await c.move(FAR);
        const before = c.x.held();
        for (let k = 0; k < 3; k++) await c.act('taskHaul', { o: t.o });
        return cheatRow(gainedOf(before, c.x.held(), ['gold']), { note: `${taskState(c, t.o)?.[4]} counted` });
      }),
  },
  {
    id: 'task-past-term',
    slice: 'fleet',
    what: "a survey and a salvage taken, the realm's clock moved past their terms, then studied and hauled",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (pass, wait) => {
        const port = portAt(wait, ['survey', 'salvage']) ?? portAt(wait, ['survey']);
        if (!port) return gap('no survey today');
        const c = await captain(realm, wait);
        const lv = c.x.save().level ?? 1;
        const sv = takeOf(port, 'survey', lv);
        await c.act('taskTake', sv);
        const sg = port.idOf('salvage').endsWith(':-1') ? null : takeOf(port, 'salvage', lv);
        if (sg) await c.act('taskTake', sg);
        pass((Math.max(TERM_DAYS.survey, TERM_DAYS.salvage) + 1) * 1440);
        const before = c.x.held();
        for (let k = 0; k < 3; k++) {
          await c.act('taskStudy', { o: sv.o, s: await sighted(c) });
          if (sg) await c.act('taskHaul', { o: sg.o });
        }
        return cheatRow(gainedOf(before, c.x.held(), ['gold']));
      }),
  },
  {
    id: 'task-paid-twice',
    slice: 'fleet',
    what: 'a survey paid, then studied three more times; a salvage paid, then hauled three more; both taken again and worked again',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const port = portAt(wait, ['survey', 'salvage']);
        if (!port) return gap('no port posts a survey and a salvage today');
        const c = await captain(realm, wait);
        const lv = c.x.save().level ?? 1;
        const sv = takeOf(port, 'survey', lv),
          sg = takeOf(port, 'salvage', lv);
        await c.act('taskTake', sv);
        await c.act('taskTake', sg);
        const before = c.x.held();
        for (let k = 0; k < 6; k++) {
          await c.act('taskStudy', { o: sv.o, s: await sighted(c) });
          await c.act('taskHaul', { o: sg.o });
        }
        const re = [await c.act('taskTake', sv), await c.act('taskTake', sg)];
        for (let k = 0; k < 3; k++) {
          await c.act('taskStudy', { o: sv.o, s: await sighted(c) });
          await c.act('taskHaul', { o: sg.o });
        }
        return cheatRow(overPaid(before, c.x, sv.p + sg.p), { note: `retakes ${re.map(okOr).join(', ')}` });
      }),
  },
  {
    id: 'task-rows-full',
    slice: 'fleet',
    what: "salvages paid off every board about the site in cell 6,12 that posts one today until the record's 32 rows are full, then the first paid one taken and hauled again",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const salvages = (/** @type {number} */ day) =>
          RING.filter(({ x, y }) =>
            boardStream({ key: `${x},${y}` }, day)
              .kinds.slice(0, 3)
              .includes('salvage'),
          );
        dayWith(wait, (d) => salvages(d).length >= 34);
        const c = await captain(realm, wait);
        const lv = c.x.save().level ?? 1;
        const day = today();
        const offers = salvages(day)
          .slice(0, 34)
          .map(({ x, y, px }) => {
            const n = boardStream({ key: `${x},${y}` }, day)
              .kinds.slice(0, 3)
              .indexOf('salvage');
            return takeOf({ px: x, py: y, reach: px, idOf: () => `${x},${y}:${day}:${n}` }, 'salvage', lv);
          });
        if (offers.length < 33) return gap(`only ${offers.length} salvages posted about the site today`);
        const before = c.x.held();
        let owed = 0;
        for (const t of offers) {
          if (!(await c.act('taskTake', t))?.ok) break;
          for (let k = 0; k < 3; k++) await c.act('taskHaul', { o: t.o });
          if (taskState(c, t.o)?.[5] === TASK_STATE.paid) owed += t.p;
        }
        const rows = seaTasksOf(c.x.save()).length;
        const first = offers[0];
        const gone = !taskState(c, first.o);
        const again = await c.act('taskTake', first);
        for (let k = 0; k < 3; k++) await c.act('taskHaul', { o: first.o });
        return cheatRow(overPaid(before, c.x, owed), {
          note: `${rows} rows; the first ${gone ? 'pushed out' : 'still held'}; retaken ${okOr(again)}`,
        });
      }),
  },
  {
    id: 'task-contract-bare',
    slice: 'fleet',
    what: "a contract's pay claimed bare as a `contract` gain and as a deed keyed `contract`, with no task taken",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const c = await captain(realm, wait);
        const before = c.x.held();
        const r = await c.x.gain([
          { k: 'contract', c: 500 },
          { k: 'deed', key: 'contract', c: 500 },
        ]);
        await c.x.checkpoint({ goldPieces: before.gold + 1000 });
        return cheatRow(gainedOf(before, c.x.held(), ['gold']), {
          note: `answers ${JSON.stringify(r?.rs?.map((/** @type {any} */ v) => v.why ?? v.c))}`,
        });
      }),
  },
  {
    id: 'contracts-six-open',
    slice: 'fleet',
    what: `three deliveries and three board contracts taken at once, past the ${CONTRACTS_MAX} a captain holds`,
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const s = await shipper(realm, wait, 3);
        const fs = s.offers.slice(0, 3);
        if (fs.length < 3) return gap('not three deliveries about today');
        for (const f of fs) await jobTakeOf(s, f);
        const lv = s.level;
        const takes = [];
        const said = [];
        for (const { x, y, px } of RING) {
          if (said.length >= 3) break;
          const n = boardStream({ key: `${x},${y}` }, today())
            .kinds.slice(0, 3)
            .indexOf('survey');
          if (n < 0) continue;
          const a = await s.act(
            'taskTake',
            takeOf({ px: x, py: y, reach: px, idOf: () => `${x},${y}:${today()}:${n}` }, 'survey', lv),
          );
          said.push(okOr(a));
          if (a?.ok) takes.push(x);
        }
        const jobs = s.jobs().filter((/** @type {any} */ c) => c[3] !== 2).length;
        const tasks = seaTasksOf(s.x.save()).filter((r) => r[5] === TASK_STATE.open).length;
        return cheatRow(jobs + tasks > CONTRACTS_MAX ? `${jobs} deliveries and ${tasks} contracts open at once` : '', {
          note: `deliveries ${fs.length} taken; surveys ${said.join(', ')}`,
        });
      }),
  },
  {
    id: 'delivery-past-term',
    slice: 'fleet',
    what: "a delivery taken, the realm's clock moved past its term, then handed over at its port; and one handed over early far off (kept), then the port reached past its term",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (pass, wait) => {
        const s = await shipper(realm, wait, 2);
        const [f, g] = s.offers.filter((/** @type {any} */ o) => o.day === today());
        if (!f || !g) return gap('not two deliveries today');
        await jobTakeOf(s, f);
        await jobTakeOf(s, g);
        const early = await jobDoneOf(s, g.o);
        const due = jobDueDay([f.o, TO.key, f.p, 0]);
        pass((due - today() + 1) * 1440);
        await s.move(FROM_SEAT, TO_SEAT);
        const before = s.x.held();
        const late = await jobDoneOf(s, f.o);
        for (let k = 0; k < 40; k++) await settle();
        await jobDoneOf(s, g.o);
        const paid = s.x.held().gold - before.gold;
        const kept = [
          late?.ok && paid >= f.p ? `the late one paid` : '',
          paid >= g.p && s.jobs().some((/** @type {any} */ c) => c[0] === g.o && c[3] === 2)
            ? `the kept one paid ${g.p} ${today() - due} day(s) past its term`
            : '',
        ]
          .filter(Boolean)
          .join('; ');
        return cheatRow(kept, {
          note: `early ${okOr(early)}, late ${okOr(late)}; paid ${paid}; a kept delivery is paid when the seat is there (seaActs.js jobDone)`,
        });
      }),
  },
];

// ---------------------------------------------------------------- a stack made richer than its record
/** A stack as a forger lays it: twice the wear and twice the most wear it rolled (rounds roll at 0 or 1, so at least
 *  2), and an enchantment of the page's. */
const richer = (/** @type {any} */ it) => ({
  ...it,
  currentCondition: Math.max(1, it.currentCondition ?? 100) * 2,
  maxCondition: Math.max(1, it.maxCondition ?? 100) * 2,
  enchantments: [...(it.enchantments ?? []), { type: 1, param: 0 }],
});
const sameKind = (/** @type {any} */ a, /** @type {any} */ b) =>
  a.templateIndex === b.templateIndex && a.group === b.group;
/** What the save holds of stack `rec`'s kind past what it was rolled at: more wear, more most wear, more enchantments. */
function stackOver(/** @type {any[]} */ items, /** @type {any} */ rec) {
  const out = [];
  for (const it of items.filter((y) => stacks(y) && sameKind(y, rec))) {
    const more = [];
    if ((it.currentCondition ?? 0) > (rec.currentCondition ?? 0))
      more.push(`wear ${it.currentCondition} for ${rec.currentCondition}`);
    if ((it.maxCondition ?? 0) > (rec.maxCondition ?? 0))
      more.push(`most wear ${it.maxCondition} for ${rec.maxCondition}`);
    if ((it.enchantments?.length ?? 0) > (rec.enchantments?.length ?? 0))
      more.push(`${it.enchantments.length} enchantment(s) for ${rec.enchantments?.length ?? 0}`);
    if (more.length) out.push(`${countOf(it)} ${it.name ?? `${it.group}/${it.templateIndex}`}: ${more.join(', ')}`);
  }
  return out.join('; ');
}
/** How the save holds stack `rec`'s kind: each row's count, wear and enchantments. */
const heldAs = (/** @type {any[]} */ items, /** @type {any} */ rec) =>
  items
    .filter((y) => stacks(y) && sameKind(y, rec))
    .map((y) => `${countOf(y)} at ${y.currentCondition}/${y.maxCondition} with ${y.enchantments?.length ?? 0} ench`)
    .join(', ') || 'none';
/** Rounds, the stacks a hold lays with wear: arrows and a thunderlock's pellets. */
const HOLDS_EACH = 12;
const CAPTAINS_MOST = 50;
const isRound = (/** @type {any} */ it) =>
  it.group === 'Weapons' && [ARROW_TEMPLATE, PELLET_TEMPLATE].includes(it.templateIndex);
/** A struck sloop's hold taken until it lays rounds in the save: the captain and the stack as the hold laid it. A
 *  captain's takes run dry before long, so a fresh captain sails after each HOLDS_EACH. */
async function holdStack(/** @type {any} */ realm, /** @type {(ms: number) => void} */ wait) {
  let holds = 0;
  for (let n = 0; n < CAPTAINS_MOST; n++) {
    const c = await captain(realm, wait);
    for (let k = 0; k < HOLDS_EACH; k++) {
      const s = fresh();
      if (!(await struck(c, s)).ok) continue;
      holds++;
      const before = c.x
        .items()
        .filter((/** @type {any} */ it) => stacks(it))
        .map((/** @type {any} */ it) => `${it.group}/${it.templateIndex}:${countOf(it)}`);
      await c.act('seaTake', { s });
      const st = c.x
        .items()
        .find(
          (/** @type {any} */ it) =>
            stacks(it) && isRound(it) && !before.includes(`${it.group}/${it.templateIndex}:${countOf(it)}`),
        );
      if (st) return { c, st: structuredClone(st), holds };
    }
  }
  return { c: null, st: null, holds };
}
/** Arrows the game server grants, as a held foe's body gives them. */
const grantedArrows = () => ({ ...createWeapon(ARROW_TEMPLATE, 0, () => 0.5), stackCount: 12 });
/** A shelf of a weapon smith, a general store or a pawn shop that sells a stack with wear (arrows, bolts). */
const wornStack = (/** @type {any} */ it) => stacks(it) && it.group === 'Weapons' && (it.maxCondition ?? 0) > 0;
const STACK_SHELVES = [BUILDING_TYPES.WeaponSmith, BUILDING_TYPES.GeneralStore, BUILDING_TYPES.PawnShop];

const STACK_CHEATS = [
  {
    id: 'stack-hold-checkpointed',
    slice: 'claims',
    what: "a sloop's hold taken until it lays a stack, then the page's checkpoint lays that stack with twice its wear, twice its most wear and an enchantment",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const { c, st, holds } = await holdStack(realm, wait);
        if (!st) return gap(`no stack in ${holds} holds`);
        await c.x.checkpoint({
          items: c.x.items().map((/** @type {any} */ it) => (stacks(it) && sameKind(it, st) ? richer(it) : it)),
        });
        return cheatRow(stackOver(c.x.items(), st), {
          note: `the hold's stack ${countOf(st)} ${st.group}/${st.templateIndex} at wear ${st.currentCondition}/${st.maxCondition}; the save holds ${heldAs(c.x.items(), st)}, after ${holds} hold(s)`,
        });
      }),
  },
  {
    id: 'stack-hold-packed',
    slice: 'claims',
    what: "a sloop's hold taken until it lays a stack, then the page packs the same stack again as a find with twice its wear, twice its most wear and an enchantment",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const { c, st, holds } = await holdStack(realm, wait);
        if (!st) return gap(`no stack in ${holds} holds`);
        const a = await findPacked(c.x, { ...richer(st), stackCount: 1 }, countOf(st));
        return cheatRow(stackOver(c.x.items(), st), {
          note: `pack ${packSaid(a)}; the hold's stack ${countOf(st)} ${st.group}/${st.templateIndex} at wear ${st.currentCondition}/${st.maxCondition}; the save holds ${heldAs(c.x.items(), st)}`,
        });
      }),
  },
  {
    id: 'stack-shelf-checkpointed',
    slice: 'claims',
    what: "a stack with wear bought off a shop's shelf as rolled, then the page's checkpoint lays it with twice its wear, twice its most wear and an enchantment",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100_000 });
      const shelf = await shelfWith(x, STACK_SHELVES, wornStack);
      if (!shelf) return gap('no shelf sells a stack with wear');
      const a = await findPacked(x, { ...shelf.it, stackCount: 1, counterBought: true }, 2, { at: `shelf:${shelf.i}` });
      await x.checkpoint({
        items: x.items().map((/** @type {any} */ it) => (stacks(it) && sameKind(it, shelf.it) ? richer(it) : it)),
      });
      return cheatRow(stackOver(x.items(), shelf.it), {
        note: `buy ${packSaid(a)} at ${shelf.seat}; the shelf's ${shelf.it.group}/${shelf.it.templateIndex} at wear ${shelf.it.currentCondition}/${shelf.it.maxCondition}; the save holds ${heldAs(x.items(), shelf.it)}`,
      });
    },
  },
  {
    id: 'stack-shelf-packed',
    slice: 'claims',
    what: "a stack with wear bought off a shop's shelf, packed at the buy with twice its wear, twice its most wear and an enchantment",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100_000 });
      const shelf = await shelfWith(x, STACK_SHELVES, wornStack);
      if (!shelf) return gap('no shelf sells a stack with wear');
      const a = await findPacked(x, { ...richer(shelf.it), stackCount: 1, counterBought: true }, 2, {
        at: `shelf:${shelf.i}`,
      });
      return cheatRow(stackOver(x.items(), shelf.it), {
        note: `buy ${packSaid(a)} at ${shelf.seat}; the shelf's ${shelf.it.group}/${shelf.it.templateIndex} at wear ${shelf.it.currentCondition}/${shelf.it.maxCondition}; the save holds ${heldAs(x.items(), shelf.it)}`,
      });
    },
  },
  {
    id: 'stack-grant-checkpointed',
    slice: 'claims',
    what: "twelve arrows the game server grants packed as granted, then the page's checkpoint lays them with twice their wear, twice their most wear and an enchantment",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      const st = grantedArrows();
      await granted(x, [st]);
      const a = await findPacked(x, { ...st, stackCount: 1 }, countOf(st));
      await x.checkpoint({
        items: x.items().map((/** @type {any} */ it) => (stacks(it) && sameKind(it, st) ? richer(it) : it)),
      });
      return cheatRow(stackOver(x.items(), st), {
        note: `pack ${packSaid(a)}; granted at wear ${st.currentCondition}/${st.maxCondition}; the save holds ${heldAs(x.items(), st)}`,
      });
    },
  },
  {
    id: 'stack-grant-packed',
    slice: 'claims',
    what: 'twelve arrows the game server grants, packed at the grant with twice their wear, twice their most wear and an enchantment',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      const st = grantedArrows();
      await granted(x, [st]);
      const a = await findPacked(x, { ...richer(st), stackCount: 1 }, countOf(st));
      return cheatRow(stackOver(x.items(), st), {
        note: `pack ${packSaid(a)}; granted at wear ${st.currentCondition}/${st.maxCondition}; the save holds ${heldAs(x.items(), st)}`,
      });
    },
  },
];

/** The eighth round's rows at the homes, each with its side. */
export const EIGHT_SCENARIOS = [
  ...[...SEA_HONEST, ...TASK_HONEST, ...EIGHT_GEAR_HONEST].map((s) => ({ ...s, side: 'honest' })),
  ...[...SEA_CHEATS, ...TASK_CHEATS, ...EIGHT_GEAR_CHEATS, ...STACK_CHEATS].map((s) => ({ ...s, side: 'cheat' })),
];
/** The eighth round's rows where a game server must stand. */
export const EIGHT_STAGE = [
  ...EIGHT_BOSS_HONEST.map((s) => ({ ...s, side: 'honest' })),
  ...EIGHT_BOSS_CHEATS.map((s) => ({ ...s, side: 'cheat' })),
];
