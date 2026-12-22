// @ts-check
// Alchemy's mixing, as both ends read it: which effects two to four ingredients make, how strong and how long, the
// chance a potion comes out, its worth and its XP, and a mixed potion's own record: the rank each effect is read from,
// its bundle for the drink, and the check that a record is one a mix could make. Morrowind's rules (OpenMW's alchemy.cpp), with the game's departures:
// an instant effect lands x20 at once, a duration runs twice Morrowind's seconds in rounds of 5, and success starts at
// 25. Pure: no clock, no DOM, no network.
import { MIX_EFFECTS, MIX_INGREDIENTS, MIX_APPARATUS, INSTANT, ONCE, BOTH, DURATION } from './mixTables.js';
import { alchemyDiscoveryXp } from './alchemyRanks.js';
import { COUNTER_ONLY, keyTemplate, ingredientKeys, HIDES, ORES, RESIN, STALHRIM } from './professionLaw.js';
import { BREWER, DISTILLER, MASTER_ALCHEMIST } from './alchemyLaw.js';
import { POTION_RECIPES, POTION_DEFAULT_TEXTURE_RECORD, potionKeyFromCauldron } from '../systems/potionRecipes.js';
import { checkName, textCaught } from './nameFilter.js';

/** Morrowind's game settings: fPotionStrengthMult, fPotionT1MagMult and fPotionT1DurMult. */
export const MIX_MW = Object.freeze({ strength: 0.5, magnitude: 1.5, duration: 0.5 });
/** An instant effect's magnitude is Morrowind's x20, and a duration is Morrowind's seconds x2, run in 5-second rounds. */
export const MIX_INSTANT_TIMES = 20;
export const MIX_DURATION_TIMES = 2;
export const MIX_ROUND_S = 5;
/** Success is 25 + the factor, per cent. */
export const MIX_SUCCESS_FLOOR = 25;
/** The most a factor counts: rank 100, and Intelligence and Luck to 200 each. */
export const MIX_FACTOR_MOST = 140;
/** Two to four different ingredients a mix; a potion carries at most what four can share. */
export const MIX_INGREDIENTS_LEAST = 2;
export const MIX_INGREDIENTS_MOST = 4;
export const MIX_EFFECTS_MOST = 8;
/** A potion's name, the spell maker's limit (realm/actKinds.js SPELL_NAME_MAX). */
export const MIX_NAME_MAX = 31;
/** The rank-100 choice that keeps ingredients. */
export const FRUGAL = 'frugal';
/** The quality choices, per cent stronger and longer: the Distiller at 50, the Master Alchemist at 100. */
export const MIX_QUALITY_PCT = Object.freeze({ [DISTILLER]: 15, [MASTER_ALCHEMIST]: 25 });
/** The Brewer's chance a potion comes out twice, and Frugal's that an ingredient is not spent, per cent. */
export const MIX_BREWER_PCT = 15;
export const MIX_FRUGAL_PCT = 20;
/** A potion's XP: 10 an effect and 5 a tier of its rarest ingredient; past rank 40, tier-1 goods alone give a quarter. */
export const MIX_XP = Object.freeze({ perEffect: 10, perTier: 5, quarterPast: 40 });
/** The rank each of an ingredient's four effects shows from. */
export const MIX_SHOWN_FROM = Object.freeze([0, 50, 75, 90]);
/** The Mortar and Pestle a station lends: an Apprentice's. */
export const MIX_STATION_MORTAR = 0.5;
/** The most potions one mix tries, each spending one of every ingredient; with every one a Brewer's second, twice it. */
export const MIX_TRIES_MOST = 20;
export const MIX_MADE_MOST = 2 * MIX_TRIES_MOST;
/** The most gold a mixed potion is worth: past any mix's factor x Mortar, and any four counter goods' worth. */
export const MIX_WORTH_MOST = 10_000;

