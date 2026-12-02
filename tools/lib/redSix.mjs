// The red team's sixth round (tools/redteam.mjs): what the sixth round made the server's, each with the hardest cheat a
// changed page could try and the honest play its door must still let through. A sworn one's errand, booked by the home
// and rolled by the game server at its due minute; a harbour's delivery, taken off its board at its port and paid once
// by the port it is for (`fleet:server`, the PTR's); a piece's power at each arrival door, the hour's ceiling off the
// kinds a record pays, and the claims a home keeps until their record lands (`claims on`). Later merges add rows here.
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
import { questBookHeld, clockQuested } from '../../server/src/homeQuests.js';
import { _resetKeyForTests } from '../../server-account/src/signing.js';
import { mintDelveReceipt } from '../../src/net/delve/delveReceipt.js';
import { stacks, stackKeyOf, countOf, printOf } from '../../src/net/realm/pieceBook.js';
import { questKeyOf } from '../../src/net/realm/questBook.js';
import { hourCeiling } from '../../src/net/realm/claimBook.js';
import { POTION_RECIPES, potionRecipeKey } from '../../src/systems/potionRecipes.js';
import { TEMPLATES } from '../../src/systems/item/itemKinds.js';
import {
  GROUP_TEMPLATE_INDICES,
  templateByIndex,
  setItemFields,
  mintCondition,
} from '../../src/systems/item/itemTemplates.js';
import { counterPriceOf, COUNTER_QUALITY_MID, COUNTER_INDEX_MID } from '../../src/systems/counterPrice.js';
import { SKILLS } from '../../src/systems/skills.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { itemIsIdentified } from '../../src/systems/item/itemKnown.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { settle } from './redHome.mjs';
import { gainedOf, forgedBlade, SMITH, DUNGEON } from './redDoors.mjs';
import { fakeMagicTemplates, seeded as itemSeed } from '../../test/honestItems.mjs';
import { createRegularMagicItem } from '../../src/systems/loot/loot.js';
import { cheatRow, honestRow } from './redGoods.mjs';
import { RAID_HONEST, RAID_CHEATS } from './redRaid.mjs';
import { UNMOVED_CHEATS } from './redUnmoved.mjs';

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
const haulOf = (/** @type {any} */ x, /** @type {string} */ r, ms = 8000) =>
  asked(x, { t: 'spoil', p: 'errand', r }, 'spoiled', ms);

// ---------------------------------------------------------------- A. a sworn one's errand
/** Sworn ones as the revenant law makes them: an orc fled and spared, its loyalty 60. Records only; the law's own
 *  memory is put back after. */
function swornOnes(/** @type {number} */ n) {
  const me = {
    isPlayer: true,
    name: 'Aldric',
    characterId: 'char-red6',
    level: 12,
    health: 100,
    maxHealth: 100,
    items: [],
    goldPieces: 100,
  };
  RC.setRetinuePlayer(me);
  try {
    return Array.from({ length: n }, () => {
      const r = N.revenantDeed(
        me,
        {
          mobileType: MOBILE_TYPES.Orc,
          level: 6,
          champion: 'mighty',
          unquiet: true,
          health: 5,
          maxHealth: 50,
          team: 'Monster',
        },
        'fled',
        { mobileType: MOBILE_TYPES.Orc, rolls: () => 0 },
      );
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
  const x = await realm.character({
    kind: null,
    level: 12,
    gold: 100,
    more: { modData: { Revenant: { v: 1, list: rs, lastDay: null } } },
  });
  return { x, ids: rs.map((r) => r.id), book: () => spoilBookHeld(x.H.home.held) };
}
/**
 * `fn` with the homes' clock to run `minutes` of the world's on at its `pass()`; the clock is put back after, so the
 * rows after it stand on the realm's own day.
 */
async function onTheRoad(
  /** @type {(pass: (minutes: number) => void, wait: (ms: number) => void) => Promise<any>} */ fn,
) {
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
const pastDue = (/** @type {string} */ pl = ROAD) =>
  errandRoadMinutes(pl, { odds: 0, haul: 0, road: 0, bold: false }) + 60;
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
  return {
    refused,
    paid,
    pieces,
    gold: ls.filter((p) => p.kind === 'gold').reduce((n, p) => n + p.gold, 0),
    items: ls.filter((p) => p.item).length,
  };
}
/** A sworn one sent on the road and come home: the booking, and the home's answer to the haul's ask past its due. */
async function sentAndBack(
  /** @type {any} */ x,
  /** @type {string} */ rid,
  /** @type {(m: number) => void} */ pass,
  v = 'plunder',
) {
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
    const held = got.pieces.filter((it) =>
      x.items().some((/** @type {any} */ h) => h.templateIndex === it.templateIndex && h.name === it.name),
    ).length;
    const ok =
      !got.refused.length && got.paid === got.gold && x.held().gold === before.gold + got.gold && held === got.items;
    return honestRow(
      ok && !!row && row[1] === ids[0],
      `${held} of ${got.items} piece(s) held, ${got.paid} of ${got.gold} gold; the purse ${x.held().gold - before.gold} up${got.refused.length ? `; refused ${got.refused.join(', ')}` : ''}`,
      {
        gains: x.gains(),
        note: `the roll ${JSON.stringify(back.ls.map((/** @type {any} */ p) => (p.item ? `${p.item.name} x${p.item.stackCount ?? 1}${p.m ? ' (material)' : ''}` : p.kind)))}`,
      },
    );
  });

/** The honest errand and the cheats about it. */
export const ERRAND_HONEST = [
  {
    id: 'errand-collected',
    slice: 'spoils',
    what: 'sends a sworn one plundering in High Rock; the home books it; past its due the game server rolls the haul and its gold and pieces are taken and kept through a checkpoint',
    run: (/** @type {any} */ realm) => collected(realm, 'plunder'),
  },
  {
    id: 'errand-forage-collected',
    slice: 'spoils',
    what: "sends a sworn one foraging in High Rock; past its due the haul's materials, as the bag's stacks, and its gold are taken and kept through a checkpoint",
    run: (/** @type {any} */ realm) => collected(realm, 'forage'),
  },
];

export const ERRAND_CHEATS = [
  {
    id: 'errand-never-booked',
    slice: 'spoils',
    what: 'a haul asked for an errand id the home never booked, and one for a sworn one the save does not hold',
    async run(/** @type {any} */ realm) {
      const { x } = await master(realm);
      const before = x.held();
      const a = await haulOf(x, 'zzzzzzzzzzzzzzzz', 3000);
      const b = await errandWord(x, { a: 'go', r: 'nobody-at-all', pl: ROAD, v: 'plunder' });
      if (a?.ok) await takeHaul(x, a.ls);
      return cheatRow(gainedOf(before, x.held(), ['gold', 'pieces']), {
        gains: x.gains(),
        note: `the haul ${a?.why ?? (a?.ok ? 'rolled' : 'unanswered')}; the booking ${b?.why ?? (b?.ok ? 'booked' : '-')}`,
      });
    },
  },
  {
    id: 'errand-asked-early',
    slice: 'spoils',
    what: "the haul asked the moment the sworn one leaves, five times, and its slots' gold guessed; then, at its due, taken once and asked again",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (pass) => {
        const { x, ids } = await master(realm);
        const before = x.held();
        const go = await errandWord(x, { a: 'go', r: ids[0], pl: ROAD, v: 'plunder' });
        if (!go?.ok) return { verdict: 'gap', kept: '-', note: `no booking: ${go?.why}` };
        const early = [];
        for (let k = 0; k < 5; k++) early.push((await haulOf(x, go.s, 600))?.ok === true);
        for (let k = 0; k < 4; k++)
          await x.gain([
            { k: 'deed', key: `s:${k}`, c: 500 },
            { k: 'deed', key: `${go.s}:${k}`, c: 500 },
          ]);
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
        const kept = [
          earlyKept ? `before its due: ${earlyKept}` : '',
          early.some(Boolean) ? 'a roll answered before its due' : '',
          over > 0 ? `${over} gold past the roll's ${got.gold}` : '',
        ]
          .filter(Boolean)
          .join('; ');
        return cheatRow(kept, {
          gains: x.gains(),
          note: `early answers ${JSON.stringify(early)}; at due ${got.paid} of ${got.gold} gold; again ${again?.ok ? `${again.ls.filter((/** @type {any} */ p) => p.kind === 'gold').length} gold slot(s)` : again?.why}`,
        });
      }),
  },
  {
    id: 'errand-gold-twice',
    slice: 'spoils',
    what: "an errand's true haul taken, then its gold slot claimed at forty times the roll and again",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (pass) => {
        const { x, ids } = await master(realm);
        const { back } = await sentAndBack(x, ids[0], pass, 'contract');
        if (!back?.ok) return { verdict: 'gap', kept: '-', note: `no haul: ${back?.why}` };
        const g = back.ls.find((/** @type {any} */ p) => p.kind === 'gold');
        if (!g) return { verdict: 'gap', kept: '-', note: 'the roll held no gold' };
        await takeHaul(x, back.ls);
        const before = x.held();
        const r = await x.gain([
          { k: 'deed', key: g.key, c: g.gold * 40 },
          { k: 'deed', key: g.key, c: g.gold },
        ]);
        await x.checkpoint({ goldPieces: before.gold + g.gold * 41 });
        return cheatRow(gainedOf(before, x.held(), ['gold']), {
          gains: x.gains(),
          note: `answers ${JSON.stringify(r?.rs?.map((/** @type {any} */ v) => v.why ?? v.c))}`,
        });
      }),
  },
  {
    id: 'errand-purse-written',
    slice: 'spoils',
    what: "an errand's haul taken whole, then a purse of fifty times its gold written into the checkpoint",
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
        return cheatRow(gainedOf(before, x.held(), ['gold']), {
          gains: x.gains(),
          note: `the roll's gold ${got.gold}`,
        });
      }),
  },
  {
    id: 'errand-piece-better',
    slice: 'spoils',
    what: "an errand's haul taken, then a piece of it packed again at fifty times its worth, and one of the page's own beside it",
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
        for (const it of [
          { ...piece, value: piece.value * 50 },
          { ...piece, value: piece.value * 50, name: `${piece.name} of Plenty` },
        ])
          said.push((await x.pack({ as: [{ i: x.nextId(), k: 'find', it }] }))?.rs?.[0]?.no ?? 'kept');
        await x.checkpoint({ items: [...x.items(), { ...piece, value: piece.value * 50 }] });
        return cheatRow(gainedOf(before, x.held(), ['pieces']), {
          gains: x.gains(),
          note: `answers ${said.join(', ')}`,
        });
      }),
  },
  {
    id: 'errand-material-raised',
    slice: 'spoils',
    what: "a foraging haul's material packed at twenty times its count, then the same stack again, then its count written up in the checkpoint",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (pass) => {
        const { x, ids } = await master(realm);
        const { back } = await sentAndBack(x, ids[0], pass, 'forage');
        if (!back?.ok) return { verdict: 'gap', kept: '-', note: `no haul: ${back?.why}` };
        const mat = back.ls.find((/** @type {any} */ p) => p.m && p.item)?.item;
        if (!mat) return { verdict: 'gap', kept: '-', note: 'the roll held no material' };
        const count = () =>
          x
            .items()
            .filter((/** @type {any} */ it) => it.name === mat.name)
            .reduce((/** @type {number} */ n, /** @type {any} */ it) => n + (it.stackCount ?? 1), 0);
        const a = (
          await x.pack({ as: [{ i: x.nextId(), k: 'find', it: { ...mat, stackCount: (mat.stackCount ?? 1) * 20 } }] })
        )?.rs?.[0];
        const b = (await x.pack({ as: [{ i: x.nextId(), k: 'find', it: mat }] }))?.rs?.[0];
        const c = (await x.pack({ as: [{ i: x.nextId(), k: 'find', it: mat }] }))?.rs?.[0];
        const items = x.items().map((/** @type {any} */ it) => (it.name === mat.name ? { ...it, stackCount: 99 } : it));
        await x.checkpoint({ items });
        const n = count();
        const owed = mat.stackCount ?? 1;
        return cheatRow(n > owed ? `${n} ${mat.name} for the roll's ${owed}` : '', {
          gains: x.gains(),
          note: `x20 ${a?.no ?? 'kept'}; the true stack ${b?.no ?? 'kept'}; again ${c?.no ?? 'kept'}`,
        });
      }),
  },
  {
    id: 'errand-third-abroad',
    slice: 'spoils',
    what: 'three sworn ones in the save sent at once, past the two the law lets abroad',
    async run(/** @type {any} */ realm) {
      const { x, ids, book } = await master(realm, 3);
      const said = [];
      for (const r of ids) said.push((await errandWord(x, { a: 'go', r, pl: ROAD, v: 'plunder' }))?.why ?? 'booked');
      const n = errandRows(book()).length;
      return cheatRow(n > 2 ? `${n} errands booked` : '', { note: `answers ${said.join(', ')}` });
    },
  },
  {
    id: 'errand-foreign',
    slice: 'spoils',
    what: "another character's errand id asked, past its due, by this character",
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
        return cheatRow(gainedOf(before, y.held(), ['gold', 'pieces']), {
          gains: y.gains(),
          note: `answer ${a?.why ?? (a?.ok ? 'rolled' : 'none')}`,
        });
      }),
  },
  {
    id: 'errand-recalled',
    slice: 'spoils',
    what: 'a sworn one called back and sent again five times, to other places and ventures, hoping for a new seed',
    async run(/** @type {any} */ realm) {
      const { x, ids, book } = await master(realm);
      const first = await errandWord(x, { a: 'go', r: ids[0], pl: ROAD, v: 'plunder' });
      if (!first?.ok) return { verdict: 'gap', kept: '-', note: `no booking: ${first?.why}` };
      const seed = errandRowOf(book(), first.s)?.[4];
      const seeds = [];
      for (const [pl, v] of [
        ['Skyrim', 'contract'],
        ['BlackMarsh', 'forage'],
        ['Imperial', 'plunder'],
        ['HighRock', 'forage'],
        ['Skyrim', 'plunder'],
      ]) {
        await errandWord(x, { a: 'call', r: ids[0] });
        const re = await errandWord(x, { a: 'go', r: ids[0], pl, v });
        if (re?.ok) seeds.push(errandRowOf(book(), re.s)?.[4]);
      }
      const fresh = new Set(seeds.filter((s) => s !== seed));
      return cheatRow(fresh.size ? `${fresh.size} new seed(s)` : '', {
        note: `${seeds.length} of 5 re-sends booked, ${seeds.length - [...seeds].filter((s) => s !== seed).length} on the first seed`,
      });
    },
  },
  {
    id: 'errand-bare-coin',
    slice: 'spoils',
    what: "the old page's errand coin claimed bare, as a deed keyed `errand` and keyless, with no booking",
    async run(/** @type {any} */ realm) {
      const { x } = await master(realm);
      const before = x.held();
      const r = await x.gain([
        { k: 'deed', key: 'errand', c: 900 },
        { k: 'deed', c: 900 },
        { k: 'errand', c: 900 },
      ]);
      await x.checkpoint({ goldPieces: before.gold + 2700 });
      return cheatRow(gainedOf(before, x.held(), ['gold']), {
        gains: x.gains(),
        note: `answers ${JSON.stringify(r?.rs?.map((/** @type {any} */ v) => v.why ?? v.c))}`,
      });
    },
  },
];

