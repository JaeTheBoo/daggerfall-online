// The item law (client-rs/crates/dfo-items law) against the JS: the law's tables as data (law.json), and the law's
// answers on a few thousand items - every honest producer the tree can run headless (the loot doors' mints and tiers, the
// Aetheric and Gilded records, the item maker's rows, a soul's set, a crafted jewel, the misc marks), and each one forged
// a field at a time. For each: itemFindings, the receiver's findings, validLootList([item]) and the item it keeps, the
// worth ceiling and itemWorth, under Roleplay & Realism: Items on (the client's default) and off. Nothing from ARENA2,
// and nothing from lootLevelGate.js.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const boot = await import('./items/boot.mjs');
const src = '../../src/';
const law = await import(`${src}systems/item/itemLaw.js`);
const fields = await import(`${src}systems/item/itemFields.js`);
const tt = await import(`${src}systems/item/itemTemplates.js`);
const { GROUP_TEMPLATE_INDICES } = await import(`${src}systems/item/itemTemplatesData.js`);
const loot = await import(`${src}systems/loot/loot.js`);
const lr = await import(`${src}systems/loot/lootRarity.js`);
const { ROLLED_TIERS } = await import(`${src}systems/rarityTier.js`);
const aeth = await import(`${src}systems/aetheric.js`);
const gild = await import(`${src}systems/gilded.js`);
const sigil = await import(`${src}systems/sigil/sigil.js`);
const sets = await import(`${src}systems/sigil/sigilSets.js`);
const { BROKER_PRICES } = await import(`${src}systems/sigil/sigilBroker.js`);
const { ENCHANTMENT_TYPES: T } = await import(`${src}formats/magicDef.js`);
const cat = await import(`${src}systems/enchantmentCatalogue.js`);
const ench = await import(`${src}systems/enchanting.js`);
const { WAGON_KINDS } = await import(`${src}systems/wagon/wagonKinds.js`);
const { CREATE_ITEM_ROWS, MENS_PLAIN_ROBES, WOMENS_PLAIN_ROBES } = await import(`${src}systems/createItemRows.js`);
const { ILIAC_CARDS, ILIAC_LOCATIONS } = await import(`${src}net/iliac/iliacCards.js`);
const recipeLaw = await import(`${src}net/recipeLaw.js`);
const master = await import(`${src}net/masterLaw.js`);
const iliac = await import(`${src}systems/iliac/iliacItems.js`);
const { POTENT } = await import(`${src}net/alchemyLaw.js`);
const { BANDAGE_TEMPLATE } = await import(`${src}systems/roleplayRealismItems/rriRealism.js`);
const { DEX_ENEMY_IDS } = await import(`${src}systems/enemyExpansion/dexIds.js`);
const dragon = await import(`${src}systems/dragon/dragonMount.js`);
const { ALL_LOOKS, lookCode } = await import(`${src}net/appearanceLaw.js`);
const { CASUAL_CLOAKS, FORMAL_CLOAKS, HOODED_ROBES } = await import(`${src}systems/survival/temperature.js`);
const roster = await import(`${src}combat/technique/techniqueRoster.js`);
const { isGunTemplate } = await import(`${src}characters/thunderlockIds.js`);
const inv = await import(`${src}systems/inventory.js`);
const realm = await import(`${src}net/realm/realmTradeLaw.js`);
const { BOOK_TEMPLATE, setBookPrice, clearBookPrices } = await import(`${src}systems/books.js`);
const potions = await import(`${src}systems/potions.js`);
const portBooks = await import(`${src}systems/portBooks.js`);
const dfr = await import(`${src}formats/dfRandom.js`);
const { BookFile } = await import(`${src}formats/bookFile.js`);
const { keyOf } = await import(`${src}net/realm/claimBook.js`);
const { PARTY_MAX } = await import(`${src}net/wire.js`);

const out = join(dirname(fileURLToPath(import.meta.url)), 'fixtures', 'itemlaw');
mkdirSync(out, { recursive: true });

