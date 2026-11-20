// The character sheet rules (crates/dfo-sheet): many generated characters run through the real JS, every derived
// number written down for the Rust tests to match bit for bit. Numbers that JSON cannot carry (NaN, the infinities,
// -0) are written as strings. characters-arena2.json uses the game's own CLASS*.CFG careers, so it stays out of git.
import { mkdirSync, writeFileSync, readFileSync, existsSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

import { liveStat, maxFatigue, clampFatigue, maxBreath, fillVitalSigns, increaseDrainMagnitude, killIfAnyLiveStatZero, STAT_KEYS_ORDER } from '../../src/systems/statMods.js';
import { pcaaoDamageModifier } from '../../src/combat/pcaao.js';
import { maxRoundsRemaining } from '../../src/ui/hud/hudActiveSpells.js';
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
import { statUp, statDown } from '../../src/systems/statSpread.js';
import * as formulas from '../../src/combat/formulas.js';
import { spellPointMultiplier, hitPointsPerLevelUp, defineLiveMaxHealth, defineLiveMaxMagicka, rollMaxHealthLevel1 } from '../../src/systems/chargen.js';
import { setRenownLayer, setOnlineLayerExtra, keepFraction, refreshOnlineLayer } from '../../src/systems/renownLayer.js';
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
  if (chance(0.15)) e.oghmaLevelUp = true;
  e.items = [...Array(int(0, 8))].map(genItem);
  if (chance(0.5)) e.layer = { level: pick([null, 1, int(2, 60)]), extra: chance(0.5) ? { hp: int(0, 50), mp: int(0, 50), end: int(-5, 10) } : null, keep: chance(0.5) };
  return JSON.parse(JSON.stringify(e)); // as a save carries it: no undefined fields
}

/** `f()`, or 'throw' where the JS throws (a save the JS cannot read there; the Rust answer is not compared). */
const T = (f) => {
  try {
    return f();
  } catch {
    return 'throw';
  }
};
/** A JS value as `n(x ?? null)` writes it. */
const nv = (x) => n(x ?? null);
/** The two raised words read by index, as the rules read them (an object or a primitive alike). */
const words = (c) => [0, 1].map((i) => nv(c.skillsRecentlyRaised?.[i]));
/** `Number(x)`: a rule the port answers as a number (a raw value a rule passes through reads as JS reads it). */
const nn = (x) => n(Number(x));
const nns = (list) => list.map(nn);

