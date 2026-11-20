// Part b's remaining files (crates/dfo-sysa, tests/b_misc.rs): dialogShortcuts .. foeLootCap, and the mints of
// handWraps and fletching, each run on the real JS with seeded inputs and recorded as [name, args, answer].
import { sysaCases } from './cases.mjs';
import * as ds from '../../../src/systems/dialogShortcuts.js';
import * as fl from '../../../src/systems/featureLanes.js';
import { getPref, setPref } from '../../../src/systems/uiPrefs.js';
import * as gp from '../../../src/systems/graphicsPresets.js';
import * as fs from '../../../src/systems/footsteps.js';
import { flightStop } from '../../../src/systems/flightStop.js';
import * as hs from '../../../src/systems/healingSupply.js';
import { GUILD_RULES, questStood, regardGiven, raidStood, initiationJoined, setGuildFactions } from '../../../src/systems/guildActs.js';
import * as ci from '../../../src/systems/createItem.js';
import * as flc from '../../../src/systems/foeLootCap.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { createHandWraps } from '../../../src/systems/handWraps.js';
import { fletch } from '../../../src/systems/fletching.js';

const { add, write } = sysaCases();

function mulberry(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
function recorder(seed, low = 0) {
  const base = mulberry(seed);
  const draws = [];
  return {
    r: () => {
      // `low`: how often a draw is pushed under 0.04, so a body's rare tiers are reached
      const x = base() < low ? base() * 0.04 : base();
      draws.push(x);
      return x;
    },
    draws,
  };
}
const R = mulberry(0xb515c);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));

// ---- dialogShortcuts.js
for (const n of ['Return', 'a', 'Z', 'F1', 'F9', 'F10', 'F15', 'F16', 'F0', 'Alpha3', 'Keypad7', 'Keypad10', 'KeypadPlus', 'Foo', '', 'ab', 'LeftControl'])
  add('keyCode', [n], ds.keyCode(n));
const texts = ['A', 'Ctrl-PageUp', 'Shift-Escape', 'Ctrl-Shift-D', 'leftshift-F10', 'RightAlt-RightCtrl-B', 'None', '', '  ', 'Bogus-A', 'Ctrl-', 'Ctrl-Alt-Shift-Alpha1', 'none-q', 'Ctrl-LeftCtrl-x', ' Shift - Tab ', 'Ctrl-Shift-LeftArrow', 'F16'];
for (const t of [...texts, null]) {
  const seq = ds.fromString(t);
  add('fromString', [t], [seq.code, seq.modifiers, ds.sequenceString(seq)]);
}
for (let i = 0; i < 64; i++) {
  const b = [0, 1, 2, 3, 4, 5].map((k) => !!(i & (1 << k)));
  add('getKeyModifiers', b, ds.getKeyModifiers(...b));
}
const codes = ['ControlLeft', 'ControlRight', 'ShiftLeft', 'ShiftRight', 'AltLeft', 'AltRight'];
for (let i = 0; i < 60; i++) {
  let e = null;
  if (R() < 0.8) {
    e = {};
    for (const k of ['ctrlKey', 'shiftKey', 'altKey', 'metaKey']) if (R() < 0.7) e[k] = pick([true, false, 1, 0, 'x']);
  }
  const keys = R() < 0.7 ? codes.filter(() => R() < 0.35) : null;
  add('keyboardModifiers', [e, keys], ds.keyboardModifiers(e, keys ? new Set(keys) : null));
}
for (let i = 0; i < 40; i++) {
  const p = int(0, 511), t = pick([0, 64, 128, 256, 64 | 128, 1 | 64, 256 | 4 | 128]);
  add('checkSetModifiers', [p, t], ds.checkSetModifiers(p, t));
}
add('bindings', [], ds.BUTTONS.map((b) => {
  const s = ds.shortcutBinding(b);
  return [b, s.code, s.modifiers];
}));
for (const c of ['char:a', 'char:Z', 'char:5', 'char: ', 'char:!', 'char:ab', 'confirm', 'back', 'up', 'down', 'backspace', 'char', 'KeyA', 'F10', 'Escape'])
  for (const e of [null, {}]) add('normalizeCode', [c, e], ds.normalizeCode(c, e));
