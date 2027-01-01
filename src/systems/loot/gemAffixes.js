// @ts-check
// What each of the eight gems can put on a crafted piece. A gem keeps its theme on every kind of gear, and gives only the
// affixes that gear can hold: a list of Common ones, and a list of Prized ones that good gems find more often. Here too
// are the strengths a gem's affix comes in, and the eight trade-offs of the chaos roll. A leaf over the enchantment and
// skill tables: the loot ladder reads it, and the craft's law (src/net/gemCraftLaw.js) rolls from it.
import { ENCHANTMENT_TYPES } from '../../formats/magicDef.js';
import { SKILLS } from '../skills.js';
import { weaponSkillUsed } from '../../characters/weapons.js';
import { GEM_IDS } from './gemGrades.js';
import { pieceSpellCost } from '../../combat/armourSpellCost.js';
import { techniqueFamily } from '../../combat/technique/techniqueRoster.js';
import { isBow, isFootwear, isHandwear, isShieldPiece } from './affixShape.js';
import { lineShare } from './damageAffixes.js';
import { isNewerKind } from './newerAffixes.js';
import { SWORN_ELEMENTS } from './supportAffixes.js';
import { TOOL_GOOD_RANGES, TOOL_KINDS } from './toolAffixes.js';
import { GATHERING_TOOL, isGatheringTool } from '../../characters/gatheringSlots.js';
import { UNKNOWN_GEM_TYPES } from '../../net/gemVeins.js';

/** @typedef {'minor'|'good'|'strong'|'prized'|'twisted'} Strength */
/** The strengths of a gem's affix, weakest first. `prized` is an affix of the Prized list, `twisted` a trade-off. */
export const STRENGTHS = Object.freeze(/** @type {Strength[]} */ (['minor', 'good', 'strong', 'prized', 'twisted']));
/** @param {unknown} strength */
export const isStrength = (strength) => STRENGTHS.includes(/** @type {any} */ (strength));

/**
 * The values an affix can have at a strength. Minor is the Magic range, Good and Strong are the two halves of the Rare
 * range, and a Prized affix has the whole Rare range, so no gem passes the ladder's own top. A tool's kind whose Rare
 * range is one number has a Good one of its own.
 * @param {string} id the affix's kind @param {{ magic: number[], rare: number[] }} ranges its ranges on the ladder @param {Strength} strength
 * @returns {[number, number]}
 */
export function strengthRange(id, ranges, strength) {
  if (strength === 'good' && TOOL_GOOD_RANGES[id]) return [...TOOL_GOOD_RANGES[id]];
  const [low, high] = strength === 'minor' ? ranges.magic : ranges.rare;
  const middle = Math.floor((low + high) / 2);
  if (strength === 'good') return [low, middle];
  if (strength === 'strong') return [Math.min(middle + 1, high), high];
  return [low, high];
}

/** The strength one step up, for a Masterwork's weakest affix. A Strong one is already the best a Common list gives. */
export const STRONGER = Object.freeze({ minor: 'good', good: 'strong' });

/** The chaos results that stay with a piece: fewer points, a drawback, more points and no limit on its enchantments, or an
 *  open socket. A cursed piece keeps its mark when a temple lifts the drawback, so the two can be told apart. */
export const CHAOS_MARKS = Object.freeze(['cracked', 'cursed', 'overcharged', 'setting']);
/** The enchantment points each Overcharged mark adds to a piece, whatever it is made of: three of the item maker's Enhances
 *  Skill. A share of the piece's own points would be worth nothing on armour, which has few. */
export const OVERCHARGED_POINTS = 2700;

// ── The rows of the lists ────────────────────────────────────────────

/**
 * One row of a gem's list: an affix kind of the ladder, its param where the kind has one, how likely it is beside the
 * others, and whether it counts as the piece's one spell affix.
 * @typedef {{ id: string, param?: string|number, weight: number, spell?: boolean }} GemRow
 */
