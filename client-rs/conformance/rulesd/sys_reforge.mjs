// reforge.js and enchantmentCatalogue.js's pickers against crates/dfo-rulesd systems::reforge and
// systems::enchant_catalogue: the prices and refusals, every press made on a payer (salvage, hone, reforge, the gems'
// setting, unsetting and extraction), the purse's payment, and the Item Maker's primary and secondary pickers.
import { rulesdCases, mulberry32 } from './cases.mjs';
await import('../items/boot.mjs');
const src = '../../../src/';
const F = await import(`${src}systems/reforge.js`);
const R = await import(`${src}systems/loot/lootRarity.js`);
const C = await import(`${src}systems/enchantmentCatalogue.js`);
const { setPref } = await import(`${src}systems/uiPrefs.js`);
const { setItemFields } = await import(`${src}systems/item/itemTemplates.js`);
const { welkyndShards } = await import(`${src}systems/gate/gateSpoils.js`);
const { mintGem } = await import(`${src}systems/gems.js`);
const { totalGoldAmount, deductGold } = await import(`${src}systems/court.js`);

setPref(R.LOOT_RARITY_KEY, true);
const c = rulesdCases();
const d = rulesdCases();
const r = mulberry32(31);
const pick = (a) => a[Math.floor(r() * a.length)];
const clone = (x) => structuredClone(x);
// the wearer's fold again (equip.js's listeners) writes the host's mods on the payer: the host's, not the press's
const strip = (p) => { for (const k of ['_mods', '_enchantMods', 'maxMagickaModifier']) delete p[k]; return p; };

// ---- the pieces ----------------------------------------------------------------------------------------------------
const range = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => a + i);
const corpus = [];
for (const ti of range(113, 130)) corpus.push({ group: 'Weapons', templateIndex: ti, material: pick([0, 3, 6]) });
for (const ti of range(102, 112)) corpus.push({ group: 'Armor', templateIndex: ti, material: pick([0, 256, 515]) });
for (const ti of range(133, 140)) corpus.push({ group: 'Jewellery', templateIndex: ti });
const GEMS = R.ALL_GEM_IDS;
let seed = 1;
function piece() {
  const it = setItemFields(clone(pick(corpus)));
  const tier = pick(['magic', 'magic', 'rare', 'rare', 'legendary', null]);
  if (tier) R.applyRarity(it, tier, mulberry32(seed++));
  if (it.rarity === 'legendary' && r() < 0.5) it.exalted = true;
  it.isIdentified = r() < 0.85;
  if (r() < 0.15) it.equipSlot = 1;
  if (r() < 0.1) it.locked = true;
  if (r() < 0.05) it.questItem = true;
  if (r() < 0.08) it.provenance = '0123456789abcdef';
  if (r() < 0.04) it.bound = true;
  if (r() < 0.25) it.honed = Math.floor(r() * 3);
  if (r() < 0.25) it.reforges = Math.floor(r() * 3);
  if (r() < 0.04) it.rarity = pick(['aetheric', 'gilded', 'artifact']);
  if (r() < 0.06) it.magic = true;
  if (r() < 0.08) {
    it.cursed = { type: 'ItemDeteriorates', param: 1 };
    it.enchantments = [{ type: 'ItemDeteriorates', param: 1 }, ...(r() < 0.5 ? [{ type: 'PotentVs', param: 0 }] : [])];
  }
  if (r() < 0.7) {
    it.sockets = Array.from({ length: 1 + Math.floor(r() * 3) }, () => (r() < 0.5 ? 'empty' : pick(GEMS)));
    if (r() < 0.3) it.socketBought = [[0, pick([120, null, 7.5])]];
  }
  return it;
}
function stone(id) {
  const g = mintGem(id);
  if (r() < 0.5) g.stackCount = 1 + Math.floor(r() * 3);
  if (r() < 0.2) { g.counterBought = true; if (r() < 0.6) g.counterPaid = pick([300, 12.5]); }
  if (r() < 0.07) g.locked = true;
  if (r() < 0.05) g.questItem = true;
  return g;
}
function payer() {
  const items = Array.from({ length: 2 + Math.floor(r() * 4) }, piece);
  for (let k = 1 + Math.floor(r() * 2); k > 0; k--) {
    const s = welkyndShards(1 + Math.floor(r() * 30));
    if (r() < 0.15) s.locked = true;
    if (r() < 0.1) s.equipSlot = 3;
    items.splice(Math.floor(r() * (items.length + 1)), 0, s);
  }
  for (let k = Math.floor(r() * 3); k > 0; k--) items.splice(Math.floor(r() * (items.length + 1)), 0, stone(pick(GEMS)));
  if (r() < 0.4) items.push({ group: 'UselessItems2', templateIndex: 275, value: pick([500, 3000, 20000]) });
  return { items, goldPieces: pick([0, 40, 900, 4000, 30000, 30000, 90000]) };
}
const pieces = (p) => p.items.map((it, i) => i).filter((i) => p.items[i].group !== 'Gems' && p.items[i].templateIndex !== 275);