const EFFECT = new Map(MIX_EFFECTS.map((e) => [e.id, e]));
const ORDER = new Map(MIX_EFFECTS.map((e, i) => [e.id, i]));
const INGREDIENT = new Map(MIX_INGREDIENTS.map((g) => [g.template, g]));
const TOOL = new Map(MIX_APPARATUS.map((t) => [t.template, t]));
const COUNTER_TEMPLATES = new Set(COUNTER_ONLY.map(keyTemplate).filter((t) => t != null));
/**
 * @typedef {[string, number, number, number?]} MixRow an effect's id, magnitude and rounds, and the rank it is read from
 * where its ingredients ask more than its floor (mixReadFloor)
 * @typedef {{ e: MixRow[], n?: string }} MixRecord a potion's effects and its name
 */

/** An effect by its id, or null. @param {unknown} id */
export const mixEffectById = (id) => (typeof id === 'string' ? (EFFECT.get(id) ?? null) : null);
/** An ingredient by its item template, or null. @param {unknown} template */
export const mixIngredientOf = (template) => (typeof template === 'number' ? (INGREDIENT.get(template) ?? null) : null);
/** An apparatus by its item template, or null. @param {unknown} template */
export const mixToolOf = (template) => (typeof template === 'number' ? (TOOL.get(template) ?? null) : null);
/** How many of an ingredient's effects a rank shows: one from 0, two from 50, three from 75, all four from 90. */
export const mixShownEffects = (/** @type {number} */ rank) => MIX_SHOWN_FROM.filter((from) => rank >= from).length;

/**
 * The rank from which two of `templates` show effect `id`, as a mix needs two: each shows it from its place's rank
 * (MIX_SHOWN_FROM). The one rank where only one carries it. @param {readonly unknown[]} templates @param {string} id
 */
export function mixReadFromOf(templates, id) {
  const from = templates
    .map((template) => mixIngredientOf(template)?.effects.indexOf(id) ?? -1)
    .filter((at) => at >= 0)
    .map((at) => MIX_SHOWN_FROM[at])
    .sort((a, b) => a - b);
  return from[1] ?? from[0] ?? 0;
}
/** Each potion effect's floor: the rank from which some two ingredients show it, the least any bottle of it asks. */
const READ_FLOOR = new Map(
  MIX_EFFECTS.filter((e) => e.potion).map((e) => [
    e.id,
    mixReadFromOf(
      MIX_INGREDIENTS.map((g) => g.template),
      e.id,
    ),
  ]),
);
/** The rank a bottle made of no ingredients, a seller's or a caster's, is read from. @param {unknown} id */
export const mixReadFloor = (id) => (typeof id === 'string' ? (READ_FLOOR.get(id) ?? 0) : 0);
/** The rank a record's row is read from: its own where its ingredients ask more than the floor, else the floor. @param {MixRow} row */
export const mixReadFrom = (row) => row[3] ?? mixReadFloor(row[0]);

/**
 * The effects a mix makes: each potion effect two or more of its ingredients carry, in MIX_EFFECTS's order. Or why it
 * makes none: `count` (not 2 to 4), `same` (an ingredient twice), `unknown` (not an ingredient), `none` (nothing shared).
 * @param {unknown} templates the ingredients' item templates
 * @returns {{ effects: string[] } | { error: string }}
 */
export function mixSharedEffects(templates) {
  if (!Array.isArray(templates) || templates.length < MIX_INGREDIENTS_LEAST || templates.length > MIX_INGREDIENTS_MOST)
    return { error: 'count' };
  if (new Set(templates).size !== templates.length) return { error: 'same' };
  /** @type {Map<string, number>} */
  const carried = new Map();
  for (const template of templates) {
    const ingredient = mixIngredientOf(template);
    if (!ingredient) return { error: 'unknown' };
    for (const id of ingredient.effects) carried.set(id, (carried.get(id) ?? 0) + 1);
  }
  const effects = MIX_EFFECTS.filter((e) => e.potion && (carried.get(e.id) ?? 0) >= 2).map((e) => e.id);
  return effects.length ? { effects } : { error: 'none' };
}