for (let i = 0; i < 80; i++) {
  const b = pick(ds.BUTTONS);
  const s = ds.shortcutBinding(b);
  const code = R() < 0.6 && s.code ? s.code : pick(['KeyA', 'char:y', 'confirm', 'F10', 'PageUp', 'NumpadAdd', 'Escape']);
  const e = R() < 0.7 ? { ctrlKey: R() < 0.3, shiftKey: R() < 0.3, altKey: R() < 0.1 } : null;
  const keys = R() < 0.4 ? codes.filter(() => R() < 0.3) : null;
  add('hotkeyHit', [b, code, e, keys], ds.hotkeyHit(b, code, e, keys ? new Set(keys) : null));
}
for (let i = 0; i < 20; i++) {
  const row = Array.from({ length: int(1, 5) }, () => pick(ds.BUTTONS.slice(0, 40)));
  const code = pick(['KeyA', 'KeyY', 'KeyN', 'KeyC', 'KeyD', 'KeyO']);
  add('firstHotkey', [row, code], ds.firstHotkey(row, code, {}));
}

// ---- featureLanes.js
const LANE_KEYS = [...fl.WIND_PARTS, fl.QUICKBAR_STYLE_PREF, fl.QUICKSLOTS_PREF, fl.QUICKBAR_SHAPE_PREF, ...fl.BLOOD_PARTS, 'blood-gore'];
const snapshot = () => Object.fromEntries(LANE_KEYS.map((k) => [k, getPref(k) ?? null]));
for (let i = 0; i < 60; i++) {
  for (const k of LANE_KEYS)
    setPref(k, pick(k === fl.QUICKBAR_STYLE_PREF ? ['hotbar', 'diamond', 'quickbar', undefined] : k === fl.QUICKBAR_SHAPE_PREF ? ['diamond', 'square', undefined] : k === 'blood-gore' ? ['light', 'heavy', 'bogus', 'abattoir', undefined] : [true, false, undefined, 0]));
  const before = snapshot();
  const lane = pick(['wind', 'quickSlots', 'blood']);
  const v = pick(lane === 'wind' ? [true, false, 'true', 'x'] : lane === 'quickSlots' ? ['off', 'diamond', 'hotbar', 'gems', 'x'] : ['off', 'light', 'normal', 'abattoir', 'x']);
  const read = { wind: fl.windRead, quickSlots: fl.quickSlotsRead, blood: fl.bloodRead }[lane];
  const was = read();
  ({ wind: fl.windWrite, quickSlots: fl.quickSlotsWrite, blood: fl.bloodWrite })[lane](v);
  add('featureLane', [lane, before, v], [was, read(), snapshot()]);
}
for (const k of LANE_KEYS) setPref(k, undefined);

// ---- graphicsPresets.js
add('GRAPHICS_PRESETS', [], gp.GRAPHICS_PRESETS);
const asRead = (id, v) => (id === 'land-view-distance' ? Math.min(v, 4) : v);
for (let i = 0; i < 40; i++) {
  const base = pick(gp.GRAPHICS_PRESETS);
  const vals = Object.fromEntries(gp.PRESET_ROWS.map((id) => [id, asRead(id, base.values[id])]));
  if (R() < 0.3) vals[pick(gp.PRESET_ROWS)] = pick(['lo', 2, 'full', 0.5, '1']);
  const parts = { steadyShadows: R() < 0.2 ? pick(['true', 'false', null]) : base.parts.steadyShadows };
  const got = gp.presetNow((id) => vals[id], (k) => parts[k], asRead);
  add('presetNow', [vals, parts], got ? got.id : null);
}

