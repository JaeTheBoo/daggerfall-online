// The scene hosts' display halves the scb windows port holds, against the JS: chatSafetyHost.js (the staff line
// menu), delve/delveProps.js and delveLitany.js (the pieces seen and heard), seatFestival.js (the lanterns and the
// music), staffViewHost.js (the tags' crowds and words), iliacTableGame.js (the log lines), caravanHost.js (the
// leader's lines), poiEditorHost.js (a box's edges), decor/decorBase.js (a room's pieces kept out) and the lines of
// realmHomeHost.js, foragingWait.js, guildHallPress.js. Reads no game data. Read by the scb_windows tests in
// dfo-hosts, dfo-ui-social, dfo-ui-systems, dfo-ui-world and dfo-scene.
import { register } from 'node:module';
import { existsSync } from 'node:fs';

// src/firstVisitPins.js is made by npm's postinstall; a checkout without it gets an empty table.
if (!existsSync(new URL('../../../src/firstVisitPins.js', import.meta.url))) {
  register(
    'data:text/javascript,' +
      encodeURIComponent(
        `export async function resolve(s, c, next) {
          if (s.endsWith('/firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
          return next(s, c);
        }`,
      ),
  );
}

const CS = await import('../../../src/scenes/chatSafetyHost.js');
const DP = await import('../../../src/scenes/delve/delveProps.js');
const DL = await import('../../../src/scenes/delve/delveLitany.js');
const LAW = await import('../../../src/net/delve/delveLaw.js');
const SF = await import('../../../src/scenes/seatFestival.js');
const SV = await import('../../../src/scenes/staffViewHost.js');
const IL = await import('../../../src/scenes/iliacTableGame.js');
const CV = await import('../../../src/scenes/caravanHost.js');
const PE = await import('../../../src/scenes/poiEditorHost.js');
const DB = await import('../../../src/scenes/decor/decorBase.js');
const RH = await import('../../../src/scenes/realmHomeHost.js');
const FW = await import('../../../src/scenes/foragingWait.js');
const GH = await import('../../../src/scenes/guildHallPress.js');

const plain = (v) => JSON.parse(JSON.stringify(v));

function staffMenu() {
  const glyphs = [[], ['gm'], ['mod'], ['shadowfang'], ['dev'], ['mod', 'dev'], ['shadowfang', 'mod']];
  return glyphs.map((g) => ({ glyphs: g, acts: CS.staffLineActs(g) }));
}

