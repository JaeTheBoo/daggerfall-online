// Item naming (client-rs/crates/dfo-items naming and namefilter) against the JS: the tables naming reads as data
// (names.json) and the JS's answers (cases.json) - the name filter over a few thousand texts, an item's names over a few
// thousand records, and a painting's draws off DFRandom over made-up PAINT.DAT records and TEXT.RSC variant counts.
// Every name here is the JS's own data; nothing comes from ARENA2, and nothing from lootLevelGate.js. English only:
// the default locale reads no table, so every localized lookup answers its English fallback.
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const boot = await import('./items/boot.mjs');
const src = '../../src/';
const nf = await import(`${src}net/nameFilter.js`);
const info = await import(`${src}systems/item/itemInfo.js`);
const settings = await import(`${src}systems/settings/settings.js`);
const dfr = await import(`${src}formats/dfRandom.js`);
const { dfRandPick } = await import(`${src}formats/textRsc.js`);
const { BOOK_ID_TITLES } = await import(`${src}systems/booksData.js`);
const portBooks = await import(`${src}systems/portBooks.js`);
const { ENEMY_NAMES } = await import(`${src}characters/enemy/enemyBasics.js`);
const { ILIAC_CARDS } = await import(`${src}net/iliac/iliacCards.js`);
const { WAGON_KINDS } = await import(`${src}systems/wagon/wagonKinds.js`);
const potions = await import(`${src}systems/potions.js`);
const { GROUP_TEMPLATE_INDICES } = await import(`${src}systems/item/itemTemplatesData.js`);
const tt = await import(`${src}systems/item/itemTemplates.js`);
const { ARMOR_MATERIAL } = await import(`${src}systems/armorMaterials.js`);
const { makerMark, MAKER_MAX } = await import(`${src}net/recipeLaw.js`);

boot.rriOn();
const out = join(dirname(fileURLToPath(import.meta.url)), 'fixtures', 'itemnames');
mkdirSync(out, { recursive: true });

// ---- the tables -----------------------------------------------------------------------------------------------------
// normaliseName one code point at a time: NFKD, lower case and the leet map work code point by code point, and only
// a-z survive, so a text's normal form is its code points' folds joined (checked over the corpus below).
const fold = [];
const cats = [];
const catOf = (ch) => (/\p{L}/u.test(ch) ? 'L' : /\p{M}/u.test(ch) ? 'M' : /\p{N}/u.test(ch) ? 'N' : null);
for (let cp = 0; cp <= 0x10ffff; cp++) {
  if (cp >= 0xd800 && cp <= 0xdfff) continue;
  const ch = String.fromCodePoint(cp);
  const f = nf.normaliseName(ch);
  if (f) fold.push([cp, f]);
  const c = catOf(ch);
  const last = cats[cats.length - 1];
  if (c && last && last[2] === c && last[1] === cp - 1) last[1] = cp;
  else if (c) cats.push([cp, cp, c]);
}
const data = {
  fold,
  cats,
  crude: nf.CRUDE,
  slurs: nf.SLURS,
  impersonation: nf.IMPERSONATION,
  anywhere: nf.ANYWHERE,
  innocent: nf.INNOCENT,
  books: [...BOOK_ID_TITLES].map(([id, title]) => [id, title]),
  portBooks: portBooks.PORT_BOOK_IDS.map((id) => [id, portBooks.portBookTitle(id)]),
  enemies: ENEMY_NAMES,
  cards: ILIAC_CARDS.map((c) => [c.id, c.name]),
  wagons: Object.fromEntries(Object.entries(WAGON_KINDS).map(([k, w]) => [k, w.name])),
  potions: potions.potionRecipeKeys().map((k) => [k, potions.potionRecipeByKey(k).displayName]),
  makerMax: MAKER_MAX,
};
writeFileSync(join(out, 'names.json'), JSON.stringify(data));

