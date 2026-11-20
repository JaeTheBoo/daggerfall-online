// What a realm character's home did to its save (net/realm/homeChange.js) against
// crates/dfo-rulesc/src/net/realm/home_change.rs: fixtures/rulesc/net_home_change.json. Seeded saves with coin piles
// and letters in many lists, changes placed on them, and the told list's reads.
import * as H from '../../../src/net/realm/homeChange.js';
import { rulescCases, mulberry32 } from './cases.mjs';
import { netCases, mutants } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('consts', [], [H.USES_CLAMP, H.SKILL_PASS, H.SKILL_TOP, H.CHANGE_MOST, H.GOLD_CHANGE_MOST, H.TOLD_MAX, H.CHANGE_PIECES_MOST]);
const clone = (v) => structuredClone(v);
const uid = (n) => n.toString(16).padStart(16, '0');
for (let seed = 1; seed <= 90; seed++) {
  const rnd = mulberry32(seed);
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const piece = () =>
    pick([
      () => ({ group: 'Currency', templateIndex: 276, stackCount: pick([1, 5, 40, 0, -2, 2.5]) }),
      () => ({ group: 'MiscItems', templateIndex: 275, value: pick([10, 100, 1000, 0]), stackCount: 1 }),
      () => ({ group: 'Weapons', templateIndex: 113, uid: uid(seed) }),
    ])();
  const list = () => Array.from({ length: Math.floor(rnd() * 5) }, piece);
  const save = {
    goldPieces: pick([0, 10, 500, -3, 2.5, undefined]),
    items: list(),
    ...(rnd() < 0.5 ? { wagonItems: list() } : {}),
    ...(rnd() < 0.3 ? { modData: { 'come-sail-away': { packedCargoes: { a: list() } } } } : {}),
    ...(rnd() < 0.3 ? { sceneCache: { scenes: [{ sceneName: 'OnlineHome [x]', decorOwn: { k: piece() }, lootContainers: [{ items: list() }] }] } } : {}),
    ...(rnd() < 0.6 ? { lightSourceIndex: pick([0, 1, 2, 4, -1]) } : {}),
    skills: Array.from({ length: 35 }, () => pick([5, 50, 99, 100, 150, 200, 210])),
    ...(rnd() < 0.7 ? { skillUses: Array.from({ length: Math.floor(rnd() * 36) }, () => pick([0, 10, 19990, 3])) } : {}),
    masteredSkills: [pick([0, 3, 10]), pick([4, 20])],
  };
  if (save.goldPieces === undefined) delete save.goldPieces;
  add('countGold', [save], H.countGold(save));
  for (let k = 0; k < 4; k++) {
    const ch = { n: pick([1, 2, 0, 7]) };
    if (rnd() < 0.5) ch.c = pick([5, -5, -60, -100000, 1e9, 1e10, 0]);
    if (rnd() < 0.5) ch.p = pick([50, -50, -150, -1e6, 0.5]);
    if (rnd() < 0.5) ch.u = { [pick(['0', '3', '10', '34', '35', 'x'])]: pick([1, 30, 1e6, 0]), [pick(['1', '4'])]: 5 };
    if (rnd() < 0.4) ch.d = { [pick(['2', '3', '20'])]: pick([-1, -30, 5, 0]) };
    const only = pick([null, null, [3, 4], [0]]);
    const t = clone(save);
    const rest = H.placeChange(t, ch, only);
    add('placeChange', [clone(save), ch, only], { rest, target: t });
    if (k === 0) add('applyChange', [save, ch, only], H.applyChange(save, ch, only));
    add('changeValid', [ch], H.changeValid(ch));
  }
}
const sample = { n: 3, a: [{ uid: uid(1) }, { stackCount: 2 }], x: [uid(2)], b: [{ uid: uid(3) }], m: [{ uid: uid(4) }], u: { 3: 4 }, d: { 4: -2 }, c: 5, p: -7 };
for (const m of mutants(sample, undefined, 2)) add('changeValid', [m], H.changeValid(m));
for (const ch of [null, [], {}, { n: 1 }, { n: 1, a: Array.from({ length: 33 }, () => ({ stackCount: 1 })) }, { n: 1, u: {} }, { n: 1, d: { '05': 1 } }])
  add('changeValid', [ch], H.changeValid(ch));
for (const v of [0, 99, 100, 150, 200]) for (const m of [false, true]) for (const w of [undefined, [50, 0], [100, 1], [150, 0], [v, m ? 1 : 0], ['50', 0], [v, true]])
  add('weighedAlike', [v, m, w], H.weighedAlike(v, m, w));
for (const [h, n, v, p] of [[10, 5, 50, true], [19999, 5, 100, false], [19999, 5, 100, true], [7, 5, 200, true]]) add('usesAfter', [h, n, v, p], H.usesAfter(h, n, v, p));
const tl = Array.from({ length: 80 }, (_, i) => (i % 9 === 4 ? { n: i } : { n: i + 1, u: { [String(i % 35)]: i + 1 }, ...(i % 3 ? { d: { 5: -i - 1 } } : {}), ...(i % 4 ? {} : { c: i * 10 - 300, p: i % 8 ? 0 : 20 }) }));
for (const ca of [0, 10, 79]) {
  const after = H.changesAfter(tl, ca);
  add('changesAfter', [tl, ca], after);
  add('movedBy', [after], H.movedBy(after));
  add('goldMoved', [after], H.goldMoved(after));
}
for (const tn of [0, 30, 100]) add('toldOf', [tl, tn], H.toldOf(tl, tn));
add('toldOf', ['x', 3], H.toldOf('x', 3));
console.log(`net_home_change: ${write('net_home_change.json')} cases`);
