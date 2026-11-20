// The horse group (crates/dfo-trades src/upkeep, src/wagon, src/horse): horse care and wagon upkeep, the wagons' paint,
// seats, riders, watch and mend, the horse's look, the mod's law, the follow and hitch steering, the cart's grounding,
// the trailing pose and the team's wire word - each answered by the real JS over the inputs below.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

import * as tiers from '../../../src/systems/upkeep/upkeepTiers.js';
import * as rows from '../../../src/systems/upkeep/upkeepItemRows.js';
import * as steed from '../../../src/systems/steedCare.js';
import { createUpkeep, horseWhereOf, horsesBorn } from '../../../src/systems/upkeep/upkeepRuntime.js';
import * as coats from '../../../src/systems/horse/horseCoats.js';
import * as law from '../../../src/systems/horse/horseCartLaw.js';
import * as follow from '../../../src/systems/horse/horseFollow.js';
import * as wire from '../../../src/systems/horse/horseCartWire.js';
import { createTrailingPoseCache } from '../../../src/systems/horse/trailingPoseCache.js';
import { DeployedWagonVisual, StationaryHorseVisual, solveTwoWheelPose } from '../../../src/systems/horse/horseCart.js';
import { boxTriangles, CAPSULE_BOX_SKIN } from '../../../src/scenes/horseCartPool.js';
import { usableBounds } from '../../../src/systems/wagon/wagon41214.js';
import * as quat from '../../../src/world/quat.js';
import * as looks from '../../../src/systems/wagon/wagonLooks.js';
import * as seats from '../../../src/systems/wagon/wagonSeats.js';
import * as warden from '../../../src/systems/wagon/wagonWarden.js';
import { wagonMendRule } from '../../../src/systems/wagon/wagonMendAct.js';
import { createWagonRiders } from '../../../src/scenes/wagon/wagonRiders.js';

/** NaN, the infinities and -0 as JSON cannot carry them. */
const tag = (v) => {
  if (typeof v === 'number') {
    if (Number.isNaN(v)) return '#num:NaN';
    if (v === Infinity) return '#num:Infinity';
    if (v === -Infinity) return '#num:-Infinity';
    if (Object.is(v, -0)) return '#num:-0';
    return v;
  }
  if (Array.isArray(v)) return v.map(tag);
  if (v && typeof v === 'object') {
    const o = {};
    for (const [k, x] of Object.entries(v)) if (x !== undefined && typeof x !== 'function') o[k] = tag(x);
    return o;
  }
  return v === undefined ? null : v;
};
const clone = (v) => JSON.parse(JSON.stringify(v));

/** A seeded [0, 1) for the rolls, every value handed out kept so the Rust side replays it. */
function seeded(seed) {
  let s = seed >>> 0;
  const used = [];
  const rand = () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    const v = s / 4294967296;
    used.push(v);
    return v;
  };
  return { rand, used };
}

