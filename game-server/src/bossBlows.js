// The game server's half of the bridge to a big boss's room on the relay (src/net/bossBlowLaw.js). The room asks the
// roll of each blow its referee believed; the server rolls it on the character's own record against the body's
// stand-in, as the page rolls it on its machine (scenes/dungeonContext.js swingOnBoss, standInSpell.js onBody): the
// record's weapon, bow or spell, the blow's own to-hit, the boss's traits. The record comes from the character's home
// through the room, once a revision, and is folded here as a seat's is (character.js recordStats). A blow quicker than
// the record's weapon, bow or casting allows rolls nothing. The room also tells the boss's blows its count judged: they
// come off this server's count of the character's health, the one its next room goes on from (vitalsCarry.js), and that
// count's death is the fight's.
import { recordStats, wearSky } from './character.js';
import { rollAsSeat } from './seatRolls.js';
import { swingFloorOf } from './seatHands.js';
import { take } from './bucket.js';
import { SHOT_FLOOR_S, SHOT_BANK } from './shots.js';
import { CAST_FLOOR_S, CAST_BANK, bookSpell } from './spells.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { playerAttackOptions } from '../../src/combat/playerWeapon.js';
import { playerArrowDamage } from '../../src/combat/arrowFlight.js';
import { bowFastDamage, bowFastStacks, bowKindOf } from '../../src/combat/bowBloom.js';
import { backstabChanceOf } from '../../src/scenes/hostCombat.js';
import { duelSpellOf } from '../../src/combat/duelCombat.js';
import { applySpell } from '../../src/systems/effects.js';
import { bossStrike, giveBossTraits, relayBossTraits } from '../../src/systems/bossTraits.js';
import { equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { MAX_BOW_HELD_DRAWN_SECONDS } from '../../src/characters/weaponStates.js';
import { siegeIsBow } from '../../src/net/siege/siegeRef.js';
import { GATE_BOSSES } from '../../src/net/gate/gateLaw.js';
import { bossStandIn, crystalStandIn, hostStandIn, bossLookOf, hostLookOf } from '../../src/world/gate/gateBoss.js';
import { BOSS_KINDS, BOSS_DMG_MAX } from '../../src/net/bossBlowLaw.js';

/** Swings a character may bank against its weapon's floor, one in each hand, as a seat's (foes.js SWING_BANK). */
const SWING_BANK = 2;
/** The longest draw the bow machine holds before it lets the arrow down. */
const DRAW_MS_MOST = MAX_BOW_HELD_DRAWN_SECONDS * 1000;
/** The resting bow's swing terms, as a seat's shaft is rolled (shots.js). */
const RESTING_SWING = Object.freeze({ damage: 0, toHit: 0 });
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
function bowOf(/** @type {any} */ sheet) {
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

/** A Map kept to `most`, the entry used last at its end. */
function touch(/** @type {Map<string, any>} */ map, /** @type {string} */ key, /** @type {any} */ value, most = BOSS_SHEETS_MOST) {
  map.delete(key);
  map.set(key, value);
  if (map.size > most) map.delete(map.keys().next().value);
  return value;
}

/**
 * The stand-in a blow on body `t` is rolled against (world/gate/gateBoss.js), made once a body and kept: the Warden with
 * his two traits as the page gives them (dungeonContext.js gateBossBody), a crystal, one of his host by its kind and
 * the night's aspect.
 */
export function bossBodyOf(/** @type {Map<string, any>} */ bodies, /** @type {any} */ t) {
  const key = t.k === 'a' ? `a:${t.b}:${t.m}:${t.ap}` : `${t.k}:${t.b}`;
  const kept = bodies.get(key);
  if (kept) return kept;
  const look = bossLookOf(t.b);
  let e;
  if (t.k === 'x') e = crystalStandIn(look);
  else if (t.k === 'a') e = hostStandIn(hostLookOf(t.m, t.ap));
  else {
    e = bossStandIn(look, GATE_BOSSES.find((b) => b.id === t.b)?.name ?? GATE_BOSSES[0].name);
    giveBossTraits(e, relayBossTraits(e.name, look.mobile), { own: false });
  }
  return touch(bodies, key, e, 64);
}

/** A harmful spell's hurts on a stand-in, counted and never taken (scenes/gate/standInSpell.js countOnStandIn). */
function spellOnStandIn(/** @type {any} */ harm, /** @type {any} */ e, /** @type {any} */ sheet, /** @type {() => number} */ rolls) {
  const got = { n: 0 };
  const sinks = { hurt: (/** @type {number} */ n) => (got.n += Math.max(0, n)), heal() {}, drainFatigue() {}, restoreFatigue() {}, drainMagicka() {}, restoreMagicka() {} };
  e.activeEffects = [];
  try {
    applySpell(harm, sheet.level, e, sinks, rolls, { entity: sheet });
  } finally {
    e.activeEffects = [];
  }
  return got.n;
}

/**
 * The roll of one blow on `sheet` against stand-in `e`, after the record's own pace (`clocks`, the character's): a
 * melee blow with the record's lead weapon, a shaft with its bow, a spell from its book. Answers the damage, 0 for a
 * miss or a blow the record cannot strike; `why` names a refusal.
 */
export function rollBossBlow(/** @type {any} */ sheet, /** @type {any} */ e, /** @type {any} */ blow, /** @type {any} */ clocks, /** @type {() => number} */ rolls) {
  const at = blow.at;
  if (blow.r === BOSS_KINDS.Melee) {
    if (!take((clocks.swing ??= { n: SWING_BANK, at }), at, 1 / swingFloorOf(sheet), SWING_BANK)) return { d: 0, why: 'a swing quicker than its weapon' };
    const weapon = weaponOf(sheet);
    const opts = playerAttackOptions(weapon, null, blow.bk ? backstabChanceOf(sheet, true, null) : 0, rolls);
    const d = rollAsSeat(sheet, e, () => calculateAttackDamage(sheet, e, { ...opts, weapon, rolls }));
    return { d: bossStrike(e, d, { kind: 'melee', weapon }).damage };
  }
  if (blow.r === BOSS_KINDS.Shaft) {
    const bow = bowOf(sheet);
    if (!bow) return { d: 0, why: 'a shaft with no bow in its hands' };
    if (!take((clocks.shot ??= { n: SHOT_BANK, at }), at, 1 / SHOT_FLOOR_S, SHOT_BANK)) return { d: 0, why: 'a shaft quicker than its bow' };
    // the draw is the time since its last loose, as the server's own clock holds a seat's (shots.js)
    const drawMs = Math.min(DRAW_MS_MOST, at - (clocks.drawnAt ?? -Infinity));
    const kind = bowKindOf(bow);
    clocks.stacks = bowFastStacks(clocks.stacks ?? 0, (at - (clocks.drawnAt ?? -Infinity)) / 1000, kind);
    clocks.drawnAt = at;
    const shaft = { weapon: bow, fast: clocks.stacks, pull: kind.pull, summoned: false };
    const foe = { entity: e, ai: { detected: true } };
    const rolled = rollAsSeat(sheet, e, () => playerArrowDamage(shaft, foe, { playerEntity: sheet, swing: RESTING_SWING, back: !!blow.bk, weaponAnimTime: drawMs, rolls }));
    return { d: bossStrike(e, Math.max(0, bowFastDamage(shaft, rolled)), { kind: 'arrow' }).damage };
  }
  const sp = bookSpell(sheet.spells, blow.sp[0], blow.sp[1]);
  const harm = sp ? duelSpellOf(sp) : null;
  if (!harm) return { d: 0, why: 'a spell its book does not hold' };
  if (!take((clocks.cast ??= { n: CAST_BANK, at }), at, 1 / CAST_FLOOR_S, CAST_BANK)) return { d: 0, why: 'a cast quicker than casting allows' };
  const dealt = spellOnStandIn(harm, e, sheet, rolls);
  return { d: dealt >= 1 ? bossStrike(e, dealt, { kind: 'spell', element: sp.element ?? null }).damage : 0 };
}

/**
 * The bridge's state: each character's fold of its record, by revision, and its clocks; each character's count, read
 * from and written to the carries its next room goes on from (`vitals.read(account, ci)`, `vitals.write(account, ci,
 * count)`); the stand-ins. `answer(ask)` takes a room's ask as readBossAsk reads it and answers what bossBlowLaw.js
 * readBossAnswer reads.
 * @param {{ arena2?: string|null, log?: (line: string) => void, rolls?: () => number, vitals?: { read: (s: string, ci: string) => any, write: (s: string, ci: string, v: any) => void } | null }} [o]
 */
export function createBossBlows({ arena2 = null, log = () => {}, rolls = Math.random, vitals = null } = {}) {
  /** @type {Map<string, { rev: string, sheet: any, clocks: any, told: Set<string> }>} */
  const sheets = new Map();
  /** @type {Map<string, { hp: number, max: number, dead: boolean, at: number }>} */
  const counts = new Map();
  const bodies = new Map();
  /** A fold under way for a character, so two asks fold one save once. @type {Map<string, Promise<any>>} */
  const folding = new Map();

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
    touch(sheets, v.ci, { rev: v.rev, sheet: read.sheet, clocks: was?.clocks ?? {}, told: was?.told ?? new Set() });
  }

  /**
   * The character's count: its carries' when they were written since this bridge last counted it (another room went on
   * from it), else this bridge's, else whole on its record. Null with none.
   */
  function countOf(/** @type {string} */ s, /** @type {string} */ ci) {
    const kept = counts.get(ci);
    const carried = vitals?.read(s, ci) ?? null;
    const fresh = carried && Number.isFinite(carried.hp) && carried.max > 0 && (!kept || (carried.at ?? 0) > kept.at);
    if (fresh) return touch(counts, ci, { hp: carried.dead ? 0 : carried.hp, max: carried.max, dead: !!carried.dead, at: carried.at ?? 0 });
    if (kept) return touch(counts, ci, kept);
    const sheet = sheets.get(ci)?.sheet;
    if (!(sheet?.maxHealth > 0)) return null;
    return touch(counts, ci, { hp: sheet.maxHealth, max: sheet.maxHealth, dead: false, at: 0 });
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
      const need = new Set();
      /** @type {[number, number][]} */
      const d = [];
      for (const b of ask.blows) {
        const held = sheets.get(b.ci);
        if (!held) {
          need.add(b.ci);
          continue;
        }
        touch(sheets, b.ci, held);
        // the dead strike nothing, by this server's count, whatever the room's says
        const r = countOf(b.s, b.ci)?.dead ? { d: 0, why: 'a blow from one this server counts dead' } : rollBossBlow(held.sheet, bossBodyOf(bodies, b.t), b, held.clocks, rolls);
        if (r.why && !held.told.has(r.why)) {
          held.told.add(r.why);
          log(`boss: ${b.ci} in ${ask.f}: ${r.why}, rolled as nothing`);
        }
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
      return { ok: true, d, need: [...need], v };
    },
  };
}
