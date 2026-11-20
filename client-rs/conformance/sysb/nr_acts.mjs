// The nr group's rules, part two (crates/dfo-sysb/src/nr): poisons, the pan and the plane, the quest home's frames
// and mint, customs' words, a copy's clocks and stock days, Oblivion's levelling.
import * as poi from '../../../src/systems/poisons.js';
import { createPanAct } from '../../../src/systems/panAct.js';
import { createPlaneAct } from '../../../src/systems/planeAct.js';
import { panWindow, planeTolerance, grainAt } from '../../../src/net/recipeLaw.js';
import * as qh from '../../../src/systems/questHome.js';
import { questKeyOf, questDiceName } from '../../../src/net/realm/questBook.js';
import { reclaimLines, customsLines } from '../../../src/systems/realmCustoms.js';
import { saneSaveClock, offlineCopyOf } from '../../../src/systems/offlineCopy.js';
import * as ol from '../../../src/systems/oblivionLeveling.js';
import { sysbCases } from './cases.mjs';

let c = sysbCases();
const clone = (v) => JSON.parse(JSON.stringify(v ?? null));
const mulberry32 = (a) => () => {
  a = (a + 0x6d2b79f5) | 0;
  let t = Math.imul(a ^ (a >>> 15), 1 | a);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const tick = () => new Promise((r) => setTimeout(r, 0));

// ── poisons ──
const entryOf = (e) => (e ? { poison: e.poison, state: e.state, minutesToStart: e.minutesToStart, minutesRemaining: e.minutesRemaining,
  lastMinute: e.lastMinute, statMods: Object.entries(e.statMods), positiveStatsRemoved: e.positiveStatsRemoved, ended: !!e.ended } : null);
for (const t of [-1, 0, 127, 128, 129, 133, 135, 136, 139, 140, 145]) c.add('isDrugType', [t], poi.isDrugType(t));
for (const t of [-1, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 144])
  for (const seed of [1, 2, 3]) for (const already of [false, true]) {
    const target = already ? { activeEffects: [{ kind: 'poison', poison: t, ended: false }] } : {};
    const r = mulberry32(seed);
    const e = poi.startPoison(target, t, 1000, r);
    c.add('startPoison', [t, seed, already], { entry: entryOf(e), next: r() });
  }
// a poison's course: minutes in steps, every sink wired or none
for (let t = 128; t < 140; t++) for (const seed of [4, 9]) for (const wired of [true, false]) for (const alert of [true, false]) {
  const r = mulberry32(seed);
  const e = poi.startPoison({}, t, 0, r);
  const calls = [];
  const sink = (k) => (v) => calls.push([k, v]);
  const sinks = wired ? { hurt: sink('hurt'), drainFatigue: sink('drainFatigue'), drainMagicka: sink('drainMagicka'),
    restoreFatigue: sink('restoreFatigue'), restoreMagicka: sink('restoreMagicka') } : {};
  const steps = [3, 3, 10, 10, 40, 41, 41, 2000, 2000, 2001, 2002];
  const course = [];
  for (const m of steps) {
    calls.length = 0;
    poi.updatePoisonEntry(e, m, sinks, r, alert ? (s) => calls.push(['alert', s]) : null);
    course.push({ m, entry: entryOf(e), calls: [...calls] });
  }
  c.add('poisonCourse', [t, seed, wired, alert, steps], course);
}
{
  const e = poi.startPoison({}, 131, 0, mulberry32(3));
  poi.curePoisonEntry(e);
  c.add('curePoisonEntry', [131, 3], entryOf(e));
}
for (const t of [128, 135, 139]) for (const lv of [1, 2, 20]) for (const immune of [false, true]) for (const seed of [5, 6]) {
  const r = mulberry32(seed);
  const target = { level: lv, career: immune ? { immunityFlags: 0xff } : {} };
  const e = poi.inflictPoison(target, t, true, { rolls: r, currentMinute: 77 });
  c.add('inflictPoison', [t, lv, immune, seed], { entry: entryOf(e), next: r() });
}
for (const mt of [0, 7, 8, 12, 128, 139, 140, 144, 255, 256, 384, 65535, 3, 1.5, -128])
  for (const lv of [0, 1, 2, 30]) for (const seed of [1, 7, 11, 23, 99]) {
    const r = mulberry32(seed);
    c.add('rollEnemyWeaponPoison', [mt, lv, seed], { got: poi.rollEnemyWeaponPoison(mt, lv, r), next: r() });
  }
// a seed whose roll lands under 5%: find a few
{
  let found = 0;
  for (let seed = 1; seed < 5000 && found < 6; seed++) {
    const r = mulberry32(seed);
    const got = poi.rollEnemyWeaponPoison(140, 5, r);
    if (got != null) {
      c.add('rollEnemyWeaponPoison', [140, 5, seed], { got, next: r() });
      found++;
    }
  }
}

// ── the pan ──
for (const rank of [0, 50, 100, 150, -5, NaN]) for (const band of [1, 1.2, 0.5]) for (const sk of [false, true])
  c.add('panWindow', [rank, band, sk], panWindow(rank, band, sk));
const panScripts = [
  { o: { pans: 3 }, s: [['tick', 1.8], ['take', 0], ['tick', 0.1], ['take', 0], ['tick', 0.4], ['tick', 1.6], ['take', 0.05], ['tick', 3], ['take', 0]] },
  { o: { pans: 5, done: [0.6, 0.9] }, s: [['tick', 1.9], ['take', 0.2], ['tick', 0.29], ['take', 0], ['tick', 0.02], ['take', 0], ['tick', 5], ['tick', 5], ['tick', 5], ['take', 0]] },
  { o: { pans: 2, gentle: true }, s: [['tick', 1.8], ['take', 0], ['tick', 1.8], ['take', 0], ['take', 0]] },
  { o: { pans: 0.5 }, s: [['tick', -1], ['tick', NaN], ['tick', Infinity], ['tick', 2], ['take', NaN], ['take', -1]] },
  { o: { pans: 3 }, s: [['tick', 1], ['cancel'], ['tick', 1], ['take', 0]] },
];
for (const { o, s } of panScripts) for (const seed of [1, 2, 3]) {
  const a = createPanAct({ ...o, rng: mulberry32(seed) });
  const out = [];
  for (const st of s) {
    let got = null;
    if (st[0] === 'tick') a.tick(st[1]);
    else if (st[0] === 'take') got = a.take(st[1]);
    else a.cancel();
    out.push({ got, heat: a.state.heat, inWindow: a.inWindow, report: a.report() });
  }
  c.add('panAct', [o, s, seed], out);
}
{
  const a = createPanAct({ rng: () => NaN });
  c.add('panRate', ['NaN'], a.state.rate);
  const b = createPanAct({ rng: () => 7 });
  c.add('panRate', ['7'], b.state.rate);
}

// ── the plane ──
for (const rank of [0, 30, 100, 200, -1]) for (const band of [1, 1.5]) c.add('planeTolerance', [rank, band], planeTolerance(rank, band));
for (const x of [0, 0.08, 0.3, 0.5, 0.98, 1, -0.2]) for (const ph of [0, 0.25, 0.731]) c.add('grainAt', [x, ph], grainAt(x, ph));
const planeScripts = [
  [['press', 0.05, 0.0, 0], ['move', 0.3, 0.1, 0.5], ['move', 0.6, -0.1, 1.0], ['move', 0.99, 0.0, 2.0]],
  [['press', 0.2, 0, 0], ['press', 0.0, 0.3, 0.1], ['move', 0.0, 0.2, 0.2], ['move', 0.5, 0.2, 0.5], ['release'], ['move', 0.6, 0, 0.6],
    ['press', 0, 0, 1], ['move', 1.4, 0, 1.3]],
  [['press', -0.5, 0.1, 0], ['move', 0.4, 0.05, 2], ['move', 0.2, 0.1, 3], ['move', 0.985, 0, 6.5], ['press', 0, 0, 7]],
  [['press', 0.01, 0, 0], ['cancel'], ['move', 0.99, 0, 1], ['press', 0, 0, 2]],
  [['press', 0.01, 0, 0], ['move', 0.5, 0.0, 0.1], ['move', 0.98, 0.0, 1.5], ['release']],
];
for (const s of planeScripts) for (const ph of [0, 0.4]) for (const gentle of [false, true]) {
  const a = createPlaneAct({ rank: 40, band: 1.2, gentle, rng: () => ph });
  const out = [];
  for (const st of s) {
    let got = null;
    if (st[0] === 'press') got = a.press(st[1], st[2], st[3]);
    else if (st[0] === 'move') a.move(st[1], st[2], st[3]);
    else if (st[0] === 'release') a.release();
    else a.cancel();
    out.push({ got, progress: a.progress, report: a.report(), slips: a.state.slips });
  }
  c.add('planeAct', [s, ph, gentle], out);
}

// ── the quest home ──
for (const [s, n, sym] of [['A0C00Y00', 3, 'gold_1'], ['x', 0, ''], ['$q-1', 999999999, 'a.b'], ['q', -2, '*']]) {
  c.add('questKeyOf', [s, n, sym], questKeyOf(s, n, sym));
  c.add('questDiceName', ['0123456789abcdef', n, s, sym], questDiceName('0123456789abcdef', n, s, sym));
}
const homes = [
  [true, { sd: '0123456789abcdef', n: 4 }], [true, { sd: '0123456789ABCDEF', n: 4 }], [false, { sd: '0123456789abcdef', n: 4 }],
  [true, { sd: '0123456789abcdef', n: '12' }], [true, { sd: '0123456789abcdef', n: 2e9 }], [true, { sd: '0123456789abcdef', n: -3.5 }],
  [true, { sd: '0123456789abcdef' }], [true, { sd: 'abc', n: 1 }], [true, null], [true, { sd: '0123456789abcdef', n: 7.9 }],
];
for (const [door, qs] of homes) {
  qh.setQuestHome(door ? { quest: async () => ({}) } : {}, qs);
  c.add('setQuestHome', [door, qs], qh._questRollNext());
}
// a take: the frame sent, then the home's answer
const frames = [];
let answer = null;
const session = { quest: async (f) => { frames.push(clone(f)); return answer; } };
const takes = [
  { q: { questName: 'A0C00Y00', questRoll: 5, factionId: 41 }, guild: { guildGroup: 3, rank: 4, power: 70 }, rp: 120, ans: { ok: true, n: 9 } },
  { q: { questName: 'A0C00Y00', questRoll: 5, factionId: 0 }, guild: { guildGroup: 3, rank: 40, power: 700 }, rp: -5, ans: { ok: false, n: 3 } },
  { q: { questName: 'A0C00Y00', questRoll: 20, factionId: 41 }, guild: { guildGroup: 3.7, rank: '2', power: null, isNonMember: false }, rp: 9999.9, ans: { ok: true, n: 1.5 } },
  { q: { questName: 'B', questRoll: 1, factionId: 7 }, guild: { isNonMember: true, guildGroup: 1 }, rp: 'x', ans: null },
  { q: { questName: 'B', questRoll: 2, factionId: '9' }, guild: null, rp: 50, ans: { ok: 'yes' } },
  { q: { questName: 'B', questRoll: 2.5, factionId: 9 }, guild: null, rp: 50, ans: { ok: true } },
];
for (const tk of takes) {
  qh.setQuestHome(session, { sd: '0123456789abcdef', n: 4 });
  frames.length = 0;
  answer = tk.ans;
  const quest = { ...tk.q, hooks: { getGuild: () => tk.guild, regionPriceAdjustment: () => tk.rp } };
  const ok = await qh.questTook(quest);
  c.add('questTook', [tk.q, tk.guild, tk.rp, tk.ans], { ok, frame: frames[0] ?? null, next: qh._questRollNext() });
}
// the mint laid over the page's pieces
const piece = (sym, item, extra = {}) => ({ isItem: true, symbol: { original: sym }, daggerfallUnityItem: item, ...extra });
const mints = [
  { name: 'Q1', roll: 4, pieces: [piece('gold', { group: 'Currency', templateIndex: 276, stackCount: 10 })], gold: { gold: 40 }, items: {} },
  { name: 'Q1', roll: 4, pieces: [piece('gold', { group: 'Currency', templateIndex: 276, stackCount: 40 })], gold: { gold: 40 }, items: {} },
  { name: 'Q1', roll: 4, pieces: [piece('gold', { group: 'Currency', templateIndex: 276, stackCount: 10 }, { goldPaid: true })], gold: { gold: 40 }, items: {} },
  { name: 'Q1', roll: 4, pieces: [piece('gold', { group: 'Currency', templateIndex: 276, stackCount: 10 })], gold: { gold: -4 }, items: {} },
  { name: 'Q1', roll: 4, pieces: [piece('gold', { group: 'Currency', templateIndex: 276, stackCount: 10 })], gold: { gold: 4.5 }, items: null },
  { name: 'Q1', roll: 4, pieces: [piece('ring', { group: 'Jewellery', templateIndex: 133, uid: 'u1', questItem: true, questSymbol: 'ring', dyeColor: 1 })],
    gold: null, items: { ring: { group: 'Jewellery', templateIndex: 134, dyeColor: 2, value: 900 } } },
  { name: 'Q1', roll: 4, pieces: [piece('ring', { group: 'Jewellery', templateIndex: 133, questKey: 'Q1|4|ring' })],
    gold: null, items: { ring: { group: 'Jewellery', templateIndex: 133 } } },
  { name: 'Q1', roll: null, pieces: [piece('ring', { group: 'Jewellery', templateIndex: 133 })],
    gold: null, items: { ring: { group: 'Jewellery', templateIndex: 133 } } },
  { name: 'Q1', roll: 4, pieces: [piece('ring', { group: 'Jewellery', templateIndex: 133 })], gold: null, items: { ring: 'no' } },
  { name: 'Q1', roll: 4, pieces: [piece('ring', { group: 'Jewellery', templateIndex: 133 }), piece('gold', { group: 'Currency', templateIndex: 276, stackCount: 1 }),
    { isItem: false, symbol: { original: 'x' }, daggerfallUnityItem: {} }], gold: { gold: 2 }, items: { ring: { group: 'Weapons', templateIndex: 113, equipSlot: 9 } } },
];
for (const m of mints) {
  const quest = { questName: m.name, questRoll: m.roll ?? undefined, resources: new Map(m.pieces.map((p, i) => [i, clone(p)])) };
  const n = qh.questMintLaid(quest, m.gold, m.items);
  c.add('questMintLaid', [m.name, m.roll, m.pieces, m.gold, m.items], { n, after: [...quest.resources.values()].map((r) => r.daggerfallUnityItem) });
}
// a quest the home never took
for (const [roll, pieces] of [[undefined, [piece('ring', { group: 'Jewellery', templateIndex: 133 }), piece('g', { group: 'Currency', templateIndex: 276, stackCount: 3 })]],
  [6, [piece('ring', { group: 'Jewellery', templateIndex: 133 })]], [undefined, []], [2.5, [piece('ring', { group: 'Jewellery', templateIndex: 133 })]]]) {
  qh.setQuestHome(session, { sd: '0123456789abcdef', n: 11 });
  frames.length = 0;
  answer = { ok: false };
  const quest = { questName: 'Late', questRoll: roll, resources: new Map(pieces.map((p, i) => [i, clone(p)])) };
  const asked = qh.questAdopted(quest);
  await tick();
  c.add('questAdopted', [roll ?? null, pieces], { asked, roll: quest.questRoll ?? null, keys: [...quest.resources.values()].map((r) => r.daggerfallUnityItem.questKey ?? null), frame: frames[0] ?? null });
}
// the end, the regard and the law
qh.setQuestHome(session, { sd: '0123456789abcdef', n: 1 });
for (const [ok, o] of [[true, 'won'], [false, 'a b'], [1, undefined], [0, 'x'.repeat(48)], [true, 'x'.repeat(49)], [true, 'good-end_2']]) {
  frames.length = 0;
  answer = {};
  qh.questOver({ questName: 'Q', questSuccess: ok, ql: o === undefined ? undefined : { outcome: o } });
  await tick(); await tick();
  c.add('questOver', [ok, o ?? null], frames[0] ?? null);
}
for (const [p, f, v] of [['_npc', 41, 5], ['bad sym', 41, 5], ['p', 0, 5], ['p', 41, 0], ['p', 41.5, 2], ['p', 41, -100], [7, 41, 5], ['p.q-r', '41', 5]]) {
  frames.length = 0;
  qh.questRegardTold({ questName: 'Q' }, p, f, v);
  await tick(); await tick();
  c.add('questRegardTold', [p, f, v], frames[0] ?? null);
}
for (const v of [5, 0, -3, 2.5, '4', 2 ** 53]) {
  frames.length = 0;
  qh.questLawTold({ questName: 'Q' }, v);
  await tick(); await tick();
  c.add('questLawTold', [v], frames[0] ?? null);
}
qh.setQuestHome(null);

// ── customs' words ──
for (const back of [null, { houses: [], ship: false, pieces: 0 }, { houses: [''], ship: false, pieces: 3 }, { houses: ['Daggerfall'], ship: true, pieces: 1 },
  { houses: ['A', ''], ship: false, pieces: 0 }, { houses: [], ship: true, pieces: 0 }])
  c.add('reclaimLines', [back], reclaimLines(back));
const settled = [
  { called: 0, owed: 0, wealth: 0, allowance: 0, taken: 0 },
  { called: 500, owed: 0, wealth: 9000, allowance: 4000, taken: 5000, crossed: ['house'], fleet: 1, restKept: 2, cardsKept: 1, cardWorth: 300, cardAllowance: 100, decksShort: 1 },
  { called: 500, owed: 120, wealth: 10, allowance: 4000, taken: 0, crossed: ['ship', 'house', 'house'], fleet: 3, restKept: 0, cardsKept: 4, cardWorth: 1e6, cardAllowance: 2.5, decksShort: 2 },
  { called: 1.5, owed: -1, taken: 2, wealth: 3, allowance: 1, crossed: ['ship'] },
  { called: 0, taken: 0, crossed: ['house', 'other'] },
  { called: 0, taken: 0, crossed: ['other', 'other'] },
];
for (const s of settled) for (const before of [false, true]) c.add('customsLines', [s, before], customsLines(s, { before }));

// ── a copy's clocks ──
for (const v of [0, 1, 1e6, 2 ** 31 - 1, 2 ** 31, -1, -0, 1.5, NaN, Infinity, '5', null])
  c.add('saneSaveClock', [v], saneSaveClock(v));
const dates = [0, 1, 2, 405001, 405360, 405180, 404001, 405000, 405500.7, NaN, -3, Infinity];
for (const [own, world] of [[1440 * 400 + 5, 1440 * 100], [1440 * 100, 1440 * 400], [1440 * 5 + 1, 1440 * 5], [3000.9, 1439.2], [100, 100], [1440 * 1000, 0]])
  for (const d of dates) {
    const snap = { classicMinutes: own, worldMinutes: world, sceneCache: { scenes: [{ lootContainers: [{ stockedDate: d, openedOn: d }] }] } };
    const copy = offlineCopyOf(snap);
    c.add('stockShift', [own, world, d], copy.sceneCache.scenes[0].lootContainers[0].stockedDate ?? null);
  }

c.write('nr_acts.json');
c = sysbCases();

// ── Oblivion's levelling ──
for (const r of ['virtue', 'classic', 'x', null]) for (const online of [false, true])
  c.add('newCharacterLevelingSystem', [r, online], ol.newCharacterLevelingSystem(r, { online }));
const career = { primarySkills: [1, 2], majorSkills: [3, 4], minorSkills: [5, 1] };
const S = (o = {}) => ({ attributePoints: 12, maxUpdatableAttribute: 3, allowLuckIncrease: false, luckIncreaseCost: 4,
  primarySkillsImpact: 10, majorSkillsImpact: 7, minorSkillsImpact: 3, miscSkillsImpact: 1, ...o });
const settings = [S(), S({ allowLuckIncrease: true }), S({ attributePoints: 60, maxUpdatableAttribute: 8, allowLuckIncrease: true, luckIncreaseCost: 3 }),
  S({ miscSkillsImpact: 0, attributePoints: 0, maxUpdatableAttribute: 0 }), S({ attributePoints: 15, maxUpdatableAttribute: 2, allowLuckIncrease: true, luckIncreaseCost: 2 })];
for (const id of [0, 1, 2, 3, 4, 5, 6, 30]) for (const withCareer of [true, false])
  c.add('skillTier', [id, withCareer], ol.skillTier(withCareer ? { career } : {}, id));
for (const tier of ['primary', 'major', 'minor', 'misc']) for (const [i, s] of settings.entries()) c.add('skillImpact', [tier, i], ol.skillImpact(tier, s));
for (const [i, s] of settings.entries()) for (const id of [1, 3, 5, 9]) for (const sv of [5, 99, 100, 101])
  for (const [p, ru] of [[0, 0], [95, 0], [99, 12], [100, 5], [40, 250]]) {
    const e = { career, skills: { [id]: sv }, levelProgress: p, levelRollUp: ru };
    const added = ol.addSkillProgress(e, id, s);
    const bar = { p: e.levelProgress, ru: e.levelRollUp };
    ol.rollOverLevelProgress(e);
    c.add('addSkillProgress', [i, id, sv, p, ru], { added, bar, rolled: { p: e.levelProgress, ru: e.levelRollUp } });
  }
for (const p of [-5, 0, 50, 100, 150]) c.add('levelBarProgress', [p], ol.levelBarProgress({ levelProgress: p }));
const statSets = [
  [50, 50, 50, 50, 50, 50, 50, 50], [98, 98, 98, 98, 98, 98, 98, 98], [99, 99, 99, 99, 99, 99, 99, 99], [100, 100, 100, 100, 100, 100, 100, 100],
  [100, 100, 100, 100, 100, 100, 100, 40], [97, 30, 99, 100, 96, 95, 100, 98], [10, 20, 30, 40, 50, 60, 70, 80],
];
const keys = ['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck'];
const obj = (a) => Object.fromEntries(keys.map((k, i) => [k, a[i]]));
for (const [i, s] of settings.entries()) for (const st of statSets) {
  const stats = obj(st);
  c.add('modVirtuePurse', [i, st], ol.modVirtuePurse(stats, s));
  c.add('virtuePurse', [i, st], ol.virtuePurse(stats, s));
  for (const budget of [0, 5, 12, 13, 60, 1e9, -4, 7.8]) {
    const p = ol.virtueSpendPlan(stats, s, budget);
    c.add('virtueSpendPlan', [i, st, budget, null], { cost: p.cost, plan: keys.map((k) => p.plan[k]) });
  }
  for (const d of [[0, 2, 0, 0, 0, 0, 0, 0], [1, 1, 1, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0, 1], [5, 0, 0, 0, 0, 0, 0, 0]]) {
    const p = ol.virtueSpendPlan(stats, s, 20, obj(d));
    c.add('virtueSpendPlan', [i, st, 20, d], { cost: p.cost, plan: keys.map((k) => p.plan[k]) });
    for (const purse of [0, 1, 3, 4, 10]) for (const [ki, k] of keys.entries())
      c.add('canRaiseAttribute', [i, st, d, purse, ki], ol.canRaiseAttribute(k, stats, obj(d), purse, s));
    for (const [ki, k] of keys.entries()) c.add('canLowerAttribute', [d, ki], ol.canLowerAttribute(k, obj(d)));
  }
}
for (const k of keys) for (const [i, s] of settings.entries()) {
  c.add('attributeOffset', [k, i], ol.attributeOffset(k, s));
  c.add('attributeIncreaseLimit', [k, i], ol.attributeIncreaseLimit(k, s));
}

c.write('nr_levels.json');
