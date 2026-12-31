// Alchemy's items: the sixteen apparatus (700-715) and the new ingredients (720-813) as templates, their found
// pictures on archives of their own, and the credit each picture's author is owed on the About screen.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { MIX_APPARATUS, MIX_INGREDIENTS } from '../../src/net/mixTables.js';
import { mixIngredientOf, mixKeysOf, mixTemplateOfKey } from '../../src/net/mixLaw.js';
import { RESIN } from '../../src/net/professionLaw.js';
import { lawTemplate } from '../../src/systems/item/itemLaw.js';
import { templateByIndex, inventoryItemImage } from '../../src/systems/item/itemTemplates.js';
import { isStackable } from '../../src/systems/inventory.js';
import {
  ALCHEMY_TIER_PRICE,
  ALCHEMY_TIER_WEIGHT,
  APPARATUS_TEMPLATE_ROWS,
  INGREDIENT_TEMPLATE_ROWS,
} from '../../src/systems/professions/alchemyTemplates.js';
import {
  ALCHEMY_PICTURES,
  ALCHEMY_LICENSES,
  alchemyArtUrl,
  installAlchemyArt,
} from '../../src/systems/professions/alchemyArt.js';
import PICTURES from '../../src/systems/professions/alchemyPictures.json' with { type: 'json' };
import GEM_NODE_PICTURES from '../../src/systems/gemNodePictures.json' with { type: 'json' };
import GOODS_PICTURES from '../../src/systems/professions/goodsPictures.json' with { type: 'json' };
import WOOD_PICTURES from '../../src/systems/professions/woodPictures.json' with { type: 'json' };
import GRIND_PICTURES from '../../src/systems/grindPictures.json' with { type: 'json' };
import GEM_PICTURES from '../../src/systems/gemPictures.json' with { type: 'json' };
import SPECIAL_GEM_PICTURES from '../../src/systems/specialGemPictures.json' with { type: 'json' };
import GEM_EFFECT_PICTURES from '../../src/systems/gemEffectPictures.json' with { type: 'json' };
import {
  clearVendorTextures,
  hasTextureReplacement,
  textureReplacementBytes,
  isVendorArchive,
  vendorRecordCount,
} from '../../src/systems/textureReplacement.js';
import { isIngredientTemplate } from '../../src/ui/native/nativeInventory.js';
import { pageOf } from '../../src/ui/packPages.js';
import { pictureCredits } from '../../src/ui/credits.js';
import { readPng } from '../../tools/pngIO.mjs';

const ART = new URL('../../public/art/alchemy/', import.meta.url);
const FRESH = MIX_INGREDIENTS.filter((g) => g.template >= 720);
/** An item of a template, as the Stores mint one. @param {number} templateIndex */
const itemOf = (templateIndex) => ({ group: 'UselessItems2', templateIndex });
/** An item's picture as the pack draws it. @param {number} templateIndex */
const iconOf = (templateIndex) => {
  const image = inventoryItemImage(itemOf(templateIndex));
  return [image?.archive, image?.record];
};

test("ALCHEMY ITEMS the apparatus: sixteen rows at the design's price and weight, named for their tier, one to a slot, each kind on its own picture (mutants: a price, a weight or a name off the table; the Mortar named the mason's; a tool that stacks; a kind on another's picture)", () => {
  const table = MIX_APPARATUS.map((t) => {
    const row = templateByIndex(t.template);
    return [t.template, row?.name, row?.basePrice, row?.baseWeight];
  });
  assert.deepEqual(table, [
    [700, 'Apprentice Mortar and Pestle', 100, 5],
    [701, 'Journeyman Mortar and Pestle', 400, 4],
    [702, 'Master Mortar and Pestle', 2400, 3],
    [703, 'Grandmaster Mortar and Pestle', 4000, 2],
    [704, 'Apprentice Alembic', 50, 10],
    [705, 'Journeyman Alembic', 200, 7],
    [706, 'Master Alembic', 1200, 5],
    [707, 'Grandmaster Alembic', 4000, 3],
    [708, 'Apprentice Retort', 20, 8],
    [709, 'Journeyman Retort', 80, 6],
    [710, 'Master Retort', 480, 4],
    [711, 'Grandmaster Retort', 1600, 3],
    [712, 'Apprentice Calcinator', 10, 25],
    [713, 'Journeyman Calcinator', 40, 18],
    [714, 'Master Calcinator', 240, 13],
    [715, 'Grandmaster Calcinator', 4000, 8],
  ]);
  assert.equal(templateByIndex(675)?.name, 'Mortar', "the mason's Mortar keeps its own name");
  assert.equal(APPARATUS_TEMPLATE_ROWS.length, 16);
  for (const t of MIX_APPARATUS) {
    const row = templateByIndex(t.template);
    assert.equal(row?.isIngredient, false, `${t.template} is a tool`);
    assert.equal(isStackable(itemOf(t.template)), false, `${t.template} one to a slot`);
    assert.equal(row?.rarity, 10, `${t.template} never shelved or found yet`);
  }
  assert.deepEqual(iconOf(700), [700, 0], 'the Mortar and Pestle on its found picture');
  assert.deepEqual(iconOf(703), [700, 0], 'one picture for the kind; the tier shows in the name');
  assert.deepEqual(iconOf(704), [208, 2], "Daggerfall's flask on a burner");
  assert.deepEqual(iconOf(708), [253, 41], 'its flask with a bent neck');
  assert.deepEqual(iconOf(712), [205, 41], 'its covered pot');
});

