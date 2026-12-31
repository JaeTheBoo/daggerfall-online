// @ts-check
// The seventy-six special gems: what an Unknown Gem is refined into, and all a socket takes beside an imprint gem. Each
// is one of a kind, with the account service's record behind it (gem_records). Fifty-eight have an effect of their own
// (src/systems/specialGems/), eighteen put a technique on a weapon. The service picks one by this table, the judge and
// the item law check a piece by it, and the bench shows its odds. Pure, and a leaf.
import { UNKNOWN_GEM_TYPES } from './gemVeins.js';
import { pickByWeight } from './commonDraws.js';
import { GEM_PICTURE_ARCHIVE, specialGemPictureRecord } from '../systems/loot/gemPicture.js';

/** The rarities, most common first. */
export const SPECIAL_GEM_RARITIES = Object.freeze(['common', 'uncommon', 'rare', 'veryRare']);
/** @typedef {'common'|'uncommon'|'rare'|'veryRare'} SpecialGemRarity */
/** What each rarity's gems share of one refining, in per cent. */
const RARITY_SHARES = Object.freeze({ common: 55, uncommon: 28, rare: 13, veryRare: 4 });
/** The weapon type's own shares: it has the most gems, so its rarer ones would else each be likelier than a commoner. */
const WEAPON_SHARES = Object.freeze({ common: 40, uncommon: 32, rare: 24, veryRare: 4 });
/** A type's shares by rarity. @param {string} type */
export const rarityShares = (type) => (type === 'weapon' ? WEAPON_SHARES : RARITY_SHARES);

/** @typedef {readonly [id: string, name: string, effect: string]} GemRow a gem's id, its stone's name, and its effect or technique */
/** Every gem by its type and its rarity. A gem's item number is its place here, so a new one goes last of all.
 *  @type {Readonly<Record<string, Readonly<Record<SpecialGemRarity, readonly GemRow[]>>>>} */