/**
 * The mixer's factor: Alchemy rank + Intelligence / 10 + Luck / 10, at most MIX_FACTOR_MOST.
 * @param {{ rank?: number, intelligence?: number, luck?: number }} mixer
 */
export function mixFactor({ rank = 0, intelligence = 0, luck = 0 }) {
  const counted = (/** @type {number} */ v) => (Number.isFinite(v) ? Math.max(0, v) : 0);
  return Math.min(MIX_FACTOR_MOST, counted(rank) + counted(intelligence) / 10 + counted(luck) / 10);
}
/** The chance a potion comes out, per cent: 25 + the factor, at most 100. @param {number} factor */
export const mixSuccessPct = (factor) => Math.min(100, MIX_SUCCESS_FLOOR + factor);
/** How much stronger and longer the mixer's choices make a potion, per cent. @param {unknown} spec50 @param {unknown} spec100 */
export const mixQualityPct = (spec50, spec100) =>
  (spec50 === DISTILLER ? MIX_QUALITY_PCT[DISTILLER] : 0) +
  (spec100 === MASTER_ALCHEMIST ? MIX_QUALITY_PCT[MASTER_ALCHEMIST] : 0);
/** A mix's strength: the factor x the Mortar's quality x 0.5, raised by the quality choices. */
export const mixStrength = (/** @type {number} */ factor, /** @type {number} */ mortar, qualityPct = 0) =>
  factor * mortar * MIX_MW.strength * ((100 + qualityPct) / 100);

/** @typedef {{ mortar: number, alembic?: number, retort?: number, calcinator?: number }} MixTools the qualities, 0 none */

/**
 * The apparatus' share of one value, as Morrowind's applyTools: a helpful effect gains the Retort's and the Calcinator's
 * quality, a harmful one is divided by the Alembic's (with the Calcinator's), and a Calcinator alone adds to both. An
 * effect with no magnitude takes the duration-only shares.
 * @param {number} value @param {import('./mixTables.js').MixEffect} effect @param {MixTools} tools
 */
function withTools(value, effect, tools) {
  const both = effect.lands !== DURATION;
  const tool = (effect.harmful ? tools.alembic : tools.retort) ?? 0;
  const calcinator = tools.calcinator ?? 0;
  if (tool > 0 && calcinator > 0) {
    if (effect.harmful) return value / (2 * tool + 3 * calcinator);
    return value + (both ? 2 * tool + calcinator : (2 / 3) * (tool + calcinator) + 0.5);
  }
  if (tool > 0) return effect.harmful ? value / (1 + tool) : value + (both ? tool : tool + 0.5);
  if (calcinator > 0) return value + (both ? calcinator : calcinator + 0.5);
  return value;
}

/** @typedef {{ id: string, magnitude: number, seconds: number, rounds: number }} MixedEffect 0 where it has none */
/**
 * One effect at a mix's `strength`: its magnitude from its own cost, its duration from the lower of Morrowind's cost
 * and the game's, each with the apparatus' share. Null where either rounds to nothing, so it drops out of the potion.
 * @param {string} id @param {number} strength @param {MixTools} tools
 * @returns {MixedEffect | null}
 */
export function mixEffectAt(id, strength, tools) {
  const effect = EFFECT.get(id);
  if (!effect || !effect.potion) return null;
  if (effect.lands === ONCE) return { id, magnitude: 0, seconds: 0, rounds: 0 };
  const magnitudeCost = effect.dfoCost ?? effect.cost;
  let magnitude = 0;
  if (effect.lands !== DURATION) {
    const raw = withTools(strength / MIX_MW.magnitude / magnitudeCost, effect, tools);
    magnitude = Math.round(effect.lands === INSTANT ? raw * MIX_INSTANT_TIMES : raw);
    if (magnitude < 1) return null;
    if (effect.ceiling != null) magnitude = Math.min(effect.ceiling, magnitude);
  }
  if (effect.lands === INSTANT) return { id, magnitude, seconds: 0, rounds: 0 };
  const durationCost = Math.min(effect.cost, magnitudeCost);
  const seconds = Math.round(withTools(strength / MIX_MW.duration / durationCost, effect, tools) * MIX_DURATION_TIMES);
  if (seconds < 1) return null;
  return { id, magnitude, seconds, rounds: Math.ceil(seconds / MIX_ROUND_S) };
}

