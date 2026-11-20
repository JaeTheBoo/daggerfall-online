// The Witches' Festival's part of the misc fixture: its law, its foes, its faces and words, and the page's client
// driven through scripted scenarios over a fake service (every ask and its answer recorded).
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

import * as fl from '../../../../src/net/festivalLaw.js';
import { foeFindSource, hallowedFoe } from '../../../../src/systems/festival/festivalFoes.js';
import { SOUL_CAKE_LAW_ROW, HEARTH_OFFERING_LAW_ROW } from '../../../../src/systems/festival/festivalRows.js';
import * as fw from '../../../../src/systems/festival/festivalWords.js';
import * as sc from '../../../../src/systems/festival/soulCake.js';
import * as fc from '../../../../src/systems/festival/festivalClient.js';
import * as rest from '../../../../src/net/askRest.js';
import { keepSession, accountRefusalText } from '../../../../src/net/accountClient.js';
import { reportPlayerKill } from '../../../../src/systems/playerKills.js';
import { noteAct } from '../../../../src/systems/questlines/qlActs.js';
import { intlLocale } from '../../../../src/systems/textManager.js';
import { modSaveRecords, restoreModSaveRecords } from '../../../../src/systems/modSaveData.js';

import { cases, tagged, recorded } from '../misc.mjs';

const DAY = 86_400_000;
const T0 = Date.UTC(2026, 9, 25, 12);