c.add('shardMint', [], welkyndShards(1));
for (let n = 0; n < 70; n++) {
  const it = piece();
  c.add('prices', [it], {
    salvage: F.salvageShards(it), refusal: F.salvageRefusal(it), reforge: F.reforgePrice(it), hone: F.honePrice(it),
    target: F.imbueTarget(it), imbue: F.imbuePrice(it), extract: F.extractPrice(it), extract1: F.extractPrice(it, 1),
    gem: R.socketGem(it),
  });
}
for (let n = 0; n < 150; n++) {
  const p = payer();
  const ats = pieces(p);
  const at = pick(ats);
  const it = p.items[at];
  const idx = r() < 0.7 && it.affixes?.length ? Math.floor(r() * it.affixes.length) : pick([0, 1, 2, 3, 1.5]);
  const sock = pick([null, null, 0, 1, 2]);
  const held = p.items.filter((x) => R.gemKindOf(x)).map((x) => R.gemKindOf(x));
  const gem = held.length && r() < 0.7 ? pick(held) : pick([...GEMS, 'nope']);
  c.add('refusals', [clone(p), at, idx, sock, gem], {
    reforge: F.reforgeRefusal(it, idx, p), hone: F.honeRefusal(it, idx, p), imbue: F.imbueRefusal(it, p),
    set: F.setGemRefusal(it, gem, p, sock), unset: F.unsetGemRefusal(it, sock), extract: F.extractGemRefusal(it, p, sock),
    gems: F.gemsHeld(p.items), salvageable: F.salvageable(p.items).map((x) => p.items.indexOf(x)),
    total: totalGoldAmount(p),
  });
  const press = n % 7;
  const before = clone(p);
  const s = 1000 + n;
  let out;
  if (press === 0) out = F.honePiece(it, idx, p, mulberry32(s));
  else if (press === 1) out = F.reforgePiece(it, idx, p, mulberry32(s));
  else if (press === 2) {
    const h = p.items.findIndex((x) => R.gemKindOf(x) === gem);
    const from = h >= 0 && r() < 0.6 ? h : null;
    out = F.setGemPiece(it, gem, p, sock, { from: from == null ? null : p.items[from] });
    c.add('setGem', [before, at, gem, sock, from], { out, payer: strip(p) });
    continue;
  } else if (press === 3) out = F.unsetGemPiece(it, p, sock);
  else if (press === 4) out = F.extractGemPiece(it, p, sock);
  else if (press === 6) out = F.imbuePiece(it, p, mulberry32(s));
  else {
    const chosen = Array.from({ length: 1 + Math.floor(r() * 4) }, () => pick(ats));
    const objs = chosen.map((i) => p.items[i]);
    const done = F.salvageMany(objs, { items: p.items });
    c.add('salvageMany', [before, chosen], {
      count: done.count, shards: done.shards, refused: done.refused.map((x) => [chosen[objs.indexOf(x.item)], x.reason]), payer: strip(p),
    });
    continue;
  }
  c.add(['hone', 'reforge', '', 'unsetGem', 'extract', '', 'imbue'][press], [before, at, idx, sock, s], { out, payer: strip(p) });
}
for (let n = 0; n < 60; n++) {
  const p = payer();
  const amount = pick([0, -5, NaN, 30, 160, 2500, 40000, 0.5]);
  const before = clone(p);
  const owed = deductGold(p, amount);
  c.add('pay', [before, amount], { owed, payer: p });
}

