// The item rules (client-rs/crates/dfo-items) against the JS: every template the item law knows, a few thousand items
// generated over it, and each rule's answer for each, under Roleplay & Realism: Items on (the client's default) and off.
// Writes fixtures/items/{templates,cases,tables}.json. Nothing here is read from ARENA2.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const src = '../../src/';
const law = await import(`${src}systems/item/itemLaw.js`);
const tt = await import(`${src}systems/item/itemTemplates.js`);
const { GROUP_TEMPLATE_INDICES } = await import(`${src}systems/item/itemTemplatesData.js`);
const { LAW_ONLY, leafRowStacks } = await import(`${src}systems/item/lawLeafRows.js`);
const inv = await import(`${src}systems/inventory.js`);
const armor = await import(`${src}systems/armorMaterials.js`);
const weapons = await import(`${src}characters/weapons.js`);
const equip = await import(`${src}systems/equip.js`);
const equipTable = await import(`${src}characters/equipTable.js`);
const info = await import(`${src}systems/item/itemInfo.js`);
const known = await import(`${src}systems/item/itemKnown.js`);
const found = await import(`${src}systems/item/foundMark.js`);
const piece = await import(`${src}net/realm/pieceBook.js`);
const { keyOf } = await import(`${src}net/realm/claimBook.js`);
const loot = await import(`${src}systems/loot/loot.js`);
const rri = await import(`${src}systems/roleplayRealismItems/rriItems.js`);
const { installRoleplayRealismItems } = await import(`${src}systems/roleplayRealismItems/rriInstall.js`);
const { setModSetting, modSetting } = await import(`${src}systems/modSettings.js`);
const powers = await import(`${src}systems/item/itemPowers.js`);
const catalogue = await import(`${src}systems/enchantmentCatalogue.js`);
const { SKILL_NAMES } = await import(`${src}systems/skills.js`);
const { GS_VIT_ITEMS } = await import(`${src}net/gsItemUses.js`);

// The client registers every template's home at boot (scenes/shared.js): the four the law reads from leaves too, and
// Roleplay & Realism: Items' fourteen rows (its install, with the mod's switches on by default).
for (const m of ['rest/restItems.js', 'deepWater/deepWatersFishItems.js', 'eliteGates/weirKey.js', 'festival/soulCake.js', 'starfall/starglass.js', 'lockpick/lockpickItem.js', 'foraging/foragingInstall.js']) await import(`${src}systems/${m}`);
installRoleplayRealismItems({ fetchBytes: async () => new Uint8Array() });

const out = join(dirname(fileURLToPath(import.meta.url)), 'fixtures', 'items');
mkdirSync(out, { recursive: true });

// ---- the template book --------------------------------------------------------------------------------------------
const ALIASES = new Set(['weight', 'worldTexArchive', 'worldTexRecord']);
const bare = (t) => Object.fromEntries(Object.entries(t).filter(([k]) => !ALIASES.has(k)));
// Each row as registered, before the mod's patches (rriPatches, laid over at boot); `lawOnly`: a row the law also reads
// from its leaves (lawLeafRows.js), which the piece book asks whether it stacks.
const customs = new Map(tt.customTemplateRows().map((t) => [t.index, t]));
const rows = [];
for (let i = 0; i < 4096; i++) {
  if (!law.lawTemplate(i)) continue;
  const row = tt.ITEM_TEMPLATES[i] ?? customs.get(i);
  if (!row) throw new Error(`template ${i} is not registered on the client`);
  rows.push({ ...bare(row), ...(LAW_ONLY.has(i) ? { lawOnly: true } : {}) });
}
const templates = {
  rows,
  groups: GROUP_TEMPLATE_INDICES,
  customGroups: law.CUSTOM_TEMPLATE_GROUPS,
  rriPatches: rri.RRI_TEMPLATE_PATCHES,
};
writeFileSync(join(out, 'templates.json'), JSON.stringify(templates));

// ---- the items ----------------------------------------------------------------------------------------------------
let seed = 0x1badb002;
const rand = () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const int = (lo, hi) => lo + Math.floor(rand() * (hi - lo + 1));
const pick = (a) => a[Math.floor(rand() * a.length)];
const maybe = (p) => rand() < p;
const GROUPS = [...Object.keys(GROUP_TEMPLATE_INDICES), ...Object.keys(law.CUSTOM_TEMPLATE_GROUPS), 'UselessItems2', 'Nothing'];
const ARMOR_MATS = [0, 0x100, 0x103, 0x200, 0x201, 0x202, 0x203, 0x204, 0x205, 0x206, 0x207, 0x208, 0x209, 0x20a, 0x300, -1, 1];

