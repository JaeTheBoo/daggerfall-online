// The skulls that say how hard a dungeon far from a city is (ui/dungeonSkulls.js): one, two or three on a row of their
// own under the words of a door's sign, the held map's label and an Overworld plate, and none near a city.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { DUNGEON_SKULL, DUNGEON_SKULL_ROW, DUNGEON_SKULL_URL, drawDungeonSkulls, dungeonSkullRow, dungeonSkullsWidth } from '../../src/ui/dungeonSkulls.js';
import { showWorldPlaque, destroyWorldPlaque } from '../../src/ui/worldPlaque.js';
import { frameSignature, resolveHover } from '../../src/systems/worldHover.js';
import { staticDoorName } from '../../src/systems/worldTooltips.js';
import { HeldMapWindow } from '../../src/ui/heldMap.js';
import { ENHANCED_CSS } from '../../src/ui/enhanced/enhancedStyle.js';
import { readPng } from '../../tools/pngIO.mjs';
import { SKULL_BOX } from '../../tools/dungeonSkull.mjs';
import { fakeDocument, withDocument } from '../fakeDocument.mjs';
import { travelHudDocument } from '../travelHudDocument.mjs';
import { travelMarksHost } from '../travelMarksHost.mjs';

/** The picture a canvas draws, which this test loads or fails by hand. */
const picture = { complete: false, naturalWidth: 0 };
const hadImage = globalThis.Image;
globalThis.Image = class {
  constructor() {
    return picture;
  }
};
after(() => {
  globalThis.Image = hadImage;
});
const load = ({ complete, width }) => Object.assign(picture, { complete, naturalWidth: width });
/** Everything `element` holds that is a row of skulls, by how many stand in each. */
const rowsIn = (element) => element.children.flatMap((child) => (child.className === 'dungeon-skulls' ? [child.children.length] : rowsIn(child)));
/** A door's sign as the crosshair on it paints it: what stands under the title. */
function signOf(place) {
  const document = fakeDocument();
  Object.assign(document, { querySelector: () => null });
  Object.assign(document.head, { appendChild() {}, querySelector: () => null });
  const had = { document: globalThis.document, window: globalThis.window, location: globalThis.location };
  const location = { search: '?skin=enhanced&touch=off' };
  Object.assign(globalThis, { document, location, window: { location, matchMedia: () => ({ matches: false }) } });
  destroyWorldPlaque();
  try {
    showWorldPlaque(resolveHover({ key: 'door:1', distance: 1, reach: 3.2 }, { name: () => staticDoorName('dungeonEntrance', place) }));
    const sign = document.body.children.find((child) => child.className === 'wplaque');
    return sign.children.filter((child) => child.className !== 'wplaque-title');
  } finally {
    destroyWorldPlaque();
    Object.assign(globalThis, had);
  }
}
const FAR_DOOR = Object.freeze({ locationName: 'The Old Maze', tier: 'regular', size: 'Large', far: 'Remote', skulls: 2 });

test('the picture is drawn at its own size, which fits a sign\'s line, on the page as on a canvas', () => {
  const png = readPng(readFileSync(new URL(DUNGEON_SKULL_URL)));
  assert.deepEqual({ width: png.width, height: png.height }, { width: DUNGEON_SKULL.width, height: DUNGEON_SKULL.height });
  assert.ok(png.width <= SKULL_BOX.width && png.height <= SKULL_BOX.height);
  assert.ok(ENHANCED_CSS.includes(`.dungeon-skulls img { display: block; width: ${png.width}px; height: ${png.height}px; image-rendering: pixelated; }`));
});

test('the picture is a dark skull with green light on its bone and red eyes', () => {
  const { width, height, data } = readPng(readFileSync(new URL(DUNGEON_SKULL_URL)));
  const texels = Array.from({ length: width * height }, (_, at) => [...data.subarray(at * 4, at * 4 + 4)]).filter((texel) => texel[3] > 0);
  assert.ok(texels.every((texel) => texel[3] === 255), 'hard edges');
  const red = texels.filter(([r, g, b]) => r > 200 && g < 60 && b < 60);
  const green = texels.filter(([r, g, b]) => g > 110 && g > r && g > b);
  const dark = texels.filter(([r, g, b]) => Math.max(r, g, b) < 80);
  assert.ok(red.length >= 4 && green.length >= 10 && dark.length > texels.length / 4, `${red.length} red, ${green.length} green, ${dark.length} dark of ${texels.length}`);
});

