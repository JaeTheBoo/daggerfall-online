// The character sheet rules (crates/dfo-sheet): many generated characters run through the real JS, every derived
// number written down for the Rust tests to match bit for bit. Numbers that JSON cannot carry (NaN, the infinities,
// -0) are written as strings. characters-arena2.json uses the game's own CLASS*.CFG careers, so it stays out of git.
import { mkdirSync, writeFileSync, readFileSync, existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

import { liveStat, maxFatigue, clampFatigue, maxBreath, fillVitalSigns, increaseDrainMagnitude, STAT_KEYS_ORDER } from '../../src/systems/statMods.js';
import * as skills from '../../src/systems/skills.js';
import * as softcap from '../../src/systems/skillSoftcap.js';
import * as master from '../../src/systems/masterSkills.js';
import * as mentor from '../../src/systems/mentorMode.js';
import * as adv from '../../src/systems/advancement.js';
import * as climb from '../../src/systems/levelClimb.js';
import * as even from '../../src/systems/levelEven.js';
import { atLevelCap, releaseCapLatch } from '../../src/systems/levelCap.js';
import * as act from '../../src/systems/levelUpAct.js';
import * as spread from '../../src/systems/statSpread.js';
import * as formulas from '../../src/combat/formulas.js';
import { spellPointMultiplier, hitPointsPerLevelUp, defineLiveMaxHealth, defineLiveMaxMagicka, rollMaxHealthLevel1 } from '../../src/systems/chargen.js';
import { setRenownLayer, setOnlineLayerExtra, keepFraction } from '../../src/systems/renownLayer.js';
import { seededRolls } from '../../src/systems/seededRolls.js';
import * as fx from '../../src/systems/effects.js';
import { RACE_TEMPLATES } from '../../src/systems/races.js';
import * as slice from '../../src/net/realm/sheetSlice.js';
import { gsSheetOf, readGsSheet } from '../../src/net/gsSheet.js';
import { EQUIP_SLOTS } from '../../src/systems/equip.js';
import { weaponSkillUsed } from '../../src/characters/weapons.js';
import * as rep from '../../src/systems/faction/factionRep.js';
import { parseCharacterRecordData } from '../../src/formats/characterRecord.js';
import { ClassFile } from '../../src/formats/classFile.js';
import * as dfr from '../../src/formats/dfRandom.js';
import { setNewRulerData } from '../../src/systems/faction/factionRelations.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'sheet');
mkdirSync(out, { recursive: true });

/** A number as JSON can hold it: NaN, the infinities and -0 as strings. */
const n = (x) => (typeof x !== 'number' ? x : Object.is(x, -0) ? '-0' : Number.isFinite(x) ? x : String(x));
const ns = (list) => list.map(n);
const clone = (o) => structuredClone(o);

// mulberry32: the generator's own dice, so the fixture is the same on every run
function dice(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = dice(0x5eed5);
const int = (lo, hi) => lo + Math.floor(R() * (hi + 1 - lo));
const pick = (list) => list[Math.floor(R() * list.length)];
const chance = (p) => R() < p;
const shuffled = (list) => {
  const a = [...list];
  for (let i = a.length - 1; i > 0; i--) {
    const j = Math.floor(R() * (i + 1));
    [a[i], a[j]] = [a[j], a[i]];
  }
  return a;
};

const MULTS = [0.5, 0.75, 1, 1.25, 1.5, 1.75, 2, 2.5, 3];
function syntheticCareer() {
  const ids = shuffled([...Array(35).keys()]).slice(0, 12);
  return {
    name: `Gen${int(0, 999)}`,
    primarySkills: ids.slice(0, 3),
    majorSkills: ids.slice(3, 6),
    minorSkills: ids.slice(6, 12),
    advancementMultiplier: pick([...MULTS, int(30, 300) / 100]),
    abilityFlagsAndSpellPointsBitfield: chance(0.1) ? undefined : int(0, 0xffff),
    hitPointsPerLevel: chance(0.05) ? int(0, 40) : int(8, 30),
  };
}

function arena2Careers() {
  const dir = process.env.ARENA2_PATH ?? '/home/claude/dfdata/arena2';
  const list = [];
  for (let i = 0; i < 18; i++) {
    const f = join(dir, `CLASS${String(i).padStart(2, '0')}.CFG`);
    if (!existsSync(f)) return [];
    const cf = new ClassFile();
    cf.load(new Uint8Array(readFileSync(f)));
    const c = cf.career;
    list.push({
      name: c.name,
      primarySkills: c.primarySkills,
      majorSkills: c.majorSkills,
      minorSkills: c.minorSkills,
      advancementMultiplier: c.advancementMultiplier,
      abilityFlagsAndSpellPointsBitfield: c.abilityFlagsAndSpellPointsBitfield,
      hitPointsPerLevel: c.hitPointsPerLevel,
    });
  }
  return list;
}

const STAT_MAP = (lo, hi, p = 0.5) => {
  const m = {};
  for (const k of STAT_KEYS_ORDER) if (chance(p)) m[k] = int(lo, hi);
  return m;
};
const SKILL_MAP = (lo, hi, p = 0.15) => {
  const m = {};
  for (let i = 0; i < 35; i++) if (chance(p)) m[i] = int(lo, hi);
  return m;
};
const KINDS = ['invisNormal', 'invisTrue', 'chameleonNormal', 'chameleonTrue', 'shadeNormal', 'shadeTrue', 'freeAction', 'jumping', 'climbing', 'paralyze', 'waterWalking', 'waterWalkingSilent', 'levitate', 'slowfall'];

function genEffect() {
  const roll = int(0, 11);
  const base = { type: int(0, 46), subType: pick([0, 1, 2, 255, 256 + 3]), roundsRemaining: int(0, 60) };
  if (chance(0.2)) base.ended = true;
  if (chance(0.15)) base.served = true;
  switch (roll) {
    case 0:
    case 1:
      return { ...base, kind: 'fortifyAttribute', stat: pick(STAT_KEYS_ORDER), magnitude: int(1, 60) };
    case 2:
      return { ...base, kind: pick(['drainAttribute', 'transferAttribute']), stat: pick(STAT_KEYS_ORDER), magnitude: int(1, 40) };
    case 3:
      return { ...base, kind: pick(['disease', 'poison']), statMods: STAT_MAP(-40, 20), state: pick(['waiting', 'active']) };
    case 4:
      return { ...base, kind: 'racialOverride', statMods: STAT_MAP(-30, 30), skillMods: SKILL_MAP(0, 30, 0.2) };
    case 5:
      return { ...base, kind: 'artifact', statMods: STAT_MAP(0, 40, 0.3), statMaxMods: STAT_MAP(0, 50, 0.3) };
    case 6:
      return { ...base, kind: 'survival', statMods: STAT_MAP(-30, 0) };
    case 7:
      return { ...base, kind: pick(KINDS), statMaxMods: chance(0.3) ? STAT_MAP(0, 20, 0.3) : undefined };
    default:
      return { ...base, kind: pick(KINDS) };
  }
}

const uid = () => [...Array(16)].map(() => pick('0123456789abcdef')).join('');
function genItem() {
  const it = {};
  const u = int(0, 9);
  it.uid = u < 7 ? uid() : u === 7 ? 'not-a-uid' : u === 8 ? 12345 : undefined;
  const s = int(0, 9);
  it.equipSlot = s < 6 ? int(0, 26) : s === 6 ? 63 : s === 7 ? 64 : s === 8 ? -1 : chance(0.5) ? null : 2.5;
  if (chance(0.3)) it.name = 'thing';
  return it;
}

function genCharacter(career) {
  const e = {};
  e.isPlayer = !chance(0.1);
  e.stats = {};
  for (const k of STAT_KEYS_ORDER) {
    const r = int(0, 19);
    if (r === 0) continue; // a stat never recorded
    e.stats[k] = r === 1 ? null : r === 2 ? 0 : r === 3 ? 100 : int(1, 100);
  }
  const sk = int(0, 19);
  if (sk === 0) e.skills = int(0, 120); // a foe's flat number
  else if (sk === 1) e.skills = undefined;
  else {
    e.skills = [...Array(35)].map(() => {
      const r = int(0, 9);
      return r < 6 ? int(0, 100) : r < 9 ? int(90, 200) : int(95, 100);
    });
    if (chance(0.05)) e.skills[int(0, 34)] = null;
    if (chance(0.03)) e.skills.length = 30;
  }
  if (chance(0.1)) e.skillOverrides = SKILL_MAP(0, 120, 0.1);
  e.career = chance(0.04) ? undefined : career;
  e.level = chance(0.04) ? undefined : int(1, 50);
  e._online = chance(0.5);
  if (chance(0.5)) e.masterSkills = chance(0.5);
  if (e.career && chance(0.6)) {
    const all = [...e.career.primarySkills, ...e.career.majorSkills, ...e.career.minorSkills];
    e.masteredSkills = shuffled(all).slice(0, int(0, 6));
    if (chance(0.1)) e.masteredSkills.push(int(0, 34));
  }
  if (chance(0.25)) {
    e._mentor = {
      skillFactor: int(20, 100) / 100,
      skillCeiling: int(30, 200),
      statCut: STAT_MAP(1, 20, 0.4),
      worldLevel: int(1, 40),
      level: int(1, 40),
      powerScale: int(30, 100) / 100,
      gearScale: int(30, 110) / 100,
      damageTakenMult: int(50, 150) / 100,
    };
  }
  if (chance(0.3)) e._pupil = true;
  e.activeEffects = chance(0.1) ? undefined : [...Array(int(0, 7))].map(genEffect);
  if (chance(0.5)) {
    e._mods = { stats: STAT_MAP(-10, 20, 0.3), statMax: STAT_MAP(0, 20, 0.2), skills: SKILL_MAP(-5, 15) };
    if (chance(0.5)) e._mods.weightMult = int(0, 50) / 100;
    if (chance(0.5)) e._mods.magicka = pick([int(0, 80), -5, 12.7]);
  }
  if (chance(0.5)) {
    e._enchantMods = { skillMods: SKILL_MAP(0, 15) };
    if (chance(0.5)) e._enchantMods.improvedAthleticism = chance(0.5);
    if (chance(0.5)) e._enchantMods.weightAllowanceMult = pick([0, 0.5, 1, 0.25]);
    if (chance(0.3)) e._enchantMods.increasedArmorMod = int(0, 10);
  }
  e.chargenDone = !chance(0.05);
  e.skillUses = [...Array(35)].map(() => (chance(0.4) ? 0 : int(0, chance(0.1) ? 30000 : 900)));
  if (chance(0.3)) e.skillProgress = [...Array(35)].map(() => (chance(0.5) ? 0 : int(0, 99) / 100));
  e.reflexes = int(0, 4);
  e.lastSkillCheckTime = int(0, 5000);
  if (Array.isArray(e.skills) && e.skills.length === 35 && e.career && !e.skills.includes(null)) {
    const sum = skills.levelUpSkillSum({ ...e });
    e.startingLevelUpSkillSum = chance(0.1) ? int(100, 200) : sum - int(0, 400);
    e.currentLevelUpSkillSum = chance(0.3) ? sum : sum - int(-20, 30);
  } else if (chance(0.5)) {
    e.startingLevelUpSkillSum = int(100, 200);
    e.currentLevelUpSkillSum = int(100, 400);
  }
  e.maxHealth = int(1, 900);
  if (chance(0.2)) e.maxHealthLimiter = int(0, 400);
  if (chance(0.3)) e.renownHp = pick([int(0, 150), 7.9, -3]);
  if (chance(0.2)) e.spireHp = int(0, 60);
  e.maxMagicka = int(0, 400);
  if (chance(0.3)) e.maxMagickaModifier = int(-50, 50);
  if (chance(0.3)) e.renownMp = int(0, 100);
  e.health = int(0, 900);
  e.magicka = chance(0.1) ? undefined : int(0, 400);
  e.fatigue = int(0, 13000);
  e.characterId = `c${int(0, 1e9).toString(36)}`;
  if (chance(0.7)) e.skillsRecentlyRaised = [int(0, 0xffffffff), int(0, 7)];
  if (chance(0.05)) e.staffBoss = true;
  if (chance(0.05)) e.staffPilot = true;
  if (chance(0.3)) e.readyToLevelUp = chance(0.5);
  if (chance(0.2)) e.pendingLevel = int(1, 50);
  e.items = [...Array(int(0, 8))].map(genItem);
  if (chance(0.5)) e.layer = { level: pick([null, 1, int(2, 60)]), extra: chance(0.5) ? { hp: int(0, 50), mp: int(0, 50), end: int(-5, 10) } : null };
  return JSON.parse(JSON.stringify(e)); // as a save carries it: no undefined fields
}

/** Every derived number for one character. */
function derive(e) {
  const o = {};
  o.liveStat = STAT_KEYS_ORDER.map((k) => n(liveStat(clone(e), k)));
  o.maxFatigue = n(maxFatigue(e));
  o.clampFatigue = [-5, 0, 3000, 99999].map((v) => n(clampFatigue(e, v)));
  o.maxBreath = n(maxBreath(e));
  o.permanentSkill = [...Array(35).keys()].map((i) => n(skills.permanentSkillValue(e, i)));
  o.skillValue = [...Array(35).keys()].map((i) => n(skills.skillValue(e, i)));
  o.skillMod = [...Array(35).keys()].map((i) => n(skills.skillModOf(e, i)));
  o.displaySkill = [...Array(35).keys()].map((i) => n(skills.displaySkillValue(e, i)));
  o.realSkill = [...Array(35).keys()].map((i) => n(skills.realSkillValue(e, i)));
  o.skillText = [...Array(35).keys()].map((i) => skills.skillValueText(e, i));
  o.jump = n(skills.jumpSpeedMultiplier(e));
  try {
    o.levelUpSkillSum = n(skills.levelUpSkillSum(e));
  } catch {
    o.levelUpSkillSum = 'throw';
  }
  {
    const c = clone(e);
    o.recent = [...Array(35).keys()].map((i) => skills.getSkillRecentlyIncreased(c, i));
    skills.setSkillRecentlyIncreased(c, 31);
    skills.setSkillRecentlyIncreased(c, 34);
    o.recentAfterSet = [...c.skillsRecentlyRaised];
  }
  // the derived stats on live attributes
  const ls = (k) => liveStat(e, k);
  o.formulas = ns([
    formulas.damageModifier(ls('strength')),
    formulas.maxEncumbrance(ls('strength')),
    formulas.entityMaxEncumbrance(e),
    formulas.magicResist(ls('willpower')),
    formulas.toHitModifier(ls('agility')),
    formulas.hitPointsModifier(ls('endurance')),
    formulas.healingRateModifier(ls('endurance')),
    formulas.spellPointsFor(ls('intelligence'), spellPointMultiplier(e.career?.abilityFlagsAndSpellPointsBitfield ?? 0x1000)),
  ]);
  {
    const c = clone(e);
    defineLiveMaxHealth(c);
    defineLiveMaxMagicka(c);
    o.maxHealth = n(c.maxHealth);
    o.maxMagicka = n(c.maxMagicka);
    o.rawMaxHealth = n(c.rawMaxHealth);
    const f = clone(e);
    defineLiveMaxHealth(f);
    defineLiveMaxMagicka(f);
    fillVitalSigns(f);
    o.filled = ns([f.health, f.fatigue, f.magicka]);
    if (e.layer) {
      setOnlineLayerExtra(c, e.layer.extra);
      const b = setRenownLayer(c, e.layer.level);
      o.layer = { hp: n(b.hp), mp: n(b.mp), renownHp: n(c.renownHp), renownMp: n(c.renownMp), evenHp: n(c.evenHp), health: n(c.health), magicka: n(c.magicka), maxHealth: n(c.maxHealth), maxMagicka: n(c.maxMagicka) };
    }
    if (e.career && e.career.hitPointsPerLevel != null) {
      const p = act.levelHealthPreview(c, [0, 0, 0, 0, 3, 0, 0, 0]);
      o.preview = [p.level, p.maxHealth, p.gain].map(n);
    }
  }
  o.mentor = ns([
    mentor.effectiveLevel(e),
    mentor.castingLevel(e),
    mentor.mentorPowerScale(e),
    mentor.mentorGearScale(e),
    mentor.mentorDamageTakenMult(e),
    mentor.mentorArmorValue(e, 40),
    mentor.mentorArmorValue(e, 100),
    mentor.mentorScaled(e, 37),
  ]);
  o.mentoredSkill = [0, 25, 30, 31, 55, 100, 150, 200].map((v) => n(mentor.mentoredSkill(e, v)));
  o.master = {
    active: master.masterSkillsActive(e),
    group: [...Array(35).keys()].map((i) => master.careerGroupOf(e, i)),
    slots: ['primary', 'major', 'minor'].map((g) => {
      const s = master.masterySlots(e, g);
      return [s.used, s.max, s.left];
    }),
    masterable: master.masterableCount(e, [19, 20, 22, 28, 29, 30, 31, 32, 33, 34]),
    canPass: [...Array(35).keys()].map((i) => master.skillCanPassCap(e, i)),
    refusal: [...Array(35).keys()].map((i) => master.masteryRefusal(e, i)),
    capped: [...Array(35).keys()].map((i) => n(master.masterCappedSkill(e, Array.isArray(e.skills) ? (e.skills[i] ?? 0) : 150, i))),
    cappedAny: n(master.masterCappedSkill(e, 150)),
  };
  // advancement
  if (e.career && Array.isArray(e.skills)) {
    o.priceLevel = n(adv.raisePriceLevel(e));
    o.progress = [...Array(35).keys()].map((i) => {
      try {
        const p = adv.skillAdvanceProgress(e, i, { now: 4000 });
        return [n(p.have), n(p.need), p.ready, p.held, n(p.wait)];
      } catch {
        return 'throw';
      }
    });
    o.wait = [null, 0, 4000, 5361].map((t) => n(adv.skillCheckWait(e, t)));
    try {
      o.ready = adv.skillsReadyToImprove(e);
      o.readyCount = [null, 4000, 9000].map((t) => adv.countReadyToImprove(e, { now: t }));
    } catch {
      o.ready = 'throw';
    }
    o.alreadyMastered = adv.alreadyMasteredASkill(e);
    o.earned = n(adv.earnedLevel(e));
    {
      const c = clone(e);
      const up = adv.checkForLevelUp(c);
      o.check = [up, c.readyToLevelUp ?? null, n(c.pendingLevel ?? null)];
    }
    {
      const c = clone(e);
      let leveled = false;
      const at = e.lastSkillCheckTime + int(0, 720);
      try {
        const raised = adv.raiseSkills(c, at, undefined, () => {
          leveled = true;
        });
        o.raise = {
          raised,
          leveled,
          skills: ns(c.skills),
          skillUses: ns(c.skillUses),
          skillProgress: c.skillProgress ? ns(c.skillProgress) : null,
          recent: c.skillsRecentlyRaised ? [...c.skillsRecentlyRaised] : null,
          current: n(c.currentLevelUpSkillSum ?? null),
          ready: c.readyToLevelUp ?? null,
          pending: n(c.pendingLevel ?? null),
          last: n(c.lastSkillCheckTime),
          at,
        };
      } catch {
        o.raise = 'throw';
      }
    }
  }
  o.level = {
    atCap: atLevelCap(e),
    evenFloor: n(even.evenHpFloor(e, e.stats?.endurance ?? NaN)),
    evenOf: n(even.evenHpOf(e, e.stats?.endurance ?? NaN)),
    held: n(climb.heldSum(e) ?? null),
    sumsFinite: climb.sumsFinite(e),
    birthOk: climb.birthSkillOk(e),
    birthOkLegacy: climb.birthSkillOk(e, { legacy: true }),
  };
  if (e.career && Array.isArray(e.skills)) {
    try {
      const p = climb.onlineLevelRawPoints(e);
      o.level.rawPoints = [n(p.now), n(p.max)];
    } catch {
      o.level.rawPoints = 'throw';
    }
    o.level.owed = act.levelOwed(e);
    o.level.refusal = [null, { to: (e.level ?? 1) + 1, s: [5, 0, 0, 0, 0, 0, 0, 0] }, { to: (e.level ?? 1) + 1, s: [1, 1, 1, 1, 1, 0, 0, 0] }, { to: 3, s: [0, 0, 0, 0, 0, 0, 0, 0] }].map((a) => act.levelUpRefusal(e, a));
    o.level.healthGain = e.career.hitPointsPerLevel != null ? n(act.levelHealthGain(e)) : null;
    {
      const c = clone(e);
      defineLiveMaxHealth(c);
      defineLiveMaxMagicka(c);
      const a = { to: (c.level ?? 1) + 1, s: spread.lowestSpread(c.stats, 5) };
      try {
        const r = act.levelUpAct(c, a);
        o.level.act = { ok: r.ok, text: r.text, level: n(c.level ?? null), maxHealth: n(c.maxHealth), health: n(c.health), stats: STAT_KEYS_ORDER.map((k) => n(c.stats?.[k] ?? null)), ready: c.readyToLevelUp ?? null, pending: n(c.pendingLevel ?? null), current: n(c.currentLevelUpSkillSum ?? null), spread: a.s };
      } catch {
        o.level.act = 'throw';
      }
    }
  }
  {
    const c = clone(e);
    o.level.released = releaseCapLatch(c);
  }
  o.spread = {
    allMax: spread.allStatsMax(e.stats),
    lowest: [0, 1, 5, 30].map((p) => spread.lowestSpread(e.stats, p)),
    refusal: [[1, 1, 1, 1, 1, 0, 0, 0], [5, 0, 0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0, 0], [6, 0, 0, 0, 0, 0, 0, 0], [1, -1, 0, 0, 0, 0, 0, 5], [1, 1], null, [0.5, 0, 0, 0, 0, 0, 0, 4.5], [30, 0, 0, 0, 0, 0, 0, 0]].map((s) => spread.spreadRefusal(e.stats, s, 5)),
  };
  // effects as shown
  o.fx = {
    has: KINDS.map((k) => fx.hasActiveEffect(e, k)),
    invisible: fx.isInvisible(e),
    blending: fx.isBlending(e),
    shade: fx.isAShade(e),
    concealed: fx.isMagicallyConcealed(e),
    bits: fx.concealBits(e),
    paralyzed: fx.entityIsParalyzed(e),
    immune: fx.isImmuneToParalysis(e),
    waterWalking: fx.isEntityWaterWalking(e),
    enhancedJumping: skills.isEnhancedJumping(e),
  };
  {
    const s = slice.sheetSliceOf(e);
    o.slice = s;
  }
  {
    const c = clone(e);
    if (Array.isArray(c.skills) && c.skills.length === 35) {
      const tpl = pick([null, 0, 3, 7, 12, 17, 120, 999]);
      c.equip = { slots: [] };
      if (tpl != null) c.equip.slots[EQUIP_SLOTS.RightHand] = { group: 'Weapons', templateIndex: tpl, material: pick([0, 3, 9, 12, -2, 4.6]) };
      o.gs = { hand: tpl == null ? null : [tpl, c.equip.slots[EQUIP_SLOTS.RightHand].material, weaponSkillUsed(tpl) ?? null], sheet: gsSheetOf(c) };
    }
  }
  return o;
}

function cases(careers, count) {
  const list = [];
  for (let i = 0; i < count; i++) {
    const e = genCharacter(clone(careers[i % careers.length]));
    list.push({ entity: e, out: derive(e) });
  }
  return list;
}

// the drain's own clamp
function drainCases() {
  const list = [];
  for (let i = 0; i < 200; i++) {
    const stats = STAT_MAP(0, 100, 0.8);
    const entry = { stat: pick(STAT_KEYS_ORDER), magnitude: int(0, 30) };
    const amount = int(0, 60);
    const before = entry.magnitude;
    increaseDrainMagnitude({ stats }, entry, amount);
    list.push({ stats, stat: entry.stat, magnitude: before, amount, after: n(entry.magnitude) });
  }
  return list;
}

const synthetic = [...Array(24)].map(syntheticCareer);
writeFileSync(join(out, 'characters.json'), JSON.stringify(cases(synthetic, 260)));
const real = arena2Careers();
if (real.length) writeFileSync(join(out, 'characters-arena2.json'), JSON.stringify(cases(real, 180)));

// tables and pure functions
const tables = {
  statKeys: STAT_KEYS_ORDER,
  skillKeys: [...skills.SKILL_KEYS],
  skillNames: [...Array(35).keys()].map((i) => skills.SKILL_NAMES[i]),
  magicSkills: [...skills.MAGIC_SKILLS],
  weaponSkill: skills.WEAPON_SKILL,
  advancementMultiplier: [...adv.SKILL_ADVANCEMENT_MULTIPLIER],
  effectiveSkill: [...Array(231).keys()].map((v) => n(softcap.effectiveSkill(v - 10))),
  effectiveSkillMax: softcap.EFFECTIVE_SKILL_MAX,
  costMult: [...Array(231).keys()].map((v) => n(softcap.softcapCostMultiplier(v - 10))),
  milestoneAt: [...Array(231).keys()].map((v) => softcap.milestoneAt(v - 10)?.title ?? null),
  milestoneBonus: [...Array(231).keys()].map((v) => softcap.milestoneBonus(v - 10)),
  clampSkill: [-5, 0, 50, 250, NaN, Infinity].map((v) => n(softcap.clampSkill(v))),
  climbSpeed: [0, 99, 100, 101, 120, 140, 150, NaN].map((v) => n(softcap.overcapClimbSpeed(v))),
  category: [...Array(35).keys()].map((i) => softcap.skillCategory(i)),
  uses: [],
  pow: [...Array(126).keys()].map((l) => n(Math.pow(1.04, l - 5))),
  powRandom: [],
  playerLevel: [],
  onlineLevel: [],
  spellMult: [...Array(65536 / 256).keys()].map((h) => n(spellPointMultiplier(h * 256))),
  hpLevel1: [0, 8, 30].map((h) => rollMaxHealthLevel1({ hitPointsPerLevel: h })),
  averageLevelHp: [],
  keepFraction: [],
  races: RACE_TEMPLATES.map((r) => ({ ...r })),
  buffKinds: [],
  expectedSkillAt: [0, 1, 5, 45].map((l) => mentor.expectedSkillAt(l)),
  rolledStart: [climb.ROLLED_START_MIN, climb.ROLLED_START_AVERAGE, climb.ROLLED_START_MAX, climb.LEGACY_START_MAX, climb.LEVEL_SUM_TOP, n(climb.RAW_PER_POINT_PAST)],
  rolls: [],
  dfRandom: [],
  hpPerLevel: [],
};
for (const v of [0, 1, 5, 40, 99, 100, 101, 140, 199, 200])
  for (const m of [1, 2, 12, 50])
    for (const c of [0.5, 1.25, 3])
      for (const l of [1, 7, 20, 45, 60]) tables.uses.push([v, m, c, l, n(adv.skillUsesForAdvancement(v, m, c, l)), n(adv.softcapUsesForAdvancement(v, m, c, l))]);
{
  const xs = () => pick([R() * 3, -R() * 3, 1 + (R() - 0.5) * 1e-6, R() * 1e-310, 1e300 * R(), -int(1, 9), int(0, 20), 1.04, 0, -0, 1, -1, Infinity, -Infinity, NaN]);
  const ys = () => pick([int(-60, 60), R() * 100 - 50, 0.5, 2, -1, 1e10 * R(), int(-3, 3) + 0.5, Infinity, -Infinity, NaN, 1100, -1100, 3e9]);
  for (let i = 0; i < 4000; i++) {
    const x = xs(),
      y = ys();
    tables.powRandom.push([n(x), n(y), n(Math.pow(x, y))]);
  }
}
for (let i = 0; i < 400; i++) {
  const s = int(80, 300),
    c = int(60, 900);
  const lvl = int(1, 45);
  tables.playerLevel.push([s, c, adv.calculatePlayerLevel(s, c), lvl, adv.levelUpSkillSumAnchor(c, lvl)]);
  const lp = climb.onlineLevelPoints(s, c);
  tables.onlineLevel.push([s, c, n(climb.onlineLevelFor(s, c)), n(climb.onlineLevelFraction(s, c)), n(lp.now), n(lp.max)]);
}
tables.onlineLevel.push([NaN, 5, n(climb.onlineLevelFor(NaN, 5)), null, null, null].map(n));
for (const h of [0, 1, 7, 8, 15, 30]) for (const end of [0, 9, 10, 55, 100, 120]) tables.averageLevelHp.push([h, end, n(even.averageLevelHp(h, end))]);
for (const [v, f, t] of [[10, 20, 40], [0, 5, 5], [7, 0, 3], [7, 10, 0], [99, 100, 1], [33, 100, 66], [1, 1000, 3], [-2, 4, 8], [5, 5, 9]]) tables.keepFraction.push([v, f, t, n(keepFraction(v, f, t))]);
for (let t = 0; t < 48; t++) for (const s of [0, 1, 2, 255, 256 + 255, 3]) tables.buffKinds.push([t, s, fx.buffKind({ type: t, subType: s })]);
for (const name of ['lvl:abc:2', 'lvl:undefined:2', '', 'é ünïcode ☃', 'lvl:c1x2y3:46']) {
  const r = seededRolls(name);
  tables.rolls.push([name, [...Array(8)].map(() => n(r()))]);
}
for (const id of ['abc', 'zz9']) {
  for (const h of [1, 8, 13, 30]) {
    for (const end of [0, 33, 77, 100]) {
      const career = { hitPointsPerLevel: h };
      const e = { characterId: id, level: int(1, 40), career, stats: { endurance: end } };
      tables.hpPerLevel.push([id, e.level, h, end, act.levelHealthGain(e), hitPointsPerLevelUp(career, end, seededRolls('x'))]);
    }
  }
}
// DFRandom: per seed, a bump, raw draws, both range forms and a new ruler's draws, in one stream
for (const seed of [0, 1, -1, 12345, 2 ** 31, 0xdeadbeef, -987654321]) {
  dfr.srand(seed);
  dfr.bumpSeed(3547);
  const raw = [...Array(12)].map(() => dfr.rand());
  const ranges = [[0, 50], [5, 5], [-3, 9], [7, 6]].map(([a, b]) => [n(dfr.randomRangeInclusive(a, b)), n(dfr.randomRange(a, b))]);
  const dict = new Map([[7, { id: 7 }]]);
  setNewRulerData(dict, 7);
  tables.dfRandom.push([seed, raw, ranges, dict.get(7).rulerPowerBonus, dict.get(7).rulerNameSeed, dfr.getSeed()]);
}
writeFileSync(join(out, 'tables.json'), JSON.stringify(tables));

// the sheet frame's checks, on frames good and bad
const frames = [];
for (let i = 0; i < 300; i++) {
  const worn = [...Array(int(0, 6))].map(() => [chance(0.9) ? uid() : 'x', chance(0.9) ? int(0, 63) : pick([64, -1, 1.5])]);
  if (chance(0.15) && worn.length) worn.push([worn[0][0], int(0, 63)]);
  if (chance(0.15) && worn.length) worn.push([uid(), worn[0][1]]);
  if (chance(0.05)) worn.push(['a', 1, 2]);
  const m = { q: chance(0.9) ? int(0, 1e6) : pick([-1, 1.5, '3']), n: chance(0.9) ? int(0, 1e6) : pick([-1, null]), worn: chance(0.95) ? worn : 'nope', fx: chance(0.95) ? [...Array(int(0, 4))].map(genEffect).map((x) => JSON.parse(JSON.stringify(x))) : [1, 2] };
  if (chance(0.03)) m.fx = [...Array(97)].map(() => ({}));
  if (chance(0.03)) m.fx = [{ big: 'x'.repeat(33000) }];
  const save = { items: [...Array(int(0, 6))].map(genItem).map((x) => JSON.parse(JSON.stringify(x))), activeEffects: chance(0.5) ? m.fx : undefined };
  for (const [u] of Array.isArray(worn) ? worn.slice(0, 2) : []) if (chance(0.5)) save.items.push({ uid: u, equipSlot: int(0, 5) });
  const before = JSON.parse(JSON.stringify(save));
  const ok = slice.sheetFrameOk(m);
  const pairsOk = slice.wornPairsOk(m.worn);
  const listOk = slice.wornListOk(m.worn);
  let applied = null;
  if (pairsOk && Array.isArray(m.fx)) {
    const s = JSON.parse(JSON.stringify(save));
    const moved = slice.sheetApplied(s, { worn: m.worn, fx: m.fx });
    applied = { moved, save: s };
  }
  frames.push({ frame: m, ok, pairsOk, listOk, save: before, applied });
}
writeFileSync(join(out, 'frames.json'), JSON.stringify(frames));

// the game server's reading of a hello's sheet claim
const claims = [];
for (let i = 0; i < 200; i++) {
  const c = {};
  if (chance(0.9)) c.sk = [...Array(chance(0.9) ? 4 : int(0, 6))].map(() => (chance(0.95) ? int(0, 200) : pick([201, -1, 2.5, '7'])));
  if (chance(0.9)) c.st = [...Array(chance(0.9) ? 3 : 2)].map(() => (chance(0.95) ? int(0, 100) : pick([101, -1, 0.5])));
  if (chance(0.5)) c.w = chance(0.9) ? [int(0, 65535), int(0, 9)] : pick([[1], [70000, 1], [1, 10], 'w', null]);
  claims.push({ raw: chance(0.97) ? c : pick([null, 5, 'x']), read: readGsSheet(chance(0.97) ? c : null) });
}
for (const cl of claims) cl.read = readGsSheet(cl.raw);
writeFileSync(join(out, 'claims.json'), JSON.stringify(claims));

// reputation: a made-up faction tree (FACTION.TXT is the assets thread's), and changes run through it
{
  const ids = [42, 108, 450, 844, 63, 851, 804, 807, 240, 846, ...[...Array(30)].map((_, i) => 1000 + i)];
  const dict = new Map();
  for (const id of ids) {
    dict.set(id, {
      id,
      rep: int(-100, 100),
      power: int(1, 100),
      flags: int(0, 3),
      parent: chance(0.5) ? pick(ids) : 0,
      type: int(0, 15),
      ggroup: chance(0.1) ? 9 : int(0, 20),
      ally1: chance(0.5) ? pick(ids) : 0,
      ally2: chance(0.3) ? pick(ids) : 0,
      ally3: 0,
      enemy1: chance(0.5) ? pick(ids) : 0,
      enemy2: chance(0.3) ? pick(ids) : 0,
      enemy3: chance(0.1) ? pick(ids) : 0,
      children: null,
    });
  }
  // a tree, never a loop: a parent is a lower id in the list
  ids.forEach((id, i) => {
    const f = dict.get(id);
    f.parent = i > 0 && chance(0.6) ? ids[int(0, i - 1)] : 0;
  });
  for (const f of dict.values()) if (dict.has(f.parent)) (dict.get(f.parent).children ??= []).push(f.id);
  const start = [...dict.values()].map((f) => ({ ...f, children: f.children ? [...f.children] : null }));
  const store = { dict };
  const ops = [];
  for (let i = 0; i < 300; i++) {
    const op = [pick(['change', 'changeProp', 'set', 'power', 'flag']), chance(0.95) ? pick(ids) : 7, int(-40, 40)];
    if (op[0] === 'change') rep.changeReputation(store, op[1], op[2]);
    else if (op[0] === 'changeProp') rep.changeReputation(store, op[1], op[2], true);
    else if (op[0] === 'set') rep.setReputation(store, op[1], op[2] * 4);
    else if (op[0] === 'power') rep.changePower(store, op[1], op[2] * 3);
    else rep.setFlag(store, op[1], Math.abs(op[2]) & 7);
    ops.push([...op, ids.map((id) => rep.getReputation(store, id)), ids.map((id) => dict.get(id).power), ids.map((id) => dict.get(id).flags), rep.getFlag(store, op[1], 2)]);
  }
  writeFileSync(join(out, 'factions.json'), JSON.stringify({ start, ops }));
}

// the classic character record: made-up bytes (no save file of the game's is read here)
{
  const recs = [];
  for (let i = 0; i < 40; i++) {
    const len = chance(0.9) ? 0x230 + 74 : int(0x100, 0x22f);
    const bytes = new Uint8Array(len);
    for (let j = 0; j < len; j++) bytes[j] = int(0, 255);
    if (chance(0.5)) for (let j = int(0, 31); j < 32; j++) bytes[j] = 0;
    let d;
    try {
      d = parseCharacterRecordData(bytes);
      delete d.career;
    } catch {
      d = 'throw';
    }
    recs.push({ hex: Buffer.from(bytes).toString('hex'), parsed: d });
  }
  writeFileSync(join(out, 'records.json'), JSON.stringify(recs));
}

writeFileSync(join(out, 'drain.json'), JSON.stringify(drainCases()));