function makeItem(templateIndex, group) {
  const t = law.lawTemplate(templateIndex);
  const it = { group, templateIndex };
  if (t?.name && maybe(0.8)) it.name = t.name;
  if (group === 'Weapons') {
    if (maybe(0.85)) it.material = maybe(0.9) ? int(0, 9) : pick([-1, 10, 11, 1.5]);
  } else if (group === 'Armor') {
    if (maybe(0.85)) it.material = pick(ARMOR_MATS);
  } else if (maybe(0.15)) it.material = int(0, 3);
  if (maybe(0.4)) it.variant = int(0, 6);
  if (maybe(0.5)) it.stackCount = maybe(0.8) ? int(1, 50) : pick([0, 1.5, 70000, -2]);
  if (maybe(0.6)) {
    it.maxCondition = maybe(0.9) ? int(0, 3000) : 0;
    it.currentCondition = maybe(0.85) ? int(0, it.maxCondition + 10) : int(-5, 5);
  } else if (maybe(0.1)) it.currentCondition = int(0, 50);
  if (maybe(0.15)) it.equipSlot = int(0, 26);
  if (maybe(0.1)) it.enchantments = maybe(0.5) ? [] : [{ type: int(0, 30), param: int(0, 40) }];
  if (maybe(0.05)) it.customEnchantments = [{ EffectKey: 'Fire', CustomParam: 'x' }];
  if (maybe(0.08)) it.questItem = maybe(0.7);
  if (maybe(0.08)) it.timeForItemToDisappear = maybe(0.3) ? 0 : int(1, 99999);
  if (maybe(0.4)) it.value = maybe(0.8) ? int(0, 9000) : rand() * 100;
  if (maybe(0.1)) it.weightInKg = Math.round(rand() * 4000) / 100;
  if (maybe(0.05)) it.water = Math.round(rand() * 300) / 100;
  if (maybe(0.08)) it.potionRecipeKey = int(0, 999999);
  if (maybe(0.05)) it.potent = int(1, 2);
  if (maybe(0.05)) it.locked = maybe(0.8);
  if (maybe(0.04)) it.card = pick(['rat', 'imp', 'mudcrab']);
  if (maybe(0.05)) it.stolen = true;
  if (maybe(0.08)) {
    it.foundCondition = int(0, 100);
    if (maybe(0.6)) it.selfMended = int(0, 80);
  }
  if (maybe(0.2)) it.message = maybe(0.5) ? int(0, 2) : int(0, 70000);
  if (maybe(0.15)) it.isIdentified = maybe(0.5);
  if (maybe(0.05)) it.artifact = true;
  if (maybe(0.2)) it.uid = Array.from({ length: 16 }, () => '0123456789abcdef'[int(0, 15)]).join('');
  if (maybe(0.1)) it.acquired = int(0, 1e9);
  if (maybe(0.05)) it.trappedSoulType = pick([-1, 5, 130]);
  if (maybe(0.05)) it.poisonType = pick([-1, 128]);
  if (maybe(0.05)) it.timeBought = int(0, 1e6);
  if (maybe(0.05)) it.rarity = pick(['common', 'magic', 'rare', 'legendary']);
  if (maybe(0.03)) it.legendary = 'wyrmbane';
  if (maybe(0.05)) it.affixes = [{ kind: 'damage', value: int(1, 40) }, { kind: 'hp', value: 0.5 }];
  if (maybe(0.03)) it.qlNamed = true;
  if (maybe(0.03)) it.heirloom = { house: 'Ashwood', born: 3 };
  if (maybe(0.03)) it.dyeColor = int(0, 30);
  if (maybe(0.06)) it.counterPaid = int(0, 100);
  return it;
}

