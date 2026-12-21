// A potion's keyed effects in a fight with another player: a drink tells the referee its Fortify Health, Fortify Magicka
// or elemental shield by its own code; a declared Fortify Health lifts the referee's count with the whole and the
// referee takes it back after the fight's minute; the open zone's ledgers credit a Fortify Magicka and pay for an
// elemental shield's Shield; a blow between players reads the striker's Fortify Attack and Blind; and the flag going up
// ends a potion's buffs as it ends every PvE buff, its Fortify of a vital settled.
import { test, after, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { newFighter } from '../../src/net/siege/siegeRef.js';
import { HEALTH_SHARE_WHOLE, takeHealthReport, noteRefereeChange, resetHealthShare } from '../../src/net/siege/refereeHealthShare.js';
import { DECLARE, DECLARE_MAX, VITAL_WHOLE, PVP_VITALS, PVP_POTION_FORTIFY, vitalsOf, vitalsReport, shieldPaid } from '../../src/net/wild/pvpVitals.js';
import { ownPotionCode, declarePotion, pendingDeclares, resetPvpDeclares } from '../../src/combat/pvpDeclare.js';
import { pvpPotionDrunk, setPvpFight, resetPvpPotions } from '../../src/combat/pvpPotions.js';
import { PVP_BUFF_ROUNDS } from '../../src/combat/pvpBuffs.js';
import { duelAttackerOf, duelStub, duelWeaponOf, resolveDuelStrike, DUEL_STAND_IN } from '../../src/combat/duelCombat.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { SWING_MODS } from '../../src/combat/playerWeapon.js';
import { PVP_DISPEL_KINDS, stripPvpBuffs } from '../../src/systems/wild/pvpRules.js';
import { overridePotionRecipes, potionRecipeKey } from '../../src/systems/potions.js';
import { POTION_EFFECT_KEYS, POTION_EFFECT_KINDS, ELEMENTAL_SHIELD_KEYS } from '../../src/systems/spell/potionEffects.js';
import { ONLINE_MINUTES_PER_MS } from '../../src/net/wire.js';

/** A Master's best Fortify Health, Magicka or Attack, with INT and Luck at 100 (ALCHEMY_DESIGN.md's Fortify table). */
const MASTER_BEST_PCT = 25;
const T0 = 1_000_000;

/** A fighter of a 1000 whole anchored at 500 by its first report, out of any fight. */
function anchored() {
  const f = newFighter(50, T0);
  assert.ok(takeHealthReport(f, { report: 1, share: HEALTH_SHARE_WHOLE / 2, seen: [], max: 1000 }, T0));
  assert.deepEqual([f.hp, f.max], [500, 1000]);
  return f;
}
let reportNo = 1;
/** The page's report: its health `hp` of its whole `max`, every referee word seen, with `use` declared. */
function report(f, hp, max, now, { use = undefined, opts = {} } = {}) {
  reportNo = Math.max(reportNo, f.share.report) + 1;
  const r = { report: reportNo, share: Math.round((hp * HEALTH_SHARE_WHOLE) / max), seen: [[f.share.epoch, f.share.word]], max, ...(use ? { use } : {}) };
  return takeHealthReport(f, r, now, opts);
}
/** A player's blow that took nothing: the fight is on. */
const fightOn = (f, now) => noteRefereeChange(f, 0, now, true);

test('a declared Fortify Health lifts the count with the whole in a siege, and its end takes it back: the honest drinker ends where it began', () => {
  const siege = { healsBlocked: true };
  // undeclared, a siege's count refuses the rise, and the potion's end then costs the drinker health it never had
  const bare = anchored();
  fightOn(bare, T0 + 10);
  report(bare, 750, 1250, T0 + 20, { opts: siege });
  assert.deepEqual([bare.hp, bare.max], [500, 1250], 'the whole rose, the count did not');
  report(bare, 500, 1000, T0 + 60_000, { opts: siege });
  assert.deepEqual([bare.hp, bare.max], [400, 1000], 'without the lift the end took 100 the drink never gave');
  // declared, the count rises with the whole and falls back with it
  const f = anchored();
  fightOn(f, T0 + 10);
  report(f, 750, 1250, T0 + 20, { use: [DECLARE.fortifyHealth], opts: siege });
  assert.deepEqual([f.hp, f.max], [750, 1250], 'the lift carries the potion\'s 250');
  assert.deepEqual(f.share.lift, { base: 1000, carried: 250, until: T0 + 20 + PVP_POTION_FORTIFY.ms });
  report(f, 500, 1000, T0 + 60_000, { opts: siege });
  assert.deepEqual([f.hp, f.max], [500, 1000], 'the end takes back what the lift carried, no more');
  assert.equal(f.share.lift.carried, 0, 'the fall spent the lift');
});

test('the lift carries at most the potion\'s most of the whole it rose from, and only a fresh report opens it', () => {
  const f = anchored();
  fightOn(f, T0 + 10);
  report(f, 1500, 2000, T0 + 20, { use: [DECLARE.fortifyHealth], opts: { healsBlocked: true } });
  assert.equal(f.share.lift.carried, (1000 * PVP_POTION_FORTIFY.most) / 100, 'never past the most');
  assert.deepEqual([f.hp, f.max], [800, 2000], 'the rest of the rise adds no health in a fight');
  const g = anchored();
  fightOn(g, T0 + 10);
  const stale = { report: 1, share: Math.round((750 * HEALTH_SHARE_WHOLE) / 1250), seen: [], max: 1250, use: [DECLARE.fortifyHealth] };
  takeHealthReport(g, stale, T0 + 20, { healsBlocked: true });
  assert.equal(g.share.lift, undefined, 'a report the referee already took declares nothing');
  assert.ok(PVP_POTION_FORTIFY.most >= MASTER_BEST_PCT, 'room for a Master\'s best potion');
});

test('the referee ends a lift no report ended, once, after the fight\'s minute; a drink that replaced the potion renews it', () => {
  const blocked = { healsBlocked: true };
  // the page that never says the end: past the minute the count and the whole fall by what the lift carried
  const f = anchored();
  fightOn(f, T0 + 10);
  report(f, 750, 1250, T0 + 20, { use: [DECLARE.fortifyHealth], opts: blocked });
  fightOn(f, T0 + 60_000);
  report(f, 750, 1250, T0 + 20 + PVP_POTION_FORTIFY.ms, { opts: blocked });
  assert.deepEqual([f.hp, f.max], [500, 1250], 'the referee took the 250 back; the whole claimed again lifts nothing');
  assert.equal(f.share.lift, undefined);
  // an honest page whose end is heard late: no second fall
  const g = anchored();
  fightOn(g, T0 + 10);
  report(g, 750, 1250, T0 + 20, { use: [DECLARE.fortifyHealth], opts: blocked });
  fightOn(g, T0 + 60_000);
  report(g, 500, 1000, T0 + 20 + PVP_POTION_FORTIFY.ms, { opts: blocked });
  assert.deepEqual([g.hp, g.max], [500, 1000], 'the late end lands once');
  // a second bottle half a minute on renews the lift for its own minute
  const h = anchored();
  fightOn(h, T0 + 10);
  report(h, 750, 1250, T0 + 20, { use: [DECLARE.fortifyHealth], opts: blocked });
  report(h, 750, 1250, T0 + 30_000, { use: [DECLARE.fortifyHealth], opts: blocked });
  fightOn(h, T0 + 60_000);
  report(h, 750, 1250, T0 + 20 + PVP_POTION_FORTIFY.ms, { opts: blocked });
  assert.deepEqual([h.hp, h.max], [750, 1250], 'still lifted');
  assert.equal(h.share.lift.base, 1000, 'the renewal keeps the whole it rose from');
  // the fight's minute and the referee's: a buff in a fight runs PVP_BUFF_ROUNDS rounds, the lift that and more
  assert.ok(PVP_POTION_FORTIFY.ms > PVP_BUFF_ROUNDS / ONLINE_MINUTES_PER_MS, 'the page\'s own end comes first');
  // a pool started again forgets its lift
  resetHealthShare(h, T0 + 80_000);
  assert.equal(h.share.lift, undefined);
});

test('out of a fight in the open zone the lift passes the credit a flagged rise needs', () => {
  const flagged = { sourced: true };
  const bare = anchored();
  report(bare, 750, 1250, T0 + 20, { opts: flagged });
  assert.ok(bare.hp < 700, `a flagged rise waits on credit (${bare.hp})`);
  const f = anchored();
  report(f, 750, 1250, T0 + 20, { use: [DECLARE.fortifyHealth], opts: flagged });
  assert.deepEqual([f.hp, f.max], [750, 1250]);
});

test('the open zone\'s ledgers: a Fortify Magicka credits magicka at the potion\'s most, an elemental shield pays for its Shield, each on the other potions\' clock', () => {
  const flagged = { flagged: true };
  const f = newFighter(50, T0);
  vitalsReport(f, { mp: 0, fp: 0 }, T0, flagged);
  vitalsReport(f, { use: [DECLARE.fortifyMagicka] }, T0 + 1, flagged);
  const mp = vitalsOf(f, T0 + 1).mp;
  assert.ok(Math.abs(mp - (VITAL_WHOLE * PVP_POTION_FORTIFY.most) / 100) < 1, `the most, ${mp}`);
  assert.equal(vitalsOf(f, T0 + 1).fp, 0, 'no fatigue for it');
  vitalsReport(f, { use: [DECLARE.shieldPotion] }, T0 + 2, flagged);
  assert.equal(shieldPaid(f, T0 + 2), false, 'inside the other potions\' clock: refused');
  vitalsReport(f, { use: [DECLARE.shieldPotion] }, T0 + 1 + PVP_VITALS.potionMs, flagged);
  assert.equal(shieldPaid(f, T0 + 1 + PVP_VITALS.potionMs), true, 'the bottle paid for the Shield');
  assert.equal(shieldPaid(f, T0 + 1 + PVP_VITALS.potionMs + PVP_VITALS.buffMs), false, 'for a buff\'s minute');
  // a paid Shield's share stands in a flagged report; the health potion and the fatigue potion keep their own credit
  takeHealthReport(f, { report: 1, share: HEALTH_SHARE_WHOLE, seen: [], shield: 10 }, T0 + 2 + PVP_VITALS.potionMs, { sourced: true });
  assert.equal(f.share.shield, 10);
  vitalsReport(f, { use: [DECLARE.otherPotion] }, T0 + 2 + 2 * PVP_VITALS.potionMs, flagged);
  assert.equal(vitalsOf(f, T0 + 2 + 2 * PVP_VITALS.potionMs).fp, PVP_VITALS.fpPotion, 'an other potion still credits fatigue');
  const g = newFighter(50, T0);
  vitalsReport(g, { mp: 0, fp: 0 }, T0, flagged);
  vitalsReport(g, { use: [DECLARE.fortifyHealth] }, T0 + 1, flagged);
  assert.deepEqual([Math.round(vitalsOf(g, T0 + 1).mp), vitalsOf(g, T0 + 1).fp, vitalsOf(g, T0 + 1).credit > 1], [0, 0, false], 'a Fortify Health is the count\'s lift, no ledger\'s credit');
});

afterEach(() => {
  resetPvpDeclares();
  resetPvpPotions();
});
const RECIPES = [];
/** The recipe key of a test bottle whose one effect is `effect`. */
function bottleOf(effect) {
  const ingredients = [900 + RECIPES.length, 950 + RECIPES.length];
  RECIPES.push({ name: `pvp${RECIPES.length}`, price: 1, ingredients, effect, displayName: effect, textureRecord: 0, settings: { magnitudeBaseLow: 20, magnitudeBaseHigh: 20, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, durationBase: 10, durationMod: 0 } });
  overridePotionRecipes(RECIPES);
  return potionRecipeKey(ingredients);
}
after(() => overridePotionRecipes([]));

test('a drink in a fight declares its first effect\'s own code where the referee credits it, else its kind', () => {
  assert.equal(ownPotionCode({ key: POTION_EFFECT_KEYS.fortifyHealth }), DECLARE.fortifyHealth);
  assert.equal(ownPotionCode({ key: POTION_EFFECT_KEYS.fortifyMagicka }), DECLARE.fortifyMagicka);
  for (const key of Object.values(ELEMENTAL_SHIELD_KEYS)) assert.equal(ownPotionCode({ key }), DECLARE.shieldPotion, key);
  for (const e of [{ key: POTION_EFFECT_KEYS.fortifyFatigue }, { key: POTION_EFFECT_KEYS.fortifyAttack }, { type: 10, subType: 8 }, null])
    assert.equal(ownPotionCode(e), null, JSON.stringify(e));
  const codes = [DECLARE.fortifyHealth, DECLARE.fortifyMagicka, DECLARE.shieldPotion];
  assert.ok(codes.every((c) => c > DECLARE.otherPotion && c < DECLARE.kit && c <= DECLARE_MAX), 'inside the wire\'s range, apart from the kit');
  declarePotion('other', { key: POTION_EFFECT_KEYS.fortifyHealth });
  declarePotion('other', { key: POTION_EFFECT_KEYS.fortifyFatigue });
  declarePotion('health', { type: 10, subType: 8 });
  assert.deepEqual(pendingDeclares(), [DECLARE.fortifyHealth, DECLARE.otherPotion, DECLARE.hpPotion]);
  resetPvpDeclares();
  // the real door: a bottle drunk in a fight
  setPvpFight(true);
  pvpPotionDrunk({ potionRecipeKey: bottleOf(POTION_EFFECT_KEYS.fortifyMagicka) }, 1000);
  pvpPotionDrunk({ potionRecipeKey: bottleOf(ELEMENTAL_SHIELD_KEYS.frost) }, 1000 + PVP_VITALS.potionMs);
  assert.deepEqual(pendingDeclares(), [DECLARE.fortifyMagicka, DECLARE.shieldPotion]);
  setPvpFight(false);
  pvpPotionDrunk({ potionRecipeKey: bottleOf(POTION_EFFECT_KEYS.fortifyHealth) }, 99_000);
  assert.deepEqual(pendingDeclares(), [DECLARE.fortifyMagicka, DECLARE.shieldPotion], 'out of a fight no referee is told');
});

const stats = { strength: 62, intelligence: 40, willpower: 45, agility: 58, endurance: 55, personality: 40, speed: 52, luck: 47 };
/** A novice with no expertise, whose chance to hit sits under the 97 ceiling, so Blind has room to take from it. */
const mkPlayer = (activeEffects = []) => ({ isPlayer: true, level: 9, raceId: 2, stats: { ...stats }, skills: Object.fromEntries(Array.from({ length: 35 }, (_, i) => [i, 5])), career: { attackModifierFlags: 0, weaponArmorShieldsBitfield: 0, abilityFlagsAndSpellPointsBitfield: 0 }, health: 70, maxHealth: 80, items: [], activeEffects, armorValues: [60, 70, 80, 65, 90, 100, 75], reflexes: 2, biographyAvoidHitMod: 0 });

test('a blow between players reads the striker\'s Fortify Attack and Blind, roll for roll as its own entity would', () => {
  const fortified = [{ kind: 'fortifyAttack', magnitude: 25, roundsRemaining: 5 }];
  const blinded = [{ kind: 'blind', magnitude: 40, roundsRemaining: 5 }];
  assert.deepEqual([duelAttackerOf(mkPlayer(fortified)).fa, duelAttackerOf(mkPlayer(blinded)).bl], [25, 40]);
  assert.deepEqual([duelAttackerOf(mkPlayer()).fa, duelAttackerOf(mkPlayer()).bl], [0, 0]);
  assert.deepEqual(duelStub(DUEL_STAND_IN).stub.activeEffects, [], 'the stand-in carries none');
  const weapon = createWeapon(118, 3, () => 0.5);
  const totals = {};
  for (const [label, fx] of [['plain', []], ['fortified', fortified], ['blinded', blinded]]) {
    const attacker = mkPlayer(fx);
    const a = duelAttackerOf(attacker, weapon);
    let dmg = 0,
      hits = 0;
    // every roll at one value, across its range: the chance to hit is met at each step
    for (let i = 0; i < 100; i++) {
      const rolls = () => (i + 0.5) / 100;
      const swing = SWING_MODS.StrikeDown;
      const real = calculateAttackDamage(attacker, mkPlayer(), { weapon: { ...weapon }, damageMod: swing.damage, toHitMod: swing.toHit, rolls, dfRand: () => 0 });
      const duel = resolveDuelStrike({ by: 'melee', a, w: duelWeaponOf(weapon), sw: 'StrikeDown' }, mkPlayer(), { rolls });
      assert.equal(duel.dmg, real, `${label} roll ${i}`);
      dmg += duel.dmg;
      hits += duel.hit ? 1 : 0;
    }
    totals[label] = { dmg, hits };
  }
  assert.equal(totals.fortified.hits, totals.plain.hits, 'Fortify Attack never moves the chance to hit');
  assert.ok(totals.fortified.dmg > totals.plain.dmg, `Fortify Attack raises the blows (${totals.fortified.dmg} over ${totals.plain.dmg})`);
  assert.ok(totals.blinded.hits < totals.plain.hits, `Blind takes hits away (${totals.blinded.hits} under ${totals.plain.hits})`);
});

test('the flag going up ends a potion\'s buffs as it ends every PvE buff, its Fortify of a vital settled; one drunk under the flag stays', () => {
  for (const kind of POTION_EFFECT_KINDS) assert.ok(PVP_DISPEL_KINDS.includes(kind), kind);
  const entity = {
    health: 900,
    maxHealth: 1000,
    activeEffects: [
      { kind: 'fortifyPool', pool: 'health', magnitude: 25, given: 250, roundsRemaining: 10 },
      { kind: 'fortifyAttack', magnitude: 25, roundsRemaining: 10 },
      { kind: 'tempDrainPool', pool: 'magicka', magnitude: 5, taken: 5, roundsRemaining: 10 },
    ],
  };
  assert.equal(stripPvpBuffs(entity, true), 2);
  assert.deepEqual(entity.activeEffects.map((a) => a.kind), ['tempDrainPool'], 'a harm stays');
  assert.equal(entity.health, 650, 'the Fortify Health took back what it gave');
  entity.activeEffects.push({ kind: 'fortifyAttack', magnitude: 25, roundsRemaining: 10, bundleSelfCast: false });
  assert.equal(stripPvpBuffs(entity, false), 0, 'a bottle drunk under the flag is no self-cast: it stays');
});
