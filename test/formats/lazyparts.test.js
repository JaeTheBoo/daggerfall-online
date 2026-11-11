// A location record's doors, its unknown bytes and its three block lists are read off MAPS.BSA's bytes when first
// asked for (formats/mapsFile.js): a session keeps every location, and those parts were half of what they weigh. These
// hold that a part asked for is exactly what the file holds - the layout written a second time here, for every
// location - that a record lists, copies and compares as it did, and that nothing is read for a record nobody asks.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { MapsFile } from '../../src/formats/mapsFile.js';

const ARENA2 = process.env.ARENA2_PATH;
const skipReal = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set or missing - real-data validation skipped' : false;
const rd = (f) => new Uint8Array(readFileSync(join(ARENA2, f)));
const fresh = () => { const m = new MapsFile(); m.load(rd('MAPS.BSA'), rd('CLIMATE.PAK'), rd('POLITIC.PAK')); m.autoDiscard = false; return m; };
const isLazy = (o, k) => typeof Object.getOwnPropertyDescriptor(o, k)?.get === 'function';
const isPlain = (o, k) => { const d = Object.getOwnPropertyDescriptor(o, k); return !!d && 'value' in d && d.writable && d.enumerable && d.configurable; };
/** Every part read on asking, by the record it stands on. */
const partsOf = (loc) => [
  [loc.exterior.recordElement, ['doors']],
  [loc.exterior, ['unknown1']],
  [loc.exterior.exteriorData, ['unknown2', 'blockIndex', 'blockNumber', 'blockCharacter', 'unknown4', 'unknown5']],
  ...(loc.hasDungeon ? [[loc.dungeon.recordElement, ['doors']], [loc.dungeon.header, ['unknown3']]] : []),
];

/** The layout written a second time: the parts of location `l` of a region, straight off its two records' bytes. */
function offTheBytes(maps, region, l) {
  const rec = maps._regions[region];
  const p = rec.mapPItem, pv = new DataView(p.buffer, p.byteOffset, p.byteLength);
  const count = new DataView(rec.mapNames.buffer, rec.mapNames.byteOffset, rec.mapNames.byteLength).getUint32(0, true);
  const doorsAt = (bytes, v, pos) => {
    const n = v.getUint32(pos, true);
    const doors = [];
    for (let i = 0, q = pos + 4; i < n; i++, q += 6) doors.push({ buildingDataIndex: v.getUint16(q, true), nullValue: bytes[q + 2], mask: bytes[q + 3], unknown1: bytes[q + 4], unknown2: bytes[q + 5] });
    return { doors, after: pos + 4 + n * 6 + 45 + 26 + 32 + 9, locationId: v.getUint16(pos + 4 + n * 6 + 33, true) };
  };
  const ext = doorsAt(p, pv, pv.getUint32(l * 4, true) + count * 4);
  const buildings = pv.getUint16(ext.after, true);
  const at = ext.after + 7 + buildings * 26 + 32;   // ExteriorData's map id, past its name
  const out = {
    doors: ext.doors,
    unknown1: [...p.subarray(ext.after + 2, ext.after + 7)],
    unknown2: [...p.subarray(at + 10, at + 14)],
    blockIndex: [...p.subarray(at + 17, at + 81)],
    blockNumber: [...p.subarray(at + 81, at + 145)],
    blockCharacter: [...p.subarray(at + 145, at + 209)],
    unknown4: [...p.subarray(at + 209, at + 243)],
    unknown5: Array.from({ length: 22 }, (_, i) => pv.getUint32(at + 252 + i * 4, true)),
    unknown6: pv.getUint32(at + 252 + 88 + 40, true),
    dungeon: null,
  };
  const d = rec.mapDItem, dv = new DataView(d.buffer, d.byteOffset, d.byteLength);
  const dungeons = d.byteLength ? dv.getUint32(0, true) : 0;
  for (let i = 0; i < dungeons; i++) {
    if (dv.getUint16(4 + i * 8 + 6, true) !== ext.locationId) continue;
    const el = doorsAt(d, dv, 4 + dungeons * 8 + dv.getUint32(4 + i * 8, true));
    out.dungeon = { doors: el.doors, unknown3: [...d.subarray(el.after + 12, el.after + 17)] };
    break;
  }
  return out;
}