const items = [];
for (const t of rows) {
  const gs = law.templateGroups(t.index);
  const g = gs.length ? gs[0] : 'UselessItems2';
  items.push(makeItem(t.index, g));
  items.push(makeItem(t.index, maybe(0.85) ? pick(gs.length ? gs : [g]) : pick(GROUPS)));
  if (t.index >= 100 && t.index <= 140) for (let k = 0; k < 6; k++) items.push(makeItem(t.index, g));
}
for (let k = 0; k < 400; k++) items.push(makeItem(maybe(0.9) ? int(-2, 2100) : pick([1.5, 276, 131, 83, 252, 249]), pick(GROUPS)));
items.push(
  { group: 'Currency', templateIndex: 276, stackCount: 1234 },
  { group: 'MiscItems', templateIndex: 275, value: 500, stackCount: 1 },
  { group: 'Weapons', templateIndex: 131, timeForItemToDisappear: 50, stackCount: 20 },
  { group: 'UselessItems2', templateIndex: 249, stackCount: 3 },
  { group: 'Books', templateIndex: 277, message: 12, foundCondition: 3, currentCondition: 40, maxCondition: 80, selfMended: 10 },
  { group: 'Weapons', templateIndex: 120, currentCondition: null, maxCondition: 100, material: null, equipSlot: null },
  { group: 'Armor', templateIndex: 102, currentCondition: 5, maxCondition: null, material: 0x203, stackCount: null, value: null },
  { group: 'Books', templateIndex: 277, timeForItemToDisappear: null, questItem: null, card: null, potent: null, weightInKg: null },
);

// ---- the rules each item is asked ---------------------------------------------------------------------------------
const num = (v) => (typeof v === 'number' && !Number.isFinite(v) ? String(v) : v === undefined ? null : v);
const CAREERS = [
  { weaponArmorShieldsBitfield: 0, forbiddenMaterialsFlags: 0 },
  { weaponArmorShieldsBitfield: 0x3f, forbiddenMaterialsFlags: 0 },
  { weaponArmorShieldsBitfield: (0x07 << 6) | (0x0f << 9), forbiddenMaterialsFlags: 0x3ff },
  { weaponArmorShieldsBitfield: (0x02 << 6) | (0x05 << 9) | 0x21, forbiddenMaterialsFlags: 0x0a5 },
];
const fullTable = () => {
  const table = equipTable.createEquipTable();
  const S = equipTable.EQUIP_SLOTS ?? equip.EQUIP_SLOTS;
  for (const s of ['Amulet0', 'Bracer0', 'Ring0', 'Bracelet0', 'Mark0', 'Crystal0', 'Cloak2']) table.slots[S[s]] = { group: 'Jewellery', templateIndex: 135 };
  table.slots[S.RightHand] = { group: 'Weapons', templateIndex: 122 };
  return table;
};
const copy = (v) => JSON.parse(JSON.stringify(v));
const tryOr = (f) => {
  try {
    return num(f());
  } catch (e) {
    return `throws`;
  }
};

