// The Legendary powers (crates/dfo-loot powers): scenarios of a wearer, a kit of pieces carrying every power and every
// line kind that does something, a scene of foes, and a run of blows, strikes, landed blows, hurts, kills, casts and
// rounds on one clock - each op's answer, the door's hurts and debts, the lines said, the gold, the items, the casts and
// the wearer's health and magicka after it. The powers' own chance is seeded per scenario and its draws are counted.
// The pure laws (the foe's group, an element's share, the ceilings, the haste bundle) get cases of their own.
import { lootCases } from './cases.mjs';
await import('../items/boot.mjs');
const src = '../../../src/';
const LP = await import(`${src}systems/loot/lootPowers.js`);
const R = await import(`${src}systems/loot/lootRarity.js`);
const { GILDED_RECORDS } = await import(`${src}systems/gilded.js`);
const { seededRolls } = await import(`${src}systems/seededRolls.js`);
const { setPref } = await import(`${src}systems/uiPrefs.js`);
const { setPlayerDoor, takeOwed } = await import(`${src}systems/playerDoor.js`);
const { setSigilDueling } = await import(`${src}systems/sigil/sigil.js`);
const SP = await import(`${src}systems/sigil/sigilSetPowers.js`);
const { playerBlowCameToNothing } = await import(`${src}characters/playerEntity.js`);
const { setSpoilHome } = await import(`${src}systems/spoilHome.js`);
const { setWorldMinutes, skyMinutes } = await import(`${src}systems/worldTick.js`);
const { isNight } = await import(`${src}world/worldClock.js`);
const { healthShare } = await import(`${src}combat/healthShare.js`);
const { hasSpecialAbility, SPECIAL_ABILITY, restIgnoresNoRegen } = await import(`${src}systems/rest/rest.js`);
const { effectSchool } = await import(`${src}systems/spellcost.js`);
const PC = await import(`${src}systems/powerCeiling.js`);
const { careerTolerance } = await import(`${src}systems/spellcast.js`);

const c = lootCases();
const range = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => a + i);

// ── the pure laws ─────────────────────────────────────────────────
const CAREERS = [...range(0, 45), 128, 140, 146, 270, 289, 290, -1, 1.5, NaN];
for (const ci of CAREERS)
  for (const human of [false, true]) {
    const foe = { careerIndex: ci, affinity: human ? 'Human' : 'Monster' };
    c.add('foeGroup', [ci, human, false], LP.foeGroup(foe));
  }
c.add('foeGroup', [3, false, true], LP.foeGroup({ careerIndex: 3, isPlayer: true }));
const FLAGS = [0, 2, 4, 8, 16, 32, 64, 56, 62, 255, 1.9, -1, 2 ** 32 + 8];
for (const el of ['fire', 'frost', 'shock', 'poison', 'magic', 'water', null])
  for (const [i, f] of FLAGS.entries()) {
    const career = { resistanceFlags: f, immunityFlags: FLAGS[(i + 3) % FLAGS.length], lowToleranceFlags: FLAGS[(i + 5) % FLAGS.length], criticalWeaknessFlags: FLAGS[(i + 7) % FLAGS.length] };
    c.add('elementShare', [career, el], LP.elementShare({ career }, el));
    for (const flag of [0, 2, 4, 8, 16, 32, 64]) c.add('careerTolerance', [career, flag], careerTolerance(career, flag));
  }
for (const p of [{ speed: 20, rounds: 2 }, { speed: 5, rounds: 0 }, { speed: 7, rounds: 3.7 }, { speed: 1, rounds: -4 }, { speed: 9 }])
  c.add('hasteBundle', [p], LP.hasteBundle(p));
{
  const regs = ['sigil', 'sets', 'loot', 'firmament', 'mastery', 'martial', 'arcane', null, 'nope'];
  for (let i = 0; i < 300; i++) {
    const r = seededRolls(`ceiling ${i}`);
    const open = r() < 0.8;
    const steps = [];
    for (let s = 0; s < 1 + Math.floor(r() * 6); s++) {
      const kind = r() < 0.5 ? 'blow' : 'guard';
      const reg = regs[Math.floor(r() * regs.length)];
      const pct = [Math.floor(r() * 300) - 20, r() * 80, NaN, Infinity, 0, 55, 240][Math.floor(r() * 7)];
      steps.push([kind, reg, pct]);
    }
    const wasB = open ? PC.openBlowCeiling() : null;
    const wasG = open ? PC.openGuardCeiling() : null;
    const out = steps.map(([kind, reg, pct]) => (kind === 'blow' ? PC.blowRoom(pct, reg) : PC.guardRoom(pct, reg)));
    const prod = PC.ceilingProducts();
    if (open) {
      PC.closeBlowCeiling(wasB);
      PC.closeGuardCeiling(wasG);
    }
    c.add('ceiling', [open, steps], { out, prod });
  }
}