// ---- a seeded draw for the cases ------------------------------------------------------------------------------------
let s = 0x9e3779b9;
const rnd = () => {
  s = (s + 0x6d2b79f5) >>> 0;
  let t = s;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const pick = (a) => a[Math.floor(rnd() * a.length)];

// ---- the name filter -------------------------------------------------------------------------------------------------
const plain = ['hello', 'sword', 'assassin', 'classic', 'scunthorpe', 'Dickens', 'titanic', 'cocktail', 'passion', 'grass', 'the', 'Silverthorn', 'Mithril', 'Longsword', 'of', 'Daggerfall', 'shitake', 'therapist', 'moderation', 'servers'];
const words = [...nf.CRUDE, ...nf.SLURS, ...nf.IMPERSONATION, ...nf.INNOCENT, ...nf.ANYWHERE.flatMap((g) => g.words), ...plain];
const leet = { o: '0', i: '1', e: '3', a: '4', s: '5', g: '9', t: '7', b: '8', l: '£', c: '(' };
const accent = { a: 'á', e: 'é', i: 'í', o: 'ö', u: 'ü', c: 'ç', n: 'ñ' };
const twist = (w) => {
  switch (Math.floor(rnd() * 12)) {
    case 0: return w.toUpperCase();
    case 1: return [...w].map((c) => (rnd() < 0.5 && leet[c]) || c).join('');
    case 2: return [...w].join(pick([' ', '.', '-', '_', ' . ']));
    case 3: return w.replace(/[aeiou]/, (c) => c.repeat(2 + Math.floor(rnd() * 3)));
    case 4: return pick(['the', 'x', '_', '12', 'xx', '']) + w + pick(['s', 'ing', 'er', 'the', '_x', '99', 'ies', 'z', 'y', '']);
    case 5: return [...w].map((c) => (rnd() < 0.5 && accent[c]) || c).join('');
    case 6: return [...w].map((c) => String.fromCodePoint(c.codePointAt(0) + 0xfee0)).join('');
    case 7: return [...w].map((c) => (/[a-z]/.test(c) ? String.fromCodePoint(0x1d41a + c.charCodeAt(0) - 97) : c)).join('');
    case 8: return [...w].map((c) => c + (rnd() < 0.3 ? '́' : '')).join('');
    case 9: return pick(['!', '|', '(', '<', '+', '@', '"']) + w + pick(['!', '|', '+', '?', '']);
    case 10: return w.replace('a', 'а');
    default: return w;
  }
};
const texts = ['', ' ', '    ', 'a', 'A b c', 'f u c k', 'f.u.c.k off', 'n i g g e r', 's h i t head', 'what the fuuuuck', '😀 fuck 😀', '﻿fuck　', 'ﬀuck', 'ⓕⓤⓒⓚ', '¹²³', 'Hello there, friend!', 'snigger', 'cocky cock', 'nigga2', '1234', '١٢٣', '!ass!', '+tit+', 'a s s', 'a s s h o l e x', 'Ⅻ', 'Silverthorn', '%it of Fire', "Soldier's %it", 'k y s', 'b i t c h e s'];
for (const w of words) texts.push(w, twist(w), twist(w));
for (let i = 0; i < 1500; i++) {
  const n = 1 + Math.floor(rnd() * 5);
  texts.push(Array.from({ length: n }, () => twist(pick(words))).join(pick([' ', ', ', '  ', '-', ''])));
}
const filter = texts.map((t) => {
  const flat = nf.normaliseName(t);
  if ([...t].map((ch) => nf.normaliseName(ch)).join('') !== flat) throw new Error(`normaliseName is not per code point on ${JSON.stringify(t)}`);
  const c = nf.checkName(t);
  const e = nf.entryVerdict(t);
  return { t, flat, runs: nf.collapseRuns(flat), check: c.ok ? null : [c.kind, c.word, c.reason], entry: e.ok ? e.kind ?? null : [e.kind, e.word, e.reason], caught: nf.textCaught(t), mask: nf.maskText(t), mark: makerMark(t) };
});

// ---- an item's names -------------------------------------------------------------------------------------------------
const G = Object.fromEntries(Object.entries(GROUP_TEMPLATE_INDICES));
const shapes = [];
for (const g of ['Weapons', 'Armor']) for (const i of G[g] ?? []) shapes.push([g, i]);
for (const g of ['PlantIngredients1', 'PlantIngredients2', 'MensClothing', 'MiscItems', 'UselessItems1', 'UselessItems2', 'Books', 'Transportation', 'Gems', 'ReligiousItems', 'Jewellery'])
  for (const i of (G[g] ?? []).slice(0, 25)) shapes.push([g, i]);
shapes.push(['Weapons', 563], ['UselessItems2', 581], ['Transportation', 93], ['UselessItems1', 83], ['MiscItems', 274], ['UselessItems2', 99999], ['Weapons', 'x'], ['Books', 277]);
const materials = [undefined, null, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, -1, 3.5, 'x', '\u00853', ' 3 ', '3', ...Object.values(ARMOR_MATERIAL), 0x20a, 0x1203];
const names = [undefined, null, '', 42, 'Fuck Blade', 'sh1t stick', "Dickens' Tale", "Soldier's %it", '%it of the Wyrm', 'Wyrmbane', 'Dwarven Pistolet', 'Potion of Healing', 'Bob the n i g g e r slayer', 'Card: Rat', 'Hlaalu'];
const makers = ['Silverthorn', 'fuckface', '  Bob  ', 'A'.repeat(40), 5, '', 'Æ'.repeat(31) + '😀', 'Ann\u0007e'];
const houses = ['Hlaalu', 'of Daggerfall', '', 5, 'of'];
const cardIds = ILIAC_CARDS.slice(0, 20).map((c) => c.id);
const recipeKeys = potions.potionRecipeKeys();
const books = [...BOOK_ID_TITLES.keys(), 10000, ...portBooks.PORT_BOOK_IDS, 999, '5', -1, undefined];
const items = [];
for (let n = 0; n < 4000; n++) {
  const [group, templateIndex] = pick(shapes);
  const it = { group, templateIndex };
  const t = tt.templateByIndex(templateIndex);
  const r = rnd();
  if (r < 0.3) it.name = t?.name;
  else if (r < 0.7) it.name = pick(names);
  else if (r < 0.8 && t?.name) it.name = `${pick(['Soldier', 'Mage', 'Fuck'])}'s ${t.name}`;
  if (rnd() < 0.7) it.material = pick(materials);
  if (rnd() < 0.3) {
    it.enchantments = [{ type: 1, param: 2 }];
    if (rnd() < 0.6) it.isIdentified = pick([true, false, 'yes']);
  }
  if (rnd() < 0.1) it.artifact = pick([true, 1, 0]);
  if (rnd() < 0.4) it.rarity = pick(['common', 'magic', 'rare', 'legendary', 'aetheric', 'gilded', 'x']);
  if (rnd() < 0.1) it.legendary = pick(['wyrmbane', '', 1]);
  if (rnd() < 0.05) it.aetheric = 'a1';
  if (rnd() < 0.05) it.gilded = 'g1';
  if (rnd() < 0.05) it.qlNamed = pick([true, 'true']);
  if (rnd() < 0.15) it.heirloom = { house: pick(houses) };
  if (rnd() < 0.2) {
    it.quality = pick([4, 3, '4']);
    if (rnd() < 0.3) it.marked = pick([true, 1]);
    it.maker = pick(makers);
    it.provenance = pick(['0123456789abcdef', 'xyz', 5, '0123456789ABCDEF']);
  }
  if (group === 'UselessItems1' || rnd() < 0.05) {
    it.potionRecipeKey = pick([...recipeKeys.slice(0, 10), 12345, '1', undefined]);
    if (rnd() < 0.5) it.potent = pick([1, 0, 2.5, '1', 3]);
  }
  if (group === 'Books' || rnd() < 0.05) it.message = pick(books);
  if (templateIndex === 581 || rnd() < 0.05) it.card = pick([...cardIds, 'nope', 5]);
  if (templateIndex === 93 || rnd() < 0.05) it.wagonKind = pick(['openWagon', 'caravan', 'cart', 'x', undefined, 'toString']);
  if (templateIndex === 274 || rnd() < 0.05) it.trappedSoulType = pick([0, 5, 42, 43, 128, 140, 146, 147, 200, '5', null, undefined, 2.5]);
  items.push(it);
}
const shown = (v) => (v === undefined ? null : v);
const naming = [];
items.forEach((it, i) => {
  const setting = i % 4;
  settings.setValue('GUI', 'HelmAndShieldMaterialDisplay', String(setting));
  const plants = i % 5 !== 0;
  const opts = { differentiatePlantIngredients: plants };
  const parts = info.itemNameParts(it, opts);
  naming.push({
    item: JSON.stringify(it),
    setting,
    plants,
    shown: shown(info.shownItemName(it)),
    resolve: info.resolveItemName(it),
    long: info.itemLongName(it, opts),
    parts: [parts.name, parts.material],
    says: info.itemSaysMaterial(it),
    show: it.group === 'Armor' ? info.armorShouldShowMaterial(it) : null,
  });
});
settings.setValue('GUI', 'HelmAndShieldMaterialDisplay', '0');

// ---- a painting's draws ----------------------------------------------------------------------------------------------
// made-up PAINT.DAT records: four ten-byte slots, each a run of choices then 0xFF
const record = (index) => {
  const r = new Uint8Array(40).fill(0xff);
  for (let slot = 0; slot < 4; slot++) {
    const len = (index * 7 + slot * 3) % 11;
    for (let j = 0; j < len; j++) r[slot * 10 + j] = (index + slot * 5 + j) % 17;
  }
  return r;
};
const count = (id) => (id * 13) % 5;
const variant = (id) => {
  const n = count(id);
  return n ? String(dfRandPick(n)) : null;
};
const paintings = [];
const seeds = [...Array.from({ length: 200 }, (_, i) => i), 70, 65535, 0x5eed, 1234567];
for (let k = 0; k < 400; k++) seeds.push(Math.floor(rnd() * 65536));
for (const message of seeds) {
  const item = { group: 'Paintings', templateIndex: 0, message };
  const pinfo = info.initPaintingInfo(item, record, (id) => (count(id) ? [{ text: variant(id) }] : null));
  // the artist's name (nameHelper.js fullName) draws on after the macros; the seed it starts from is kept instead
  let named = 0;
  const m = info.paintingMacros(pinfo, (id) => {
    const v = variant(id);
    named = dfr.getSeed();
    return v;
  });
  dfr.setSeed(named);
  dfr.rand();
  const gender = dfr.rand() & 1;
  const bank = dfr.rand() & 7;
  const num = (v) => (v === '' ? null : Number(v));
  paintings.push({
    message,
    info: [pinfo.filename, pinfo.fileIdx, pinfo.sub, pinfo.adj, pinfo.pp1, pinfo.pp2, pinfo.rows ? Number(pinfo.rows[0].text) : null],
    macros: [num(m.sub), num(m.adj), num(m.pp1), num(m.pp2), gender, bank],
    after: dfr.getSeed(),
  });
}
writeFileSync(join(out, 'cases.json'), JSON.stringify({ filter, naming, paintings }));