const GEMS = Object.freeze({
  weapon: {
    common: [
      ['blue-topaz', 'Blue Topaz', 'frostbite'],
      ['heliodor', 'Heliodor', 'dazzle'],
      ['moss-agate', 'Moss Agate', 'graspingVines'],
    ],
    uncommon: [
      ['tourmaline', 'Tourmaline', 'stormArc'],
      ['tektite', 'Tektite', 'skystone'],
      ['carnelian', 'Carnelian', 'carryThrough'],
      ['pyrope', 'Pyrope', 'firebrand'],
      ['cryolite', 'Cryolite', 'frostbrand'],
      ['fulgurite', 'Fulgurite', 'stormbrand'],
      ['adamite', 'Adamite', 'venombrand'],
      ['charoite', 'Charoite', 'spellbrand'],
    ],
    rare: [
      ['fire-opal', 'Fire Opal', 'emberBurst'],
      ['labradorite', 'Labradorite', 'seekingWisps'],
      ['bloodstone', 'Bloodstone', 'phantomBlades'],
      ['zircon', 'Zircon', 'mindOfFire'],
      ['aquamarine', 'Aquamarine', 'mindOfFrost'],
      ['lapis-lazuli', 'Lapis Lazuli', 'mindOfStorms'],
      ['dioptase', 'Dioptase', 'mindOfVenom'],
      ['amethyst', 'Amethyst', 'mindOfMagic'],
      ['kunzite', 'Kunzite', 'risingTempo'],
    ],
    veryRare: [
      ['celestite', 'Celestite', 'hailstorm'],
      ['black-opal', 'Black Opal', 'maelstrom'],
    ],
  },
  technique: {
    common: [
      ['hawks-eye', "Hawk's Eye", 'pierce'],
      ['kyanite', 'Kyanite', 'lunge'],
      ['fluorite', 'Fluorite', 'cleave'],
      ['thunderegg', 'Thunderegg', 'slam'],
    ],
    uncommon: [
      ['blue-lace-agate', 'Blue Lace Agate', 'whirlwind'],
      ['howlite', 'Howlite', 'crush'],
      ['hematite', 'Hematite', 'haymaker'],
      ['plume-agate', 'Plume Agate', 'kick'],
    ],
    rare: [
      ['smoky-quartz', 'Smoky Quartz', 'shadowstep'],
      ['almandine', 'Almandine', 'execute'],
      ['pietersite', 'Pietersite', 'tornado'],
      ['dragons-blood-jasper', "Dragon's Blood Jasper", 'dragonBreath'],
      ['sphalerite', 'Sphalerite', 'fireTornado'],
    ],
    veryRare: [
      ['leopardskin-jasper', 'Leopardskin Jasper', 'leap'],
      ['rutilated-quartz', 'Rutilated Quartz', 'volley'],
      ['peridot', 'Peridot', 'basaltWave'],
      ['red-coral', 'Red Coral', 'stoneGaze'],
      ['cloud-agate', 'Cloud Agate', 'smokescreen'],
    ],
  },
  armour: {
    common: [
      ['tigers-eye', "Tiger's Eye", 'aftershock'],
      ['desert-rose', 'Desert Rose', 'dustVeil'],
      ['aventurine', 'Aventurine', 'luckyBreak'],
      ['hemimorphite', 'Hemimorphite', 'staticCharge'],
      ['sardonyx', 'Sardonyx', 'ringingShield'],
    ],
    uncommon: [
      ['snowflake-obsidian', 'Snowflake Obsidian', 'frostNova'],
      ['larimar', 'Larimar', 'breakwater'],
      ['serpentine', 'Serpentine', 'clearBlood'],
      ['blue-chalcedony', 'Blue Chalcedony', 'skyStep'],
      ['mahogany-obsidian', 'Mahogany Obsidian', 'shatterward'],
    ],
    rare: [
      ['fire-agate', 'Fire Agate', 'fireTrail'],
      ['iceland-spar', 'Iceland Spar', 'afterimage'],
      ['ocean-jasper', 'Ocean Jasper', 'circlingStones'],
      ['chiastolite', 'Chiastolite', 'slippedMoment'],
      ['sodalite', 'Sodalite', 'arcaneSkin'],
    ],
    veryRare: [
      ['phantom-quartz', 'Phantom Quartz', 'decoy'],
      ['pyrite', 'Pyrite', 'reflect'],
      ['titanite', 'Titanite', 'giantForm'],
    ],
  },
  accessory: {
    common: [
      ['selenite', 'Selenite', 'soulLantern'],
      ['rhodonite', 'Rhodonite', 'sharedDraught'],
      ['iolite', 'Iolite', 'wayfinder'],
      ['staurolite', 'Staurolite', 'bodyguard'],
      ['apatite', 'Apatite', 'lastReserve'],
      ['pyrrhotite', 'Pyrrhotite', 'coinDraw'],
    ],
    uncommon: [
      ['hydrophane-opal', 'Hydrophane Opal', 'overflow'],
      ['alexandrite', 'Alexandrite', 'twinArts'],
      ['angelite', 'Angelite', 'healingLight'],
      ['benitoite', 'Benitoite', 'splitBolt'],
      ['ammolite', 'Ammolite', 'lingeringGround'],
      ['cats-eye', "Cat's Eye", 'pounce'],
    ],
    rare: [
      ['sunstone', 'Sunstone', 'guardianFlame'],
      ['orpiment', 'Orpiment', 'contagion'],
      ['star-garnet', 'Star Garnet', 'constellation'],
      ['adularia', 'Adularia', 'twoMoons'],
    ],
    veryRare: [
      ['ametrine', 'Ametrine', 'sharedFate'],
      ['jet', 'Jet', 'restlessDead'],
    ],
  },
});

/** The first of the seventy-six item templates, after the profession scrolls' (scrollLaw.js). */
export const SPECIAL_GEM_TEMPLATE_BASE = 2110;
/** The one armour gem that fits a shield and nothing else. */
const SHIELD_GEM = 'sardonyx';

