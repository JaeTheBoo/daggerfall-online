// The starts (systems/starts/*) and first-visit keys (systems/firstVisit/firstVisitStore.js) as the JS answers them.
import * as S from '../../../src/systems/starts/starts.js';
import { startLairSites, wantMatches, START_SITE_MIN, START_SITE_REACH } from '../../../src/systems/starts/startSite.js';
import { START_PLACE_ROWS } from '../../../src/systems/starts/startPlaces.js';
import { lairCellOf, lairSite } from '../../../src/world/tamrielDungeons.js';
import * as FV from '../../../src/systems/firstVisit/firstVisitStore.js';
import { rng, PAST_BAY } from './common.mjs';

// A made-up world both sides compute the same way (tests/starts.rs `FakeWorld`).
const h = (px, py) => (Math.imul(px, 73856093) ^ Math.imul(py, 19349663)) >>> 0;
const fake = (province) => ({
  rollAt: (px, py) => (h(px, py) % 5 === 0 ? null : { type: [4, 7, 10, 12][h(px, py) % 4], dungeonType: (h(px, py) >>> 3) % 19 }),
  free: (px, py) => h(px, py) % 7 !== 0,
  provinceAt: (px, py) => (h(px, py) % 11 === 0 ? 'Elsewhere' : province),
});

export default async function (rec) {
  rec.note('STARTS', [], S.STARTS);
  rec.note('START_QUESTS', [], S.START_QUESTS);
  rec.note('START_PLACE_ROWS', [], START_PLACE_ROWS);
  rec.note('consts', [], [S.BAY_START_QUEST, S.HAND_START_QUEST, S.MAIN_QUEST_OPENER, S.START_SITE_ID_BASE, START_SITE_MIN, START_SITE_REACH]);
  const names = ['_STARTIB', '_startsk', '_STARTHD', '_BRISIEN', '', 'x', '_StArTsU', null, undefined, 5];
  for (const n of names) {
    rec.call('isStartQuestName', S.isStartQuestName, n);
    rec.call('carriesWrit', S.carriesWrit, n);
  }
  for (const k of ['IliacBay', 'Skyrim', 'Sumurset', 'skyrim', '', 'Nowhere']) rec.call('startByKey', (k) => S.startByKey(k)?.key ?? null, k);
  for (const r of ['Breton', 'Redguard', 'Nord', 'DarkElf', 'Argonian', 'Khajiit', 'WoodElf', 'HighElf', 'Imperial', 'Orc', ''])
    rec.call('homelandStart', (r) => S.homelandStart(r).key, r);
  for (const s of S.STARTS) rec.call('startSiteId', (k) => S.startSiteId(S.startByKey(k)), s.key);
  for (const id of [0x5a7000, 0x5a7001, 0x5a7007, 0x5a7008, 0x5a6fff, '0x5a7002', 5926916.5, 'x', null])
    rec.call('startOfSiteId', (id) => S.startOfSiteId(id)?.key ?? null, id);
  for (const want of [['DungeonLabyrinth', 'Crypt'], ['DungeonRuin', '*'], ['Nope', '*'], ['DungeonKeep', 'Nope']])
    for (const [t, d] of [[4, 0], [10, 7], [7, 3], [4, 255], [0xffff, 0]]) rec.call('wantMatches', wantMatches, want, t, d);
  // lairCellOf, sampled widely (the Rust test computes it; these pin its constants)
  const r = rng(7);
  for (let i = 0; i < 400; i++) {
    const px = Math.floor(r() * 9000) - 1100, py = Math.floor(r() * 5000) - 1100;
    rec.call('lairCellOf', lairCellOf, px, py);
  }
  // start dungeons round the Bay and past it (every province's start, each capital stood in for by a pixel)
  const centres = [[500, 250], ...PAST_BAY, [3000, 2000], [-1020, -1020]];
  for (const s of S.STARTS) {
    for (const c of centres) {
      const w = { centre: { px: c[0], py: c[1] }, ...fake(s.province) };
      const sites = {};
      for (let dy = -START_SITE_REACH; dy <= START_SITE_REACH; dy++)
        for (let dx = -START_SITE_REACH; dx <= START_SITE_REACH; dx++) {
          const cell = lairCellOf(c[0] + dx, c[1] + dy);
          if (cell >= 0 && !(cell in sites)) sites[cell] = lairSite(cell);
        }
      rec.note('startLairSites', [s.key, c, sites], startLairSites(s, w));
    }
  }
  rec.note('startLairSites', ['Skyrim', null, {}], startLairSites(S.STARTS[1], { centre: null, ...fake('Skyrim') }));
  // first-visit keys
  const enc = new TextEncoder();
  const bytesCases = [[], [1], Array.from({ length: 300 }, (_, i) => (i * 37) & 255)];
  for (const n of [65536, 65537, 131072, 140001]) bytesCases.push(Array.from({ length: n }, (_, i) => (i * 131 + (i >> 8)) & 255));
  for (const b of bytesCases) rec.note('bytesStamp', [b.length], FV.bytesStamp(Uint8Array.from(b)));
  for (const p of [[], ['a'], ['a', 'b'], ['', null, undefined, 'x'], ['héllo', 'ünï', '\u{1f600}'], [1, 2.5]])
    rec.call('textStamp', FV.textStamp, ...p);
  rec.call('fnv1a', (s) => FV.fnv1a(enc.encode(s)), 'BLOCKS.BSA');
  const pins = { roads: '0a1b2c3d', bad: 'XYZ', short: 'abc', up: 'ABCDEF12' };
  for (const c of ['roads', 'bad', 'short', 'up', 'none']) rec.call('firstVisitPin', FV.firstVisitPin, c, pins);
  for (const [k, s, keep] of [['fv-a:1', 'fv-a:', 'fv-a:2'], ['fv-a:2', 'fv-a:', 'fv-a:2'], ['fv-b:1', 'fv-a:', 'x'], [5, 'fv', 'x']])
    rec.call('staleKey', FV.staleKey, k, s, keep);
  // build-through over a Map store: [stored, builds, setOk, acceptAll]
  for (const [stored, built, ok, acc] of [[null, 5, true, false], [7, 5, true, false], [7, 5, true, true], [null, null, true, false], [null, 5, false, false], ['', 9, true, false]]) {
    const m = new Map();
    m.set('fv-x:old', 1);
    if (stored != null) m.set('fv-x:k', stored);
    const store = {
      get: async (k) => m.get(k) ?? null,
      set: async (k, v) => (ok ? (m.set(k, v), true) : null),
      sweep: async (scope, keep) => { for (const k of [...m.keys()]) if (FV.staleKey(k, scope, keep)) m.delete(k); },
    };
    const accept = acc ? () => true : (v) => typeof v === 'number';
    const got = await FV.keptAnswer({ key: 'fv-x:k', scope: 'fv-x:', build: () => built, accept, store });
    rec.note('keptAnswer', [stored, built, ok, acc], { ...got, store: Object.fromEntries(m) });
  }
}
