// @ts-check
// A revenant's sheet: what its record puts on the body it stands in, and what that body then takes from a blow.
// The page's stand (systems/revenant/revenant.js applyRevenant) and the game server's copy of a held revenant
// (game-server/src/ledRevenant.js) both call these rules, so the two bodies carry the same numbers. Nothing here
// reads the record's store, the scene or the clock: a caller hands in the terms, the night and the day.
import { registerBlowTakenMod } from '../blowTaken.js';
import { registerEntityFold, newMods, EMPTY_MODS, computeEntityMods } from '../entityMods.js';
import { registerSilverDoubleVeto } from '../../combat/formulas.js';
import { isClassEnemyId } from '../../characters/enemy/enemyBasics.js';
import { ADAPT, ADAPT_MAX, ADAPTATIONS, FESTER, WRATH_MAX, WEAK, WEAKNESS_ELEMENTS, LAST_STAND_RANK, adaptEdge, adaptBlowClass, adaptMask, maskAdapt, isWeakBlow, metalOf, lastStandHealth, weakAt, weakIndex, weaknessPool, drawWeakness } from './revenantFeud.js';
import { WOUNDS, DREAD, HUNT, woundEffects, woundedEdge, dreadStandHealth, sanitizeWounds } from './revenantUnquiet.js';

/** Its rank over what it was: health and blows per rank, and a class foe's level per rank. */
export const REVENANT_HEALTH_PER_RANK = 0.4;
export const REVENANT_DAMAGE_PER_RANK = 0.15;
export const REVENANT_LEVEL_PER_RANK = 3;
/** The highest rank a revenant climbs to. */
export const REVENANT_RANK_MOST = 5;

/** The terms a body is stood on, read off a record or an ask: each field by its own bound, anything else dropped. */
export function standTerms(r) {
  const rank = Math.max(1, Math.min(REVENANT_RANK_MOST, r?.rank | 0));
  const learned = (Array.isArray(r?.learned) ? r.learned : []).filter((a) => ADAPTATIONS.includes(a)).slice(-Math.min(rank, ADAPT_MAX));
  return Object.freeze({
    id: typeof r?.id === 'string' ? r.id : '',
    rank,
    wrath: Math.max(0, Math.min(WRATH_MAX, r?.wrath | 0)),
    wounds: Object.freeze(sanitizeWounds(r?.wounds)),
    learned: Object.freeze(learned),
    weak: r?.weak ?? null,
    dread: r?.dread === true && rank >= REVENANT_RANK_MOST,
  });
}

/** What a body carries of the terms it stands on, where no record is at hand: the server's copy of the page's stamp. */
export const sheetStamp = (t) => ({ id: t.id, rank: t.rank, learned: [...t.learned], weak: t.weak ?? null, edge: woundedEdge(adaptEdge(t.learned, t.weak), t.wounds), dread: t.dread === true });

/**
 * Stands the terms `r` on a freshly built entity that already carries its stamp (`entity.revenant`, with its `edge`):
 * its rank's health and blows, its wrath's, what its wounds and the Dread change, a Relentless one's Speed and a
 * Night-stalker's blows by `night`. `warm`: found on its trail, not yet healed. The terms are kept on the body
 * (`entity.revStood`), which is how a body stood as a revenant is told from one that only took the name.
 * @param {any} entity @param {any} r the record, or an ask's terms @param {{ night?: boolean, warm?: boolean }} [o]
 */