/**
 * One special gem: its id, its stone's name, its type, its rarity, its effect's key (a technique's id for the technique
 * type), its item's template, and its chance in per cent from an Unknown Gem of its type.
 * @typedef {Readonly<{ id: string, name: string, type: string, rarity: SpecialGemRarity, effect: string, isForShield: boolean,
 *   templateIndex: number, chance: number }>} SpecialGem
 */
/** Every gem, by type and then by rarity. @type {readonly SpecialGem[]} */
export const SPECIAL_GEMS = Object.freeze(
  UNKNOWN_GEM_TYPES.flatMap((type) =>
    SPECIAL_GEM_RARITIES.flatMap((name) => {
      const rarity = /** @type {SpecialGemRarity} */ (name);
      const rows = GEMS[type][rarity];
      return rows.map(([id, stone, effect]) => ({
        id,
        name: stone,
        type,
        rarity,
        effect,
        isForShield: id === SHIELD_GEM,
        chance: rarityShares(type)[rarity] / rows.length,
      }));
    }),
  ).map((gem, at) => Object.freeze({ ...gem, templateIndex: SPECIAL_GEM_TEMPLATE_BASE + at })),
);
const BY_ID = new Map(SPECIAL_GEMS.map((gem) => [gem.id, gem]));

/** A gem by its id, or null. @param {unknown} id @returns {SpecialGem | null} */
export const specialGemById = (id) => (typeof id === 'string' ? (BY_ID.get(id) ?? null) : null);
/** The gem an item is, or null for any other item. @param {any} item @returns {SpecialGem | null} */
export const specialGemOf = (item) => SPECIAL_GEMS[item?.templateIndex - SPECIAL_GEM_TEMPLATE_BASE] ?? null;
/** The gems of a type, most common first. @param {string} type */
export const specialGemsOfType = (type) => SPECIAL_GEMS.filter((gem) => gem.type === type);

/** The gem that a roll `unit` (in [0, 1)) makes of an Unknown Gem of `type`. No rank and no luck changes it.
 *  @param {string} type @param {number} unit @returns {SpecialGem} */
export const specialGemAt = (type, unit) =>
  pickByWeight(
    specialGemsOfType(type).map((gem) => ({ gem, weight: gem.chance })),
    unit,
  ).gem;

/** The seventy-six rows: no weight, no price, no stack, and too rare for a shelf or a chest to roll. */
export const SPECIAL_GEM_ROWS = Object.freeze(
  SPECIAL_GEMS.map(({ templateIndex, name }, at) =>
    Object.freeze({
      index: templateIndex,
      name,
      baseWeight: 0,
      hitPoints: 1,
      basePrice: 0,
      enchantmentPoints: 0,
      rarity: 20,
      isIngredient: false,
      stackable: false,
      worldTextureArchive: GEM_PICTURE_ARCHIVE,
      worldTextureRecord: specialGemPictureRecord(at),
    }),
  ),
);

// ── What refining asks ───────────────────────────────────────────────

/** The rank that opens an Unknown Gem and trades gems in. */
export const REFINE_RANK = 25;
/** What opening one pays, however it is opened. */
export const REFINE_XP = 100;
/** The Arcane Essence that opening one uses, and that a clean opening gives back. */
export const REFINE_ESSENCE = 50;
/** The Stores' key of Arcane Essence, spelled here so this law stays a leaf (professionLaw.js ARCANE_ESSENCE). */
export const REFINE_ESSENCE_KEY = 'essence:arcane';
/** What opening one uses from the Stores beside the gem itself. */
export const REFINE_GOODS = Object.freeze([
  Object.freeze({ key: 'metal:gold', n: 2 }),
  Object.freeze({ key: REFINE_ESSENCE_KEY, n: REFINE_ESSENCE }),
]);
/** How many unwanted special gems make one Unknown Gem. */
export const GEMS_FOR_ONE = 3;
