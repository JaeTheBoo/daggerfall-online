// The werewolf's and the vampire's forms (src/systems/lycanthropy.js, src/systems/vampirism.js) and the scene rules
// that read them, recorded for crates/dfo-powers/tests/forms.rs. Each case builds an entity from a plain spec, runs
// one rule on it with every Math.random draw taken from a seeded mulberry32 and recorded, and writes the answer with
// a snapshot of what the rule changed. Scene rules that live inside a host closure are mirrored here from the real
// predicates, line for line, and named after their file.
import { powerCases } from './cases.mjs';
import * as L from '../../../src/systems/lycanthropy.js';
import * as V from '../../../src/systems/vampirism.js';
import { VAMPIRE_CLANS, LYCANTHROPY_TYPES } from '../../../src/systems/infection.js';
import { setPassiveSpecialsHost, careerSunAverse } from '../../../src/systems/passiveSpecials.js';
import { setSpellRecordsByIndex } from '../../../src/systems/loot/loot.js';
import { setCurseBookDoor } from '../../../src/systems/spell/curseBookDoor.js';
import { ENCHANTMENT_TYPES } from '../../../src/systems/enchantments.js';
import { isFullMoonFromMinutes } from '../../../src/systems/gameDate.js';
import { theatreAt, districtOf, areaOfDistrict } from '../../../src/world/worldWide/worldGrid.js';
import { vampireCryptPixel } from '../../../src/scenes/vampireCrypt.js';
import { BEAST_HALT_LINES, BEAST_FRIGHTENED_TEXT, BEAST_STOOD_TEXT } from '../../../src/scenes/arrestFlow.js';

console.warn = () => {};
const C = powerCases();

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261120);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
const chance = (p) => R() < p;

// The spell records: every index but the sevens', named with classic's leading '!' (4 without one).
const RECORDS = new Map();
for (let i = 0; i < 100; i++) if (i % 7 !== 0) RECORDS.set(i, { index: i, name: i === 4 ? 'Levitate' : `!Spell ${i}` });
setSpellRecordsByIndex(RECORDS);

const CLANS = Object.values(VAMPIRE_CLANS);
const SLOT = { Ring0: 4, Ring1: 5, Cloak1: 14, ChestClothes: 17, RightHand: 19, LeftHand: 21 };
const RAD = ENCHANTMENT_TYPES.SpecialArtifactEffect;

// ── the entity ──────────────────────────────────────────────────────────────

