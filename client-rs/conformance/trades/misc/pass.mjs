// The Battle Pass's part of the misc fixture: its law, the season in the world (over made-up gate scans, so no map
// data is read), its words and the Maul's record, and the page's client driven through scripted scenarios over a fake
// service.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

import * as bp from '../../../../src/net/battlePassLaw.js';
import * as pc from '../../../../src/systems/pass/passClient.js';
import * as sw from '../../../../src/systems/pass/seasonWorld.js';
import * as words from '../../../../src/systems/pass/seasonWords.js';
import { RESONANT_MAUL, RESONANT_MAUL_TEMPLATE, RESONANT_MAUL_MATERIAL } from '../../../../src/systems/pass/resonantMaul.js';
import * as grid from '../../../../src/world/worldWide/worldGrid.js';
import { reportPlayerKill } from '../../../../src/systems/playerKills.js';
import { noteAct } from '../../../../src/systems/questlines/qlActs.js';
import * as host from '../../../../src/scenes/seasonHost.js';

import { cases, tagged, recorded } from '../misc.mjs';
import { memoryStorage } from './festival.mjs';

const DAY = 86_400_000;
const pick = (r, list) => list[Math.floor(r() * list.length)];
const rint = (r, lo, hi) => lo + Math.floor(r() * (hi - lo + 1));

function law(outDir) {
  const { add, save } = cases(outDir);
  const S1 = bp.PASS_SEASONS[0];
  const times = [NaN, 0, S1.tracksFromMs - 1, S1.tracksFromMs, S1.fromMs - 1, S1.fromMs, S1.fromMs + 19.5 * DAY, S1.fromMs + 20 * DAY, S1.fromMs + 39 * DAY, S1.fromMs + 40 * DAY, S1.toMs - 1, S1.toMs, S1.toMs + 400 * DAY, Infinity];
  for (const t of times) {
    add('passSeasonAt', [t], bp.passSeasonAt(t)?.id ?? null);
    add('passSeasonShown', [t], bp.passSeasonShown(t)?.id ?? null);
    add('passStageAt', [t], bp.passStageAt(S1, t));
    add('passOpen', [t], bp.passOpen(S1, t));
    add('passTracksOpen', [t], bp.passTracksOpen(S1, t));
  }
  add('passStageAt', ['none', 5], bp.passStageAt(null, 5));
  add('PASS_SEASONS', [], bp.PASS_SEASONS);
  for (const id of ['s1', 's2', '']) add('passSeasonById', [id], bp.passSeasonById(id)?.id ?? null);
  for (const s of [...Object.keys(bp.PASS_SOURCES), 'nope'])
    for (const d of [0, 50, 95, 99, 100, 140, -5, NaN]) add('passFindAurum', [s, d], bp.passFindAurum(s, d));
  add('PASS_CHALLENGES', [], bp.PASS_CHALLENGES);
  for (const k of ['tremor-foes', 'heart-endgame', 'nope']) add('passChallengeOf', [k], bp.passChallengeOf(k));
  add('PASS_PANELS', [], bp.PASS_PANELS);
  add('constants', [], {
    premium: bp.PASS_PREMIUM_AURUM,
    tracks: bp.PASS_TRACKS,
    asks: bp.PASS_DAY_ASKS,
    aurum: bp.PASS_DAY_AURUM,
    findsFrom: bp.PASS_FINDS_FROM_MS,
    constructs: bp.PASS_CONSTRUCT_MOBILES,
    grants: bp.PASS_ALL_GRANTS,
    retry: [pc.PASS_FIND_RETRY_MS, pc.PASS_FIND_RETRY_MAX_MS, pc.PASS_FINDS_STORE, pc.PASS_FIND_KEEP_MS],
  });
  const grants = [...bp.PASS_ALL_GRANTS, 'title:nope', 'nocolon'];
  for (const g of grants) {
    add('passItemOf', ['s1', g], bp.passItemOf('s1', g));
    add('passItemOf', ['s2', g], bp.passItemOf('s2', g));
  }
  const r = recorded(0xb0b).next;
  for (let i = 0; i < 60; i++) {
    const bought = bp.PASS_ALL_GRANTS.filter(() => r() < (i % 4) / 4);
    for (const track of ['free', 'premium', 'gold']) {
      add('passSpentOn', ['s1', track, bought], bp.passSpentOn('s1', track, bought));
      for (let p = -1; p < 5; p++) add('passPanelOpen', ['s1', track, p, bought], bp.passPanelOpen('s1', track, p, bought));
    }
    const g = pick(r, grants);
    const se = i % 7 ? 's1' : 's2';
    for (const premium of [false, true])
      for (const t of [S1.tracksFromMs - 1, S1.toMs + DAY]) add('passBuyBlock', [se, g, premium, bought, t], bp.passBuyBlock(se, g, { premium, bought, nowMs: t }));
  }
  for (const v of ['', 'glyph:cog icon:aetherium glyph:cog nope', 'aura:aetherwings  title:tremorborn', null])
    add('passItemsOf', [v], bp.passItemsOf(v));
  const held = ['glyph:cog', 'glyph:tonalfork', 'icon:lexicon', 'glyph:cog', 'nocolon', 'glyph:'];
  for (const k of ['glyph', 'icon', 'nocolo', 'title']) add('passKeysOf', [held, k], bp.passKeysOf(held, k));
  const cards = [
    null,
    7,
    { season: 's2' },
    { season: 's1' },
    {
      season: 's1',
      open: true,
      stage: 1,
      tracks: { premium: true },
      bought: ['glyph:cog', 'glyph:cog', 'nope', 3, 'aura:aetherium'],
      today: 55,
      spent: { free: 200, premium: -4 },
      challenges: [{ key: 'tremor-foes', n: 140, paid: true }, { key: 'halls-make', n: 3.5 }, null, { key: 'heart-sea', n: 12, paid: 'yes' }],
    },
    { season: 's1', open: 'true', stage: 3, today: 101, spent: [], challenges: 'x' },
    { season: 's1', stage: -1, today: 100, spent: null, tracks: null },
    { season: 's1', stage: 2.5 },
  ];
  for (const c of cards) add('passCardOf', [c], bp.passCardOf(c));
  // the client's own reading of a body
  for (const e of [{ mobileType: 289 }, { mobileType: 15, passConstruct: true }, { mobileType: 15 }, { worldBoss: true, mobileType: 290 }, { mobileType: 1, eliteFoe: true }])
    add('passFoeSource', [e], pc.passFoeSource(e));
  save('pass.json');
}