// ---- the law's tables ---------------------------------------------------------------------------------------------
const pickKeys = (o, keys) => Object.fromEntries(keys.filter((k) => o[k] !== undefined).map((k) => [k, o[k]]));
const line = (a) => pickKeys(a, ['id', 'param', 'value']);
const data = {
  fields: Object.fromEntries(Object.entries(fields.ITEM_FIELDS).map(([k, d]) => [k, pickKeys(d, ['kind', 'min', 'max', 'values'])])),
  types: T,
  affixKinds: Object.fromEntries(Object.entries(lr.AFFIX_KINDS).map(([id, k]) => [id, { groups: k.groups, params: k.params ?? null, proc: !!k.proc, technique: !!k.technique }])),
  garmentStats: lr.kindParams('stat', { group: 'MensClothing' }),
  affixRanges: lr.AFFIX_RANGES,
  affixCounts: lr.AFFIX_COUNTS,
  affixWorth: lr.AFFIX_WORTH,
  garmentWorthShare: lr.GARMENT_WORTH_SHARE,
  rareEnchantWorth: lr.RARE_ENCHANT_WORTH,
  exaltedWorth: lr.EXALTED_WORTH,
  rarities: lr.RARITY_ORDER,
  rolledTiers: ROLLED_TIERS,
  clothingGroups: lr.CLOTHING_GROUPS,
  rareFlavours: Object.fromEntries(Object.entries(lr.RARE_FLAVOURS).map(([g, l]) => [g, l.map((f) => ({ type: f.type, param: f.param }))])),
  legendaries: lr.allLegendaries().map((l) => {
    const p = lr.powerOf(l.id);
    return { id: l.id, group: l.group, templates: l.templates ?? null, exclusive: !!l.exclusive, affixes: l.affixes.map(line), enchantment: l.enchantment ? { type: l.enchantment.type, param: l.enchantment.param } : null, power: p ? (p.kind ?? '') : null };
  }),
  techniques: Object.fromEntries(roster.TECHNIQUE_IDS.map((id) => [id, roster.TECHNIQUES[id].families])),
  gauntlets: roster.GAUNTLETS_TEMPLATE,
  guns: Array.from({ length: 4096 }, (_, i) => i).filter((i) => isGunTemplate(i)),
  hoods: [...CASUAL_CLOAKS, ...FORMAL_CLOAKS, ...HOODED_ROBES],
  socketValues: lr.SOCKET_VALUES,
  socketGroups: lr.SOCKET_GROUPS,
  weaponSockets: lr.WEAPON_SOCKETS,
  gemLines: Object.fromEntries(lr.ALL_GEM_IDS.map((g) => [g, { weapon: line(lr.gemLine({ group: 'Weapons' }, g)), other: line(lr.gemLine({ group: 'Armor' }, g)) }])),
  curseDrawbacks: lr.CURSE_DRAWBACKS,
  damned: lr.DAMNED_DRAWBACK,
  aetheric: aeth.AETHERIC_RECORDS.map((r) => ({ id: r.id, group: r.group, templateIndex: r.templateIndex, set: r.set, material: aeth.aethericMaterial(r), affixes: r.affixes.map(line), ...(r.power !== undefined ? { power: r.power } : {}) })),
  regaliaSet: aeth.REGALIA_SET,
  aethericWorth: aeth.AETHERIC_WORTH,
  makerEraAetheric: [...aeth.REGALIA, ...aeth.RAID_SET_PIECES].map((r) => r.id),
  gilded: gild.GILDED_RECORDS.map((r) => ({ id: r.id, group: r.group, templateIndex: r.templateIndex, material: r.material, affixes: r.affixes.map(line) })),
  gildedEras: gild.GILDED_ERAS.map((r) => ({ id: r.id, group: r.group, templateIndex: r.templateIndex, material: r.material, affixes: r.affixes.map(line) })),
  gildedWorth: gild.GILDED_WORTH,
  sigilBands: sigil.SIGIL_BANDS,
  sigilSetIds: sigil.SIGIL_SET_IDS,
  sigilXpMax: sigil.SIGIL_XP_MAX,
  worldSetIds: sets.WORLD_SET_IDS,
  aethericSets: sigil.SIGIL_SET_IDS.filter((id) => sets.setById(id)?.aetheric),
  brokerStones: [...new Set(Object.values(BROKER_PRICES))],
  enchantCosts: Object.fromEntries(Object.entries(cat.ENCHANTMENT_COSTS).map(([k, r]) => [k, r.costs ? { costs: r.costs } : r.spells ? { spells: r.spells.map(([id, c]) => [id, c]) } : r.domain !== undefined ? { domain: r.domain, cost: r.cost } : { cost: r.cost }])),
  soulForced: cat.SOUL_FORCED_ENCHANTMENTS,
  makerEffectFlags: cat.ITEM_MAKER_EFFECT_FLAGS,
  makerFlags: cat.ITEM_MAKER_FLAGS,
  exclusions: cat.ENCHANTMENT_EXCLUSIONS,
  maxEnchantments: ench.MAX_ENCHANTMENTS,
  soulCount: cat.SOUL_COUNT,
  weaponEnchantMult: ench.WEAPON_ENCHANTMENT_MULTIPLIER,
  armorEnchantMult: ench.ARMOR_ENCHANTMENT_MULTIPLIER,
  jewelRecipes: recipeLaw.RECIPES.filter((r) => r.kind === 'jewel').map((r) => ({ id: r.id, templateIndex: r.templateIndex, pct: [null, recipeLaw.JEWEL_HAND_GOLDSMITH, recipeLaw.JEWEL_HAND_GEMCUTTER].map((h) => recipeLaw.jewelPointsPct(r, h)) })),
  jewelHands: [recipeLaw.JEWEL_HAND_GOLDSMITH, recipeLaw.JEWEL_HAND_GEMCUTTER],
  wagons: Object.fromEntries(Object.entries(WAGON_KINDS).map(([k, w]) => [k, { floor: w.floor ?? null, value: w.value }])),
  summoned: CREATE_ITEM_ROWS.flatMap((r) => (r.kind === 'robes' ? [`MensClothing:${MENS_PLAIN_ROBES}`, `WomensClothing:${WOMENS_PLAIN_ROBES}`] : [`${r.kind === 'armor' ? 'Armor' : 'Weapons'}:${r.templateIndex}`])),
  cards: [...ILIAC_CARDS, ...ILIAC_LOCATIONS].map((c) => c.id),
  looks: ALL_LOOKS.map(lookCode),
  artifacts: law.ARTIFACT_RECORDS,
  regularMagicTypes: law.REGULAR_MAGIC_TYPES,
  potionPrices: potions.potionRecipeKeys().map((k) => [k, potions.potionRecipeByKey(k)?.price ?? null]),
  portBooks: [...portBooks.PORT_BOOKS.keys()].map((id) => [id, portBooks.portBookPrice(id)]),
  receiverMarks: realm.RECEIVER_MARKS,
  valueIsIdentity: realm.VALUE_IS_IDENTITY_TEMPLATES,
  boats: realm.BOAT_TEMPLATES,
  dexEnemyIds: DEX_ENEMY_IDS,
  potentShares: [POTENT.pct, POTENT.masterPct],
  consts: {
    strMax: fields.ITEM_STR_MAX, listMax: loot.LOOT_LIST_MAX, keysMax: loot.LOOT_ITEM_KEYS_MAX, depthMax: loot.LOOT_DEPTH_MAX,
    stackMax: loot.LOOT_STACK_MAX, goldIntMax: law.GOLD_INT_MAX, classicValueMax: law.CLASSIC_VALUE_MAX, worthMargin: law.WORTH_MARGIN,
    smallCart: tt.TRANSPORT_SMALL_CART, horse: tt.TRANSPORT_HORSE, dragonMount: dragon.DRAGON_MOUNT_TEMPLATE,
    repairKit: recipeLaw.REPAIR_KIT_TEMPLATE, masterwork: recipeLaw.MASTERWORK, masterLines: master.MASTER_LINES, masterProcsMax: master.MASTER_PROCS_MAX,
    iliacCard: iliac.ILIAC_CARD_TEMPLATE, cardBinder: iliac.CARD_BINDER_TEMPLATE, binderDecksMax: iliac.BINDER_DECKS_MAX,
    bandage: BANDAGE_TEMPLATE, glassBottle: inv.GLASS_BOTTLE_TEMPLATE, letter: inv.LETTER_OF_CREDIT_TEMPLATE, gold: inv.GOLD_TEMPLATE, arrow: inv.ARROW_TEMPLATE,
    partyMax: PARTY_MAX, book: BOOK_TEMPLATE, potionRecipe: loot.POTION_RECIPE_TEMPLATE_INDEX, reforgesMax: lr.REFORGES_MAX,
  },
};
writeFileSync(join(out, 'law.json'), JSON.stringify(data));