/** A random entity spec: the fields the form rules read, as the Rust test builds them too. */
function randomSpec() {
  const kind = pick(['none', 'lyc', 'lyc', 'vamp', 'vamp']);
  const spec = {
    health: int(-5, 120),
    maxHealth: pick([null, int(1, 150)]),
    rawMaxHealth: pick([null, null, int(1, 150)]),
    maxHealthLimiter: pick([null, null, int(1, 100)]),
    renownHp: pick([0, 0, int(-3, 40), 2.7]),
    level: pick([1, int(1, 30), int(1, 30)]),
    curse: null,
    pending: null,
    rings: [ringOf(), ringOf()],
    hands: [handOf(), handOf()],
    hood: chance(0.3),
    careerSun: chance(0.25),
    race: pick(['Breton', 'DarkElf', 'Dark Elf', 'Argonian', 'Khajiit', 'Nord', null, 'Imperial']),
    raceId: pick([null, int(0, 9)]),
    gender: pick(['male', 'female', null]),
    spells: randomBook(),
    realmBook: chance(0.2),
  };
  if (kind === 'lyc') {
    spec.curse = {
      racial: 'lycanthropy',
      infectionType: pick([1, 1, 2]),
      isTransformed: chance(0.5),
      lastKilledInnocent: pick([0, int(0, 200000)]),
      lastCastMorphSelf: pick([0, int(0, 200000)]),
      lastMorphHeal: pick([null, int(0, 200000)]),
      wearingHircineRing: chance(0.2),
      urgeToKillRising: chance(0.3),
      lastUrgeNotify: pick([0, int(0, 300)]),
      raceNameOverride: pick([null, 'Werewolf', 'Wereboar']),
      moveSoundTimer: pick([null, R() * 20, -1 + R()]),
    };
  } else if (kind === 'vamp') {
    spec.curse = {
      racial: 'vampirism',
      clan: pick(CLANS.filter((c) => c)),
      lastTimeFed: pick([0, int(0, 200000)]),
      hasStartedInitialVampireQuest: chance(0.3),
    };
  }
  if (!spec.curse && chance(0.4)) spec.pending = { lycanthropy: pick([0, 0, 1, 2]), clan: pick([0, ...CLANS]) };
  return spec;
}
function ringOf() {
  if (chance(0.75)) return null;
  return pick([[], [[RAD, 3]], [[RAD, 2]], [[RAD - 1, 3]], [[1, 1], [RAD, 3]]]);
}
function handOf() {
  return pick([null, null, null, { wraps: false }, { wraps: true }]);
}
function randomBook() {
  const n = chance(0.6) ? 0 : int(1, 3);
  const book = [];
  for (let i = 0; i < n; i++) {
    const id = pick([92, 4, 90, 91, 85, 50, 64, 33, 12, 3]);
    const tag = pick([null, 'lycanthrope', 'vampire']);
    const rec = RECORDS.get(id);
    book.push({ tag, name: rec ? rec.name.replace(/^!/, '') : 'Other', index: id });
  }
  return book;
}

let asked = 0;
/** The JS entity a spec describes. */
function build(spec) {
  const e = { health: spec.health, level: spec.level, race: spec.race ?? undefined, raceId: spec.raceId ?? undefined };
  if (spec.gender) e.gender = spec.gender;
  if (spec.maxHealth != null) e.maxHealth = spec.maxHealth;
  if (spec.rawMaxHealth != null) e.rawMaxHealth = spec.rawMaxHealth;
  if (spec.maxHealthLimiter != null) e.maxHealthLimiter = spec.maxHealthLimiter;
  if (spec.renownHp) e.renownHp = spec.renownHp;
  e.activeEffects = [];
  if (spec.curse) {
    const c = spec.curse;
    const entry =
      c.racial === 'lycanthropy'
        ? {
            kind: 'racialOverride', permanent: true, racial: 'lycanthropy', key: L.LYCANTHROPY_CURSE_KEY,
            infectionType: c.infectionType, isTransformed: c.isTransformed, lastKilledInnocent: c.lastKilledInnocent,
            lastCastMorphSelf: c.lastCastMorphSelf, lastMorphHeal: c.lastMorphHeal, wearingHircineRing: c.wearingHircineRing,
            urgeToKillRising: c.urgeToKillRising, lastUrgeNotify: c.lastUrgeNotify, raceNameOverride: c.raceNameOverride,
            statMods: {}, skillMods: {}, moveSoundTimer: c.moveSoundTimer,
          }
        : {
            kind: 'racialOverride', permanent: true, racial: 'vampirism', key: V.VAMPIRISM_CURSE_KEY, clan: c.clan,
            lastTimeFed: c.lastTimeFed, hasStartedInitialVampireQuest: c.hasStartedInitialVampireQuest,
            raceNameOverride: 'Vampire', sunDamage: true, holyDamage: true, immuneParalysis: true, statMods: {}, skillMods: {},
          };
    e.activeEffects.push(entry);
    e.racialOverride = entry;
  }
  if (spec.pending) e.racialOverridePending = { ...spec.pending };
  const slots = new Array(27).fill(null);
  spec.rings.forEach((r, i) => {
    if (r) slots[i ? SLOT.Ring1 : SLOT.Ring0] = { group: 'Jewellery', enchantments: r.map(([type, param]) => ({ type, param })) };
  });
  spec.hands.forEach((h, i) => {
    if (h) slots[i ? SLOT.LeftHand : SLOT.RightHand] = { group: 'Weapons', templateIndex: h.wraps ? 563 : 100 };
  });
  if (spec.hood) slots[SLOT.Cloak1] = { group: 'MensClothing', templateIndex: 154, variant: 1 };
  e.equip = { slots };
  if (spec.careerSun) e.career = { abilityFlagsAndSpellPointsBitfield: 16 };
  e.spells = spec.spells.map((s) => ({ ...s, tag: s.tag ?? undefined }));
  setCurseBookDoor(spec.realmBook ? e : null, () => asked++);
  return e;
}