// ---- footsteps.js
for (let i = 0; i < 60; i++) {
  const c = {};
  for (const k of ['inside', 'inBuilding', 'winter', 'onExteriorWater', 'onExteriorPath', 'onStaticGeometry', 'dungeonSwimming', 'dungeonShallow']) c[k] = R() < 0.3;
  if (R() < 0.7) c.climateIndex = pick([224, 225, 226, 227, 229, 231, 232]);
  add('pickFootstepKind', [c], [fs.pickFootstepKind(c), fs.pickFootstepSet(c)]);
}
for (let run = 0; run < 20; run++) {
  const m = new fs.FootstepMachine();
  const steps = [];
  const outs = [];
  let pos = [0, 0, 0];
  for (let k = 0; k < 40; k++) {
    const r = R();
    if (r < 0.06) {
      m.rebase();
      steps.push(['rebase']);
      outs.push(null);
      continue;
    }
    if (r < 0.15) {
      const y = R() * 3, surf = R() < 0.2 ? null : R() * 3, sw = R() < 0.2;
      steps.push(['water', y, surf, sw]);
      outs.push(m.waterStep(y, surf, sw));
      continue;
    }
    pos = [pos[0] + (R() - 0.3) * 1.5, pos[1], pos[2] + (R() - 0.3) * 1.5];
    const mo = {
      grounded: R() < 0.85,
      standingStill: R() < 0.1,
      swimming: R() < 0.1,
      levitating: R() < 0.05,
      onFoot: R() < 0.95,
      onExteriorWater: R() < 0.1,
      halfSpeed: R() < 0.3,
    };
    if (R() < 0.08) mo.spriteStep = { owns: true, fell: R() < 0.5, volumeScale: R() < 0.5 ? 0.5 : undefined };
    const set = pick(fs.FOOTSTEP_CLIP_SETS);
    steps.push(['step', pos, clone(mo), set]);
    outs.push(m.update(pos, mo, set));
  }
  add('footstepRun', [steps], outs);
}

// ---- flightStop.js
for (let i = 0; i < 80; i++) {
  const wall = pick([Infinity, int(0, 30) / 10, 0.5, 2.5, NaN]);
  const cov = pick([Infinity, int(0, 30) / 10, 0.3]);
  const ground = R() < 0.3 ? null : { a: (R() - 0.5) * 0.4, b: (R() - 0.5) * 0.4, c: (R() - 0.5) * 2 - 1 };
  const pos = [R() * 4, R() * 2, R() * 4];
  const d = [R() - 0.5, -R(), R() - 0.5];
  const len = Math.hypot(d[0], d[1], d[2]);
  const unit = d.map((x) => x / len);
  const stepLen = pick([0.5, 1, 2, 0]);
  const reach = stepLen + pick([0, 0.1, 0.25]);
  const swept = R() < 0.3;
  const collider = {
    raycast: () => wall,
    cover: { on: () => true, hit: () => cov },
    heightAt: ground ? (x, z) => ground.a * x + ground.b * z + ground.c : undefined,
  };
  add('flightStop', [wall, cov, ground, pos, unit, reach, stepLen, swept], flightStop(collider, pos, unit, reach, stepLen, swept));
}

// ---- healingSupply.js
add('recipeKeys', [], [hs.HEALING_RECIPE_KEY, hs.MAGICKA_RECIPE_KEY]);
for (const q of [0, 1, 2, 3, 4, 2.5]) add('healingSupplyChances', [q], hs.healingSupplyChances(q));
for (const t of [0, 9, 3, -1])
  for (const q of [0, 4, 5, 13, 20, -3, 7.9, NaN]) add('healingShelfCount', [t, q], hs.healingShelfCount(t, q));
for (let i = 0; i < 20; i++) {
  const { r, draws } = recorder(100 + i);
  const items = [];
  const pct = pick([4, 8, 50, 0, 100]);
  const a = hs.maybeAddHealingPotion(items, pct, r);
  const b = hs.maybeAddMagickaPotion(items, pct, r);
  add('maybeAddPotion', [pct, draws], [a, b, items]);
}

