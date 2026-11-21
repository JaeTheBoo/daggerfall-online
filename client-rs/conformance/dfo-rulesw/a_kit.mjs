// src/scenes/hostCombat.js, the weapon and kit laws (attackSkillOf, isBowWeapon, hasBowAttack, tallySwingSkills,
// backstabChanceOf), the area's hostility (makeEnemiesHostile), the aimed shot's loose (takeAimedShot, aimedDirection,
// aimedArrowMeta, aimedBlowInfo) and the plain foe's keep and the wild gold (plainFoeLootKeep, wildLootAfter), against
// the Rust (crates/dfo-rulesw kit).
const src = '../../../src/';
const H = await import(`${src}scenes/hostCombat.js`);
const { SKILLS } = await import(`${src}systems/skills.js`);
const { rulestCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulestCases();
const rng = mulberry32(14);
const pick = (a) => a[Math.floor(rng() * a.length)];
const uses = () => Object.fromEntries(Array.from({ length: 35 }, (_, i) => [i, 0]));

// the weapon's skill, every template a hand can hold and a few that are none
const TEMPLATES = [null, undefined, -1, 0, 1.5, 99, 300, 9999, 1e6];
for (let t = 100; t <= 140; t++) TEMPLATES.push(t);
for (let t = 280; t <= 300; t++) TEMPLATES.push(t);
for (const t of TEMPLATES) {
  const w = t === undefined ? null : { templateIndex: t };
  add('attackSkillOf', [t ?? null, t === undefined], [H.attackSkillOf(w), H.isBowWeapon(w)]);
}

for (const r1 of [false, true]) for (const m of [false, true]) for (const r2 of [false, true])
  add('hasBowAttack', [r1, m, r2], H.hasBowAttack({ hasRangedAttack1: r1, castsMagic: m, hasRangedAttack2: r2 }));
add('hasBowAttack', [null], H.hasBowAttack(null));
add('swingCost', [], [H.SWING_WEAPON_FATIGUE_LOSS, H.SWING_FATIGUE_COST]);

// the swing's tally: a run of blows of mixed weights on one player, the tallies after each
for (let n = 0; n < 60; n++) {
  const player = { skillUses: uses() };
  const t = pick([null, 120, 130, 113]);
  const weights = [];
  const out = [];
  for (let k = 0; k < 16; k++) {
    const w = pick([1, 1, 0.5, 0.25, 0.7, 0.3, 0, -1, 2, NaN, Infinity, 1 / 3]);
    weights.push(w);
    H.tallySwingSkills(player, t == null ? null : { templateIndex: t }, w);
    out.push([player.skillUses[H.attackSkillOf(t == null ? null : { templateIndex: t })] ?? 0, player.skillUses[SKILLS.CriticalStrike] ?? 0]);
  }
  add('tallySwingSkills', [t, weights], out);
}

// the backstab chance and its tally
for (const away of [false, true]) for (const watch of [null, false, true]) for (const v of [5, 40, 100]) {
  const player = { skillUses: uses(), skills: { [SKILLS.Backstabbing]: v } };
  const foe = watch == null ? null : { entity: { revenant: { edge: { watchful: watch } } } };
  const chance = H.backstabChanceOf(player, away, foe);
  add('backstabChanceOf', [away, watch === true, v], [chance, player.skillUses[SKILLS.Backstabbing] ?? 0]);
}

// the area goes hostile
for (let n = 0; n < 40; n++) {
  const foes = [];
  const shape = [];
  const len = Math.floor(rng() * 6);
  for (let i = 0; i < len; i++) {
    const kind = pick(['live', 'live', 'dead', 'noai', 'null']);
    const hostile = rng() < 0.5;
    shape.push([kind, hostile]);
    foes.push(kind === 'null' ? null : { dead: kind === 'dead', ai: kind === 'noai' ? null : { isHostile: hostile } });
  }
  const flipped = H.makeEnemiesHostile(foes);
  add('makeEnemiesHostile', [shape], [flipped, foes.map((f) => f?.ai?.isHostile ?? null)]);
}
add('makeEnemiesHostile', [null], H.makeEnemiesHostile(null));

// the aimed shot's loose
for (let n = 0; n < 60; n++) {
  const shot = pick([null, 'unfired', 'fired', 'fired']);
  const yaw = pick([0, 1.2, -2.5, Math.PI, NaN, Infinity, rng() * 7 - 3.5]);
  const ai = shot == null ? {} : { _blowShot: { fired: shot === 'fired', yaw } };
  const taken = H.takeAimedShot(ai);
  const dir = [rng() * 2 - 1, rng() * 2 - 1, rng() * 2 - 1];
  const d = H.aimedDirection(dir, taken);
  const meta = H.aimedArrowMeta(taken);
  add('aimed', [shot, yaw, dir], [taken ? taken.yaw : null, ai._blowShot === null, d, meta, H.aimedBlowInfo(meta), H.aimedBlowInfo(null)]);
}

// the plain foe's keep at each stage, and the wild zone's gold
for (const q of [0, 1, 2, 3, 4, 0.5, 6]) add('plainFoeLootKeep', [q], H.plainFoeLootKeep(q));
for (let n = 0; n < 40; n++) {
  const wild = rng() < 0.7;
  const ring = pick([0, 1, 2, 3, 4, undefined]);
  const items = [];
  const shape = [];
  for (let i = 0; i < 4; i++) {
    const gold = rng() < 0.5;
    const stack = pick([undefined, 0, 1, 7, 33, 250, -3]);
    shape.push([gold, stack ?? null]);
    items.push(gold ? { group: 'Currency', templateIndex: 276, stackCount: stack } : { group: 'Weapons', templateIndex: 120, stackCount: stack });
  }
  const entity = { items, wildFoe: wild, ...(ring === undefined ? {} : { wildRing: ring }) };
  H.wildLootAfter(entity);
  add('wildLootAfter', [wild, ring ?? null, shape], items.map((it) => it.stackCount ?? null));
}
console.log(`a_kit: ${write('a_kit.json')} cases`);