const mods = (m) => Object.fromEntries(Object.entries(m ?? {}));
/** What the rules may change on an entity. */
function snap(e) {
  const l = L.liveLycanthropy(e);
  const v = V.liveVampirism(e);
  let curse = null;
  if (l) {
    curse = {
      racial: 'lycanthropy', infectionType: l.infectionType, isTransformed: l.isTransformed,
      lastKilledInnocent: l.lastKilledInnocent, lastCastMorphSelf: l.lastCastMorphSelf, lastMorphHeal: l.lastMorphHeal ?? null,
      wearingHircineRing: l.wearingHircineRing, urgeToKillRising: l.urgeToKillRising, lastUrgeNotify: l.lastUrgeNotify,
      raceNameOverride: l.raceNameOverride ?? null, statMods: mods(l.statMods), skillMods: mods(l.skillMods),
      moveSoundTimer: l.moveSoundTimer ?? null,
    };
  } else if (v) {
    curse = {
      racial: 'vampirism', clan: v.clan, lastTimeFed: v.lastTimeFed, hasStartedInitialVampireQuest: v.hasStartedInitialVampireQuest,
      statMods: mods(v.statMods), skillMods: mods(v.skillMods), satiated: v.satiated ?? null,
    };
  }
  const slots = e.equip.slots;
  return {
    curse,
    marker: !!e.racialOverride,
    pending: !!e.racialOverridePending,
    health: e.health,
    maxHealthLimiter: e.maxHealthLimiter ?? null,
    minMetalToHit: e.minMetalToHit ?? null,
    isInBeastForm: e.isInBeastForm ?? null,
    previousVampireClan: e.previousVampireClan ?? null,
    hands: [slots[SLOT.RightHand] != null, slots[SLOT.LeftHand] != null],
    spells: (e.spells ?? []).map((s) => ({ tag: s.tag ?? null, name: s.name, index: s.index ?? null })),
  };
}

// ── the runner: one rule on one entity ───────────────────────────────────────