test('a row holds one picture a skull, hidden from a screen reader, and none is no row', () => {
  withDocument(() => {
    for (const none of [0, null, undefined]) assert.equal(dungeonSkullRow(none), null);
    const row = dungeonSkullRow(3);
    assert.equal(row.attrs['aria-hidden'], 'true');
    assert.deepEqual(row.children.map((skull) => [skull.tagName, skull.src, skull.alt]), Array(3).fill(['IMG', DUNGEON_SKULL_URL, '']));
  });
});

test('a far dungeon\'s door says its size and its distance on lines of their own, the skulls under them all', () => {
  const lines = signOf(FAR_DOOR);
  assert.deepEqual(lines.slice(0, 3).map((line) => line.textContent), ['To The Old Maze', 'Large', 'Remote']);
  assert.deepEqual(lines.slice(3).map((line) => [line.className, line.children.length]), [['dungeon-skulls', 2]]);
  const near = signOf({ ...FAR_DOOR, far: null, skulls: 0 });
  assert.deepEqual(near.map((line) => line.textContent), ['To The Old Maze', 'Large'], 'near a city: no word, no skull');
});

test('a sign whose skulls change is painted again, and any other keeps its shape', () => {
  const frame = (place) => resolveHover({ key: 'door:1', distance: 1, reach: 3.2 }, { name: () => staticDoorName('dungeonEntrance', place) });
  assert.notEqual(frameSignature(frame(FAR_DOOR)), frameSignature(frame({ ...FAR_DOOR, skulls: 3 })));
  assert.equal('skulls' in frame({ ...FAR_DOOR, far: null, skulls: 0 }), false);
});

test('the skulls stand under the held map\'s label, made again only when the label or their number changes', () => {
  const document = fakeDocument();
  let writes = 0;
  const label = document.createElement('div');
  let words = '';
  Object.defineProperty(label, 'textContent', {
    get: () => words,
    set: (text) => {
      words = text;
      label.children = [];
      writes++;
    },
  });
  const map = { _chrome: { label } };
  const say = (hit) => HeldMapWindow.prototype._sayLabel.call(map, hit);
  withDocument(() => {
    say({ label: 'Old Ruin (Remote)', skulls: 2 });
    assert.deepEqual([words, ...rowsIn(label)], ['Old Ruin (Remote)', 2]);
    say({ label: 'Old Ruin (Remote)', skulls: 2 });
    assert.equal(writes, 1, 'the pointer moved within one mark');
    say({ label: 'Old Ruin (Remote)', skulls: 3 });
    assert.deepEqual(rowsIn(label), [3]);
    say({ label: 'Daggerfall' });
    assert.deepEqual([words, ...rowsIn(label)], ['Daggerfall']);
    say(null);
    assert.equal(words, '');
  });
});

test('online the Overworld\'s plates carry a far dungeon\'s skulls, at a place near by and one far off; offline none does', async () => {
  const { setCityMaps } = await import('../../src/world/cityDistance.js');
  const { LOCATION_TYPES, mapPixelToLongitudeLatitude } = await import('../../src/formats/mapsFile.js');
  const placeAt = (x) => {
    const place = mapPixelToLongitudeLatitude(x, 250);
    return { longitude: place.x, latitude: place.y };
  };
  const dungeonAt = (x) => ({
    name: 'Old Ruin',
    hasDungeon: true,
    mapTableData: { mapId: 700 + x, ...placeAt(x) },
    dungeon: { blocks: [], recordElement: { header: { locationId: 42 } } },
  });
  setCityMaps({ regionCount: 1, getRegion: () => ({ mapTable: [{ ...placeAt(500), locationType: LOCATION_TYPES.TownCity }] }), baseLocationCount: () => 1 });
  try {
    const plates = (search) => {
      const { travelViewMarks } = travelMarksHost({
        params: new URLSearchParams(search),
        travelViewPlaces: () => [500, 800].map((x) => ({ key: `place:${x}`, summary: { name: 'Old Ruin', mapId: x, loc: dungeonAt(x) }, x: 0, z: 0 })),
        travelViewDungeons: () => [500, 800].map((x) => ({ key: `far:${x}`, found: true, loc: dungeonAt(x), row: { mapID: x }, x: 9, z: 9 })),
      });
      return Object.fromEntries(travelViewMarks().map((mark) => [mark.key, mark.skulls]));
    };
    assert.deepEqual(plates('online'), { 'place:500': undefined, 'place:800': 3, 'far:500': undefined, 'far:800': 3 });
    assert.deepEqual(new Set(Object.values(plates(''))), new Set([undefined]));
  } finally {
    setCityMaps(null);
  }
});