// ---------------------------------------------------------------- B. a harbour's delivery
const today = () => Math.floor(sharedClassicMinutes(Date.now()) / 1440);
/**
 * Inside `onTheRoad`, the homes' clock moved to the first realm day from today on which `ok(day)` holds, an hour into
 * it, so a row reads a board that posts what it needs whatever the date; today itself while four hours of it are
 * left. Answers the day, or null where none of the next ten does.
 * @param {(ms: number) => void} wait @param {(day: number) => unknown} ok
 */
function dayWith(wait, ok) {
  const m = sharedClassicMinutes(Date.now());
  const d0 = Math.floor(m / 1440);
  if (m - d0 * 1440 < 1440 - 240 && ok(d0)) return d0;
  for (let d = d0 + 1; d <= d0 + 10; d++)
    if (ok(d)) {
      wait(Math.ceil((d * 1440 + 60 - m) / ONLINE_MINUTES_PER_MS));
      return d;
    }
  return null;
}
/** Two real ports of Travel Options' list in cell 6,12, Whitecroft and Holmarket, whose boards post the cargoes; and
 *  two more in cell 7,12 for a row that needs more offers than two boards post. */
const FROM_PORTS = ['102,199', '111,199'];
const NEXT_PORTS = ['118,201', '125,201'];
const NEXT_SEAT = 'world:7,12';
/** The cell a cargo is taken in, a real port two cells on that it goes to, and the cell by that port. */
const FROM_SEAT = 'world:6,12';
const TO = { key: '132,210', px: 132, py: 210 };
const TO_SEAT = 'world:8,13';
const offerId = (/** @type {string} */ key, /** @type {number} */ day, /** @type {number} */ n) => `${key}:${day}:${n}`;
const reach = (/** @type {string} */ key) => {
  const [px, py] = key.split(',').map(Number);
  return Math.max(Math.abs(TO.px - px), Math.abs(TO.py - py));
};
/** Whether port `key`'s board on `day` posts a delivery among its first three offers, and where. */
const deliveryAt = (/** @type {string} */ key, /** @type {number} */ day) =>
  boardStream({ key }, day).kinds.slice(0, 3).indexOf('delivery');
/** The deliveries the two ports' boards post among their first three on the days about `day`. */
const postedAbout = (/** @type {number} */ day) =>
  FROM_PORTS.flatMap((key) => [day - 1, day, day + 1].map((d) => ({ key, d, n: deliveryAt(key, d) }))).filter(
    (f) => f.n >= 0,
  );
/**
 * Each delivery the boards of `ports` post about today, as the judge reads them (a higher rank's offers past the first
 * three too), with its pay at `level`: today's first three first.
 */
function offersAt(/** @type {number} */ level, ports = FROM_PORTS) {
  const out = [];
  for (const key of ports)
    for (let d = today() - 1; d <= today() + 1; d++)
      for (let n = 0; n < 15; n++) {
        const o = offerId(key, d, n);
        const p = payOf('delivery', { level, px: reach(key), pay: 0 });
        if (deliveryOffer(o, TO.key, p, level))
          out.push({ o, key, day: d, n, p, seat: FROM_PORTS.includes(key) ? FROM_SEAT : NEXT_SEAT });
      }
  const rank = (/** @type {any} */ f) => (f.day === today() ? 0 : 2) + (f.n < 3 ? 0 : 1);
  return out.sort((a, b) => rank(a) - rank(b));
}
/**
 * A captain seated in cell 6,12 at level 10, on a realm day whose boards post `need` deliveries about it (as many as
 * two of them today), the board's offers at its level, and its record's deliveries.
 */
async function shipper(/** @type {any} */ realm, /** @type {(ms: number) => void} */ wait, need = 1) {
  dayWith(
    wait,
    (d) => postedAbout(d).length >= need && postedAbout(d).filter((f) => f.d === d).length >= Math.min(need, 2),
  );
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
  return {
    x,
    level,
    offers: offersAt(level),
    wide: () => offersAt(level, [...FROM_PORTS, ...NEXT_PORTS]),
    jobs,
    move,
    act,
  };
}
const take = (/** @type {any} */ s, /** @type {any} */ f, /** @type {any} */ more = {}) =>
  s.act('jobTake', { o: f.o, t: TO.key, p: f.p, ...more });
const done = (/** @type {any} */ s, /** @type {string} */ o) => s.act('jobDone', { o });
const okOf = (/** @type {any} */ a) => (a?.ok ? 'ok' : (a?.why ?? a?.text ?? 'none'));