test("ALCHEMY ITEMS the new ingredients: 93 rows on 720 to 813, priced and weighed by tier as DFU's own ingredients are, each an ingredient on its own picture (mutants: a tier's price or weight; the flag off; the picture on another archive; the inventory's fixed range)", () => {
  assert.equal(FRESH.length, 93);
  assert.equal(INGREDIENT_TEMPLATE_ROWS.length, 93);
  assert.deepEqual(ALCHEMY_TIER_PRICE, [4, 16, 40, 200, 400], "DFU's ingredients' median price by tier");
  assert.deepEqual(ALCHEMY_TIER_WEIGHT, [0.25, 0.25, 0.25, 0.25, 0.5], 'and their median weight');
  for (const g of FRESH) {
    const row = templateByIndex(g.template);
    assert.equal(row?.name, g.name, `${g.template}`);
    assert.equal(row?.basePrice, ALCHEMY_TIER_PRICE[g.tier - 1], g.name);
    assert.equal(row?.baseWeight, ALCHEMY_TIER_WEIGHT[g.tier - 1], g.name);
    assert.equal(row?.isIngredient, true, g.name);
    assert.equal(row?.rarity, 10, g.name);
    assert.deepEqual(iconOf(g.template), [g.template, 0], `${g.name} on its own archive`);
  }
  assert.deepEqual(
    [720, 722, 731].map((i) => [templateByIndex(i)?.name, lawTemplate(i)?.basePrice, lawTemplate(i)?.baseWeight]),
    [
      ['Bonemeal', 4, 0.25],
      ['Daedra Skin', 200, 0.25],
      ['Vampire Dust', 400, 0.5],
    ],
    "the item law answers the price the service counts a mix's worth by",
  );
  assert.equal(isStackable(itemOf(720)), true, 'an ingredient stacks');
  assert.equal(isIngredientTemplate(720), true, 'the classic window files it under Ingredients');
  assert.equal(isIngredientTemplate(77), true, "and DFU's Pearl still");
  assert.equal(isIngredientTemplate(78), false);
  assert.equal(isIngredientTemplate(700), false, 'never a tool');
  assert.equal(pageOf(itemOf(813)), 'ingredients', "the enhanced pack's Ingredients page");
  assert.equal(pageOf(itemOf(700)), 'misc');
});

test("ALCHEMY ITEMS Resin is Forestry's: the design's Morrowind Resin is the item the game already has, so no new row repeats its name (mutants: Resin's Stores key dropped)", () => {
  const resin = mixIngredientOf(RESIN.templateIndex);
  assert.equal(RESIN.templateIndex, 653);
  assert.equal(resin?.kind, 'game');
  assert.deepEqual(resin?.effects, ['restoreHealth', 'restoreSpeed', 'burden', 'resistCommonDisease']);
  assert.equal(templateByIndex(758), null, 'no second Resin');
  assert.deepEqual(mixKeysOf(653), ['wood:resin'], 'the Stores hold it as Forestry gives it');
  assert.equal(mixTemplateOfKey('wood:resin'), 653);
  const names = FRESH.map((g) => g.name.toLowerCase());
  assert.equal(new Set(names).size, names.length);
});

test("ALCHEMY ITEMS the pictures: each new ingredient and the Mortar and Pestle has one, at most 24 pixels and see-through with hard edges, and the listing names exactly the files shipped (mutants: a listing that drifts from the folder)", () => {
  const shipped = readdirSync(ART).sort();
  assert.deepEqual([...PICTURES.Files].sort(), shipped, 'the listing is the folder');
  assert.deepEqual(
    ALCHEMY_PICTURES.map((p) => p.file),
    PICTURES.Files,
  );
  assert.deepEqual(
    ALCHEMY_PICTURES.map((p) => p.template).sort((a, b) => a - b),
    [700, ...FRESH.map((g) => g.template)].sort((a, b) => a - b),
    'one picture each',
  );
  for (const p of ALCHEMY_PICTURES) {
    const name = p.template === 700 ? 'Mortar and Pestle' : templateByIndex(p.template)?.name;
    assert.equal(p.name, name, p.file);
    const { width, height, data } = readPng(readFileSync(new URL(p.file, ART)));
    assert.ok(width <= 24 && height <= 24, `${p.file} ${width}x${height}`);
    let clear = 0;
    for (let i = 3; i < data.length; i += 4) {
      assert.ok(data[i] === 0 || data[i] === 255, `${p.file}: a soft edge`);
      if (data[i] === 0) clear++;
    }
    assert.ok(clear > 0, `${p.file} has no see-through background`);
  }
});