const SITES = [
  { i: 0, kind: 'wellsprings', x: 10, y: 2, z: -4, r: 6, tier: 'normal', vault: [10, 2, 2] },
  { i: 1, kind: 'vigil', x: -3.5, y: 0, z: 8.25, r: 5, tier: 'elite', vault: [-3.5, 0, 8.25] },
  { i: 2, kind: 'seals', x: 0, y: 1, z: 0, r: 7, tier: 'normal', vault: [6, 1, 0] },
  { i: 3, kind: 'brazier', x: 4, y: -2, z: 4, r: 5.5, tier: 'normal', vault: [4, -2, 10] },
  { i: 4, kind: 'weighing', x: -7, y: 3, z: -7, r: 6, tier: 'normal', vault: [-13, 3, -7] },
  { i: 5, kind: 'litany', x: 0, y: 0, z: 0, r: 5, tier: 'normal', vault: [0, 0, 5] },
];
const P = LAW.DP;
const VIEWS = [
  null,
  { p: P.idle, k: 0 },
  { p: P.spring, k: 3, hp: [100, 0, 40], hx: 100 },
  { p: P.captain, k: 0, hp: [0, 0], hx: 0 },
  { p: P.work, k: 4, hp: [10, 0, 5, 0], hx: 20, lb: 5, fl: LAW.FLAME.lying, fx: [1, 2, 3], wt: [] },
  { p: P.work, k: 3, hp: [], hx: 0, lb: 2, fl: LAW.FLAME.carried },
  { p: P.sunk, k: 5, hp: [1, 1, 1, 1, 1], hx: 1 },
  { p: P.gather, k: 0, lt: 40 },
  { p: P.work, k: 0, lt: 0 },
  {
    p: P.work,
    k: 3,
    wt: [
      { s: LAW.WEIGHT.carried, p: 0, x: 0, y: 0, z: 0 },
      { s: LAW.WEIGHT.plate, p: 2, x: 0, y: 0, z: 0 },
      { s: LAW.WEIGHT.floor, p: 0, x: 1.5, y: 3, z: -2.5 },
    ],
  },
];
const CLOCKS = [
  { look: 'tomb', seed: 7, s: 10, broke: [], rose: 9.5, won: false },
  { look: 'pool', seed: 12345, s: 20.5, broke: [20.1, 15, 20.4, NaN], rose: 20, won: false },
  { look: 'altar', seed: 0, s: 3, broke: [2.5, 2.95], rose: 0, won: true },
];
function delve() {
  const crystals = [],
    flames = [],
    weights = [];
  for (const site of SITES)
    VIEWS.forEach((v, vi) => {
      CLOCKS.forEach((c, ci) => {
        const out = DP.pieceCrystals(site, v, c).map((q) => ({ ...q, at: [...q.at], color: [...q.color] }));
        crystals.push({ site: site.i, view: vi, clock: ci, out });
      });
      for (const won of [false, true]) flames.push({ site: site.i, view: vi, won, out: DP.siteFlames(site, v, won) });
      weights.push({ site: site.i, view: vi, out: DP.weightPlaces(site, v) });
    });
  const looks = [];
  const leds = [
    null,
    { p: P.won, ec: 0, sh: 0, order: [2, 0, 1], next: 0 },
    { p: P.show, ec: 1500, sh: 0, order: [2, 0, 1], next: 0 },
    { p: P.show, ec: 3500, sh: 0, order: [2, 0, 1], next: 0 },
    { p: P.show, ec: -10, sh: 0, order: [2, 0, 1], next: 0 },
    { p: P.work, ec: 9000, sh: 0, order: [3, 1, 0, 2], next: 2 },
  ];
  const wrongs = [null, { j: 1, at: 8500 }, { j: 2, at: 8000 }, { j: 9, at: 9000 }];
  leds.forEach((led, li) =>
    wrongs.forEach((w, wi) => {
      for (const t of [undefined, 8600, 9300]) {
        looks.push({ led: li, wrong: wi, t: t ?? null, k: 4, out: DL.plateLooks(led, 4, w, [], t ?? led?.ec ?? 0), shown: DL.shownPlate(led) });
      }
    }),
  );
  const types = Array.from({ length: 20 }, (_, d) => DP.sourceLook(d));
  const S = DL.DELVE_SOUNDS;
  const sounds = {
    chime: [0, 1, 2, 5].map((n) => ({ n, ...S.chime(n) })),
    named: Object.fromEntries(['wrong', 'wake', 'won', 'rise', 'shatter', 'ignite', 'thud'].map((k) => [k, { ...S[k] }])),
  };
  return { sites: SITES, views: VIEWS, clocks: CLOCKS.map((c) => ({ ...c, broke: c.broke.map((b) => (Number.isFinite(b) ? b : null)) })), leds, wrongs, crystals, flames, weights, looks, types, sounds };
}

function festival() {
  const anchors = [
    { top: [1, 3.5, 2], right: [1, 0, 0], out: [0, 0, 1] },
    { top: [-4.25, 2, 7.5], right: [0, 0, 1], out: [-0.6, 0, 0.8] },
  ];
  return {
    lanterns: SF.festivalLanternsOf(anchors),
    anchors,
    env: ['city', 'tavern', 'wilderness'].flatMap((e) => [true, false, 1].map((f) => ({ e, f: f === true, ff: f, out: SF.festivalEnvironment(e, f) }))),
  };
}

function staffView() {
  const sets = [
    [
      [100, 100, 'a', 'Ada', ''],
      [110, 100, 'b', 'Bo', ''],
      [400, 100, 'c', 'Cy', 'gold · WATCH'],
    ],
    [
      [0, 0, 'a', 'Aaaaaaaaaaaaaaaaaaa', 'xx'],
      [60, 20, 'b', 'B', ''],
      [140, 30, 'c', 'Ccccccccccc', 'concealed'],
      [600, 600, 'd', 'D', ''],
      [620, 630, 'e', 'Eeeeee', '1 monster'],
      [700, 300, 'f', 'F', ''],
    ],
  ];
  const crowds = sets.map((set) =>
    SV.crowded(set.map(([x, y, id, name, line]) => ({ p: { x, y }, m: { id, name, line } }))).map((g) => ({
      key: g.key,
      x: g.x,
      y: g.y,
      ids: g.members.map((m) => m.id),
    })),
  );
  const flags = [null, { level: null, why: 'x', watch: false }, { level: 'red', why: 'gold', watch: true }, { level: 'amber', why: '', watch: false }];
  const words = flags.flatMap((f) => [0, 1, 3].flatMap((n) => [false, true].map((c) => ({ f, n, c, out: SV.staffTagWords(f, n, c) }))));
  const keys = flags.filter(Boolean).map((f) => ({ f, out: SV.staffFlagKey(f) }));
  return { sets, crowds, words, keys };
}