/** Made-up gate scans: a Bay scan by MapsFile's ids and two theatres' past it by world keys. */
function scans(r) {
  const bay = { byRegion: new Map(), towns: [{ name: 'Daggerfall' }, { name: '' }, { name: 'Wayrest' }, null], townAt: {} };
  for (const region of [5, 17, 61, 0]) {
    const ids = [];
    const x0 = rint(r, 0, 900),
      y0 = rint(r, 0, 450);
    const n = region === 0 ? 3 : rint(r, 6, 60);
    for (let i = 0; i < n; i++) {
      const id = (y0 + rint(r, 0, 40)) * 1000 + x0 + rint(r, 0, 90);
      ids.push(id);
      if (r() < 0.5) bay.townAt[id] = rint(r, 0, 3);
    }
    bay.byRegion.set(region, ids);
  }
  const theatres = [];
  for (const [t, cx0, cy0] of [
    [3, -40, -60],
    [9, 20, -10],
    [8, 30, 25],
  ]) {
    const sc = { theatre: t, byArea: new Map(), towns: [{ name: 'Solitude' }, { name: 'Windhelm' }], townOf: new Map() };
    for (let d = 0; d < 4; d++) {
      const cx = cx0 + d,
        cy = cy0 + (d % 2);
      const area = grid.areaOfDistrict(t, cx + Math.floor(grid.DISTRICTS_ACROSS / 2), cy + Math.floor(grid.DISTRICTS_ACROSS / 2));
      if (area < 0) continue;
      const [dx, dy] = grid.districtOfArea(area);
      const keys = [];
      for (let i = 0; i < rint(r, 5, 40); i++) {
        const px = dx * grid.DISTRICT_PX - grid.WORLD_PIXEL_SPAN + rint(r, 0, 95);
        const py = dy * grid.DISTRICT_PX - grid.WORLD_PIXEL_SPAN + rint(r, 0, 95);
        const key = grid.worldPixelKey(px, py);
        keys.push(key);
        if (r() < 0.4) sc.townOf.set(key, rint(r, 0, 1));
      }
      sc.byArea.set(area, keys);
    }
    theatres.push(sc);
  }
  return { bay, theatres };
}
const scanJson = (s) => ({
  ...s,
  byRegion: s.byRegion ? [...s.byRegion] : undefined,
  byArea: s.byArea ? [...s.byArea] : undefined,
  townOf: s.townOf ? [...s.townOf] : undefined,
});