export default async function (outDir) {
  const put = (name, data) => writeFileSync(join(outDir, name), JSON.stringify(tag(data)));
  const NUMS = [0, -0, 1, -1, 0.5, 2.5, 7, 59, 60, 61, 1439, 1440, 2880, 2881, 1e6, -3.25, NaN, Infinity, -Infinity];

  // ---- upkeep: the tiers and the items ----
  {
    const out = [];
    const stored = [false, true, 'boons', 'hard', 'off', null, 0, 'x', 1];
    for (const v of stored) {
      out.push(['tierOfStored', [v], tiers.horseCareTierOfStored(v)]);
      out.push(['wagonTierOfStored', [v], tiers.wagonUpkeepTierOfStored(v)]);
      out.push(['isStored', [v], tiers.isStoredHorseCare(v)]);
    }
    for (const t of ['off', 'boons', 'hard', 'x']) {
      out.push(['storedOfTier', [t], tiers.HORSE_CARE_STORED[t] ?? null]);
      out.push(['horseRules', [t], tiers.horseCareRulesForTier(t)]);
      out.push(['wagonRulesId', [t], tiers.wagonUpkeepRulesForTier(t)?.id ?? null]);
    }
    for (const [t, n] of [[1710, 1], [1711, 3], [1712, 0], [1710, 2]]) out.push(['newItem', [t, n], rows.newUpkeepItem(t, n)]);
    for (const it of [{ templateIndex: 1710 }, { templateIndex: 1711 }, { templateIndex: 1712 }, { templateIndex: '1710' }, {}])
      out.push(['isItem', [it], [rows.isOatsItem(it), rows.isWagonKitItem(it), rows.isDwarvenOilItem(it)]]);
    put('upkeep.json', out);
  }

  // ---- steed: horse care's law ----
  const horse = (seed, extra = {}) => ({ templateIndex: 94, horseSeed: seed, ...extra });
  {
    const out = [];
    for (const s of [1, 2, 3, 17, 100, 4242, 65535, 0, 65536, 1.5, -4]) out.push(['bornStats', [s], steed.bornStats(s)]);
    for (const p of [0, 4.9, 5, 24.9, 25, 49, 50, 74, 75, 99, 100, -3, NaN]) out.push(['bond', [p], [steed.bondTier(p), steed.bondBonus(p)]]);
    const fedItems = [horse(5), horse(5, { horseFed: 1000 }), horse(5, { horseFed: 1000, horseBond: 400 }), horse(5, { horseFed: 0 }), horse(5, { horseFed: 10.5, horseBond: 999 })];
    for (const it of fedItems)
      for (const now of [0, 999, 1000, 1001, 3880, 3881, 9000, 30000])
        out.push(['hunger', [it, now], [steed.hungerOf(it, now), steed.bondAt(it, now)]]);
    for (const it of [...fedItems, { templateIndex: 94 }, { templateIndex: 1 }])
      for (const now of [0, 2000, 9000])
        for (const r of ['boons', 'hard'])
          out.push(['stats', [it, now, r], steed.steedStats(it, now, tiers.horseCareRulesForTier(r))]);
    for (const s of [1, 77, 999, 65535]) out.push(['value', [s], steed.steedValue(steed.bornStats(s))]);
    out.push(['value', [0], steed.steedValue(null)]);
    for (const v of [1, 20, 50, 80, 100, NaN])
      for (const r of ['boons', 'hard']) {
        out.push(['speedScale', [v, r], steed.steedSpeedScale(v, tiers.horseCareRulesForTier(r))]);
        for (const load of [0, 0.5, 1, 2]) out.push(['draft', [v, load, r], steed.teamDraftScale(v, load, tiers.horseCareRulesForTier(r))]);
      }
    // a breath run: gallop until winded, then rest
    for (const r of ['boons', 'hard'])
      for (const hunger of ['fed', 'hungry', 'starving']) {
        let b = steed.freshBreath();
        const st = steed.bornStats(33);
        const seq = [];
        for (let i = 0; i < 120; i++) {
          const galloping = i < 60;
          b = steed.stepBreath(b, { stats: st, hunger, galloping, ridden: i % 3 === 0, dt: 0.5, rules: tiers.horseCareRulesForTier(r) });
          seq.push([b.spent, b.winded, steed.breathShare(b, st), steed.canGallop(b, hunger)]);
        }
        out.push(['breathRun', [33, hunger, r], seq]);
      }
    // feeding
    const feeds = [
      ['oats', 1000, null],
      ['apple', 1000, null],
      ['oats', 0, null],
      ['oil', 0, null],
      ['oats', 5000, 'stores'],
    ];
    for (const [kind, now, from] of feeds)
      for (const r of ['boons', 'hard']) {
        const items = [{ templateIndex: 1710, stackCount: 2 }, horse(9, { horseFed: 2000, horseBond: 30 }), { templateIndex: 532 }, horse(11)];
        const stores = [{ templateIndex: 1710 }];
        const fromList = from === 'stores' ? stores : items;
        const res = steed.feedHorse(items, items[1], kind, now, 'Bucephalus', { from: fromList, rules: tiers.horseCareRulesForTier(r) });
        out.push(['feed', [kind, now, from, r], { res, items: clone(items), stores: clone(stores) }]);
        // fed again and again until full
        const again = [];
        for (let k = 0; k < 3; k++) again.push(steed.feedHorse(items, items.find((x) => x.templateIndex === 94), 'oats', now, undefined, { rules: tiers.horseCareRulesForTier(r) }));
        out.push(['feedAgain', [kind, now, from, r], { again, items: clone(items) }]);
      }
    // the keep over a span
    for (const where of ['with', 'waiting', 'stabled'])
      for (const r of ['boons', 'hard'])
        for (const [now, since] of [[100, null], [5000, 100], [20000, 100], [9000, 8990]]) {
          const items = [horse(3, { horseFed: 200, horseBond: 200 }), { templateIndex: 1710, stackCount: 3 }, horse(4), { templateIndex: 1710 }];
          const stores = [{ templateIndex: 1710, stackCount: 2 }];
          const res = steed.tendHorses(items, now, { since, where, stores, rules: tiers.horseCareRulesForTier(r) });
          out.push(['tend', [where, r, now, since], { res, items: clone(items), stores: clone(stores) }]);
        }
    for (const i of [0, 1, 2, 5]) {
      const items = [horse(1), { templateIndex: 1710 }, horse(2), horse(3)];
      const res = steed.chooseRiddenHorse(items, i);
      out.push(['ride', [i], { res, items: clone(items) }]);
    }
    put('steed.json', out);
  }

  // ---- the upkeep's frame machine ----
  {
    const scenarios = [];
    const plans = [
      { care: 'hard', wagon: 'hard', where: 'with' },
      { care: 'boons', wagon: 'boons', where: 'with' },
      { care: 'hard', wagon: null, where: 'waiting' },
      { care: null, wagon: 'hard', where: 'with' },
    ];
    for (const plan of plans) {
      const pack = [
        horse(21, { horseFed: 300, horseBond: 120, horseCoat: 2 }),
        { templateIndex: 1710, stackCount: 2 },
        { templateIndex: 93, wagonKind: 'openWagon', currentCondition: 900, maxCondition: 1400, uid: '0123456789abcdef' },
        { templateIndex: 94 },
        { templateIndex: 532 },
        { templateIndex: 1711 },
      ];
      const stores = [{ templateIndex: 1710, stackCount: 3 }, { templateIndex: 1711 }];
      let clock = 0;
      let said = [];
      const { rand, used } = seeded(7);
      const realRandom = Math.random;
      Math.random = rand;
      const u = createUpkeep({
        items: () => pack,
        now: () => clock,
        horseCare: () => (plan.care ? tiers.horseCareRulesForTier(plan.care) : null),
        wagonUpkeep: () => (plan.wagon ? tiers.wagonUpkeepRulesForTier(plan.wagon) : null),
        where: () => plan.where,
        stores: () => stores,
        say: (t) => said.push(t),
      });
      const steps = [];
      const script = [];
      for (let i = 0; i < 24; i++) script.push({ dt: 0.5, adv: 0.04, frame: { mode: 'Horse', galloping: i < 18, moving: true, metres: 6, road: i % 2 === 0, load: 0.3, wagonGoes: false } });
      script.push({ dt: 0.5, adv: 400, frame: { mode: 'Cart', moving: true, metres: 900, road: false, load: 0.9, wagonGoes: true } });
      for (let i = 0; i < 14; i++) script.push({ dt: 1, adv: 30, frame: { mode: 'Cart', moving: true, metres: 300 + i * 20, road: i % 3 === 0, load: 0.8, wagonGoes: true } });
      script.push({ act: ['feed', 0, {}] });
      script.push({ act: ['treat', 1, {}] });
      script.push({ act: ['feed', 0, { stabled: true }] });
      script.push({ act: ['feed', 0, { near: false }] });
      script.push({ act: ['feed', 0, { from: 'stores' }] });
      script.push({ act: ['kit', 0, {}] });
      script.push({ act: ['kit', 0, { wagonNear: false }] });
      script.push({ act: ['ride', 1, {}] });
      script.push({ journey: 3 });
      script.push({ thrown: true });
      script.push({ dt: 0.5, adv: 5000, frame: { mode: 'Horse', galloping: true, moving: true } });
      script.push({ dt: 0.5, adv: 1, frame: { mode: 'Foot' } });
      for (const s of script) {
        said = [];
        used.length = 0;
        const rec = {};
        if (s.act) {
          const [verb, arg, o] = s.act;
          const opts = { ...o, from: o.from === 'stores' ? stores : null };
          rec.res = u.act(verb, arg, opts);
        } else if (s.journey) rec.res = u.journey(s.journey);
        else if (s.thrown) rec.res = u.thrown();
        else {
          clock += s.adv;
          u.tick(s.dt, s.frame);
        }
        rec.said = said;
        rec.rands = [...used];
        rec.pack = clone(pack);
        rec.stores = clone(stores);
        rec.rideScale = [u.rideScale('Horse'), u.rideScale('Cart', 0.6), u.rideScale('Foot')];
        rec.gallop = [u.gallopGate('Horse', null), u.gallopGate('Horse', false), u.gallopGate('Cart', true)];
        rec.walks = [u.rideWalks('Horse', true), u.rideWalks('Horse', false)];
        rec.pays = u.riderPaysGallop('Horse');
        rec.bar = u.bar('Horse');
        rec.mend = [u.mendPrice(false), u.mendPrice(true)];
        rec.model = u.model({ near: true, name: 'Dobbin' });
        rec.saddle = [u.saddle('Horse'), u.saddle('Cart')];
        steps.push({ step: s, clock, out: rec });
      }
      Math.random = realRandom;
      scenarios.push({ plan, pack0: null, steps });
    }
    const views = [
      null,
      { persistence: false, hasHorse: true },
      { persistence: true, hasHorse: true, transport: 'Horse' },
      { persistence: true, hasHorse: true, transport: 'Foot', horseMode: 4 },
      { persistence: true, hasHorse: true, transport: 'Foot', horseMode: 1 },
      { persistence: true, hasHorse: true, transport: 'Foot', horseMode: 0, wagonMode: 2 },
      { persistence: true, hasHorse: true, transport: 'Foot', horseMode: 0, wagonMode: 3 },
      { persistence: true, hasHorse: true, transport: 'Foot', horseMode: 2, horseStabled: true },
    ];
    const where = views.map((v) => [v, horseWhereOf(v)]);
    const born = [[[horse(1)]], [[{ templateIndex: 94 }]], [[]], [null]].map(([it]) => [it, horsesBorn(it)]);
    put('runtime.json', { scenarios, where, born });
  }

  // ---- coats ----
  {
    const out = [];
    const raws = [null, {}, { coat: 1, pattern: 2, legs: 1, seed: 77 }, { coat: 9, pattern: -1, legs: 1.5, seed: 70000 }, { coat: 3, mount: 2 }];
    for (const r of raws) {
      const l = coats.readHorseLook(r);
      out.push(['look', [r], { l, code: coats.horseLookCode(l), desc: coats.describeHorseLook(l) }]);
    }
    for (const c of [0, 1, 5, 123456, coats.HORSE_LOOK_CODE_MAX, coats.HORSE_LOOK_CODE_MAX + 1, 6881279 * 2, -1, 2.5, NaN, '7', null])
      out.push(['code', [c], { of: coats.horseLookOfCode(c), wire: coats.wireHorseLook(c), mounts: coats.HORSE_MOUNTS.map((m) => coats.withMountLook(c, m)), bad: coats.withMountLook(c, 'nope') }]);
    for (const k of ['', 'abc', 'peer-17', 'Zz9_x']) out.push(['stranger', [k], coats.strangerHorseLook(k)]);
    {
      const { rand, used } = seeded(99);
      const items = [{ templateIndex: 94 }, { templateIndex: 94, horseSeed: 5 }, { templateIndex: 1 }, { templateIndex: 94, horseSeed: 0 }];
      const n = coats.birthHorses(items, rand);
      out.push(['birth', [clone([{ templateIndex: 94 }, { templateIndex: 94, horseSeed: 5 }, { templateIndex: 1 }, { templateIndex: 94, horseSeed: 0 }]), [...used]], { n, items: clone(items) }]);
    }
    for (const [part, i] of [['coat', 3], ['pattern', 0], ['legs', 2], ['seed', 4], ['coat', 99], ['coat', '1']]) {
      const it = { templateIndex: 94, horseSeed: 12, horseCoat: 1 };
      out.push(['restyle', [it, part, i], coats.restyledHorse(it, part, i)]);
      const items = [{ templateIndex: 1 }, { ...it }];
      out.push(['restyleRidden', [part, i], { res: coats.restyleRiddenHorse(items, part, i), items: clone(items) }]);
    }
    out.push(['ridden', [[{ templateIndex: 94, horseSeed: 3, horseCoat: 2 }]], coats.riddenHorseLook([{ templateIndex: 94, horseSeed: 3, horseCoat: 2 }])]);
    put('coats.json', out);
  }

  // ---- law ----
  {
    const out = [];
    const saves = [
      null,
      {},
      { Version: 1, Mode: 2, HeadingX: 3, HeadingZ: 4, HorseName: '  Silver  ', HorseMode: 9 },
      { Version: 2, Mode: 2, HorseMode: 1, WorldX: 100, WorldZ: -50, HorseWorldX: 7, HorseWorldZ: 8 },
      { Version: 7, Mode: 3, HorseMode: 4, HeadingX: NaN, HeadingZ: 0, LastMount: 2, InteriorAccessMode: 5, InteriorAccessId: 9 },
      { Version: 5, Mode: 1, HorseMode: 2, HorseName: 'A'.repeat(50), WagonStabled: true, HorseStabled: 1 },
      { Version: '6', Mode: '2', WorldX: '12', WorldZ: 'x', HorseHeadingX: 0, HorseHeadingZ: 0 },
    ];
    for (const s of saves) for (const ratio of [1, 39.37]) out.push(['save', [s, ratio], law.normalizeSaveData(s, ratio)]);
    for (const n of ['Dobbin', '  a  b ', '', null, 12, 'x'.repeat(40), 'Tab\there']) {
      out.push(['name', [n], [law.normalizeHorseName(n), law.horseTargetLabel(n), law.formatHorseSubject(n, true), law.formatHorseSubject(n, false), law.formatHorseAndWagonSubject(n, true), law.formatHorseAndWagonSubject(n, false)]]);
      out.push(['nameInput', ['Old', n], law.resolveHorseNameInput('Old', n)]);
    }
    for (const m of ['Foot', 'Horse', 'Cart', 'Ship'])
      for (const c of [false, true])
        for (const h of [false, true])
          out.push(['persist', [m, c, h], [law.resolvePersistenceDisabledState(m, c, h), law.resolvePersistenceEnabledState(m, c, h)]]);
    for (const last of [0, 1, 2, 3]) for (const h of [false, true]) for (const c of [false, true]) out.push(['quick', [last, h, c], law.resolveQuickMountMode(last, h, c)]);
    for (const wm of [0, 1, 2, 3])
      for (const hm of [0, 1, 2, 3, 4])
        for (const own of [false, true]) {
          out.push(['activation', [wm, hm, own], [law.resolveHorseActivation(wm, hm, own, false), law.resolveHorseActivation(wm, hm, own, true)]]);
          for (const t of ['horse', 'deployedWagon', 'followingWagon'])
            out.push(['rows', [t, wm, hm, own], law.hccActionRows(t, { wagonMode: wm, horseMode: hm, ownsCart: own })]);
        }
    const pts = [[0, 0, 0], [10, 2, -5], [-3.3, 0, 1e5], [1e9, 0, 1e9]];
    for (const p of pts)
      for (const r of [1, 39.37, 0, -1]) {
        let s2w, w2s, off;
        try { s2w = law.sceneToWorld(p, [1, 0, 2], 1000, -2000, r); } catch { s2w = null; }
        try { w2s = law.worldToScene(p[0], p[2], 1000, -2000, [1, 0, 2], r); } catch { w2s = null; }
        try { off = law.applyLocalOffsetToWorld(p[0], p[2], [0.6, 0, 0.8], 1.5, -2, r); } catch { off = null; }
        out.push(['frames', [p, r], [s2w, w2s, off]]);
      }
    for (const v of [0, -0.5, 2.7, -2.7, 3e9, -3e9]) out.push(['cast', [v], law.castWorldCoordinate(v)]);
    for (const [a, b] of [[[1, 0, 0], [0, 0, 1]], [[1, 0, 0], [1, 0, 0]], [[0, 0, 0], [1, 0, 0]], [[1, 2, 3], [-1, -2, -3.0001]]])
      out.push(['angle', [a, b], [law.angleBetween(a, b), law.horizontalForward(a), law.horizontalRight(a), law.normalizeHeading(a)]]);
    const hits = [
      { point: [0, 5, 0], distance: 995 },
      { point: [0, 1, 0], distance: 999 },
      { point: [0, 1.0005, 0], distance: 998.5 },
      { point: [0, -4, 0], distance: 1004 },
    ];
    for (const y of [0, 1, 3, 10, -10]) out.push(['ground', [hits, y], law.pickGround(hits, y)]);
    out.push(['ground', [[], 0], law.pickGround([], 0)]);
    put('law.json', out);
  }

  // ---- follow and quat ----
  {
    const out = [];
    for (const [t, p, e, f] of [[0, 0, false, 3], [2, 5, false, 3], [9, 12, false, 3], [9, 12, true, 3], [0.1, 3.1, false, 3], [30, 40, false, 8]])
      out.push(['speed', [t, p, e, f], follow.calculateFollowSpeed(t, p, e, f)]);
    for (const [a, b, dt, c] of [[[0, 0, 0], [3, 0, 4], 0.5, true], [[0, 0, 0], [3, 0, 4], 0, true], [[0, 0, 0], [3, 0, 4], 0.5, false]])
      out.push(['observed', [a, b, dt, c], follow.observedPlayerSpeed(a, b, dt, c)]);
    for (const [o, ps, pd, fd] of [[2, 8, 10, 3], [5, 1, 2, 3], [0, 20, 40, 3]]) out.push(['accel', [o, ps, pd, fd], follow.acceleratedFollowSpeed(o, ps, pd, fd)]);
    for (const dt of [0, 0.016, 1, -1, NaN]) out.push(['jump', [dt], follow.hitchJumpReach(dt)]);
    const vs = [[1, 0, 0], [0, 0, 1], [0.6, 0, -0.8], [-1, 0, 0.01], [0, 0, 0]];
    for (const a of vs) for (const b of vs) out.push(['yaw', [a, b], [follow.yawBetween(a, b), follow.yawed(a, 37.5)]]);
    for (const [from, hitch, len, fb] of [[[0, 0, -5], [0, 1, 0], 3.1, [0, 0, 1]], [[0, 0, 0], [0, 0, 0], 3.1, [1, 0, 0]], [[4, 0, 4], [1, 2, -1], 7.7, [0, 0, 1]]])
      out.push(['hitchAxle', [from, hitch, len, fb], follow.hitchAxle(from, hitch, len, fb)]);
    const bogie = { wheelbase: 2.4, steerLimit: 35 };
    for (const [af, kf, hitch] of [[[0, 0, -7], [0, 0, -4.6], [0, 0, 0]], [[0, 0, -7], [0, 0, -4.6], [5, 0, -1]], [[0, 0, -7], null, [3, 0, 0]], [[0, 0, -7], [0, 0, -4.6], [-9, 0, -6]]]) {
      out.push(['bogieAxle', [af, kf, hitch], follow.bogieAxle(af, kf, hitch, 7.1, bogie, [0, 0, 1])]);
      out.push(['steerToward', [af, hitch], follow.steerToward(af, [0, 0, 1], hitch, bogie)]);
    }
    for (const [s, l] of [[50, 35], [-50, 35], [10, 35], [NaN, 35]]) out.push(['clampSteer', [s, l], follow.clampSteer(s, l)]);
    for (const [f, u] of [[[0, 0, 1], [0, 1, 0]], [[1, 0, 1], [0, 1, 0]], [[0, 1, 0], [0, 1, 0]], [[0, 0, 0], [0, 1, 0]], [[-0.3, 0.2, -0.9], [0.1, 1, 0]]]) {
      const q = quat.quatLookRotation(f, u);
      out.push(['quat', [f, u], { q, fwd: quat.quatForward(q), rot: quat.quatRotate(q, [1, 2, 3]), slerp: [0, 0.25, 0.5, 1, 2].map((t) => quat.quatSlerp(quat.UNITY_QUAT_IDENTITY, q, t)) }]);
    }
    put('follow.json', out);
  }

  // ---- the follow controller, the hitched wagon and the cart's grounding, over one fake world ----
  // The ground: a plane y = 0.1x - 0.05z everywhere, and a roof at y = 5 over x, z in [20, 30]; a post of radius 2 at
  // (12, 12) the sphere casts meet; threats at the times the script says.
  const world = () => {
    let clock = 0;
    let threats = [];
    const nrm = (() => {
      const n = [-0.1, 1, 0.05], l = Math.sqrt(n[0] * n[0] + n[1] * n[1] + n[2] * n[2]);
      return [n[0] / l, n[1] / l, n[2] / l];
    })();
    return {
      set: (t, th) => { clock = t; threats = th; },
      now: () => clock,
      raycastAll(o, dir, max) {
        const hits = [];
        const g = 0.1 * o[0] - 0.05 * o[2];
        if (o[1] - g >= 0 && o[1] - g <= max) hits.push({ point: [o[0], g, o[2]], distance: o[1] - g, normal: nrm });
        if (o[0] >= 20 && o[0] <= 30 && o[2] >= 20 && o[2] <= 30 && o[1] - 5 >= 0 && o[1] - 5 <= max)
          hits.push({ point: [o[0], 5, o[2]], distance: o[1] - 5, normal: [0, 1, 0] });
        return hits;
      },
      sphereCastClear(o, r, dir, dist) {
        const cx = 12 - o[0], cz = 12 - o[2];
        const t = Math.max(0, Math.min(dist, cx * dir[0] + cz * dir[2]));
        const dx = o[0] + dir[0] * t - 12, dz = o[2] + dir[2] * t - 12;
        return dx * dx + dz * dz > (2 + r) * (2 + r);
      },
      threats: () => threats,
    };
  };
  {
    const runs = [];
    for (const [avoid, accel] of [[false, false], [true, true]]) {
      const phys = world();
      const visual = new StationaryHorseVisual(true, [0, 0, -3], [0, 0, 1], null, phys, 0);
      const c = new follow.HorseFollowController();
      c.begin(phys, visual.position, visual.forward, [0, 0, 0], [0, 0, 1]);
      const frames = [];
      let p = [0, 0, 0];
      for (let i = 0; i < 260; i++) {
        const t = i / 20;
        const th = avoid && i > 60 && i < 120 ? [[p[0] + 4, 0, p[2] + 3]] : [];
        phys.set(t, th);
        const ang = i * 0.01;
        const step = i < 120 ? 0.25 : i < 200 ? 0.6 : 0;
        const f = [Math.sin(ang), 0, Math.cos(ang)];
        p = [p[0] + f[0] * step, 0.1 * (p[0] + f[0] * step) - 0.05 * (p[2] + f[2] * step), p[2] + f[2] * step];
        const ok = c.tick(phys, { position: p, forward: f }, visual, 3, avoid, accel, 0.05);
        frames.push({ t, th, player: p, fwd: f, ok, pos: c.position, heading: c.heading, evading: c.isCombatEvading, speed: c.actualHorizontalSpeed, recovered: c.recoveredThisTick, visual: { position: visual.position, forward: visual.forward, grounded: visual.grounded, active: visual.active, speed: visual.motionSpeed } });
      }
      runs.push({ avoid, accel, frames });
    }
    // the hitched wagon, one bar and two
    const hitched = [];
    for (const bogie of [null, { wheelbase: 2.4, steerLimit: 35 }]) {
      const phys = world();
      let w = { position: [0, 0, 0], rotation: [0, 0, 0, 1], active: false, lastValidPosition: [0, 0, 0], lastValidRotation: [0, 0, 0, 1], hasLastValid: false, steer: 0 };
      const frames = [];
      for (let i = 0; i < 130; i++) {
        const a = i * 0.04;
        const hitch = [Math.sin(a) * 15, 1 + 0.1 * Math.sin(a) * 15, Math.cos(a) * 15 - 15 + (i > 90 ? 12 : 0)];
        const hf = [Math.cos(a), 0, -Math.sin(a)];
        const seed = i === 0 ? [0, 0, -8] : null;
        w = follow.hitchedPoseStep(phys, w, hitch, hf, 7.1, 1 / 30, seed, bogie, i === 0 ? [0, 0, 1] : null);
        frames.push({ hitch, hf, seed, w: clone(w) });
      }
      hitched.push({ bogie, frames });
    }
    // the grounded (trail) pose
    const grounded = [];
    {
      const phys = world();
      let w = { position: [0, 0, 0], rotation: [0, 0, 0, 1], active: false, lastValidPosition: [0, 0, 0], lastValidRotation: [0, 0, 0, 1], hasLastValid: false };
      for (let i = 0; i < 60; i++) {
        const pp = [i * 0.7, 3, 18 + i * 0.3];
        const pf = [0.9, 0.1, 0.3];
        w = follow.groundedPoseStep(phys, w, pp, pf, 1 / 30);
        grounded.push({ pp, pf, w: clone(w) });
      }
    }
    // the parked wagon's and the standing horse's grounding
    const visuals = [];
    {
      const phys = world();
      const parts = { wheelLeftPivot: [-0.8, 0.5, 0], wheelRightPivot: [0.8, 0.5, 0], wheelRadius: 0.5 };
      for (const [pos, fwd] of [[[0, 3, 0], [0, 0, 1]], [[25, 10, 25], [1, 0, 1]], [[19.5, 6, 25], [0, 0, 1]], [[5, -50, 5], [1, 0, 0]]]) {
        const v = new DeployedWagonVisual(parts, pos, fwd, 300, 1000, phys, 0);
        const before = { position: v.position, rotation: v.rotation, grounded: v.grounded, tier: v.cargoTier, next: v.nextGroundRetryTime, pose: v.tryGetGroundedPose() };
        v.tick([pos[0], pos[1] + 60, pos[2]], fwd, 950, 1000, 0.5);
        const mid = { position: v.position, grounded: v.grounded, tier: v.cargoTier };
        v.tick([pos[0], pos[1] + 60, pos[2]], fwd, 950, 1000, 1.5);
        visuals.push({ kind: 'wagon', pos, fwd, before, mid, after: { position: v.position, rotation: v.rotation, grounded: v.grounded, pose: v.tryGetGroundedPose() } });
        const h = new StationaryHorseVisual(true, pos, fwd, null, phys, 0);
        const hb = { position: h.position, grounded: h.grounded, active: h.active, pose: h.tryGetGroundedPose() };
        h.tick([pos[0] + 0.001, pos[1], pos[2]], fwd, null, 0.2);
        const h1 = { position: h.position, grounded: h.grounded };
        h.tick([pos[0], pos[1] + 70, pos[2]], fwd, 'owner', 2);
        visuals.push({ kind: 'horse', pos, fwd, before: hb, mid: h1, after: { position: h.position, grounded: h.grounded, active: h.active, pose: h.tryGetGroundedPose() } });
      }
    }
    const solves = [];
    for (const [l, r, h] of [[[-1, 0, 0], [1, 0.2, 0], [0, 0, 1]], [[-1, 0, 0], [-1, 0, 0], [0, 0, 1]], [[1, 0, 0], [-1, 0, 0], [0, 0, 1]], [[-0.8, 2, 3], [0.9, 1.7, 3.2], [0.2, 0, 1]]])
      solves.push([[l, r, h], solveTwoWheelPose(l, r, h, [0, 0.5, 0], 0.5)]);
    put('world.json', { runs, hitched, grounded, visuals, solves });
  }

  // ---- the box, the pose cache, the wire ----
  {
    const out = [];
    for (const [min, max] of [[[-1, 0, -2], [1, 2, 3]], [[0, 0, 0], [0.05, 1, 0]]]) {
      const b = usableBounds({ min, max });
      const t = boxTriangles(b.min, b.max);
      out.push(['box', [min, max], { b, positions: [...t.positions], indices: [...t.indices] }]);
    }
    out.push(['skin', [], CAPSULE_BOX_SKIN]);
    const logs = [];
    let clock = 0;
    const pc = createTrailingPoseCache({ now: () => clock, log: { warn: (l) => logs.push(l) }, playerWorld: () => [1000, 2000], ratio: () => 39.37 });
    const behind = () => ({ wx: 990, wz: 1980, heading: [0, 0, 1] });
    const seq = [];
    seq.push(pc.dismountPose(behind));
    pc.store([1500, 2500], [1, 0, 0]);
    clock = 12.34;
    seq.push(pc.dismountPose(behind));
    pc.store([1100, 2050], [0, 0, -1]);
    seq.push(pc.dismountPose(behind));
    pc.forget();
    seq.push(pc.captureBestAvailableDeploymentPose(behind));
    out.push(['poseCache', [], { seq, logs }]);
    const views = [
      null,
      {},
      { wagon: { kind: 2, position: [1.234, 5.678, -9.999], rotation: [0, 0.7071, 0, 0.7071], tier: 50, angle: 123.456, model: 'caravan', hitched: true, look: { o: 2, w: 1, f: 0, c: 5 }, entry: 'guild', guild: 'ABC', passengers: [['p1', 0], ['p2', 3]] }, horse: { position: [1, 2, 3], forward: [0.6, 0.1, 0.8], walking: true }, name: '  Big   Red ', look: 1234, go: [10, 20, 3], declined: ['a', 'bad id', 'b'] },
      { wagon: { kind: 1, position: [0, 0, 0], rotation: [0, 0, 0, 1], tier: 0, model: 'cart', entry: 'party', passengers: [['x', 9]] } },
      { horse: { position: [1, NaN, 3], forward: [0, 0, 1] }, go: [1, 2.5, 3] },
      { declined: ['bad id'] },
      { horse: { position: [5, 0, 5], forward: [1, 0, 0], walking: 0 }, name: 'fuck', look: 6881279 * 3 },
    ];
    for (const v of views) {
      const rec = wire.hccWireRecord(v, (p) => [p[0] * 39.37, p[1] * 39.37, p[2] * 39.37]);
      out.push(['wireRecord', [v], { rec, key: wire.hccRecordKey(rec) }]);
    }
    const raws = [
      null,
      [],
      {},
      { w: [2, 1, 2, 3, 0, 0, 0, 1, 50, -30], wk: 2, wh: 1, wl: 300, we: 3, wg: 'XY', ps: [['a', 1]], hc: 5, n: 'Sil  ver', h: [1, 2, 3, 3, 4, 1], go: [1, 2, 3], pn: ['q', 'bad id'] },
      { w: [4, 1, 2, 3, 0, 0, 0, 1, 50, 0] },
      { w: [1, 3e8, 2, 3, 0, 0, 0, 1, 50, 0] },
      { w: [1, 1, 2, 3, 0, 0, 0, 0.1, 50, 0] },
      { w: [1, 1, 2, 3, 0, 0, 0, 1.9, 33, 0] },
      { w: [3, 1, 2, 3, 0, 0, 0, 1.9, 90, 725], wk: 'x', wl: 9999, we: 1, wg: 'XY', ps: [['a', 1], ['a', 2]] },
      { h: [1, 2, 3, 0, 0, 1] },
      { h: [1, 2, 3, 1, 0, 2] },
      { h: [1, 2, 3, 1, 0, 0], n: 5 },
      { h: [1, 2, 3, 1, 0, 0], n: 'x'.repeat(200) },
      { h: [1, 2, 3, 1, 0, 0], n: 'Ok', hc: 7000000 },
      { go: [999, 499, 0] },
      { go: [1000, 0, 0] },
      { pn: [] },
      { pn: ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i'] },
      { pn: ['ok'] },
    ];
    for (const r of raws) out.push(['validRecord', [r], wire.validHccRecord(r)]);
    out.push(['key', [null], wire.hccRecordKey(null)]);
    for (const [s, t, dt, rate, snap] of [[null, [1, 2, 3], 0.1, 12, 20], [[0, 0, 0], [1, 2, 3], 0.1, 12, 20], [[0, 0, 0], [30, 0, 0], 0.1, 12, 20], [[0, 0, 0], [3, 0, 0], -1, -5, 20], [[0, 0, 0], [3, 0, 0], 0.016, 4, 2]])
      out.push(['ease', [s, t, dt, rate, snap], wire.easeToward(s, t, dt, rate, snap)]);
    for (const n of ['Dobbin', '  x  ', 'é', 'shit', '', 12]) out.push(['nameOnWire', [n], wire.hccHorseNameOnWire(n)]);
    put('wire.json', out);
  }

  // ---- the wagons: paint, seats, watch, mend ----
  {
    const out = [];
    const looksIn = [null, {}, { o: 1, w: 2, f: 3, c: 4 }, { o: 6, w: -1, f: 2.5, c: '1' }];
    for (const l of looksIn) {
      const r = looks.readWagonLook(l);
      out.push(['look', [l], { r, code: looks.wagonLookCode(l), built: looks.isBuiltLook(l), rows: looks.caravanPaintRows(l) }]);
    }
    for (const c of [0, 1, 7, 215, 216, 1295, 1296, -1, 2.5, NaN]) out.push(['lookOfCode', [c], looks.wagonLookOfCode(c)]);
    for (const k of ['cart', 'openWagon', 'caravan', 'x', null]) out.push(['outside', [k], [looks.outsideLooksOf(k), looks.outsideLookName(k, 2), looks.outsideLookName(k, 9)]]);
    for (const p of ['walls', 'floor', 'ceiling', 'roof']) out.push(['inside', [p], [looks.insideLookName(p, 3), looks.insideLookName(p, -1)]]);
    const wagons = [
      { templateIndex: 93, wagonKind: 'caravan', wagonLook: { o: 1, w: 0, f: 0, c: 0 } },
      { templateIndex: 93 },
      { templateIndex: 93, wagonKind: 'openWagon' },
      { templateIndex: 94 },
    ];
    for (const w of wagons)
      for (const [part, i] of [['outside', 3], ['outside', 0], ['walls', 2], ['floor', 0], ['roof', 1], ['ceiling', 7]]) {
        out.push(['painted', [w, part, i], looks.paintedWagon(w, part, i)]);
        const items = [{ templateIndex: 1 }, clone(w), { templateIndex: 93, wagonKind: 'cart' }];
        out.push(['paintDriven', [clone(items), part, i], { res: looks.paintDrivenWagon(items, part, i), items: clone(items), row: looks.outsidePaintRow(items) }]);
      }
    out.push(['paintDriven', [[], 'outside', 1], { res: looks.paintDrivenWagon([], 'outside', 1), items: [], row: looks.outsidePaintRow([]) }]);

    for (const s of [{ feet: [1, 2, 3], yaw: 0 }, { feet: [0, 0, 0], yaw: Math.PI / 2 }, { feet: [5, 1, -2], yaw: -2.2 }]) out.push(['getDown', [s], seats.getDownPoint(s)]);
    for (const id of ['abc', 'A_b-9', '', 'x'.repeat(64), 'x'.repeat(65), 'a b', 5, null]) out.push(['peerId', [id], seats.validPeerId(id)]);
    for (const w of [null, [], { a: 'own' }, { a: 'bad id' }, { s: ['own', 2] }, { s: ['own', 4] }, { s: ['own', 1.5] }, { s: ['own'] }, { a: 'x', s: ['y', 1] }])
      out.push(['rideWord', [w], seats.validRideWord(w)]);
    for (const st of [null, { owner: 'o', seat: null }, { owner: 'o', seat: 2 }]) out.push(['rideWordOut', [st], seats.rideWord(st)]);
    for (const p of [undefined, null, [], [['a', 0], ['b', 1]], [['a', 0], ['a', 1]], [['a', 0], ['b', 0]], [['a', 4]], [['a', 0], ['b', 1], ['c', 2], ['d', 3], ['e', 0]], [['a']], 'x'])
      out.push(['passengers', [p === undefined ? '#undef' : p], seats.validPassengers(p)]);
    for (const [n, t] of [[4, []], [4, [0, 1]], [4, [0, 1, 2, 3]], [0, []], [2, [1]]]) {
      out.push(['freeSeat', [n, t], seats.freeWagonSeat(n, t)]);
      for (const riding of [true, false]) out.push(['companions', [n, t, 5, riding], seats.companionSeats(n, t, 5, riding)]);
    }
    // the book over a script
    {
      const b = seats.createRideBook();
      const script = [
        ['hear', 'r1', { a: 'me' }, 0],
        ['hear', 'r2', { a: 'me' }, 10],
        ['hear', 'r1', { a: 'me' }, 20],
        ['accept', 'r1', 4],
        ['hear', 'r1', { s: ['me', 0] }, 30],
        ['decline', 'r2', 40],
        ['hear', 'r2', { a: 'me' }, 50],
        ['hear', 'r2', { a: 'me' }, 15041],
        ['hear', 'r3', { a: 'other' }, 15050],
        ['hear', 'bad id', { a: 'me' }, 15060],
        ['lapse', 45042],
        ['hear', 'r2', { a: 'me' }, 50000],
        ['accept', 'r2', 1],
        ['accept', 'r9', 4],
        ['hear', 'r1', null, 50010],
        ['hear', 'r4', { a: 'me' }, 50020],
        ['accept', 'r4', 4],
        ['fit', 1],
        ['fit', 0],
        ['hear', 'r5', { a: 'me' }, 60000],
        ['drop', 'r5'],
      ];
      const steps = [];
      for (const s of script) {
        let r;
        if (s[0] === 'hear') r = b.hear(s[1], seats.validRideWord(s[2]), 'me', s[3]);
        else if (s[0] === 'accept') r = b.accept(s[1], s[2]);
        else if (s[0] === 'decline') r = b.decline(s[1], s[2]);
        else if (s[0] === 'lapse') r = b.lapse(s[1]);
        else if (s[0] === 'fit') r = b.fit(s[1]);
        else if (s[0] === 'drop') r = b.drop(s[1]);
        steps.push({ s, r: r ?? null, asks: b.asks(), passengers: b.passengers(), seatOf: ['r1', 'r2', 'r4'].map((x) => b.seatOf(x)) });
      }
      out.push(['book', [], steps]);
    }

    // the watch
    for (const lt of [0, 1, 2, 3, 8]) out.push(['wardenTown', [lt], warden.isWardenTown(lt)]);
    for (const [w, h] of [[[0, 0], [480, -480]], [[0, 0], [481, 0]], [null, [0, 0]], [[0, 0], null]]) out.push(['horseWith', [w, h], warden.horseThrownWith(w, h)]);
    for (const t of ['Daggerfall', '']) out.push(['thrownText', [t], warden.WARDEN_TEXT.thrown(t)]);
    const grid = (gx, gy) => ((gx + gy) % 3 === 0 ? 15 : gx % 2 ? 1 : 0);
    for (const [at, fwd, half] of [[[10, 10], [0, 1], [1, 2]], [[3.3, 7.1], [1, 1], [0.8, 3.5]], [[0.5, 0.5], [0, 0], [2, 2]], [[60, 60], [1, 0], [1, 1]]])
      out.push(['road', [at, fwd, half], warden.footprintRoadShare(grid, 32, 32, 1.6, at, fwd, half)]);
    for (const [at, stray] of [[[10, 30], 0], [[50, 50], 0.5], [[1, 1], -2], [[99, 2], NaN], [[50, 50], 1], [[0, 50], 0]])
      out.push(['landings', [[0, 0, 100, 100], at, stray], warden.landingsOf([0, 0, 100, 100], at, stray)]);
    for (const a of [[0, 0], [123456, -98765], [-1, -1], [2.7, 1e10], [3e9, 5]]) out.push(['stray', [a], warden.strayOf(a)]);
    const stampsIn = [
      [[1, 2], 1000, 5, true, [7, 8]],
      [[1, 2], 1000, null, true, [7, 8]],
      [[1, 2], 1000, 5, true, null],
      [[1, 2], 1000, 5.5, false, [7, 8]],
      [[1, 2], 1000, 4294967296, true, [7, 8]],
      [[1, 2], 1000, 0, 1, [7, 8]],
    ];
    for (const s of stampsIn) out.push(['stamp', s, warden.wardenStamp(...s)]);
    for (const s of [null, {}, { a: [1, 2], at: 5 }, { a: [1, 2], at: 5, tw: 3, rd: true, ly: [40000, 2] }, { a: [1], at: 5 }, { a: [1, 2], at: NaN }, { a: [1, 2], at: 5, tw: 3, rd: true, ly: [9, 'x'] }]) {
      const st = warden.validWardenStamp(s);
      out.push(['validStamp', [s], { st, word: st ? warden.wardenWordOf(st, [1, 2]) : null, wordOther: st ? warden.wardenWordOf(st, [1, 3]) : null, due: st ? [warden.offlineDue(st, [1, 2], 600004), warden.offlineDue(st, [1, 2], 600006)] : null }]);
    }
    for (const r of [
      { w: [2, 100, 5, 200, 0, 0, 0, 1, 0, 0], h: [300, 5, 400, 1, 0, 0], ly: [1000, 2000] },
      { w: [2, 100, 5, 200, 0, 0, 0, 1, 0, 0], h: [900, 5, 400, 1, 0, 0], ly: [1000, 2000] },
      { w: [2, 100, 5, 200, 0, 0, 0, 1, 0, 0], ly: [1000] },
      { h: [1, 2, 3, 1, 0, 0], ly: [5, 5] },
    ])
      out.push(['thrownRecord', [r], warden.thrownRecord(r)]);
    for (const [a, f, t] of [[[100, 100], [0, 0], [1000, 1000]], [[401, 0], [0, 0], [5, 5]]]) out.push(['thrownTo', [a, f, t], warden.thrownTo(a, f, t)]);

    // the yard's mend judged
    const sound = { templateIndex: 93, uid: 'aaaaaaaaaaaaaaaa', currentCondition: 1400, maxCondition: 1400 };
    const worn = { templateIndex: 93, uid: 'bbbbbbbbbbbbbbbb', wagonKind: 'caravan', currentCondition: 300, maxCondition: 1400 };
    const notWagon = { templateIndex: 94, uid: 'cccccccccccccccc' };
    for (const [u, g, gold] of [['aaaaaaaaaaaaaaaa', 100, 1e6], ['bbbbbbbbbbbbbbbb', 1, 1e6], ['bbbbbbbbbbbbbbbb', 1e5, 10], ['bbbbbbbbbbbbbbbb', 1e5, 1e6], ['cccccccccccccccc', 50, 1e6], ['zz', 50, 1e6]]) {
      const entity = { goldPieces: gold, items: [sound, worn, notWagon].map(clone) };
      const r = wagonMendRule(entity, { u, g });
      out.push(['mendRule', [u, g, gold], { r, gold: entity.goldPieces }]);
    }
    put('wagon.json', out);
  }

  // ---- the riders, both ends, over a scripted room ----
  {
    const logs = [];
    let clock = 0;
    const rides = new Map();
    const seatsOf = new Map();
    const state = { traveling: false, canTravel: true, jump: false, feet: [0, 0, 0], self: 'me', mySeats: 4, known: true };
    const deps = {
      selfId: () => state.self,
      name: (id) => (id === 'anon' ? '' : `N:${id}`),
      now: () => clock,
      say: (t) => logs.push(['say', t]),
      changed: () => logs.push(['changed']),
      pool: {
        peerRide: (o) => rides.get(o) ?? null,
        peerSeat: (o, k) => seatsOf.get(`${o}:${k}`) ?? null,
        mySeatCount: () => state.mySeats,
        mySeatsKnown: () => state.known,
        mySeat: (k) => ({ feet: [k, 0, 0], yaw: 0 }),
        seatDrawn: (o, k) => (o === 'big' ? { feet: [k, 9, 9], g: 3 } : { feet: [0, 0, 0], g: 1 }),
      },
      pin: (feet, yaw) => logs.push(['pin', feet, yaw]),
      unpin: (at) => logs.push(['unpin', at]),
      feet: () => state.feet,
      world: (p) => [p[0] + 100, p[1], p[2] + 100],
      jumpPressed: () => state.jump,
      traveling: () => state.traveling,
      canTravel: () => state.canTravel,
      travel: (to, beside, name) => {
        logs.push(['travel', to, name]);
        return true;
      },
      prompt: { render: () => logs.push(['render']) },
      drawAt: (f, g) => logs.push(['drawAt', f, g ?? 1]),
    };
    const r = createWagonRiders(deps);
    const script = [
      ['press', 'own', 'wagon:ride', 9],
      ['press', 'own', 'wagon:ride', 2],
      ['ride', 'own', { model: 'openWagon', passengers: [], declined: [], go: null, held: false }],
      ['press', 'own', 'wagon:ride', 2],
      ['frame'],
      ['ride', 'own', { model: 'openWagon', passengers: [['me', 2]], declined: [], go: null, held: false }],
      ['seat', 'own', 2, { feet: [1, 0, 1], yaw: 0.5 }],
      ['frame'],
      ['frame'],
      ['ride', 'own', { model: 'openWagon', passengers: [['me', 2]], declined: [], go: [5, 6, 1], held: false }],
      ['frame'],
      ['traveling', true],
      ['clock', 1000],
      ['frame'],
      ['traveling', false],
      ['frame'],
      ['frame'],
      ['feet', [50, 0, 50]],
      ['frame'],
      ['feet', [1, 0, 1]],
      ['press', 'big', 'wagon:ride', 1],
      ['ride', 'big', { model: 'caravan', passengers: [['me', 1]], declined: [], go: null, held: false }],
      ['seat', 'big', 1, { feet: [3, 0, 3], yaw: 1 }],
      ['frame'],
      ['frame'],
      ['ride', 'big', { model: 'caravan', passengers: [['me', 1]], declined: [], go: null, held: true }],
      ['frame'],
      ['press', 'own', 'wagon:ride', 1],
      ['ride', 'own', { model: 'openWagon', passengers: [], declined: ['me'], go: null, held: false }],
      ['frame'],
      ['press', 'gone', 'wagon:ride', 1],
      ['ride', 'gone', { model: 'cart', passengers: [], declined: [], go: null, held: false }],
      ['press', 'gone', 'wagon:ride', 1],
      ['ride', 'full', { model: 'openWagon', passengers: [['a', 0], ['b', 1], ['c', 2], ['d', 3]], declined: [], go: null, held: false }],
      ['press', 'full', 'wagon:ride', 1],
      ['ride', 'slow', { model: 'openWagon', passengers: [], declined: [], go: null, held: false }],
      ['press', 'slow', 'wagon:ride', 1],
      ['clock', 40000],
      ['frame'],
      ['ride', 'lost', { model: 'openWagon', passengers: [['me', 0]], declined: [], go: null, held: false }],
      ['seat', 'lost', 0, { feet: [2, 0, 2], yaw: 0 }],
      ['press', 'lost', 'wagon:ride', 1],
      ['frame'],
      ['ride', 'lost', null],
      ['frame'],
      ['clock', 43000],
      ['frame'],
      // the owner's end
      ['hear', 'r1', { a: 'me' }],
      ['hear', 'r2', { a: 'me' }],
      ['hear', 'anon', { a: 'me' }],
      ['accept', 'r1'],
      ['accept', 'r9'],
      ['decline', 'r2'],
      ['hear', 'r1', { s: ['me', 0] }],
      ['hear', 'r3', { s: ['other', 1] }],
      ['frame'],
      ['announce', { x: 12.7, y: 30.2 }],
      ['clock', 45000],
      ['sweep', ['r2']],
      ['clock', 80000],
      ['sweep', ['r2']],
      ['hear', 'r2', { a: 'me' }],
      ['accept', 'r2'],
      ['mySeats', 0],
      ['frame'],
      ['hear', 'r4', { a: 'me' }],
      ['mySeats', 4],
      ['accept', 'r4'],
      ['release'],
      ['announce', { x: 1, y: 1 }],
    ];
    const steps = [];
    for (const s of script) {
      logs.length = 0;
      let res = null;
      switch (s[0]) {
        case 'press': res = r.press(s[1], s[2], s[3]); break;
        case 'ride': rides.set(s[1], s[2]); break;
        case 'seat': seatsOf.set(`${s[1]}:${s[2]}`, s[3]); break;
        case 'frame': r.frame(); break;
        case 'traveling': state.traveling = s[1]; break;
        case 'clock': clock = s[1]; break;
        case 'feet': state.feet = s[1]; break;
        case 'hear': r.hear(s[1], s[2]); break;
        case 'accept': r.accept(s[1]); break;
        case 'decline': r.decline(s[1]); break;
        case 'announce': res = r.announce(s[1]); break;
        case 'sweep': r.sweep(new Set(s[1])); break;
        case 'mySeats': state.mySeats = s[1]; break;
        case 'release': res = r.release(); break;
      }
      steps.push({
        s,
        res,
        logs: clone(logs),
        word: r.word(),
        seated: r.seated(),
        seatedIn: r.seatedIn(),
        passengers: r.passengers(),
        go: r.go(),
        declined: r.declined(),
        asks: r.asks(),
        acts: [r.acts('own', 'openWagon', false), r.acts('big', 'caravan', false), r.acts('own', 'cart', false), r.acts('own', 'openWagon', true)],
        riding: r.ridingWithMe(),
        companions: [0, 1, 2, 3].map((i) => r.companionSeat(i, true)),
        sits: r.sitsIn('r1', '', 0),
      });
    }
    put('riders.json', steps);
  }
}
