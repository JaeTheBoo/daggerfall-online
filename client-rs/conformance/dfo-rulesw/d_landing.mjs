// src/scenes/hostCombat.js, a blow landing (applyDamageToNonPlayer, windupFeedback, windupTag, foeMeleeReaches,
// landBlowEffect) and the first meeting's tongue (tryLanguagePacification), against the Rust (crates/dfo-rulesw
// landing, kit).
//
// Stand-in foes carry only the fields the laws read; stand-in audio, hit effects and pool doors record what they were
// handed. Math.random is the case's own die here (the hit clip draws on it), recorded like the pool's dice.
const src = '../../../src/';
const H = await import(`${src}scenes/hostCombat.js`);
const { windupHolds, tacticsNow, LOCAL_TARGET } = await import(`${src}ai/tactics.js`);
const { ENEMY_BASICS } = await import(`${src}characters/enemy/enemyBasics.js`);
const { swingSoundFor } = await import(`${src}systems/soundClips.js`);
const { drainBlowEffects } = await import(`${src}systems/blowEffects.js`);
const { totalWeight } = await import(`${src}systems/inventory.js`);
const { setValue } = await import(`${src}systems/settings/settings.js`);
const { ruleswCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleswCases();
const rng = mulberry32(14014);
const pick = (a) => a[Math.floor(rng() * a.length)];
const pt = () => [rng() * 20 - 10, rng() * 3, rng() * 20 - 10];
const dice = () => {
  const drawn = [];
  return { r: () => { const v = rng(); drawn.push(v); return v; }, drawn };
};

// the parry table, every kind
for (let id = -1; id <= 300; id++) add('parrySounds', [id], !!ENEMY_BASICS[id]?.parrySounds);

const TYPES = [0, 3, 7, 12, 20, 21, 128, 130, 140, 145, 146];
const WEAPONS = [null, { templateIndex: 120 }, { templateIndex: 126 }, { templateIndex: 130 }, { templateIndex: 113 }];
for (let n = 0; n < 700; n++) {
  const on = rng() < 0.8;
  setValue('Enhancements', 'CombatVoices', on);
  const damage = pick([0, 0, 1, 4, 12, 30, 80]);
  const weapon = pick(WEAPONS);
  const bowAttack = rng() < 0.2;
  const aClass = rng() < 0.5;
  const aFeet = rng() < 0.9 ? pt() : null;
  let broke = 0;
  const attacker = { entity: { isClass: aClass }, ai: aFeet ? { feet: aFeet } : undefined };
  if (rng() < 0.6) attacker.breakConcealment = () => { broke++; };
  const mobileType = pick(TYPES);
  const tClass = rng() < 0.5;
  const basics = rng() < 0.85 ? { weight: pick([0, 40, 200, 1000]), bloodIndex: pick([undefined, 0, 2]), parrySounds: rng() < 0.4 } : undefined;
  const items = rng() < 0.5 ? [] : [{ weightInKg: pick([1, 5.5, 30]), stackCount: 1 }];
  const hasAi = rng() < 0.92;
  const windup = hasAi && rng() < 0.2;
  const ai = hasAi ? {
    feet: pt(), height: pick([1.8, 2.4, 1]), knockbackSpeed: pick([0, 0, 1, 50]), knockbackDir: pick([undefined, [0, 0, 1]]),
    canAct: true, ...(windup ? { _tac: { state: 'windup', blow: { kind: 'slam' } } } : {}),
  } : undefined;
  let hostile = null;
  if (ai) ai.makeEnemyHostileToAttacker = (a, at) => { hostile = [a === attacker, at]; };
  const gender = pick(['male', 'female', undefined]);
  const target = {
    gender, mobileType, ai,
    entity: { isClass: tClass, gender, basics, items, staffBoss: rng() < 0.1, maxHealth: pick([undefined, 50, 200]) },
  };
  if (rng() < 0.3) target.voiceRace = pick([1, 2, 4]);
  const race0 = target.voiceRace ?? null;
  const holds = ai ? windupHolds(ai) : false;
  const before = hasAi ? { feet: ai.feet, height: ai.height, knockbackSpeed: ai.knockbackSpeed, knockbackDir: ai.knockbackDir ?? null } : null;
  const direction = pick([null, [1, 0, 0]]);
  const d = dice();
  const u = dice();
  const realRandom = Math.random;
  Math.random = u.r;
  const played = [];
  const blood = [];
  let dealt = null;
  const audio = { play3d: (clip, at, vol, o) => played.push([clip, at, vol, o.maxDistance]) };
  const hitEffects = { showBloodSplash: (i, at, _n, hit) => blood.push([i, at, hit != null]) };
  const got = H.applyDamageToNonPlayer(attacker, target, {
    weapon, direction, bowAttack, audio, hitEffects, rolls: d.r,
    calculateAttackDamage: () => damage, dealDamage: (t, dmg) => { dealt = [t === target, dmg]; },
  });
  Math.random = realRandom;
  add('applyDamageToNonPlayer', [damage, swingSoundFor(weapon), weapon != null, aClass, aFeet,
    before,
    holds, target.entity.staffBoss, tClass, gender ?? null, basics ? [basics.weight, basics.bloodIndex ?? null, basics.parrySounds] : null,
    totalWeight(items), mobileType, target.entity.maxHealth ?? null, race0, direction, bowAttack, d.drawn, u.drawn, on, !!attacker.breakConcealment],
  [got, broke, played, blood, dealt, hostile, ai ? [ai.knockbackSpeed, ai.knockbackDir ?? null] : null, target.voiceRace ?? null]);
}

// a blow's word on a wind-up: its sounds and the tag
for (let n = 0; n < 300; n++) {
  const word = pick([null, 'hold', 'break', 'stagger', 'stagger']);
  const mobileType = pick([...TYPES, 146, 146, 8, 24]);
  const quietVoice = rng() < 0.3;
  const hasAi = rng() < 0.92;
  const f = { mobileType, quietVoice, ai: hasAi ? { feet: pt(), height: pick([1.8, undefined, 3]) } : undefined };
  const played = [];
  const clang = [];
  const shook = [];
  const d = dice();
  H.windupFeedback(word, f, {
    audio: { play3d: (clip, at, vol, o) => played.push([clip, at, vol, o.maxDistance, o.pitch ?? null]) },
    hitEffects: { showMissEffect: (k, at, o) => clang.push([k, at, o.scale]) },
    shake: (s) => shook.push(s), rolls: d.r,
  });
  const open = rng() < 0.5;
  const tag = H.windupTag(word, { entity: null }, open);
  add('windup', [word, mobileType, quietVoice, f.ai ? [f.ai.feet, f.ai.height ?? 1.8] : null, open, d.drawn], [played, clang, shook, tag]);
}

// a foe's swing reaches
for (let n = 0; n < 400; n++) {
  const now = tacticsNow();
  const ai = { feet: pt(), yaw: rng() * 7 - 3.5, _dist: pick([0.1, 0.24, 1, 2, 2.25, 2.3, 5]), inSight: rng() < 0.8 };
  const verdict = pick([undefined, null, true, false]);
  if (verdict !== undefined) ai._blowVerdict = verdict;
  const at = pick([undefined, now, now - 0.5, now - 2]);
  if (at !== undefined) ai._blowAt = at;
  const forKey = pick([undefined, LOCAL_TARGET, 'peer9']);
  if (forKey !== undefined) ai._blowFor = forKey;
  const mult = pick([undefined, 1.5]);
  ai._blowMult = mult;
  const feet = [ai.feet[0] + rng() * 4 - 2, ai.feet[1], ai.feet[2] + rng() * 4 - 2];
  const r = H.foeMeleeReaches(ai, feet);
  add('foeMeleeReaches', [ai.feet, ai.yaw, ai._dist, ai.inSight, verdict ?? null, at === undefined ? null : at - now, forKey === undefined ? null : forKey === LOCAL_TARGET ? 'local' : 'other', feet, mult ?? null],
    [r, ai._blowVerdict ?? null, ai._blowMult ?? null]);
}

// a landing on the player
for (let n = 0; n < 200; n++) {
  const now = 10 + rng() * 5;
  const ai = { feet: pt() };
  const fx = pick([null, { kind: 'slam', iron: false, at: now - 0.2 }, { kind: 'lunge', iron: true, at: now - 0.9 }, { kind: 'charge', iron: false, at: now - 3 }]);
  if (fx) ai._blowFx = fx;
  const dmg = pick([0, 5, -1, NaN, 20]);
  const feet = rng() < 0.85 ? pt() : null;
  const r = H.landBlowEffect({ ai, entity: null }, dmg, feet, now);
  const pushed = [];
  drainBlowEffects({ motor: { blowPush: (x, z) => pushed.push([x, z]), blowKnockDown: () => false }, now });
  add('landBlowEffect', [fx ? [fx.kind, fx.iron, fx.at - now] : null, ai.feet, dmg, feet], [r, ai._blowFx ?? null, pushed]);
}

// the first meeting's tongue
for (let n = 0; n < 300; n++) {
  const enc = rng() < 0.85;
  const ai = { justEncountered: enc, isHostile: true };
  const lang = pick([-1, 25, 27, 26, 28, 24, 29]);
  const ok = rng() < 0.5;
  const quest = rng() < 0.1;
  const immune = rng() < 0.1;
  let said = null;
  let langAsked = 0;
  const player = { skillUses: Object.fromEntries(Array.from({ length: 35 }, (_, i) => [i, 0])) };
  const r = H.tryLanguagePacification(ai, { pacifyImmune: immune }, 7, player, {
    enemyLanguageSkill: () => { langAsked++; return lang; },
    calculateEnemyPacification: () => ok, say: (s) => { said = s; }, isQuestFoe: quest,
  });
  add('tryLanguagePacification', [enc, quest, immune, lang, ok],
    [r, ai.justEncountered, ai.isHostile, said != null, langAsked, player.skillUses[lang] ?? 0]);
}
console.log(`d_landing: ${write('d_landing.json')} cases`);