test('a plate draws the skulls under its words, in the middle, and draws again until the picture is there', async () => {
  const hud = await import('../../src/ui/travel/travelViewHud.js');
  const { doc, calls } = travelHudDocument();
  /** What a readout with one mark draws: each skull's box, and its words' boxes from the top line down. */
  const drawn = (skulls, more = {}) => {
    calls.length = 0;
    const mark = { key: 'place:1', x: 400, y: 300, front: true, pick: true, label: 'Old Ruin', sub: 'Remote', kind: 'place dungeon', ...more };
    hud.updateTravelViewHud({ feet: null, heading: null, yaw: 0, where: '', marks: [{ ...mark, ...(skulls ? { skulls } : {}) }] });
    const boxes = calls.filter(([name]) => name === 'drawImage').map(([, image, left, top, width, height]) => ({ skull: image === picture, left, top, width, height }));
    return { skulls: boxes.filter((box) => box.skull), words: boxes.filter((box) => !box.skull) };
  };
  const foot = (box) => box.top + box.height;
  const middle = (first, last) => (first.left + last.left + last.width) / 2;
  const middleHeight = (box) => box.top + box.height / 2;
  hud.showTravelViewHud({}, doc);
  try {
    const plain = drawn(0);
    assert.deepEqual([plain.skulls.length, plain.words.length], [0, 2]);
    load({ complete: false, width: 0 });
    assert.deepEqual([drawn(2).skulls.length, drawn(2).words.length], [0, 2], 'loading: the words alone, and the next frame draws again');
    load({ complete: true, width: DUNGEON_SKULL.width });
    for (const more of [{}, { key: 'far:1', kind: 'far dungeon', edge: true, y: 5000 }, { key: 'far:2', kind: 'far dungeon', edge: true, y: -5000 }]) {
      const { skulls: [first, second], words: [name, tier] } = drawn(2, more);
      assert.deepEqual([first.width, first.height, second.left - first.left], [DUNGEON_SKULL.width, DUNGEON_SKULL.height, DUNGEON_SKULL.width + DUNGEON_SKULL.gap]);
      assert.ok(foot(name) <= tier.top && foot(tier) <= first.top && first.top === second.top, 'the name, the tier, then the skulls');
      assert.ok(Math.abs(middle(first, second) - middle(tier, tier)) <= 1, 'in the middle of the words');
    }
    const far = drawn(2);
    assert.equal(far.words[0].top, plain.words[0].top - DUNGEON_SKULL_ROW, 'the plate stands higher by the row, which never covers its dungeon');
    assert.ok(Math.abs(foot(far.skulls[0]) - foot(plain.words[1])) < 1, 'to the whole pixel the skulls stand on');
    assert.equal(hud.travelViewHudPickAt(400, middleHeight(far.words[0])), 'place:1', 'a click on the raised name picks the dungeon');
    assert.equal(drawn(2).words.length, 0, 'a camera at rest: nothing drawn again');
    assert.equal(drawn(3).skulls.length, 3, 'another skull is another picture');
  } finally {
    hud.disposeTravelViewHud();
  }
});

test('the skulls are drawn unsmoothed, and the canvas is left as it was', () => {
  const smoothing = [];
  const context = { imageSmoothingEnabled: true, drawImage: () => smoothing.push(context.imageSmoothingEnabled) };
  load({ complete: true, width: DUNGEON_SKULL.width });
  assert.equal(drawDungeonSkulls(context, 2, 0, 0), true);
  assert.deepEqual(smoothing, [false, false]);
  assert.equal(context.imageSmoothingEnabled, true);
});

test('a picture that can never load leaves the words alone, once', () => {
  const pictures = [];
  const context = { drawImage: (...call) => pictures.push(call) };
  load({ complete: true, width: 0 });
  assert.equal(drawDungeonSkulls(context, 2, 0, 0), true);
  load({ complete: false, width: 0 });
  assert.equal(drawDungeonSkulls(context, 2, 0, 0), false);
  assert.equal(drawDungeonSkulls(context, 0, 0, 0), true);
  assert.equal(pictures.length, 0);
});