function answers(it) {
  const c = () => copy(it);
  return {
    templateKnown: tt.templateByIndex(it.templateIndex) != null,
    lawKnown: law.lawTemplate(it.templateIndex) != null,
    baseValue: num(tt.itemBaseValue(c())),
    lawBaseValue: num(tt.itemBaseValue(c(), law.lawTemplate)),
    valueOf: num(tt.itemValueOf(c())),
    conditionPercentage: num(tt.conditionPercentage(c())),
    conditionShare: num(tt.conditionShare(c())),
    mint: (() => {
      const m = tt.mintCondition(c());
      return [num(m.maxCondition), num(m.currentCondition)];
    })(),
    worldTexture: tt.usesWorldTexture(c()),
    ammunition: tt.isAmmunition(c()),
    enchanted: inv.isEnchanted(c()),
    summoned: inv.isSummoned(c()),
    gold: inv.isGoldPieces(c()),
    stackable: inv.isStackable(c()),
    stackOpen: inv.stackOpen(c()),
    unitKg: num(inv.unitWeightInKg(c())),
    effectiveKg: num(inv.effectiveUnitWeightInKg(c())),
    weight: num(inv.itemWeight(c())),
    pieceKg3: num(inv.pieceKg(c(), 3)),
    handsBow: equipTable.getItemHands(c(), { bowLeftHand: true }),
    hands: equipTable.getItemHands(c(), { bowLeftHand: false }),
    wearable: equip.wearableItem(c()),
    slotEmpty: equip.getEquipSlot({ equip: equipTable.createEquipTable() }, c()),
    slotFull: equip.getEquipSlot({ equip: fullTable() }, c()),
    delay: equip.equipDelayFor(c()),
    bodyParts: equip.armorBodyParts(c()),
    armorValue: num(armor.itemArmorValue(c())),
    forbidden: CAREERS.map((k) => equip.isForbiddenEquip(k, c())),
    proficiency: equip.weaponProficiencyFlag(c()),
    broken: equip.isBrokenItem(c()),
    mayLeft: equip.mayHold(c(), 21),
    mayRight: equip.mayHold(c(), 19),
    weightString: tryOr(() => info.weightString(c())),
    damage: it.templateIndex == null ? null : info.weaponDamageRange(c()).map(num),
    armourMod: info.armourModString(c()),
    damageLine: info.itemDamageLine(c()),
    handsLine: info.itemHandsLine(c()),
    armourLine: info.itemArmourLine(c()),
    armorTypeLine: info.itemArmorTypeLine(c()),
    materialName: info.materialName(c()),
    conditionWord: info.conditionWord(c()),
    identified: known.itemIsIdentified(c()),
    foundSale: num(found.foundSalePercentage(c())),
    pieceStacks: piece.stacks(c()),
    count: piece.countOf(c()),
    stackKey: piece.stackKeyOf(c()),
    stackPower: piece.stackPowerOf(c()),
    print: piece.printOf(c()),
    shape: piece.printOf({ ...c(), name: undefined }),
    purse: piece.isPurse(c()),
    leafStacks: leafRowStacks(it.templateIndex),
    armorValues: (() => {
      const e = { armorValues: new Array(7).fill(100) };
      equip.updateEquippedArmorValues(e, c(), true);
      return e.armorValues;
    })(),
  };
}

const MUTATIONS = [
  (b) => b,
  (b) => ({ ...b, stackCount: (b.stackCount ?? 1) + 1 }),
  (b) => ({ ...b, material: (b.material ?? 0) + 1 }),
  (b) => ({ ...b, stolen: !b.stolen }),
  (b) => ({ ...b, locked: !b.locked }),
  (b) => ({ ...b, equipSlot: 3 }),
  (b) => ({ ...b, potent: 1 }),
  (b) => ({ ...b, foundCondition: (b.foundCondition ?? 0) + 1 }),
  (b) => ({ ...b, currentCondition: (b.currentCondition ?? 0) + 1 }),
];
function pairs(list) {
  const res = [];
  for (let k = 0; k < list.length; k++) {
    const a = list[k];
    const m = k % MUTATIONS.length;
    const b = k % 2 ? list[(k + 1) % list.length] : MUTATIONS[m](copy(a));
    res.push({ a: k, b, stacksWith: inv.stacksWith(copy(a), copy(b)), mend: num(tt.mendOrder(copy(a), copy(b))) });
  }
  return res;
}
// The pack's own moves over slices of the items: a stack joined, a piece taken for a use, the rounds counted, the
// hands a piece clears.
function packs(list) {
  const res = [];
  for (let k = 0; k + 12 <= list.length; k += 37) {
    const slice = list.slice(k, k + 12).map(copy);
    const added = slice.slice(0, 6);
    const front = k % 2 === 0;
    const into = (it) => inv.addItem(added, it, front ? 'front' : 'back');
    into(copy(slice[6]));
    into(copy(slice[0]));
    into({ ...copy(slice[1]), counterPaid: 7, counterValue: 3, counterBought: true });
    const g = slice[k % 12];
    const gets = [{}, { allowEnchantedItem: false, allowQuestItem: false }, { priorityToConjured: true }].map((o) => {
      const hit = inv.getItem(slice, g.group, g.templateIndex, o);
      return hit ? slice.indexOf(hit) : -1;
    });
    const arrows = slice.map((it, i) => ({ ...it, group: i % 3 ? 'Weapons' : it.group, templateIndex: i % 2 ? 131 : 561 }));
    const conj = inv.getItem(arrows, 'Weapons', 131, { priorityToConjured: true, allowQuestItem: false });
    res.push({
      from: k,
      front,
      added,
      gets,
      conjured: conj ? arrows.indexOf(conj) : -1,
      arrows,
      ammo: [inv.ammoCountFor(arrows, { templateIndex: 129 }), inv.ammoCountFor(arrows, { templateIndex: 560 })],
      leavers: slice.map((it) => [equip.wearLeavers({ equip: equipTable.createEquipTable() }, copy(it)), equip.wearLeavers({ equip: fullTable() }, copy(it))]),
    });
  }
  return res;
}
function lists(list) {
  const res = [];
  for (let k = 0; k + 10 <= list.length; k += 37) {
    const slice = list.slice(k, k + 10).map(copy);
    const gold = k % 3 === 0 ? undefined : k * 7;
    res.push({ from: k, gold: gold ?? null, total: num(inv.totalWeight(slice)), carried: num(inv.carriedWeight({ items: slice, goldPieces: gold })) });
  }
  return res;
}