// ---- the Item Maker's pickers ----------------------------------------------------------------------------------------
const TYPES = C.enchantmentTypes();
for (const t of TYPES) d.add('labels', [t], C.enchantmentParams(t));
d.add('kinds', [], { types: TYPES, powers: C.powerTypes(), sides: C.sideEffectTypes(), values: TYPES.map(C.enchantmentParamValues) });
for (const t of [...TYPES, 'Nope'])
  for (const p of [undefined, -1, 0, 1, 2, 5, 12, 42, 43, 1.5]) {
    d.add('settings', [t, p ?? null], C.enchantmentSettings(t, p));
    d.add('forced', [t, p ?? null], C.forcedEnchantments(t, p));
  }
const SOULS = [null, [], [3], [3, 9, 22], [21, 26, 31, 0], range(0, 42)];
function row() {
  const t = pick(TYPES);
  const s = C.enchantmentSettings(t, pick(C.enchantmentParamValues(t)));
  if (r() < 0.1) s.parentEnchantment = 'SoulBound:3';
  return s;
}
const list = () => Array.from({ length: Math.floor(r() * 5) }, row);
for (let n = 0; n < 100; n++) {
  const powers = list(), sides = list(), souls = pick(SOULS), sel = r() < 0.5;
  const t = pick(TYPES), p = pick(C.enchantmentParamValues(t));
  const g = pick(['Weapons', 'Armor', null]);
  d.add('pickerList', [sel, g, powers, sides, souls], C.primaryPickerList(sel, { item: g ? { group: g } : null, powers, sideEffects: sides, souls }));
  d.add('primary', [t, powers, sides, sel, souls], C.primaryPick(t, { powers, sideEffects: sides, selectingPowers: sel, souls }));
  d.add('pick', [t, p, powers, sides], C.pickEnchantment(t, p, { powers, sideEffects: sides }));
  const q = r() < 0.5 ? undefined : pick([0, 1, 5, 2]);
  d.add('exclusive', [t, [...powers, ...sides], q ?? null], C.isExclusiveTo(t, [...powers, ...sides], q));
  const all = [...powers, ...sides];
  const victim = all.length ? pick(all) : row();
  d.add('remove', [all, victim.key, victim.parentEnchantment ?? 0], C.removeEnchantment(all, victim.key, victim.parentEnchantment ?? 0));
}
for (let soul = 0; soul < 43; soul++) {
  const powers = Array.from({ length: soul % 9 }, row);
  d.add('pick', ['SoulBound', soul, powers, []], C.pickEnchantment('SoulBound', soul, { powers, sideEffects: [] }));
}
console.log(`sys_reforge: ${c.write('sys_reforge.json')} cases, ${d.write('sys_enchant_catalogue.json')} picker cases`);

