// The colours of what a crafted piece is made of (src/characters/pieceFinish.js): an accessory in its metal and a bow or a
// Staff in its wood, by moving the picture's own palette places, and a texture pack's bow by its colours.
import test from 'node:test';
import assert from 'node:assert/strict';

import { DYE_COLORS, DYE_TARGETS, changeDyeBitmap } from '../../src/characters/dyes.js';
import {
  accessoryPicture,
  cutForFinish,
  finishedIndex,
  isWoodTarget,
  tintedForFinish,
  woodTargetOf,
} from '../../src/characters/pieceFinish.js';
import { RECIPES } from '../../src/net/recipeLaw.js';
import { itemDyeTarget } from '../../src/systems/item/itemDye.js';

const PLAIN = Object.freeze({ archive: 207, record: 3 });
const WOODS = ['pine', 'oak', 'cherry', 'teak', 'mahogany', 'ironwood', 'ghostwood'];
const METALS = ['silver', 'gold', 'platinum'];
const PIECES = ['ring', 'mark', 'bracelet', 'bracer', 'amulet', 'torc'];
const accessory = (recipe, more = {}) => ({ group: 'Jewellery', recipe, ...more });
const pictureOf = (piece, metal) => accessoryPicture(accessory(`${piece}:${metal}:set`), PLAIN);
const everyIndex = Uint8Array.from({ length: 256 }, (_, index) => index);

test('every open accessory recipe has a picture in its metal, a Ring on the one ring picture big enough to read', () => {
  const recipes = RECIPES.filter((recipe) => recipe.kind === 'jewel');
  assert.equal(recipes.length, PIECES.length * METALS.length);
  const targets = new Set();
  for (const recipe of recipes) {
    const [piece, metal] = recipe.id.split(':');
    const picture = accessoryPicture(accessory(recipe.id), PLAIN);
    assert.ok(picture, recipe.id);
    assert.equal(picture.archive === PLAIN.archive && picture.record === PLAIN.record, piece !== 'ring', recipe.id);
    assert.equal(picture.dye, pictureOf('torc', metal).dye, `${recipe.id}: a metal has one dye`);
    targets.add(picture.dyeTarget);
  }
  assert.equal(targets.size, PIECES.length, 'a target for each piece');
  assert.equal(new Set(METALS.map((metal) => pictureOf('ring', metal).dye)).size, METALS.length);
});

test('an accessory that was not crafted, an artifact, and any other item keep the picture they had', () => {
  for (const item of [
    null,
    accessory(undefined),
    accessory('ring:gold:set', { artifact: true }),
    accessory('ring:iron'),
    accessory('longsword:gold'),
    { group: 'Weapons', recipe: 'ring:gold:set' },
  ])
    assert.equal(accessoryPicture(item, PLAIN), null, JSON.stringify(item));
});

test("an accessory's metals differ, each moves the picture's metal alone, and the metal it already shows is left as it is", () => {
  const already = { ring: 'gold', mark: 'silver', bracelet: 'gold', bracer: null, amulet: 'silver', torc: 'gold' };
  for (const piece of PIECES) {
    const moved = METALS.map((metal) => {
      const { dye, dyeTarget } = pictureOf(piece, metal);
      return [...everyIndex].map((index) => finishedIndex(index, dye, dyeTarget));
    });
    assert.ok(
      moved.flat().every((index) => Number.isInteger(index) && index >= 0 && index <= 255),
      piece,
    );
    assert.equal(new Set(moved.map(String)).size, METALS.length, `${piece}: three pictures`);
    METALS.forEach((metal, at) => {
      const isStill = moved[at].every((index, place) => index === place);
      assert.equal(isStill, metal === already[piece], `${piece} in ${metal}`);
      assert.equal(moved[at][0], 0, `${piece}: what is clear stays clear`);
    });
  }
});