/** The affix a weapon or a piece of armour wants most is twice as likely as the others in its list. */
const MAIN_WEIGHT = 2;
/** The five groups share the odds of two affixes, so standing does not fill Turquoise's list. */
const STANDING_WEIGHT = 0.4;
/** A sworn Revenant's three elements share the odds of one affix. */
const SWORN_ELEMENT_WEIGHT = 1 / SWORN_ELEMENTS.length;

/** @returns {Readonly<GemRow>} */
const row = (id, param = undefined, extra = {}) =>
  Object.freeze({ id, ...(param === undefined ? {} : { param }), weight: 1, ...extra });
/** An attribute's two rows: its points, and the share of it that is half as likely. */
const attribute = (name) => [row('stat', name), row('statPct', name, { weight: lineShare('statPct') })];
const element = (name) => row('elementPower', name);
const skill = (index) => row('skill', index);
const resistance = (element) => row('resist', element);
const spell = (id) => row(id, undefined, { spell: true });
const standing = (group) => row('standing', group, { weight: STANDING_WEIGHT });

/** An enchantment of Daggerfall's own as an affix's param: its type's name and its param, `CastWhenStrikes:7`. */
export const gemEnchantmentKey = (type, param) =>
  `${Object.keys(ENCHANTMENT_TYPES).find((name) => ENCHANTMENT_TYPES[name] === type) ?? ''}:${param}`;
/** The enchantment an affix's param names, as the pack's rows hold one; null for a param that names none. @param {unknown} key */
export function enchantmentOfKey(key) {
  if (typeof key !== 'string') return null;
  const [name, param] = key.split(':');
  const type = Object.hasOwn(ENCHANTMENT_TYPES, name) ? ENCHANTMENT_TYPES[name] : null;
  return type === null || !/^-?\d+$/.test(param ?? '') ? null : { type, param: Number(param) };
}
const T = ENCHANTMENT_TYPES;
const enchantment = (type, param) => row('enchantment', gemEnchantmentKey(type, param));

const WEAPON_SKILLS = [
  SKILLS.ShortBlade,
  SKILLS.LongBlade,
  SKILLS.Axe,
  SKILLS.BluntWeapon,
  SKILLS.Archery,
  SKILLS.HandToHand,
];
const SPELL_SKILLS = [SKILLS.Destruction, SKILLS.Illusion, SKILLS.Alteration];
const FOCUS_SKILLS = [SKILLS.Restoration, SKILLS.Mysticism, SKILLS.Thaumaturgy];
const STREET_SKILLS = [SKILLS.Etiquette, SKILLS.Streetwise, SKILLS.Mercantile];
const SHADOW_SKILLS = [SKILLS.Running, SKILLS.Stealth, SKILLS.Lockpicking, SKILLS.Pickpocket, SKILLS.Backstabbing];
const STANDING_WITH = ['commoners', 'merchants', 'scholars', 'nobility', 'underworld'];

const LIFE = [...[SKILLS.Medical, SKILLS.Swimming].map(skill)];
const MIGHT = [...[SKILLS.Climbing, SKILLS.Jumping].map(skill)];
const criticalStrike = skill(SKILLS.CriticalStrike);
const repairsObjects = enchantment(T.RepairsObjects, -1);

/** @typedef {{ common: readonly GemRow[], prized: readonly GemRow[] }} GemList */
/** @param {Record<string, [readonly GemRow[], (readonly GemRow[])?]>} rows @returns {Readonly<Record<string, GemList>>} */
const lists = (rows) =>
  Object.freeze(
    Object.fromEntries(
      GEM_IDS.map((gem) => [
        gem,
        Object.freeze({ common: Object.freeze([...rows[gem][0]]), prized: Object.freeze([...(rows[gem][1] ?? [])]) }),
      ]),
    ),
  );

// ── The lists, one set for each kind of gear ─────────────────────────

