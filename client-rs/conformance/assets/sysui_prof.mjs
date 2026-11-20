// The professions pages' own laws (crate dfo-ui-systems, tests/prof.rs), run through the JS that owns each:
// src/ui/professions/profPages.js (storesRows, storesSplit, STATION_TILES, CRAFT_TIMES_MAX), craftHall.js (firstsLine,
// firstBadge, owedName), profHud.js (the toasts' queue) and profReticle.js (offsetOf, reachPx, marksOf), with the act
// laws' marks (mineAct.js, herbAct.js, professionLaw.js). Words and geometry only; no game data is read.
import { register } from 'node:module';
import { existsSync } from 'node:fs';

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

export default async function sysuiProf() {
  const pages = await import('../../../src/ui/professions/profPages.js');
  const hall = await import('../../../src/ui/professions/craftHall.js');
  const hud = await import('../../../src/ui/professions/profHud.js');
  const ret = await import('../../../src/ui/professions/profReticle.js');
  const law = await import('../../../src/net/professionLaw.js');
  const node = await import('../../../src/net/nodeLaw.js');
  const mine = await import('../../../src/systems/mineAct.js');
  const herb = await import('../../../src/systems/herbAct.js');

  // the Stores: real material keys, every count kind, names as the law gives them
  const keys = [
    ...new Set([...Object.values(node.VEIN_TABLES).flat(), ...Object.values(node.WOOD_TABLES).flat(), ...law.NO_PACK_FORM]),
  ].slice(0, 40);
  const stores = new Map();
  keys.forEach((k, i) => {
    stores.set(k, {
      material: k,
      own: (i * 7) % 5,
      bought: (i * 3) % 4,
      gold: i % 6 === 0 ? 2 : 0,
      loose: i % 5 === 0 ? 1 : 0,
      carried: i % 9 === 0 ? 3 : 0,
      uncounted: 0,
    });
  });
  const nameOf = (k) => node.material(k)?.name ?? k;
  const all = pages.storesRows(stores, { family: null, query: '', sort: 'tier' }, nameOf);
  const entries = all.map((r) => ({
    material: r.material,
    name: r.name,
    family: r.family,
    tier: r.tier,
    value: r.value,
    own: r.own,
    bought: r.bought,
    gold: r.gold | 0,
    loose: r.loose | 0,
    carried: r.carried,
    uncounted: r.uncounted,
    split: pages.storesSplit(r),
    withdrawable: law.withdrawable(r.material),
  }));
  const views = [];
  for (const family of [null, ...law.MATERIAL_FAMILIES.map(([f]) => f)]) {
    for (const query of ['', 'o', ' IR ', 'zz']) {
      for (const sort of ['tier', 'name', 'count']) {
        views.push({ family, query, sort, order: pages.storesRows(stores, { family, query, sort }, nameOf).map((r) => r.material) });
      }
    }
  }

  const standings = [null, { all: 0, spent: 0, share: 0, closed: false }, { all: 221, spent: 12, share: 500, closed: false },
    { all: 1500, spent: 1234, share: 1000, closed: true }];
  const owed = [
    { name: 'Longsword', tier: 6, kinds: ['Adamantium', 'Ebony', 'Orcish', 'Warforged'] },
    { name: 'Amulet', tier: 3, kinds: Array.from({ length: 41 }, (_, i) => `G${i}`) },
    { name: 'Bread', tier: 1, kinds: [] },
    { name: 'Axe', tier: 2, kinds: ['Iron'] },
    { name: 'Bow', tier: 2, kinds: ['Ash', 'Yew'] },
  ];

  // the toasts: a scripted run, the lines after each step
  const q = hud.createToastQueue();
  const steps = [['push', 'goods', true], ['push', 'a'], ['push', 'b'], ['push', ' '], ['push', 'c'], ['push', 'd'], ['tick', 1.5],
    ['push', 'e', true], ['tick', 1.6], ['push', 'f'], ['tick', 3]];
  const toasts = steps.map(([op, a, keep]) => {
    if (op === 'push') q.push(a, keep ? { keep: true } : null);
    else q.tick(a);
    return { op, a, keep: !!keep, lines: q.lines.map((l) => [l.text, l.keep]) };
  });

  const offsets = [];
  for (const p of [[0, 0], [5, 2.5], [-4, -2.5], [120, -95], [3.3, 1.1]]) {
    for (const aim of [null, { yaw: 1, pitch: -0.5 }]) {
      for (const focal of [500, 812.5]) offsets.push({ p, aim: aim ? [aim.yaw, aim.pitch] : null, focal, at: ret.offsetOf(p, aim, focal) });
    }
  }
  const kinds = ['mine', 'chop', 'hand', 'steady', 'trace', 'basket', 'fish'];
  return {
    entries,
    views,
    splits: entries.map((e) => e.split),
    firsts: standings.map((s) => ({ s, line: hall.firstsLine(s) })),
    badges: [true, false, null].map((o) => [o, hall.firstBadge(o)]),
    owed: owed.map((f) => ({ f, name: hall.owedName(f) })),
    toasts,
    offsets,
    reach: [0, 2.5, 3, -1, 40].map((d) => [d, ret.reachPx(d, 500)]),
    marks: kinds.flatMap((kind) => [false, true].map((gentle) => [kind, gentle, ret.marksOf({ state: { kind, gentle } })])),
    tiles: Object.entries(pages.STATION_TILES).map(([id, [name]]) => [id, name]),
    sections: pages.PROF_PAGE_SECTIONS.map((r) => r[1]),
    consts: {
      craftTimesMax: pages.CRAFT_TIMES_MAX,
      owedShown: pages.OWED_SHOWN,
      owedKindsMax: hall.OWED_KINDS_MAX,
      toastsMax: hud.PROF_TOASTS_MAX,
      toastS: hud.PROF_TOAST_S,
      bannerS: hud.PROF_BANNER_S,
      withdrawMax: law.WITHDRAW_MAX,
      rankMax: law.PROF_RANK_MAX,
      mineRadius: law.MINE_ACT.radiusDeg,
      ringFrom: law.CHOP_ACT.ringFrom,
      ringTo: law.CHOP_ACT.ringTo,
      traceStart: law.TRACE_ACT.startDeg,
      notch: ret.NOTCH_PX,
      arc: ret.ARC_PX,
      spread: ret.BASKET_SPREAD,
      hintMs: ret.HINT_MS,
      focal: ret.FOCAL_FALLBACK,
      minePoints: mine.MINE_POINTS,
      basketSpots: herb.BASKET_SPOTS,
    },
  };
}