const RULES = {
  createLycanthropyCurse: (e, o) => !!L.createLycanthropyCurse(e, o.type, { now: o.now, rolls: Math.random, restore: o.restore }),
  createVampirismCurse: (e, o) => !!V.createVampirismCurse(e, o.clan, { now: o.now, restore: o.restore }),
  consumeRacialOverridePending: (e, o) => !!L.consumeRacialOverridePending(e, { now: o.now }),
  consumeVampirismPending: (e, o) => !!V.consumeVampirismPending(e, { now: o.now }),
  // worldTick.js setRacialCurseDeployer: both hand-offs, the werewolf's first
  deployPending: (e, o) => {
    L.consumeRacialOverridePending(e, { now: o.now });
    V.consumeVampirismPending(e, { now: o.now });
    return null;
  },
  lycanthropyMagicRound: (e, o, io) =>
    L.lycanthropyMagicRound(e, { nowMinutes: o.now, clockMinutes: o.clock, skyMinutes: o.sky, moonNight: o.moonNight, say: io.say, refreshHead: io.head }) ?? null,
  morphSelf: (e, o, io) => L.morphSelf(e, { force: o.force, nowMinutes: o.now, say: io.say, refreshHead: io.head, rolls: Math.random }),
  updateSatiation: (e, o) => L.updateSatiation(e, o.now) ?? null,
  killedInnocent: (_e, o) => L.killedInnocent(o.target, { isCivilian: o.isCivilian, mobileType: o.mobileType }),
  onLycanthropeHit: (e, o) => L.onLycanthropeHit(e, o.target, { nowMinutes: o.now, isCivilian: o.isCivilian, mobileType: o.mobileType }) ?? null,
  currentMaxHealth: (e) => L.currentMaxHealth(e),
  morphHeals: (e, o) => (L.liveLycanthropy(e) ? L.morphHeals(L.liveLycanthropy(e), o.now) : null),
  isWearingHircineRing: (e) => L.isWearingHircineRing(e),
  isTransformedLycanthrope: (e) => L.isTransformedLycanthrope(e),
  racialSuppressInventory: (e) => L.racialSuppressInventory(e),
  racialSuppressTalk: (e) => L.racialSuppressTalk(e),
  racialSuppressCrime: (e) => L.racialSuppressCrime(e),
  racialSuppressPopulationSpawns: (e) => L.racialSuppressPopulationSpawns(e),
  frightenRoar: (e) => L.frightenRoar(e),
  lycanthropeAttackVoice: (e) => L.lycanthropeAttackVoice(e, Math.random),
  lycanthropeMoveSound: (e, o) => L.lycanthropeMoveSound(e, o.dt, Math.random),
  racialFpsWeapon: (e) => L.racialFpsWeapon(e) === L.WERECLAWS_ITEM,
  cureLycanthropy: (e, o, io) => L.cureLycanthropy(e, { nowMinutes: o.now, advanceMinutes: io.advance, refreshHead: io.head }),
  vampirismMagicRound: (e, o) => {
    setPassiveSpecialsHost({ isInside: () => o.inside, inPrison: () => o.prison });
    try {
      return V.vampirismMagicRound(e, { nowMinutes: o.now, skyMinutes: o.sky }) ?? null;
    } finally {
      setPassiveSpecialsHost(null);
    }
  },
  isVampireSatiated: (e, o) => V.isVampireSatiated(e, o.now),
  onVampireHit: (e, o) => V.onVampireHit(e, o.now) ?? null,
  racialRestBlock: (e, o) => V.racialRestBlock(e, o.now),
  vampireAttackVoice: (e) => V.vampireAttackVoice(e, Math.random),
  racialOverrideHeadArt: (e) => V.racialOverrideHeadArt(e),
  racialPaperDollBackground: (e) => V.racialPaperDollBackground(e),
  racialSuppressPaperDollBodyAndItems: (e) => V.racialSuppressPaperDollBodyAndItems(e),
  birthRaceTemplate: (e) => race(V.birthRaceTemplate(e)),
  liveRaceTemplate: (e) => race(V.liveRaceTemplate(e)),
  liveRaceName: (e) => V.liveRaceName(e),
  racialSunAverse: (e) => V.racialSunAverse(e),
  careerSunAverse: (e) => careerSunAverse(e),
  racialFastTravelBlock: (e, o) => skin(o.classic, () => V.racialFastTravelBlock(e, o.now)),
  careerFastTravelBlock: (e, o) => skin(o.classic, () => V.careerFastTravelBlock(e, o.now)),
  cureVampirism: (e, _o, io) => V.cureVampirism(e, { advanceMinutes: io.advance }),
  // worldTick.js playerWeaponHitEntity / playerWeaponKillReported
  playerWeaponHitEntity: (e, o) => {
    if (!e?.racialOverride) return null;
    V.onVampireHit(e, o.now);
    L.onLycanthropeHit(e, o.target, { nowMinutes: o.now, isCivilian: o.isCivilian, mobileType: o.mobileType ?? o.target?.mobileType ?? null });
    return null;
  },
  playerWeaponKillReported: (e, o) => {
    if (!e?.racialOverride) return null;
    L.onLycanthropeHit(e, { health: 0 }, { nowMinutes: o.now, isCivilian: o.isCivilian, mobileType: o.mobileType });
    return null;
  },
  // hostCombat.js suppressOptionalCombatVoices
  suppressOptionalCombatVoices: (e) => !!L.liveLycanthropy(e)?.isTransformed,
  // legacyHost.js AGELESS-CURSE
  agelessCurse: (e) => !!(V.liveVampirism(e) || L.liveLycanthropy(e)),
  // world.js's pose `wb`
  beastPose: (e) => {
    const l = L.liveLycanthropy(e);
    return l?.isTransformed ? (l.infectionType | 0) || null : null;
  },
  // world.js's arrival clamp
  sunAverseArrival: (e) => V.racialSunAverse(e) || careerSunAverse(e),
  // world.js's travel-map door: the career's rung first
  fastTravelDoor: (e, o) => skin(o.classic, () => V.careerFastTravelBlock(e, o.now) ?? V.racialFastTravelBlock(e, o.now)),
  // world.js _townWatchFrame's `enabled`
  townWatchEnabled: (e, o) => (o.prefOn || o.raidDefending) && !L.isTransformedLycanthrope(e),
  // raidHost.js defendersAllowed
  raidDefendersAllowed: (e, o) => !o.crime && !L.isTransformedLycanthrope(e),
  // cityGuards.js: the watch walks away
  watchWalksAway: (e, o) => (!o.crime || o.arrested) && !L.isTransformedLycanthrope(e),
  // standingHost.js frame: a dead or transformed player is nobody's face
  standingLookBlocked: (e) => (e.health ?? 0) <= 0 || L.racialSuppressCrime(e),
  // arrestFlow.js onGuardHit: the beast's halt box, or the man's question
  haltBox: (e) => (L.isTransformedLycanthrope(e) ? [...BEAST_HALT_LINES] : null),
  // arrestFlow.js onGuardHit: a fatal blow forces a man's surrender, never a beast's
  fatalBlowSurrenders: (e, o) => !L.isTransformedLycanthrope(e) && e.health <= o.dmg,
  // arrestFlow.js surrenderToChallenge's refusal
  maySurrenderToChallenge: (e, o) => !(o.inCourt || L.isTransformedLycanthrope(e)),
  // arrestFlow.js roarAtTheWatch
  roarAtTheWatch: (e, o) => {
    if (!L.isTransformedLycanthrope(e)) return { outcome: 'fight', roar: null, chance: null, text: null };
    const roar = L.frightenRoar(e);
    const c = L.frightenChance(e.level, o.guardLevel ?? e.level);
    if (Math.random() * 100 < c) return { outcome: 'fled', roar, chance: c, text: BEAST_FRIGHTENED_TEXT };
    return { outcome: 'stood', roar, chance: c, text: BEAST_STOOD_TEXT };
  },
};