// ── the kit ───────────────────────────────────────────────────────
const powerIds = [
  ...R.allLegendaries().map((r) => r.id).filter((id) => R.powerOf(id)),
  ...GILDED_RECORDS.map((g) => g.id),
];
const groupOf = (id) => R.legendaryById(id)?.group ?? GILDED_RECORDS.find((g) => g.id === id)?.group ?? 'Weapons';
const TEMPLATES = {
  Weapons: [113, 116, 120, 121, 124, 560, 562, 563],
  Armor: [102, 103, 105, 108, 109, 111],
  Jewellery: [133, 135, 137, 139],
  Clothing: [154, 155, 163, 191, 192, 200, 143],
};
const LINE_KINDS = ['elemental', 'slayer', 'leech', 'thorns', 'focus', 'potency', 'wellspring', 'castSpeed', 'damage'];
const PARAMS = { elemental: ['fire', 'frost', 'shock', 'poison'], slayer: ['undead', 'daedra', 'humanoid', 'animal', 'dragon'] };
const pick = (r, list) => list[Math.floor(r() * list.length)];

function line(r) {
  const id = pick(r, LINE_KINDS);
  const a = { id, value: pick(r, [1, 2, 3, 5, 6, 8, 10, 12, 15, 20, 25, 30, 0, 2.5, 40]) };
  if (PARAMS[id]) a.param = pick(r, PARAMS[id]);
  if (r() < 0.12) a.gem = 'ruby';
  return a;
}
function piece(r, id, lead = false) {
  const g = id ? groupOf(id) : pick(r, ['Weapons', 'Armor', 'Jewellery', 'Clothing']);
  const ti = lead && g === 'Weapons' && r() < 0.5 ? pick(r, [120, 121, 560, 562]) : pick(r, TEMPLATES[g]);
  const group = g === 'Clothing' ? (ti < 182 ? 'MensClothing' : 'WomensClothing') : g;
  const it = { group, templateIndex: ti, name: 'Piece' };
  if (g === 'Clothing') it.variant = Math.floor(r() * 6);
  const t = r();
  if (id && t < 0.65) Object.assign(it, { rarity: 'legendary', legendary: id });
  else if (id && t < 0.85) Object.assign(it, { rarity: 'rare', imprint: id });
  else if (id) Object.assign(it, { rarity: 'gilded', gilded: id });
  else it.rarity = pick(r, ['magic', 'rare', 'common']);
  it.affixes = Array.from({ length: Math.floor(r() * 4) }, () => line(r));
  if (r() < 0.05) it.affixes = 'none';
  return it;
}

// ── the scenarios ─────────────────────────────────────────────────
let clock = 0;
LP._setLootPowersClockForTests(() => clock);
SP._setSetPowersClockForTests(() => clock);
let says = [];
let draws = 0;
let spire = null;
SP.setSpireRecovery(() => spire);
const RESTORATION = [];
for (let t = 0; t < 40; t++) for (let s = 0; s < 8; s++) if (effectSchool({ type: t, subType: s }) === 23) RESTORATION.push([t, s]);
const DRILLS = {};
for (const k of ['dawnward', 'bedrock', 'hex', 'bulwark', 'evade', 'laststand', 'unyielding']) DRILLS[k] = ['landed', 'landed', 'dmg'];
for (const k of ['toll', 'undertow', 'broadside', 'flow', 'firstblood', 'chain', 'hammerfall', 'quake', 'echo', 'dragonfire', 'fists', 'conduit', 'venom', 'execute', 'moon', 'bane', 'sanctified', 'unaware'])
  DRILLS[k] = ['strike', 'blow', 'blow', 'kill'];
for (const k of ['grace', 'vigil']) DRILLS[k] = ['save', 'hurt', 'hurt', 'round', 'redoubt', 'heal', 'chips'];
for (const k of ['haste', 'tribute', 'siphon', 'rage']) DRILLS[k] = ['kill', 'strike', 'round', 'chips'];
for (const k of ['regen', 'attune']) DRILLS[k] = ['round', 'heal'];
const OTHER = [[1, 0], [2, 0], [3, 1], [5, 2], [9, 6], [12, 0], [-1, -1]];