/** What the gems' Prized lists hold besides on a bow. */
const BOW_PRIZED = Object.freeze({
  ruby: [row('blastArrows')],
  emerald: [row('poisonArrows')],
  amber: [row('thriftyQuiver')],
});

/** A weapon's lists: its Ruby holds the skill that swings it. @param {number} ownSkill */
const weaponLists = (ownSkill) =>
  lists({
    ruby: [
      [row('damage', undefined, { weight: MAIN_WEIGHT }), skill(ownSkill), ...attribute('strength')],
      [
        row('elemental', 'fire'),
        row('flurry'),
        row('venomStrike'),
        row('ruthless'),
        criticalStrike,
        enchantment(T.CastWhenStrikes, 7),
      ],
    ],
    sapphire: [
      [...attribute('intelligence'), ...SPELL_SKILLS.map(skill)],
      [
        row('elemental', 'frost'),
        spell('potency'),
        enchantment(T.CastWhenStrikes, 16),
        enchantment(T.CastWhenStrikes, 53),
      ],
    ],
    emerald: [
      [...attribute('endurance'), ...LIFE],
      [row('leech'), enchantment(T.CastWhenStrikes, 52)],
    ],
    diamond: [
      [...attribute('endurance'), skill(SKILLS.Dodging)],
      [row('elemental', 'shock'), repairsObjects],
    ],
    jade: [
      [...attribute('willpower'), ...FOCUS_SKILLS.map(skill)],
      [
        spell('castSpeed'),
        row('slayer', 'undead'),
        row('slayer', 'daedra'),
        enchantment(T.PotentVs, 0),
        enchantment(T.PotentVs, 1),
      ],
    ],
    turquoise: [
      [...attribute('personality'), ...attribute('agility'), ...STREET_SKILLS.map(skill)],
      [row('slayer', 'humanoid'), row('slayer', 'animal'), enchantment(T.PotentVs, 2), enchantment(T.PotentVs, 3)],
    ],
    malachite: [
      [...attribute('strength'), ...attribute('endurance'), ...MIGHT],
      [row('wearying'), row('brawn'), row('swiftTechnique')],
    ],
    amber: [
      [...attribute('luck'), ...attribute('speed'), ...SHADOW_SKILLS.map(skill)],
      [row('weakening'), row('openWound'), enchantment(T.CastWhenStrikes, 33)],
    ],
  });

/** The Common lists of the body: an accessory's, and armour's, which adds the armour itself to Diamond. */
const BODY_COMMONS = Object.freeze({
  ruby: [resistance('fire'), ...WEAPON_SKILLS.map(skill)],
  sapphire: [resistance('frost'), ...attribute('intelligence'), ...SPELL_SKILLS.map(skill)],
  emerald: [resistance('poison'), ...LIFE],
  diamond: [resistance('magic'), resistance('shock'), skill(SKILLS.Dodging)],
  jade: [...attribute('willpower'), ...FOCUS_SKILLS.map(skill)],
  turquoise: [...attribute('personality'), ...attribute('agility'), ...STREET_SKILLS.map(skill)],
  malachite: [...attribute('strength'), ...attribute('endurance'), ...MIGHT],
  amber: [...attribute('luck'), ...attribute('speed'), ...SHADOW_SKILLS.map(skill)],
});