const RRI_KEYS = ['Enabled', 'bandaging', 'weaponBalance', 'newWeapons', 'newArmor'];
const switches = () => Object.fromEntries(RRI_KEYS.map((k) => [k, modSetting(rri.RRI_VENDOR, k) === true]));
function tables() {
  const idx = Array.from({ length: 2101 }, (_, i) => i);
  return {
    weaponMin: idx.map((i) => weapons.weaponMinDamage(i)),
    weaponMax: idx.map((i) => weapons.weaponMaxDamage(i)),
    weaponSkill: idx.map((i) => weapons.weaponSkillUsed(i)),
    templateGroups: rows.map((t) => law.templateGroups(t.index)),
    templateFor: Object.fromEntries(Object.entries(GROUP_TEMPLATE_INDICES).map(([g, l]) => [g, l.map((_, j) => tt.templateFor(g, j)?.index ?? null)])),
  };
}

const configs = {};
// The answers the mod's switches can move; the rest are asked once, under the client's default.
const MOD_MOVED = ['baseValue', 'lawBaseValue', 'valueOf', 'mint', 'stackable', 'unitKg', 'effectiveKg', 'weight', 'pieceKg3', 'handsBow', 'hands', 'wearable', 'slotEmpty', 'slotFull', 'delay', 'bodyParts', 'armorValue', 'forbidden', 'proficiency', 'mayLeft', 'mayRight', 'weightString', 'damage', 'armourMod', 'damageLine', 'armourLine', 'armorTypeLine', 'armorValues'];
// One array an answer, the items' order: the fixture stays small with no key written per item.
const columns = (rows) => Object.fromEntries(Object.keys(rows[0]).map((k) => [k, rows.map((r) => r[k])]));
const only = (o, keys) => Object.fromEntries(keys.map((k) => [k, o[k]]));
function run(name, keys = null) {
  configs[name] = {
    switches: switches(),
    cases: columns(items.map((it) => (keys ? only(answers(it), keys) : answers(it)))),
    pairs: keys ? columns(pairs(items).map((p) => ({ stacksWith: p.stacksWith }))) : columns(pairs(items)),
    lists: lists(items),
    packs: keys ? [] : packs(items),
    tables: tables(),
  };
}
run('rriOn');
for (const k of RRI_KEYS) setModSetting(rri.RRI_VENDOR, k, false);
tt.registerTemplateOverrides([]);
run('rriOff', MOD_MOVED);
writeFileSync(join(out, 'cases.json'), JSON.stringify({ items, configs }));