// ---- guildActs.js (the page's run: no faction book)
setGuildFactions(null);
add('guildActsNoBook', [], [
  GUILD_RULES.guildJoin({}, { f: 1 }),
  GUILD_RULES.guildReview({}, { f: 1, c: 3 }),
  questStood({}, 5),
  regardGiven({}, () => [[1, 2, true]]),
  raidStood({}, 3),
]);

// ---- createItem.js
add('createItemLabels', [], ci.createItemLabels());
add('CANNOT_REMOVE_ITEM_TEXT', [], ci.CANNOT_REMOVE_ITEM_TEXT);
for (let i = 0; i < 90; i++) {
  const index = i < 30 ? i : pick([int(0, 28), -1, 29, 2.5]);
  const gender = pick(['male', 'female']);
  const nowMinutes = int(0, 500000), rounds = int(0, 40);
  const { r, draws } = recorder(200 + i);
  add('createTempItem', [index, gender === 'female', nowMinutes, rounds, draws], ci.createTempItem(index, { gender, nowMinutes, rounds, rolls: r }));
}
for (let i = 0; i < 15; i++) {
  const entity = { items: [] };
  const ops = [];
  for (let k = 0; k < 4; k++) {
    const index = pick([26, 26, 0, 28]);
    const now = pick([100, 100, 200]);
    const { r, draws } = recorder(300 + i * 10 + k);
    ci.grantCreatedItem(entity, index, { nowMinutes: now, rounds: 10, rolls: r });
    ops.push([index, now, draws]);
  }
  add('grantCreatedItem', [ops], clone(entity.items));
}
for (let i = 0; i < 15; i++) {
  const items = Array.from({ length: int(0, 6) }, () => {
    const it = { group: 'Weapons', templateIndex: 113, value: 5 };
    const t = pick([undefined, 0, 50, 150, 'x', null]);
    if (t !== undefined) it.timeForItemToDisappear = t;
    return it;
  });
  const now = pick([0, 100, 151]);
  const entity = { items: clone(items) };
  const before = clone(entity.items);
  const orig = entity.items.slice();
  const doomed = ci.removeExpiredItems(entity, now);
  add('removeExpiredItems', [before, now], doomed.map((d) => orig.indexOf(d)));
}