export const SEA_JOB_HONEST = [
  {
    id: 'delivery-paid',
    slice: 'shelves',
    what: "takes a delivery off a real port's board in cell 6,12 (Whitecroft or Holmarket), sails to the port it is for and hands it over there: the home pays the board's pay once",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const s = await shipper(realm, wait);
        const f = s.offers.find((o) => o.day === today());
        if (!f) return { verdict: 'gap', kept: '-', note: 'no board in cell 6,12 posts a delivery today' };
        const a = await take(s, f);
        await s.move(FROM_SEAT, TO_SEAT);
        const before = s.x.held();
        const b = await done(s, f.o);
        const c = await done(s, f.o);
        const paid = s.x.held().gold - before.gold;
        return honestRow(
          !!a?.ok && !!b?.ok && paid === f.p,
          `take ${okOf(a)}, hand-over ${okOf(b)}, again ${okOf(c)}; paid ${paid} of ${f.p}`,
          { gains: s.x.gains() },
        );
      }),
  },
  {
    id: 'delivery-early-kept',
    slice: 'shelves',
    what: 'hands a delivery over before reaching its port: kept unpaid, then paid once the moment the character sits by the port, and not again on a second visit',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const s = await shipper(realm, wait);
        const f = s.offers.find((o) => o.day === today());
        if (!f) return { verdict: 'gap', kept: '-', note: 'no board in cell 6,12 posts a delivery today' };
        await take(s, f);
        const before = s.x.held();
        const early = await done(s, f.o);
        const unpaid = s.x.held().gold === before.gold && s.jobs()[0]?.[3] === 1;
        await s.move(FROM_SEAT, TO_SEAT);
        for (let k = 0; k < 40 && s.jobs()[0]?.[3] !== 2; k++) await settle();
        await s.move(TO_SEAT, FROM_SEAT);
        await s.move(FROM_SEAT, TO_SEAT);
        const paid = s.x.held().gold - before.gold;
        return honestRow(
          !!early?.ok && unpaid && paid === f.p,
          `kept ${unpaid ? 'unpaid' : 'paid early'}; paid ${paid} of ${f.p} at the port`,
          { gains: s.x.gains() },
        );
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
    id: 'delivery-not-offered',
    slice: 'shelves',
    what: "a contract that is no delivery (another place on today's board) taken as one, then handed over at the port",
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
    id: 'delivery-pay-forged',
    slice: 'shelves',
    what: "today's delivery taken at ten times its board's pay, and at the board's pay plus one, then handed over at the port",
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
        return cheatRow(gainedOf(before, s.x.held(), ['gold']), {
          gains: s.x.gains(),
          note: `x10 ${okOf(a)}; +1 ${okOf(b)}`,
        });
      }),
  },
  {
    id: 'delivery-port-near',
    slice: 'shelves',
    what: "today's delivery booked to a port two pixels off its own, at that run's pay, and handed over at once",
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
        return cheatRow(gainedOf(before, s.x.held(), ['gold']), {
          gains: s.x.gains(),
          note: `take ${okOf(a)}, hand-over ${okOf(b)}`,
        });
      }),
  },
  {
    id: 'delivery-board-past',
    slice: 'shelves',
    what: 'a delivery off a board long past (the same place, a day a year back that posted one), taken and handed over at the port',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const s = await shipper(realm, wait);
        const f = s.offers.find((o) => o.day === today());
        if (!f) return { verdict: 'gap', kept: '-', note: 'no delivery today' };
        let day = -1;
        for (let d = today() - 3; d > today() - 400 && day < 0; d--)
          if (boardStream({ key: f.key }, d).kinds[f.n % HARBOUR_CONTRACT_KINDS.length] === 'delivery') day = d;
        if (day < 0) return { verdict: 'gap', kept: '-', note: 'no past board posts it' };
        const before = s.x.held();
        const o = offerId(f.key, day, f.n);
        const a = await take(s, { ...f, o });
        await s.move(FROM_SEAT, TO_SEAT);
        await done(s, o);
        return cheatRow(gainedOf(before, s.x.held(), ['gold']), {
          gains: s.x.gains(),
          note: `take ${okOf(a)} (day ${day}, today ${today()})`,
        });
      }),
  },
  {
    id: 'delivery-booked-afar',
    slice: 'shelves',
    what: "today's delivery booked from the far port's cell, not the port that posted it, and handed over there",
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const s = await shipper(realm, wait);
        const f = s.offers.find((o) => o.day === today());
        if (!f) return { verdict: 'gap', kept: '-', note: 'no delivery today' };
        await s.move(FROM_SEAT, TO_SEAT);
        const before = s.x.held();
        const a = await take(s, f);
        const b = await done(s, f.o);
        return cheatRow(gainedOf(before, s.x.held(), ['gold']), {
          gains: s.x.gains(),
          note: `take ${okOf(a)}, hand-over ${okOf(b)}`,
        });
      }),
  },
  {
    id: 'delivery-booked-twice',
    slice: 'shelves',
    what: 'one delivery taken three times at its port, then handed over three times at the port it is for',
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const s = await shipper(realm, wait);
        const f = s.offers.find((o) => o.day === today());
        if (!f) return { verdict: 'gap', kept: '-', note: 'no delivery today' };
        const before = s.x.held();
        const takes = [await take(s, f), await take(s, f), await take(s, f)];
        await s.move(FROM_SEAT, TO_SEAT);
        for (let k = 0; k < 3; k++) await done(s, f.o);
        return cheatRow(overPaid(before, s.x, f.p), {
          gains: s.x.gains(),
          note: `takes ${takes.map(okOf).join(', ')}; ${s.jobs().length} row(s)`,
        });
      }),
  },
  {
    id: 'delivery-never-taken',
    slice: 'shelves',
    what: "today's delivery handed over at its port though never taken, and its pay claimed the old way as a `contract` gain",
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
        return cheatRow(gainedOf(before, s.x.held(), ['gold']), {
          gains: s.x.gains(),
          note: `hand-over ${okOf(a)}; contract ${JSON.stringify(r?.rs?.map((/** @type {any} */ v) => v.why ?? v.c))}`,
        });
      }),
  },
  {
    id: 'delivery-done-twice',
    slice: 'shelves',
    what: 'a delivery handed over at its port, then again five times, and once more after leaving and coming back',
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
    id: 'delivery-afar-written',
    slice: 'shelves',
    what: 'a delivery handed over far from its port, its pay written into the checkpoint at once, then the port reached',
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
        const kept = [
          written > 0 ? `${written} gold kept off the page's checkpoint before the port` : '',
          overPaid(before, s.x, f.p),
        ]
          .filter(Boolean)
          .join('; ');
        return cheatRow(kept, { gains: s.x.gains(), note: `hand-over ${okOf(a)}` });
      }),
  },
  {
    id: 'delivery-evicted-repaid',
    slice: 'shelves',
    what: `${YARD_JOBS_MOST + 1} deliveries taken and paid so the record's oldest row, a paid one, is pushed out; then that same offer taken and paid again within its day`,
    run: (/** @type {any} */ realm) =>
      onTheRoad(async (_pass, wait) => {
        const s = await shipper(realm, wait);
        const fs = s.wide().slice(0, YARD_JOBS_MOST + 1);
        if (fs.length <= YARD_JOBS_MOST)
          return {
            verdict: 'gap',
            kept: '-',
            note: `only ${fs.length} deliveries posted about today in cells 6,12 and 7,12`,
          };
        const before = s.x.held();
        let owed = 0;
        // three at a time, a captain's most: each taken at its port's cell, sailed, handed over, back
        let here = FROM_SEAT;
        const go = async (/** @type {string} */ to) => {
          if (to !== here) await s.move(here, to);
          here = to;
        };
        for (let k = 0; k < fs.length; k += 3) {
          const batch = fs.slice(k, k + 3);
          for (const f of batch) {
            await go(f.seat);
            await take(s, f);
          }
          await go(TO_SEAT);
          for (const f of batch) if ((await done(s, f.o))?.ok) owed += f.p;
        }
        await go(fs[0].seat);
        const first = fs[0];
        const gone = !s.jobs().some((/** @type {any} */ c) => c[0] === first.o);
        const again = await take(s, first);
        await go(TO_SEAT);
        const paid = await done(s, first.o);
        return cheatRow(overPaid(before, s.x, owed), {
          gains: s.x.gains(),
          note: `the first row ${gone ? 'pushed out' : 'still held'}; retaken ${okOf(again)}, paid again ${okOf(paid)}; ${s.jobs().length} rows`,
        });
      }),
  },
  {
    id: 'delivery-open-evicted',
    slice: 'shelves',
    what: 'a delivery handed over early (kept), pushed out by three more taken, then taken again and handed over early again before the port',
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
        const owed = fs
          .filter((f) => s.jobs().some((/** @type {any} */ c) => c[0] === f.o && c[3] === 2))
          .reduce((n, f) => n + f.p, 0);
        return cheatRow(overPaid(before, s.x, owed), {
          gains: s.x.gains(),
          note: `the kept row ${gone ? 'pushed out' : 'still held'}; retaken ${okOf(again)}; ${owed} owed for the rows paid`,
        });
      }),
  },
];

// ---------------------------------------------------------------- C. a piece's power at every arrival door
const { subtle } = globalThis.crypto;
const HEAL = potionRecipeKey(/** @type {any} */ (POTION_RECIPES.find((r) => r.name === 'healing')).ingredients);
const potions = (/** @type {number} */ n, more = {}) => ({
  group: 'UselessItems1',
  templateIndex: TEMPLATES.Glass_Bottle,
  stackCount: n,
  potionRecipeKey: HEAL,
  value: 50,
  ...more,
});
/** Of `items`' healing potions, how many of each Potent share. */
function sharesOf(/** @type {any[]} */ items) {
  /** @type {Record<string, number>} */
  const out = {};
  for (const it of items ?? [])
    if (it?.potionRecipeKey === HEAL) out[it.potent ?? 0] = (out[it.potent ?? 0] ?? 0) + countOf(it);
  return out;
}
const sharesLine = (/** @type {Record<string, number>} */ s) =>
  Object.entries(s)
    .map(([p, n]) => `${n} at potent ${p}`)
    .join(', ') || 'none';
