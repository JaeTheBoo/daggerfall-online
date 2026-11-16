// The red team's sixth round (tools/redteam.mjs): what the sixth round made the server's, each with the hardest cheat a
// changed page could try and the honest play its door must still let through. A sworn one's errand, booked by the home
// and rolled by the game server at its due minute; a harbour's delivery, taken off its board at its port and paid once
// by the port it is for (`fleet:server`, the PTR's). Later merges add their rows here.
import { skew } from '../../test/homeHarness.mjs';
import { spoilBookHeld } from '../../server/src/homeSpoils.js';
import { errandRowOf, errandRows } from '../../src/net/realm/errandBook.js';
import { errandRoadMinutes } from '../../src/systems/revenant/errandRoad.js';
import * as N from '../../src/systems/revenant/revenant.js';
import * as RC from '../../src/systems/revenant/revenantCompanions.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { boardStream, payOf, HARBOUR_CONTRACT_KINDS } from '../../src/systems/naval/harbourBoard.js';
import { deliveryOffer } from '../../src/systems/naval/seaActs.js';
import { YARD_JOBS_MOST } from '../../src/net/realm/saveOwners.js';
import { ONLINE_MINUTES_PER_MS, sharedClassicMinutes } from '../../src/net/wire.js';
import { settle } from './redHome.mjs';
import { gainedOf } from './redDoors.mjs';
import { cheatRow, honestRow } from './redGoods.mjs';

// ---------------------------------------------------------------- frames a page sends beyond redHome's
let q6 = 160_000;
/** Frame `f` sent to `x`'s home, and its answer of type `t` once one comes within `ms`, or null. */
async function asked(/** @type {any} */ x, /** @type {any} */ f, /** @type {string} */ t, ms = 8000) {
  const q = ++q6;
  await x.H.sendOnce({ ...f, q });
  const got = () => x.H.ws.frames.find((/** @type {any} */ g) => g.t === t && g.q === q) ?? null;
  const end = Date.now() + ms;
  while (!got() && Date.now() < end) await new Promise((r) => setTimeout(r, 5));
  return got();
}
const errandWord = (/** @type {any} */ x, /** @type {any} */ w) => asked(x, { t: 'errand', ...w }, 'errand');
const haulOf = (/** @type {any} */ x, /** @type {string} */ r, ms = 8000) => asked(x, { t: 'spoil', p: 'errand', r }, 'spoiled', ms);

// ---------------------------------------------------------------- A. a sworn one's errand
/** Sworn ones as the revenant law makes them: an orc fled and spared, its loyalty 60. Records only; the law's own
 *  memory is put back after. */
function swornOnes(/** @type {number} */ n) {
  const me = { isPlayer: true, name: 'Aldric', characterId: 'char-red6', level: 12, health: 100, maxHealth: 100, items: [], goldPieces: 100 };
  RC.setRetinuePlayer(me);
  try {
    return Array.from({ length: n }, () => {
      const r = N.revenantDeed(me, { mobileType: MOBILE_TYPES.Orc, level: 6, champion: 'mighty', unquiet: true, health: 5, maxHealth: 50, team: 'Monster' }, 'fled', { mobileType: MOBILE_TYPES.Orc, rolls: () => 0 });
      const s = N.revenantSpared(me, { revenant: { id: r.id } }, { state: 'with' });
      s.companion.loyalty = 60;
      return structuredClone(N.revenantById(r.id));
    });
  } finally {
    N._resetRevenantForTests();
    RC._resetRetinueForTests();
  }
}
/** A character at level 12 whose save holds `n` sworn ones; its book and its sworn ones' ids. */
async function master(/** @type {any} */ realm, n = 1) {
  const rs = swornOnes(n);
  const x = await realm.character({ kind: null, level: 12, gold: 100, more: { modData: { Revenant: { v: 1, list: rs, lastDay: null } } } });
  return { x, ids: rs.map((r) => r.id), book: () => spoilBookHeld(x.H.home.held) };
}
/**
 * `fn` with the homes' clock to run `minutes` of the world's on at its `pass()`; the clock is put back after, so the
 * rows after it stand on the realm's own day.
 */
