// @ts-check
// The gems' pictures (src/systems/gemArt.js): one for each kind and grade and one for each Unknown Gem, every file named
// with its photograph, its author and its licence and credited on the About screen. A Perfect gem's star is laid on from
// the player's own game files as the picture loads, and never ships.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';

import {
  GEM_ART,
  SPECIAL_GEM_ART,
  PERFECT_STAR,
  gemArtUrl,
  installGemArt,
  tintedStone,
  withPerfectStar,
} from '../../src/systems/gemArt.js';
import {
  GEM_PICTURE_ARCHIVE,
  IMPRINT_GEM_TINTS,
  gemPictureRecord,
  imprintGemPictureRecord,
  specialGemPictureRecord,
  socketKitPictureRecord,
  unknownGemPictureRecord,
} from '../../src/systems/loot/gemPicture.js';
import { ALL_GEM_IDS, gemGrade } from '../../src/systems/loot/gemGrades.js';
import { UNKNOWN_GEM_TYPES } from '../../src/net/gemVeins.js';
import { SOCKET_KITS } from '../../src/net/socketLaw.js';
import { SPECIAL_GEMS } from '../../src/net/specialGemLaw.js';
import { mintGem, mintSpecialGem, mintUnknownGem } from '../../src/systems/gems.js';
import { mintSocketKit } from '../../src/systems/socketKitItems.js';
import { inventoryItemImage, ownItemImage } from '../../src/systems/item/itemTemplates.js';
import {
  clearVendorTextures,
  decodedTexture,
  hasTextureReplacement,
  isVendorArchive,
  preloadTextureRecord,
  setTextureDeriveContext,
  textureReplacementBytes,
  vendorRecordCount,
} from '../../src/systems/textureReplacement.js';
import { pictureCredits } from '../../src/ui/credits.js';
import { readPng } from '../../tools/pngIO.mjs';
import PICTURES from '../../src/systems/gemPictures.json' with { type: 'json' };
import SPECIAL_PICTURES from '../../src/systems/specialGemPictures.json' with { type: 'json' };

const ART = new URL('../../public/art/gems/', import.meta.url);
const SPECIAL_ART = new URL('../../public/art/special-gems/', import.meta.url);
/** The tallest and widest a gem's picture may be, and a Socket Kit's. */
const ICON_SIDE = 24;
const KIT_SIDE = 44;

test('a picture for each of the forty gems, the four Unknown Gems and the three Socket Kits: a file each, a record each, cleared and icon-sized', () => {
  assert.equal(GEM_ART.length, 47);
  assert.deepEqual(
    GEM_ART.map((art) => art.record),
    GEM_ART.map((_, index) => index),
  );
  const files = GEM_ART.map((art) => art.file).sort();
  assert.deepEqual(readdirSync(ART).sort(), files);
  assert.deepEqual([...PICTURES.Files].sort(), files);
  assert.deepEqual(
    PICTURES.Pictures.flatMap((picture) => picture.files).sort(),
    files,
    'each file under one photograph',
  );
  for (const file of files) {
    const { width, height, data } = readPng(readFileSync(new URL(file, ART)));
    const most = file.startsWith('socket-kit-') ? KIT_SIDE : ICON_SIDE;
    assert.ok(width <= most && height <= most, `${file}: ${width}x${height}`);
    assert.ok(
      data.some((/** @type {number} */ value, /** @type {number} */ index) => index % 4 === 3 && value === 0),
      `${file} has no see-through background`,
    );
  }
});

test('a picture for each of the seventy-six special gems: its own file and record, cleared and icon-sized', () => {
  const files = SPECIAL_GEMS.map(({ id }) => `${id}.png`).sort();
  assert.deepEqual(readdirSync(SPECIAL_ART).sort(), files);
  assert.deepEqual([...SPECIAL_PICTURES.Files].sort(), files);
  assert.deepEqual(SPECIAL_PICTURES.Pictures.flatMap((picture) => picture.files).sort(), files);
  assert.deepEqual(
    SPECIAL_GEM_ART.map(({ file, record }) => [file, record]),
    SPECIAL_GEMS.map(({ id }, at) => [`${id}.png`, specialGemPictureRecord(at)]),
  );
  for (const [at, { id, name }] of SPECIAL_GEMS.entries()) {
    const { width, height, data } = readPng(readFileSync(new URL(`${id}.png`, SPECIAL_ART)));
    assert.ok(width <= ICON_SIDE && height <= ICON_SIDE, `${id}: ${width}x${height}`);
    assert.ok(
      data.some((/** @type {number} */ value, /** @type {number} */ index) => index % 4 === 3 && value === 0),
      id,
    );
    const image = inventoryItemImage(mintSpecialGem(id, '0123456789abcdef'));
    assert.deepEqual([image?.archive, image?.record], [GEM_PICTURE_ARCHIVE, specialGemPictureRecord(at)], id);
    assert.equal(SPECIAL_PICTURES.Pictures.find((picture) => picture.files.includes(`${id}.png`))?.name, name);
  }
});