export function wearRevenant(entity, r, { night = false, warm = false } = {}) {
  entity.maxHealth = Math.max(1, Math.round((entity.maxHealth || 1) * (1 + REVENANT_HEALTH_PER_RANK * r.rank)));
  entity.health = entity.maxHealth;
  // what was stood on the kind's own health, which its poise reads
  entity.healthMult = (entity.healthMult ?? 1) * (1 + REVENANT_HEALTH_PER_RANK * r.rank);
  const prior = Number.isFinite(entity.damageScale) && entity.damageScale > 0 ? entity.damageScale : 1;
  entity.damageScale = prior * (1 + REVENANT_DAMAGE_PER_RANK * r.rank);
  const wrath = Math.max(0, Math.min(WRATH_MAX, r.wrath | 0));
  if (wrath) {
    entity.maxHealth = Math.max(1, Math.round(entity.maxHealth * (1 + FESTER.HEALTH * wrath)));
    entity.health = entity.maxHealth;
    entity.healthMult *= 1 + FESTER.HEALTH * wrath;
    entity.damageScale *= 1 + FESTER.BLOWS * wrath;
  }
  const wnd = woundEffects(r.wounds);
  const hm = wnd.health * (r.dread ? DREAD.HEALTH : 1);
  if (hm !== 1) {
    entity.maxHealth = Math.max(1, Math.round(entity.maxHealth * hm));
    entity.health = entity.maxHealth;
    entity.healthMult *= hm;
  }
  if (wnd.blows !== 1) entity.damageScale *= wnd.blows;
  if (wnd.speed && entity.stats) entity.stats.speed = Math.max(0, (entity.stats.speed ?? 0) + wnd.speed);
  const edge = entity.revenant.edge;
  if (edge.relentless && entity.stats) entity.stats.speed = (entity.stats.speed ?? 0) + ADAPT.RELENTLESS_SPEED;
  if (edge.nightStalker && night) entity.damageScale *= ADAPT.NIGHT_BLOWS;
  // its stand's blows over its kind's, which its puppets on other pages strike with
  entity.revenant.blows = entity.damageScale / prior;
  computeEntityMods(entity);
  if (warm) entity.health = Math.max(1, Math.round(entity.maxHealth * HUNT.HEALTH));
  entity.revStood = standTerms(r);
  return entity;
}

/**
 * Stands a revenant on an entity where no record is at hand, from terms alone: the stamp those terms make, then the
 * sheet. `terms.night` is the builder's own reading of the sky. This is how the game server wears its copy.
 */
export function standRevenant(entity, terms) {
  entity.revenant = sheetStamp(terms);
  return wearRevenant(entity, terms, { night: terms.night === true });
}

/** Whether `entity` was stood as the revenant whose name it carries, by `wearRevenant`. */
export const stoodRevenant = (entity) => !!entity?.revenant?.id && entity.revStood?.id === entity.revenant.id;
/** Whether `entity` took a revenant's name as it stood (a deed's birth), so wears its kind's own sheet under it. */
export const namedRevenant = (entity) => typeof entity?.revenant?.id === 'string' && entity.revenant.id !== '' && !stoodRevenant(entity);

/**
 * Puts the stamp of the terms on a body that took the name as it stood, as the page's deed stamps it: its lessons
 * and its weakness, which its blows taken and its resists read. Its health and its blows stay its kind's, since
 * only a stand changes them (`wearRevenant`). This is how the game server's copy takes the name.
 */
export function stampRevenant(entity, terms) {
  entity.revenant = sheetStamp(terms);
  computeEntityMods(entity);
  return entity;
}

/** A class foe's level as a revenant of `rank`, over the level its player gives it. */
export const revenantLevel = (level, rank) => Math.max(1, (level | 0) + (rank | 0) * REVENANT_LEVEL_PER_RANK);

/** How many last stands a revenant has in one stand of its body: none under its rank, the Dread's two. */
export const standsMost = (rank, dread = false) => ((rank | 0) < LAST_STAND_RANK ? 0 : dread ? DREAD.STANDS : 1);
/** The share of its health its `n`th last stand (from 1) brings it back to: its rank's, the Dread's second its own. */
export const standShare = (rank, n = 1, dread = false) => (dread ? dreadStandHealth(n, lastStandHealth(rank)) : lastStandHealth(rank));
/** The health a last stand brings a body of `maxHealth` back to. */
export const standHealth = (maxHealth, rank, n = 1, dread = false) => Math.max(1, Math.round((maxHealth || 1) * standShare(rank, n, dread)));

/** Whether a blow is of the weakness `target` stands with, by its class or its metal alone. */
const ownWeakBlow = (target, { kind = 'melee', weapon = null, attacker = null } = {}) =>
  isWeakBlow(target?.revenant?.weak, adaptBlowClass(attacker, weapon, kind), metalOf(weapon), false);

/**
 * Registers what a standing revenant takes from a blow, on the saving throw and from silver, in this process. The
 * page and the game server each hand in their own sky: `isDay()` answers whether it reads day now.
 * @param {{ isDay: () => boolean }} o
 */