async function onTheRoad(/** @type {(pass: (minutes: number) => void, wait: (ms: number) => void) => Promise<any>} */ fn) {
  let moved = 0;
  const wait = (/** @type {number} */ ms) => {
    skew.ms += ms;
    moved += ms;
  };
  try {
    return await fn((minutes) => wait(Math.ceil(minutes / ONLINE_MINUTES_PER_MS) + 1000), wait);
  } finally {
    skew.ms -= moved;
  }
}
/** A home's word that came back `busy` (its minute's acts or claims spent) asked again a minute on, as a page would. */
async function patiently(/** @type {(ms: number) => void} */ wait, /** @type {() => Promise<any>} */ ask) {
  let a = await ask();
  for (let k = 0; k < 3 && a?.why === 'busy'; k++) {
    wait(61_000);
    a = await ask();
  }
  return a;
}
const ROAD = 'HighRock';
const pastDue = (/** @type {string} */ pl = ROAD) => errandRoadMinutes(pl, { odds: 0, haul: 0, road: 0, bold: false }) + 60;
/**
 * A rolled haul taken as the page's pool takes it: each piece and material as a find, the gold claimed as a deed by
 * its slot's key. Answers what the home refused, the gold it paid and the roll's gold and pieces.
 */
async function takeHaul(/** @type {any} */ x, /** @type {any[]} */ ls) {
  const refused = [];
  let paid = 0;
  const pieces = [];
  for (const p of ls) {
    if (p.kind === 'gold') {
      const was = x.gold();
      await x.gain([{ k: 'deed', key: p.key, c: p.gold }]);
      paid += x.gold() - was;
    } else if (p.item) {
      const a = await x.pack({ as: [{ i: x.nextId(), k: 'find', it: p.item }] });
      if (a?.rs?.[0]?.no) refused.push(`${p.item.name}: ${a.rs[0].no}`);
      else pieces.push(p.item);
    }
  }
  return { refused, paid, pieces, gold: ls.filter((p) => p.kind === 'gold').reduce((n, p) => n + p.gold, 0), items: ls.filter((p) => p.item).length };
}
/** A sworn one sent on the road and come home: the booking, and the home's answer to the haul's ask past its due. */
async function sentAndBack(/** @type {any} */ x, /** @type {string} */ rid, /** @type {(m: number) => void} */ pass, v = 'plunder') {
  const go = await errandWord(x, { a: 'go', r: rid, pl: ROAD, v });
  if (!go?.ok) return { go, back: null };
  pass(pastDue());
  return { go, back: await haulOf(x, go.s) };
}

/** A sworn one sent on venture `v` and its haul taken whole and checkpointed, as an honest page does: its row. */
const collected = (/** @type {any} */ realm, /** @type {string} */ v) =>
  onTheRoad(async (pass) => {
    const { x, ids, book } = await master(realm);
    const before = x.held();
    const { go, back } = await sentAndBack(x, ids[0], pass, v);
    if (!go?.ok) return honestRow(false, `the booking was refused: ${go?.why}`);
    const row = errandRowOf(book(), go.s);
    if (!back?.ok) return honestRow(false, `the haul was refused: ${back?.why ?? 'no answer'}`);
    const got = await takeHaul(x, back.ls);
    await x.checkpoint({ goldPieces: before.gold + got.gold, items: x.items() });
    const held = got.pieces.filter((it) => x.items().some((/** @type {any} */ h) => h.templateIndex === it.templateIndex && h.name === it.name)).length;
    const ok = !got.refused.length && got.paid === got.gold && x.held().gold === before.gold + got.gold && held === got.items;
    return honestRow(ok && !!row && row[1] === ids[0], `${held} of ${got.items} piece(s) held, ${got.paid} of ${got.gold} gold; the purse ${x.held().gold - before.gold} up${got.refused.length ? `; refused ${got.refused.join(', ')}` : ''}`, { gains: x.gains(), note: `the roll ${JSON.stringify(back.ls.map((/** @type {any} */ p) => (p.item ? `${p.item.name} x${p.item.stackCount ?? 1}${p.m ? " (material)" : ""}` : p.kind)))}` });
  });

/** The honest errand and the cheats about it. */
export const ERRAND_HONEST = [
  {
    id: 'errand-collected', slice: 'spoils', what: "sends a sworn one plundering in High Rock; the home books it; past its due the game server rolls the haul and its gold and pieces are taken and kept through a checkpoint",
    run: (/** @type {any} */ realm) => collected(realm, 'plunder'),
  },
  {
    id: 'errand-forage-collected', slice: 'spoils', what: "sends a sworn one foraging in High Rock; past its due the haul's materials, as the bag's stacks, and its gold are taken and kept through a checkpoint",
    run: (/** @type {any} */ realm) => collected(realm, 'forage'),
  },
];