function world(outDir) {
  const { add, save } = cases(outDir);
  const S1 = bp.PASS_SEASONS[0];
  for (let i = -2; i < 70; i++) {
    const t = S1.fromMs + i * DAY + (i % 5) * 1000 + (i % 3) * 3_600_000 + (i % 7) * 333;
    add('seasonStageAt', [t], sw.seasonStageAt(t) && { ...sw.seasonStageAt(t), season: sw.seasonStageAt(t).season.id });
    for (const dt of [0, 1, 999, 1200, 1201, 3000, 5999, 6000, 7000]) add('tremorAt', [t - (t % 3_600_000) + dt], sw.tremorAt(t - (t % 3_600_000) + dt));
  }
  for (let i = 0; i < 300; i++) {
    const a = [i % 3, i % 4, (i * 37) % 9000, i % 5, i];
    add('fissureRoll', a, sw.fissureRoll(...a));
    if (i < 120) add('fissureSpotLocal', a.slice(0, 4), sw.fissureSpotLocal(...a.slice(0, 4)));
  }
  for (const a of [0, 5, 61, 62, 63, 70, 1000, 50000, -1]) add('areaName', [a], grid.areaName(a));
  for (let s = 0; s < 6; s++) {
    const r = recorded(0x5ea + s).next;
    const { bay, theatres } = scans(r);
    for (const n of [1, 2])
      for (const stage of [0, 1, 2, 3]) {
        add('stageFissures', [n, stage, scanJson(bay)], sw.stageFissures(n, stage, bay));
        for (const th of theatres) {
          add('theatreFissures', [n, stage, scanJson(th)], sw.theatreFissures(n, stage, th));
          for (const area of th.byArea.keys()) {
            add('areaBox', [scanJson(th), area], sw.areaBox(th, area));
            add('areaFissures', [n, stage, area, scanJson(th)], sw.areaFissures(n, stage, area, th));
          }
        }
      }
    const fs = sw.stageFissures(1, 2, bay);
    for (const f of fs.slice(0, 4))
      for (const gate of [null, { px: f.px, py: f.py }, { px: f.px + 1, py: f.py - 1 }, { px: f.px + 2, py: f.py }]) {
        add('fissureUnderGate', [f, gate], sw.fissureUnderGate(f, gate));
        add('fissureRoster', [f], sw.fissureRoster(f));
      }
  }
  add('areaFissures', ['bay-theatre', 1, 0, 5], sw.areaFissures(1, 0, 5, { theatre: 0, byArea: new Map([[5, [1]]]) }));
  add('constants', [], {
    salt: sw.SEASON_SALT,
    every: sw.TREMOR_EVERY_MS,
    ms: sw.TREMOR_MS,
    kick: sw.TREMOR_KICK,
    by: sw.FISSURES_BY_STAGE,
    heart: sw.HEART_STAGE,
    apart: sw.FISSURE_APART_PX,
    draws: sw.FISSURE_DRAWS,
    gate: sw.FISSURE_GATE_PX,
    road: sw.FISSURE_ROAD_M,
    roster: sw.FISSURE_ROSTER,
    escort: sw.HEART_ESCORT,
    colossus: sw.COLOSSUS_MOBILE,
    host: [host.SEASON_BUILD_M, host.SEASON_STEAM_M, host.SEASON_STEAM_MS, host.SEASON_HUM_M, host.SEASON_HUM_MS, host.SEASON_SPRING_M, host.SEASON_RING_M, host.SEASON_LEAVE_M, host.SEASON_QUIET_MS, host.SEASON_ORPHAN_MS, host.SEASON_RESTAND_MS, host.SEASON_ALERT_M, host.COLOSSUS_TRAITS, host.COLOSSUS_BAR_M, host.TREMOR_KICK_MS, host.TREMOR_DUST_MS, host.SEASON_QUIET_STORE, host.SEASON_MAUL_ASKS, host.SEASON_MAUL_ASK_MS, host.SEASON_MAUL_HELD_STORE, host.SEASON_MAUL_REASK_MS, host.fissureBucket('1.2.3.0')],
    maul: { record: RESONANT_MAUL, template: RESONANT_MAUL_TEMPLATE, material: RESONANT_MAUL_MATERIAL },
  });
  add('words', [], {
    tremor: words.TREMOR_TEXT.map((f) => f()),
    fissure: Object.fromEntries(Object.entries(words.FISSURE_TEXT).map(([k, f]) => [k, f('Wayrest')])),
    colossus: Object.fromEntries(Object.entries(words.COLOSSUS_TEXT).map(([k, f]) => [k, f('Wayrest')])),
  });
  save('season.json');
}