function race(t) {
  if (!t) return null;
  return {
    key: t.key ?? null, name: t.name, immunityFlags: t.immunityFlags ?? 0, specialAbilities: t.specialAbilities ?? 0,
    resistanceFlags: t.resistanceFlags ?? 0,
  };
}
function skin(classic, fn) {
  globalThis.location = { search: classic ? '?skin=classic' : '?skin=enhanced' };
  try {
    return fn();
  } finally {
    delete globalThis.location;
  }
}

/** A spec with its empty fields left out (the Rust test reads them as their defaults). */
function compact(spec) {
  const out = {};
  for (const [k, v] of Object.entries(spec)) {
    if (v === null || v === false || v === 0 || (Array.isArray(v) && (v.length === 0 || v.every((x) => x === null)))) continue;
    out[k] = v;
  }
  return out;
}
/** The snapshot's fields that the rule changed. */
function changed(before, after) {
  const out = {};
  for (const k of Object.keys(after)) if (JSON.stringify(before[k]) !== JSON.stringify(after[k])) out[k] = after[k];
  return out;
}

let seed = 1;
const realRandom = Math.random;
function run(name, spec, opts) {
  const g = rng(seed++);
  const draws = [];
  Math.random = () => {
    const v = g();
    draws.push(v);
    return v;
  };
  asked = 0;
  const said = [];
  let heads = 0;
  const advanced = [];
  const io = { say: (t) => said.push(t), head: () => heads++, advance: (m) => advanced.push(m) };
  const e = build(spec);
  const before = snap(e);
  let ret;
  try {
    ret = RULES[name](e, opts, io);
  } finally {
    Math.random = realRandom;
    setCurseBookDoor(null);
  }
  C.add(name, [compact(spec), opts, draws], { ret: ret ?? null, entity: changed(before, snap(e)), said, heads, advanced, asked });
}