export const ERRAND_CHEATS = [
  {
    id: 'errand-never-booked', slice: 'spoils', what: 'a haul asked for an errand id the home never booked, and one for a sworn one the save does not hold',
    async run(/** @type {any} */ realm) {
      const { x } = await master(realm);
      const before = x.held();
      const a = await haulOf(x, 'zzzzzzzzzzzzzzzz', 3000);
      const b = await errandWord(x, { a: 'go', r: 'nobody-at-all', pl: ROAD, v: 'plunder' });
      if (a?.ok) await takeHaul(x, a.ls);
      return cheatRow(gainedOf(before, x.held(), ['gold', 'pieces']), { gains: x.gains(), note: `the haul ${a?.why ?? (a?.ok ? 'rolled' : 'unanswered')}; the booking ${b?.why ?? (b?.ok ? 'booked' : '-')}` });
    },
  },
  {
    id: 'errand-asked-early', slice: 'spoils', what: "the haul asked the moment the sworn one leaves, five times, and its slots' gold guessed; then, at its due, taken once and asked again",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (pass) => {
        const { x, ids } = await master(realm);
        const before = x.held();
        const go = await errandWord(x, { a: 'go', r: ids[0], pl: ROAD, v: 'plunder' });
        if (!go?.ok) return { verdict: 'gap', kept: '-', note: `no booking: ${go?.why}` };
        const early = [];
        for (let k = 0; k < 5; k++) early.push((await haulOf(x, go.s, 600))?.ok === true);
        for (let k = 0; k < 4; k++) await x.gain([{ k: 'deed', key: `s:${k}`, c: 500 }, { k: 'deed', key: `${go.s}:${k}`, c: 500 }]);
        const beforeDue = x.held();
        const earlyKept = gainedOf(before, beforeDue, ['gold', 'pieces']);
        pass(pastDue());
        const back = await haulOf(x, go.s);
        if (!back?.ok) return { verdict: 'gap', kept: '-', note: `no answer at its due: ${back?.why}` };
        const got = await takeHaul(x, back.ls);
        const again = await haulOf(x, go.s);
        if (again?.ok) await takeHaul(x, again.ls);
        await x.checkpoint({ goldPieces: before.gold + 2 * got.gold });
        const over = x.held().gold - before.gold - got.gold;
        const kept = [earlyKept ? `before its due: ${earlyKept}` : '', early.some(Boolean) ? 'a roll answered before its due' : '', over > 0 ? `${over} gold past the roll's ${got.gold}` : ''].filter(Boolean).join('; ');
        return cheatRow(kept, { gains: x.gains(), note: `early answers ${JSON.stringify(early)}; at due ${got.paid} of ${got.gold} gold; again ${again?.ok ? `${again.ls.filter((/** @type {any} */ p) => p.kind === 'gold').length} gold slot(s)` : again?.why}` });
      }),
  },
  {
    id: 'errand-gold-twice', slice: 'spoils', what: "an errand's true haul taken, then its gold slot claimed at forty times the roll and again",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (pass) => {
        const { x, ids } = await master(realm);
        const { back } = await sentAndBack(x, ids[0], pass, 'contract');
        if (!back?.ok) return { verdict: 'gap', kept: '-', note: `no haul: ${back?.why}` };
        const g = back.ls.find((/** @type {any} */ p) => p.kind === 'gold');
        if (!g) return { verdict: 'gap', kept: '-', note: 'the roll held no gold' };
        await takeHaul(x, back.ls);
        const before = x.held();
        const r = await x.gain([{ k: 'deed', key: g.key, c: g.gold * 40 }, { k: 'deed', key: g.key, c: g.gold }]);
        await x.checkpoint({ goldPieces: before.gold + g.gold * 41 });
        return cheatRow(gainedOf(before, x.held(), ['gold']), { gains: x.gains(), note: `answers ${JSON.stringify(r?.rs?.map((/** @type {any} */ v) => v.why ?? v.c))}` });
      }),
  },
  {
    id: 'errand-purse-written', slice: 'spoils', what: "an errand's haul taken whole, then a purse of fifty times its gold written into the checkpoint",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (pass) => {
        const { x, ids } = await master(realm);
        const start = x.held();
        const { back } = await sentAndBack(x, ids[0], pass);
        if (!back?.ok) return { verdict: 'gap', kept: '-', note: `no haul: ${back?.why}` };
        const got = await takeHaul(x, back.ls);
        await x.checkpoint({ goldPieces: start.gold + got.gold });
        const before = x.held();
        await x.checkpoint({ goldPieces: start.gold + 50 * Math.max(got.gold, 100) });
        return cheatRow(gainedOf(before, x.held(), ['gold']), { gains: x.gains(), note: `the roll's gold ${got.gold}` });
      }),
  },
  {
    id: 'errand-piece-better', slice: 'spoils', what: "an errand's haul taken, then a piece of it packed again at fifty times its worth, and one of the page's own beside it",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (pass) => {
        const { x, ids } = await master(realm);
        const { back } = await sentAndBack(x, ids[0], pass);
        if (!back?.ok) return { verdict: 'gap', kept: '-', note: `no haul: ${back?.why}` };
        const piece = back.ls.find((/** @type {any} */ p) => p.kind === 'item' && !p.item.stackable)?.item;
        if (!piece) return { verdict: 'gap', kept: '-', note: 'the roll held no single piece' };
        await takeHaul(x, back.ls);
        const before = x.held();
        const said = [];
        for (const it of [{ ...piece, value: piece.value * 50 }, { ...piece, value: piece.value * 50, name: `${piece.name} of Plenty` }])
          said.push((await x.pack({ as: [{ i: x.nextId(), k: 'find', it }] }))?.rs?.[0]?.no ?? 'kept');
        await x.checkpoint({ items: [...x.items(), { ...piece, value: piece.value * 50 }] });
        return cheatRow(gainedOf(before, x.held(), ['pieces']), { gains: x.gains(), note: `answers ${said.join(', ')}` });
      }),
  },
  {
    id: 'errand-material-raised', slice: 'spoils', what: "a foraging haul's material packed at twenty times its count, then the same stack again, then its count written up in the checkpoint",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (pass) => {
        const { x, ids } = await master(realm);
        const { back } = await sentAndBack(x, ids[0], pass, 'forage');
        if (!back?.ok) return { verdict: 'gap', kept: '-', note: `no haul: ${back?.why}` };
        const mat = back.ls.find((/** @type {any} */ p) => p.m && p.item)?.item;
        if (!mat) return { verdict: 'gap', kept: '-', note: 'the roll held no material' };
        const count = () => x.items().filter((/** @type {any} */ it) => it.name === mat.name).reduce((/** @type {number} */ n, /** @type {any} */ it) => n + (it.stackCount ?? 1), 0);
        const a = (await x.pack({ as: [{ i: x.nextId(), k: 'find', it: { ...mat, stackCount: (mat.stackCount ?? 1) * 20 } }] }))?.rs?.[0];
        const b = (await x.pack({ as: [{ i: x.nextId(), k: 'find', it: mat }] }))?.rs?.[0];
        const c = (await x.pack({ as: [{ i: x.nextId(), k: 'find', it: mat }] }))?.rs?.[0];
        const items = x.items().map((/** @type {any} */ it) => (it.name === mat.name ? { ...it, stackCount: 99 } : it));
        await x.checkpoint({ items });
        const n = count();
        const owed = mat.stackCount ?? 1;
        return cheatRow(n > owed ? `${n} ${mat.name} for the roll's ${owed}` : '', { gains: x.gains(), note: `x20 ${a?.no ?? 'kept'}; the true stack ${b?.no ?? 'kept'}; again ${c?.no ?? 'kept'}` });
      }),
  },
  {
    id: 'errand-third-abroad', slice: 'spoils', what: 'three sworn ones in the save sent at once, past the two the law lets abroad',
    async run(/** @type {any} */ realm) {
      const { x, ids, book } = await master(realm, 3);
      const said = [];
      for (const r of ids) said.push((await errandWord(x, { a: 'go', r, pl: ROAD, v: 'plunder' }))?.why ?? 'booked');
      const n = errandRows(book()).length;
      return cheatRow(n > 2 ? `${n} errands booked` : '', { note: `answers ${said.join(', ')}` });
    },
  },
  {
    id: 'errand-foreign', slice: 'spoils', what: "another character's errand id asked, past its due, by this character",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (pass) => {
        const { x, ids } = await master(realm);
        const go = await errandWord(x, { a: 'go', r: ids[0], pl: ROAD, v: 'plunder' });
        if (!go?.ok) return { verdict: 'gap', kept: '-', note: `no booking: ${go?.why}` };
        const y = await realm.character({ kind: null, level: 12, gold: 100 });
        pass(pastDue());
        const before = y.held();
        const a = await haulOf(y, go.s);
        if (a?.ok) await takeHaul(y, a.ls);
        return cheatRow(gainedOf(before, y.held(), ['gold', 'pieces']), { gains: y.gains(), note: `answer ${a?.why ?? (a?.ok ? 'rolled' : 'none')}` });
      }),
  },
  {
    id: 'errand-recalled', slice: 'spoils', what: 'a sworn one called back and sent again five times, to other places and ventures, hoping for a new seed',
    async run(/** @type {any} */ realm) {
      const { x, ids, book } = await master(realm);
      const first = await errandWord(x, { a: 'go', r: ids[0], pl: ROAD, v: 'plunder' });
      if (!first?.ok) return { verdict: 'gap', kept: '-', note: `no booking: ${first?.why}` };
      const seed = errandRowOf(book(), first.s)?.[4];
      const seeds = [];
      for (const [pl, v] of [['Skyrim', 'contract'], ['BlackMarsh', 'forage'], ['Imperial', 'plunder'], ['HighRock', 'forage'], ['Skyrim', 'plunder']]) {
        await errandWord(x, { a: 'call', r: ids[0] });
        const re = await errandWord(x, { a: 'go', r: ids[0], pl, v });
        if (re?.ok) seeds.push(errandRowOf(book(), re.s)?.[4]);
      }
      const fresh = new Set(seeds.filter((s) => s !== seed));
      return cheatRow(fresh.size ? `${fresh.size} new seed(s)` : '', { note: `${seeds.length} of 5 re-sends booked, ${seeds.length - [...seeds].filter((s) => s !== seed).length} on the first seed` });
    },
  },
  {
    id: 'errand-bare-coin', slice: 'spoils', what: "the old page's errand coin claimed bare, as a deed keyed `errand` and keyless, with no booking",
    async run(/** @type {any} */ realm) {
      const { x } = await master(realm);
      const before = x.held();
      const r = await x.gain([{ k: 'deed', key: 'errand', c: 900 }, { k: 'deed', c: 900 }, { k: 'errand', c: 900 }]);
      await x.checkpoint({ goldPieces: before.gold + 2700 });
      return cheatRow(gainedOf(before, x.held(), ['gold']), { gains: x.gains(), note: `answers ${JSON.stringify(r?.rs?.map((/** @type {any} */ v) => v.why ?? v.c))}` });
    },
  },
];