/**
 * A MIX: each potion of it, from the ingredients' `templates`, the `tools` (a Mortar and Pestle at least) and the
 * mixer's rank, Intelligence, Luck and choices: its effects, its record, the factor and its chance to come out. Or why
 * none: mixSharedEffects's reasons, `mortar` (no Mortar and Pestle) or `weak` (every shared effect too weak to count).
 * @param {{ templates: unknown, tools: MixTools | null, rank?: number, intelligence?: number, luck?: number, spec50?: string | null, spec100?: string | null }} mix
 * @returns {{ effects: MixedEffect[], record: MixRecord, factor: number, successPct: number } | { error: string }}
 */
export function mixPotion({ templates, tools, rank = 0, intelligence = 0, luck = 0, spec50 = null, spec100 = null }) {
  const shared = mixSharedEffects(templates);
  if ('error' in shared) return shared;
  if (!tools || !(tools.mortar > 0)) return { error: 'mortar' };
  const factor = mixFactor({ rank, intelligence, luck });
  const strength = mixStrength(factor, tools.mortar, mixQualityPct(spec50, spec100));
  const effects = /** @type {MixedEffect[]} */ (
    shared.effects.map((id) => mixEffectAt(id, strength, tools)).filter(Boolean)
  );
  if (!effects.length) return { error: 'weak' };
  const made = /** @type {number[]} */ (templates);
  /** @returns {MixRow} */
  const row = (/** @type {MixedEffect} */ x) => {
    const from = mixReadFromOf(made, x.id);
    return from > mixReadFloor(x.id) ? [x.id, x.magnitude, x.rounds, from] : [x.id, x.magnitude, x.rounds];
  };
  return {
    effects,
    record: { e: effects.map(row) },
    factor,
    successPct: mixSuccessPct(factor),
  };
}

/**
 * The best of each kind of apparatus among `held` item templates. A station lends an Apprentice Mortar and Pestle.
 * @param {readonly unknown[]} held @param {boolean} [station]
 * @returns {Required<MixTools>}
 */
export function mixToolsOf(held, station = false) {
  const tools = { mortar: station ? MIX_STATION_MORTAR : 0, alembic: 0, retort: 0, calcinator: 0 };
  for (const template of held ?? []) {
    const tool = mixToolOf(template);
    if (tool) tools[/** @type {keyof typeof tools} */ (tool.kind)] = Math.max(tools[tool.kind], tool.quality);
  }
  return tools;
}

/**
 * The apparatus a pack holds: the template of each of its `items` that is one, in pack order. The service reads it off
 * the realm record and the page off the live pack, so both count the same pieces. @param {unknown} items
 * @returns {number[]}
 */
export const mixApparatusOf = (items) =>
  (Array.isArray(items) ? items : [])
    .map((it) => (it && typeof it === 'object' ? /** @type {any} */ (it).templateIndex : null))
    .filter((template) => mixToolOf(template) != null);

/**
 * The apparatus a mixer chose, `use` one template of each kind at most and each among `held`: its quality for each kind,
 * none for a kind not chosen, and a station's Apprentice Mortar and Pestle where no Mortar and Pestle is. Null for a
 * choice the pack cannot make. @param {readonly unknown[]} held @param {unknown} use @param {boolean} [station]
 * @returns {Required<MixTools> | null}
 */