test('ALCHEMY ITEMS the licenses: public domain, CC0, CC BY or CC BY-SA only, each with its author, its page on Wikimedia Commons, its deed and its edits (mutants: none - the listing is data)', () => {
  const free = /^(Public domain|CC0|CC BY(-SA)? \d\.\d)$/;
  for (const p of ALCHEMY_PICTURES) {
    assert.match(p.license, free, p.file);
    assert.ok(p.author.trim(), `${p.file} names its author`);
    assert.match(p.page, /^https:\/\/commons\.wikimedia\.org\/wiki\/File:/, p.file);
    assert.ok(p.title, p.file);
    if (p.license !== 'Public domain')
      assert.match(ALCHEMY_LICENSES[p.license] ?? '', /^https:\/\/creativecommons\.org\//, `${p.license}'s deed`);
    for (const edit of ['background', 'scaled', 'palette']) assert.ok(p.edits.includes(edit), `${p.file}: ${edit}`);
    for (const edit of p.edits) assert.ok(['cropped', 'background', 'scaled', 'palette', 'recoloured'].includes(edit));
  }
  const mortar = ALCHEMY_PICTURES.find((p) => p.template === 700);
  assert.deepEqual([mortar?.author, mortar?.license], ['Grytti', 'CC BY-SA 4.0']);
});

test('ALCHEMY ITEMS the pictures stand on archives of their own: registered once, nothing fetched until a slot draws one, and the boot installs them (mutants: no stand-in; the boot never calls it)', async () => {
  assert.match(alchemyArtUrl('bonemeal.png'), /\/art\/alchemy\/bonemeal\.png$/);
  const bonemeal = readFileSync(new URL('bonemeal.png', ART));
  clearVendorTextures();
  try {
    /** @type {string[]} */
    const asked = [];
    const fetchBytes = async (/** @type {string} */ file) => (asked.push(file), new Uint8Array(bonemeal));
    assert.equal(installAlchemyArt({ fetchBytes }), 94);
    assert.equal(installAlchemyArt({ fetchBytes }), 0, 'once');
    assert.ok(isVendorArchive(720) && vendorRecordCount(720) === 1, 'an archive that exists only as its picture');
    assert.ok(isVendorArchive(700) && vendorRecordCount(700) === 1, "the Mortar and Pestle's");
    assert.equal(isVendorArchive(208), false, "Daggerfall's own flask is left as it is");
    assert.deepEqual(asked, [], 'nothing fetched at boot');
    const image = inventoryItemImage(itemOf(720));
    assert.equal(hasTextureReplacement(image.archive, image.record, 0, 'Albedo', image.dye ?? null), true);
    assert.deepEqual(
      await textureReplacementBytes(image.archive, image.record, 0, 'Albedo', image.dye ?? null),
      new Uint8Array(bonemeal),
    );
    assert.deepEqual(asked, ['bonemeal.png']);
  } finally {
    clearVendorTextures();
  }
  const tick = readFileSync(new URL('../../src/systems/worldTick.js', import.meta.url), 'utf8');
  assert.match(tick, /import \{ installAlchemyArt \} from '\.\/professions\/alchemyArt\.js'/, 'the boot carries the import');
  assert.match(tick, /^installAlchemyArt\(\);/m, 'and calls it, so the game draws the pictures');
});

test("ALCHEMY ITEMS the About screen credits each picture: the item, its author, its source, its changes and its license (mutants: a picture left out; the deed dropped; the changes unsaid; the group not drawn)", () => {
  const rows = pictureCredits();   // the gems' and the woods' pictures follow Alchemy's
  const others = [GEM_PICTURES, SPECIAL_GEM_PICTURES, GEM_EFFECT_PICTURES, GEM_NODE_PICTURES, WOOD_PICTURES, GOODS_PICTURES, GRIND_PICTURES].flatMap((listing) => listing.Pictures);
  assert.equal(rows.length, ALCHEMY_PICTURES.length + others.length);
  for (const [i, p] of ALCHEMY_PICTURES.entries()) {
    const row = rows[i];
    assert.deepEqual([row.title, row.author, row.link], [p.name, p.author, p.page]);
    assert.ok(row.what.includes(p.title) && row.what.includes('Wikimedia Commons'), row.what);
    if (p.license === 'Public domain') assert.equal(row.terms, 'Public domain.');
    else assert.equal(row.terms, `License: ${p.license} (${ALCHEMY_LICENSES[p.license]}).`);
  }
  for (const { name, author, page } of others) assert.ok(rows.some((r) => r.title === name && r.author === author && r.link === page), `${name} is credited`);
  const bonemeal = rows.find((r) => r.title === 'Bonemeal');
  assert.match(bonemeal?.what ?? '', /Changes: background cleared, scaled to 24 pixels, set to Daggerfall’s colours,? and recoloured\.$/);
  assert.match(rows.find((r) => r.title === 'Crab Meat')?.what ?? '', /Changes: cropped, /);
  const menu = readFileSync(new URL('../../src/ui/enhanced/enhancedMenu.js', import.meta.url), 'utf8');
  assert.match(menu, /group\(t\('menu\.credits\.pictures', 'Pictures'\), pictureCredits\(\)\);/, 'the About screen draws them');
});