// ---- the crafts' rules (itemActs.js CRAFT_RULES) -------------------------------------------------------------------
const { CRAFT_RULES } = await import(`${src}systems/item/itemActs.js`);
const { setActPlaces } = await import(`${src}systems/actPlace.js`);
setActPlaces((at) => ({ inn: { kind: 'interior', regionIndex: 17 }, yard: { kind: 'exterior', regionIndex: 17 } })[at] ?? null);
const e = rulesdCases();
const hex = () => Array.from({ length: 64 }, () => '0123456789abcdef'[Math.floor(r() * 16)]).join('');
const LEG = R.LEGENDARIES.map((x) => x.id);
const { templateGroups } = await import(`${src}systems/item/itemLaw.js`);
const { createSurvivalItem } = await import(`${src}systems/survival/items.js`);
const { POTION_RECIPES } = await import(`${src}systems/potions.js`);
const { FLETCH_TEMPLATES } = await import(`${src}systems/fletching.js`);
const { BAG_TEMPLATE } = await import(`${src}net/bagLaw.js`);
const plain = (t) => setItemFields({ group: templateGroups(t)[0], templateIndex: t });
const FOODS = [535, 538, 536, 531, 532];
const KINDS = ['hone', 'reforge', 'gemSet', 'gemUnset', 'gemExtract', 'curseLift', 'imprint', 'salvage', 'imbue', 'fletch', 'potionMix', 'cook'];
for (let n = 0; n < 240; n++) {
  const p = payer();
  p.items.forEach((it, i) => { if (r() < 0.95) it.uid = `u${i}`; });
  const k = n < 96 ? KINDS[n % KINDS.length] : pick(KINDS);
  // the other lists, and what the fletch, the mix and the cook take from them
  const lists = ['items', 'wagonItems', 'bagItems'];
  if (r() < 0.6) p.wagonItems = [];
  if (r() < 0.6) p.bagItems = [];
  if (r() < 0.6) p.items.push({ group: 'UselessItems2', templateIndex: BAG_TEMPLATE });
  const into = () => p[pick(lists.filter((l) => p[l]))];
  const extra = {};
  if (k === 'fletch') {
    let last = null;
    for (let j = 1 + Math.floor(r() * 2); j > 0; j--) {
      const w = plain(pick([...FLETCH_TEMPLATES, 535]));
      if (r() < 0.4) w.stackCount = 2 + Math.floor(r() * 3);
      if (r() < 0.08) w.questItem = true;
      const l = pick(lists.filter((x) => p[x]));
      p[l].push(w);
      last = [l, w.templateIndex];
    }
    extra.w = r() < 0.75 ? 'iwb'[lists.indexOf(last[0])] : pick(['i', 'w', 'b']);
    extra.t = r() < 0.8 ? last[1] : pick([...FLETCH_TEMPLATES, 535]);
  }
  if (k === 'potionMix') {
    const rec = pick(POTION_RECIPES);
    const units = rec.ingredients.map((t) => [t, templateGroups(t)[0]]);
    if (r() < 0.15) units.push([pick([3, 7]), 'PlantIngredients1']);
    for (const [t] of units) if (r() < 0.9) { const x = plain(t); if (r() < 0.1) x.enchantments = [{ type: 'PotentVs', param: 0 }]; into().push(x); }
    extra.c = r() < 0.1 ? units.slice(1) : units;
  }
  if (k === 'cook') {
    for (let j = 1 + Math.floor(r() * 2); j > 0; j--) {
      const f = createSurvivalItem(pick(FOODS), { foodStage: Math.floor(r() * 4), stackCount: 1 + Math.floor(r() * 3) });
      (r() < 0.6 ? p.items : (p.bagItems ??= [])).push(f);
    }
    const f = pick([...p.items, ...(p.bagItems ?? [])].filter((x) => FOODS.includes(x.templateIndex)));
    extra.t = f.templateIndex;
    extra.g = f.group;
    extra.s = r() < 0.85 ? (f.foodStage ?? 0) : 3;
    extra.w = r() < 0.8 ? (p.items.includes(f) ? 'i' : 'b') : pick(['i', 'b']);
  }
  const at = pick(pieces(p));
  const it = p.items[at];
  const a = { r: r() < 0.93 ? hex() : 'nope', u: r() < 0.9 ? it.uid : 'u99' };
  if (k === 'hone' || k === 'reforge') a.x = it.affixes?.length && r() < 0.8 ? Math.floor(r() * it.affixes.length) : pick([0, 1, 9]);
  if (k.startsWith('gem') && r() < 0.5) a.x = pick([0, 1, 2]);
  if (k === 'gemSet') { const h = p.items.map((x) => R.gemKindOf(x)).filter(Boolean); a.g = h.length && r() < 0.8 ? pick(h) : pick(GEMS); }
  if (k === 'curseLift' && r() < 0.7) {
    it.cursed = { type: 'ItemDeteriorates', param: 1 };
    it.enchantments = [{ type: 'ItemDeteriorates', param: 1 }];
    if (!it.rarity) it.rarity = 'magic';
  }
  if (k === 'imprint') {
    if (r() < 0.5) it.rarity = 'rare';
    a.x = pick([...LEG.slice(0, 12), 'nope']);
    a.cx = { legendary: Object.fromEntries(LEG.slice(0, 12).filter(() => r() < 0.6).map((id) => [id, 1])) };
  }
  Object.assign(a, extra);
  // the seat the act names: an interior, the street, a seat no reader places (the gate a placed craft is refused at)
  if (r() < 0.2) a.at = pick(['inn', 'yard', 'nowhere']);
  if (k === 'salvage') a.u = Array.from({ length: 1 + Math.floor(r() * 3) }, () => p.items[pick(pieces(p))].uid ?? 'u98');
  const before = clone(p);
  const out = CRAFT_RULES[k](p, a);
  e.add('craft', [k, before, a], { out, payer: strip(p) });
}
console.log(`sys_item_acts: ${e.write('sys_item_acts.json')} cases`);