function law(outDir) {
  const { add, save } = cases(outDir);
  const times = [
    NaN,
    -1,
    0,
    Date.UTC(2026, 9, 19, 23, 59, 59, 999),
    Date.UTC(2026, 9, 20),
    T0,
    Date.UTC(2026, 9, 30, 23, 59),
    Date.UTC(2026, 9, 31),
    Date.UTC(2026, 9, 31, 18),
    Date.UTC(2026, 10, 1),
    Date.UTC(2026, 10, 7, 23),
    Date.UTC(2026, 10, 8),
    Date.UTC(2027, 0, 1),
    Infinity,
  ];
  for (const t of times) {
    add('festivalAt', [t], fl.festivalAt(t)?.id ?? null);
    add('festivalNext', [t], fl.festivalNext(t)?.id ?? null);
    add('festivalOpen', [t], fl.festivalOpen(t));
    add('festivalEve', [t], fl.festivalEve(t));
    for (const d of [1, 242, 243, 244, 283, 284, 360])
      for (const s of ['foe', 'elite', 'endgame', 'nope', 'sea']) {
        add('deadWalk', [d, t], fl.deadWalk(d, t));
        add('findCount', [s, d, t], fl.findCount(s, d, t));
      }
  }
  for (let d = 0; d <= 361; d++) add('festivalNight', [d], fl.festivalNight(d));
  add('FESTIVALS', [], fl.FESTIVALS);
  add('FIND_SOURCES', [], fl.FIND_SOURCES);
  add('FESTIVAL_WARES', [], fl.FESTIVAL_WARES);
  add('constants', [], {
    cake: fl.SOUL_CAKE_TEMPLATE,
    offering: fl.HEARTH_OFFERING_TEMPLATE,
    asks: fl.FIND_ASKS_PER_DAY,
    cakes: fl.FIND_CAKES_PER_DAY,
    stockMax: fl.OFFERING_STOCK_MAX,
    fill: fl.OFFERING_FILL,
    take: fl.OFFERING_TAKE,
    given: fl.HEARTHKEEPER_GIVEN,
    taken: fl.SOULCAKE_TAKEN,
    starwarden: fl.QL_STARWARDEN_CAKES,
    icons: fl.FESTIVAL_ICONS,
    cakeRow: SOUL_CAKE_LAW_ROW,
    offeringRow: HEARTH_OFFERING_LAW_ROW,
    saveVendor: fc.FESTIVAL_SAVE_VENDOR,
    saleFinal: fc.SALE_FINAL,
    discardFinal: fc.DISCARD_FINAL,
    rest: rest.ASK_REST_MS,
  });
  const ids = [...fl.FESTIVAL_WARES.map((w) => w.id), 'title:nope', '', 'card:', 'piece:wyrd-hood '];
  for (const id of ids) {
    const w = fl.wareById(id);
    add('wareById', [id], w);
    add('bowlWare', [id], fl.bowlWare(w));
    add('accountWare', [id], fl.accountWare(w));
  }
  for (const col of ['', 'title:witchwarden', 'title:witchwarden aura:witchfire  icon:twinmoons piece:wyrd-hood card:warlock x'])
    add('festivalWaresHeld', [col], fl.festivalWaresHeld(col));
  for (const rid of ['0123456789ab', '0123456789AB', '0123456789a', '0123456789abc', 'ghijklmnopqr', ''])
    add('saleRid', [rid], fl.SALE_RID_RE.test(rid));
  const foes = [
    {},
    { mobileType: 15 },
    { mobileType: 33 },
    { mobileType: 25 },
    { mobileType: 38 },
    { mobileType: 146 },
    { mobileType: 15, eliteFoe: true },
    { mobileType: 1, champion: 'savage' },
    { mobileType: 1, champion: '' },
    { mobileType: 30, worldBoss: true },
    { mobileType: '15' },
  ];
  for (const e of foes) {
    add('foeFindSource', [e], foeFindSource(e));
    add('hallowedFoe', [e], hallowedFoe(e));
  }
  // the faces
  for (const n of [1, 3, 0, -2, NaN, 2.5]) {
    add('soulCakes', [n], sc.soulCakes(n));
    add('hearthOffering', [n], sc.hearthOffering(n));
  }
  const cake = (n) => sc.soulCakes(n);
  const bowl = (n) => sc.hearthOffering(n);
  const other = { group: 'UselessItems2', templateIndex: 584, stackCount: 2 };
  const packs = [
    [],
    [cake(3)],
    [cake(3), cake(2), other],
    [bowl(1), other],
    [{ ...cake(1), stackCount: undefined }],
    [{ ...cake(1), stackCount: '4' }],
  ];
  for (const p of packs) {
    add('soulCakesHeld', [p], sc.soulCakesHeld(p));
    for (const n of [0, 1, 3, 5, -1, 2.5, NaN]) {
      const a = structuredClone(p);
      const b = structuredClone(p);
      add('restackSoulCakes', [p, n], [sc.restackSoulCakes(a, n), a]);
      add('restackHearthOfferings', [p, n], [sc.restackHearthOfferings(b, n), b]);
    }
  }
  const lists = [[cake(2), other, bowl(1)], [other], [{ ...cake(1), stackCount: undefined }, cake(4)]];
  const records = [{ a: cake(3), b: other, c: bowl(2) }, { z: other }];
  const l2 = structuredClone(lists),
    r2 = structuredClone(records);
  add('foldStrayFaces', [lists, records], [sc.foldStrayFaces(l2, r2), l2, r2]);
  // the words
  add('words', [], {
    name: fw.festivalName(),
    office: fw.vendorOffice(),
    cakes: [0, 1, 2, 12, 1000].map(fw.cakesText),
    found: [1, 2, 3].map(fw.cakesFoundText),
    refusals: [...fc.SALE_FINAL, 'guest', 'offline', 'empty', 'taken', 'own', 'full', 'home', 'set', 'room', 'none', 'item', 'gone', 'held', 'capped', 'count', 'nope', null].map(fw.festivalRefusalText),
    full: fw.findsFullText(1200, 0).replace(/from .*\.$/, 'from TIME.'),
    today: fw.findsTodayText(37, 1200),
    todayFull: fw.findsTodayFullText(1200, 0).replace(/from .*\.$/, 'from TIME.'),
    last: fw.lastDayText(fl.FESTIVALS[0]),
    notice: fw.festivalNotice('November 7'),
    night: fw.festivalNightText(),
    harvest: [fw.HARVEST_TEXT.name(), fw.HARVEST_TEXT.proc(15), fw.HARVEST_TEXT.ready()],
    cards: [sc.SOUL_CAKE_TEXT.cake(), sc.SOUL_CAKE_TEXT.offering(), [sc.offeringCold()]],
  });
  save('festival.json');
}

