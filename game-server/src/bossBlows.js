// The game server's half of the bridge to a big boss's room on the relay (src/net/bossBlowLaw.js). The room asks the
// roll of each blow its referee believed; the server rolls it on the character's own record against the body's
// stand-in, as the page rolls it on its machine (scenes/dungeonContext.js swingOnBoss, standInSpell.js onBody): the
// record's weapon on the swing's terms, its bow or spell, a piece's spell, a lasting harm's rounds, the blow's own
// to-hit, the boss's traits. The record comes from the character's home through the room, once a revision, folded as a
// seat's is (character.js recordStats). A blow quicker than the record allows rolls nothing. The room also tells the
// boss's blows its count judged: they come off this server's count of the character's health, the one its next room
// goes on from (vitalsCarry.js), and that count's death is the fight's.
import { recordStats, wearSky } from './character.js';
import { wearRenown } from './seatLayer.js';
import { forgetStruck, memoryCarried, rollAsSeat } from './seatRolls.js';
import { swingFloorOf, SWING_BANK } from './seatHands.js';
import { take } from './bucket.js';
import { SHOT_FLOOR_S, SHOT_BANK } from './shots.js';
import { CAST_FLOOR_S, CAST_BANK, bookSpell } from './spells.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { playerAttackOptions } from '../../src/combat/playerWeapon.js';
import { playerArrowDamage, shaftLanding } from '../../src/combat/arrowFlight.js';
import { bowFastDamage, bowFastHeard, bowKindOf } from '../../src/combat/bowBloom.js';
import { attackSpeedPct, techniqueCooldown } from '../../src/systems/loot/attackSpeed.js';
import { roundsKept } from '../../src/systems/loot/damagePowers.js';
import { backstabSkillOf } from '../../src/scenes/hostCombat.js';
import { duelSpellOf } from '../../src/combat/duelCombat.js';
import { applySpell } from '../../src/systems/effects.js';
import { bossStrike, giveBossTraits, relayBossTraits } from '../../src/systems/bossTraits.js';
import { equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { MAX_BOW_HELD_DRAWN_SECONDS } from '../../src/characters/weaponStates.js';
import { siegeIsBow } from '../../src/net/siege/siegeRef.js';
import { GATE_BOSSES } from '../../src/net/gate/gateLaw.js';
import { KW_TRAITS_KEY } from '../../src/net/ketch/ketchWarden.js';
import { bossStandIn, crystalStandIn, hostStandIn, bossLookOf, hostLookOf } from '../../src/world/gate/gateBoss.js';
import { BOSS_KINDS, BOSS_DMG_MAX } from '../../src/net/bossBlowLaw.js';
import { GS_SWING_WAYS } from '../../src/net/gsWire.js';
import { ONLINE_MINUTES_PER_MS } from '../../src/net/wire.js';
import { tickActiveEffects } from '../../src/systems/effects.js';
import { offHandToHit, OFF_HAND_BLOW } from '../../src/combat/twoHands/handsLaw.js';
import { liveStat } from '../../src/systems/statMods.js';
import { blowMult, scaleBlowDamage } from '../../src/combat/technique/techniqueBlow.js';
import { swingBlow } from '../../src/combat/techniques.js';
import { zoneHitOptions } from '../../src/combat/technique/zoneBlow.js';
import { isHandWraps } from '../../src/characters/handWrapsIds.js';
import { holdsPair } from './seatHands.js';
import { handWeapon } from './seatHand.js';
import { isFromSmoke } from './bossSmoke.js';
import { swingTechnique, PRESS_MS } from './seatSwing.js';
import { SHOT_CLOCK_SLACK_MS, shotBow, shotTechnique } from './shots.js';
import { usedItem } from './itemSpells.js';
import { magicFiles } from './magicFiles.js';
import { DWARVEN_DRAGON_ID, DWARVEN_DRAGON_ROW } from '../../src/characters/dwarvenDragon.js';
import { EG_BOSS_KEYS, egBossLook, egBossName } from '../../src/net/eliteGates/egLords.js';
import { ENEMY_BASICS, registerEnemyRows } from '../../src/characters/enemy/enemyBasics.js';
import { realRoundsOf, conjuredRoundsOf } from './shots.js';
import { siegeStrike, siegeCast } from './siegeBlows.js';
import { gunsOn } from './bossGuns.js';
import { calculateCastCost } from '../../src/systems/spellcost.js';
import { DURABILITY_LOSS_ON_USE } from '../../src/systems/enchantments.js';
import { PIECE_UID_RE } from '../../src/net/realm/pieceBookShape.js';
import { poolAccrued, poolTaken, VIT_PVE } from './seatVitals.js';
import { poolBookOf, poolUnder } from './poolCount.js';
import { firmamentVitals } from '../../src/systems/firmamentPowers.js';
import { potionKindsOf } from '../../src/combat/pvpPotions.js';
import { PVP_VITALS, VITAL_WHOLE } from '../../src/net/wild/pvpVitals.js';
import { bodyFollowUps, castTold } from './seatPowers.js';
import { tell } from './measure.js';

/** The round a relay body's lasting harm ticks on: one game minute of the shared world, as the page's court counts it
 *  (scenes/gate/gateCourt.js COURT_ROUND_MS). */
export const BOSS_ROUND_MS = Math.round(1 / ONLINE_MINUTES_PER_MS);
/** The lasting harm a relay body carries, as the page's stand-in keeps it (scenes/gate/standInSpell.js carriedOnStandIn). */
export const carriedOnBody = (/** @type {any} */ a) => a?.kind === 'continuousDamage' && !a.ended && a.roundsRemaining > 0;
/** The longest draw the bow machine holds before it lets the arrow down. */
export const DRAW_MS_MOST = MAX_BOW_HELD_DRAWN_SECONDS * 1000;
/** The resting bow's swing terms, as a seat's shaft is rolled (shots.js). */
const RESTING_SWING = Object.freeze({ damage: 0, toHit: 0 });
/** How long a body goes unstruck by a character before its next blow there is the first of a new fight: a boss's
 *  stand-in is kept from one fight to the next, and no fight leaves a body this long. */
export const BODY_FORGOT_MS = 5 * 60_000;
/** The most characters' folds and counts kept; past it the one heard of least lately goes. */
export const BOSS_SHEETS_MOST = 1024;

/** A sheet's weapon in the right hand, or null for bare hands (foes.js weaponOf). */
function weaponOf(/** @type {any} */ sheet) {
  try {
    const item = equipTableOf(sheet)?.[EQUIP_SLOTS.RightHand] ?? null;
    return item?.group === 'Weapons' ? item : null;
  } catch {
    return null;
  }
}
/**
 * The bow a sheet shoots: the one in its hands, else the best its pack holds, as a page draws one from the pack
 * between saves; null for none.
 */
export function bowOf(/** @type {any} */ sheet) {
  const isBow = (/** @type {any} */ it) => it?.group === 'Weapons' && siegeIsBow(it.templateIndex);
  try {
    const t = equipTableOf(sheet);
    for (const slot of [EQUIP_SLOTS.RightHand, EQUIP_SLOTS.LeftHand]) if (isBow(t?.[slot])) return t[slot];
  } catch {
    /* none in the hands */
  }
  let best = null;
  for (const it of Array.isArray(sheet?.items) ? sheet.items : []) if (isBow(it) && (!best || (it.material ?? 0) > (best.material ?? 0))) best = it;
  return best;
}

/** A record's sheet as a seat on its record, for the hand law a held foe's swing reads (seatHand.js handWeapon). */
const RECORD_SEAT = (/** @type {any} */ sheet) => ({ sheetFrom: 'record', sheet });
/** The hand a blow names (bossBlowLaw.js readBossHand) as gsWire.js reads a hit's: none, the bare hand, or a piece. */
const handOfBlow = (/** @type {any} */ b) => (b.hb === 1 ? { bare: /** @type {true} */ (true) } : b.hw ? { w: /** @type {[number, number]} */ (b.hw), ...(b.hu ? { u: b.hu } : {}) } : undefined);
/** The bottles a sheet carries that give magicka back, every stack counted (combat/pvpPotions.js potionKindsOf). */
function magickaBottles(/** @type {any} */ sheet) {
  let n = 0;
  for (const it of sheet?.items ?? []) if (it && Number.isInteger(it.potionRecipeKey) && potionKindsOf(it, true).includes('magicka')) n += Number.isInteger(it.stackCount) && it.stackCount > 0 ? it.stackCount : 1;
  return n;
}
/**
 * A count's magicka pool `m` after its record's magicka bottles fell by `n` (a rise is under 0), `each` a bottle's
 * magicka. No drink reaches the server, so a bottle gone is taken as drunk, as a seat's declared one is (seatVitals.js);
 * a bottle back takes a credited one's magicka back, out of the pool and then as a debt the next bottle gone pays first.
 * So a bottle put down and picked up again is credited once. @param {any} m @param {number} n @param {number} each
 */
export function bottlesMoved(m, n, each) {
  if (n > 0) {
    const paid = Math.min(m.owe ?? 0, n * each);
    m.owe = (m.owe ?? 0) - paid;
    m.v = Math.min(m.max, m.v + n * each - paid);
    m.out = (m.out ?? 0) + n;
    return;
  }
  const back = Math.min(-n, m.out ?? 0) * each;
  m.out = Math.max(0, (m.out ?? 0) + n);
  const pooled = Math.min(m.v, back);
  m.v -= pooled;
  m.owe = (m.owe ?? 0) + back - pooled;
}
/** The magicka maximum a sheet gives with its stars' own, which no sheet of this bridge wears. @param {any} sheet */
const starredMagicka = (sheet) => (Number(sheet.maxMagicka) || 0) + firmamentVitals(sheet).mp;
/**
 * A count's magicka pool `m` after its record moved from sheet `was` to `now`: its round gifts are read again, and
 * where the stars moved, its maximum moves by what they changed. A pool carried from the character's last room holds
 * its Renown's magicka too, so the difference is what moves it, never below the sheet's own.
 * @param {any} m @param {any} was @param {any} now
 */
export function poolRecordMoved(m, was, now) {
  delete m.round;
  if ((was.skyFirm ?? null) === (now.skyFirm ?? null)) return;
  poolUnder(m, Math.max(Number(now.maxMagicka) || 0, m.max + starredMagicka(now) - starredMagicka(was)));
}
/** Whether the record's pack holds the piece a swing named, by its id or its kind; the bare hand is always held. */
const packHolds = (/** @type {any} */ sheet, /** @type {any} */ hand) =>
  !hand.w || (sheet?.items ?? []).some((/** @type {any} */ it) => it && ((hand.u && it.uid === hand.u) || (it.templateIndex === hand.w[0] && (it.material ?? 0) === hand.w[1])));

/** A Map kept to `most`, the entry used last at its end. */
function touch(/** @type {Map<string, any>} */ map, /** @type {string} */ key, /** @type {any} */ value, most = BOSS_SHEETS_MOST) {
  map.delete(key);
  map.set(key, value);
  if (map.size > most) map.delete(map.keys().next().value);
  return value;
}

/** A body's key: its stand-in's, its pace's and its lasting harm's, one body's of several by its own number `i`. */
export const bodyKeyOf = (/** @type {any} */ t) => {
  const kind = t.k === 'a' ? `a:${t.b}:${t.m}:${t.ap}` : t.m != null ? `${t.k}:${t.b}:${t.m}` : `${t.k}:${t.b}`;
  return t.i != null ? `${kind}#${t.i}` : kind;
};

/** The Shattered Hour's stand-ins as its page makes them (scenes/superDungeon/sdRemnant.js): an Iron Atronach's look,
 *  and the names its blows say. */
export const SD_STAND_INS = Object.freeze({ mobile: 36, remnant: 'The Brass Remnant', echoes: Object.freeze(['The Gold Echo', 'The Silver Echo']), heart: 'Heart of the Hour' });
/** A Delve's piece's stand-in, as its page makes it (scenes/delve/delveBodies.js createStandIns): an unarmoured crystal
 *  of this look, a source and a seal alike. */
export const DELVE_STAND_IN = Object.freeze({ mobile: 31 });
/** The sea serpent's stand-in, as its page makes it (scenes/world.js serpentStandIn): the Dreugh's look, a hide no
 *  armour turns and nothing dodges, no traits. */
export const SERPENT_STAND_IN = Object.freeze({ mobile: 41, name: 'the sea serpent', armor: 100 });
/** The Dwarven Dragon's stand-in's name, as its page makes it (scenes/dragonHost.js): its own look, no traits. */
export const DRAGON_STAND_IN_NAME = 'The Dwarven Dragon';
/** The Sky Ketch's stand-ins as its page makes them (scenes/ketch/ketchFight.js): the Tonal Warden's look and name, her
 *  forks an unarmoured crystal of that look, and each construct's look and name by its kind (net/ketch/ketchConstructs.js
 *  KT_KINDS `k`). The names are the page's English; the Warden's traits are rolled on her key (KW_TRAITS_KEY), as the
 *  page's are in every language. */
export const KT_STAND_INS = Object.freeze({
  warden: Object.freeze({ mobile: 36, name: 'The Tonal Warden' }),
  kinds: Object.freeze([
    Object.freeze({ mobile: 289, name: 'Dwarven Sphere' }),
    Object.freeze({ mobile: 289, name: 'Dwarven Sentry' }),
    Object.freeze({ mobile: 6, name: 'Dwarven Spider' }),
    Object.freeze({ mobile: 270, name: 'Hammer Warden' }),
    Object.freeze({ mobile: 290, name: 'Watch-Captain' }),
  ]),
});
/** `name`, once the dragon's row stands in the enemy table as every page installs it (characters/dwarvenDragon.js). @param {string} name */
function dragonRowed(name) {
  if (!ENEMY_BASICS[DWARVEN_DRAGON_ID]) registerEnemyRows([[DWARVEN_DRAGON_ID, JSON.parse(JSON.stringify(DWARVEN_DRAGON_ROW))]]);
  return name;
}

/** An Elite Breach's struck object's look, as its page makes it (scenes/eliteGates/egFight.js drawStruck). */
export const EG_OBJECT_MOBILE = 31;
/**
 * An Elite Breach's body as its page makes it (scenes/eliteGates/egFight.js drawBody, drawStruck): a lord by its number
 * and its twin's part, with the two traits its page gives it; an add by the mobile it wears; an object an unarmoured
 * crystal. @param {any} t
 */
function breachBodyOf(t) {
  if (t.k === 'o') return crystalStandIn({ mobile: EG_OBJECT_MOBILE }, t.i ?? null);
  if (t.k === 'g') return hostStandIn({ mobile: t.m }, t.i ?? null);
  const lord = EG_BOSS_KEYS[t.m >> 1] ?? 'kynreeve', pt = t.m & 1, look = egBossLook(lord, pt), name = egBossName(lord, pt);
  const e = hostStandIn({ mobile: look.mobile, name }, t.i ?? null);
  giveBossTraits(e, relayBossTraits(name, look.mobile), { own: false });
  return e;
}

/**
 * The stand-in a blow on body `t` is rolled against (world/gate/gateBoss.js), made once a body and kept: the Warden or
 * the Brass Remnant with the two traits the page gives them (dungeonContext.js gateBossBody), a crystal or a Heart, one
 * of his host by its kind and the night's aspect, or an Echo.
 */
export function bossBodyOf(/** @type {Map<string, any>} */ bodies, /** @type {any} */ t) {
  // a siege's fighter is struck on a fresh neutral stand-in each blow (siegeBlows.js), none kept here
  if (t.k === 'n') return null;
  const key = bodyKeyOf(t);
  const kept = bodies.get(key);
  if (kept) return kept;
  if (t.k === 'l' || t.k === 'g' || t.k === 'o') return touch(bodies, key, breachBodyOf(t), 64);
  const look = t.k === 'r' || t.k === 'e' || t.k === 'h' ? { mobile: SD_STAND_INS.mobile } : t.k === 'd' ? { mobile: DWARVEN_DRAGON_ID } : t.k === 'w' || t.k === 'f' ? { mobile: KT_STAND_INS.warden.mobile } : t.k === 'p' ? { mobile: DELVE_STAND_IN.mobile } : t.k === 's' ? { mobile: SERPENT_STAND_IN.mobile } : bossLookOf(t.b);
  let e;
  if (t.k === 'd') e = bossStandIn(look, dragonRowed(DRAGON_STAND_IN_NAME));
  else if (t.k === 's') e = Object.assign(bossStandIn(look, SERPENT_STAND_IN.name), { armor: SERPENT_STAND_IN.armor, armorValues: new Array(7).fill(SERPENT_STAND_IN.armor), skills: 0 });
  else if (t.k === 'k') e = hostStandIn(KT_STAND_INS.kinds[t.m] ?? KT_STAND_INS.kinds[0], t.i ?? null);
  else if (t.k === 'f') e = crystalStandIn(look);
  else if (t.k === 'x' || t.k === 'p') e = crystalStandIn(look);
  else if (t.k === 'h') e = Object.assign(crystalStandIn(look, t.m), { name: SD_STAND_INS.heart });
  else if (t.k === 'a') e = hostStandIn(hostLookOf(t.m, t.ap));
  else if (t.k === 'e') e = hostStandIn({ ...look, name: SD_STAND_INS.echoes[t.m] ?? SD_STAND_INS.echoes[0] }, t.m);
  else {
    e = bossStandIn(look, t.k === 'r' ? SD_STAND_INS.remnant : t.k === 'w' ? KT_STAND_INS.warden.name : GATE_BOSSES.find((b) => b.id === t.b)?.name ?? GATE_BOSSES[0].name);
    giveBossTraits(e, relayBossTraits(t.k === 'w' ? KW_TRAITS_KEY : e.name, look.mobile), { own: false });
  }
  return touch(bodies, key, e, 64);
}

/**
 * A harmful spell's hurts on a stand-in, counted and never taken (scenes/gate/standInSpell.js countOnStandIn), laid on
 * copies of the lasting harm the body carries from this character, so a recast renews it. Answers the sum and the
 * lasting harm after the cast.
 */
function spellOnStandIn(/** @type {any} */ harm, /** @type {any} */ e, /** @type {any} */ sheet, /** @type {() => number} */ rolls, /** @type {any[]} */ carried = []) {
  const got = { n: 0 };
  const sinks = { hurt: (/** @type {number} */ n) => (got.n += Math.max(0, n)), heal() {}, drainFatigue() {}, restoreFatigue() {}, drainMagicka() {}, restoreMagicka() {} };
  let kept = [];
  e.activeEffects = carried.map((a) => ({ ...a }));
  try {
    applySpell(harm, sheet.level, e, sinks, rolls, { entity: sheet });
    kept = (e.activeEffects ?? []).filter(carriedOnBody);
  } finally {
    e.activeEffects = [];
  }
  return { n: got.n, kept };
}

/**
 * Spell `sp` landed on body `key` (stand-in `e`): its hurt now, resisted as the boss resists its element, and its
 * lasting harm kept on the character's clocks for its rounds. A body that carried none counts its rounds from this cast.
 */
function castOn(/** @type {any} */ sp, /** @type {any} */ e, /** @type {string} */ key, /** @type {any} */ sheet, /** @type {any} */ clocks, /** @type {number} */ at, /** @type {() => number} */ rolls) {
  const harm = duelSpellOf(sp);
  if (!harm) return 0;
  const rounds = (clocks.rounds ??= new Map());
  const was = rounds.get(key);
  const { n, kept } = spellOnStandIn(harm, e, sheet, rolls, was?.entries ?? []);
  if (kept.length) rounds.set(key, { entries: kept, laid: was?.laid ?? at, granted: was?.granted ?? 0 });
  else rounds.delete(key);
  return n >= 1 ? bossStrike(e, n, { kind: 'spell', element: sp.element ?? null }).damage : 0;
}

/**
 * A round of the lasting harm the character's casts laid on body `key`: every round due since the cast and not yet
 * ticked, ticked by the one law every entity's rounds run by (effects.js tickActiveEffects), each hurt resisted
 * as the page's own round is. A round asked before it is due, or on a body the character laid nothing on, rolls nothing.
 */
function roundOn(/** @type {any} */ e, /** @type {string} */ key, /** @type {any} */ clocks, /** @type {number} */ at, /** @type {() => number} */ rolls) {
  const kept = clocks.rounds?.get(key);
  if (!kept) return { d: 0, why: 'a round of a harm it laid on no body' };
  // counted from the cast on this clock alone: the page ticks on its own clock's minutes, so its first round comes
  // within a round of the cast and each next a round on; half a round either way is the wire's
  const owed = Math.floor((at - kept.laid) / BOSS_ROUND_MS + 1.5);
  const due = owed - kept.granted;
  if (due <= 0) return { d: 0, why: 'a round before its time' };
  kept.granted = owed;
  const got = { n: 0 };
  const hurt = (/** @type {number} */ n, /** @type {any} */ o) => (got.n += Math.max(0, n > 0 ? bossStrike(e, n, { kind: 'spell', element: o?.element ?? null }).damage : n));
  const sinks = { hurt, heal() {}, drainFatigue() {}, restoreFatigue() {}, drainMagicka() {}, restoreMagicka() {} };
  let left = [];
  e.activeEffects = kept.entries;
  try {
    for (let k = 0; k < due && e.activeEffects.some(carriedOnBody); k++) tickActiveEffects(e, sinks, rolls);
    left = e.activeEffects.filter(carriedOnBody);
  } finally {
    e.activeEffects = [];
  }
  if (left.length) kept.entries = left;
  else clocks.rounds.delete(key);
  return { d: got.n };
}

/**
 * The Cast When Strikes door a blow is rolled with (formulas.js calculateAttackDamage `enchantCtx`, itemSpells.js
 * strikeCtx): a spell the piece casts on the struck stand-in lands as the character's cast on it, its hurt in `got.n`.
 */
function strikesOn(/** @type {any} */ book, /** @type {any} */ e, /** @type {string} */ key, /** @type {any} */ sheet, /** @type {any} */ clocks, /** @type {number} */ at, /** @type {() => number} */ rolls, /** @type {{ n: number }} */ got) {
  if (!book) return null;
  return {
    spellsByIndex: () => book,
    applySpellToTarget: (/** @type {any} */ record, /** @type {any} */ _attacker, /** @type {any} */ target) => {
      if (record && target === e) got.n += castOn(record, e, key, sheet, clocks, at, rolls);
    },
  };
}

/**
 * A technique's press this swing is part of, on the character's own clocks of it, as a seat's (seatSwing.js
 * judgePress): the first blow opens it once its cooldown has run; a later blow of the same press (`tu`) lands while it
 * is fresh, on a body it has not struck. Answers why it may not.
 */
function pressOf(/** @type {any} */ sheet, /** @type {any} */ clocks, /** @type {any} */ tech, /** @type {any} */ blow, /** @type {string} */ key, /** @type {number} */ at) {
  const c = (clocks.tech ??= { ready: new Map(), press: null });
  const slot = tech.rule.path ? `sig:${tech.rule.path}` : tech.id;
  const open = c.press;
  if (open && open.slot === slot && open.u === (blow.tu ?? null) && at - open.at <= PRESS_MS) {
    if (open.struck.has(key) || (tech.rule.single && open.struck.size > 0)) return 'a body its press already struck';
    open.struck.add(key);
    return null;
  }
  if (at < (c.ready.get(slot) ?? -Infinity)) return 'a technique before its cooldown';
  c.ready.set(slot, at + techniqueCooldown(sheet, tech.rule) * 1000 - SHOT_CLOCK_SLACK_MS);
  c.press = { slot, u: blow.tu ?? null, at, struck: new Set([key]) };
  return null;
}

/**
 * The terms of a melee blow as a seat's are read (seatSwing.js seatSwing), held to the record: its way, the off hand
 * of a pair the record holds, a technique its weapon or its path carries on its own clock. A term the record cannot
 * carry is rolled plain and named in `plain`.
 */
function swingTermsOf(/** @type {any} */ sheet, /** @type {any} */ weapon, /** @type {any} */ blow, /** @type {any} */ clocks, /** @type {string} */ key, /** @type {any} */ e, /** @type {() => number} */ rolls) {
  let plain = null;
  let tech = blow.tc != null ? swingTechnique(sheet, weapon, blow.tc) : null;
  if (blow.tc != null && !tech) plain = 'a technique its record does not carry';
  const late = tech ? pressOf(sheet, clocks, tech, blow, key, blow.at) : null;
  if (late) [plain, tech] = [late, null];
  const tb = tech ? swingBlow(tech.id, tech.value, null) : null;
  // a technique strikes the way its own swing goes; a plain swing the way its page says
  const way = tb ? tech.rule.strike : GS_SWING_WAYS[blow.sw ?? -1];
  const backstab = blow.bk ? backstabSkillOf(sheet, true, null) : 0;
  const pair = blow.oh === 1 && holdsPair(sheet);
  if (blow.oh === 1 && !pair) plain = 'an off hand its record does not hold';
  if (tb && tech.rule.zone) return zoneTermsOf(sheet, weapon, tech.rule, tb, { backstab, offHand: pair, plain }, rolls);
  const opts = playerAttackOptions(weapon, way ?? null, backstab, rolls);
  if (pair) {
    opts.toHitMod += offHandToHit(liveStat(sheet, 'agility'));
    Object.assign(opts, OFF_HAND_BLOW);
  }
  if (tb && Number.isFinite(tb.toHit)) opts.toHitMod += tb.toHit;
  const times = tb ? blowMult(tb, { entity: e }) : 1;
  const weigh = tb ? (/** @type {number} */ d) => scaleBlowDamage(d, times) : (/** @type {number} */ d) => d;
  return { opts, weigh, landing: { times }, plain };
}

/** swingTermsOf for a technique that acts by itself (src/systems/specialGems/zones.js): a body the relay runs takes all
 *  its hits as the one blow `tb`. */
function zoneTermsOf(/** @type {any} */ sheet, /** @type {any} */ weapon, /** @type {any} */ rule, /** @type {any} */ tb, /** @type {{ backstab: number, offHand: boolean, plain: string | null }} */ { backstab, offHand, plain }, /** @type {() => number} */ rolls) {
  const wraps = isHandWraps(weapon) ? weapon : null;
  const landing = { times: tb.mult, quiet: false, bladeless: true, element: tb.element };
  const opts = { ...zoneHitOptions(sheet, { weapon: wraps ? null : weapon, wraps, offHand }, rule, backstab, landing), rolls };
  return { opts, weigh: (/** @type {number} */ d) => scaleBlowDamage(d, landing.times), landing, plain };
}

/** The piece a melee blow struck with: the bow it names, for a technique that goes from one with no shaft, else as a
 *  held foe's swing is rolled (seatHand.js). */
function pieceOfBlow(/** @type {any} */ sheet, /** @type {any} */ hand) {
  const seat = RECORD_SEAT(sheet);
  return hand?.w && siegeIsBow(hand.w[0]) ? shotBow(seat, hand.w) : handWeapon(seat, hand, weaponOf(sheet));
}

/**
 * A shaft's technique (`tc`, its press `tu`) on the record's bow, as a seat's loose is read (shots.js shotTechnique),
 * on the character's own clock of it: the first shaft of a press opens it once its cooldown has run; a later one of the
 * same press flies while it is fresh, a Volley's up to its shafts, a Piercing Shot's once a body. Answers the technique,
 * whether this shaft opened its press, and why one named is rolled plain.
 */
function shaftTechniqueOf(/** @type {any} */ sheet, /** @type {any} */ bow, /** @type {any} */ blow, /** @type {any} */ clocks, /** @type {string} */ key) {
  if (blow.tc == null) return { tech: null, opened: true, plain: null };
  const seat = { sheet };
  const tech = shotTechnique(seat, bow, { id: blow.tc }) ?? shotTechnique(seat, bow, { id: blow.tc, volley: 1 });
  if (!tech) return { tech: null, opened: true, plain: 'a technique its bow does not carry' };
  const c = (clocks.loose ??= { ready: new Map(), press: null });
  const open = c.press, at = blow.at;
  if (open && open.slot === tech.slot && open.u === (blow.tu ?? null) && at - open.at <= PRESS_MS) {
    const spent = tech.rule.mech === 'rain' ? open.n >= (tech.rule.arrows ?? 1) : open.struck.has(key);
    if (spent) return { tech: null, opened: true, plain: 'a shaft past its technique\'s loose' };
    open.n++;
    open.struck.add(key);
    return { tech, opened: false, plain: null };
  }
  if (at < (c.ready.get(tech.slot) ?? -Infinity)) return { tech: null, opened: true, plain: 'a technique before its cooldown' };
  c.ready.set(tech.slot, at + techniqueCooldown(sheet, tech.rule) * 1000 - SHOT_CLOCK_SLACK_MS);
  c.press = { slot: tech.slot, u: blow.tu ?? null, at, n: 1, struck: new Set([key]) };
  return { tech, opened: true, plain: null };
}

/**
 * The rounds the record holds for `bow`, real and conjured, and how many the bridge has seen loosed since it read that
 * record, as a seat counts them (shots.js `_spend`): a record read again holds what its page spent.
 */
function roundsOf(/** @type {any} */ clocks, /** @type {any} */ sheet, /** @type {any} */ bow) {
  if (clocks.ammo?.of !== sheet) clocks.ammo = { of: sheet, held: realRoundsOf(sheet.items, bow) + conjuredRoundsOf(sheet.items, bow), spent: 0 };
  return clocks.ammo;
}

/**
 * What wear a piece has left for its casts: its record's condition, less DURABILITY_LOSS_ON_USE for each use the bridge
 * saw since it read that record, as a seat counts them (spells.js `_use`). A piece with none casts nothing.
 */
function wearOf(/** @type {any} */ clocks, /** @type {any} */ sheet, /** @type {any} */ item) {
  if (clocks.worn?.of !== sheet) clocks.worn = { of: sheet, left: new Map(), moved: new Set() };
  const left = clocks.worn.left.get(item) ?? (Number.isFinite(item.currentCondition) ? item.currentCondition : 0);
  const use = () => {
    clocks.worn.left.set(item, Math.max(0, left - DURABILITY_LOSS_ON_USE));
    clocks.worn.moved.add(item);
  };
  return { left, use };
}

/**
 * The wear the bridge saw spent since the last call, as the home's `spent` events (src/net/realm/ownedFields.js): each
 * piece's id, its record's wear and the wear left. A piece with no id, or no fall, tells nothing.
 * @param {string} ci @param {any} clocks
 */
function spentEvents(ci, clocks) {
  const worn = clocks.worn;
  if (!worn?.moved.size) return [];
  const out = [];
  for (const it of worn.moved) {
    const c = it.currentCondition;
    const w = worn.left.get(it);
    if (typeof it.uid === 'string' && PIECE_UID_RE.test(it.uid) && Number.isSafeInteger(c) && Number.isSafeInteger(w) && w >= 0 && w < c) out.push({ ci, k: 'spent', u: it.uid, c, w });
  }
  worn.moved.clear();
  return out;
}

/**
 * The roll of one blow on `sheet` against stand-in `e`, after the record's own pace (`clocks`, the character's): a
 * melee blow with the record's lead weapon on its swing's terms, a shaft with its bow and an arrow, a spell from its
 * book paid from its magicka (`pool`, the count's) or from a piece with wear left, a round of a lasting harm laid
 * before. A weapon's or a bow's Cast When Strikes spell rides its blow (`book`, SPELLS.STD by index). The stand-in
 * wears the room's word of its body's health (`hs`), so a power that reads a wound sees it. Answers the damage, 0 for
 * a miss; `why` names a refusal; `stale` a blow refused for what a newer record may hold, rolled nothing.
 */
export function rollBossBlow(/** @type {any} */ sheet, /** @type {any} */ e, /** @type {any} */ blow, /** @type {any} */ clocks, /** @type {() => number} */ rolls, /** @type {any} */ book = null, /** @type {any} */ pool = null) {
  if (!e) return rollOn(sheet, e, blow, clocks, rolls, book, pool);
  const was = e.relayShare;
  e.relayShare = Number.isFinite(blow.hs) ? () => blow.hs : null;
  try {
    return rollOn(sheet, e, blow, clocks, rolls, book, pool);
  } finally {
    e.relayShare = was;
  }
}

/** The character strikes body `key` (stand-in `e`) at `at`: one it left long ago is a foe it has struck no blow yet. */
function bodyMet(/** @type {any} */ sheet, /** @type {any} */ e, /** @type {string} */ key, /** @type {any} */ clocks, /** @type {number} */ at) {
  const met = (clocks.met ??= new Map());
  if (at - (met.get(key) ?? -Infinity) > BODY_FORGOT_MS) forgetStruck(sheet, e);
  met.set(key, at);
}

/** rollBossBlow's roll, the stand-in wearing its body's share. */
function rollOn(/** @type {any} */ sheet, /** @type {any} */ e, /** @type {any} */ blow, /** @type {any} */ clocks, /** @type {() => number} */ rolls, /** @type {any} */ book = null, /** @type {any} */ pool = null) {
  const at = blow.at;
  const key = bodyKeyOf(blow.t);
  const struck = { n: 0 };
  // a ship's balls are her record's, never the character's hand: the stand-in and the body's share are not read
  if (blow.r === BOSS_KINDS.Gun) return blow.t.k === 's' ? gunsOn(sheet, blow, clocks, rolls) : { d: 0, why: 'a ship\'s balls on a body that is no sea serpent' };
  if (e) bodyMet(sheet, e, key, clocks, at);
  if (blow.t.k !== 'n' && isFromSmoke(sheet, blow, clocks)) blow = { ...blow, bk: 1 };
  if (blow.r === BOSS_KINDS.Melee) {
    // a piece its record's pack does not hold may be one drawn since the save: asked again of its home, never rolled
    const hand = handOfBlow(blow);
    if (hand && !packHolds(sheet, hand)) return { d: 0, why: 'a piece its record\'s pack does not hold', stale: true };
    // each body its own bank, as a held foe keeps one for each seat that swings at it (foes.js)
    const banks = (clocks.swings ??= new Map());
    if (!banks.has(key)) banks.set(key, { n: SWING_BANK, at });
    if (!take(banks.get(key), at, 1 / swingFloorOf(sheet, blow.t.k === 'n'), SWING_BANK)) return { d: 0, why: 'a swing quicker than its weapon' };
    const weapon = pieceOfBlow(sheet, hand);
    if (blow.t.k === 'n') return { d: siegeStrike(sheet, 'melee', weapon, 0, rolls, { sw: blow.sw ?? null, off: blow.oh === 1 }) };
    const swing = swingTermsOf(sheet, weapon, blow, clocks, key, e, rolls);
    const enchantCtx = strikesOn(book, e, key, sheet, clocks, at, rolls, struck);
    const d = rollAsSeat(sheet, e, () => calculateAttackDamage(sheet, e, { ...swing.opts, weapon, rolls, ...(enchantCtx ? { enchantCtx } : {}) }));
    const landed = bossStrike(e, swing.weigh(d), { kind: 'melee', weapon }).damage + struck.n + bodyFollowUps(sheet, e, d, weapon, 'melee', { behind: !!blow.bk, landing: swing.landing });
    return swing.plain ? { d: landed, why: `${swing.plain}: rolled plain` } : { d: landed };
  }
  if (blow.r === BOSS_KINDS.Shaft) {
    const bow = bowOf(sheet);
    if (!bow) return { d: 0, why: 'a shaft with no bow in its hands', stale: true };
    const loose = blow.t.k === 'n' ? { tech: null, opened: true, plain: null } : shaftTechniqueOf(sheet, bow, blow, clocks, key);
    const tech = loose.tech;
    // a Volley's shafts are its own, as a seat's are (shots.js _rain); every other shaft a round the record holds. A
    // plain shaft past them may be one of rounds bought since the save: asked again, before its bank is spent
    const ammo = tech?.rule.mech !== 'rain' && loose.opened ? roundsOf(clocks, sheet, bow) : null;
    if (ammo && ammo.spent >= ammo.held) return { d: 0, why: 'a shaft past the rounds its record holds', ...(tech ? {} : { stale: true }) };
    // a later shaft of a technique's press flew with its first: the bank and the round were that one's
    if (loose.opened && !take((clocks.shot ??= { n: SHOT_BANK, at }), at, 1 / SHOT_FLOOR_S, SHOT_BANK)) return { d: 0, why: 'a shaft quicker than its bow' };
    // the word names no round its quiver kept, so each counts for what its bow spends of it over many shots
    if (ammo) ammo.spent += 1 - roundsKept(bow);
    // the draw is the time since its last loose, as the server's own clock holds a seat's (shots.js); a technique has none
    // and leaves the bow's stacks and their clock as they stood. The stacks allow the seat's slack, as a seat's shot does.
    const drawMs = tech ? 0 : Math.min(DRAW_MS_MOST, at - (clocks.drawnAt ?? -Infinity));
    const kind = bowKindOf(bow, attackSpeedPct(sheet));
    if (!tech) {
      const pace = { stacks: clocks.stacks ?? 0, lastMs: clocks.loosedAt ?? -Infinity, earlyMs: clocks.earlyMs ?? 0 };
      const heard = bowFastHeard(pace, at, kind, SHOT_CLOCK_SLACK_MS);
      clocks.stacks = heard.stacks;
      clocks.loosedAt = heard.lastMs;
      clocks.earlyMs = heard.earlyMs;
    }
    clocks.drawnAt = at;
    if (blow.t.k === 'n') return { d: siegeStrike(sheet, 'arrow', bow, drawMs, rolls) };
    const shaft = tech ? { weapon: bow, fast: 0, pull: 1, summoned: true } : { weapon: bow, fast: clocks.stacks, pull: kind.pull, summoned: false };
    const foe = { entity: e, ai: { detected: true } };
    const enchantCtx = strikesOn(book, e, key, sheet, clocks, at, rolls, struck);
    const rolled = rollAsSeat(sheet, e, () => playerArrowDamage(shaft, foe, { playerEntity: sheet, swing: RESTING_SWING, back: !!blow.bk, weaponAnimTime: drawMs, rolls, enchantCtx }));
    const weighed = tech ? scaleBlowDamage(rolled, blowMult(tech, foe)) : rolled;
    const d = bossStrike(e, Math.max(0, bowFastDamage(shaft, weighed)), { kind: 'arrow' }).damage + struck.n + bodyFollowUps(sheet, e, rolled, bow, 'arrow', { behind: !!blow.bk, landing: shaftLanding({ ...shaft, technique: tech }, foe) });
    return loose.plain ? { d, why: `${loose.plain}: rolled plain` } : { d };
  }
  // a siege's cast names a spell of its book alone: no stand-in carries a round, no frame names a piece
  if (blow.t.k === 'n' && (blow.rd === 1 || blow.it)) return { d: 0, why: 'a round or a piece\'s cast on a siege\'s fighter' };
  if (blow.rd === 1) return roundOn(e, key, clocks, at, rolls);
  const item = blow.it ? usedItem(sheet, blow.it) : null;
  const sp = blow.it ? (item ? (book?.get(blow.it.s) ?? null) : null) : bookSpell(sheet.spells, blow.sp[0], blow.sp[1]);
  // a spell or a piece the fold lacks may be one learnt or drawn since the save: asked again of its home
  if (!sp || !duelSpellOf(sp)) return { d: 0, why: blow.it ? 'an item its record does not hold casting it' : 'a spell its book does not hold', stale: !!(blow.it ? !item : !sp) };
  // what pays is judged before the cast's bank is spent, so a cast asked again after a re-read is not quicker than itself
  const wear = item ? wearOf(clocks, sheet, item) : null;
  if (wear && !(wear.left > 0)) return { d: 0, why: 'a cast from a piece worn past its use' };
  // the cost a seat's cast pays (spells.js), from the count's magicka as a seat's count holds it (seatVitals.js)
  const cost = item ? 0 : calculateCastCost(sp, sheet, { online: true }).sp;
  if (!item && !pool) return { d: 0, why: 'a cast with no count of its magicka' };
  if (pool && !item) poolAccrued(pool, VIT_PVE.mpRegen, VIT_PVE.bank, at);
  // a pool short may be a potion drunk since the save: its home is asked again, and a bottle gone is credited (fold)
  if (pool && !item && cost > pool.v + pool.credit) return { d: 0, why: 'a cast its magicka cannot pay', stale: true };
  if (!take((clocks.cast ??= { n: CAST_BANK, at }), at, 1 / CAST_FLOOR_S, CAST_BANK)) return { d: 0, why: 'a cast quicker than casting allows' };
  if (wear) wear.use();
  else poolTaken(pool, cost);
  castTold(sheet, sp, cost);
  // a siege's fighter takes it on a fresh neutral stand-in, as its page counts a cast there
  if (blow.t.k === 'n') return { d: siegeCast(sheet, sp, rolls) };
  return { d: castOn(sp, e, key, sheet, clocks, at, rolls) };
}

/**
 * The bridge's state: each character's fold of its record, by its revision (its save's and its sky's), and its clocks;
 * each character's count, read from and written to the carries its next room goes on from (`vitals.read(account, ci)`,
 * `vitals.write(account, ci, count)`); the stand-ins. `answer(ask)` takes a room's ask as readBossAsk reads it and
 * answers what bossBlowLaw.js readBossAnswer reads. `onEvent` takes each event for a character's home: the wear its
 * casts spent.
 * @param {{ arena2?: string|null, log?: (line: string) => void, rolls?: () => number, vitals?: { read: (s: string, ci: string) => any, write: (s: string, ci: string, v: any) => void } | null, onEvent?: ((ev: any) => void) | null }} [o]
 */
export function createBossBlows({ arena2 = null, log = () => {}, rolls = Math.random, vitals = null, onEvent = null } = {}) {
  /** @type {Map<string, { rev: string, sheet: any, clocks: any, told: Set<string> }>} */
  const sheets = new Map();
  /** @type {Map<string, { hp: number, max: number, dead: boolean, at: number, m: any }>} */
  const counts = new Map();
  const bodies = new Map();
  /** A fold under way for a character, so two asks fold one save once. @type {Map<string, Promise<any>>} */
  const folding = new Map();
  /** SPELLS.STD by index, the book a piece's spell is read from, loaded once; null with no game files. */
  const std = magicFiles({ arena2, log }).then((m) => m?.spellsByIndex ?? null).catch(() => null);

  async function fold(/** @type {{ ci: string, rev: string, save: string, firm: string|null }} */ v) {
    if (sheets.get(v.ci)?.rev === v.rev) return;
    const key = `${v.ci}:${v.rev}`;
    let p = folding.get(key);
    if (!p) {
      p = recordStats(v.save, { arena2 }).then((read) => (read ? wearSky(read, v.firm) : null));
      folding.set(key, p);
    }
    const read = await p.finally(() => folding.delete(key));
    if (!read?.sheet) return log(`boss: ${v.ci}'s save did not fold`);
    const was = sheets.get(v.ci);
    // the new sheet goes on with what the old one's blows left, and wears its Renown before the two are weighed
    if (was) {
      memoryCarried(was.sheet, read.sheet);
      wearRenown(read.sheet, was.sheet.servedRenown ?? null);
    }
    touch(sheets, v.ci, { rev: v.rev, sheet: read.sheet, clocks: was?.clocks ?? {}, told: was?.told ?? new Set() });
    const m = counts.get(v.ci)?.m;
    if (m && was) poolRecordMoved(m, was.sheet, read.sheet);
    const moved = was ? magickaBottles(was.sheet) - magickaBottles(read.sheet) : 0;
    if (m && moved) bottlesMoved(m, moved, (m.max * PVP_VITALS.mpPotion) / VITAL_WHOLE);
  }

  /**
   * The character's count: its carries' when they were written since this bridge last counted it (another room went on
   * from it), else this bridge's, else whole on its record. Null with none.
   */
  function countOf(/** @type {string} */ s, /** @type {string} */ ci) {
    const kept = counts.get(ci);
    const carried = vitals?.read(s, ci) ?? null;
    const fresh = carried && Number.isFinite(carried.hp) && carried.max > 0 && (!kept || (carried.at ?? 0) > kept.at);
    if (fresh) return touch(counts, ci, { hp: carried.dead ? 0 : carried.hp, max: carried.max, dead: !!carried.dead, at: carried.at ?? 0, m: carried.m ?? null });
    if (kept) return touch(counts, ci, kept);
    const sheet = sheets.get(ci)?.sheet;
    if (!(sheet?.maxHealth > 0)) return null;
    return touch(counts, ci, { hp: sheet.maxHealth, max: sheet.maxHealth, dead: false, at: 0, m: null });
  }

  /**
   * The count's magicka at `at`: its carries' where a count heard it, else the record's as its home saved it, with no
   * credit yet, so a record that holds none casts nothing until its regen pays. The record's round gifts run in it.
   */
  function magickaOf(/** @type {any} */ c, /** @type {any} */ sheet, /** @type {number} */ at) {
    if (!c.m) {
      const max = Number(sheet?.maxMagicka);
      if (!(max > 0)) return null;
      c.m = { v: Math.max(0, Math.min(max, Number(sheet.magicka) || 0)), max, credit: 0, creditAt: -Infinity };
    }
    c.m.at ??= at;
    c.m.round ??= poolBookOf(sheet).round.m;
    return c.m;
  }

  function hurt(/** @type {any} */ h) {
    const c = countOf(h.s, h.ci);
    if (!c) return false;
    if (h.l === 1) Object.assign(c, { hp: c.max, dead: false });
    else if (!c.dead) {
      c.hp = h.m === 1 ? Math.min(c.max, c.hp + h.h * c.max) : Math.max(0, c.hp - h.h * c.max);
      if (c.hp <= 0) c.dead = true;
    }
    c.at = Date.now();
    vitals?.write(h.s, h.ci, c);
    return true;
  }

  return {
    sheets,
    counts,
    /** @param {{ f: string, saves: any[], blows: any[], hurts: any[] }} ask */
    async answer(ask) {
      for (const v of ask.saves) await fold(v);
      const book = ask.blows.length ? await std : null;
      const need = new Set();
      /** @type {[number, number][]} */
      const d = [];
      /** @type {number[]} */
      const st = [];
      for (const b of ask.blows) {
        const held = sheets.get(b.ci);
        if (!held) {
          need.add(b.ci);
          continue;
        }
        touch(sheets, b.ci, held);
        if (b.lv) wearRenown(held.sheet, b.lv);
        // the dead strike nothing, by this server's count, whatever the room's says
        const c = countOf(b.s, b.ci);
        const cast = b.r === BOSS_KINDS.Spell && b.rd !== 1 && !b.it && c && !c.dead;
        const pool = cast ? magickaOf(c, held.sheet, b.at) : null;
        const r = c?.dead ? { d: 0, why: 'a blow from one this server counts dead' } : rollBossBlow(held.sheet, bossBodyOf(bodies, b.t), b, held.clocks, rolls, book, pool);
        // a piece's wear the cast spent reaches its home as it is spent, so a page that keeps it whole is set back
        for (const ev of spentEvents(b.ci, held.clocks)) onEvent?.(ev);
        // what a cast spent is the character's, in the carries its next room goes on from
        if (pool && c) {
          c.at = Date.now();
          vitals?.write(b.s, b.ci, c);
        }
        if (r.why && !r.stale) tell('cheat', 'boss-blow', { account: b.s, ci: b.ci }, { why: r.why });
        if (r.why && !held.told.has(r.why)) {
          held.told.add(r.why);
          log(`boss: ${b.ci} in ${ask.f}: ${r.why}, rolled as nothing`);
        }
        // a blow the fold may be too old for: its room asks the home again and may ask once more (bossDoor.js)
        if (r.stale) st.push(b.q);
        d.push([b.q, Math.max(0, Math.min(BOSS_DMG_MAX, Math.round(r.d)))]);
      }
      const touched = new Set();
      for (const h of ask.hurts) {
        if (hurt(h)) touched.add(h.ci);
        else need.add(h.ci);
      }
      const v = [...touched].map((ci) => {
        const c = /** @type {any} */ (counts.get(ci));
        return [ci, Math.round(c.hp * 1000) / 1000, c.max, c.dead ? 1 : 0];
      });
      return { ok: true, d, need: [...need], v, ...(st.length ? { st } : {}) };
    },
  };
}