function iliac() {
  const names = ['Me', 'Bram'];
  const off = [
    { t: 'game', holdings: ['a', 'b'], forKeeps: true },
    { t: 'game', holdings: ['c'] },
    { t: 'commit', p: 0, n: 1 },
    { t: 'commit', p: 1, n: 1 },
    { t: 'commit', p: 1, n: 0 },
    { t: 'commit', p: 2, n: 0 },
    { t: 'turn', turn: 3 },
    { t: 'unveil' },
    { t: 'other' },
  ].map((e) => ({ e, out: IL.iliacEventLine(e, names) }));
  const onNames = ['Ada', null];
  const on = [];
  for (const me of [0, 1, -1])
    for (const e of [
      { t: 'sit', seat: 0 },
      { t: 'sit', seat: 1 },
      { t: 'leave', seat: 0, idle: true, name: 'Ada' },
      { t: 'leave', seat: 1, idle: true },
      { t: 'leave', seat: 1 },
      { t: 'leave', seat: 0, name: 'Ada' },
      { t: 'gone', seat: 1 },
      { t: 'back', seat: 0 },
      { t: 'game', holdings: ['x', 'y'], ranked: true },
      { t: 'commit', seat: 0, timeout: true },
      { t: 'commit', seat: 0 },
      { t: 'commit', seat: 1, timeout: true },
      { t: 'commit', seat: 1 },
      { t: 'turn', turn: 7 },
      { t: 'unveil' },
      { t: 'end', how: 'left', winner: 0 },
      { t: 'end', how: 'left', winner: 1 },
      { t: 'end', how: 'void', winner: 1 },
      { t: 'end', how: 'power', winner: 1 },
    ])
      on.push({ e, me, out: IL.iliacOnlineLine(e, onNames, me) });
  const lasts = [
    null,
    { how: 'void' },
    { winner: null, how: 'power', names: ['A', 'B'] },
    { winner: 0, how: 'left', names: ['A', 'B'] },
    { winner: 1, how: 'holdings', names: ['A', null] },
    { winner: 0, how: 'power', names: [] },
    { winner: 1, how: 'time', names: ['A', 'B'] },
  ].map((l) => ({ l, out: IL.lastLineOf(l) }));
  const tempers = [0, 1, 2, 3, -1, 4294967295, 123456789].map((s) => ({ s, out: IL.iliacTemperOf(s) }));
  return { names, off, onNames, on, lasts, tempers, refusals: IL.ILIAC_ONLINE_REFUSALS };
}

function caravan() {
  const L = CV.CARAVAN_LINES;
  return {
    ask: L.ask('Ilse'),
    hired: L.hired('Ilse', 120),
    noCoin: L.noCoin('Ilse'),
    bandTook: L.bandTook('Ilse'),
    yield: L.yield('Ilse'),
    paid: L.paid('Ilse', 80),
    paidRobbed: L.paidRobbed('Ilse', 80),
    broken: L.broken('Ilse'),
    turned: L.turned('Ilse'),
    fell: L.fell('Ilse'),
    betrayed: L.betrayed('Ilse'),
  };
}

function decor() {
  const room = DB.createBaseRoom({ drawList: [], batches: () => [], lights: () => [], collider: null });
  room.addModel('m1:74237', { model: 74237, draw: {}, cpu: null, matrix: null, at: [0, 0, 0] });
  room.addFlat('f2:210.1', { flat: 'f', batch: {}, at: [1, 0, 1] });
  room.addModel('m3:60512', { model: 60512, draw: {}, cpu: null, matrix: null, at: [2, 0, 2], aabb: { min: [1, 0, 1], max: [3, 1, 3] } });
  room.addModel('m4:100', { model: 100, draw: null, cpu: null, matrix: null, at: null });
  room.furnish('m3:60512', { items: [{}] });
  const steps = [
    ['f2:210.1', 'm3:60512', 'bad', 'm9:1', 'intdoor:3'],
    ['m1:74237', 'm1:74237', 'm4:100'],
    'nope',
    [],
    ['m01:1'],
  ].map((keys) => {
    const ok = room.setHidden(keys);
    return {
      keys,
      ok,
      hidden: room.hidden(),
      aims: room.aimTargets().map((a) => ({ key: a.key, min: a.aabb.min, max: a.aabb.max, mesh: a.meshCollider })),
    };
  });
  return { steps };
}

export default function scbWindows() {
  return {
    staffMenu: staffMenu(),
    spans: [0, 30, 60, 90, 1440, 2880, 7 * 1440, 120].map((m) => m),
    delve: delve(),
    festival: festival(),
    staffView: staffView(),
    iliac: iliac(),
    caravan: caravan(),
    boxLines: plain(PE.boxLines([-1, 0.5, 2, 3, 4.25, 9], [1, 0.7, 0.25, 0.9])),
    decor: decor(),
    homeLine: [null, 0, 1, 42, -3, 2.5].map((n) => ({ n, out: RH.homeLineText(n) })),
    waitLine: ['', 'Chop and Gather Wood'].map((l) => ({ l, out: FW.waitLine(l) })),
    bankerShut: GH.GUILD_BANKER_SHUT(),
  };
}