// ---- the plain tables, under no mod -------------------------------------------------------------------------------
const WEIGHTS = [0, 0.1, 0.25, 0.3, 1, 1.13, 2.5, 3.7, 10, 600, 0.125, 7.875];
const MATS = [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
const ARMORS = [...ARMOR_MATS, 0x101, 0x1ff];
const fixedNums = [0, 1, -1, 0.5, 1.5, 2.5, -2.5, 0.125, 0.375, 1.005, 123.456, 1e21, 1e-7, 1.5e-7, 123e-20, 2 ** 53, 1 / 3, 99.995, 0.045, -0.125, 1e300, 5e-324, 6.02e23, 0.1 + 0.2];
writeFileSync(
  join(out, 'tables.json'),
  JSON.stringify({
    weightForMaterial: WEIGHTS.map((w) => MATS.map((m) => weapons.weightForMaterial(w, m))),
    leatherWeight: WEIGHTS.map((w) => inv.leatherWeight(w)),
    weights: WEIGHTS,
    mats: MATS,
    armors: ARMORS,
    materialArmorValue: ARMORS.map((m) => armor.materialArmorValue(m)),
    plateMetal: ARMORS.map((m) => armor.plateMetal(m)),
    familyOfNative: ARMORS.map((m) => armor.familyOfNative(m)),
    clampArmorVariant: Array.from({ length: 14 }, (_, k) => 100 + k).map((t) => ARMORS.map((m) => Array.from({ length: 9 }, (_, v) => armor.clampArmorVariant(t, m, v - 1)))),
    weaponMaterialModifier: MATS.map((m) => weapons.weaponMaterialModifier(m)),
    weaponToHit: MATS.map((m) => weapons.weaponToHit(m)),
    materialValue: [1, 7, 25, 150].map((p) => MATS.map((m) => tt.materialValue(p, m))),
    canHold: [
      [10, 1.5, 100, 20], [10, 0, 100, 20], [500, 0.0025, 100, 99.99], [3, 2, 10, 15], [50, 0.1, 0.25, 0], [7, 0.00124, 1, 0.5],
    ].map((a) => [...a, inv.canHoldAmount(...a)]),
    gpUnits: WEIGHTS.map((w) => inv.weightInGPUnits(w)),
    numbers: fixedNums.map((x) => [x, String(x), x.toFixed(2), JSON.stringify(x)]),
    keyOf: [['p', '{}'], ['s', 'Weapons|131|0|0|0|'], ['p', 'Ünïcode ✓ 😀'], ['s', '']].map(([k, t]) => [k, t, keyOf(k, t)]),
    lootStackMax: loot.LOOT_STACK_MAX,
    lootListMax: loot.LOOT_LIST_MAX,
    groupByClass: loot.ITEM_GROUP_NAME_BY_CLASS,
    freeFields: [...piece.PIECE_FREE_FIELDS],
    goldIntMax: law.GOLD_INT_MAX,
    slotForBodyPart: [-1, 0, 1, 2, 3, 4, 5, 6, 7].map((p) => equip.slotForBodyPart(p)),
    armorVariant: [102, 104, 103, 108, 107].map((t) => [0, 1, 2, 3, null].map((f) => [0, 2, 5].map((r) => armor.armorVariant(t, f, r)))),
    armorArchive: [['male', 0], ['male', 2], ['female', 3], ['female', 1]].map(([g, m]) => armor.armorArchive(g, m)),
  }),
);

// ---- the powers' lines (itemPowers.js magicPowersLines) ------------------------------------------------------------
// The names the lines read: the catalogue's spell and soul names by param, the skills' (English). A spell's
// SPELLS.STD name comes first in the game; no ARENA2 is loaded here, so the catalogue answers, as it does there too
// for every spell the registry lacks.
const PARAM_KEYS = ['CastWhenUsed', 'CastWhenHeld', 'CastWhenStrikes', 'SoulBound'];
const names = {
  params: Object.fromEntries(PARAM_KEYS.map((k) => [k, catalogue.enchantmentParamValues(k).map((v, i) => [v, catalogue.enchantmentParams(k)[i] ?? ''])])),
  skills: [...SKILL_NAMES],
};
writeFileSync(join(out, 'powers.json'), JSON.stringify(names));
const lines = (id) => [`Line ${id}`, { text: `Second ${id}` }, '', { text: '' }, 7];
const powerCases = [];
for (let k = 0; k < 600; k++) {
  const n = int(0, 4);
  const ench = Array.from({ length: n }, () => ({ type: maybe(0.05) ? pick([-1, 65535, 27, 40]) : int(0, 26), param: maybe(0.9) ? int(0, 60) : pick([-1, 200, 1.5]) }));
  if (maybe(0.03)) ench.push(null);
  const item = { group: 'Weapons', templateIndex: 120, enchantments: ench };
  if (maybe(0.1)) item.soulBoundReleased = true;
  if (maybe(0.08)) {
    item.artifact = true;
    if (maybe(0.8)) item.artifactIndexBitfield = int(0, 45);
  }
  if (maybe(0.03)) delete item.enchantments;
  const identified = maybe(0.9);
  powerCases.push({ item, identified, lines: powers.magicPowersLines(item, { identified, lines }) });
}
writeFileSync(join(out, 'powers-cases.json'), JSON.stringify({ cases: powerCases, gsVitItems: GS_VIT_ITEMS }));