export function mixToolsChosen(held, use, station = false) {
  if (!Array.isArray(use)) return null;
  const tools = mixToolsOf([], station);
  const kinds = new Set();
  for (const template of use) {
    const tool = mixToolOf(template);
    if (!tool || kinds.has(tool.kind) || !held.includes(template)) return null;
    kinds.add(tool.kind);
    tools[tool.kind] = Math.max(tools[tool.kind], tool.quality);
  }
  return tools;
}

/** The four kinds of apparatus, in the order a mixer sees them. */
export const MIX_TOOL_KINDS = Object.freeze(/** @type {const} */ (['mortar', 'alembic', 'retort', 'calcinator']));

/** Whether two sets of apparatus mix alike: the same quality of each kind. @param {MixTools} a @param {MixTools} b */
export const mixToolsSame = (a, b) => MIX_TOOL_KINDS.every((kind) => (a[kind] ?? 0) === (b[kind] ?? 0));

/** Whether every ingredient is one only a counter sells, the Apothecaries' reagents. @param {readonly number[]} templates */
export const mixCounterOnly = (templates) => templates.length > 0 && templates.every((t) => COUNTER_TEMPLATES.has(t));
/** The Brewer's chance a potion comes out twice, per cent: none for the counter's goods alone. */
export const mixDoublePct = (/** @type {unknown} */ spec50, counterOnly = false) =>
  !counterOnly && spec50 === BREWER ? MIX_BREWER_PCT : 0;
/** Frugal's chance an ingredient is not spent, per cent: none for the counter's goods alone. */
export const mixKeepPct = (/** @type {unknown} */ spec100, counterOnly = false) =>
  !counterOnly && spec100 === FRUGAL ? MIX_FRUGAL_PCT : 0;

/** The Stores' rows of the game's own goods: a hide's, an ore's, Raw Stalhrim's and Forestry's Resin, by template and by key. */
const GAME_KEYS = new Map([...HIDES, ...ORES, STALHRIM, RESIN].map((m) => [m.templateIndex, m.key]));
const GAME_TEMPLATES = new Map([...GAME_KEYS].map(([template, key]) => [key, template]));

/**
 * The Stores' keys an ingredient is held under: DFU's (an herb under each group it grows in), a hide's or an ore's.
 * Empty for an ingredient the Stores do not hold yet. @param {number} template
 */
export function mixKeysOf(template) {
  if (!mixIngredientOf(template)) return [];
  const own = GAME_KEYS.get(template);
  return own ? [own] : ingredientKeys(template);
}
/**
 * The tier an effect is first made at: the lower of the two commonest tiers among the ingredients the Stores keep that
 * carry it, since a mix needs two. Null for an effect no two of them share. @param {string} id
 */
export function mixEffectTier(id) {
  const tiers = MIX_INGREDIENTS.filter((i) => i.effects.includes(id) && mixKeysOf(i.template).length > 0)
    .map((i) => i.tier)
    .sort((a, b) => a - b);
  return tiers.length >= 2 ? tiers[1] : null;
}
/** The ingredient a Stores key holds, or null. @param {unknown} key */
export function mixTemplateOfKey(key) {
  if (typeof key !== 'string') return null;
  const template = keyTemplate(key) ?? GAME_TEMPLATES.get(key) ?? null;
  return template != null && mixIngredientOf(template) ? template : null;
}

/**
 * A mix's dice, `roll` answering [0, 1): each try comes out at `successPct`, each potion made is a Brewer's two at
 * `doublePct`, and each try keeps each ingredient at Frugal's `keepPct`. A try spends what it does not keep, made
 * or not. Answers the potions made, the tries failed and the units of each ingredient spent.
 * @param {{ tries: number, ingredients: number, successPct: number, doublePct?: number, keepPct?: number }} mix
 * @param {() => number} roll
 */