function scenario(i) {
  const r = seededRolls(`powers scen ${i}`);
  LP._resetLootPowersForTests();
  says = [];
  LP.setLootPowersVoice({ say: (l) => says.push(l) });
  const rand = seededRolls(`powers rand ${i}`);
  LP._setLootPowersRandForTests(() => {
    draws++;
    return rand();
  });
  clock = 100 + Math.floor(r() * 50);
  spire = null;
  const on = r() < 0.95;
  setPref(R.LOOT_RARITY_KEY, on);
  const dueling = r() < 0.05;
  setSigilDueling(dueling);
  const served = r() < 0.15;
  setSpoilHome(served ? { spoil() {} } : null, served ? 'on' : 'log');
  setWorldMinutes(Math.floor(r() * 1440));
  const night = isNight(skyMinutes());

  // the kit: a run of pieces, most with a power, a few the same Legendary (counted once)
  const n = 1 + Math.floor(r() * 6);
  const focus = i % 5 === 4 ? null : powerIds[i % powerIds.length]; // every power leads scenarios of its own
  const kit = [];
  for (let k = 0; k < n; k++) {
    const id = k === 0 && focus ? focus : r() < 0.75 ? pick(r, powerIds) : null;
    kit.push(piece(r, id, k === 0));
  }
  if (r() < 0.15) kit.push(structuredClone(kit[0]));
  const slots = [];
  for (const it of kit) {
    if (r() < 0.2) slots.push(null);
    slots.push(it);
  }
  const who = r();
  const me = {
    isPlayer: true,
    equip: { slots },
    health: 10 + Math.floor(r() * 200),
    maxHealth: 0,
    magicka: Math.floor(r() * 150),
    maxMagicka: 0,
    goldPieces: 0,
    career: { abilityFlagsAndSpellPointsBitfield: r() < 0.2 ? 8 : 0 },
  };
  me.maxHealth = me.health + Math.floor(r() * 200);
  me.maxMagicka = r() < 0.1 ? 0 : me.magicka + Math.floor(r() * 150);
  if (r() < 0.85) me.items = [];
  if (who < 0.08) Object.assign(me, { peer: true, servedPlayer: true }); // a game server's record
  else if (who < 0.12) me.peer = true; // a peer's stand-in: no powers of its own
  const noRegen = hasSpecialAbility(me.career, SPECIAL_ABILITY.NoRegenSpellPoints) && !restIgnoresNoRegen();
  // other weapons in hand: never worn
  const spares = [0, 1, 2].map(() => piece(r, r() < 0.4 ? pick(r, powerIds) : null)).map((it) => ({ ...it, group: 'Weapons', templateIndex: pick(r, TEMPLATES.Weapons) }));

  // the foes and the door
  const foes = [];
  for (let k = 0; k < 3 + Math.floor(r() * 5); k++) {
    const flags = () => pick(r, [0, 0, 0, 8, 16, 32, 4, 2, 56]);
    const f = {
      isPlayer: r() < 0.04,
      affinity: r() < 0.2 ? 'Human' : 'Monster',
      careerIndex: pick(r, [...range(0, 42), 16, 34, 40, 289, 270]),
      career: { resistanceFlags: flags(), immunityFlags: flags(), lowToleranceFlags: flags(), criticalWeaknessFlags: flags() },
      health: Math.floor(r() * 120) - 5,
      maxHealth: 100,
      level: pick(r, [0, 1, 5, 12, 30, 2.7, -3]),
      mobileType: r() < 0.06 ? 146 : Math.floor(r() * 40),
    };
    if (r() < 0.05) f.health = undefined;
    if (r() < 0.04) f.warded = true;
    if (r() < 0.05) f.team = 'PlayerAlly';
    if (r() < 0.03) f.mobileTeam = 'PlayerAlly';
    if (r() < 0.1) {
      f.relayHealth = true;
      const s = pick(r, [null, 0.1, 0.3, 0.7, 1.4, -1]);
      f.relayShare = () => s;
    }
    foes.push(f);
  }
  const hasDoor = r() < 0.9;
  const clearK = r() < 0.3 ? 2 + Math.floor(r() * 5) : 0;
  const recs = [];
  foes.forEach((f, k) => {
    if (r() < 0.15) return; // a body the relay runs: no record
    const span = r() < 0.5 ? 4 : 10;
    const rec = { entity: f, dead: r() < 0.1, ai: r() < 0.06 ? {} : { feet: [r() * span - span / 2, r() < 0.15 ? 3 + r() * 2 : r(), r() * span - span / 2], isHostile: r() < 0.08 ? false : true } };
    recs.push([k, rec]);
  });
  const log = [];
  const cast = r() < 0.8;
  const door = {
    foes: () => recs.map(([, rec]) => rec),
    hurtFoe: (f, n, word) => log.push(['hurt', foes.indexOf(f.entity), n, word ?? null]),
    player: () => me,
    ...(clearK ? { clear: (a, b) => Math.floor(a[0] + b[2]) % clearK !== 0 } : {}),
    ...(cast ? { castOnPlayer: (b) => log.push(['cast', b]) } : {}),
  };
  setPlayerDoor(hasDoor ? door : null);

  const keyOf = (w) => (w == null ? null : kit.includes(w) ? 1000 + kit.indexOf(w) : 2000 + spares.indexOf(w));
  const weapons = [null, ...kit.filter((it) => it.group === 'Weapons'), ...spares];
  const args = {
    kit, slots: slots.map((s) => (s ? kit.indexOf(s) : null)), spares, me: { ...me, equip: undefined, career: undefined }, noRegen,
    on, dueling, served, night, hasDoor, cast, clearK,
    foes: foes.map((f) => ({ isPlayer: f.isPlayer, warded: !!f.warded, human: f.affinity === 'Human', careerIndex: f.careerIndex, career: f.career, share: healthShare(f), level: f.level, mobileType: f.mobileType, teamAlly: f.team === 'PlayerAlly', mobileTeamAlly: f.mobileTeam === 'PlayerAlly' })),
    recs: recs.map(([k, rec]) => ({ foe: k, dead: rec.dead, feet: rec.ai.feet ?? null, hostile: rec.ai.isHostile ?? null, health: rec.entity.health ?? null })),
    ops: [],
  };
  const answers = [];
  let lastT = null;
  const foeOrNull = () => (r() < 0.05 ? null : lastT && r() < 0.4 ? lastT : pick(r, foes));
  const lead = kit[0].group === 'Weapons' ? kit[0] : null;
  const ceil = () => (r() < 0.4 ? Array.from({ length: Math.floor(r() * 3) }, () => [pick(r, ['sets', 'loot', 'sigil', 'mastery']), Math.floor(r() * 250)]) : null);
  let next = null; // a kill or a blow that follows the last op at once
  let lastA = null;
  for (let s = 0; s < 30 + Math.floor(r() * 30); s++) {
    clock += next ? 0 : pick(r, [0, 0, 0.2, 0.5, 1, 2, 5, 9, 30, 70, 200]);
    if (r() < 0.06) spire = pick(r, [null, 'eg:1', 'eg:2']);
    const forced = next;
    next = null;
    const drill = DRILLS[focus ? R.powerOf(focus)?.kind : ''];
    const kind = forced ?? (drill && r() < 0.5 ? pick(r, drill) : null) ?? pick(r, ['blow', 'blow', 'blow', 'strike', 'strike', 'strike', 'follow', 'landed', 'landed', 'thorns', 'dmg', 'dmg', 'dmg', 'save', 'hurt', 'kill', 'kill', 'cost', 'power', 'pierce', 'speed', 'absorb', 'find', 'fold', 'chips', 'round', 'round', 'redoubt', 'heal']);
    const op = { kind, at: clock, spire };
    const w = lead && r() < 0.5 ? lead : pick(r, weapons);
    const wraps = r() < 0.2 ? pick(r, weapons) : null;
    const info = { unaware: r() < 0.3, estimate: r() < 0.1, blow: pick(r, [undefined, true, false]), wraps: wraps ? keyOf(wraps) : null };
    const jinfo = { unaware: info.unaware, estimate: info.estimate, blow: info.blow, wraps };
    let res = null;
    if (kind === 'blow' || kind === 'strike' || kind === 'follow') {
      const t = foeOrNull();
      const dmg = pick(r, [0, 1, 3, 7, 12, 25, 60, 140, -2, 4.5]);
      const asFoe = kind === 'blow' && r() < 0.05;
      if (t) lastT = t;
      if (kind === 'strike' && t && r() < 0.35) next = 'kill';
      Object.assign(op, { w: keyOf(w), t: t ? foes.indexOf(t) : null, dmg, info, asFoe });
      if (kind === 'blow') {
        op.ceil = ceil();
        const was = op.ceil ? PC.openBlowCeiling() : null;
        for (const [reg, p] of op.ceil ?? []) PC.blowRoom(p, reg);
        res = LP.lootBlow(w, dmg, asFoe ? foes[0] : me, t, jinfo);
        if (op.ceil) PC.closeBlowCeiling(was);
      } else if (kind === 'strike') LP.lootStrike(me, t, dmg, w, jinfo);
      else LP.lootFollowUps(me, t, dmg, w, jinfo);
    } else if (kind === 'landed') {
      const a = foeOrNull();
      if (a) lastA = a;
      if (r() < 0.3) next = r() < 0.5 ? 'dmg' : 'landed';
      Object.assign(op, { a: a ? foes.indexOf(a) : null, took: pick(r, [0, 1, 5, 20, -1]), served: r() < 0.2 });
      LP.lootLanded(me, a, op.took, op.served);
    } else if (kind === 'thorns') {
      const a = foeOrNull();
      op.a = a ? foes.indexOf(a) : null;
      LP.lootThorns(me, a);
    } else if (kind === 'dmg') {
      const a = r() < 0.7 ? (lastA && r() < 0.5 ? lastA : pick(r, foes)) : null;
      Object.assign(op, { a: a ? foes.indexOf(a) : null, dmg: pick(r, [0, 1, 2, 6, 15, 40, 90, 300, 3.5]), ceil: ceil() });
      playerBlowCameToNothing({ isPlayer: true }); // a mark a peer's door never took is no blow of this one
      if (a) SP.remarkPlayerBlow({ attacker: a });
      playerBlowCameToNothing(me);
      const was = op.ceil ? PC.openGuardCeiling() : null;
      for (const [reg, p] of op.ceil ?? []) PC.guardRoom(p, reg);
      res = LP.lootDamageMod(me, op.dmg);
      if (op.ceil) PC.closeGuardCeiling(was);
    } else if (kind === 'save') res = LP.lootDeathSave(me);
    else if (kind === 'hurt') {
      const before = me.health;
      const after = pick(r, [1, 0, Math.floor(before / 2), Math.floor(me.maxHealth * 0.2), before - 3]);
      Object.assign(op, { before, after, saved: r() < 0.15 });
      me.health = after;
      LP.lootHurt(me, { before, after, saved: op.saved });
    } else if (kind === 'kill') {
      if (!hasDoor) continue;
      const f = r() < 0.05 ? null : lastT && r() < 0.5 ? lastT : pick(r, foes);
      op.f = f ? foes.indexOf(f) : null;
      LP.lootKill(f);
    } else if (kind === 'cost') {
      const fx = Array.from({ length: Math.floor(r() * 3) }, () => pick(r, r() < 0.6 ? RESTORATION : OTHER));
      Object.assign(op, { sp: pick(r, [0, 10, 33, 75, 120.5]), fx: r() < 0.1 ? null : fx });
      res = LP.lootCastCost(me, op.sp, op.fx ? { effects: op.fx.map(([type, subType]) => ({ type, subType })) } : null);
    } else if (kind === 'power' || kind === 'pierce') {
      const t = foeOrNull();
      op.t = t ? foes.indexOf(t) : null;
      res = kind === 'power' ? LP.lootSpellPower(me, t) : LP.lootSpellPierce(me, t);
    } else if (kind === 'speed') res = LP.lootCastSpeed(me);
    else if (kind === 'absorb') res = LP.lootAbsorbChance(me);
    else if (kind === 'find') {
      if (!hasDoor) continue;
      res = LP.lootFind();
    } else if (kind === 'fold') res = LP.wardrobeFold(me);
    else if (kind === 'chips') res = LP.lootHudChips(me);
    else if (kind === 'round') LP.lootRound(me);
    else if (kind === 'redoubt') SP.spireRedoubtTaken();
    else if (kind === 'heal') {
      Object.assign(op, { health: Math.max(1, Math.floor(r() * me.maxHealth)), magicka: Math.floor(r() * (me.maxMagicka + 1)) });
      me.health = op.health;
      me.magicka = op.magicka;
    }
    const owed = foes.map((f) => takeOwed(f));
    args.ops.push(op);
    answers.push({ res: res ?? null, log: log.splice(0), owed, says: says.splice(0), gold: me.goldPieces, items: me.items ? me.items.map((it) => [it.templateIndex, it.stackCount ?? 1]) : null, health: me.health, magicka: me.magicka, draws });
  }
  draws = 0;
  return [args, answers];
}

for (let i = 0; i < 1500; i++) {
  const [args, answers] = scenario(i);
  c.add('scenario', [i, args], answers);
}
setPlayerDoor(null);
console.log('powers', c.write('powers.json'));