export function serveRevenantRules({ isDay }) {
  registerBlowTakenMod('revenant', (attacker, target, weapon, info) => {
    const edge = target?.revenant?.edge;
    if (!edge) return 1;
    // its weakness is weighed ahead of every lesson: the daylight's on every blow by day, a class's or a metal's
    if (edge.weak === 'daylight') { if (isDay()) return WEAK.DAYLIGHT; }
    else if (info?.kind !== 'spell' && ownWeakBlow(target, { kind: info?.kind ?? 'melee', weapon, attacker })) return WEAK.STRUCK;
    if (info?.kind === 'spell') return 1;
    return edge.taken[adaptBlowClass(attacker, weapon, info?.kind)] ?? 1;
  });
  registerEntityFold('revenant', (entity) => {
    const edge = entity?.revenant?.edge;
    const weakEl = edge && WEAKNESS_ELEMENTS.includes(edge.weak) ? edge.weak : null;
    if (!edge || (!Object.keys(edge.resist).length && !weakEl)) return EMPTY_MODS;
    const m = newMods();
    Object.assign(m.resist, edge.resist);
    if (weakEl) m.resist[weakEl] = (m.resist[weakEl] ?? 0) + WEAK.RESIST;
    return m;
  });
  registerSilverDoubleVeto('revenant', (target) => target?.revenant?.edge?.silverScarred === true);
}

const WOUND_KEYS = Object.freeze(Object.keys(WOUNDS));
/** Its wounds as a mask, a bit for each kind of wound in the table's order, and the mask read back. */
export const woundMask = (wounds) => sanitizeWounds(wounds).reduce((m, w) => m | (1 << WOUND_KEYS.indexOf(w)), 0);
export const maskWounds = (mask) => WOUND_KEYS.filter((_, i) => ((Number(mask) >>> i) & 1) === 1);

/**
 * What an ask says of a body stood as a revenant (net/gsWire.js readGsRevenant), under `rv`: `id` its record's id,
 * `rk` its rank, and what it stood with where it has any: `wr` its wrath, `wd` its wounds, `ad` its lessons, `wq`
 * its weakness, `dr` 1 the Dread. A body that took the name as it stood says `nm` 1, with its stamp's rank, lessons
 * and weakness alone. Empty for any other body.
 */
export function revenantAsk(entity) {
  if (namedRevenant(entity)) return namedAsk(standTerms(entity.revenant));
  if (!stoodRevenant(entity)) return {};
  const t = entity.revStood;
  const wd = woundMask(t.wounds);
  const ad = adaptMask(t.learned);
  const wq = weakIndex(t.weak);
  return { rv: { id: t.id, rk: t.rank, ...(t.wrath ? { wr: t.wrath } : {}), ...(wd ? { wd } : {}), ...(ad ? { ad } : {}), ...(wq >= 0 ? { wq } : {}), ...(t.dread ? { dr: 1 } : {}) } };
}

/** The ask of a body named as it stood, from its stamp's terms: never a wrath, a wound or the Dread, which a stand wears. */
const namedAsk = (t) => {
  const ad = adaptMask(t.learned);
  const wq = weakIndex(t.weak);
  return { rv: { id: t.id, rk: t.rank, ...(ad ? { ad } : {}), ...(wq >= 0 ? { wq } : {}), nm: 1 } };
};

/**
 * The terms the game server stands its copy on, from an ask's own (`{ id, rank, wrath, wounds, lessons, weak, dread }`,
 * the masks as sent) for a foe of kind `mobileType`. A weakness its kind cannot draw is drawn again from its id, as
 * its record draws one (`blunt` is the draw's own answer for a kind left with none); lessons past its rank's go.
 */
export function askTerms(ask, mobileType) {
  const said = weakAt(ask?.weak);
  const weak = said === 'blunt' || weaknessPool(mobileType).some(([w]) => w === said) ? said : drawWeakness(ask?.id ?? '', mobileType);
  return standTerms({ id: ask?.id, rank: ask?.rank, wrath: ask?.wrath, wounds: maskWounds(ask?.wounds ?? 0), learned: maskAdapt(ask?.lessons ?? 0), weak, dread: ask?.dread === true });
}

/** A foe's level on the server for the record it is built from: a class foe stood as a revenant, its rank's higher.
 *  One that took the name as it stood was built at its plain level. */
export const builtLevel = (mobileType, level, terms) => (terms && !terms.named && isClassEnemyId(mobileType) ? revenantLevel(level, terms.rank) : level);