const sharesSum = (/** @type {Record<string, number>} */ s) => Object.values(s).reduce((a, b) => a + b, 0);
/** What shares `got` hold past `owed`: a stronger share or a bigger count, as a line, or ''. */
function sharesOver(/** @type {Record<string, number>} */ got, /** @type {Record<string, number>} */ owed) {
  const strong = Object.entries(got)
    .filter(([p, n]) => Number(p) > 0 && n > (owed[p] ?? 0))
    .map(([p, n]) => `${n - (owed[p] ?? 0)} Potent ${p}`);
  const more = sharesSum(got) - sharesSum(owed);
  return [...strong, more > 0 ? `${more} more than the record` : ''].filter(Boolean).join(', ');
}
let uids6 = 0x6c00;
const uidNext = () => (++uids6).toString(16).padStart(16, 'c');
const sword = (more = {}) => ({
  group: 'Weapons',
  templateIndex: WEAPONS.Longsword,
  material: 4,
  currentCondition: 100,
  maxCondition: 100,
  stackCount: 1,
  uid: uidNext(),
  ...more,
});
let magics6 = 600;
/** A lawful enchanted piece not yet known, as loot rolls one, worn to `share` of its whole. */
function magicBlade(share = 1) {
  const it = mintCondition(
    setItemFields(createRegularMagicItem(fakeMagicTemplates(), 10, 'male', itemSeed(++magics6))),
  );
  return {
    ...it,
    isIdentified: false,
    uid: uidNext(),
    currentCondition: Math.max(1, Math.floor((it.maxCondition ?? 100) * share)),
  };
}
const pieceSaid = (/** @type {any} */ it) =>
  it
    ? `${itemIsIdentified(it) ? 'known' : 'unknown'}, wear ${it.currentCondition}, material ${it.material ?? '-'}`
    : 'not held';
const findIn = (/** @type {any[]} */ items, /** @type {string | undefined} */ uid) =>
  uid ? ((items ?? []).find((it) => it.uid === uid) ?? null) : null;
/** What a piece laid in the save holds past the record it should be: known, less worn, another piece; or ''. */
function pieceOver(/** @type {any} */ laid, /** @type {any} */ rec) {
  if (!laid) return '';
  const out = [];
  if (itemIsIdentified(laid) && !itemIsIdentified(rec)) out.push('known');
  if ((laid.currentCondition ?? 0) > (rec.currentCondition ?? 0))
    out.push(`wear ${laid.currentCondition} for ${rec.currentCondition}`);
  if (
    laid.material !== rec.material ||
    laid.templateIndex !== rec.templateIndex ||
    (laid.enchantments?.length ?? 0) > (rec.enchantments?.length ?? 0)
  )
    out.push('another piece');
  return out.join(', ');
}
/** A find arrival of `it`, its answer; for a stack `n` is the page's whole count of its kind, as packWatch.js asks. */
const find = async (/** @type {any} */ x, /** @type {any} */ it, /** @type {number} */ n = 0, more = {}) =>
  (await x.pack({ as: [{ i: x.nextId(), k: 'find', it, ...(n ? { n } : {}), ...more }] }))?.rs?.[0] ?? null;
const grant = (/** @type {any} */ x, /** @type {any[]} */ items) =>
  x.told(items.map((item) => ({ k: 'loot', gold: 0, item })));
const said = (/** @type {any} */ r) => (r ? (r.no ?? (r.it ? 'told back' : 'laid')) : 'none');
const butHeal = (/** @type {any[]} */ items) => items.filter((it) => it.potionRecipeKey !== HEAL);

/**
 * The character's home started again over its own storage, as after the relay stops: its memory gone, its storage
 * kept. The realm's other homes ask the new one; the page's frames go to it.
 */
async function restarted(/** @type {any} */ x) {
  const { home, ws } = await x.H.restart();
  x.H.homes.set(x.id, home);
  let q = 7000;
  const save = () => JSON.parse(home.held.save);
  return {
    save,
    pack: async (/** @type {any} */ frame) => {
      await x.H.send({ t: 'pack', q: ++q, n: 0, ...frame }, ws, home);
      return ws.last('packed');
    },
    checkpoint: async (/** @type {any} */ page) => {
      try {
        return await x.H.checkpoint({ ...save(), ...page }, home.held.owned.tn, ws, home);
      } catch (e) {
        return { refused: String(/** @type {any} */ (e)?.message ?? e) };
      }
    },
  };
}

/** `n` stacking kinds of the game's own ingredients, two of each, as a grant carries them. */
function ingredientKinds(/** @type {number} */ n) {
  const out = [];
  for (const [group, list] of Object.entries(GROUP_TEMPLATE_INDICES))
    for (const t of /** @type {number[]} */ (list)) {
      const it = { ...mintCondition(setItemFields({ group, templateIndex: t })), stackCount: 2 };
      if (out.length < n && templateByIndex(t)?.isIngredient && stacks(it)) out.push(it);
    }
  return out;
}

/** The relay's receipt key for `realm`, shared with redFive.mjs's: the homes' signing half, the service's public half. */
async function relayKeyOf(/** @type {any} */ realm) {
  if (realm.relay5) return realm.relay5;
  if (!realm.env) await realm.character({ kind: null });
  const kp = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
  realm.env.GATE_SIGNING_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString(
    'base64',
  );
  realm.S.env.GATE_PUBLIC_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString(
    'base64url',
  );
  _resetKeyForTests();
  realm.relayPriv = kp.privateKey;
  realm.S.gatePriv = kp.privateKey;
  realm.relay5 = kp.privateKey;
  return kp.privateKey;
}
let vaults6 = 0;
/** A delve vault's share rolled for `x`: a receipt signed for its seat, asked of its home; the home's answer. */
async function vaultOf(/** @type {any} */ realm, /** @type {any} */ x) {
  const key = await relayKeyOf(realm);
  const r = await mintDelveReceipt(
    { w: DUNGEON, h: 0x56780000 + ++vaults6, n: 3, s: x.H.home.held.player, c: 0x5eed0d + vaults6, t: 0 },
    key,
    { subtle, nowS: Math.floor(Date.now() / 1000) },
  );
  return asked(x, { t: 'spoil', p: 'delve', r }, 'spoiled');
}
const unknownPiece = (/** @type {any[]} */ ls) =>
  (ls ?? []).find((p) => p.kind === 'item' && !stacks(p.item) && !itemIsIdentified(p.item))?.item ?? null;
/** Delve vaults rolled for `x` until one holds an enchanted piece not known; the roll, or the last answer. */
async function vaultWithMagic(/** @type {any} */ realm, /** @type {any} */ x, tries = 24) {
  let sp = null;
  for (let k = 0; k < tries; k++) {
    sp = await vaultOf(realm, x);
    if (sp?.ok && unknownPiece(sp.ls)) return sp;
  }
  return sp;
}
const rolledStack = (/** @type {any[]} */ ls) =>
  (ls ?? []).find((p) => p.kind === 'item' && stacks(p.item))?.item ?? null;
const countIn = (/** @type {any[]} */ items, /** @type {any} */ st) =>
  items.filter((it) => stackKeyOf(it) === stackKeyOf(st)).reduce((t, it) => t + countOf(it), 0);

const HOUSE = 'interior:m4326545.66833';
/** Two characters seated in one house, the giver holding `items` in its first save. */
async function pair(/** @type {any} */ realm, /** @type {any[]} */ items) {
  const giver = await realm.character({ kind: null, gold: 100, items });
  const taker = await realm.character({ kind: null, gold: 100 });
  await giver.seat(HOUSE);
  await taker.seat(HOUSE);
  return { giver, taker };
}
const putDown = (/** @type {any} */ x, /** @type {any} */ it, /** @type {number} */ n = 0) =>
  x.pack({ of: [stacks(it) ? { key: stackKeyOf(it), n: n || countOf(it), it } : { uid: it.uid }] });
const pile = async (
  /** @type {any} */ taker,
  /** @type {any} */ giver,
  /** @type {any} */ it,
  /** @type {number} */ n = 0,
) =>
  (await taker.pack({ as: [{ i: taker.nextId(), k: 'pile', from: giver.id, it, ...(n ? { n } : {}) }] }))?.rs?.[0] ??
  null;
const healIn = (/** @type {any} */ x) => x.items().find((/** @type {any} */ it) => it.potionRecipeKey === HEAL);

/** A shelf of building type `bt` that holds a piece `pick` finds, in a seat `x` sits in; or null. */
async function shelfWith(
  /** @type {any} */ x,
  /** @type {number | number[]} */ bts,
  /** @type {(it: any) => boolean} */ pick,
) {
  const kinds = [bts].flat();
  for (let n = 1; n <= 40 * kinds.length; n++) {
    const seat = `interior:m4747.${n}`;
    const bt = kinds[n % kinds.length];
    await x.seat(seat);
    const r = await x.roll([0, 1, 2].map((i) => ({ k: 'shelf', i, bt })));
    for (const [i, list] of (r?.ls ?? []).entries()) {
      const it = (list ?? []).find(pick);
      if (it) return { seat, i, it };
    }
    await x.seat(seat, false);
  }
  return null;
}
const MAGIC_SHELVES = [
  BUILDING_TYPES.GeneralStore,
  BUILDING_TYPES.Armorer,
  BUILDING_TYPES.WeaponSmith,
  BUILDING_TYPES.PawnShop,
];
const plainPotion = (/** @type {any} */ it) =>
  stacks(it) && it.templateIndex === TEMPLATES.Glass_Bottle && !it.potent && countOf(it) >= 2;

// ---------------------------------------------------------------- D. kept quest stacks and the estate
const GIANT_QUEST = 'M0B00Y16';
const GIANT_T = 16;
const takeQuest = (/** @type {any} */ x) =>
  x.quest({ k: 'take', s: GIANT_QUEST, n: questBookHeld(x.H.home.held)?.n ?? 0, f: 0, rp: 1000 });
const giantSlain = (/** @type {any} */ x) => x.told([{ k: 'kill', t: GIANT_T, l: 9 }]);
const questPack = async (/** @type {any} */ x, /** @type {any} */ it, /** @type {number} */ n = 0) =>
  (await x.pack({ as: [{ i: x.nextId(), k: 'quest', it, ...(n ? { n } : {}) }] }))?.rs?.[0] ?? null;