// ═══ THE CLIENT ══════════════════════════════════════════════════════════════════════════════════════════════════════
const flush = async () => {
  for (let i = 0; i < 40; i++) await new Promise((res) => setImmediate(res));
};

function fakeApi(r, S, calls) {
  const keys = [...bp.PASS_CHALLENGES.map((c) => c.key), 'nope'];
  const answer = (method) => {
    const x = r();
    if (x < 0.05) return { throw: true };
    if (x < 0.09) return { value: null };
    const today = Math.floor(Math.floor(S.now / 1000) / 86400);
    if (method === 'mine') {
      if (x < 0.2) return { value: { ok: false, error: pick(r, ['offline', 'auth']) } };
      return {
        value: {
          ok: true,
          data: { season: 's1', open: r() < 0.8 ? true : r() < 0.6 ? false : undefined, today: pick(r, [0, 40, 99, 100, undefined]), bought: ['glyph:cog'] },
        },
      };
    }
    if (x < 0.3) return { value: { ok: false, error: pick(r, ['offline', 'server']) } };
    if (x < 0.34) return { value: { ok: false, error: 'busy', status: 503 } };
    if (x < 0.5) return { value: { ok: false, error: pick(r, ['capped', 'closed', 'rate', 'progress-play', 'progress-seat', 'trade-held', 'auth']) } };
    return {
      value: {
        ok: true,
        data: {
          gained: pick(r, [0, 1, 4, 20, 2.5]),
          today: pick(r, [10, 60, 100, 120, undefined]),
          day: pick(r, [today, today, today - 1, undefined]),
          done: r() < 0.3 ? [pick(r, keys), pick(r, keys)] : undefined,
          repeat: r() < 0.2 ? true : undefined,
        },
      },
    };
  };
  const ask =
    (method) =>
    (...args) => {
      const a = answer(method);
      calls.push([method, args, a.throw ? { throw: true } : { value: a.value ?? null }]);
      return a.throw ? Promise.reject(new Error('down')) : Promise.resolve(a.value);
    };
  return { me: () => S.me, guest: () => S.guest, mine: ask('mine'), find: ask('find') };
}

function opsFor(r) {
  const ops = [['bind']];
  const ents = [{ mobileType: 289 }, { mobileType: 15 }, { mobileType: 146 }, { mobileType: 3, passConstruct: true }, { mobileType: 3, worldBoss: true }, { mobileType: 3, eliteFoe: true }];
  const kinds = ['fish-caught', 'breach-closed', 'rite-broken', 'elite-foe-slain', 'warden-felled', 'port-reached', 'nope'];
  const sources = [...Object.keys(bp.PASS_SOURCES), 'nope'];
  for (let k = 0; k < 40; k++) {
    const x = r();
    if (x < 0.3) ops.push(['find', pick(r, sources)]);
    else if (x < 0.4) ops.push(['kill', rint(r, 0, 8), pick(r, ents)]);
    else if (x < 0.46) ops.push(['acts', [pick(r, kinds), pick(r, kinds), pick(r, kinds)]]);
    else if (x < 0.5) ops.push(['quest', r() < 0.7]);
    else if (x < 0.53) ops.push(['bounty']);
    else if (x < 0.57) ops.push(['refresh']);
    else if (x < 0.66) ops.push(['set', { now: bp.PASS_SEASONS[0].fromMs + rint(r, -12, 30) * DAY + rint(r, 0, 86_399) * 1000 }]);
    else if (x < 0.7) ops.push(['set', { online: r() < 0.75 }]);
    else if (x < 0.73) ops.push(['set', { me: pick(r, ['acc1', 'acc2', null]) }]);
    else if (x < 0.75) ops.push(['set', { guest: r() < 0.3 }]);
    else if (x < 0.78) ops.push(['set', { flip: rint(r, 0, 3) }]);
    else if (x < 0.8) ops.push(['unbind']);
    else if (x < 0.84) ops.push(['bind']);
    else ops.push(['find', pick(r, ['foe', 'world', 'construct'])]);
  }
  return ops;
}