// ═══ THE CLIENT ══════════════════════════════════════════════════════════════════════════════════════════════════════
const flush = async () => {
  for (let i = 0; i < 30; i++) await new Promise((r) => setImmediate(r));
};
const pick = (r, list) => list[Math.floor(r() * list.length)];
const rint = (r, lo, hi) => lo + Math.floor(r() * (hi - lo + 1));

/** A fake service: each ask answered off a seeded stream, the ask and its answer kept. */
function fakeApi(r, S, calls) {
  const wareIds = fl.FESTIVAL_WARES.map((w) => w.id);
  const counts = () => {
    const d = {};
    if (r() < 0.8) d.cakes = rint(r, 0, 150);
    if (r() < 0.4) d.bowls = rint(r, 0, 3);
    if (r() < 0.2) d.given = rint(r, 0, 30);
    if (r() < 0.2) d.taken = rint(r, 0, 12);
    return d;
  };
  const answer = (method, args) => {
    const x = r();
    if (x < 0.06) return { throw: true };
    if (x < 0.12) return { value: null };
    switch (method) {
      case 'mine':
        if (x < 0.22) return { value: { ok: false, error: pick(r, ['offline', 'server', 'auth']) } };
        return {
          value: {
            ok: true,
            data: {
              ...counts(),
              wares: r() < 0.5 ? [pick(r, wareIds), pick(r, wareIds), 'x:y', 3] : undefined,
              offerings: r() < 0.3 ? [{ id: 'o1', stock: 4 }] : undefined,
              open: r() < 0.85 ? true : r() < 0.5 ? false : undefined,
              today: r() < 0.6 ? pick(r, [0, 5, 60, 119, 120, 130]) : undefined,
            },
          },
        };
      case 'find':
        if (x < 0.4)
          return {
            value: {
              ok: false,
              error: pick(r, ['capped', 'closed', 'rate', 'offline', 'server', 'progress-seat']),
              ...(r() < 0.5 ? counts() : {}),
            },
          };
        return {
          value: {
            ok: true,
            data: {
              found: pick(r, [0, 1, 2, 4, 1.5]),
              ...counts(),
              today: pick(r, [3, 50, 118, 120, undefined]),
              capped: r() < 0.15 ? true : undefined,
            },
          },
        };
      case 'buy':
        if (x < 0.45)
          return { value: { ok: false, error: pick(r, [...fc.SALE_FINAL, 'auth', 'server', 'offline']), ...counts() } };
        return {
          value: {
            ok: true,
            data: { ware: r() < 0.85 ? args[0] : pick(r, wareIds), repeat: r() < 0.2 ? true : undefined, ...counts(), wares: [args[0]] },
          },
        };
      case 'discard':
        if (x < 0.45) return { value: { ok: false, error: pick(r, ['rid', 'count', 'guest', 'rate', 'server', 'kind']), ...counts() } };
        return { value: { ok: true, data: counts() } };
      case 'town':
        if (x < 0.4) return { value: { ok: false, error: 'offline' } };
        return { value: { ok: true, data: { mapId: args[0], open: r() < 0.7, offerings: [{ id: 'b', stock: rint(r, 0, 60) }] } } };
      default:
        if (x < 0.45)
          return { value: { ok: false, error: pick(r, ['none', 'full', 'empty', 'home', 'auth', 'taken', undefined]), ...counts() } };
        return { value: { ok: true, data: { ...counts(), id: 'o1' } } };
    }
  };
  const ask =
    (method) =>
    (...args) => {
      const a = answer(method, args);
      calls.push([method, args, a.throw ? { throw: true } : { value: a.value ?? null }]);
      return a.throw ? Promise.reject(new Error('down')) : Promise.resolve(a.value);
    };
  return {
    me: () => S.me,
    mine: ask('mine'),
    find: ask('find'),
    buy: ask('buy'),
    discard: ask('discard'),
    set: ask('set'),
    fill: ask('fill'),
    takeIn: ask('takeIn'),
    take: ask('take'),
    town: ask('town'),
  };
}