const ACCESSORY_LISTS = lists({
  ruby: [
    BODY_COMMONS.ruby,
    [row('ruthless'), row('outnumbered'), element('fire'), criticalStrike, enchantment(T.ImprovesTalents, 2)],
  ],
  sapphire: [
    BODY_COMMONS.sapphire,
    [
      spell('potency'),
      row('deepReserve'),
      element('frost'),
      enchantment(T.ExtraSpellPts, 8),
      enchantment(T.ExtraSpellPts, 7),
    ],
  ],
  emerald: [
    BODY_COMMONS.emerald,
    [spell('wellspring'), row('vigour'), row('recovery'), row('healingHands'), row('apothecary'), element('poison')],
  ],
  diamond: [
    BODY_COMMONS.diamond,
    [
      row('holdFast'),
      element('shock'),
      element('magic'),
      enchantment(T.AbsorbsSpells, -1),
      enchantment(T.CastWhenHeld, 39),
    ],
  ],
  jade: [BODY_COMMONS.jade, [spell('focus'), spell('castSpeed'), row('lasting')]],
  turquoise: [
    [...BODY_COMMONS.turquoise, row('tongues')],
    [
      row('swornMight'),
      ...SWORN_ELEMENTS.map((element) => row('swornElement', element, { weight: SWORN_ELEMENT_WEIGHT })),
      row('swornBond'),
      enchantment(T.GoodRepWith, 1),
      enchantment(T.CastWhenHeld, 49),
    ],
  ],
  malachite: [BODY_COMMONS.malachite, [row('weight'), row('swiftTechnique')]],
  amber: [
    BODY_COMMONS.amber,
    [
      row('magicFind'),
      enchantment(T.CastWhenHeld, 44),
      enchantment(T.CastWhenHeld, 45),
      enchantment(T.ImprovesTalents, 0),
    ],
  ],
});

const ARMOUR_LISTS = lists({
  ruby: [BODY_COMMONS.ruby, [row('thorns'), criticalStrike]],
  sapphire: [
    BODY_COMMONS.sapphire,
    [enchantment(T.CastWhenHeld, 37), enchantment(T.CastWhenHeld, 41), enchantment(T.CastWhenHeld, 42)],
  ],
  emerald: [BODY_COMMONS.emerald, [row('vigour'), enchantment(T.RegensHealth, 2), enchantment(T.RegensHealth, 1)]],
  diamond: [
    [row('armor', undefined, { weight: MAIN_WEIGHT }), ...BODY_COMMONS.diamond],
    [row('bracing'), row('spellguard'), row('tempered'), row('ward')],
  ],
  jade: [BODY_COMMONS.jade],
  turquoise: [BODY_COMMONS.turquoise, [row('evasive')]],
  malachite: [BODY_COMMONS.malachite, [row('weight'), enchantment(T.ImprovesTalents, 1)]],
  amber: [BODY_COMMONS.amber, [repairsObjects]],
});

const CLOTHING_LISTS = lists({
  ruby: [[row('warmth'), ...WEAPON_SKILLS.map(skill)], [criticalStrike]],
  sapphire: [[row('dry'), ...SPELL_SKILLS.map(skill)], [row('deepReserve')]],
  emerald: [[row('warmth'), ...LIFE], [row('apothecary')]],
  diamond: [[row('warmth'), row('dry'), skill(SKILLS.Dodging)]],
  jade: [FOCUS_SKILLS.map(skill)],
  turquoise: [
    [...attribute('personality'), ...STREET_SKILLS.map(skill), ...STANDING_WITH.map(standing)],
    STANDING_WITH.map((_, group) => enchantment(T.GoodRepWith, group)),
  ],
  malachite: [[row('dry'), ...MIGHT], [enchantment(T.ImprovesTalents, 1)]],
  amber: [SHADOW_SKILLS.map(skill), [row('magicFind'), row('gatherer'), enchantment(T.ImprovesTalents, 0)]],
});