async function client(outDir) {
  const out = [];
  for (let si = 0; si < 40; si++) {
    pc._resetPassClientForTests();
    const r = recorded(0xba55 + si).next;
    const S1 = bp.PASS_SEASONS[0];
    const S = { now: S1.fromMs + (si % 6) * 3 * DAY + 3_600_000 * (si % 11), online: si % 8 !== 7, me: si % 9 === 4 ? null : 'acc1', guest: false, flip: 6 };
    const storage = memoryStorage();
    if (si % 3 === 0)
      storage.setItem(
        pc.PASS_FINDS_STORE,
        JSON.stringify({
          acc1: [
            { rid: 'kept-old', source: 'foe', at: S.now - 2 * DAY },
            { rid: 'kept-new', source: 'elite', at: S.now - 3_600_000 },
            { rid: 7, source: 'foe', at: S.now },
            { rid: 'kept-bad', source: 'nope', at: S.now },
          ],
          acc2: [{ rid: 'other', source: 'foe', at: S.now - 10 }],
        }),
      );
    if (si % 3 === 1) storage.setItem(pc.PASS_FINDS_STORE, 'not json');
    const start = tagged({ ...S, store: storage.getItem(pc.PASS_FINDS_STORE) });
    const calls = [];
    const events = [];
    const waits = [];
    let ridN = 0;
    const api = fakeApi(r, S, calls);
    const doors = {
      online: () => S.online,
      nowMs: () => S.now,
      onEvent: (e) => events.push(e),
      wait: async (ms) => {
        waits.push(ms);
        if (--S.flip <= 0) S.online = false;
      },
      rid: () => (++ridN).toString(16).padStart(16, '0'),
      storage,
      api,
    };
    const ents = new Map();
    const steps = [];
    for (const op of opsFor(r)) {
      const c0 = calls.length,
        e0 = events.length,
        w0 = waits.length;
      let res = null;
      switch (op[0]) {
        case 'bind':
          pc.bindPass(doors);
          break;
        case 'unbind':
          pc.bindPass(null);
          break;
        case 'refresh':
          res = await pc.refreshPass();
          break;
        case 'find':
          res = await pc.askPassFind(op[1]);
          break;
        case 'kill':
          if (!ents.has(op[1])) ents.set(op[1], { ...op[2] });
          op[2] = ents.get(op[1]);
          reportPlayerKill(op[2]);
          break;
        case 'acts':
          for (const k of op[1]) noteAct(k);
          break;
        case 'quest':
          pc.passQuestEnded({ questSuccess: op[1] });
          break;
        case 'bounty':
          res = await pc.passBountyPaid();
          break;
        case 'set':
          Object.assign(S, op[1]);
          break;
      }
      await flush();
      const raw = storage.getItem(pc.PASS_FINDS_STORE);
      let store;
      try {
        store = JSON.parse(raw);
      } catch {
        store = raw;
      }
      steps.push({
        op: tagged(op),
        res: tagged(res),
        calls: tagged(calls.slice(c0)),
        events: events.slice(e0),
        waits: waits.slice(w0),
        state: tagged(pc.passState()),
        live: pc.passLive(),
        store,
        flip: S.flip,
        online: S.online,
      });
    }
    out.push({ start, steps });
  }
  pc._resetPassClientForTests();
  writeFileSync(join(outDir, 'pass_client.json'), JSON.stringify(out));
}

export default async function (outDir) {
  law(outDir);
  world(outDir);
  await client(outDir);
}