export const memoryStorage = () => {
  const m = new Map();
  return {
    getItem: (k) => (m.has(k) ? m.get(k) : null),
    setItem: (k, v) => m.set(k, String(v)),
    removeItem: (k) => m.delete(k),
    key: (i) => [...m.keys()][i] ?? null,
    get length() {
      return m.size;
    },
    clear: () => m.clear(),
  };
};

/** A scenario's ops, drawn off its own stream. */
function opsFor(r, si) {
  const ops = [['bind']];
  const sources = ['foe', 'undead', 'elite', 'world', 'endgame', 'gather', 'nope'];
  const ents = [
    { mobileType: 1 },
    { mobileType: 15 },
    { mobileType: 26 },
    { mobileType: 146 },
    { mobileType: 3, eliteFoe: true },
    { mobileType: 3, worldBoss: true },
    { mobileType: 3, team: 'PlayerAlly' },
  ];
  const kinds = ['fish-caught', 'ore-mined', 'breach-closed', 'rite-broken', 'elite-foe-slain', 'wyrd-met', 'warden-felled', 'gambit-won', 'nope'];
  const restoreRecs = [
    null,
    { pending: null },
    { pending: { rid: '0123456789ab', ware: 'card:warlock', account: 'acc1' } },
    { pending: { rid: 'XYZ', ware: 'card:warlock', account: 'acc1' } },
  ];
  for (let k = 0; k < 40; k++) {
    const x = r();
    if (x < 0.25) ops.push(['find', pick(r, sources)]);
    else if (x < 0.33) ops.push(['kill', rint(r, 0, 9), pick(r, ents)]);
    else if (x < 0.38) ops.push(['acts', [pick(r, kinds), pick(r, kinds), pick(r, kinds)]]);
    else if (x < 0.41) ops.push(['quest', r() < 0.7]);
    else if (x < 0.43) ops.push(['bounty']);
    else if (x < 0.53) ops.push(['buy', pick(r, [...fl.FESTIVAL_WARES.map((w) => w.id), 'nope:x'])]);
    else if (x < 0.62) ops.push(['move', pick(r, ['set', 'fill', 'takeIn', 'take']), { mapId: 7, door: rint(r, 0, 3) }]);
    else if (x < 0.69) ops.push(['discard', pick(r, ['cakes', 'bowls']), pick(r, [1, 3])]);
    else if (x < 0.72) ops.push(['town', pick(r, [7, 1004])]);
    else if (x < 0.75) ops.push(['refresh']);
    else if (x < 0.78) ops.push(['save']);
    else if (x < 0.8) ops.push(['restore', pick(r, restoreRecs)]);
    else if (x < 0.86) ops.push(['set', { now: T0 + rint(r, -6, 16) * DAY + rint(r, 0, 23) * 3_600_000 }]);
    else if (x < 0.88) ops.push(['set', { online: r() < 0.8 }]);
    else if (x < 0.9)
      ops.push(['set', { session: pick(r, [null, { id: 'acc1', kind: 'registered' }, { id: 'g1', kind: 'guest' }, { id: 'acc2' }]) }]);
    else if (x < 0.92) ops.push(['set', { me: pick(r, ['acc1', 'acc2', null]) }]);
    else if (x < 0.93) ops.push(['unbind']);
    else if (x < 0.95) ops.push(['bind']);
    else ops.push(['find', 'foe']);
  }
  if (si === 0) ops.push(['set', { now: Date.UTC(2026, 10, 9) }], ['find', 'foe'], ['buy', 'card:warlock']);
  return ops;
}

