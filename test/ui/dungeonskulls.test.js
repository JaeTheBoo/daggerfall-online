// The skulls that say how hard a dungeon far from a city is (ui/dungeonSkulls.js): one, two or three before the
// distance on a door's sign, after the held map's label and on an Overworld plate, and none near a city.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { DUNGEON_SKULL, DUNGEON_SKULL_URL, drawDungeonSkulls, dungeonSkullRow, dungeonSkullsWidth } from '../../src/ui/dungeonSkulls.js';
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
/** A door's sign as the crosshair on it paints it: its lines under the title. */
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
    return sign.children.filter((child) => child.className === 'wplaque-sub');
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

test('a far dungeon\'s door says its size and its distance on lines of their own, the skulls before the distance', () => {
  const lines = signOf(FAR_DOOR);
  assert.deepEqual(lines.map(rowsIn), [[], [], [2]]);
  assert.deepEqual(lines.slice(0, 2).map((line) => line.textContent), ['To The Old Maze', 'Large']);
  assert.deepEqual(lines[2].children.map((child) => child.className || child.textContent), ['dungeon-skulls', 'Remote']);
  const near = signOf({ ...FAR_DOOR, far: null, skulls: 0 });
  assert.deepEqual([near.length, ...near.flatMap(rowsIn)], [2], 'near a city: no line, no skull');
});

test('a sign whose skulls change is painted again, and any other keeps its shape', () => {
  const frame = (place) => resolveHover({ key: 'door:1', distance: 1, reach: 3.2 }, { name: () => staticDoorName('dungeonEntrance', place) });
  assert.notEqual(frameSignature(frame(FAR_DOOR)), frameSignature(frame({ ...FAR_DOOR, skulls: 3 })));
  assert.equal('skulls' in frame({ ...FAR_DOOR, far: null, skulls: 0 }), false);
});

test('the held map\'s label is followed by the skulls, made again only when the label or their number changes', () => {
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

test('a plate draws the skulls before its second line, the two centred together, and draws again until the picture is there', async () => {
  const hud = await import('../../src/ui/travel/travelViewHud.js');
  const { doc, calls } = travelHudDocument();
  /** The pictures a readout with one plate draws: each skull's box, and the second line's. */
  const drawn = (skulls) => {
    calls.length = 0;
    hud.updateTravelViewHud({ feet: null, heading: null, yaw: 0, where: '', marks: [{ key: 'place:1', x: 400, y: 300, front: true, label: 'Old Ruin', sub: 'Remote', kind: 'place dungeon', ...(skulls ? { skulls } : {}) }] });
    const pictures = calls.filter(([name]) => name === 'drawImage');
    return { drew: pictures.length > 0, skulls: pictures.filter(([, image]) => image === picture).map((call) => call.slice(2)), line: pictures.filter(([, image]) => image !== picture).at(-1) };
  };
  hud.showTravelViewHud({}, doc);
  try {
    const plain = drawn(0);
    assert.deepEqual(plain.skulls, []);
    load({ complete: false, width: 0 });
    assert.deepEqual([drawn(2).skulls, drawn(2).drew], [[], true], 'loading: the words alone, and the next frame draws again');
    load({ complete: true, width: DUNGEON_SKULL.width });
    const far = drawn(2);
    const [first, second] = far.skulls;
    assert.deepEqual([first.slice(2), second.slice(2)], Array(2).fill([DUNGEON_SKULL.width, DUNGEON_SKULL.height]));
    assert.equal(second[0] - first[0], dungeonSkullsWidth(1));
    const [, , wordsLeft, , wordsWidth] = far.line;
    assert.ok(second[0] + DUNGEON_SKULL.width <= wordsLeft, 'the skulls end before the words');
    assert.ok(Math.abs((first[0] + wordsLeft + wordsWidth) / 2 - (plain.line[2] + wordsWidth / 2)) <= 1, 'centred where the words alone would be');
    assert.equal(drawn(2).drew, false, 'a camera at rest: nothing drawn again');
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