export function mixRolls({ tries, ingredients, successPct, doublePct = 0, keepPct = 0 }, roll) {
  const spent = new Array(ingredients).fill(0);
  let made = 0;
  let failed = 0;
  for (let t = 0; t < tries; t++) {
    if (roll() * 100 < successPct) made += doublePct > 0 && roll() * 100 < doublePct ? 2 : 1;
    else failed += 1;
    for (let i = 0; i < ingredients; i++) if (!(keepPct > 0 && roll() * 100 < keepPct)) spent[i] += 1;
  }
  return { made, failed, spent };
}

/**
 * A potion's worth in gold: Morrowind's factor x the Mortar's quality, never past twice what its ingredients were
 * worth. A potion of the counter's goods alone is worth what they cost.
 * @param {number} factor @param {number} mortar @param {number} spentWorth one of each ingredient's worth, in gold
 * @param {boolean} [counterOnly]
 */
export function mixValue(factor, mortar, spentWorth, counterOnly = false) {
  const worth = Number.isFinite(spentWorth) ? Math.max(0, Math.floor(spentWorth)) : 0;
  if (counterOnly) return worth;
  return Math.min(Math.floor(factor * mortar), 2 * worth);
}

/**
 * A potion's XP: 10 an effect and 5 a tier of its rarest ingredient. Past rank 40 a potion of tier-1 goods alone gives
 * a quarter, and so does one of the counter's goods alone at any rank. Each effect the mixer never made before
 * (`newEffects`) adds a discovery's XP (alchemyDiscoveryXp), but never on the counter's goods alone. A failed potion
 * gives nothing.
 * @param {{ effects: number, templates: readonly number[], rank: number, newEffects?: number }} potion
 */
export function mixXp({ effects, templates, rank, newEffects = 0 }) {
  const tiers = templates.map((t) => mixIngredientOf(t)?.tier ?? 1);
  const base = MIX_XP.perEffect * effects + MIX_XP.perTier * Math.max(1, ...tiers);
  const counterOnly = mixCounterOnly(templates);
  const quarter = counterOnly || (rank > MIX_XP.quarterPast && tiers.every((t) => t === 1));
  const xp = quarter ? Math.floor(base / 4) : base;
  return counterOnly ? xp : xp + Math.max(0, newEffects) * alchemyDiscoveryXp(rank);
}

/** The most a mix reaches: the strongest mixer and Grandmaster apparatus, in whichever setup gives the effect most. */
const GRANDMASTER = Math.max(...MIX_APPARATUS.map((t) => t.quality));
const MOST_SETUPS = /** @type {MixTools[]} */ ([
  { mortar: GRANDMASTER },
  { mortar: GRANDMASTER, retort: GRANDMASTER, alembic: GRANDMASTER },
  { mortar: GRANDMASTER, calcinator: GRANDMASTER },
  { mortar: GRANDMASTER, retort: GRANDMASTER, alembic: GRANDMASTER, calcinator: GRANDMASTER },
]);
const MOST_STRENGTH = mixStrength(MIX_FACTOR_MOST, GRANDMASTER, mixQualityPct(DISTILLER, MASTER_ALCHEMIST));
const MOST = new Map(
  MIX_EFFECTS.filter((e) => e.potion).map((e) => {
    const made = MOST_SETUPS.map((tools) => mixEffectAt(e.id, MOST_STRENGTH, tools));
    return [
      e.id,
      {
        magnitude: Math.max(0, ...made.map((x) => x?.magnitude ?? 0)),
        rounds: Math.max(0, ...made.map((x) => x?.rounds ?? 0)),
      },
    ];
  }),
);
/** The most magnitude and rounds a mix gives an effect, or null for one no mix makes. @param {string} id */
export const mixMostOf = (id) => MOST.get(id) ?? null;

/** A name the maker may give: 1 to 31 characters, no control character, no space at either end. @param {unknown} v */
export const mixNameOk = (v) =>
  typeof v === 'string' &&
  v.length >= 1 &&
  v.length <= MIX_NAME_MAX &&
  v.trim() === v &&
  !/[\u0000-\u001f\u007f]/.test(v);

/**
 * The word a potion's name is refused for, or null where it passes: the whole name as a player's name is read, then
 * word by word as a rank's or a ship's. The page asks it before a mix, and the service again. @param {string} name
 */