test('every location: a part asked for is what the file holds, and the block names were resolved off the same lists', { skip: skipReal }, () => {
  const maps = fresh();
  let seen = 0, withDungeon = 0, doors = 0;
  for (let r = 0; r < maps.regionCount; r++) {
    const region = maps.getRegion(r);
    if (!region) continue;
    for (let l = 0; l < region.locationCount; l++) {
      const loc = maps.getLocation(r, l);
      if (!loc) continue;
      const want = offTheBytes(maps, r, l), where = `${region.name ?? r} ${l}`;
      const x = loc.exterior.exteriorData;
      assert.equal(loc.exterior.recordElement.doorCount, want.doors.length, where);
      assert.deepEqual(loc.exterior.recordElement.doors, want.doors, `${where}: the doors`);
      assert.deepEqual([...loc.exterior.unknown1], want.unknown1, `${where}: unknown1`);
      assert.deepEqual([...x.unknown2], want.unknown2, `${where}: unknown2`);
      assert.deepEqual([...x.blockIndex], want.blockIndex, `${where}: blockIndex`);
      assert.deepEqual([...x.blockNumber], want.blockNumber, `${where}: blockNumber`);
      assert.deepEqual([...x.blockCharacter], want.blockCharacter, `${where}: blockCharacter`);
      assert.deepEqual([...x.unknown4], want.unknown4, `${where}: unknown4`);
      assert.deepEqual(x.unknown5, want.unknown5, `${where}: unknown5`);
      assert.equal(x.unknown6, want.unknown6, `${where}: unknown6, read past them`);
      for (let i = 0; i < x.width * x.height; i++) assert.equal(x.blockNames[i], maps.resolveRmbBlockName(loc, x.blockIndex[i], x.blockNumber[i], x.blockCharacter[i]), `${where}: block ${i}`);
      assert.equal(loc.hasDungeon, !!want.dungeon, `${where}: its dungeon`);
      if (want.dungeon) {
        assert.deepEqual(loc.dungeon.recordElement.doors, want.dungeon.doors, `${where}: the dungeon's doors`);
        assert.deepEqual([...loc.dungeon.header.unknown3], want.dungeon.unknown3, `${where}: the dungeon's unknown3`);
        withDungeon++;
      }
      doors += want.doors.length;
      seen++;
    }
  }
  assert.ok(seen > 15000 && withDungeon > 4000 && doors > 500000, `the whole file: ${seen} locations, ${withDungeon} dungeons, ${doors} doors`);
});

test('a part is read when asked and is a plain member from then: the same value, its kind and length as the reader made it', { skip: skipReal }, () => {
  const maps = fresh();
  const loc = maps.getLocationByName('Daggerfall', 'Daggerfall');
  assert.ok(loc?.hasDungeon, 'a city with a dungeon under it');
  for (const [o, names] of partsOf(loc)) for (const k of names) assert.ok(isLazy(o, k), `${k}: not read yet`);
  const el = loc.exterior.recordElement;
  const doors = el.doors;
  assert.ok(Array.isArray(doors) && doors.length === el.doorCount && doors.length > 100);
  assert.deepEqual(Object.keys(doors[0]), ['buildingDataIndex', 'nullValue', 'mask', 'unknown1', 'unknown2']);
  assert.ok(isPlain(el, 'doors'), 'a plain member now');
  assert.equal(el.doors, doors, 'the very array at the next ask');
  const x = loc.exterior.exteriorData;
  const kinds = [[loc.exterior, 'unknown1', Uint8Array, 5], [x, 'unknown2', Uint8Array, 4], [x, 'blockIndex', Uint8Array, 64], [x, 'blockNumber', Uint8Array, 64],
    [x, 'blockCharacter', Uint8Array, 64], [x, 'unknown4', Uint8Array, 34], [x, 'unknown5', Array, 22], [loc.dungeon.header, 'unknown3', Uint8Array, 5]];
  for (const [o, k, kind, n] of kinds) {
    const v = o[k];
    assert.ok(v instanceof kind && v.length === n, `${k}: a ${kind.name} of ${n}`);
    assert.ok(isPlain(o, k) && o[k] === v, `${k}: kept`);
  }
  // a part is its own bytes, never a window on the file's
  const file = maps._regions[loc.regionIndex].mapPItem;
  const before = file.slice();
  x.blockIndex.fill(255); x.unknown4.fill(7); loc.exterior.unknown1.fill(9);
  assert.deepEqual(file, before, 'writing a part leaves the file as it was');
  const again = maps.readClassicLocation(loc.regionIndex, loc.locationIndex), want = offTheBytes(maps, loc.regionIndex, loc.locationIndex);
  assert.deepEqual([...again.exterior.exteriorData.blockIndex], want.blockIndex, 'and the next read of the place is the file\'s');
  assert.deepEqual([...again.exterior.exteriorData.unknown4], want.unknown4);
  assert.deepEqual([...again.exterior.unknown1], want.unknown1);
});