async function client(outDir) {
  const wasStorage = globalThis.localStorage;
  const storage = memoryStorage();
  globalThis.localStorage = storage;
  const wareItems = {};
  for (const w of fl.FESTIVAL_WARES) {
    const it = fc.wareItem(w);
    if (it) wareItems[w.id] = it;
  }
  const clocks = {};
  for (let d = 20700; d < 20800; d++) {
    const ms = d * DAY;
    clocks[ms] = new Intl.DateTimeFormat(intlLocale(), { hour: 'numeric', minute: '2-digit' }).format(new Date(ms));
  }
  const refusals = {};
  for (const c of ['auth', 'server', 'progress-seat', 'banned', 'kind', 'rid', 'offline', 'none', 'taken', 'full', 'empty', 'home'])
    refusals[c] = accountRefusalText(c);
  const out = [];
  for (let si = 0; si < 40; si++) {
    fc._resetFestivalClientForTests();
    storage.clear();
    const r = recorded(0xfe57 + si).next;
    const S = {
      now: T0 + (si % 5) * DAY,
      online: si % 9 !== 8,
      me: 'acc1',
      session: si % 7 === 6 ? { id: 'g1', kind: 'guest' } : { id: 'acc1', kind: 'registered' },
    };
    const setSession = () => {
      storage.removeItem('dagger.account.session');
      if (S.session) keepSession(storage, { ...S.session, secret: 's3cret' });
    };
    setSession();
    const calls = [];
    const api = fakeApi(r, S, calls);
    const says = [];
    let saved = 0;
    const player = {
      items: si % 3 === 0 ? [sc.soulCakes(4), { group: 'UselessItems2', templateIndex: 584, stackCount: 2 }] : [],
    };
    const start = tagged({ ...S, pack: player.items });
    const doors = {
      online: () => S.online,
      entity: () => player,
      say: (l) => says.push(l),
      saved: () => saved++,
      nowMs: () => S.now,
      api,
    };
    const ents = new Map();
    const steps = [];
    const rids = [];
    const ops = opsFor(r, si);
    for (const op of ops) {
      const c0 = calls.length,
        s0 = says.length;
      let res = null;
      switch (op[0]) {
        case 'bind':
          fc.bindFestival(doors);
          break;
        case 'unbind':
          fc.bindFestival(null);
          break;
        case 'refresh':
          res = await fc.refreshFestival();
          break;
        case 'find':
          res = await fc.askFind(op[1]);
          break;
        case 'kill': {
          if (!ents.has(op[1])) ents.set(op[1], { ...op[2] });
          op[2] = ents.get(op[1]);
          reportPlayerKill(op[2]);
          break;
        }
        case 'acts':
          for (const k of op[1]) noteAct(k);
          break;
        case 'quest':
          fc.festivalQuestEnded({ questSuccess: op[1] });
          break;
        case 'bounty':
          res = await fc.festivalBountyPaid();
          break;
        case 'buy':
          res = await fc.buyWare(op[1]);
          break;
        case 'move':
          res = await fc.offeringMove(op[1], op[2]);
          break;
        case 'discard':
          res = await fc.discardFaces(op[1], op[2]);
          break;
        case 'town':
          res = await fc.townOfferings(op[1]);
          break;
        case 'save':
          res = modSaveRecords()[fc.FESTIVAL_SAVE_VENDOR] ?? null;
          break;
        case 'restore':
          restoreModSaveRecords({ [fc.FESTIVAL_SAVE_VENDOR]: op[1] });
          break;
        case 'set':
          Object.assign(S, op[1]);
          if ('session' in op[1]) setSession();
          break;
      }
      await flush();
      for (const [m, a] of calls.slice(c0)) {
        const rid = m === 'buy' ? a[1] : m === 'discard' ? a[2] : null;
        // a restored sale's id was never minted here
        if (rid != null && rid !== '0123456789ab' && !rids.includes(rid)) rids.push(rid);
      }
      steps.push({
        op: tagged(op),
        res: tagged(res),
        calls: tagged(calls.slice(c0)),
        says: says.slice(s0),
        saved,
        state: tagged(fc.festivalState()),
        shut: fc.festivalShut(),
        today: tagged(fc.festivalFindsToday()),
        pending: fc.pendingSale(),
        pack: player.items.map((it) => [it.group, it.templateIndex, it.stackCount ?? null, it.bound ?? null]),
      });
    }
    out.push({ start, rids, steps });
  }
  globalThis.localStorage = wasStorage;
  fc._resetFestivalClientForTests();
  writeFileSync(join(outDir, 'festival_client.json'), JSON.stringify({ wareItems, clocks, refusals, scenarios: out }));
}

export default async function (outDir) {
  law(outDir);
  await client(outDir);
}
