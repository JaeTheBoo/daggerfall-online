// Part c's martial powers (crates/dfo-sysa martial_powers): seeded scripts of blows, strikes, kills, signatures and
// foes' blows on a player with an awake path, run through the real martialPowers.js for tests/c_martial.rs. Each op
// records the bodies as the host reads them, then what the power answered and did. Every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import * as mpow from '../../../src/systems/martialPowers.js';
import * as mp from '../../../src/systems/martialPaths.js';
import { setPlayerDoor, takeOwed } from '../../../src/systems/playerDoor.js';
import { _resetPlayerHealForTests } from '../../../src/systems/playerHeal.js';
import { setStruck, _setSetPowersClockForTests } from '../../../src/systems/sigil/sigilSetPowers.js';
import { playerBlowCameToNothing } from '../../../src/characters/playerEntity.js';
import { foeGroup } from '../../../src/systems/loot/lootPowers.js';
import { healthShare } from '../../../src/combat/healthShare.js';
import { ownPowers } from '../../../src/systems/ownPowers.js';
import { maxFatigue } from '../../../src/systems/statMods.js';
import { mentorPowerScale } from '../../../src/systems/mentorMode.js';
import { KNIGHT_CITY_WATCH } from '../../../src/characters/mobile/mobileTypes.js';

const { add, write } = sysaCases();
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
const R = rng(20261122);
const pick = (l) => l[Math.floor(R() * l.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));

const fin = (x) => (Number.isFinite(x) ? x : null);
const never = (e) => e?.mobileType === KNIGHT_CITY_WATCH || e?.team === 'PlayerAlly' || e?.mobileTeam === 'PlayerAlly';
const body = (e, id) => ({
  id,
  path: mpow.awakeMartialId(e),
  own: ownPowers(e),
  isPlayer: !!e.isPlayer,
  warded: !!e.warded,
  never: never(e),
  group: foeGroup(e),
  share: healthShare(e) ?? 1,
  health: fin(e.health),
  maxHealth: e.maxHealth ?? 0,
  fatigue: fin(e.fatigue),
  maxFatigue: fin(maxFatigue(e)) ?? 0,
  mentor: mentorPowerScale(e),
});
const SIGS = [...Object.keys(mp.SIGNATURE_TECHNIQUES ?? {}), 'nope'];