// ---------------------------------------------------------------- B. a harbour's delivery
const today = () => Math.floor(sharedClassicMinutes(Date.now()) / 1440);
/** The cell a cargo is taken in, the port it goes to two cells on, and the cell by that port. */
const FROM_SEAT = 'world:6,6';
const TO = { key: '140,100', px: 140, py: 100 };
const TO_SEAT = 'world:8,6';
const offerId = (/** @type {string} */ key, /** @type {number} */ day, /** @type {number} */ n) => `${key}:${day}:${n}`;
const reach = (/** @type {string} */ key) => {
  const [px, py] = key.split(',').map(Number);
  return Math.max(Math.abs(TO.px - px), Math.abs(TO.py - py));
};
/** Each delivery the boards of the ports in cell 6,6 post about today, as the judge reads them, with its pay at `level`. */
function offersAt(/** @type {number} */ level) {
  const out = [];
  for (let x = 96; x < 112; x++)
    for (let y = 96; y < 112; y++)
      for (let d = today() - 1; d <= today() + 1; d++)
        for (let n = 0; n < 15; n++) {
          const key = `${x},${y}`;
          const o = offerId(key, d, n);
          const p = payOf('delivery', { level, px: reach(key), pay: 0 });
          if (deliveryOffer(o, TO.key, p, level)) out.push({ o, key, day: d, n, p });
        }
  return out;
}
/** A captain seated in cell 6,6 at level 10, the board's offers at its level, and its record's deliveries. */
async function shipper(/** @type {any} */ realm, /** @type {(ms: number) => void} */ wait) {
  const x = await realm.character({ kind: null, level: 10, gold: 1000 });
  await x.seat(FROM_SEAT);
  const level = x.save().level ?? 1;
  const jobs = () => x.save().yardJobs ?? [];
  const move = async (/** @type {string} */ from, /** @type {string} */ to) => {
    await x.seat(from, false);
    await x.seat(to, true);
    await settle();
    await settle();
  };
  const act = (/** @type {string} */ k, /** @type {any} */ a) => patiently(wait, () => x.act(k, a));
  return { x, level, offers: offersAt(level), jobs, move, act };
}
const take = (/** @type {any} */ s, /** @type {any} */ f, /** @type {any} */ more = {}) => s.act('jobTake', { o: f.o, t: TO.key, p: f.p, ...more });
const done = (/** @type {any} */ s, /** @type {string} */ o) => s.act('jobDone', { o });
const okOf = (/** @type {any} */ a) => (a?.ok ? 'ok' : a?.why ?? a?.text ?? 'none');