test('each gem draws its own picture in a list, a worn one keeps its place on the doll, and an artifact its own art', () => {
  const drawn = (/** @type {any} */ item) => {
    const image = inventoryItemImage(item);
    return [image?.archive, image?.record];
  };
  for (const id of ALL_GEM_IDS) assert.deepEqual(drawn(mintGem(id)), [GEM_PICTURE_ARCHIVE, gemPictureRecord(id)], id);
  for (const type of UNKNOWN_GEM_TYPES)
    assert.deepEqual(
      drawn(mintUnknownGem(type, '0123456789abcdef')),
      [GEM_PICTURE_ARCHIVE, unknownGemPictureRecord(type)],
      type,
    );
  for (const { id, nth, templateIndex } of SOCKET_KITS) {
    const kit = mintSocketKit({ recipe: id }, '0123456789abcdef');
    assert.equal(kit.templateIndex, templateIndex);
    assert.deepEqual(drawn(kit), [GEM_PICTURE_ARCHIVE, socketKitPictureRecord(nth)], id);
  }
  assert.equal(ownItemImage(mintGem('ruby'), { forPaperDoll: true }), null);
  // an artifact made on a gem carries the archive and record its own art was given (SetArtifact)
  assert.deepEqual(
    drawn({ ...mintGem('ruby'), artifact: true, worldTextureArchive: 432, worldTextureRecord: 7 }),
    [432, 7],
  );
});

/** The colour the stand-in star is drawn in, and the one around it. */
const STAR = [250, 240, 200, 255];
const DUST = [90, 10, 10, 255];
/** A record of the player's data with a plus for a star at PERFECT_STAR's corner and dust everywhere else. */
function starRecord() {
  const [left, top] = PERFECT_STAR.corner;
  const width = left + PERFECT_STAR.side + 3,
    height = top + PERFECT_STAR.side + 3;
  const middle = Math.floor(PERFECT_STAR.side / 2);
  const data = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      const [dx, dy] = [x - left, y - top];
      const inside = dx >= 0 && dy >= 0 && dx < PERFECT_STAR.side && dy < PERFECT_STAR.side;
      const pixel = inside ? (dx === middle || dy === middle ? STAR : [0, 0, 0, 0]) : DUST;
      data.set(pixel, (y * width + x) * 4);
    }
  return { width, height, data };
}

test("a Perfect gem's star is laid on from the player's own data: the star alone, the rest of the gem untouched, and its file ships without it", async () => {
  const file = 'perfect-ruby.png';
  const shipped = readPng(readFileSync(new URL(file, ART)));
  const drawn = withPerfectStar(shipped, starRecord());
  const [left, top] = PERFECT_STAR.at;
  const middle = Math.floor(PERFECT_STAR.side / 2);
  let onTheStar = 0;
  for (let y = 0; y < shipped.height; y++)
    for (let x = 0; x < shipped.width; x++) {
      const at = (y * shipped.width + x) * 4;
      const [dx, dy] = [x - left, y - top];
      const isStar =
        dx >= 0 && dy >= 0 && dx < PERFECT_STAR.side && dy < PERFECT_STAR.side && (dx === middle || dy === middle);
      assert.deepEqual(
        [...drawn.data.slice(at, at + 4)],
        isStar ? STAR : [...shipped.data.slice(at, at + 4)],
        `${x},${y}`,
      );
      if (isStar) onTheStar++;
    }
  assert.equal(onTheStar, PERFECT_STAR.side * 2 - 1);

  clearVendorTextures();
  try {
    /** @type {string[]} */
    const asked = [];
    const fetchBytes = async (/** @type {string} */ name) => (
      asked.push(name),
      new Uint8Array(readFileSync(new URL(name, ART)))
    );
    // one stone a power, the plain one, and the special gems'
    const pictures = GEM_ART.length + Object.keys(IMPRINT_GEM_TINTS).length + 1 + SPECIAL_GEM_ART.length;
    assert.equal(installGemArt({ fetchBytes }), pictures);
    assert.equal(installGemArt({ fetchBytes }), 0, 'once');
    assert.ok(isVendorArchive(GEM_PICTURE_ARCHIVE));
    assert.equal(vendorRecordCount(GEM_PICTURE_ARCHIVE), pictures);
    assert.equal(
      hasTextureReplacement(GEM_PICTURE_ARCHIVE, imprintGemPictureRecord('wyrmbane'), 0, 'Albedo', null),
      true,
    );
    assert.deepEqual(asked, [], 'nothing fetched at boot');
    const ruby = gemPictureRecord('ruby');
    assert.equal(hasTextureReplacement(GEM_PICTURE_ARCHIVE, ruby, 0, 'Albedo', null), true);
    assert.deepEqual(
      await textureReplacementBytes(GEM_PICTURE_ARCHIVE, ruby, 0, 'Albedo', null),
      await fetchBytes('plain-ruby.png'),
    );
  } finally {
    clearVendorTextures();
  }
  assert.match(gemArtUrl(file), /\/art\/gems\/perfect-ruby\.png$/);
  assert.equal(GEM_ART.filter((art) => art.grade === 'perfect').length, 8);
  assert.ok(ALL_GEM_IDS.every((id) => GEM_ART[gemPictureRecord(id)].grade === gemGrade(id)));
  const tick = readFileSync(new URL('../../src/systems/worldTick.js', import.meta.url), 'utf8');
  assert.match(tick, /^installGemArt\(\);/m, 'the boot installs them');
});