test('a record lists, copies and compares as it did', { skip: skipReal }, () => {
  const maps = fresh();
  const read = () => maps.getLocationByName('Daggerfall', 'Daggerfall');
  const loc = read();
  // the members in the reader's own order, read or not
  assert.deepEqual(Object.keys(loc.exterior), ['recordElement', 'buildingCount', 'unknown1', 'buildings', 'exteriorData']);
  assert.deepEqual(Object.keys(loc.exterior.exteriorData), ['anotherName', 'mapId', 'locationId', 'width', 'height', 'unknown2', 'letter1ForRMBName', 'portTownAndUnknown', 'unknown3',
    'blockIndex', 'blockNumber', 'blockCharacter', 'unknown4', 'unknown5', 'unknown6', 'blockNames']);
  assert.deepEqual(Object.keys(loc.exterior.recordElement), ['doorCount', 'doors', 'header']);
  assert.deepEqual(Object.keys(loc.dungeon.header), ['unknown1', 'unknown2', 'blockCount', 'unknown3']);
  // where a part is read from is in no listing
  for (const [o] of partsOf(loc)) {
    const hidden = Object.getOwnPropertySymbols(o);
    assert.equal(hidden.length, 2);
    assert.ok(hidden.every((s) => !Object.prototype.propertyIsEnumerable.call(o, s)), 'not enumerable');
    assert.deepEqual(Reflect.ownKeys({ ...o }).filter((k) => typeof k === 'symbol'), [], 'nor carried by a copy');
  }
  // a copy holds the parts as plain members; the text and a clone hold them too
  const copy = { ...loc.exterior.recordElement };
  assert.ok(isPlain(copy, 'doors') && copy.doors.length === loc.exterior.recordElement.doorCount);
  const text = JSON.parse(JSON.stringify(read()));
  assert.equal(text.exterior.recordElement.doors.length, loc.exterior.recordElement.doorCount);
  assert.equal(Object.keys(text.exterior.exteriorData.unknown4).length, 34);
  assert.equal(text.exterior.exteriorData.unknown5.length, 22);
  const clone = structuredClone(read());
  assert.deepEqual(clone.exterior.recordElement.doors, loc.exterior.recordElement.doors);
  assert.deepEqual(clone.dungeon.header.unknown3, loc.dungeon.header.unknown3);
  // two reads are one record, read or not, and a read one equals an unread one
  assert.deepStrictEqual(read(), read());
  assert.deepStrictEqual(read(), loc);
});

test('an assignment takes a part\'s place, read or not; a frozen record still answers', { skip: skipReal }, () => {
  const maps = fresh();
  const read = () => maps.getLocationByName('Daggerfall', 'Daggerfall');
  const a = read().exterior.recordElement;
  const none = [];
  a.doors = none;
  assert.ok(isPlain(a, 'doors') && a.doors === none, 'set before it was read');
  const b = read().exterior.exteriorData;
  const first = b.blockIndex, mine = new Uint8Array(64);
  b.blockIndex = mine;
  assert.ok(b.blockIndex === mine && first !== mine, 'set after it was read');
  b.unknown5 = null;
  assert.equal(b.unknown5, null);
  // frozen before any part is read: each ask reads it again, and nothing throws
  const f = read();
  Object.freeze(f.exterior.recordElement);
  Object.freeze(f.exterior.exteriorData);
  const d1 = f.exterior.recordElement.doors, d2 = f.exterior.recordElement.doors;
  assert.equal(d1.length, f.exterior.recordElement.doorCount);
  assert.deepEqual(d1, d2);
  assert.notEqual(d1, d2, 'read again: a frozen record keeps nothing new');
  assert.equal(f.exterior.exteriorData.unknown4.length, 34);
  assert.ok(isLazy(f.exterior.recordElement, 'doors'));
});

test('a dungeon header\'s unknown bytes are the five past its block count - the file holds zeros there, so only the text can say where', () => {
  const src = readFileSync(new URL('../../src/formats/mapsFile.js', import.meta.url), 'utf8');
  assert.ok(src.includes('      blockCount: v.getUint16(r.pos + 10, true),\n    };\n    Object.defineProperty(readFrom(header, bytes, r.pos + 12), \'unknown3\', DUNGEON_UNKNOWN3);\n    r.pos += 17;\n'));
  assert.ok(src.includes('const DUNGEON_UNKNOWN3 = lazy(\'unknown3\', (bytes, at) => bytes.slice(at, at + 5));'));
  // the exterior is born with two members and the rest join it as they are read: none is remade as another kind,
  // which would cost every record its fast shape
  assert.ok(src.includes('        exterior: {\n          recordElement: null,\n          buildingCount: 0,\n        },\n'));
});

test('nothing is read for a record nobody asks: a region walked by the boot\'s reads leaves every part unread', { skip: skipReal }, () => {
  const maps = fresh();
  const r = maps.getRegionIndex('Daggerfall'), region = maps.getRegion(r);
  let records = 0, unread = 0, parts = 0;
  for (let l = 0; l < region.locationCount; l++) {
    for (const loc of [maps.getLocation(r, l), maps.readClassicLocation(r, l)]) {
      if (!loc) continue;
      // what the boot and the map read of every row
      void loc.name; void loc.mapTableData.mapId; void loc.exterior.buildings.length; void loc.exterior.exteriorData.blockNames.length;
      void loc.exterior.exteriorData.width; void loc.exterior.recordElement.header.locationId; void loc.exterior.recordElement.doorCount;
      records++;
      for (const [o, names] of partsOf(loc)) for (const k of names) { parts++; if (isLazy(o, k)) unread++; }
    }
  }
  assert.ok(records > 1000);
  assert.equal(unread, parts, 'every part of every record still waits');
});