export function mixNameRefusal(name) {
  const named = checkName(name);
  if (!named.ok) return named.word || named.reason;
  return textCaught(name);
}

const whole = (/** @type {unknown} */ v, /** @type {number} */ least, /** @type {number} */ most) =>
  Number.isSafeInteger(v) && /** @type {number} */ (v) >= least && /** @type {number} */ (v) <= most;

/**
 * Whether `record` is a potion a mix could make: 1 to 8 effects, each a potion's effect once and in the table's order,
 * with a magnitude and rounds where its kind has them, never past the most a mix reaches, and a rank it is read from
 * only where one of MIX_SHOWN_FROM is above its floor; a name, if any, the maker's.
 * @param {unknown} record
 * @returns {record is MixRecord}
 */
export function mixRecordOk(record) {
  if (!record || typeof record !== 'object') return false;
  const { e, n } = /** @type {{ e?: unknown, n?: unknown }} */ (record);
  if (!Object.keys(record).every((k) => k === 'e' || k === 'n')) return false;
  if (n !== undefined && !mixNameOk(n)) return false;
  if (!Array.isArray(e) || e.length < 1 || e.length > MIX_EFFECTS_MOST) return false;
  let last = -1;
  for (const row of e) {
    if (!Array.isArray(row) || (row.length !== 3 && row.length !== 4)) return false;
    const [id, magnitude, rounds, from] = row;
    const effect = mixEffectById(id);
    const most = typeof id === 'string' ? MOST.get(id) : null;
    const at = typeof id === 'string' ? (ORDER.get(id) ?? -1) : -1;
    if (!effect || !most || at <= last) return false;
    last = at;
    const hasMagnitude = effect.lands === BOTH || effect.lands === INSTANT;
    const hasRounds = effect.lands === BOTH || effect.lands === DURATION;
    if (!whole(magnitude, hasMagnitude ? 1 : 0, hasMagnitude ? most.magnitude : 0)) return false;
    if (!whole(rounds, hasRounds ? 1 : 0, hasRounds ? most.rounds : 0)) return false;
    if (row.length === 4 && !(MIX_SHOWN_FROM.includes(from) && from > mixReadFloor(id))) return false;
  }
  return true;
}

/** A mixed potion's name: the maker's, else "Potion of" its first effect. @param {MixRecord} record */
export const mixNameOf = (record) =>
  mixNameOk(record.n)
    ? /** @type {string} */ (record.n)
    : `Potion of ${mixEffectById(record.e[0]?.[0])?.name ?? 'Nothing'}`;

/** DFU's bottle picture for each effect a recipe of its own lands first. */
const PICTURE = new Map(
  /** @type {any[]} */ (POTION_RECIPES)
    .filter((r) => r.textureRecord != null)
    .map((r) => /** @type {[string, number]} */ ([r.effect, r.textureRecord]))
    .reverse(),
);
/** A mixed potion's picture: DFU's own for its first effect, else DFU's default bottle. @param {MixRecord} record */
export const mixPictureOf = (record) =>
  PICTURE.get(mixEffectById(record.e[0]?.[0])?.key ?? '') ?? POTION_DEFAULT_TEXTURE_RECORD;

/** The settings every mixed effect shares: it always lands, and no part grows with the drinker's level. */
const FIXED = Object.freeze({
  durationMod: 0,
  durationPerLevel: 1,
  chanceBase: 100,
  chanceMod: 0,
  chancePerLevel: 1,
  magnitudeLevelBase: 0,
  magnitudeLevelHigh: 0,
  magnitudePerLevel: 1,
});

/**
 * A mixed potion as the effect engine drinks it, in systems/potions.js potionBundle's shape: each effect at its own
 * magnitude and rounds whatever the drinker's level. Null for a record no mix makes.
 * @param {unknown} record
 */