/** A Pick-Axe's four type finds share the odds of one affix. */
const TYPE_FIND_WEIGHT = 1 / UNKNOWN_GEM_TYPES.length;
/** What an Emerald gives each tool but the Pick-Axe: more from the same work. @type {Readonly<Record<number, string>>} */
const TOOL_EMERALD = Object.freeze({
  [GATHERING_TOOL.WoodAxe]: 'regrowth',
  [GATHERING_TOOL.Sickle]: 'regrowth',
  [GATHERING_TOOL.Basket]: 'regrowth',
  [GATHERING_TOOL.FishingNet]: 'shoal',
  [GATHERING_TOOL.SkinningKnife]: 'butchersCut',
});
/** A gathering tool's lists: Common ones alone, for no gem has a Prized affix for a tool. @param {number} template */
function toolLists(template) {
  /** @type {Record<string, [readonly GemRow[]]>} */
  const every = { ruby: [[row('quickWork')]], jade: [[row('steadyHand')]], turquoise: [[row('toolGatherer')]] };
  if (template === GATHERING_TOOL.PickAxe)
    return lists({
      ...every,
      sapphire: [[row('keenEye')]],
      emerald: [[row('gemYield')]],
      diamond: [[row('longWear'), row('gemQuality')]],
      malachite: [[row('oreYield'), row('deepVeins')]],
      amber: [
        [
          row('toolSpawns'),
          row('unknownGemFind'),
          ...UNKNOWN_GEM_TYPES.map((type) => row('gemTypeFind', type, { weight: TYPE_FIND_WEIGHT })),
        ],
      ],
    });
  return lists({
    ...every,
    sapphire: [[row(template === GATHERING_TOOL.SkinningKnife ? 'toolFinds' : 'keenEye')]],
    emerald: [[row(TOOL_EMERALD[template])]],
    diamond: [[row('longWear')]],
    malachite: [[row('toolYield')]],
    amber: [[row('toolFinds'), row('toolSpawns')]],
  });
}

/** @typedef {Readonly<Record<string, GemList>>} GemLists */

/** Lists with more Prized rows. @param {GemLists} base @param {Record<string, readonly GemRow[]>} more @returns {GemLists} */
const withPrized = (base, more) =>
  Object.freeze({
    ...base,
    ...Object.fromEntries(
      Object.entries(more).map(([gem, rows]) => [
        gem,
        Object.freeze({ ...base[gem], prized: Object.freeze([...rows, ...base[gem].prized]) }),
      ]),
    ),
  });

const FOOTWEAR_PRIZED = Object.freeze({ malachite: [row('springstep')], amber: [row('longStride')] });
/** What the gems' Prized lists hold besides on some armour: the pieces that add spell cost, shields, and what is worn on
 *  the feet or the hands. */
const ARMOUR_PRIZED = Object.freeze([
  { fits: (/** @type {any} */ item) => pieceSpellCost(item) > 0, prized: { jade: [row('unburdened')] } },
  { fits: isShieldPiece, prized: { diamond: [row('guarding'), row('shieldCounter')] } },
  { fits: isFootwear, prized: FOOTWEAR_PRIZED },
  { fits: isHandwear, prized: { ruby: [row('flurry')] } },
  {
    fits: (/** @type {any} */ item) => techniqueFamily(item) !== null,
    prized: { malachite: [row('swiftTechnique')] },
  },
]);
const SHOES_LISTS = withPrized(CLOTHING_LISTS, FOOTWEAR_PRIZED);

/** The lists made so far, by the word of what they are for. @type {Map<string, GemLists>} */
const madeLists = new Map();
/** The lists of `key`, made the first time a piece asks. @param {string} key @param {() => GemLists} make */
function listsOnce(key, make) {
  const made = madeLists.get(key) ?? make();
  madeLists.set(key, made);
  return made;
}

/** A piece of armour's lists. @param {any} item @returns {GemLists} */
function armourListsFor(item) {
  const extras = ARMOUR_PRIZED.filter((extra) => extra.fits(item));
  const key = `armour:${ARMOUR_PRIZED.map((extra) => Number(extras.includes(extra))).join('')}`;
  return listsOnce(key, () => extras.reduce((lists, extra) => withPrized(lists, extra.prized), ARMOUR_LISTS));
}

/** A weapon's lists, or null for one that no skill swings. @param {any} item @returns {GemLists | null} */
function weaponListsFor(item) {
  const ownSkill = weaponSkillUsed(/** @type {number} */ (item.templateIndex));
  if (!WEAPON_SKILLS.includes(ownSkill)) return null;
  const bow = isBow(item);
  return listsOnce(`weapon:${ownSkill}:${bow}`, () =>
    bow ? withPrized(weaponLists(ownSkill), BOW_PRIZED) : weaponLists(ownSkill),
  );
}