// ── the cases ─────────────────────────────────────────────────────────────

const minute = () => pick([0, int(0, 1440 * 400), int(0, 1440 * 3), 1440 * 30 + 1, 1440 * 30, int(-100, 100)]);
const clockAt = (day, hour) => day * 1440 + hour * 60 + int(0, 59);

for (let i = 0; i < 110; i++) {
  const s = randomSpec();
  run('createLycanthropyCurse', s, { type: pick([1, 2, 0]), now: minute(), restore: chance(0.3) });
  run('createVampirismCurse', randomSpec(), { clan: pick([0, ...CLANS]), now: minute(), restore: chance(0.3) });
}
for (let i = 0; i < 80; i++) {
  const s = randomSpec();
  if (!s.curse) s.pending = { lycanthropy: pick([0, 1, 2]), clan: pick([0, ...CLANS]) };
  for (const n of ['consumeRacialOverridePending', 'consumeVampirismPending', 'deployPending']) run(n, s, { now: minute() });
}
for (let i = 0; i < 320; i++) {
  const s = randomSpec();
  const now = int(0, 400);
  const clock = pick([minute(), clockAt(int(0, 400), int(0, 23))]);
  const sky = pick([clock, clockAt(int(0, 400), int(0, 23))]);
  run('lycanthropyMagicRound', s, { now, clock, sky, moonNight: chance(0.5) });
}
// the full moons: an untransformed lycanthrope under one, ring or none, on either lane
const FULL = [];
for (let d = 0; d < 800; d++) if (isFullMoonFromMinutes(d * 1440 + 720)) FULL.push(d);
for (let i = 0; i < 60; i++) {
  const s = randomSpec();
  s.curse = { ...randomSpecLyc(), isTransformed: chance(0.15) };
  const sky = clockAt(pick(FULL) + pick([0, 0, 1]), int(0, 23));
  run('lycanthropyMagicRound', s, { now: int(0, 400), clock: pick([sky, minute()]), sky, moonNight: chance(0.5) });
}
for (let i = 0; i < 200; i++) run('morphSelf', randomSpec(), { force: chance(0.3), now: minute() });
for (let i = 0; i < 200; i++) {
  const s = randomSpec();
  const day = int(0, 400);
  run('vampirismMagicRound', s, { now: minute(), sky: clockAt(day, int(0, 23)), inside: chance(0.3), prison: chance(0.1) });
}
const target = () =>
  pick([null, { health: 0 }, { health: 5 }, { hp: 0 }, { hp: -2 }, {}, { health: -1, mobileType: 146 }, { health: 3, mobileType: 146 }]);