test('each photograph is credited: its title, its author, its page on Wikimedia Commons, its edits and its licence with the deed', () => {
  const rows = pictureCredits();
  /** @type {Record<string, string>} */
  const deeds = { ...PICTURES.Licenses, ...SPECIAL_PICTURES.Licenses };

  for (const picture of [...PICTURES.Pictures, ...SPECIAL_PICTURES.Pictures]) {
    assert.match(picture.license, /^(Public domain|CC0|CC BY(-SA)? \d\.\d)$/, picture.name);
    assert.match(picture.page, /^https:\/\/commons\.wikimedia\.org\/wiki\/File:/, picture.name);
    assert.ok(picture.author.trim() && picture.title.trim(), picture.name);
    const row = rows.find((credit) => credit.title === picture.name);
    assert.deepEqual([row?.author, row?.link], [picture.author, picture.page]);
    assert.ok(row?.what.includes(picture.title), row?.what);
    if (picture.license !== 'Public domain')
      assert.equal(row?.terms, `License: ${picture.license} (${deeds[picture.license]}).`);
  }
});

test("an imprint gem is drawn as the one cut stone in its power's colour: dark where the stone is dark, bright where it shines, its shape kept", () => {
  const pixels = [10, 10, 10, 255, 128, 128, 128, 255, 250, 250, 250, 255, 7, 8, 9, 0];
  const stone = { width: 2, height: 2, data: new Uint8Array(pixels) };
  /** @type {[number, number, number]} */
  const tint = [200, 100, 50];
  const { width, height, data } = tintedStone(stone, tint);
  assert.deepEqual([width, height], [2, 2]);
  assert.deepEqual([...data.slice(0, 4)], [80, 40, 20, 255], 'the darkest pixel is the colour in shade');
  assert.deepEqual([...data.slice(8, 12)], [241, 216, 204, 255], 'the brightest is the colour in light, not white');
  const middle = [...data.slice(4, 7)];
  assert.ok(
    middle.every((value, channel) => value > data[channel] && value < data[8 + channel]),
    'and one between',
  );
  assert.deepEqual([...data.slice(12)], [7, 8, 9, 0], 'what is clear stays clear');
  assert.deepEqual([...stone.data], pixels, 'the stone it was drawn from is untouched');
});

test("an imprint gem's picture is built from the player's own stone, and one with no colour here is the plain stone", async () => {
  clearVendorTextures();
  try {
    installGemArt({ fetchBytes: async () => new Uint8Array() });
    const stone = { width: 1, height: 1, data: new Uint8Array([90, 90, 90, 255]) };
    /** @type {number[][]} */
    const asked = [];
    setTextureDeriveContext({ classicRgba: async (/** @type {number[]} */ ...at) => (asked.push(at), stone) });
    const picture = async (/** @type {string | null} */ id) => {
      await preloadTextureRecord(GEM_PICTURE_ARCHIVE, imprintGemPictureRecord(id));
      return [...decodedTexture(GEM_PICTURE_ARCHIVE, imprintGemPictureRecord(id)).colors];
    };
    assert.deepEqual(await picture(null), [90, 90, 90, 255]);
    assert.deepEqual(await picture('no-such-record'), [90, 90, 90, 255]);
    assert.notDeepEqual(await picture('wyrmbane'), await picture('nightwhisper'));
    assert.ok(asked.length > 0 && asked.every((at) => at.join() === '216,10,0'));
  } finally {
    setTextureDeriveContext(null);
    clearVendorTextures();
  }
});