/**
 * The eight gems' lists for a piece, by its group, its template and, for armour, its material; null for a thing no gem
 * goes in. These are all the affixes such a piece may hold; what a new one rolls from now is openGemLists.
 * @param {{ group?: string, templateIndex?: number, material?: number }|null|undefined} item
 * @returns {Readonly<Record<string, GemList>>|null}
 */
export function gemListsFor(item) {
  if (item?.group === 'Armor') return armourListsFor(item);
  if (item?.group === 'Jewellery') return ACCESSORY_LISTS;
  if (item?.group === 'MensClothing' || item?.group === 'WomensClothing')
    return isFootwear(item) ? SHOES_LISTS : CLOTHING_LISTS;
  if (isGatheringTool(item)) {
    const template = Number(item.templateIndex);
    return listsOnce(`tool:${template}`, () => toolLists(template));
  }
  return item?.group === 'Weapons' ? weaponListsFor(item) : null;
}

/** Each piece's lists without the newer affixes, made the first time they are asked for. @type {WeakMap<GemLists, GemLists>} */
const olderLists = new WeakMap();
/** @param {readonly GemRow[]} rows */
const olderRows = (rows) => Object.freeze(rows.filter((entry) => !isNewerKind(entry.id)));

/**
 * The lists a piece rolls from: gemListsFor's, without the newer affixes where their switch is off
 * (src/net/newAffixSwitch.js).
 * @param {any} item @param {boolean} newAffixes @returns {GemLists|null}
 */
export function openGemLists(item, newAffixes) {
  const lists = gemListsFor(item);
  if (!lists || newAffixes) return lists;
  if (!olderLists.has(lists)) {
    const older = Object.entries(lists).map(([gem, { common, prized }]) => [
      gem,
      Object.freeze({ common: olderRows(common), prized: olderRows(prized) }),
    ]);
    olderLists.set(lists, Object.freeze(Object.fromEntries(older)));
  }
  return olderLists.get(lists) ?? null;
}

/** An affix as one word: its kind, or `kind:param`. Two affixes of one word are the same affix. @param {{ id: string, param?: string|number }} affix */
export const gemAffixKey = (affix) => (affix.param === undefined ? affix.id : `${affix.id}:${affix.param}`);
/** What an affix takes up on a piece: itself, or its whole kind where a piece holds one of the kind (a Pick-Axe's four
 *  type finds). A piece never holds two that answer alike. @param {{ id: string, param?: string|number }} affix */
export const gemPlaceKey = (affix) =>
  Object.hasOwn(TOOL_KINDS, affix.id) && 'single' in TOOL_KINDS[/** @type {keyof typeof TOOL_KINDS} */ (affix.id)]
    ? affix.id
    : gemAffixKey(affix);

/** Every enchantment a gem can give, as the ladder's `enchantment` kind names it. */
export const GEM_ENCHANTMENT_KEYS = Object.freeze([
  ...new Set(
    [ACCESSORY_LISTS, ARMOUR_LISTS, CLOTHING_LISTS, weaponLists(SKILLS.LongBlade)]
      .flatMap((set) => Object.values(set).flatMap((list) => list.prized))
      .filter((entry) => entry.id === 'enchantment')
      .map((entry) => String(entry.param)),
  ),
]);

/** The affixes that share a piece's one place for a spell affix. */
const SPELL_KEYS = Object.freeze(['focus', 'castSpeed', 'potency', 'wellspring', 'tradeoff:overchannel']);
/** Whether an affix is a spell affix, of which a crafted piece holds one. @param {{ id: string, param?: string|number }} affix */
export const isSpellAffix = (affix) => SPELL_KEYS.includes(gemAffixKey(affix));