// ---- the Item Maker's enchant (itemActs.js CRAFT_RULES.enchant) ---------------------------------------------------
// The payer holds no equip table (the JS makes an empty one on the unequip's first ask): it is stripped with the rest.
// The random cases hold no stack; the cases after the loop split stacks through the real splitStack.
const { enumerateFilledTraps } = await import(`${src}systems/mysticism.js`);
const { stackKeyOf } = await import(`${src}net/realm/pieceBook.js`);
const g = rulesdCases();
const trap = (soul) => ({ group: 'MiscItems', templateIndex: 274, trappedSoulType: soul });
for (let n = 0; n < 240; n++) {
  const on = n % 4 !== 3;
  setPref(R.LOOT_RARITY_KEY, on);
  const p = payer();
  // the last twenty pay from letters of credit ahead of the piece: the first is spent whole and leaves the pack
  if (n >= 220) {
    p.goldPieces = 0;
    p.items.unshift({ group: 'UselessItems2', templateIndex: 275, value: 1 }, { group: 'UselessItems2', templateIndex: 275, value: 500000 });
  }
  for (let k = Math.floor(r() * 4); k > 0; k--) p.items.splice(Math.floor(r() * (p.items.length + 1)), 0, trap(pick([3, 7, 0, 3])));
  p.items.forEach((it, i) => { if (r() < 0.95) it.uid = `e${i}`; });
  const at = pick(pieces(p).filter((i) => p.items[i].templateIndex !== 274));
  const it = p.items[at];
  const souls = enumerateFilledTraps(p.items);
  const picks = [];
  const powers = [];
  const sideEffects = [];
  for (let j = n < 20 ? 3 : Math.floor(r() * 4); j > 0; j--) {
    const w = r() < 0.7 ? 0 : 1;
    const list = C.primaryPickerList(w === 0, { item: it, powers, sideEffects, souls });
    if (!list.length) break;
    const type = pick(list);
    const pp = C.primaryPick(type, { powers, sideEffects, selectingPowers: w === 0, souls });
    let param = pp?.kind === 'add' ? pp.settings?.param : pp?.options?.length ? pick(pp.options).param : -1;
    if (r() < 0.05) param = pick([99, '3', null]);
    picks.push([type, param, w]);
    if (pp?.kind === 'add') (w === 0 ? powers : sideEffects).push(pp.settings);
    else {
      const got = C.pickEnchantment(type, param, { powers, sideEffects });
      if (got?.kind === 'add') { (w === 0 ? powers : sideEffects).push(got.settings); powers.push(...got.powers); sideEffects.push(...got.sideEffects); }
    }
  }
  if (r() < 0.04) picks.push(['Nope', 0, 0]);
  const a = { r: r() < 0.93 ? hex() : 'nope', u: r() < 0.92 ? it.uid : 'u99', e: r() < 0.03 ? 'nope' : picks };
  if (r() < 0.08) { delete a.u; a.k = r() < 0.5 ? stackKeyOf(it) : 'nope'; }
  if (r() < 0.4) a.d = pick([0, 10, 20, 25]);
  if (r() < 0.5) a.m = pick([0, 1440.5, 98765]);
  if (r() < 0.4) a.nm = pick(['', 'Moonfang', 'Ashen Ward']);
  if (r() < 0.2) a.at = pick(['inn', 'yard', 'nowhere']);
  const before = clone(p);
  const out = CRAFT_RULES.enchant(p, a);
  delete p.equip;
  g.add('enchant', [before, a, on], { out, payer: strip(p) });
}
// The piece held by identity: a letter of credit the payment spends (whole, so the JS enchants a piece the pack no
// longer holds; or in part, so it stays), and stacks split through the real splitStack after the gold is spent. The
// fourth arg is the part splitStack mints from the held stack (null for no stack), which the Rust host hands back.
{
  const { splitStack } = await import(`${src}systems/inventory.js`);
  setPref(R.LOOT_RARITY_KEY, true);
  const letter = (uid, value, extra = {}) => ({ group: 'UselessItems2', templateIndex: 275, value, uid, ...extra });
  const blade = { group: 'Weapons', templateIndex: 113, uid: 'w1' };
  const ring = (n) => ({ group: 'Jewellery', templateIndex: 133, uid: 'r1', stackCount: n });
  const e = [['FeatherWeight', -1, 0], ['HealthLeech', 0, 1]];
  const packs = [
    ['L1', [blade, letter('L1', 1)], 999],
    ['L1', [letter('L1', 1), letter('L2', 500000), blade], 0],
    ['L2', [letter('L1', 1), letter('L2', 500000), blade], 0],
    ['r1', [ring(3), blade], 90000],
    ['r1', [letter('L1', 300), ring(3), letter('L2', 500000)], 0],
    ['r1', [ring(2), letter('L1', 500000)], 0],
    ['L1', [letter('L1', 1, { stackCount: 3 }), blade], 10],
    ['L1', [letter('L1', 500000, { stackCount: 3 }), blade], 0],
    ['L1', [blade, letter('L0', 1), letter('L1', 2, { stackCount: 2 }), letter('L2', 500000)], 0],
  ];
  for (const [u, items, goldPieces] of packs) {
    for (const byKey of [false, true]) {
      const p = clone({ items, goldPieces });
      const held = p.items.find((x) => x.uid === u);
      const a = { r: 'f'.repeat(64), e };
      if (byKey && (held.stackCount ?? 1) > 1) a.k = stackKeyOf(held);
      else if (byKey) continue;
      else a.u = u;
      const copy = clone(p);
      const part = (held.stackCount ?? 1) > 1 ? clone(splitStack(copy.items, copy.items.find((x) => x.uid === u), 1)) : null;
      const before = clone(p);
      const out = CRAFT_RULES.enchant(p, a);
      delete p.equip;
      g.add('enchant', [before, a, true, part], { out, payer: strip(p) });
    }
  }
}
setPref(R.LOOT_RARITY_KEY, true);
console.log(`sys_item_enchant: ${g.write('sys_item_enchant.json')} cases`);