for (let c = 0; c < 60; c++) {
  mpow._resetMartialPowersForTests();
  _resetPlayerHealForTests();
  let now = int(0, 50);
  mpow._setMartialPowersClockForTests(() => now);
  _setSetPowersClockForTests(() => now);
  let roll = 0;
  mpow._setMartialPowersRandForTests(() => roll);
  const says = [],
    casts = [];
  mpow.setMartialPowersVoice({ say: (l) => says.push(l) });
  const path = pick(mp.MARTIAL_PATHS);
  const maxHealth = int(40, 200);
  const me = {
    isPlayer: true,
    career: { primarySkills: [...path.skills, 0], majorSkills: [1, 2, 3], minorSkills: [14, 16, 17, 18, 19, 20] },
    masterSkills: R() < 0.9,
    masteredSkills: R() < 0.9 ? [...path.skills] : [path.skills[0]],
    martialPath: path.id,
    stats: { strength: int(30, 90), endurance: int(30, 90) },
    maxHealth,
    health: int(1, maxHealth),
    fatigue: int(0, 200),
  };
  if (R() < 0.25) me._mentor = { powerScale: pick([0.5, 0.75, 0.6]) };
  const foes = Array.from({ length: 3 }, () => {
    const mh = int(10, 300);
    const f = { isPlayer: false, maxHealth: mh, health: R() < 0.9 ? int(1, mh) : undefined };
    if (R() < 0.3) f.affinity = 'Human';
    else f.careerIndex = pick([0, 2, 7, 14, 17, 21, 25, 28, 30, 32, 128, 130, 140, 145]);
    if (R() < 0.08) f.warded = true;
    if (R() < 0.08) f.team = 'PlayerAlly';
    if (R() < 0.05) f.mobileType = KNIGHT_CITY_WATCH;
    return f;
  });
  const fid = (i) => `f${i}`;
  setPlayerDoor({ player: () => me, foes: () => [], castOnPlayer: (b) => casts.push({ name: b.name, kind: b.effects[0].type, sub: b.effects[0].subType, rounds: b.effects[0].durationBase }) });
  const tokens = [{}, {}];
  const weapons = { w0: {}, w1: {} };
  const ops = [];
  const sigsOfPath = SIGS.filter((s) => mp.signatureById(s)?.path === path.id);
  for (let o = 0; o < 26; o++) {
    now += pick([0, 0.2, 0.5, 1, 2, 4, 9]);
    const fi = int(0, 2);
    const foe = foes[fi];
    const kind = pick(['pct', 'blow', 'blow', 'strike', 'strike', 'pace', 'guard', 'dmg', 'evade', 'hurt', 'round', 'kill', 'fold', 'used', 'used', 'landed', 'landed', 'landed', 'chips']);
    const pending = R() < 0.8;
    const attackerId = R() < 0.85 ? fi : null;
    const op = { kind, now, me: body(me, 'me'), foe: body(foe, fid(fi)), pending, attacker: attackerId == null ? null : fid(attackerId) };
    says.length = 0;
    casts.length = 0;
    const h0 = me.health;
    let r = null;
    if (kind === 'pct') {
      op.unaware = R() < 0.5;
      r = mpow.martialBlowPct(me, foe, { unaware: op.unaware });
    } else if (kind === 'blow') {
      op.unaware = R() < 0.5;
      op.estimate = R() < 0.15;
      op.weapon = pick(['w0', 'w1', null]);
      op.damage = pick([0, 1, 3, 7, 12, 25, 40, -2]);
      r = mpow.martialBlow(op.weapon ? weapons[op.weapon] : null, op.damage, me, foe, { unaware: op.unaware, estimate: op.estimate });
    } else if (kind === 'strike') {
      op.damage = pick([0, 2, 9, 30, 400]);
      op.blow = R() < 0.85;
      mpow.martialStrike(me, foe, op.damage, null, op.blow ? null : { blow: false });
    } else if (kind === 'pace') r = mpow.martialPace({ entity: me });
    else if (kind === 'guard' || kind === 'dmg' || kind === 'evade') {
      if (pending && attackerId != null) setStruck(foes[attackerId], me, 1);
      else if (pending) setStruck({ stand: true }, me, 1);
      playerBlowCameToNothing(me);
      if (pending && attackerId == null) op.attacker = 'stranger';
      if (kind === 'guard') r = mpow.martialGuardPct(me);
      else if (kind === 'dmg') {
        op.damage = pick([0, 1, 4, 10, 33, 90]);
        r = mpow.martialDamageMod(me, op.damage);
      } else {
        roll = R();
        op.roll = roll;
        r = mpow.martialEvade(me);
      }
      playerBlowCameToNothing(me);
    } else if (kind === 'hurt') {
      op.before = int(0, maxHealth);
      op.after = int(-5, op.before);
      op.saved = R() < 0.1;
      mpow.martialHurt(me, { before: op.before, after: op.after, saved: op.saved });
    } else if (kind === 'round') mpow.martialRound(me);
    else if (kind === 'kill') mpow.martialKill(foe);
    else if (kind === 'fold') {
      const m = mpow.martialFold(me);
      r = { stats: { ...m.stats }, skills: { ...m.skills } };
    } else if (kind === 'used') {
      op.sig = R() < 0.8 && sigsOfPath.length ? pick(sigsOfPath) : pick(SIGS);
      mpow.martialUsed({ id: op.sig, entity: me });
    } else if (kind === 'landed') {
      op.sig = R() < 0.85 && sigsOfPath.length ? pick(sigsOfPath) : pick(SIGS);
      op.token = pick([0, 1, null]);
      op.unaware = R() < 0.5;
      op.damage = pick([0, 3, 8, 21, 50]);
      const rec = { entity: foe, ai: { detected: !op.unaware } };
      mpow.martialLanded({ blow: { id: op.sig, use: op.token == null ? null : tokens[op.token] }, foe: rec, damage: op.damage });
    } else if (kind === 'chips') r = mpow.martialHudChips(me, now);
    op.out = {
      r,
      health: [h0, me.health],
      fatigue: fin(me.fatigue),
      owed: foes.map((f) => takeOwed(f)),
      casts: [...casts],
      says: [...says],
    };
    ops.push(op);
  }
  add('script', [ops.map(({ out, ...rest }) => rest)], ops.map((o) => o.out));
}

console.log(`sysa c_martial: ${write('c_martial.json')} cases`);