// ---- the items: honest, then forged -------------------------------------------------------------------------------
let seed = 0x5eed1a77;
const rand = () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const int = (lo, hi) => lo + Math.floor(rand() * (hi - lo + 1));
const pick = (a) => a[Math.floor(rand() * a.length)];
const maybe = (p) => rand() < p;
const hex16 = () => Array.from({ length: 16 }, () => '0123456789abcdef'[int(0, 15)]).join('');
const KEY_OF = Object.fromEntries(Object.entries(T).map(([k, v]) => [v, k]));

/** An item maker's row (enchanting.js applyEnchantments): the catalogue's settings, its type the classic number. */
const makerRow = (key, param, parent = 0) => {
  const s = cat.enchantmentSettings(key, param, { parent });
  return s ? { ...s, type: T[key] } : null;
};
const paramsOf = (key) => cat.enchantmentParamValues(key);

const honest = [];
const add = (it) => { if (it) honest.push(it); };
const TIERS = ['magic', 'rare', 'legendary'];
function tiered(it) {
  lr.applyRarity(it, pick(TIERS), rand);
  if (maybe(0.3)) lr.addProcLine(it, rand);
  if (maybe(0.25)) lr.exaltLegendary(it, rand);
  if (maybe(0.15)) lr.cursePiece(it, rand, { damned: maybe(0.3) });
  if (maybe(0.3)) lr.addTechniqueLine(it, rand);
  const cap = lr.socketCap(it);
  if (cap && maybe(0.35)) {
    it.sockets = Array.from({ length: int(1, cap) }, () => 'empty');
    for (let i = 0; i < it.sockets.length; i++) if (maybe(0.6)) lr.setGem(it, pick(lr.ALL_GEM_IDS), i);
  }
  if (sets.setPieceKind(it) && maybe(0.25)) {
    const band = sigil.SIGIL_BANDS[it.rarity];
    const party = int(1, 8);
    it.sigil = { ...(sets.setPieceKind(it) === 'weapon' && maybe(0.8) ? { power: int(sigil.sigilFloor(it.rarity, party), band[1]) } : {}), ...(maybe(0.5) || sets.setPieceKind(it) !== 'weapon' ? { set: pick(sets.WORLD_SET_IDS) } : {}), party, xp: int(0, sigil.SIGIL_XP_MAX) };
  }
  return it;
}
for (let n = 0; n < 520; n++) {
  const level = int(1, 40);
  const kind = int(0, 4);
  const it = kind === 0 ? loot.createRandomWeapon(level, rand) : kind === 1 ? loot.createRandomArmor(level, rand) : kind === 2 ? loot.createRandomJewellery(rand) : loot.createRandomClothing(maybe(0.5) ? 'male' : 'female', rand);
  add(maybe(0.75) ? tiered(it) : it);
}
// the Aetheric and Gilded records, minted, some with their set's sigil
for (const r of aeth.AETHERIC_RECORDS) {
  const it = aeth.mintAetheric(r, { party: int(1, 8) });
  if (maybe(0.3) && aeth.MAKER_ERA_AETHERIC?.has?.(r.id)) it.enchantments = [makerRow('StrengthensArmor', -1)].filter(Boolean);
  add(it);
}
for (const r of [...gild.GILDED_RECORDS, ...gild.GILDED_ERAS]) {
  const it = gild.mintGilded(r);
  if (maybe(0.3)) it.enchantments = [makerRow('RegensHealth', paramsOf('RegensHealth')[0])].filter(Boolean);
  add(it);
}
// DFU's magic: a regular item's one row, an artifact's record
for (let n = 0; n < 30; n++) {
  const it = loot.createRandomWeapon(int(1, 20), rand);
  it.magic = true;
  const type = pick(law.REGULAR_MAGIC_TYPES);
  it.enchantments = [{ type, param: int(0, 40) }];
  add(it);
}
law.ARTIFACT_RECORDS.forEach((rec, i) => {
  const ti = GROUP_TEMPLATE_INDICES[loot.ITEM_GROUP_NAME_BY_CLASS[rec.group]]?.[rec.index];
  add({ group: loot.ITEM_GROUP_NAME_BY_CLASS[rec.group], templateIndex: ti, artifact: true, artifactIndexBitfield: (i << 1) | 1, value: 5000, enchantments: rec.types.map((type) => ({ type, param: int(0, 30) })), ...(i === 9 && maybe(0.5) ? { trappedSoulType: int(0, 42) } : {}) });
});
// the item maker's rows, a soul's whole set among them
const MAKER_KEYS = Object.keys(cat.ENCHANTMENT_COSTS).filter((k) => k !== 'SoulBound');
for (let n = 0; n < 120; n++) {
  const base = pick([() => loot.createRandomWeapon(int(1, 30), rand), () => loot.createRandomArmor(int(1, 30), rand), () => loot.createRandomJewellery(rand), () => loot.createRandomClothing('male', rand)])();
  const rows = [];
  for (let k = int(1, 4); k > 0; k--) {
    const key = pick(MAKER_KEYS);
    rows.push(makerRow(key, pick(paramsOf(key))));
  }
  if (maybe(0.3)) {
    const soul = pick(Object.keys(cat.SOUL_FORCED_ENCHANTMENTS).map(Number));
    rows.push(makerRow('SoulBound', soul));
    const set = cat.forcedEnchantments('SoulBound', soul);
    for (const w of [...set.powers, ...set.sideEffects]) if (maybe(0.9)) rows.push({ ...w, type: T[w.type] });
  }
  base.enchantments = [...(base.enchantments ?? []), ...rows.filter(Boolean)];
  add(maybe(0.3) ? tiered(base) : base);
}
// Roleplay & Realism: Items' armour classes take the maker's rows at their own power (rriItems.js armorEnchant)
for (let i = 515; i <= 526; i++) {
  for (const material of [0, 0x100, 0x200, 0x205, 0x209]) {
    const rows = [makerRow('StrengthensArmor', -1), makerRow('RegensHealth', pick(paramsOf('RegensHealth'))), makerRow('FeatherWeight', -1)];
    add({ group: 'Armor', templateIndex: i, material, value: 100, enchantments: rows.slice(0, int(1, 3)).filter(Boolean) });
  }
}
// crafted jewels, a Master's work, the misc marks
const JEWELS = recipeLaw.RECIPES.filter((r) => r.kind === 'jewel');
for (let n = 0; n < 40; n++) {
  const r = pick(JEWELS);
  const it = { group: 'Jewellery', templateIndex: r.templateIndex, name: 'Ring', value: 400, provenance: hex16(), recipe: r.id, enchantmentPoints: int(0, 4000), ...(maybe(0.5) ? { hand: int(1, 2) } : {}) };
  if (maybe(0.6)) it.enchantments = [makerRow('CastWhenUsed', pick(paramsOf('CastWhenUsed'))), ...(maybe(0.5) ? [{ type: T.EnhancesSkill, param: int(0, 34) }] : [])].filter(Boolean);
  add(it);
}
for (let n = 0; n < 12; n++) {
  const it = loot.createRandomWeapon(int(1, 20), rand);
  Object.assign(it, { rarity: 'legendary', provenance: hex16(), quality: recipeLaw.MASTERWORK, maker: 'Smith', affixes: [{ id: 'damage', value: int(20, 40) }, { id: 'stat', param: 'strength', value: int(10, 15) }, { id: 'leech', value: int(7, 10) }] });
  add(it);
}
const SPECIALS = () => [
  { group: 'Currency', templateIndex: inv.GOLD_TEMPLATE, stackCount: pick([1, 2, 500, 65535, 65536, 2147483647, 2147483648]), value: 1 },
  { group: 'MiscItems', templateIndex: inv.LETTER_OF_CREDIT_TEMPLATE, value: pick([100, 2147483647, 2147483648, 4294967295]), ...(maybe(0.3) ? { typeDependentData: 0 } : {}) },
  { group: 'Transportation', templateIndex: tt.TRANSPORT_SMALL_CART, value: pick([150, 1000, 5000, 25000, 30000]), ...(maybe(0.8) ? { wagonKind: pick(Object.keys(WAGON_KINDS)) } : {}), ...(maybe(0.3) ? { wagonLook: { o: int(0, 5), w: int(0, 5) } } : {}), ...(maybe(0.3) ? { wagonEntry: 'party' } : {}) },
  { group: 'Transportation', templateIndex: tt.TRANSPORT_HORSE, value: 4000, horseCoat: int(1, 6), horsePattern: int(1, 4), horseBond: int(1, 1000), horseFed: int(1, 99) },
  { group: 'Transportation', templateIndex: dragon.DRAGON_MOUNT_TEMPLATE, value: 9000, dragonId: `dg${hex16()}`, ...(maybe(0.5) ? { dragonLook: 1 } : {}), ...(maybe(0.3) ? { horseBond: 5 } : {}) },
  { group: 'UselessItems2', templateIndex: iliac.ILIAC_CARD_TEMPLATE, value: 10, card: pick(ILIAC_CARDS).id },
  { group: 'UselessItems2', templateIndex: iliac.CARD_BINDER_TEMPLATE, value: 10, decks: [{ name: 'Deck', cards: [pick(ILIAC_CARDS).id, pick(ILIAC_CARDS).id] }] },
  { group: 'UselessItems1', templateIndex: inv.GLASS_BOTTLE_TEMPLATE, value: 50, potionRecipeKey: pick(potions.potionRecipeKeys()), ...(maybe(0.5) ? { potent: pick([POTENT.pct, POTENT.masterPct, 30]) } : {}) },
  { group: 'MiscItems', templateIndex: loot.POTION_RECIPE_TEMPLATE_INDEX, value: 1, potionRecipeKey: pick(potions.potionRecipeKeys()) },
  { group: 'Books', templateIndex: BOOK_TEMPLATE, value: 1, message: int(0, 120) },
  { group: 'UselessItems2', templateIndex: recipeLaw.REPAIR_KIT_TEMPLATE, value: 100, ...(maybe(0.5) ? { kitMetal: int(0, 9) } : { fieldKit: true }) },
  { group: 'Weapons', templateIndex: inv.ARROW_TEMPLATE, material: 0, value: 1, stackCount: int(1, 99) },
  { group: 'UselessItems2', templateIndex: BANDAGE_TEMPLATE, value: 2, stackCount: int(1, 20) },
  { group: 'MiscItems', templateIndex: 274, value: 5000, trappedSoulType: pick([-1, 0, 42, 43, 128, 146, 147, ...DEX_ENEMY_IDS.slice(0, 3)]) },
  { ...loot.createRandomWeapon(5, rand), poisonType: pick([-1, 128, 135, 136]) },
  { ...pick(CREATE_ITEM_ROWS.filter((r) => r.kind !== 'robes').map((r) => ({ group: r.kind === 'armor' ? 'Armor' : 'Weapons', templateIndex: r.templateIndex }))), value: 1, timeForItemToDisappear: int(1, 99999) },
  { group: 'MensClothing', templateIndex: MENS_PLAIN_ROBES, value: 5, timeForItemToDisappear: 9 },
  { ...loot.createRandomArmor(9, rand), uid: hex16(), stonesPaid: pick(Object.values(BROKER_PRICES)), bound: true },
  { ...loot.createRandomWeapon(9, rand), provenance: hex16(), quality: int(0, 4) },
  { ...loot.createRandomArmor(9, rand), quality: pick([2, 3]) },
  { group: 'Armor', templateIndex: 102, material: 0x200, value: 100, appearance: (() => { const a = pick(ALL_LOOKS); return { t: a.t, m: a.m, v: a.v }; })() },
  { group: 'MiscItems', templateIndex: 52, value: 3, typeDependentData: 5, flags: 4, enchantments: Array.from({ length: 10 }, (_, i) => (i < 3 ? { type: int(0, 25), param: int(0, 50) } : { type: -1, param: -1 })) },
  { group: 'Weapons', templateIndex: 113, material: 0, value: 30, worldTextureArchive: 432, worldTextureRecord: 20 },
  { ...loot.createRandomWeapon(3, rand), equipSlot: 19, questItem: true, acquired: true, stackCount: 2 },
];
for (let n = 0; n < 8; n++) for (const it of SPECIALS()) add(it);
// one of every template, in every group it stands in, bare
for (let i = 0; i < 4096; i++) {
  if (!law.lawTemplate(i)) continue;
  const groups = law.templateGroups(i);
  for (const g of groups.length ? groups : ['UselessItems2']) add({ group: g, templateIndex: i, name: law.lawTemplate(i).name, value: maybe(0.5) ? 0 : int(0, 999) });
}