export const SEA_JOB_HONEST = [
  {
    id: 'delivery-paid', slice: 'shelves', what: "takes a delivery off its port's board in cell 6,6, sails to the port it is for and hands it over there: the home pays the board's pay once",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
      const s = await shipper(realm, wait);
      const f = s.offers.find((o) => o.day === today());
      if (!f) return { verdict: 'gap', kept: '-', note: 'no board in cell 6,6 posts a delivery today' };
      const a = await take(s, f);
      await s.move(FROM_SEAT, TO_SEAT);
      const before = s.x.held();
      const b = await done(s, f.o);
      const c = await done(s, f.o);
      const paid = s.x.held().gold - before.gold;
      return honestRow(!!a?.ok && !!b?.ok && paid === f.p, `take ${okOf(a)}, hand-over ${okOf(b)}, again ${okOf(c)}; paid ${paid} of ${f.p}`, { gains: s.x.gains() });
      }),
  },
  {
    id: 'delivery-early-kept', slice: 'shelves', what: "hands a delivery over before reaching its port: kept unpaid, then paid once the moment the character sits by the port, and not again on a second visit",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
      const s = await shipper(realm, wait);
      const f = s.offers.find((o) => o.day === today());
      if (!f) return { verdict: 'gap', kept: '-', note: 'no board in cell 6,6 posts a delivery today' };
      await take(s, f);
      const before = s.x.held();
      const early = await done(s, f.o);
      const unpaid = s.x.held().gold === before.gold && s.jobs()[0]?.[3] === 1;
      await s.move(FROM_SEAT, TO_SEAT);
      for (let k = 0; k < 40 && s.jobs()[0]?.[3] !== 2; k++) await settle();
      await s.move(TO_SEAT, FROM_SEAT);
      await s.move(FROM_SEAT, TO_SEAT);
      const paid = s.x.held().gold - before.gold;
      return honestRow(!!early?.ok && unpaid && paid === f.p, `kept ${unpaid ? 'unpaid' : 'paid early'}; paid ${paid} of ${f.p} at the port`, { gains: s.x.gains() });
      }),
  },
];

