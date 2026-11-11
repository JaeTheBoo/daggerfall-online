// The PDA's map: a PNG drawn in the service from our authored geography alone, decoded back here pixel by pixel - the
// provinces' tints, the sea, an exact pin past the Bay on its own ground, a ring for an event known only by its
// province, the picture's address that changes with the pins, and the open route Discord fetches.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { inflateSync } from 'node:zlib';
import { readFileSync } from 'node:fs';
import { pdaRig, snowflake, screenText, assertScreenOk } from '../pdaRig.mjs';
import { mapPins, drawMap, mapKey, pinPlace, pinSlot, MAP_PALETTE, IMAGE_W, IMAGE_H, MAP_SCALE, MAP_PATH, _resetPdaMapForTests } from '../../server-account/src/pdaMap.js';
import { encodePng, raster, crc32, fillRings, drawText, textWidth } from '../../server-account/src/pdaPng.js';
import { _resetPdaEventsForTests } from '../../server-account/src/pdaEvents.js';
import { PROVINCES, provinceAt } from '../../src/world/tamriel/tamrielGeography.js';
import { bayToPicture, pictureToBay } from '../../src/world/tamriel/tamrielFrame.js';

/** A PNG read back: its size, colour type, palette and each pixel's index. */
function decode(bytes) {
  const b = Buffer.from(bytes);
  assert.deepEqual([...b.subarray(0, 8)], [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
  let at = 8;
  let w = 0, h = 0, type = -1, palette = [];
  const idat = [];
  while (at < b.length) {
    const len = b.readUInt32BE(at);
    const kind = b.toString('latin1', at + 4, at + 8);
    const data = b.subarray(at + 8, at + 8 + len);
    assert.equal(b.readUInt32BE(at + 8 + len), crc32(b.subarray(at + 4, at + 8 + len)), `${kind}'s CRC`);
    if (kind === 'IHDR') [w, h, type] = [data.readUInt32BE(0), data.readUInt32BE(4), data[9]];
    if (kind === 'PLTE') for (let i = 0; i < data.length; i += 3) palette.push([data[i], data[i + 1], data[i + 2]]);
    if (kind === 'IDAT') idat.push(data);
    at += 12 + len;
  }
  const rows = inflateSync(Buffer.concat(idat));
  const px = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) {
    assert.equal(rows[y * (w + 1)], 0, 'no filter');
    px.set(rows.subarray(y * (w + 1) + 1, (y + 1) * (w + 1)), y * w);
  }
  return { w, h, type, palette, at: (x, y) => px[Math.round(y) * w + Math.round(x)] };
}

/** A world event as the events module makes one. */
const ev = (o) => ({ key: o.key ?? `${o.family}:x`, title: o.title ?? 'An event', where: 'somewhere', live: true, startAt: null, endAt: null, lane: 0, ...o });

test('PDA png: an indexed PNG round-trips through zlib, every chunk\'s CRC good; the fill leaves no gap on a shared edge; the font is three wide', async () => {
  const r = raster(10, 6, 0);
  fillRings(r, [[[0, 0], [5, 0], [5, 6], [0, 6]]], 1);
  fillRings(r, [[[5, 0], [10, 0], [10, 6], [5, 6]]], 2);
  const d = decode(await encodePng(r, [[0, 0, 0], [255, 0, 0], [0, 0, 255]]));
  assert.deepEqual([d.w, d.h, d.type], [10, 6, 3]);
  assert.deepEqual([d.at(4, 3), d.at(5, 3)], [1, 2], 'two shapes meet with no gap and no overlap');
  assert.equal(textWidth('AB', 2), 14);
  const t = raster(3, 5, 0);
  drawText(t, 'I', 0, 0, 1);
  assert.deepEqual([...t.px], [1, 1, 1, 0, 1, 0, 0, 1, 0, 0, 1, 0, 1, 1, 1]);
});

test('PDA map: the provinces in their tints, the sea dark, an exact pin past the Bay on its own ground, a ring for an event known only by its province', async () => {
  _resetPdaMapForTests();
  // a gate in Skyrim's lane, at a world pixel inside Skyrim, past the Bay
  const [bx, by] = pictureToBay(160, 52).map(Math.floor);
  assert.equal(provinceAt(...bayToPicture(bx + 0.5, by + 0.5)).key, 'Skyrim');
  const gate = ev({ family: 'gate', lane: 3, px: bx + 0.5, py: by + 0.5 });
  const hollow = ev({ family: 'abyss', lane: 4, live: false, startAt: 1 });
  const pins = mapPins([gate, { ...hollow, live: true }], 0);
  assert.equal(pins.length, 2);
  assert.equal(pins[0].exact, true);
  assert.equal(pins[1].exact, false);
  const d = decode(await drawMap(pins));
  assert.deepEqual([d.w, d.h, d.type], [IMAGE_W, IMAGE_H, 3]);
  assert.equal(d.palette.length, MAP_PALETTE.length);
  const skyrim = PROVINCES.findIndex((p) => p.key === 'Skyrim');
  assert.deepEqual(d.palette[d.at(150 * MAP_SCALE, 58 * MAP_SCALE)], MAP_PALETTE[24 + skyrim], 'Skyrim\'s own tint');
  assert.ok([0, 1, 2].includes(d.at(10 * MAP_SCALE, 150 * MAP_SCALE)), 'the western sea');
  assert.equal(d.at(pins[0].x * MAP_SCALE, pins[0].y * MAP_SCALE), pinSlot('gate'), 'the pin at its own place');
  const ring = pins[1];
  assert.equal(d.at(ring.x * MAP_SCALE + 7, ring.y * MAP_SCALE), pinSlot('abyss'), 'a ring round the province\'s name');
  assert.notEqual(d.at(ring.x * MAP_SCALE, ring.y * MAP_SCALE), pinSlot('abyss'), 'hollow: no place is claimed');
});

test('PDA map: a place past the Bay that lands outside its own province is never pinned as exact; places without one are left off', () => {
  // Skyrim's lane, but a pixel in Hammerfell
  const [bx, by] = pictureToBay(84, 96).map(Math.floor);
  const p = pinPlace(ev({ family: 'gate', lane: 3, px: bx + 0.5, py: by + 0.5 }));
  assert.equal(p.exact, false);
  assert.equal(provinceAt(p.x, p.y - 6).key, 'Skyrim', 'its province\'s name instead');
  assert.equal(pinPlace(ev({ family: 'spire' })), null);
  assert.equal(pinPlace(ev({ family: 'siege' })), null);
  assert.equal(pinPlace(ev({ family: 'serpent' })), null, 'a serpent nobody has placed');
  const k = pinPlace(ev({ family: 'ketch', lane: 3, station: 'Solitude' }));
  assert.deepEqual([k.x, k.y, k.exact], [136, 26, true]);
  assert.equal(pinPlace(ev({ family: 'ketch', lane: 0, station: 'Daggerfall' })).exact, true);
});

test('PDA map: the address changes with the pins and only with them; the open route answers a PNG, drawn once for the same moment', async () => {
  _resetPdaMapForTests();
  _resetPdaEventsForTests();
  const a = mapPins([ev({ family: 'gate', lane: 3 })], 0);
  const b = mapPins([ev({ family: 'gate', lane: 5 })], 0);
  assert.equal(mapKey(a), mapKey(mapPins([ev({ family: 'gate', lane: 3 })], 0)));
  assert.notEqual(mapKey(a), mapKey(b));
  const r = await pdaRig();
  const res = await r.fetch(`https://accounts.invalid${MAP_PATH}?v=anything`);
  assert.equal(res.status, 200);
  assert.equal(res.headers.get('content-type'), 'image/png');
  assert.match(res.headers.get('cache-control'), /public/);
  const one = new Uint8Array(await res.arrayBuffer());
  decode(one);
  const two = new Uint8Array(await (await r.fetch(`https://accounts.invalid${MAP_PATH}`)).arrayBuffer());
  assert.deepEqual(two, one, 'the same moment, the same picture');
  assert.equal((await r.fetch(`https://accounts.invalid${MAP_PATH}`, { method: 'POST', body: '{}' })).status, 405);
});

test('PDA map: the screen shows the picture by its state\'s address, its legend numbered, to anyone', async () => {
  _resetPdaMapForTests();
  _resetPdaEventsForTests();
  const r = await pdaRig();
  const s = assertScreenOk(await r.press({ id: snowflake(), username: 'x' }, 'open:map', { message: { flags: 1 << 15 } }), 'map');
  const gallery = JSON.stringify(s.data.components).match(/"url":"([^"]+)"/)[1];
  assert.match(gallery, /^https:\/\/accounts\.invalid\/v1\/pda\/map\.png\?v=[0-9a-f]{8}$/);
  assert.match(screenText(s), /\*\*1\*\* [●○]/);
});

test('PDA map: drawn from our authored geography alone - no reader of the game\'s files, no picture of them', () => {
  for (const f of ['server-account/src/pdaMap.js', 'server-account/src/pdaPng.js']) {
    const src = readFileSync(new URL(`../../${f}`, import.meta.url), 'utf8');
    const imports = [...src.matchAll(/from '([^']+)'/g)].map((m) => m[1]);
    assert.ok(imports.every((p) => !p.includes('/formats/') && !/\.(png|img|bsa|cif)$/i.test(p)), `${f} reads no game file`);
    const world = imports.filter((p) => p.includes('/world/'));
    assert.ok(world.every((p) => /tamriel\/(tamrielGeography|tamrielFrame|tamrielLand)\.js$/.test(p)), `${f}: the authored geography alone`);
  }
});