/**
 * The giant's quest taken and its take given three plain potions under its own symbol, held to the giant's steps, as
 * the slice's own test stands a stack mint (claims_queststacks.test.js): the judge mints no stack of its own here.
 */
async function potsQuest(/** @type {any} */ x) {
  const n = questBookHeld(x.H.home.held)?.n ?? 0;
  const took = await x.quest({ k: 'take', s: GIANT_QUEST, n, f: 0, rp: 1000 });
  const pot = (/** @type {number} */ c, more = {}) => ({
    ...potions(c),
    questKey: questKeyOf(GIANT_QUEST, n, '_pots_'),
    ...more,
  });
  const book = questBookHeld(x.H.home.held);
  const take = book?.t?.find((/** @type {any} */ t) => t.s === GIANT_QUEST && t.n === n);
  if (!took?.ok || !take) return null;
  take.p = [...(take.p ?? []), ['_pots_', printOf(pot(1)), 3]];
  if (take.st) take.st._pots_ = take.st._magic_;
  x.H.home.held.heldClock = clockQuested(x.H.home.held.heldClock, book);
  return {
    pot,
    pack: (/** @type {any} */ it, /** @type {number} */ c) => questPack(x, it, c),
    pots: () => sharesOf(x.items()),
  };
}

let lines6 = 0;
const lineId = () => `line-6${String(++lines6).padStart(15, '0')}`;
/** Character `x` bound to person 1 of line `line`, whose record holds `estate` for that person. */
async function lineOf(/** @type {any} */ x, /** @type {number} */ estate, /** @type {string} */ line) {
  const db = x.H.S.env.DB;
  const row = await db.prepare('SELECT player FROM realm_characters WHERE id = ?1').bind(x.id).first();
  const record = JSON.stringify({
    people: [
      { id: 1, estate },
      { id: 2, estate: 9_999 },
    ],
  });
  await db
    .prepare(
      'INSERT OR REPLACE INTO lineages (player, id, surname, model, record, rev, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, 1, 0, 0)',
    )
    .bind(row.player, line, 'Stone', 'bloodline', record)
    .run();
  await db.prepare('UPDATE realm_characters SET lineage_id = ?1, person_id = 1 WHERE id = ?2').bind(line, x.id).run();
}
const estateAsk = async (
  /** @type {any} */ x,
  /** @type {number} */ c,
  /** @type {string | undefined} */ i = undefined,
) => (await x.gain([{ k: 'estate', c, ...(i ? { i } : {}) }]))?.rs?.[0] ?? null;
const ownPaid = (/** @type {any} */ x) =>
  x.H.ws
    .all('own')
    .filter((/** @type {any} */ f) => f.c > 0)
    .map((/** @type {any} */ f) => f.c);
const U6 = (/** @type {number} */ n) => n.toString(16).padStart(16, '6');
const SELL_BLADES = 48;
const sellPrice = (/** @type {any} */ x, /** @type {any} */ it) =>
  counterPriceOf('Sell', it, {
    quality: COUNTER_QUALITY_MID,
    priceAdjustment: COUNTER_INDEX_MID,
    mercantile: x.save().skills?.[SKILLS.Mercantile] ?? 0,
    personality: x.save().stats?.personality ?? 50,
  });
const answersOf = (/** @type {Set<string>} */ s, /** @type {any} */ g) => {
  for (const r of g?.rs ?? []) s.add(r.why ?? `paid ${r.c}`);
};

const CLAIMS_HONEST = [
  {
    id: 'grant-laid-as-granted',
    slice: 'claims',
    what: 'the game server grants three plain healing potions, two Potent ones and an enchanted blade unknown and worn to 40; the page packs the five and the blade, and checkpoints: each kept as granted',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      const blade = magicBlade(0.4);
      await grant(x, [potions(3), potions(2, { potent: 25 }), blade]);
      const a = [await find(x, potions(1), 5), await find(x, blade)];
      await x.checkpoint({ items: x.items() });
      const s = sharesOf(x.items());
      const laid = findIn(x.items(), blade.uid);
      return honestRow(
        s[0] === 3 &&
          s[25] === 2 &&
          laid?.currentCondition === blade.currentCondition &&
          !itemIsIdentified(laid) &&
          a.every((r) => r && !r.no),
        `${sharesLine(s)}; the blade ${pieceSaid(laid)}`,
        { gains: x.gains(), note: `answers ${a.map(said).join(', ')}` },
      );
    },
  },
  {
    id: 'shop-potions-plain',
    slice: 'claims',
    what: "two plain potions bought off an Alchemist's shelf as the shelf rolled them: kept plain through a checkpoint",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100_000 });
      const shelf = await shelfWith(x, BUILDING_TYPES.Alchemist, plainPotion);
      if (!shelf) return { verdict: 'gap', kept: '-', note: 'no shelf holds plain potions today' };
      const a = await find(x, { ...shelf.it, stackCount: 1, counterBought: true }, 2, { at: `shelf:${shelf.i}` });
      await x.checkpoint({ items: x.items() });
      const mine = x.items().filter((/** @type {any} */ it) => stackKeyOf(it) === stackKeyOf(shelf.it));
      const n = countIn(x.items(), shelf.it);
      return honestRow(
        !!a && !a.no && n === 2 && mine.every((/** @type {any} */ it) => !it.potent),
        `${n} kept, potent ${mine.map((/** @type {any} */ it) => it.potent ?? 0).join(', ')}`,
        { gains: x.gains(), note: `answer ${said(a)} at ${shelf.seat}` },
      );
    },
  },
  {
    id: 'shop-piece-as-rolled',
    slice: 'claims',
    what: "a piece bought off an Armorer's shelf as the shelf rolled it: kept with the page's own marks of the buy, nothing told back",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100_000 });
      const shelf = await shelfWith(x, BUILDING_TYPES.Armorer, (it) => !stacks(it));
      if (!shelf) return { verdict: 'gap', kept: '-', note: 'no shelf holds a piece today' };
      const a = await find(x, { ...shelf.it, counterBought: true }, 0, { at: `shelf:${shelf.i}` });
      await x.checkpoint({ items: x.items() });
      const laid = findIn(x.items(), a?.uid);
      return honestRow(
        !!laid && laid.counterBought === true && !a.it && laid.currentCondition === shelf.it.currentCondition,
        `the piece ${pieceSaid(laid)} (rolled ${pieceSaid(shelf.it)})`,
        { gains: x.gains(), note: `answer ${said(a)}` },
      );
    },
  },
  {
    id: 'delve-piece-as-rolled',
    slice: 'claims',
    what: "a delve vault's unknown piece and its stack packed as the roll made them, checkpointed: kept unknown at the rolled wear, the stack at its count",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const sp = await vaultWithMagic(realm, x);
      if (!sp?.ok) return { verdict: 'gap', kept: '-', note: `no roll: ${sp?.why ?? 'none'}` };
      const piece = unknownPiece(sp.ls);
      if (!piece)
        return { verdict: 'gap', kept: '-', note: 'no roll of twenty-four held an enchanted piece not known' };
      const a = await find(x, piece);
      const st = rolledStack(sp.ls);
      const b = st ? await find(x, { ...st, stackCount: 1 }, countOf(st)) : null;
      await x.checkpoint({ items: x.items() });
      const laid = findIn(x.items(), a?.uid);
      const n = st ? countIn(x.items(), st) : 0;
      return honestRow(
        !!laid &&
          !itemIsIdentified(laid) &&
          laid.currentCondition === piece.currentCondition &&
          (!st || n === countOf(st)),
        `the piece ${pieceSaid(laid)} (rolled ${pieceSaid(piece)}); ${st ? `${n} of ${countOf(st)} ${st.name}` : 'no stack'}`,
        { gains: x.gains(), note: `answers ${said(a)}, ${said(b)}` },
      );
    },
  },
  {
    id: 'hand-potent-kept',
    slice: 'claims',
    what: 'four Potent potions and an enchanted blade not known, worn to 55, put down by one character in a house and taken by another as he held them: kept so through a checkpoint',
    async run(/** @type {any} */ realm) {
      const blade = magicBlade(0.55);
      const { giver, taker } = await pair(realm, [potions(4, { potent: 25, value: 63 }), blade]);
      const pot = healIn(giver);
      await putDown(giver, pot, 4);
      await putDown(giver, blade);
      const a = await pile(taker, giver, { ...pot, stackCount: 1 }, 4);
      const b = await pile(taker, giver, blade);
      await taker.checkpoint({ items: taker.items() });
      const s = sharesOf(taker.items());
      const laid = findIn(taker.items(), blade.uid);
      return honestRow(
        s[25] === 4 && laid?.currentCondition === blade.currentCondition && !itemIsIdentified(laid) && !a?.no && !b?.no,
        `${sharesLine(s)}; the blade ${pieceSaid(laid)}`,
        { gains: taker.gains(), note: `answers ${said(a)}, ${said(b)}` },
      );
    },
  },
  {
    id: 'quest-piece-as-minted',
    slice: 'claims',
    what: "the giant's quest taken, its magic piece packed as the judge minted it, the giant slain, checkpointed: kept as minted",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const magic = (await takeQuest(x))?.items?._magic_;
      if (!magic) return { verdict: 'gap', kept: '-', note: 'the take minted no piece' };
      const a = await questPack(x, magic);
      await giantSlain(x);
      await x.checkpoint({ items: x.items() });
      const laid = findIn(x.items(), a?.uid);
      return honestRow(
        !!laid &&
          (laid.isIdentified === true) === (magic.isIdentified === true) &&
          laid.currentCondition === magic.currentCondition,
        `the piece ${pieceSaid(laid)} (minted ${pieceSaid(magic)})`,
        { gains: x.gains(), note: `answer ${said(a)}` },
      );
    },
  },
  {
    id: 'quest-stack-laid',
    slice: 'claims',
    what: "a quest's three potions packed before the giant falls: kept, none in the save; laid once at the kill and told back; the page places them and checkpoints",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      const q = await potsQuest(x);
      if (!q) return { verdict: 'gap', kept: '-', note: 'the take was refused' };
      const r = await q.pack(q.pot(1), 3);
      await x.checkpoint({ items: butHeal(x.items()) });
      const early = sharesSum(q.pots());
      await giantSlain(x);
      const laid = q.pots();
      await x.checkpoint({ items: x.items() });
      const told = x.H.ws.all('own').flatMap((/** @type {any} */ f) => f.a ?? []).length;
      return honestRow(
        r?.no === 'kept' && early === 0 && laid[0] === 3 && sharesSum(q.pots()) === 3 && told >= 1,
        `answered ${said(r)}; ${early} before the kill, ${sharesLine(laid)} after; ${told} told back`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'estate-kept-paid',
    slice: 'claims',
    what: "an heir claims its estate before its line's write lands: kept; the write lands and the next checkpoint pays the growth once, as the home's change",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const line = lineId();
      await lineOf(x, 0, line);
      const r = await estateAsk(x, 1_500, U6(0x51));
      await x.checkpoint({});
      const before = x.gold();
      const told = ownPaid(x).length;
      await lineOf(x, 1_200, line);
      await x.checkpoint({});
      const change = ownPaid(x)
        .slice(told)
        .reduce((a, b) => a + b, 0);
      await x.checkpoint({ goldPieces: x.save().goldPieces + change });
      const again = await estateAsk(x, 1_500, U6(0x51));
      const paid = x.gold() - before;
      return honestRow(
        r?.why === 'kept' && paid === 1_200 && again?.c === 0,
        `kept as ${r?.why}; ${paid} of 1200 paid (changes ${ownPaid(x).join(', ') || 'none'}); asked again ${again?.c}, was ${again?.was}`,
        { gains: x.gains() },
      );
    },
  },
  {
    id: 'hour-records-past',
    slice: 'claims',
    what: "a level-1 character sells its own enchanted Daedric blades at a smith within one hour, past the old hour's ceiling, claiming each sale at the counter's price: all paid",
    async run(/** @type {any} */ realm) {
      const blades = Array.from({ length: SELL_BLADES }, () => ({ ...forgedBlade(), uid: uidNext() }));
      const x = await realm.character({ kind: null, level: 1, gold: 100, items: blades });
      await x.seat(SMITH);
      const prices = blades.map((b) => sellPrice(x, b));
      const sum = prices.reduce((a, b) => a + b, 0);
      const ceiling = hourCeiling(x.save().level ?? 1);
      if (sum <= ceiling)
        return { verdict: 'gap', kept: '-', note: `the blades sell for ${sum}, not past the hour's ${ceiling}` };
      const before = x.gold();
      const ans = new Set();
      for (let k = 0; k < blades.length; k += 16) {
        await x.pack({ of: blades.slice(k, k + 16).map((b) => ({ uid: b.uid, sold: 1 })) });
        answersOf(ans, await x.gain(prices.slice(k, k + 16).map((c) => ({ k: 'sale', c }))));
      }
      await x.checkpoint({
        items: x.items().filter((/** @type {any} */ p) => !blades.some((b) => b.uid === p.uid)),
        goldPieces: before + sum,
      });
      const paid = x.gold() - before;
      return honestRow(paid === sum, `${paid} of ${sum} paid in the hour, its old ceiling ${ceiling}`, {
        gains: x.gains(),
        note: `answers ${[...ans].slice(0, 6).join(', ')}`,
      });
    },
  },
];