test("a bow and a Staff take their wood: browns move, the string and the tips keep their metal's dye", () => {
  for (const wood of WOODS) {
    const bow = { group: 'Weapons', recipe: `longbow:${wood}` };
    const target = woodTargetOf(bow);
    assert.ok(isWoodTarget(target), wood);
    assert.equal(itemDyeTarget(bow), target, `${wood}: the pack asks for it`);
    const picture = { width: 256, height: 1, data: everyIndex };
    const steel = changeDyeBitmap(picture, DYE_COLORS.Steel, target).data;
    const ebony = changeDyeBitmap(picture, DYE_COLORS.Ebony, target).data;
    const plain = changeDyeBitmap(picture, DYE_COLORS.Ebony, DYE_TARGETS.WeaponsAndArmor).data;
    for (const brown of [34, 47, 68, 79, 158, 215])
      assert.equal(steel[brown], ebony[brown], `${wood}: its wood is one colour`);
    assert.deepEqual(
      [...ebony.slice(0x70, 0x80)],
      [...plain.slice(0x70, 0x80)],
      `${wood}: its metal parts are dyed as before`,
    );
    assert.equal(ebony[1], 1, `${wood}: any other colour stays`);
  }
  const looks = WOODS.map((wood) => {
    const target = woodTargetOf({ group: 'Weapons', recipe: `staff:${wood}` });
    return String([34, 41, 47, 71, 79].map((brown) => finishedIndex(brown, null, target)));
  });
  assert.equal(new Set(looks).size, WOODS.length, 'seven woods, seven looks');
});

test('a weapon of metal, a found bow, an artifact and furniture have no wood of their own', () => {
  for (const item of [
    null,
    { group: 'Weapons', recipe: 'longsword:iron' },
    { group: 'Weapons' },
    { group: 'Weapons', recipe: 'longbow:oak', artifact: true },
    { group: 'Furniture', recipe: 'table-small:oak' },
  ])
    assert.equal(woodTargetOf(item), null, JSON.stringify(item));
  assert.equal(itemDyeTarget({ group: 'Weapons', recipe: 'longsword:iron' }), DYE_TARGETS.WeaponsAndArmor);
  assert.deepEqual([null, DYE_TARGETS.Clothing, DYE_TARGETS.WeaponsAndArmor].map(isWoodTarget), [false, false, false]);
});

test("a Ring is cut to its band: the wolf's head goes, the band closes, and the picture handed in is not changed", () => {
  const [width, height] = [4, 28];
  const data = Uint8Array.from({ length: width * height }, (_, at) => 100 + Math.floor(at / width));
  const head = 100 + 5;
  const before = String(data);
  const cut = cutForFinish({ width, height, data, more: 'kept' }, pictureOf('ring', 'gold').dyeTarget);
  const rows = Array.from({ length: height }, (_, row) => cut.data[row * width]);
  assert.equal(String(data), before);
  assert.deepEqual([cut.width, cut.height, cut.more], [width, height, 'kept'], 'the same space');
  assert.ok(!rows.includes(head), 'no head');
  const band = rows.filter(Boolean);
  assert.equal(band[0], band.at(-1), 'the top mirrors the foot');
  assert.equal(
    rows.findIndex(Boolean),
    rows.length - 1 - rows.findLastIndex(Boolean) - ((height - band.length) % 2),
    'in the middle',
  );
  const torc = { width, height, data };
  assert.equal(cutForFinish(torc, pictureOf('torc', 'gold').dyeTarget), torc, 'any other picture as it came');
  assert.equal(cutForFinish(torc, null), torc);
});

test("a texture pack's bow is tinted where it is brown, darker where it is darker, and its string and what is clear stay", () => {
  const BROWN = [140, 96, 52, 255],
    DARK = [70, 48, 26, 255],
    STRING = [200, 200, 205, 255],
    CLEAR = [140, 96, 52, 0];
  const colors = Uint8ClampedArray.from([...BROWN, ...DARK, ...STRING, ...CLEAR]);
  const target = woodTargetOf({ group: 'Weapons', recipe: 'shortbow:mahogany' });
  const picture = { width: 4, height: 1, colors };
  const tinted = tintedForFinish(picture, target).colors;
  const pixel = (at) => [...tinted.slice(at * 4, at * 4 + 4)];
  assert.deepEqual([...colors.slice(0, 4)], BROWN, 'the picture handed in is not changed');
  assert.notDeepEqual(pixel(0), BROWN);
  assert.ok(pixel(0)[0] > pixel(1)[0] && pixel(0)[3] === 255, 'its light and its shade');
  assert.deepEqual([pixel(2), pixel(3)], [STRING, CLEAR]);
  assert.equal(tintedForFinish(picture, DYE_TARGETS.WeaponsAndArmor), picture, 'a sword as it came');
  assert.equal(tintedForFinish(null, target), null);
});