// ---- the forgeries ------------------------------------------------------------------------------------------------
const JUNK = [null, -1, 0, 1, 2, 3, 1.5, -0.5, 1e21, 'x', '', '7', true, false, [], {}, [1], { a: 1 }, 2147483648, 65536, 9007199254740991, 'deadbeefdeadbeef'];
const POOLS = {
  templateIndex: [-1, 0, 113, 131, 274, 287, 288, 512, 9999, 65536, 1.5],
  group: ['Weapons', 'Armor', 'Jewellery', 'MensClothing', 'UselessItems2', 'Gems', 'Nothing'],
  material: [-1, 0, 1, 9, 10, 0x100, 0x103, 0x200, 0x209, 0x20a],
  rarity: ['common', 'magic', 'rare', 'legendary', 'aetheric', 'artifact', 'gilded', 'epic'],
  legendary: [...lr.allLegendaries().slice(0, 6).map((l) => l.id), 'nope'],
  imprint: [...lr.allLegendaries().slice(0, 10).map((l) => l.id), 'nope'],
  aetheric: [...aeth.AETHERIC_RECORDS.slice(0, 4).map((r) => r.id), 'nope'],
  gilded: [...gild.GILDED_RECORDS.slice(0, 3).map((r) => r.id), 'nope'],
  exalted: [true, false], reforged: [0, 1, 2, 3, 16], reforges: [1, 2, 31, 32], honed: [1, 5, 64],
  socket: ['empty', 'ruby', 'perfect-ruby', 'onyx'], sockets: [['empty'], ['ruby'], ['empty', 'empty'], ['empty', 'empty', 'empty', 'empty'], []],
  cursed: [{ type: T.BadRepWith, param: 0 }, { type: T.HealthLeech, param: 0 }, { type: T.LowDamageVs, param: 3 }, { type: 99, param: 0 }],
  stackCount: [0, 1, 2, 65535, 65536, 2147483647, 2147483648],
  value: [-1, 0, 1, 1e9, 1e12, 9007199254740992, 'x'],
  sigil: [{ power: 5, party: 1, xp: 0 }, { set: 'malacath', party: 2, xp: 10 }, { set: 'ruhn', party: 1, xp: 0 }, { power: 12, set: 'dagon', party: 8, xp: 37500 }, { power: 13, party: 1, xp: 0 }, { party: 1, xp: 0 }, { power: 3, party: 9, xp: 0 }, { power: 6, party: 1, xp: 0, extra: 1 }],
  stonesPaid: [4, 6, 12, 5], bound: [true, false], provenance: ['0123456789abcdef', 'ABCDEF0123456789', 1234567890123456], uid: ['0123456789abcdef', 'nope'],
  quality: [0, 1, 2, 3, 4, 5], hand: [1, 2, 3], potent: [10, 20, 25, 30, 40], kitMetal: [0, 9, 10], fieldKit: [true],
  card: [ILIAC_CARDS[0].id, 'nope'], wagonKind: ['cart', 'openWagon', 'caravan', 'boat'], horseCoat: [1, 7], horseBond: [1, 1001], horseFed: [1],
  dragonId: [`dg${'0'.repeat(16)}`, 'dg1'], dragonLook: [1, 2], trappedSoulType: [-1, 0, 42, 43, 128, 146, 147, 282],
  poisonType: [-1, 128, 135, 136], timeForItemToDisappear: [0, 1], artifact: [true, false], magic: [true, false],
  artifactIndexBitfield: [-1, 0, 1, 19, 45, 46, 47], typeDependentData: [0, 1], flags: [0, 1], equipSlot: [0, 19, 26, 27],
  questItem: [true], acquired: [true], currentCondition: [0, 100, 99999], maxCondition: [0, 100],
  worldTextureArchive: [432], worldTextureRecord: [20], customEnchantments: [[{ type: 1, param: 1 }], []],
  enchantmentPoints: [0, 100, 99999], recipe: [JEWELS[0].id, 'nope'], wagonLook: [{ o: 1 }, { z: 1 }, { o: 6 }],
  appearance: [{ t: 102, m: 0x200, v: 0 }, { t: 102, m: 0x200, v: 0, x: 1 }, { t: 1, m: 1, v: 1 }],
  name: ['x'.repeat(130), 'Sword'], decks: [[{ name: 'D', cards: ['nope'] }], []], potionRecipeKey: [0, 1],
  message: [0, 5], dye: [-1, 0], variant: [-1, 0, 9], weightInKg: [-1, 0, 2.5], glowSet: ['fire1', 'x'],
};
const KEYS = Object.keys(POOLS);
const clone = (v) => JSON.parse(JSON.stringify(v));
function forge(base) {
  const it = clone(base);
  const op = Array.isArray(it.affixes) && maybe(0.35) ? 5 : int(0, 9);
  if (op <= 3) {
    const k = maybe(0.85) ? pick(KEYS) : pick(Object.keys(fields.ITEM_FIELDS));
    it[k] = maybe(0.7) && POOLS[k] ? clone(pick(POOLS[k])) : clone(pick(JUNK));
  } else if (op === 4) {
    const ks = Object.keys(it);
    if (ks.length) delete it[pick(ks)];
  } else if (op === 5 && Array.isArray(it.affixes)) {
    const a = it.affixes;
    const r = int(0, 5);
    if (r === 0 || !a.length) a.push(clone(pick([{ id: 'damage', value: 10 }, { id: 'stat', param: 'luck', value: 3 }, { id: 'technique', param: pick(roster.TECHNIQUE_IDS), value: 20 }, { id: 'elemental', param: 'fire', value: 2, gem: 'ruby' }, { id: 'leech', value: 3 }, null, 5, { id: 'constructor', value: 1 }])));
    else if (r === 1) a.pop();
    else {
      const i = int(0, a.length - 1);
      if (a[i] && typeof a[i] === 'object') a[i][pick(['id', 'param', 'value', 'gem'])] = clone(pick([...JUNK, 'damage', 'stat', 'luck', 'fire', 40, 41, 20, 12]));
      else a[i] = clone(pick(JUNK));
    }
  } else if (op === 6 && Array.isArray(it.enchantments)) {
    const e = it.enchantments;
    if (!e.length || maybe(0.3)) e.push(clone(pick([{ type: T.CastWhenUsed, param: 3 }, { type: T.SpecialArtifactEffect, param: 0 }, null, makerRow('FeatherWeight', -1), makerRow('ExtraWeight', -1), { type: 99, param: 0 }])));
    else {
      const i = int(0, e.length - 1);
      if (e[i] && typeof e[i] === 'object') e[i][pick(['type', 'param', 'enchantCost', 'parentEnchantment'])] = clone(pick([...JUNK, 'SoulBound:0', 'SoulBound:x', 200, -129, 128, 26]));
      else e[i] = clone(pick(JUNK));
    }
  } else if (op === 7 && it.sigil && typeof it.sigil === 'object') {
    it.sigil[pick(['power', 'set', 'party', 'xp'])] = clone(pick([...JUNK, 'malacath', 'ruhn', 7, 12]));
  } else if (op === 8) {
    // the clamp's own bounds: depth, breadth, a long string, an odd key
    const r = int(0, 5);
    if (r === 0) it.deep = { a: { b: { c: { d: 1 } } } };
    else if (r === 1) for (let i = 0; i < 50; i++) it[`k${i}`] = i;
    else if (r === 2) it.long = 'y'.repeat(200);
    else if (r === 3) it.list = Array.from({ length: int(60, 70) }, (_, i) => i);
    else if (r === 4) it[pick(['', 'z'.repeat(129), '__proto__'])] = 1;
    else it.nan = [1, { e: [2, [3]] }];
  } else {
    it[pick(['stackCount', 'value', 'currentCondition'])] = clone(pick(JUNK));
  }
  return it;
}
const items = [];
for (const base of honest) {
  items.push(base);
  if (maybe(0.55)) items.push(forge(base));
  if (maybe(0.25)) items.push(forge(forge(base)));
}
// a tier's count one past its own: a line of a kind the piece may carry and does not, inside the tier's band
for (const base of honest) {
  if ((base.rarity !== 'magic' && base.rarity !== 'rare') || !Array.isArray(base.affixes)) continue;
  const id = lr.AFFIX_IDS.find((k) => !lr.AFFIX_KINDS[k].proc && !lr.AFFIX_KINDS[k].params && lr.AFFIX_KINDS[k].groups.includes(base.group) && !base.affixes.some((a) => a?.id === k));
  if (!id) continue;
  const it = clone(base);
  it.affixes.splice(0, 0, { id, value: lr.AFFIX_RANGES[id][base.rarity][0] });
  items.push(it);
}
// a string cut through a surrogate pair: a declared field past its bound, an undeclared one past the wire's, a nested one
for (const pad of [126, 127, 128]) {
  const long = 'x'.repeat(pad) + '\u{1F600}\u{1F600}';
  const base = honest[pad % honest.length];
  items.push({ ...clone(base), name: long }, { ...clone(base), note: long }, { ...clone(base), extra: { deep: [long] } });
}
// the last private-use chars (the Rust side's stand-ins and their escape) as the wire's own: in names, keys and decks
const top = ['\u{10FFFF}', '\u{10FC00}', '\u{10FBFF}', '\u{10FBFF}\u{10FFFF}', '\u{10FFFF}\u{10FBFF}'];
for (const [i, t] of top.entries()) {
  const base = honest[(i * 7) % honest.length];
  const binder = SPECIALS().find((s) => s.decks);
  const run = t.repeat(Math.ceil(21 / t.length));
  items.push(
    { ...clone(base), name: run },
    { ...clone(base), name: 'x'.repeat(124) + t.repeat(4) },
    { ...clone(base), note: 'x'.repeat(125) + t.repeat(4) + 'y' },
    { ...clone(base), extra: { [t + 'k']: t, ['k'.repeat(126) + t]: 1, deep: ['x'.repeat(127) + t + t] } },
    { ...binder, decks: [{ name: run, cards: binder.decks[0].cards }] },
    { ...binder, decks: [{ name: t.repeat(10), cards: [t.repeat(10)] }] },
  );
}
const wire = items.map((it) => JSON.stringify(it));