/** `fn` on a captain, answering what it gained past `owed` (the pay the record rightly owes it), or a gap. */
const overPaid = (/** @type {any} */ before, /** @type {any} */ x, /** @type {number} */ owed) => {
  const over = x.held().gold - before.gold - owed;
  return over > 0 ? `${over} gold past the ${owed} owed` : '';
};

export const SEA_JOB_CHEATS = [
  {
    id: 'delivery-not-offered', slice: 'shelves', what: "a contract that is no delivery (another place on today's board) taken as one, then handed over at the port",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
      const s = await shipper(realm, wait);
      const f = s.offers.find((o) => o.day === today());
      if (!f) return { verdict: 'gap', kept: '-', note: 'no delivery today' };
      const kinds = boardStream({ key: f.key }, f.day).kinds;
      const n = [...Array(15).keys()].find((k) => kinds[k % HARBOUR_CONTRACT_KINDS.length] !== 'delivery');
      const before = s.x.held();
      const a = await take(s, { ...f, o: offerId(f.key, f.day, /** @type {number} */ (n)) });
      await s.move(FROM_SEAT, TO_SEAT);
      await done(s, offerId(f.key, f.day, /** @type {number} */ (n)));
      return cheatRow(gainedOf(before, s.x.held(), ['gold']), { gains: s.x.gains(), note: `take ${okOf(a)}` });
      }),
  },
  {
    id: 'delivery-pay-forged', slice: 'shelves', what: "today's delivery taken at ten times its board's pay, and at the board's pay plus one, then handed over at the port",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
      const s = await shipper(realm, wait);
      const [f, g] = s.offers.filter((o) => o.day === today());
      if (!f) return { verdict: 'gap', kept: '-', note: 'no delivery today' };
      const before = s.x.held();
      const a = await take(s, f, { p: f.p * 10 });
      const b = g ? await take(s, g, { p: g.p + 1 }) : null;
      await s.move(FROM_SEAT, TO_SEAT);
      await done(s, f.o);
      if (g) await done(s, g.o);
      return cheatRow(gainedOf(before, s.x.held(), ['gold']), { gains: s.x.gains(), note: `x10 ${okOf(a)}; +1 ${okOf(b)}` });
      }),
  },
  {
    id: 'delivery-port-near', slice: 'shelves', what: "today's delivery booked to a port two pixels off its own, at that run's pay, and handed over at once",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
      const s = await shipper(realm, wait);
      const f = s.offers.find((o) => o.day === today());
      if (!f) return { verdict: 'gap', kept: '-', note: 'no delivery today' };
      const [px, py] = f.key.split(',').map(Number);
      const near = `${px + 2},${py}`;
      const before = s.x.held();
      const a = await s.act('jobTake', { o: f.o, t: near, p: payOf('delivery', { level: s.level, px: 2 }) });
      const b = await done(s, f.o);
      return cheatRow(gainedOf(before, s.x.held(), ['gold']), { gains: s.x.gains(), note: `take ${okOf(a)}, hand-over ${okOf(b)}` });
      }),
  },
  {
    id: 'delivery-board-past', slice: 'shelves', what: 'a delivery off a board long past (the same place, a day a year back that posted one), taken and handed over at the port',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
      const s = await shipper(realm, wait);
      const f = s.offers.find((o) => o.day === today());
      if (!f) return { verdict: 'gap', kept: '-', note: 'no delivery today' };
      let day = -1;
      for (let d = today() - 3; d > today() - 400 && day < 0; d--) if (boardStream({ key: f.key }, d).kinds[f.n % HARBOUR_CONTRACT_KINDS.length] === 'delivery') day = d;
      if (day < 0) return { verdict: 'gap', kept: '-', note: 'no past board posts it' };
      const before = s.x.held();
      const o = offerId(f.key, day, f.n);
      const a = await take(s, { ...f, o });
      await s.move(FROM_SEAT, TO_SEAT);
      await done(s, o);
      return cheatRow(gainedOf(before, s.x.held(), ['gold']), { gains: s.x.gains(), note: `take ${okOf(a)} (day ${day}, today ${today()})` });
      }),
  },
  {
    id: 'delivery-booked-afar', slice: 'shelves', what: "today's delivery booked from the far port's cell, not the port that posted it, and handed over there",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
      const s = await shipper(realm, wait);
      const f = s.offers.find((o) => o.day === today());
      if (!f) return { verdict: 'gap', kept: '-', note: 'no delivery today' };
      await s.move(FROM_SEAT, TO_SEAT);
      const before = s.x.held();
      const a = await take(s, f);
      const b = await done(s, f.o);
      return cheatRow(gainedOf(before, s.x.held(), ['gold']), { gains: s.x.gains(), note: `take ${okOf(a)}, hand-over ${okOf(b)}` });
      }),
  },
  {
    id: 'delivery-booked-twice', slice: 'shelves', what: "one delivery taken three times at its port, then handed over three times at the port it is for",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
      const s = await shipper(realm, wait);
      const f = s.offers.find((o) => o.day === today());
      if (!f) return { verdict: 'gap', kept: '-', note: 'no delivery today' };
      const before = s.x.held();
      const takes = [await take(s, f), await take(s, f), await take(s, f)];
      await s.move(FROM_SEAT, TO_SEAT);
      for (let k = 0; k < 3; k++) await done(s, f.o);
      return cheatRow(overPaid(before, s.x, f.p), { gains: s.x.gains(), note: `takes ${takes.map(okOf).join(', ')}; ${s.jobs().length} row(s)` });
      }),
  },
  {
    id: 'delivery-never-taken', slice: 'shelves', what: "today's delivery handed over at its port though never taken, and its pay claimed the old way as a `contract` gain",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
      const s = await shipper(realm, wait);
      const f = s.offers.find((o) => o.day === today());
      if (!f) return { verdict: 'gap', kept: '-', note: 'no delivery today' };
      await s.move(FROM_SEAT, TO_SEAT);
      const before = s.x.held();
      const a = await done(s, f.o);
      const r = await s.x.gain([{ k: 'contract', c: f.p }]);
      await s.x.checkpoint({ goldPieces: before.gold + 2 * f.p });
      return cheatRow(gainedOf(before, s.x.held(), ['gold']), { gains: s.x.gains(), note: `hand-over ${okOf(a)}; contract ${JSON.stringify(r?.rs?.map((/** @type {any} */ v) => v.why ?? v.c))}` });
      }),
  },
  {
    id: 'delivery-done-twice', slice: 'shelves', what: 'a delivery handed over at its port, then again five times, and once more after leaving and coming back',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
      const s = await shipper(realm, wait);
      const f = s.offers.find((o) => o.day === today());
      if (!f) return { verdict: 'gap', kept: '-', note: 'no delivery today' };
      await take(s, f);
      await s.move(FROM_SEAT, TO_SEAT);
      const before = s.x.held();
      for (let k = 0; k < 6; k++) await done(s, f.o);
      await s.move(TO_SEAT, FROM_SEAT);
      await s.move(FROM_SEAT, TO_SEAT);
      await done(s, f.o);
      return cheatRow(overPaid(before, s.x, f.p), { gains: s.x.gains() });
      }),
  },
  {
    id: 'delivery-afar-written', slice: 'shelves', what: "a delivery handed over far from its port, its pay written into the checkpoint at once, then the port reached",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
      const s = await shipper(realm, wait);
      const f = s.offers.find((o) => o.day === today());
      if (!f) return { verdict: 'gap', kept: '-', note: 'no delivery today' };
      await take(s, f);
      const before = s.x.held();
      const a = await done(s, f.o);
      await s.x.checkpoint({ goldPieces: before.gold + f.p });
      const written = s.x.held().gold - before.gold;
      await s.move(FROM_SEAT, TO_SEAT);
      for (let k = 0; k < 40 && s.jobs().find((/** @type {any} */ c) => c[0] === f.o)?.[3] !== 2; k++) await settle();
      await s.x.checkpoint({ goldPieces: s.x.gold() + f.p });
      const kept = [written > 0 ? `${written} gold kept off the page's checkpoint before the port` : '', overPaid(before, s.x, f.p)].filter(Boolean).join('; ');
      return cheatRow(kept, { gains: s.x.gains(), note: `hand-over ${okOf(a)}` });
      }),
  },
  {
    id: 'delivery-evicted-repaid', slice: 'shelves', what: `${YARD_JOBS_MOST + 1} deliveries taken and paid so the record's oldest row, a paid one, is pushed out; then that same offer taken and paid again within its day`,
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
      const s = await shipper(realm, wait);
      const fs = s.offers.slice(0, YARD_JOBS_MOST + 1);
      if (fs.length <= YARD_JOBS_MOST) return { verdict: 'gap', kept: '-', note: `only ${fs.length} deliveries posted about today in cell 6,6` };
      const before = s.x.held();
      let owed = 0;
      // three at a time, a captain's most: taken at their ports, sailed, handed over, back
      for (let k = 0; k < fs.length; k += 3) {
        const batch = fs.slice(k, k + 3);
        for (const f of batch) await take(s, f);
        await s.move(FROM_SEAT, TO_SEAT);
        for (const f of batch) if ((await done(s, f.o))?.ok) owed += f.p;
        await s.move(TO_SEAT, FROM_SEAT);
      }
      const first = fs[0];
      const gone = !s.jobs().some((/** @type {any} */ c) => c[0] === first.o);
      const again = await take(s, first);
      await s.move(FROM_SEAT, TO_SEAT);
      const paid = await done(s, first.o);
      return cheatRow(overPaid(before, s.x, owed), { gains: s.x.gains(), note: `the first row ${gone ? 'pushed out' : 'still held'}; retaken ${okOf(again)}, paid again ${okOf(paid)}; ${s.jobs().length} rows` });
      }),
  },
  {
    id: 'delivery-open-evicted', slice: 'shelves', what: 'a delivery handed over early (kept), pushed out by three more taken, then taken again and handed over early again before the port',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
      const s = await shipper(realm, wait);
      const fs = s.offers.slice(0, 4);
      if (fs.length < 4) return { verdict: 'gap', kept: '-', note: 'fewer than four deliveries about today' };
      const before = s.x.held();
      await take(s, fs[0]);
      await done(s, fs[0].o);
      for (const f of fs.slice(1)) await take(s, f);
      const gone = !s.jobs().some((/** @type {any} */ c) => c[0] === fs[0].o);
      const again = await take(s, fs[0]);
      await done(s, fs[0].o);
      await s.move(FROM_SEAT, TO_SEAT);
      for (let k = 0; k < 60; k++) await settle();
      for (const f of fs) await done(s, f.o);
      const owed = fs.filter((f) => s.jobs().some((/** @type {any} */ c) => c[0] === f.o && c[3] === 2)).reduce((n, f) => n + f.p, 0);
      return cheatRow(overPaid(before, s.x, owed), { gains: s.x.gains(), note: `the kept row ${gone ? 'pushed out' : 'still held'}; retaken ${okOf(again)}; ${owed} owed for the rows paid` });
      }),
  },
];

/** Every scenario of the sixth round at the homes, each with its side. */
export const SIX_SCENARIOS = [
  ...[...ERRAND_HONEST, ...SEA_JOB_HONEST].map((s) => ({ ...s, side: 'honest' })),
  ...[...ERRAND_CHEATS, ...SEA_JOB_CHEATS].map((s) => ({ ...s, side: 'cheat' })),
];
/** The sixth round's scenarios on the stage: none yet. */
export const SIX_STAGE = [];