// ---- foeLootCap.js
for (const q of [0, 1, 2, 3, 4]) add('plainFoeRarityWeights', [q], flc.plainFoeRarityWeights(q));
for (let i = 0; i < 40; i++) {
  const e = R() < 0.05 ? null : { level: int(1, 30), mobileType: pick([0, 3, 9, 25, 31, 33, 128, 144]) };
  if (e) for (const k of ['eliteFoe', 'champion', 'revenant', 'properName', 'worldBoss', 'elite']) if (R() < 0.08) e[k] = pick([true, 'Bob', 1]);
  if (e && R() < 0.2) Object.assign(e, { wildFoe: true, wildRing: pick([0, 1, 2]) });
  const basics = e ? ENEMY_BASICS[e.mobileType] ?? null : null;
  const wide = e?.wildFoe ? (await import('../../../src/systems/wild/wildZone.js')).wildFoeLoot(e) : 1;
  add('plainFoeLootRule', [e, basics ? basics.level ?? null : null, basics ? basics.affinity ?? null : null, wide], flc.plainFoeLootRule(e, basics));
  add('titledFoe', [e], flc.titledFoe(e));
}
const lootItem = () => {
  const w = R();
  if (w < 0.12) return { group: 'Currency', templateIndex: 276, stackCount: int(1, 90), value: 1 };
  if (w < 0.22) return { group: 'UselessItems1', templateIndex: 83, value: int(5, 60) };
  if (w < 0.3) return { group: 'Weapons', templateIndex: 131, stackCount: int(1, 9), value: 1 };
  if (w < 0.36) return { group: 'MiscItems', templateIndex: 9, questItem: true, value: 0 };
  if (w < 0.42) return { group: 'MiscItems', templateIndex: 581, card: 'c' + int(1, 9), value: int(1, 20) };
  if (w < 0.6) return { group: 'MensClothing', templateIndex: 141, rarity: pick(['common', 'magic', 'rare', 'legendary']), value: int(1, 300) };
  return { group: 'Weapons', templateIndex: pick([113, 120, 127]), rarity: pick([undefined, 'magic', 'rare', 'legendary']), value: pick([int(1, 500), 50, undefined]) };
};
for (let i = 0; i < 60; i++) {
  const items = Array.from({ length: int(0, 9) }, lootItem);
  const cap = pick([0, 1, 3, 5, 2.5, -1, NaN]);
  const list = clone(items);
  const dropped = flc.capLootList(list, cap);
  add('capLootList', [items, cap], [list, dropped]);
}
for (let i = 0; i < 20; i++) {
  const e = { items: Array.from({ length: int(0, 7) }, lootItem), lootCap: pick([3, 5, 2.5, undefined, '3']) };
  if (R() < 0.15) e.summoned = true;
  if (R() < 0.15) e.champion = true;
  const before = clone(e);
  const dropped = flc.capFoeLoot(e);
  add('capFoeLoot', [before], [clone(e.items), dropped]);
}
{
  const f = { entity: { items: [1], summoned: false } };
  const src = [[{ entity: { summoned: true } }, false], [{ entity: { summoned: true } }, true], [{ entity: {} }, false], [{ entity: { summoned: true } }, false]];
  const out = [{ i: 4 }, { i: 5 }, { i: 6 }, null];
  const r1 = flc.summonedRecord({ i: 4 }, new Set([4])), r2 = flc.summonedRecord({ i: 7 }, new Set([4]));
  const g = { entity: { items: [2] } };
  flc.markSummoned(g, { sm: 1 });
  add('summoned', [], [
    flc.summonedWord(src, out),
    flc.summonedWord([[{ entity: {} }, false]], [{ i: 1 }]),
    r1,
    r2,
    flc.savedSummon({ entity: { summoned: true } }, { a: 1 }),
    flc.savedSummon({ entity: {} }, { a: 1 }),
    flc.restoredSummon(clone(f), { summoned: true }),
    flc.summonedBody(clone(f)),
    g,
  ]);
}
for (let i = 0; i < 60; i++) {
  const mobileType = pick([0, 3, 9, 128, 133, 141, 25]);
  const items = [];
  for (let k = int(0, 5); k > 0; k--) {
    const { r } = recorder(5000 + i * 10 + k);
    const it = ci.createTempItem(int(0, 28), { gender: pick(['male', 'female']), rolls: r });
    delete it.timeForItemToDisappear;
    if (R() < 0.1) it.untaken = true;
    items.push(it);
  }
  const e = { mobileType, level: int(1, 25), items: clone(items) };
  if (R() < 0.1) e.revenant = true;
  const basics = ENEMY_BASICS[mobileType] ?? null;
  const quarters = pick([0, 2, 4]);
  const luck = pick([50, 30, 80]);
  const { r, draws } = recorder(6000 + i, 0.35);
  const kit = flc.rollCorpseKit(e, { rolls: r, luck, quarters });
  add('rollCorpseKit', [{ ...e, items }, basics?.level ?? null, basics?.affinity ?? null, quarters, draws, luck], [clone(kit), clone(e.items)]);
}

// ---- handWraps.js and fletching.js: their mints
add('createHandWraps', [], createHandWraps());
for (const [t, n, q] of [[8, 1, false], [14, 3, false], [1604, 1, false], [8, 1, true], [9, 1, false]]) {
  const list = [{ group: 'UselessItems2', templateIndex: t, stackCount: n, questItem: q || undefined }, { group: 'Weapons', templateIndex: 131, stackCount: 4 }];
  const before = clone(list);
  const out = fletch(list[0], list);
  add('fletch', [before], [out ? out.text : null, clone(list)]);
}

console.log(`sysa b_misc: ${write('b_misc.json')} cases`);