/** Every derived number for one character. */
function derive(e) {
  const o = {};
  const ids = [...Array(35).keys()];
  o.liveStat = T(() => STAT_KEYS_ORDER.map((k) => nn(liveStat(clone(e), k))));
  o.liveSkip = T(() => ['survival', 'racialOverride', 'disease', 'fortifyAttribute'].map((kind) => STAT_KEYS_ORDER.map((k) => nn(liveStat(e, k, kind)))));
  o.anyZero = T(() => killIfAnyLiveStatZero(clone(e), null, 1));
  o.maxFatigue = T(() => nn(maxFatigue(e)));
  o.clampFatigue = T(() => [-5, 0, 3000, 99999].map((v) => nn(clampFatigue(e, v))));
  o.maxBreath = T(() => nn(maxBreath(e)));
  o.permanentSkill = T(() => ids.map((i) => nn(skills.permanentSkillValue(e, i))));
  o.skillValue = T(() => ids.map((i) => nn(skills.skillValue(e, i))));
  o.skillMod = T(() => ids.map((i) => nn(skills.skillModOf(e, i))));
  o.displaySkill = T(() => ids.map((i) => nn(skills.displaySkillValue(e, i))));
  o.realSkill = T(() => ids.map((i) => nn(skills.realSkillValue(e, i))));
  o.skillText = T(() => ids.map((i) => skills.skillValueText(e, i)));
  o.jump = T(() => nn(skills.jumpSpeedMultiplier(e)));
  o.levelUpSkillSum = T(() => nn(skills.levelUpSkillSum(e)));
  o.recent = T(() => {
    const c = clone(e);
    const got = ids.map((i) => skills.getSkillRecentlyIncreased(c, i));
    skills.setSkillRecentlyIncreased(c, 31);
    skills.setSkillRecentlyIncreased(c, 34);
    const afterSet = words(c);
    skills.resetSkillsRecentlyRaised(c);
    return { got, afterSet, afterReset: words(c), readAfterReset: skills.getSkillRecentlyIncreased(c, 31) };
  });
  // the derived stats on live attributes
  const ls = (k) => liveStat(e, k);
  o.formulas = T(() =>
    nns([
      formulas.damageModifier(ls('strength')),
      formulas.maxEncumbrance(ls('strength')),
      formulas.entityMaxEncumbrance(e),
      formulas.magicResist(ls('willpower')),
      formulas.toHitModifier(ls('agility')),
      formulas.hitPointsModifier(ls('endurance')),
      formulas.healingRateModifier(ls('endurance')),
      formulas.spellPointsFor(ls('intelligence'), spellPointMultiplier(e.career?.abilityFlagsAndSpellPointsBitfield ?? 0x1000)),
      pcaaoDamageModifier(ls('strength')),
    ]),
  );
  o.vitals = T(() => {
    const c = clone(e);
    defineLiveMaxHealth(c);
    defineLiveMaxMagicka(c);
    const v = { maxHealth: nn(c.maxHealth), maxMagicka: nn(c.maxMagicka), rawMaxHealth: nn(c.rawMaxHealth) };
    v.filled = T(() => {
      const f = clone(e);
      defineLiveMaxHealth(f);
      defineLiveMaxMagicka(f);
      fillVitalSigns(f);
      return nns([f.health, f.fatigue, f.magicka]);
    });
    if (e.layer) {
      v.layer = T(() => {
        setOnlineLayerExtra(c, e.layer.extra);
        const b = setRenownLayer(c, e.layer.level);
        const l = { hp: n(b.hp), mp: n(b.mp), renownHp: nv(c.renownHp), renownMp: nv(c.renownMp), evenHp: nv(c.evenHp), health: nv(c.health), magicka: nv(c.magicka), maxHealth: n(c.maxHealth), maxMagicka: n(c.maxMagicka) };
        // a level-up moved the stored maximum: the layer read again, current health kept or not
        const r = clone(e);
        defineLiveMaxHealth(r);
        defineLiveMaxMagicka(r);
        setOnlineLayerExtra(r, e.layer.extra);
        setRenownLayer(r, e.layer.level);
        r.maxHealth = Number(r.rawMaxHealth) + 7;
        refreshOnlineLayer(r, { keepHealth: e.layer.keep });
        l.refresh = [nv(r.health), n(r.maxHealth), nv(r.renownHp), nv(r.evenHp)];
        return l;
      });
    }
    if (e.career && e.career.hitPointsPerLevel != null) {
      v.preview = T(() => {
        const p = act.levelHealthPreview(c, [0, 0, 0, 0, 3, 0, 0, 0]);
        return [p.level, p.maxHealth, p.gain].map(nn);
      });
    }
    return v;
  });
  o.mentor = T(() =>
    ns([
      mentor.effectiveLevel(e),
      mentor.castingLevel(e),
      mentor.mentorPowerScale(e),
      mentor.mentorGearScale(e),
      mentor.mentorDamageTakenMult(e),
      mentor.mentorArmorValue(e, 40),
      mentor.mentorArmorValue(e, 100),
      mentor.mentorScaled(e, 37),
    ].map(Number)),
  );
  o.mentoredSkill = T(() => [0, 25, 30, 31, 55, 100, 150, 200].map((v) => nn(mentor.mentoredSkill(e, v))));
  o.master = {
    active: T(() => master.masterSkillsActive(e)),
    group: T(() => ids.map((i) => master.careerGroupOf(e, i))),
    slots: T(() =>
      ['primary', 'major', 'minor'].map((g) => {
        const s = master.masterySlots(e, g);
        return [s.used, s.max, s.left];
      }),
    ),
    masterable: T(() => master.masterableCount(e, [19, 20, 22, 28, 29, 30, 31, 32, 33, 34])),
    canPass: T(() => ids.map((i) => master.skillCanPassCap(e, i))),
    refusal: T(() => ids.map((i) => master.masteryRefusal(e, i))),
    capped: T(() => ids.map((i) => n(Number(master.masterCappedSkill(e, Array.isArray(e.skills) ? (e.skills[i] ?? 0) : 150, i))))),
    cappedAny: T(() => nn(master.masterCappedSkill(e, 150))),
  };
  // advancement
  if (e.career && Array.isArray(e.skills)) {
    o.priceLevel = T(() => n(Number(adv.raisePriceLevel(e))));
    o.progress = ids.map((i) =>
      T(() => {
        const p = adv.skillAdvanceProgress(e, i, { now: 4000 });
        return [nn(p.have), nn(p.need), p.ready, p.held, nn(p.wait)];
      }),
    );
    o.wait = T(() => [null, 0, 4000, 5361].map((t) => nn(adv.skillCheckWait(e, t))));
    o.ready = T(() => adv.skillsReadyToImprove(e));
    o.readyCount = T(() => [null, 4000, 9000].map((t) => adv.countReadyToImprove(e, { now: t })));
    o.alreadyMastered = T(() => adv.alreadyMasteredASkill(e));
    o.earned = T(() => nn(adv.earnedLevel(e)));
    o.check = T(() => {
      const c = clone(e);
      const up = adv.checkForLevelUp(c);
      return [up, nv(c.readyToLevelUp), nv(c.pendingLevel)];
    });
    {
      const c = clone(e);
      let leveled = false;
      const at = Number(e.lastSkillCheckTime) + int(0, 720);
      o.raise = T(() => {
        const raised = adv.raiseSkills(c, at, undefined, () => {
          leveled = true;
        });
        return {
          raised,
          leveled,
          skills: c.skills.map(nv),
          skillUses: Array.isArray(c.skillUses) ? c.skillUses.map(nv) : null,
          skillProgress: c.skillProgress == null ? null : [...Array(35).keys()].map((i) => nv(c.skillProgress[i])),
          recent: words(c),
          current: nv(c.currentLevelUpSkillSum),
          ready: nv(c.readyToLevelUp),
          pending: nv(c.pendingLevel),
          last: nv(c.lastSkillCheckTime),
        };
      });
      if (o.raise !== 'throw') o.raise.at = at;
    }
  }
  o.level = {
    atCap: T(() => atLevelCap(e)),
    evenFloor: T(() => nn(even.evenHpFloor(e, e.stats?.endurance ?? NaN))),
    evenOf: T(() => nn(even.evenHpOf(e, e.stats?.endurance ?? NaN))),
    held: T(() => nv(climb.heldSum(e))),
    sumsFinite: T(() => climb.sumsFinite(e)),
    birthOk: T(() => climb.birthSkillOk(e)),
    birthOkLegacy: T(() => climb.birthSkillOk(e, { legacy: true })),
    released: T(() => releaseCapLatch(clone(e))),
  };
  if (e.career && Array.isArray(e.skills)) {
    o.level.rawPoints = T(() => {
      const p = climb.onlineLevelRawPoints(e);
      return [nn(p.now), nn(p.max)];
    });
    o.level.owed = T(() => act.levelOwed(e));
    const next = Number(e.level ?? 1) + 1;
    o.level.next = n(next);
    o.level.refusal = T(() => [null, { to: next, s: [5, 0, 0, 0, 0, 0, 0, 0] }, { to: next, s: [1, 1, 1, 1, 1, 0, 0, 0] }, { to: 3, s: [0, 0, 0, 0, 0, 0, 0, 0] }].map((a) => act.levelUpRefusal(e, a)));
    o.level.healthGain = e.career.hitPointsPerLevel != null ? T(() => nn(act.levelHealthGain(e))) : null;
    const actOf = (c) => ({ level: nv(c.level), maxHealth: n(Number(c.maxHealth)), health: nv(c.health), stats: STAT_KEYS_ORDER.map((k) => nv(c.stats?.[k])), ready: nv(c.readyToLevelUp), pending: nv(c.pendingLevel), current: nv(c.currentLevelUpSkillSum), oghma: !!c.oghmaLevelUp });
    o.level.act = T(() => {
      const c = clone(e);
      defineLiveMaxHealth(c);
      defineLiveMaxMagicka(c);
      const a = { to: Number(c.level ?? 1) + 1, s: spread.lowestSpread(c.stats, 5) };
      const r = act.levelUpAct(c, a);
      return { ok: r.ok, text: r.text, spread: a.s, ...actOf(c) };
    });
    // applyLevelUp on its own, the book's latch as the save holds it
    o.level.apply = T(() => {
      const c = clone(e);
      defineLiveMaxHealth(c);
      defineLiveMaxMagicka(c);
      const s = [1, 0, 0, 0, 2, 0, 0, 1];
      const took = adv.applyLevelUp(c, (stats) => spread.addSpread(stats, s), seededRolls(`apply:${e.characterId}`));
      return { took, ...actOf(c) };
    });
  }
  o.spread = {
    allMax: T(() => spread.allStatsMax(e.stats)),
    lowest: T(() => [0, 1, 5, 30].map((p) => spread.lowestSpread(e.stats, p))),
    refusal: T(() => [[1, 1, 1, 1, 1, 0, 0, 0], [5, 0, 0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0, 0], [6, 0, 0, 0, 0, 0, 0, 0], [1, -1, 0, 0, 0, 0, 0, 5], [1, 1], null, [0.5, 0, 0, 0, 0, 0, 0, 4.5], [30, 0, 0, 0, 0, 0, 0, 0]].map((s) => spread.spreadRefusal(e.stats, s, 5))),
    of: T(() => spread.spreadOf(e.stats, e._mods?.stats).map(nn)),
  };
  // effects as shown
  o.fx = {
    has: T(() => KINDS.map((k) => fx.hasActiveEffect(e, k))),
    invisible: T(() => fx.isInvisible(e)),
    blending: T(() => fx.isBlending(e)),
    shade: T(() => fx.isAShade(e)),
    concealed: T(() => fx.isMagicallyConcealed(e)),
    bits: T(() => fx.concealBits(e)),
    paralyzed: T(() => fx.entityIsParalyzed(e)),
    immune: T(() => fx.isImmuneToParalysis(e)),
    waterWalking: T(() => fx.isEntityWaterWalking(e)),
    enhancedJumping: T(() => skills.isEnhancedJumping(e)),
    buffs: T(() => (Array.isArray(e.activeEffects) ? e.activeEffects : []).map((a) => fx.buffKind(a))),
    rounds: T(() => nn(maxRoundsRemaining({ entries: e.activeEffects }))),
    // activeSpellIcons' `expiring`
    expiring: T(() => maxRoundsRemaining({ entries: e.activeEffects }) < 2),
  };
  o.slice = T(() => slice.sheetSliceOf(e));
  if (Array.isArray(e.skills) && e.skills.length === 35) {
    const c = clone(e);
    const tpl = pick([null, 0, 3, 7, 12, 17, 120, 999]);
    const material = pick([0, 3, 9, 12, -2, 4.6]);
    o.gs = T(() => {
      c.equip = { slots: [] };
      if (tpl != null) c.equip.slots[EQUIP_SLOTS.RightHand] = { group: 'Weapons', templateIndex: tpl, material };
      return { hand: tpl == null ? null : [tpl, material, weaponSkillUsed(tpl) ?? null], sheet: gsSheetOf(c) };
    });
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

// SAVES AS ODD AS A SAVE CAN BE: a JS value of another kind where the rules read a number (null, a boolean, -1,
// 2.5, an int32 word written negative), and a container of another shape (an object for a list, a primitive for
// an object). The JS reads every one of them its own way; the port must read them the same.
const ODD_NUMBERS = [null, undefined, true, false, 0, -1, 2.5, 1e21, 1e-7, -2147483648, 4294967295, 1e300, -0.5, 99, 100, 200];
// strings, arrays and objects where a number was meant: `+` concatenates them in the JS (see the report)
const ODD_TYPES = ['7', 'x', '', ' 12 ', '0x1f', [], [3], [1, 2], {}, { a: 1 }];
const SCALARS = ['level', 'reflexes', 'lastSkillCheckTime', 'startingLevelUpSkillSum', 'currentLevelUpSkillSum', 'maxHealth', 'maxHealthLimiter', 'renownHp', 'spireHp', 'maxMagicka', 'maxMagickaModifier', 'renownMp', 'health', 'magicka', 'fatigue', 'pendingLevel', 'readyToLevelUp', 'characterId', 'isPlayer', '_online', 'masterSkills', '_pupil', 'chargenDone', 'staffBoss', 'staffPilot', 'oghmaLevelUp', 'levelingSystem'];
const CAREER_SCALARS = ['advancementMultiplier', 'abilityFlagsAndSpellPointsBitfield', 'hitPointsPerLevel'];
const EFFECT_SCALARS = ['magnitude', 'type', 'subType', 'roundsRemaining', 'ended', 'served', 'kind', 'stat', 'state'];
const CONTAINERS = {
  career: [null, 0, true, 'x', [], {}],
  skills: [null, true, 5, {}, Object.fromEntries([...Array(35).keys()].map((i) => [i, int(0, 120)]))],
  stats: [null, [], 5, true],
  activeEffects: [null, {}, [null], [5], true],
  _mentor: [true, 0, [], {}],
  _mods: [true, [], 0],
  _enchantMods: [true, []],
  skillUses: [null, {}, 5],
  skillProgress: [null, {}, 5],
  masteredSkills: [5, {}, null, 'x'],
  skillsRecentlyRaised: [null, 7, {}, [], [-2147483648, -1], [-1, 4294967295, 7], [2.5, '3']],
  skillOverrides: [[...Array(35).keys()].map((i) => (i % 3 ? null : i * 2)), 5],
};
function oddCharacter(career, values) {
  const e = genCharacter(career);
  const odd = () => pick(values);
  const set = (o, k, v) => {
    if (v === undefined) delete o[k];
    else o[k] = v;
  };
  for (let n = int(1, 6); n > 0; n--) set(e, pick(SCALARS), odd());
  if (e.career && typeof e.career === 'object') {
    e.career = { ...e.career };
    if (chance(0.5)) set(e.career, pick(CAREER_SCALARS), odd());
    for (const g of ['primarySkills', 'majorSkills', 'minorSkills'])
      if (chance(0.1)) {
        e.career[g] = [...e.career[g]];
        e.career[g][int(0, e.career[g].length - 1)] = pick([2.5, -1, 35, null, ...(values === ODD_TYPES ? ['3', [4]] : [3])]);
      }
  }
  for (const a of Array.isArray(e.activeEffects) ? e.activeEffects : []) if (chance(0.3)) set(a, pick(EFFECT_SCALARS), odd());
  if (e.stats && chance(0.4)) set(e.stats, pick(STAT_KEYS_ORDER), odd());
  if (Array.isArray(e.skills) && chance(0.4)) e.skills[int(0, e.skills.length - 1)] = odd() ?? null;
  if (Array.isArray(e.skillUses) && chance(0.3)) e.skillUses[int(0, 34)] = odd() ?? null;
  if (Array.isArray(e.skillProgress) && chance(0.3)) e.skillProgress[int(0, 34)] = odd() ?? null;
  if (e._mentor && chance(0.4)) set(e._mentor, pick(['skillFactor', 'skillCeiling', 'worldLevel', 'level', 'powerScale', 'gearScale', 'damageTakenMult']), odd());
  if (e._mods && chance(0.4)) set(e._mods, pick(['weightMult', 'magicka']), odd());
  if (chance(0.35)) {
    const k = pick(Object.keys(CONTAINERS));
    set(e, k, pick(CONTAINERS[k]));
  }
  return JSON.parse(JSON.stringify(e));
}
function oddCases(careers, count, values) {
  const list = [];
  for (let i = 0; i < count; i++) {
    const e = oddCharacter(clone(careers[i % careers.length]), values);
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
writeFileSync(join(out, 'characters-odd.json'), JSON.stringify(oddCases(synthetic, 400, ODD_NUMBERS)));
writeFileSync(join(out, 'characters-odd-types.json'), JSON.stringify(oddCases(synthetic, 300, ODD_TYPES)));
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
// how JS prints and reads numbers: String(x), the text table's {x, number} (Intl, en) and Number(string)
tables.numberText = [];
{
  const xs = () =>
    pick([
      R(),
      -R(),
      R() * 1e-7,
      R() * 1e21,
      R() * 1e22,
      int(0, 1e6),
      -int(0, 1e9),
      int(0, 999) / 1000,
      int(0, 99999) / 10000 + int(0, 9) * 0.0005,
      (int(0, 200) - 100) + 0.0005,
      // binary fractions on big numbers: two shortest digit strings tie, and JS takes the even one
      int(1, 2 ** 20) * 2 ** int(20, 40) + int(1, 15) / 16,
      int(1, 2 ** 20) * 2 ** int(30, 45) + int(1, 3) / 4,
      10 ** int(-330, 310),
      -(10 ** int(-20, 25)),
      2 ** int(-1074, 1023),
      1e21,
      1e-7,
      9.999999999999999e20,
      0.000001,
      0,
      -0,
      0.1 + 0.2,
      123456789.98765,
      999.9995,
      0.0005,
      0.0015,
      Number.MAX_VALUE,
      Number.MIN_VALUE,
      Number.MAX_SAFE_INTEGER,
      Infinity,
      -Infinity,
      NaN,
    ]);
  const fmt = new Intl.NumberFormat('en');
  for (let i = 0; i < 20000; i++) {
    const x = xs();
    tables.numberText.push([n(x), String(x), Number.isFinite(x) ? fmt.format(x) : null]);
  }
}
tables.stringNumber = ['', ' ', '12', ' 12 ', '\t\n7\u00a0', '+5', '-5', '0x1F', '0X1f', '-0x1F', '0o17', '0b101', '0b2', '1e3', '1E-3', '1e', 'e3', '.5', '5.', '.', '+.5e1', 'Infinity', '-Infinity', '+Infinity', 'infinity', 'inf', 'NaN', '1_000', '1,000', '00012', '0.1e-400', '1e400', '9007199254740993', '0x' + 'f'.repeat(40), '12px', '\u2028 3 \ufeff'].map((t) => [t, n(Number(t))]);
tables.statUpDown = [];
for (const w of [0, 1, 50, 99, 100, 101, 2.5])
  for (const p of [0, 1, 5, -1])
    for (const r of [0, 1, 50, 100]) {
      const up = statUp(w, p);
      const down = statDown(w, r, p);
      tables.statUpDown.push([w, p, r, n(up.working), n(up.pool), n(down.working), n(down.pool)]);
    }
tables.buffOdd = [];
for (const type of [13, '13', 13.5, null, true, 27, '27'])
  for (const subType of [0, 1, 255, 256, -1, 4294967041, 1.9, null, '1', true]) tables.buffOdd.push([type, subType, fx.buffKind({ type, subType })]);
tables.rounds = [];
for (let i = 0; i < 60; i++) {
  const entries = [...Array(int(0, 5))].map(() => ({ roundsRemaining: pick([int(0, 9), 1.5, -3, null, undefined, true, false, 0]) }));
  tables.rounds.push([JSON.parse(JSON.stringify(entries)), n(maxRoundsRemaining({ entries }))]);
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
    const before = new Map([...dict].map(([k, f]) => [k, { ...f }]));
    try {
      if (op[0] === 'change') rep.changeReputation(store, op[1], op[2]);
      else if (op[0] === 'changeProp') rep.changeReputation(store, op[1], op[2], true);
      else if (op[0] === 'set') rep.setReputation(store, op[1], op[2] * 4);
      else if (op[0] === 'power') rep.changePower(store, op[1], op[2] * 3);
      else rep.setFlag(store, op[1], Math.abs(op[2]) & 7);
    } catch {
      // a generic faction that re-enters itself recurses until the stack runs out: the op is undone and marked
      for (const [k, f] of before) Object.assign(dict.get(k), f);
      ops.push([...op, 'throw']);
      continue;
    }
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