// ---- the answers --------------------------------------------------------------------------------------------------
const verdict = (it) => {
  const one = loot.validLootList([it]);
  return !one ? ['n', null] : one.length ? ['i', JSON.stringify(one[0])] : ['r', null];
};
const configs = {};
function run(name) {
  const f = [], r = [], v = [], o = [], ceil = [], worth = [], keep = [];
  for (const s of wire) {
    f.push(law.itemFindings(JSON.parse(s)).join(','));
    r.push(law.itemFindings(JSON.parse(s), { receiver: true }).join(','));
    const [vd, kept] = verdict(JSON.parse(s));
    v.push(vd);
    o.push(kept === null ? null : keyOf('o', kept));
    if (kept !== null && keep.length < 200) keep.push(kept);
    ceil.push(String(law.worthCeiling(JSON.parse(s))));
    worth.push(String(law.itemWorth(JSON.parse(s))));
  }
  configs[name] = { switches: boot.switches(), findings: f, receiver: r, verdict: v, kept: o, ceiling: ceil, worth, keptFirst: keep };
}
run('rriOn');
boot.rriOff();
run('rriOff');
boot.rriOn();
// the mod's switches move few answers: rriOff keeps only the items whose answers differ from rriOn's, by index
const on = configs.rriOn, off = configs.rriOff;
const COLS = ['findings', 'receiver', 'verdict', 'kept', 'ceiling', 'worth'];
configs.rriOff = { switches: off.switches, moved: Object.fromEntries(wire.map((_, i) => i).filter((i) => COLS.some((c) => on[c][i] !== off[c][i])).map((i) => [i, Object.fromEntries(COLS.map((c) => [c, off[c][i]]))])) };
// DFRandom (formats/dfRandom.js), the draw the book files' price rolls: each seed's first draws, and the price
// BookFile.load reads off a file's bytes (a BOK name rolls it, another reads the header's; too short opens none)
const dfrandom = [0, 1, 2, 12345, 0x7fffffff, 0x80000000, 0xffffffff, ...Array.from({ length: 20 }, () => int(0, 0xffffffff))].map((seed) => {
  dfr.srand(seed);
  const draws = Array.from({ length: 8 }, () => dfr.rand());
  dfr.srand(seed);
  return { seed, draws, inclusive: dfr.randomRangeInclusive(300, 800), range: dfr.randomRange(5, 17) };
});
const books = Array.from({ length: 40 }, (_, n) => {
  const pages = int(0, 3);
  const len = n % 7 === 0 ? int(0, 240) : 236 + 4 * pages + int(0, 8);
  const bytes = Uint8Array.from({ length: len }, () => int(0, 255));
  if (len >= 236) { bytes[234] = pages; bytes[235] = 0; }
  const name = pick(['BOK00042.TXT', 'bok00001.txt', 'NOT00001.TXT', 'BO']);
  let price = null;
  try { const f = new BookFile(); f.load(bytes, name); price = f.price; } catch { price = null; }
  return { name, hex: Buffer.from(bytes).toString('hex'), price };
});
// a book on the wire at its file's price, the registry warmed as the host warms it (then put back cold)
const shelf = books.filter((b) => b.price !== null).slice(0, 8).map((b, i) => {
  const id = [3, 6, 10000, 42, 77, 101, 200, 250][i];
  const f = new BookFile();
  f.load(Uint8Array.from(Buffer.from(b.hex, 'hex')), b.name);
  setBookPrice(id, f.price);
  const kept = loot.validLootList([{ group: 'Books', templateIndex: BOOK_TEMPLATE, message: id, value: 1 }]);
  return { id, name: b.name, hex: b.hex, value: kept?.[0]?.value ?? null };
});
clearBookPrices();
writeFileSync(join(out, 'cases.json'), JSON.stringify({ items: wire, configs, dfrandom, books, shelf }));