export function mixBundle(record) {
  if (!mixRecordOk(record)) return null;
  const entry = ([id, magnitude, rounds]) => {
    const key = /** @type {string} */ (mixEffectById(id)?.key);
    const slot = {
      ...FIXED,
      durationBase: Math.max(1, rounds),
      magnitudeBaseLow: Math.max(1, magnitude),
      magnitudeBaseHigh: Math.max(1, magnitude),
    };
    const pair = /^\d+,\d+$/.test(key) ? key.split(',').map(Number) : null;
    return pair ? { type: pair[0], subType: pair[1], ...slot } : { type: -1, subType: -1, key, ...slot };
  };
  return {
    name: mixNameOf(record),
    rangeType: 0,
    element: 4,
    bundleType: 'potion',
    effects: record.e.map(entry),
  };
}

/** DFU's twenty recipes' keys, which a mixed potion's key never is. */
const DFU_KEYS = new Set(/** @type {any[]} */ (POTION_RECIPES).map((r) => potionKeyFromCauldron(r.ingredients)));

/**
 * A mixed potion's key, its item's potionRecipeKey: a 31-bit hash of its effects and its name, so two potions stack
 * only where both match. Never 0, and never a key of DFU's recipes. @param {MixRecord} record
 */
export function mixKeyOf(record) {
  let hash = 0x811c9dc5;
  for (const byte of new TextEncoder().encode(JSON.stringify([record.e, record.n ?? null])))
    hash = Math.imul(hash ^ byte, 0x01000193);
  let key = hash & 0x7fffffff;
  while (key === 0 || DFU_KEYS.has(key)) key = (key + 1) & 0x7fffffff;
  return key;
}

/**
 * A mix's potions as a made word names them: `['mix', rows, name, count, worth]`, each row its effect's place in the
 * table, magnitude and rounds, so eight effects and a name fit the word. Where a row has its own read rank, a sixth
 * number packs them: one base-4 digit a row, its rank's place in MIX_SHOWN_FROM, 0 for the floor.
 * @param {MixRecord} record
 * @param {number} count @param {number} worth
 */
export function mixGoodOf(record, count, worth) {
  const read = record.e.reduce((sum, row, i) => sum + (row[3] === undefined ? 0 : MIX_SHOWN_FROM.indexOf(row[3]) * 4 ** i), 0);
  const good = ['mix', record.e.map(([id, magnitude, rounds]) => [ORDER.get(id), magnitude, rounds]), record.n ?? null, count, worth];
  return read > 0 ? [...good, read] : good;
}

/** The record a mix's good names, or null where it is none a mix could make. @param {unknown} g */
export function mixRecordOfGood(g) {
  if (!Array.isArray(g) || (g.length !== 5 && g.length !== 6) || g[0] !== 'mix' || !Array.isArray(g[1])) return null;
  const read = g.length === 6 ? g[5] : 0;
  if (g.length === 6 && !(Number.isSafeInteger(read) && read > 0 && read < 4 ** g[1].length)) return null;
  const e = g[1].map((row, i) => {
    if (!Array.isArray(row) || row.length !== 3 || !Number.isSafeInteger(row[0])) return null;
    const at = Math.floor(read / 4 ** i) % 4;
    return at > 0 ? [MIX_EFFECTS[row[0]]?.id, row[1], row[2], MIX_SHOWN_FROM[at]] : [MIX_EFFECTS[row[0]]?.id, row[1], row[2]];
  });
  const record = g[2] === null ? { e } : { e, n: g[2] };
  return mixRecordOk(record) ? record : null;
}

/** Whether `g` is a good a mix makes: a record a mix could make, 1 to MIX_MADE_MOST potions and a worth. @param {unknown} g */
export const mixGoodOk = (g) =>
  mixRecordOfGood(g) !== null &&
  whole(/** @type {unknown[]} */ (g)[3], 1, MIX_MADE_MOST) &&
  whole(/** @type {unknown[]} */ (g)[4], 0, MIX_WORTH_MOST);