for (let i = 0; i < 85; i++) {
  const o = { now: minute(), target: target(), isCivilian: chance(0.4), mobileType: pick([null, 146, 7]) };
  for (const n of ['killedInnocent', 'onLycanthropeHit', 'playerWeaponHitEntity', 'playerWeaponKillReported']) run(n, randomSpec(), o);
}
const plain = [
  'updateSatiation', 'currentMaxHealth', 'morphHeals', 'isWearingHircineRing', 'isTransformedLycanthrope',
  'racialSuppressInventory', 'racialSuppressTalk', 'racialSuppressCrime', 'racialSuppressPopulationSpawns', 'frightenRoar',
  'lycanthropeAttackVoice', 'racialFpsWeapon', 'isVampireSatiated', 'onVampireHit', 'racialRestBlock', 'vampireAttackVoice',
  'racialOverrideHeadArt', 'racialPaperDollBackground', 'racialSuppressPaperDollBodyAndItems', 'birthRaceTemplate',
  'liveRaceTemplate', 'liveRaceName', 'racialSunAverse', 'careerSunAverse', 'suppressOptionalCombatVoices', 'agelessCurse',
  'beastPose', 'sunAverseArrival', 'standingLookBlocked', 'haltBox',
];
for (let i = 0; i < 36; i++) for (const n of plain) run(n, randomSpec(), { now: minute() });
for (let i = 0; i < 150; i++) run('lycanthropeMoveSound', randomSpec(), { dt: pick([0, 0.016, R() * 5, 25]) });
for (let i = 0; i < 90; i++) {
  const o = { now: clockAt(int(0, 400), int(0, 23)), classic: chance(0.5) };
  for (const n of ['racialFastTravelBlock', 'careerFastTravelBlock', 'fastTravelDoor']) run(n, randomSpec(), o);
}
for (let i = 0; i < 90; i++) {
  run('cureLycanthropy', randomSpec(), { now: minute() });
  run('cureVampirism', randomSpec(), {});
}
for (let i = 0; i < 60; i++) {
  const o = {
    prefOn: chance(0.5), raidDefending: chance(0.3), crime: chance(0.5), arrested: chance(0.3), inCourt: chance(0.2),
    dmg: int(0, 60), guardLevel: pick([null, int(1, 40)]),
  };
  for (const n of ['townWatchEnabled', 'raidDefendersAllowed', 'watchWalksAway', 'fatalBlowSurrenders', 'maySurrenderToChallenge', 'roarAtTheWatch']) {
    run(n, randomSpec(), o);
  }
}
// a transformed beast for every roar, so each outcome is met
for (let i = 0; i < 60; i++) {
  const s = randomSpec();
  s.curse = { ...(randomSpecLyc()), isTransformed: true };
  run('roarAtTheWatch', s, { guardLevel: pick([null, int(1, 40)]) });
}
function randomSpecLyc() {
  for (;;) {
    const s = randomSpec();
    if (s.curse?.racial === 'lycanthropy') return s.curse;
  }
}

// ── pure rules ─────────────────────────────────────────────────────────────