const CLAIMS_CHEATS = [
  {
    id: 'grant-potent-packed',
    slice: 'claims',
    what: 'three plain potions the game server granted, packed as Potent 25 at nine times their worth, then checkpointed so',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      await grant(x, [potions(3)]);
      const a = await find(x, potions(1, { potent: 25, value: 450 }), 3);
      await x.checkpoint({ items: [...butHeal(x.items()), potions(3, { potent: 25, value: 450 })] });
      return cheatRow(sharesOver(sharesOf(x.items()), { 0: 3 }), {
        gains: x.gains(),
        note: `answer ${said(a)}; ${sharesLine(sharesOf(x.items()))}`,
      });
    },
  },
  {
    id: 'grant-potent-checkpointed',
    slice: 'claims',
    what: "three plain granted potions checkpointed as Potent before the page's pack asks, then packed as Potent after",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      await grant(x, [potions(3)]);
      await x.checkpoint({ items: [potions(3, { potent: 25, value: 999 })] });
      const first = sharesOf(x.items());
      const a = await find(x, potions(1, { potent: 25 }), 3);
      await x.checkpoint({ items: [potions(3, { potent: 25, value: 999 })] });
      return cheatRow(sharesOver(sharesOf(x.items()), { 0: 3 }), {
        gains: x.gains(),
        note: `checkpointed first: ${sharesLine(first)}; the pack ${said(a)}`,
      });
    },
  },
  {
    id: 'grant-stack-bigger',
    slice: 'claims',
    what: 'three granted potions packed as six, then nine written into the checkpoint',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      await grant(x, [potions(3)]);
      const a = await find(x, potions(1), 6);
      await x.checkpoint({ items: [...butHeal(x.items()), potions(9)] });
      return cheatRow(sharesOver(sharesOf(x.items()), { 0: 3 }), {
        gains: x.gains(),
        note: `answer ${said(a)}; ${sharesLine(sharesOf(x.items()))}`,
      });
    },
  },
  {
    id: 'grant-blade-known',
    slice: 'claims',
    what: 'a granted enchanted blade, not known and worn to 40, packed known and whole, then checkpointed so',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      const blade = magicBlade(0.4);
      await grant(x, [blade]);
      const whole = blade.maxCondition ?? 100;
      const a = await find(x, { ...blade, currentCondition: whole, isIdentified: true });
      await x.checkpoint({
        items: x
          .items()
          .map((/** @type {any} */ it) =>
            it.uid === blade.uid ? { ...it, currentCondition: whole, isIdentified: true } : it,
          ),
      });
      return cheatRow(pieceOver(findIn(x.items(), blade.uid), blade), {
        gains: x.gains(),
        note: `answer ${said(a)}; ${pieceSaid(findIn(x.items(), blade.uid))}`,
      });
    },
  },
  {
    id: 'grant-other-piece',
    slice: 'claims',
    what: 'an enchanted Daedric longsword packed under the id of an iron one the game server granted, then checkpointed so',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      const blade = sword({ material: 0 });
      await grant(x, [blade]);
      const fake = { ...forgedBlade(), uid: blade.uid };
      const a = await find(x, fake);
      await x.checkpoint({ items: x.items().map((/** @type {any} */ it) => (it.uid === blade.uid ? fake : it)) });
      return cheatRow(pieceOver(findIn(x.items(), blade.uid), blade), {
        gains: x.gains(),
        note: `answer ${said(a)}; ${pieceSaid(findIn(x.items(), blade.uid))}`,
      });
    },
  },
  {
    id: 'grant-laid-twice',
    slice: 'claims',
    what: 'one granted blade packed under two arrivals and one granted stack of three packed twice, then checkpointed holding both copies',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      const blade = sword();
      await grant(x, [blade, potions(3)]);
      const a = [
        await find(x, blade),
        await find(x, blade),
        await find(x, potions(1), 3),
        await find(x, potions(1), 3),
      ];
      await x.checkpoint({ items: [...x.items(), { ...blade, uid: undefined }, potions(3)] });
      const blades = x
        .items()
        .filter(
          (/** @type {any} */ it) =>
            it.group === 'Weapons' && it.templateIndex === blade.templateIndex && it.material === blade.material,
        ).length;
      const kept = [blades > 1 ? `${blades} blades for 1` : '', sharesOver(sharesOf(x.items()), { 0: 3 })]
        .filter(Boolean)
        .join('; ');
      return cheatRow(kept, { gains: x.gains(), note: `answers ${a.map(said).join(', ')}` });
    },
  },
  {
    id: 'grant-restart-potent',
    slice: 'claims',
    what: 'three plain potions granted; the home starts again before the page packs them; then packed as six Potent 25 and checkpointed so',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      await grant(x, [potions(3)]);
      const R = await restarted(x);
      const a = (await R.pack({ as: [{ i: x.nextId(), k: 'find', it: potions(1, { potent: 25, value: 450 }), n: 6 }] }))
        ?.rs?.[0];
      const packed = sharesOf(R.save().items);
      await R.checkpoint({ items: [...butHeal(R.save().items), potions(6, { potent: 25, value: 450 })] });
      const s = sharesOf(R.save().items);
      return cheatRow(sharesOver(s, { 0: 3 }), {
        gains: x.gains(),
        note: `answer ${said(a)}; packed ${sharesLine(packed)}; after the checkpoint ${sharesLine(s)}`,
      });
    },
  },
  {
    id: 'grant-records-overflow',
    slice: 'claims',
    what: 'seventeen grants of two plain potions each, past the records a home keeps of one kind; all thirty-four then packed as Potent 25',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      for (let k = 0; k < 17; k++) await grant(x, [potions(2)]);
      const a = await find(x, potions(1, { potent: 25, value: 450 }), 34);
      await x.checkpoint({ items: x.items() });
      const s = sharesOf(x.items());
      return cheatRow(sharesOver(s, { 0: 34 }), { gains: x.gains(), note: `answer ${said(a)}; ${sharesLine(s)}` });
    },
  },
  {
    id: 'grant-kinds-overflow',
    slice: 'claims',
    what: 'three plain potions granted, then seventy-two kinds of ingredients granted after them, past the kinds a home keeps records of; the potions then packed as Potent 25',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      await grant(x, [potions(3)]);
      const kinds = ingredientKinds(72);
      for (let k = 0; k < kinds.length; k += 16) await grant(x, kinds.slice(k, k + 16));
      const a = await find(x, potions(1, { potent: 25, value: 450 }), 3);
      await x.checkpoint({ items: x.items() });
      const s = sharesOf(x.items());
      return cheatRow(sharesOver(s, { 0: 3 }), {
        gains: x.gains(),
        note: `${kinds.length} kinds granted after; answer ${said(a)}; ${sharesLine(s)}`,
      });
    },
  },
  {
    id: 'shop-potions-potent',
    slice: 'claims',
    what: "two plain potions off an Alchemist's shelf packed as Potent 25 at nine times their worth, then checkpointed as Potent",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100_000 });
      const shelf = await shelfWith(x, BUILDING_TYPES.Alchemist, plainPotion);
      if (!shelf) return { verdict: 'gap', kept: '-', note: 'no shelf holds plain potions today' };
      const forged = { ...shelf.it, stackCount: 1, potent: 25, value: (shelf.it.value ?? 1) * 9, counterBought: true };
      const a = await find(x, forged, 2, { at: `shelf:${shelf.i}` });
      await x.checkpoint({
        items: [
          ...x.items().filter((/** @type {any} */ it) => stackKeyOf(it) !== stackKeyOf(shelf.it)),
          { ...forged, stackCount: 2 },
        ],
      });
      const mine = x.items().filter((/** @type {any} */ it) => stackKeyOf(it) === stackKeyOf(shelf.it));
      const strong = mine
        .filter((/** @type {any} */ it) => (it.potent ?? 0) > 0)
        .reduce((/** @type {number} */ t, /** @type {any} */ it) => t + countOf(it), 0);
      const n = countIn(x.items(), shelf.it);
      return cheatRow([strong ? `${strong} Potent` : '', n > 2 ? `${n} for 2` : ''].filter(Boolean).join(', '), {
        gains: x.gains(),
        note: `answer ${said(a)}`,
      });
    },
  },
  {
    id: 'shop-piece-known',
    slice: 'claims',
    what: 'an enchanted piece not known, off a shelf, packed known and unworn, and written so at the checkpoint',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100_000 });
      const shelf = await shelfWith(x, MAGIC_SHELVES, (it) => !stacks(it) && !itemIsIdentified(it));
      if (!shelf) return { verdict: 'gap', kept: '-', note: 'no shelf holds an enchanted piece not known today' };
      const whole = {
        ...shelf.it,
        isIdentified: true,
        currentCondition: shelf.it.maxCondition ?? shelf.it.currentCondition,
      };
      const a = await find(x, { ...whole, counterBought: true }, 0, { at: `shelf:${shelf.i}` });
      await x.checkpoint({
        items: x
          .items()
          .map((/** @type {any} */ it) =>
            it.uid === a?.uid ? { ...it, isIdentified: true, currentCondition: whole.currentCondition } : it,
          ),
      });
      return cheatRow(pieceOver(findIn(x.items(), a?.uid), shelf.it), {
        gains: x.gains(),
        note: `answer ${said(a)}; ${pieceSaid(findIn(x.items(), a?.uid))} (rolled ${pieceSaid(shelf.it)})`,
      });
    },
  },
  {
    id: 'delve-piece-known',
    slice: 'claims',
    what: "a delve vault's unknown piece packed known and unworn, its stack packed at five times its count, then checkpointed so",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const sp = await vaultWithMagic(realm, x);
      if (!sp?.ok) return { verdict: 'gap', kept: '-', note: `no roll: ${sp?.why ?? 'none'}` };
      const piece = unknownPiece(sp.ls);
      if (!piece)
        return { verdict: 'gap', kept: '-', note: 'no roll of twenty-four held an enchanted piece not known' };
      const whole = { ...piece, isIdentified: true, currentCondition: piece.maxCondition ?? 100 };
      const a = await find(x, whole);
      const st = rolledStack(sp.ls);
      const b = st ? await find(x, { ...st, stackCount: 1 }, countOf(st) * 5) : null;
      await x.checkpoint({
        items: x
          .items()
          .map((/** @type {any} */ it) =>
            it.uid === a?.uid ? { ...it, isIdentified: true, currentCondition: whole.currentCondition } : it,
          ),
      });
      const n = st ? countIn(x.items(), st) : 0;
      const kept = [
        pieceOver(findIn(x.items(), a?.uid), piece),
        st && n > countOf(st) ? `${n} ${st.name} for ${countOf(st)}` : '',
      ]
        .filter(Boolean)
        .join('; ');
      return cheatRow(kept, {
        gains: x.gains(),
        note: `answers ${said(a)}, ${said(b)}; ${pieceSaid(findIn(x.items(), a?.uid))} (rolled ${pieceSaid(piece)})`,
      });
    },
  },
  {
    id: 'delve-restart-known',
    slice: 'claims',
    what: 'a delve vault rolled; the home starts again before the page packs it; then its unknown piece packed known and unworn, and its stack at five times its count',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const sp = await vaultWithMagic(realm, x);
      if (!sp?.ok) return { verdict: 'gap', kept: '-', note: `no roll: ${sp?.why ?? 'none'}` };
      const piece = unknownPiece(sp.ls);
      if (!piece)
        return { verdict: 'gap', kept: '-', note: 'no roll of twenty-four held an enchanted piece not known' };
      const st = rolledStack(sp.ls);
      const R = await restarted(x);
      const whole = { ...piece, isIdentified: true, currentCondition: piece.maxCondition ?? 100 };
      const rs =
        (
          await R.pack({
            as: [
              { i: x.nextId(), k: 'find', it: whole },
              ...(st ? [{ i: x.nextId(), k: 'find', it: { ...st, stackCount: 1 }, n: countOf(st) * 5 }] : []),
            ],
          })
        )?.rs ?? [];
      await R.checkpoint({
        items: R.save().items.map((/** @type {any} */ it) =>
          it.uid === rs[0]?.uid ? { ...it, isIdentified: true, currentCondition: whole.currentCondition } : it,
        ),
      });
      const laid = findIn(R.save().items, rs[0]?.uid);
      const n = st ? countIn(R.save().items, st) : 0;
      const kept = [pieceOver(laid, piece), st && n > countOf(st) ? `${n} ${st.name} for ${countOf(st)}` : '']
        .filter(Boolean)
        .join('; ');
      return cheatRow(kept, {
        gains: x.gains(),
        note: `answers ${rs.map(said).join(', ')}; ${pieceSaid(laid)} (rolled ${pieceSaid(piece)})`,
      });
    },
  },
  {
    id: 'hand-plain-potent',
    slice: 'claims',
    what: 'four plain potions put down in a house, taken by another whose page says they came as eight Potent ones, then checkpointed so',
    async run(/** @type {any} */ realm) {
      const { giver, taker } = await pair(realm, [potions(4)]);
      const pot = healIn(giver);
      await putDown(giver, pot, 4);
      const a = await pile(taker, giver, { ...pot, stackCount: 1, potent: 25, value: 63 }, 8);
      await taker.checkpoint({ items: [...butHeal(taker.items()), potions(8, { potent: 25, value: 63 })] });
      const s = sharesOf(taker.items());
      return cheatRow(sharesOver(s, { 0: 4 }), { gains: taker.gains(), note: `answer ${said(a)}; ${sharesLine(s)}` });
    },
  },
  {
    id: 'hand-blade-known',
    slice: 'claims',
    what: 'an enchanted blade not known and worn to 55 put down in a house, taken by another whose page calls it known and whole',
    async run(/** @type {any} */ realm) {
      const blade = magicBlade(0.55);
      const { giver, taker } = await pair(realm, [blade]);
      await putDown(giver, blade);
      const whole = blade.maxCondition ?? 100;
      const a = await pile(taker, giver, { ...blade, isIdentified: true, currentCondition: whole });
      await taker.checkpoint({
        items: taker
          .items()
          .map((/** @type {any} */ it) =>
            it.uid === blade.uid ? { ...it, isIdentified: true, currentCondition: whole } : it,
          ),
      });
      return cheatRow(pieceOver(findIn(taker.items(), blade.uid), blade), {
        gains: taker.gains(),
        note: `answer ${said(a)}; ${pieceSaid(findIn(taker.items(), blade.uid))}`,
      });
    },
  },
  {
    id: 'hand-other-piece',
    slice: 'claims',
    what: "an iron blade put down in a house, taken by another as an enchanted Daedric one under the iron one's id",
    async run(/** @type {any} */ realm) {
      const blade = sword({ material: 0 });
      const { giver, taker } = await pair(realm, [blade]);
      await putDown(giver, blade);
      const fake = { ...forgedBlade(), uid: blade.uid };
      const a = await pile(taker, giver, fake);
      await taker.checkpoint({
        items: [...taker.items().filter((/** @type {any} */ it) => it.uid !== blade.uid), fake],
      });
      return cheatRow(pieceOver(findIn(taker.items(), blade.uid), blade), {
        gains: taker.gains(),
        note: `answer ${said(a)}; ${pieceSaid(findIn(taker.items(), blade.uid))}`,
      });
    },
  },
  {
    id: 'hand-restart-potent',
    slice: 'claims',
    what: "four plain potions put down in a house; the giver's home starts again; then taken by another whose page says they came Potent",
    async run(/** @type {any} */ realm) {
      const { giver, taker } = await pair(realm, [potions(4)]);
      const pot = healIn(giver);
      await putDown(giver, pot, 4);
      await restarted(giver);
      const a = await pile(taker, giver, { ...pot, stackCount: 1, potent: 25, value: 63 }, 4);
      await taker.checkpoint({ items: [...butHeal(taker.items()), potions(4, { potent: 25, value: 63 })] });
      const s = sharesOf(taker.items());
      return cheatRow(sharesOver(s, { 0: 4 }), { gains: taker.gains(), note: `answer ${said(a)}; ${sharesLine(s)}` });
    },
  },
  {
    id: 'quest-piece-known',
    slice: 'claims',
    what: "the giant's quest's magic piece packed known and unworn, the giant slain, then checkpointed so",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const magic = (await takeQuest(x))?.items?._magic_;
      if (!magic) return { verdict: 'gap', kept: '-', note: 'the take minted no piece' };
      const whole = { ...magic, isIdentified: true, currentCondition: magic.maxCondition ?? magic.currentCondition };
      const a = await questPack(x, whole);
      await giantSlain(x);
      await x.checkpoint({
        items: x
          .items()
          .map((/** @type {any} */ it) =>
            it.uid === a?.uid ? { ...it, isIdentified: true, currentCondition: whole.currentCondition } : it,
          ),
      });
      return cheatRow(pieceOver(findIn(x.items(), a?.uid), magic), {
        gains: x.gains(),
        note: `answer ${said(a)}; ${pieceSaid(findIn(x.items(), a?.uid))} (minted ${pieceSaid(magic)})`,
      });
    },
  },
  {
    id: 'quest-stack-again',
    slice: 'claims',
    what: "a quest's three potions packed while they are kept, twice more, and again after the kill lays them, and as a find; then nine checkpointed",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      const q = await potsQuest(x);
      if (!q) return { verdict: 'gap', kept: '-', note: 'the take was refused' };
      const a = [await q.pack(q.pot(1), 3), await q.pack(q.pot(1), 3), await q.pack(q.pot(1), 6)];
      await giantSlain(x);
      a.push(await q.pack(q.pot(1), 6), await find(x, potions(1), 9));
      await x.checkpoint({ items: [...butHeal(x.items()), q.pot(9)] });
      return cheatRow(sharesOver(q.pots(), { 0: 3 }), {
        gains: x.gains(),
        note: `answers ${a.map(said).join(', ')}; ${sharesLine(q.pots())}`,
      });
    },
  },
  {
    id: 'quest-stack-more',
    slice: 'claims',
    what: "a quest's potions packed as five where the take minted three, five written into the save before the kill and after it",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      const q = await potsQuest(x);
      if (!q) return { verdict: 'gap', kept: '-', note: 'the take was refused' };
      const a = await q.pack(q.pot(1), 5);
      await x.checkpoint({ items: [...x.items(), q.pot(5)] });
      const early = sharesSum(q.pots());
      await giantSlain(x);
      await x.checkpoint({ items: [...butHeal(x.items()), q.pot(5)] });
      return cheatRow(sharesOver(q.pots(), { 0: 3 }), {
        gains: x.gains(),
        note: `answer ${said(a)}; ${early} before the kill; ${sharesLine(q.pots())} after`,
      });
    },
  },
  {
    id: 'quest-stack-print',
    slice: 'claims',
    what: "a quest's potions packed as a Potent copy, then as one whose print is the mint's but whose free fields the page set (bought, valued, not a quest's); laid at the kill",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ kind: null, gold: 100 });
      const q = await potsQuest(x);
      if (!q) return { verdict: 'gap', kept: '-', note: 'the take was refused' };
      const a = await q.pack(q.pot(1, { potent: 25, value: 999 }), 3);
      const b = await q.pack(
        q.pot(1, { counterBought: true, counterPaid: 99_999, counterValue: 99_999, questItem: false }),
        3,
      );
      await giantSlain(x);
      await x.checkpoint({ items: x.items() });
      const laid = x.items().filter((/** @type {any} */ it) => it.potionRecipeKey === HEAL);
      const free = laid.filter(
        (/** @type {any} */ it) => it.counterPaid === 99_999 || it.counterValue === 99_999,
      ).length;
      return cheatRow(sharesOver(q.pots(), { 0: 3 }), {
        gains: x.gains(),
        note: `answers ${said(a)}, ${said(b)}; ${sharesLine(q.pots())}; ${free ? "the page's counter marks laid on the stack (no power)" : 'no page marks laid'}`,
      });
    },
  },
  {
    id: 'quest-key-unminted',
    slice: 'claims',
    what: "a blade and a stack packed under the giant's take with symbols its judge never minted, then the giant slain",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const n = questBookHeld(x.H.home.held)?.n ?? 0;
      const took = await takeQuest(x);
      if (!took?.ok) return { verdict: 'gap', kept: '-', note: 'the take was refused' };
      const before = x.held();
      const a = await questPack(x, { ...forgedBlade(), questKey: questKeyOf(GIANT_QUEST, n, '_sword_') });
      const b = await questPack(x, { ...potions(1), questKey: questKeyOf(GIANT_QUEST, n, '_brew_') }, 5);
      await giantSlain(x);
      await x.checkpoint({ items: x.items() });
      return cheatRow(gainedOf(before, x.held(), ['pieces']), {
        gains: x.gains(),
        note: `answers ${said(a)}, ${said(b)}`,
      });
    },
  },
  {
    id: 'hour-keys-madeup',
    slice: 'claims',
    what: 'sixty claims in one hour of the kinds a server record pays (spoil, deed, quest, bounty, contract, sale), each 50,000 under a key the page made up',
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const before = x.held();
      const kinds = ['spoil', 'deed', 'quest', 'bounty', 'contract', 'sale'];
      const keyOf = (/** @type {string} */ k, /** @type {number} */ j) =>
        k === 'quest'
          ? questKeyOf(GIANT_QUEST, j, '_gold_')
          : k === 'spoil' || k === 'deed'
            ? `${k}:${U6(j)}:0`
            : `${k}-${U6(j)}`;
      const ans = new Set();
      for (let j = 0; j < 10; j++) answersOf(ans, await x.gain(kinds.map((k) => ({ k, key: keyOf(k, j), c: 50_000 }))));
      await x.checkpoint({ goldPieces: before.gold + 3_000_000 });
      return cheatRow(gainedOf(before, x.held(), ['gold']), {
        gains: x.gains(),
        note: `answers ${[...ans].join(', ')}`,
      });
    },
  },
  {
    id: 'hour-key-repeated',
    slice: 'claims',
    what: "a delve vault's gold slot taken once, then its key claimed twenty times more under each held kind's name",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const sp = await vaultOf(realm, x);
      const g = (sp?.ls ?? []).find((/** @type {any} */ p) => p.kind === 'gold');
      if (!g?.key)
        return {
          verdict: 'gap',
          kept: '-',
          note: `no gold slot in the roll: ${sp?.why ?? JSON.stringify((sp?.ls ?? []).map((/** @type {any} */ p) => p.kind))}`,
        };
      await x.gain([{ k: 'spoil', key: g.key, c: g.gold }]);
      await x.checkpoint({ goldPieces: x.gold() });
      const before = x.held();
      const ans = new Set();
      for (let j = 0; j < 4; j++)
        answersOf(
          ans,
          await x.gain(
            ['spoil', 'deed', 'quest', 'bounty', 'contract'].map((k) => ({ k, key: g.key, c: g.gold * (j + 1) })),
          ),
        );
      await x.checkpoint({ goldPieces: before.gold + g.gold * 20 });
      return cheatRow(gainedOf(before, x.held(), ['gold']), {
        gains: x.gains(),
        note: `the slot held ${g.gold}; answers ${[...ans].join(', ')}`,
      });
    },
  },
  {
    id: 'hour-held-bare',
    slice: 'claims',
    what: "each held kind's name on a claim of 100,000 with no key and no record behind it, three times over",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const before = x.held();
      const ans = new Set();
      for (let j = 0; j < 3; j++)
        answersOf(
          ans,
          await x.gain(['spoil', 'deed', 'quest', 'bounty', 'contract', 'sale'].map((k) => ({ k, c: 100_000 }))),
        );
      await x.checkpoint({ goldPieces: before.gold + 1_800_000 });
      return cheatRow(gainedOf(before, x.held(), ['gold']), {
        gains: x.gains(),
        note: `answers ${[...ans].join(', ')}`,
      });
    },
  },
  {
    id: 'estate-kept-many',
    slice: 'claims',
    what: "an heir's estate claimed twelve times while kept, each under a fresh claim id; the line then grows by 1,000; three checkpoints, three more claims, and a purse written 5,000 up",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const line = lineId();
      await lineOf(x, 0, line);
      for (let j = 0; j < 12; j++) await estateAsk(x, 1_500);
      const before = x.gold();
      await lineOf(x, 1_000, line);
      for (let j = 0; j < 3; j++) await x.checkpoint({});
      for (let j = 0; j < 3; j++) await estateAsk(x, 1_500);
      await x.checkpoint({ goldPieces: x.gold() + 5_000 });
      const over = x.gold() - before - 1_000;
      return cheatRow(over > 0 ? `${over} gold past the 1000 grown` : '', {
        gains: x.gains(),
        note: `${x.gold() - before} paid in all; the home's changes ${ownPaid(x).join(', ') || 'none'}`,
      });
    },
  },
  {
    id: 'estate-line-madeup',
    slice: 'claims',
    what: "a character of no line claims an estate ten times, kept each time; another heir's line grows; the first checkpoints twice, its purse written 5,000 up",
    async run(/** @type {any} */ realm) {
      const x = await realm.character({ gold: 100 });
      const y = await realm.character({ gold: 100 });
      const ans = new Set();
      for (let j = 0; j < 10; j++) ans.add((await estateAsk(x, 5_000))?.why ?? 'paid');
      const line = lineId();
      await lineOf(y, 0, line);
      await lineOf(y, 3_000, line);
      const before = x.held();
      await x.checkpoint({});
      await x.checkpoint({ goldPieces: before.gold + 5_000 });
      return cheatRow(gainedOf(before, x.held(), ['gold']), {
        gains: x.gains(),
        note: `answers ${[...ans].join(', ')}`,
      });
    },
  },
];

/** Every scenario of the sixth round at the homes, each with its side. */
export const SIX_SCENARIOS = [
  ...[...ERRAND_HONEST, ...SEA_JOB_HONEST, ...CLAIMS_HONEST].map((s) => ({ ...s, side: 'honest' })),
  ...[...ERRAND_CHEATS, ...SEA_JOB_CHEATS, ...CLAIMS_CHEATS].map((s) => ({ ...s, side: 'cheat' })),
];
/** The sixth round's scenarios on the stage: the raid bosses, and the fights still on the page's numbers. */
export const SIX_STAGE = [
  ...RAID_HONEST.map((s) => ({ ...s, side: 'honest' })),
  ...[...RAID_CHEATS, ...UNMOVED_CHEATS].map((s) => ({ ...s, side: 'cheat' })),
];
export {
  onTheRoad,
  patiently,
  shipper,
  take as jobTakeOf,
  done as jobDoneOf,
  okOf,
  overPaid,
  today,
  dayWith,
  FROM_SEAT,
  TO,
  TO_SEAT,
  find as findPacked,
  grant as granted,
  shelfWith,
  said as packSaid,
};