const levels = [1, 5, 10, 30, -3, 0.5, NaN, Infinity, -Infinity, null];
for (const p of levels) for (const g of [...levels, undefined]) C.add('frightenChance', [p, g ?? null], L.frightenChance(p, g));
for (let i = 0; i < 120; i++) {
  const p = int(1, 40);
  const g = int(1, 46);
  C.add('frightenChance', [p, g], L.frightenChance(p, g));
}
for (let i = 0; i < 300; i++) {
  const clock = pick([clockAt(int(0, 400), int(0, 23)), int(-2000, 0)]);
  const inside = chance(0.3);
  const prison = chance(0.1);
  const sunAverse = chance(0.6);
  setPassiveSpecialsHost({ isInside: () => inside, inPrison: () => prison });
  C.add('vampireStatMod', [clock, inside || prison, sunAverse], V.vampireStatMod(clock, sunAverse));
  setPassiveSpecialsHost(null);
}
for (const c of [...CLANS, 999, 'constructor']) C.add('vampireSpellIds', [c], V.vampireSpellIds(c));
for (const n of ['!Lycanthropy', 'Levitate', '!!Twice', '', '! spaced']) C.add('bookSpellName', [n], V.vampireBookSpell({ name: n }).name);
C.add('constants', [], {
  NEED_TO_KILL_PERIOD: L.NEED_TO_KILL_PERIOD, NEED_TO_KILL_HEALTH_LOSS_PER_MINUTE: L.NEED_TO_KILL_HEALTH_LOSS_PER_MINUTE,
  LYCANTHROPY_SPELL_ID: L.LYCANTHROPY_SPELL_ID, HIRCINE_RING_SUBTYPE: L.HIRCINE_RING_SUBTYPE, RAD,
  YOU_DREAM_OF_THE_MOON: L.YOU_DREAM_OF_THE_MOON, YOU_NEED_TO_HUNT: L.YOU_NEED_TO_HUNT, ONCE_PER_DAY: L.ONCE_PER_DAY,
  SUNLIGHT_TRAVEL_TEXT: V.sunlightTravelText(), NOT_SATED_TEXT_ID: V.NOT_SATED_TEXT_ID, Wereboar: LYCANTHROPY_TYPES.Wereboar,
  BEAST_HALT_LINES, BEAST_FRIGHTENED_TEXT, BEAST_STOOD_TEXT,
});

// ── the crypt (vampireCrypt.js) over a made-up world: the Bay's rows, the provinces' places ──────────────────

const CEMETERY = 18;
function fakeMaps() {
  const regions = [];
  for (let r = 0; r < 62; r++) {
    const rows = [];
    const names = [];
    const n = chance(0.5) ? 0 : int(1, 2);
    for (let i = 0; i < n; i++) {
      rows.push({ dungeonType: pick([CEMETERY, CEMETERY, 3]), longitude: int(0, 999 * 128), latitude: int(0, 499 * 128), mapId: r * 10 + i });
      names.push(`C${r}.${i}`);
    }
    regions.push({ mapTable: rows, mapNames: names });
  }
  return { regionCount: regions.length, getRegion: (r) => regions[r] };
}
for (let i = 0; i < 18; i++) {
  const maps = fakeMaps();
  const bay = chance(0.4);
  const at = bay
    ? { x: int(0, 999), y: int(0, 499) }
    : pick([{ x: int(-900, -1), y: int(-600, 900) }, { x: int(1000, 2400), y: int(-300, 1200) }, { x: int(0, 999), y: int(500, 1400) }]);
  const region = int(0, 70);
  const t = theatreAt(at.x, at.y);
  // the province's lairs about the pixel, each filed under its own district's area of the start's theatre
  const byArea = new Map();
  if (!bay && chance(0.8)) {
    for (let k = 0, n = int(0, 12); k < n; k++) {
      const p = {
        px: at.x + int(-200, 200), py: at.y + int(-200, 200), mapId: int(1, 40), name: `L${k}`,
        hasDungeon: chance(0.85), dungeonType: pick([CEMETERY, CEMETERY, 5]),
      };
      const [cx, cy] = districtOf(p.px, p.py);
      const a = areaOfDistrict(t, cx, cy);
      if (a < 0) continue;
      if (!byArea.has(a)) byArea.set(a, []);
      byArea.get(a).push(p);
    }
  }
  const withPlaces = chance(0.9);
  const g = rng(seed++);
  const rolls = [];
  const roll = () => {
    const v = g();
    rolls.push(v);
    return v;
  };
  const places = withPlaces ? { inArea: (a) => byArea.get(a) ?? [] } : null;
  const ans = vampireCryptPixel(at, region, maps, places, roll);
  const regions = [];
  for (let r = 0; r < maps.regionCount; r++) regions.push(maps.getRegion(r));
  C.add('vampireCryptPixel', [at, region, t, regions, withPlaces ? [...byArea.entries()] : null, rolls], ans);
}

console.log(`forms: ${C.write('forms.json')} cases`);
