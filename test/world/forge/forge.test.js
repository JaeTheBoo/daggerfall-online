// The Forge: Daggerfall Online's own blocks - the grid's rooms, ways and stairs, every part one walk apart; the mesh's faces
// wound as Daggerfall's are, in the swappable archives by role; the block's markers, torches and way out; the dungeon's
// edge contracts, names and ids, the same on every client.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { Collider } from '../../../src/player/collider.js';
import { laneRandom } from '../../../src/world/dungeon/plan/seedLanes.js';
import { RDB_RESOURCE_TYPES } from '../../../src/formats/blocksFile.js';
import { DOOR_TYPE } from '../../../src/world/meshReader.js';
import { RDB_SIDE } from '../../../src/world/rdbLayout.js';
import {
  FORGE,
  DEFAULT_STYLE,
  CELL,
  FORGE_SIDES,
  openingCell,
  forgeBlockLayout,
  forgeLayoutError,
  forgeComponents,
} from '../../../src/world/forge/forgeGrid.js';
import { forgeMeshes, pillarCorners, FORGE_TILE_M, FORGE_STAIR_STEPS, PILLAR_HALF_M, DOORWAY_HALF_M, JAMB_DEPTH_M, LINTEL_M } from '../../../src/world/forge/forgeMesh.js';
import { forgeBlockRecord, forgeDfBlock, soundLayout, exitSpot, courtRoom, MARK_M, FORGE_MARK, TORCH_FLAT, DOOR } from '../../../src/world/forge/forgeBlock.js';
import { FORGE_ROLE, FORGE_EXIT_TEXTURE } from '../../../src/world/forge/forgePictures.js';
import { FORGE_PEOPLE, forgePeopleOf, forgeCastOf } from '../../../src/world/forge/forgePeople.js';
import { isNpcFlat } from '../../../src/world/npcFlatArchives.js';
import { layoutRdbBlock } from '../../../src/world/rdbLayout.js';
import { transformPoint } from '../../../src/world/mat4.js';
import { GLOBAL_SCALE } from '../../../src/world/meshReader.js';
import {
  forgeDungeonSpec,
  forgeLocation,
  forgeBlockName,
  isForgeName,
  forgeStyleOf,
  FORGE_MODEL_BASE,
  FORGE_BLOCK_INDEX,
  FORGE_VERSION,
  FORGE_DOOR_MODEL,
  FORGE_KEEP_LOCATED,
  FORGE_MODEL_WINDOW,
  forgeTakes,
} from '../../../src/world/forge/forgeDungeon.js';
import { customModelFor } from '../../../src/world/customModels.js';
import { DUNGEON_TYPES } from '../../../src/formats/mapsFile.js';

const N = FORGE.grid;
const at = (x, z) => z * N + x;
const IDENTITY = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];

/** A random spec on its own lane: 1 to 3 storeys, up to two openings a side. */
function randomSpec(seed) {
  const r = laneRandom(seed * 7919);
  const storeys = r.int(1, 3);
  const openings = [];
  for (let side = 0; side < 4; side++) for (let k = r.int(0, 2); k > 0; k--) openings.push({ side, cell: r.int(FORGE.edgeLo, FORGE.edgeHi), storey: r.int(0, storeys - 1) });
  return { seed, storeys, openings };
}

test('the grid fits Daggerfall\'s block square: 16 cells of 3.2 m, storeys 6.4 m apart', () => {
  assert.equal(FORGE.grid * FORGE.cellM, RDB_SIDE);
  assert.ok(FORGE.storeyM > 5.6 + 0.4, 'the tallest room keeps a slab under the storey over it');
});

test('every block is one walk: two thousand specs, each room, landing and opening joined; the same spec, the same block', () => {
  for (let seed = 1; seed <= 2000; seed++) {
    const spec = randomSpec(seed);
    const block = forgeBlockLayout(spec);
    assert.equal(forgeLayoutError(block), null, `seed ${seed}`);
  }
  const a = forgeBlockLayout(randomSpec(42)),
    b = forgeBlockLayout(randomSpec(42));
  assert.deepEqual(a.rooms, b.rooms);
  assert.deepEqual([...a.kind[0]], [...b.kind[0]]);
});

test('a block closes its own edges but where an opening passes; a room keeps rock between it and the edge', () => {
  const spec = { seed: 9, storeys: 2, openings: [{ side: 0, cell: 5, storey: 0 }, { side: 3, cell: 11, storey: 1 }] };
  const block = forgeBlockLayout(spec);
  for (let s = 0; s < block.storeys; s++)
    for (let k = 0; k < N; k++)
      for (const [x, z] of [
        [k, 0],
        [k, N - 1],
        [0, k],
        [N - 1, k],
      ]) {
        const open = block.kind[s][at(x, z)] !== CELL.ROCK;
        const opening = spec.openings.some((o) => o.storey === s && openingCell(o.side, o.cell).join() === [x, z].join());
        assert.equal(open, opening, `storey ${s} rim ${x},${z}`);
      }
  for (const r of block.rooms) assert.ok(r.x >= 1 && r.z >= 1 && r.x + r.w <= N - 1 && r.z + r.d <= N - 1);
  // and the mesh agrees: no wall across an opening, a wall on every other rim edge it meets
  const col = new Collider(() => -1000);
  for (const m of forgeMeshes(block)) col.addMesh('dungeon', m.positions, m.indices, IDENTITY);
  for (const o of spec.openings) {
    const [x, z] = openingCell(o.side, o.cell);
    const [dx, dz] = FORGE_SIDES[o.side];
    const out = col.raycastHit([x * FORGE.cellM + 1.6, -o.storey * FORGE.storeyM + 1, z * FORGE.cellM + 1.6], [dx, 0, dz], 3);
    assert.ok(!Number.isFinite(out?.dist), `the way out at ${x},${z} is open`);
  }
});

test('rooms take their type\'s shapes: halls an L two times in five, caves a rough ellipse with an uneven roof', () => {
  const count = (shape) => {
    const out = { rect: 0, ell: 0, cave: 0, cells: 0, full: 0, heights: new Set() };
    for (let seed = 1; seed <= 200; seed++) {
      const block = forgeBlockLayout({ seed, storeys: 1, style: { ...DEFAULT_STYLE, roomCells: [4, 7], shape } });
      assert.equal(forgeLayoutError(block), null);
      for (const area of block.rooms) {
        out[area.shape]++;
        let cells = 0;
        for (let z = area.z; z < area.z + area.d; z++)
          for (let x = area.x; x < area.x + area.w; x++)
            if (block.room[0][at(x, z)] === area.id) {
              cells++;
              out.heights.add(block.height[0][at(x, z)]);
            }
        out.cells += cells;
        out.full += area.w * area.d;
      }
    }
    return out;
  };
  const halls = count('mixed');
  assert.ok(halls.ell > 0 && halls.rect > 0 && halls.cave === 0, 'halls: rectangles and Ls');
  const caves = count('cave');
  assert.ok(caves.cave > 0 && caves.rect === 0);
  assert.ok(caves.cells < caves.full * 0.95, 'a cave leaves its corners to the rock');
  assert.ok(caves.heights.size > 3 && [...caves.heights].every((h) => h >= FORGE.corridorH && h <= 5.6), 'its roof uneven, under the storey above');
  assert.equal(count('rect').ell, 0);
});

test('stairs join the storeys: a landing above and one below, the run between, and the storeys one graph', () => {
  const block = forgeBlockLayout({ seed: 3, storeys: 3 });
  assert.equal(block.stairs.length, 2);
  for (const st of block.stairs) {
    assert.equal(st.cells.length, FORGE.stairCells);
    for (const [x, z] of st.cells) {
      assert.equal(block.kind[st.top][at(x, z)], CELL.STAIR);
      assert.equal(block.kind[st.top + 1][at(x, z)], CELL.STAIR);
    }
    assert.notEqual(block.kind[st.top][at(...st.topLanding)], CELL.ROCK);
    assert.notEqual(block.kind[st.top + 1][at(...st.bottomLanding)], CELL.ROCK);
  }
  assert.equal(forgeComponents(block).count, 1);
});

test('the mesh: floors face up, ceilings down and walls inward, as the collider reads Daggerfall\'s own faces', () => {
  const block = forgeBlockLayout({ seed: 7, storeys: 2, openings: [{ side: 0, cell: 5, storey: 0 }] });
  const col = new Collider(() => -1000);
  for (const m of forgeMeshes(block)) col.addMesh('dungeon', m.positions, m.indices, IDENTITY);
  let walls = 0,
    front = 0;
  for (let s = 0; s < block.storeys; s++)
    for (let z = 0; z < N; z++)
      for (let x = 0; x < N; x++) {
        const k = block.kind[s][at(x, z)];
        if (k !== CELL.ROOM && k !== CELL.CORRIDOR) continue;
        const p = [x * FORGE.cellM + 1.6, -s * FORGE.storeyM + 1, z * FORGE.cellM + 1.6];
        const down = col.raycastHit(p, [0, -1, 0], 3);
        assert.ok(down && Math.abs(down.dist - 1) < 1e-3 && !down.back, `a floor under ${s}:${x},${z}`);
        const up = col.raycastHit(p, [0, 1, 0], 8);
        assert.ok(up && !up.back, `a ceiling over ${s}:${x},${z}`);
        for (const [dx, dz] of FORGE_SIDES) {
          const hit = col.raycastHit(p, [dx, 0, dz], 60);
          if (!Number.isFinite(hit?.dist)) continue;
          walls++;
          if (!hit.back) front++;
        }
      }
  assert.ok(front / walls > 0.97, `walls seen from inside (${front} of ${walls}; a well's side meets a room's wall back to back)`);
});

test('a room meets a corridor through a doorway: jambs narrow the edge, a lintel spans it, the way stays open', () => {
  let frames = 0;
  for (let seed = 1; seed <= 20; seed++) {
    const block = forgeBlockLayout({ seed, storeys: 1 });
    const col = new Collider(() => -1000);
    for (const m of forgeMeshes(block)) col.addMesh('dungeon', m.positions, m.indices, IDENTITY);
    for (let z = 1; z < N - 1; z++)
      for (let x = 1; x < N - 1; x++) {
        if (block.kind[0][at(x, z)] !== CELL.ROOM) continue;
        for (const [dx, dz] of FORGE_SIDES) {
          if (block.kind[0][at(x + dx, z + dz)] !== CELL.CORRIDOR) continue;
          frames++;
          const centre = [x * FORGE.cellM + 1.6, 1, z * FORGE.cellM + 1.6];
          const through = col.raycastHit(centre, [dx, 0, dz], 1.6 + JAMB_DEPTH_M + 0.1);
          assert.ok(!Number.isFinite(through?.dist), `seed ${seed}: the doorway at ${x},${z} is open`);
          const off = DOORWAY_HALF_M + 0.35;
          const beside = [centre[0] - dz * off, 1, centre[2] + dx * off];
          const jamb = col.raycastHit(beside, [dx, 0, dz], 3);
          assert.ok(jamb && Math.abs(jamb.dist - 1.6) < 1e-3 && !jamb.back, `seed ${seed}: a jamb beside it`);
          const high = col.raycastHit([centre[0], LINTEL_M + 0.2, centre[2]], [dx, 0, dz], 3);
          assert.ok(high && Math.abs(high.dist - 1.6) < 1e-3, `seed ${seed}: the lintel over it`);
        }
      }
  }
  assert.ok(frames > 20, `${frames} doorways`);
});

test('the mesh: only the swappable archives, each by its role; UVs in world metres, a tile to 3.2 m', () => {
  const block = forgeBlockLayout({ seed: 11, storeys: 2 });
  const meshes = forgeMeshes(block, { sets: { room: (id) => (id % 2 ? 123 : 122), corridor: 120 } });
  for (const m of meshes)
    for (const sm of m.subMeshes) {
      assert.ok([120, 122, 123, 124, 168].includes(sm.textureArchive), `${sm.textureArchive}`);
      assert.ok(Object.values(FORGE_ROLE).includes(sm.textureRecord));
    }
  // a floor's UV is its world place over the tile
  const m = meshes[0];
  for (let v = 0; v < m.positions.length / 3; v++)
    if (m.normals[v * 3 + 1] === 1 && Math.abs(m.positions[v * 3 + 1]) < 1e-6) {
      assert.ok(Math.abs(m.uvs[v * 2] - m.positions[v * 3] / FORGE_TILE_M) < 1e-5);
      assert.ok(Math.abs(m.uvs[v * 2 + 1] - m.positions[v * 3 + 2] / FORGE_TILE_M) < 1e-5);
    }
  assert.ok(FORGE_STAIR_STEPS > 0 && FORGE.storeyM / FORGE_STAIR_STEPS <= 0.5, 'a step a body climbs (the collider\'s 0.5 m step)');
});

test('a great room stands pillars at its inner corners, faced outward, and no marker or torch stands in one', () => {
  const style = { rooms: [1, 2], roomCells: [5, 7], roomH: [4.8, 5.6], minLeaf: 7 };
  let pillars = 0;
  for (let seed = 1; seed <= 40; seed++) {
    const spec = { seed, storeys: 1, style, start: seed % 2 === 0 };
    const rec = forgeBlockRecord(spec, { models: (level) => 10 + level, exitModel: 19 });
    const corners = rec.layout.rooms.flatMap((area) => pillarCorners(rec.layout, area));
    pillars += corners.length;
    const col = new Collider(() => -1000);
    col.addMesh('dungeon', rec.models[0][1].positions, rec.models[0][1].indices, IDENTITY);
    for (const [cx, cz] of corners) {
      const hit = col.raycastHit([cx + 1.2, 1, cz + 0.1], [-1, 0, 0], 2);
      assert.ok(hit && Math.abs(hit.dist - (1.2 - PILLAR_HALF_M)) < 1e-3 && !hit.back, 'the pillar\'s face, seen from the room');
    }
    for (const o of rec.rdbBlock.objectRootList[0].rdbObjects) {
      if (o.type === RDB_RESOURCE_TYPES.Model) continue;
      const x = o.xPos * GLOBAL_SCALE,
        z = o.zPos * GLOBAL_SCALE;
      for (const [cx, cz] of corners) assert.ok(Math.hypot(x - cx, z - cz) > PILLAR_HALF_M + 0.4, `seed ${seed}: an object clear of the pillar`);
    }
  }
  assert.ok(pillars > 20, `pillars stood (${pillars})`);
});

test('doors: Daggerfall\'s action doors to the layout, hinged at a jamb and closing the doorway, one to a corridor cell, low locks', () => {
  let doors = 0,
    locked = 0;
  for (let seed = 1; seed <= 30; seed++) {
    const spec = { seed, storeys: 2, style: { ...DEFAULT_STYLE, doors: 1 }, start: seed % 3 === 0 };
    const rec = forgeBlockRecord(spec, { models: (level) => 10 + level, exitModel: 19, doorModelId: 20 });
    const models = new Map(rec.models);
    const refs = rec.rdbBlock.modelReferenceList;
    if (refs.some((ref) => ref.modelIdNum === 20)) assert.equal(refs.find((ref) => ref.modelIdNum === 20).description, 'DOR');
    const lay = layoutRdbBlock(forgeDfBlock('NFTEST01.RDB', 1, 0, rec.rdbBlock), 0, false, (id) => models.get(id));
    const swept = new Set();
    for (const door of lay.actionDoors) {
      doors++;
      if (door.startingLockValue) locked++;
      assert.ok([0, 2, 4, 6].includes(door.startingLockValue));
      const hinge = transformPoint(door.matrix, 0, 1, 0),
        far = transformPoint(door.matrix, DOOR.w, 1, 0);
      // both ends on one cell edge's line, DOOR.w apart, the doorway between them
      assert.ok(Math.abs(Math.hypot(far[0] - hinge[0], far[2] - hinge[2]) - DOOR.w) < 1e-4);
      const mid = [(hinge[0] + far[0]) / 2, (hinge[2] + far[2]) / 2];
      const along = Math.abs(far[0] - hinge[0]) > 1e-3 ? 0 : 2;
      const cellMid = (Math.floor(mid[along === 0 ? 0 : 1] / FORGE.cellM) + 0.5) * FORGE.cellM;
      assert.ok(Math.abs(mid[along === 0 ? 0 : 1] - cellMid) < 1e-4, 'centred on its cell\'s edge');
      const key = `${Math.round(mid[0] * 10)}:${Math.round(mid[1] * 10)}:${Math.round(hinge[1])}`;
      assert.ok(!swept.has(key), 'one door to a doorway');
      swept.add(key);
    }
  }
  assert.ok(doors > 30, `${doors} doors`);
  assert.ok(locked > 0 && locked < doors * 0.4, `${locked} locked`);
});

test('the block: its storeys\' models, Daggerfall\'s markers on quiet floor, torches and their lights; the way in\'s exit door', () => {
  const ids = [];
  const spec = { seed: 21, storeys: 2, openings: [{ side: 1, cell: 7, storey: 0 }], start: true };
  const rec = forgeBlockRecord(spec, { models: (s) => (ids.push(100 + s), 100 + s), exitModel: 199 });
  const objects = rec.rdbBlock.objectRootList[0].rdbObjects;
  assert.equal(new Set(objects.map((o) => o.position)).size, objects.length, 'each object its own position');
  assert.deepEqual(
    rec.models.map(([id]) => id),
    [100, 101, 199],
  );
  const exit = rec.models.find(([id]) => id === 199)[1];
  assert.equal(exit.doors.length, 1);
  assert.equal(exit.doors[0].type, DOOR_TYPE.DUNGEON_EXIT);
  assert.deepEqual([exit.subMeshes[0].textureArchive, exit.subMeshes[0].textureRecord], [...FORGE_EXIT_TEXTURE]);
  const flats = objects.filter((o) => o.type === RDB_RESOURCE_TYPES.Flat).map((o) => o.resources.flatResource);
  const count = (archive, record) => flats.filter((f) => f.textureArchive === archive && f.textureRecord === record).length;
  assert.equal(count(199, FORGE_MARK.start), 1);
  assert.equal(count(199, FORGE_MARK.enter), 1);
  assert.ok(count(199, FORGE_MARK.foe) >= rec.layout.rooms.length - 1, 'a foe a room, but the way in\'s');
  assert.ok(count(199, FORGE_MARK.questSpawn) >= 1 && count(199, FORGE_MARK.questItem) >= 1, 'a quest may stand here');
  const torches = count(...TORCH_FLAT),
    lights = objects.filter((o) => o.type === RDB_RESOURCE_TYPES.Light).length;
  assert.ok(torches >= rec.layout.rooms.length && torches === lights, 'a light for every torch');
  // the same spec is the same block
  assert.deepEqual(forgeBlockRecord(spec, { models: (s) => 100 + s, exitModel: 199 }).rdbBlock, rec.rdbBlock);
  assert.equal(forgeLayoutError(soundLayout({ seed: 5, storeys: 3 })), null);
});

test('a block\'s people stand in its greatest room but the way in\'s, at their lift over its floor, as Daggerfall gave them, and no foe stands there; a block of none is as it was', () => {
  const people = forgePeopleOf('s0000205.rdb');
  assert.equal(people.length, 7, 'read by its name in any case');
  assert.deepEqual(forgePeopleOf('N0000001.RDB'), []);
  const tower = location();
  tower.dungeon.blocks[1] = { ...tower.dungeon.blocks[1], blockName: 'S0000180.RDB' };
  // S0000003.RDB, the fixture's third square, is the Crux's: its hint-giver (1792) shows a text and leads no chain
  assert.deepEqual(forgeDungeonSpec(tower).blocks.map((b) => b.people.map((p) => p.faction)), [[], [363], [1792]], 'the spec hands each square its block\'s people');
  assert.ok(Object.keys(FORGE_PEOPLE).every((name) => /^[NSW]\d{7}\.RDB$/.test(name)), 'named by Daggerfall\'s blocks');
  const opts = { models: (s) => 100 + s, exitModel: 199 };
  // 4 and 27: the way-in room is the block's greatest
  for (const seed of [3, 4, 21, 27, 77, 400, 9001]) {
    const spec = { seed, storeys: 2, openings: [{ side: 1, cell: 7, storey: 0 }], start: true };
    assert.deepEqual(forgeBlockRecord({ ...spec, people: [] }, opts).rdbBlock, forgeBlockRecord(spec, opts).rdbBlock, 'none: as it was');
    const rec = forgeBlockRecord({ ...spec, people }, opts), L = rec.layout, exitRoom = exitSpot(L).room;
    const court = courtRoom(L, exitRoom);
    assert.ok(L.rooms.length === 1 || court.id !== exitRoom, 'never the way in\'s while another room stands');
    assert.ok(L.rooms.every((r) => r.id === exitRoom || r.w * r.d <= court.w * court.d), 'the greatest');
    const flats = rec.rdbBlock.objectRootList[0].rdbObjects.filter((o) => o.type === RDB_RESOURCE_TYPES.Flat);
    const roomAt = (o, lift) => {
      const level = Math.round((lift - -o.yPos * GLOBAL_SCALE) / FORGE.storeyM);
      const [cx, cz] = [Math.floor((o.xPos * GLOBAL_SCALE) / FORGE.cellM), Math.floor((o.zPos * GLOBAL_SCALE) / FORGE.cellM)];
      return { level, id: L.room[level][at(cx, cz)], y: -o.yPos * GLOBAL_SCALE + level * FORGE.storeyM };
    };
    const stood = flats.filter((o) => isNpcFlat(o.resources.flatResource.textureArchive));
    assert.equal(stood.length, people.length);
    stood.forEach((o, k) => {
      const f = o.resources.flatResource, p = people[k];
      assert.deepEqual([f.textureArchive, f.textureRecord, f.flags, f.magnitude, f.soundIndex, f.factionOrMobileId, f.action, f.position, f.nextObjectOffset], [...p.flat, p.flags, p.magnitude, p.sound, p.faction, p.action, p.seed, 0]);
      const where = roomAt(o, p.lift);
      assert.ok(where.id >= 0, `seed ${seed}: person ${k} on a room's floor`);
      assert.ok(Math.abs(where.y - p.lift) < 0.02, `seed ${seed}: person ${k} at its lift (${where.y})`);
    });
    assert.equal(roomAt(stood[0], people[0].lift).id, court.id, 'the first in the court');
    const foes = flats.filter((o) => o.resources.flatResource.textureArchive === 199 && o.resources.flatResource.textureRecord === FORGE_MARK.foe);
    assert.ok(foes.length > 0 || L.rooms.length <= 2);
    assert.ok(foes.every((o) => roomAt(o, MARK_M).id !== court.id || roomAt(o, MARK_M).level !== court.storey), 'no foe in the court');
  }
});

test('a block\'s fixed foes stand as Daggerfall named them, never in the court while another room stands; a castle\'s block says so on its start marker', () => {
  const opts = { models: (s) => 100 + s, exitModel: 199 };
  const foes = [[1425, 0, 0, 99], [529, 2, 3, 0], [145, 0, 0, 0]];
  const people = forgePeopleOf('S0000180.RDB');
  for (const seed of [3, 4, 21, 27, 77]) {
    const spec = { seed, storeys: 2, openings: [{ side: 1, cell: 7, storey: 0 }], start: true };
    const rec = forgeBlockRecord({ ...spec, people, foes, castle: true }, opts), L = rec.layout;
    const objects = rec.rdbBlock.objectRootList[0].rdbObjects.filter((o) => o.type === RDB_RESOURCE_TYPES.Flat);
    const fixed = objects.filter((o) => o.resources.flatResource.textureArchive === 199 && o.resources.flatResource.textureRecord === FORGE_MARK.fixed);
    assert.deepEqual(fixed.map((o) => { const f = o.resources.flatResource; return [f.factionOrMobileId, f.flags, f.soundIndex, f.action]; }), foes, `seed ${seed}: as named, in order`);
    const court = courtRoom(L, exitSpot(L).room);
    const roomOf = (o) => { const level = Math.round(o.yPos * GLOBAL_SCALE / FORGE.storeyM); return [level, L.room[level][at(Math.floor(o.xPos * GLOBAL_SCALE / FORGE.cellM), Math.floor(o.zPos * GLOBAL_SCALE / FORGE.cellM))]]; };
    if (L.rooms.length > 1) assert.ok(fixed.every((o) => roomOf(o)[1] !== court.id), `seed ${seed}: none in the court`);
    assert.ok(fixed.every((o) => roomOf(o)[1] >= 0), `seed ${seed}: each on a room's floor`);
    const layout = layoutRdbBlock({ ...forgeDfBlock('NF0000000000001.RDB', 1, 0, rec.rdbBlock) }, 1, true, (id) => rec.models.find(([m]) => m === id)?.[1] ?? null);
    assert.equal(layout.castleBlock, true, `seed ${seed}: a castle's`);
    const plain = forgeBlockRecord(spec, opts);
    assert.equal(layoutRdbBlock(forgeDfBlock('NF0000000000002.RDB', 2, 0, plain.rdbBlock), 2, true, (id) => plain.models.find(([m]) => m === id)?.[1] ?? null).castleBlock, false, 'any other block: none');
  }
  assert.deepEqual(forgeBlockRecord({ seed: 5, storeys: 1, start: false, foes: [] }, opts).rdbBlock, forgeBlockRecord({ seed: 5, storeys: 1, start: false }, opts).rdbBlock, 'no foes: as it was');
});

test('fair: no foe marker, random or fixed, in the way-in room while another room stands, however many foes the block names', () => {
  const opts = { models: (s) => 100 + s, exitModel: 199, doorModelId: 900, gateModelId: 901 };
  const many = Array.from({ length: 12 }, (_, k) => [145 + k, 0, 0, 0]);
  let fixed = 0;
  for (let seed = 1; seed <= 300; seed++) {
    const spec = { ...randomSpec(seed), start: true, foes: many, people: seed % 3 ? [] : forgePeopleOf('S0000180.RDB'), riddles: seed % 2 ? [] : [{ index: 4, figure: null, flags: 2, faction: 0, magnitude: 0, lift: 0 }] };
    const rec = forgeBlockRecord(spec, opts), L = rec.layout, exit = exitSpot(L);
    const objects = rec.rdbBlock.objectRootList[0].rdbObjects.filter((o) => o.type === RDB_RESOURCE_TYPES.Flat && o.resources.flatResource.textureArchive === 199);
    const foes = objects.filter((o) => [FORGE_MARK.foe, FORGE_MARK.fixed].includes(o.resources.flatResource.textureRecord));
    const inExit = (o) => Math.round((o.yPos * GLOBAL_SCALE) / FORGE.storeyM) === 0 && L.room[0][at(Math.floor((o.xPos * GLOBAL_SCALE) / FORGE.cellM), Math.floor((o.zPos * GLOBAL_SCALE) / FORGE.cellM))] === exit.room;
    fixed += foes.filter((o) => o.resources.flatResource.textureRecord === FORGE_MARK.fixed).length;
    if (L.rooms.length > 1) assert.deepEqual(foes.filter(inExit).map((o) => o.resources.flatResource.textureRecord), [], `seed ${seed}: none in the way-in room`);
  }
  assert.equal(fixed, 300 * many.length, 'every fixed foe stands');
});

test('the cast by its block\'s name: a palace\'s court and castle; a capital\'s copy of it seated by the capitals\' law; a block the tables do not name, none', async () => {
  const { CASTLE_SEATS, castleBlockName } = await import('../../../src/world/capitalCastles.js');
  const bay = forgeCastOf('S0000160.RDB');
  assert.ok(bay.castle && bay.people.length >= 10 && bay.foes.length > 0, 'Castle Daggerfall\'s hall');
  assert.ok(bay.people.some((p) => p.faction === 364), 'the crown\'s ruler');
  const copy = forgeCastOf(castleBlockName('S0000160.RDB'));
  assert.equal(copy.castle, true);
  assert.deepEqual(copy.foes, bay.foes, 'its guards as the hall\'s');
  const seats = new Set(Object.values(CASTLE_SEATS).flatMap((seat) => seat.ids));
  assert.ok(copy.people.length > 0 && copy.people.length < bay.people.length, 'some of the court kept');
  assert.ok(copy.people.every((p) => !seats.has(p.faction)), 'none under a Bay court\'s own faction');
  assert.ok(copy.people.some((p) => p.faction === CASTLE_SEATS.ruler.faction), 'the capital\'s ruler on the throne');
  assert.ok(copy.people.every((p) => p.lift > 0.3 && p.lift < 1.6));
  assert.deepEqual(forgeCastOf('N0000001.RDB'), { people: [], foes: [], riddles: [], castle: false });
  const palace = location();
  palace.dungeon.blocks[0] = { ...palace.dungeon.blocks[0], blockName: 'S0000160.RDB' };
  const [hall, other] = forgeDungeonSpec(palace).blocks;
  assert.ok(hall.castle && !other.castle);
  assert.deepEqual([hall.style.roomCells, hall.style.shape], [[5, 7], 'rect'], 'a castle\'s block: a court\'s great rooms');
  assert.deepEqual(other.style.roomCells, [2, 4], 'the crypt\'s own beside it');
  assert.equal(forgeCastOf('s0000040.rdb').castle, true, 'read in any case');
});

test('a riddle vault: a small sealed room, a portcullis in every doorway chained from the riddle beside the first, its treasure in it and no quest place, person or foe; a stone where the source asked by a model', async () => {
  const { vaultOf, GATE } = await import('../../../src/world/forge/forgeRiddle.js');
  const { ACTION_FLAGS, TRIGGER_FLAGS, RDB_ACTION_AXES } = await import('../../../src/world/rdbLayout.js');
  const opts = { models: (s) => 100 + s, exitModel: 199, doorModelId: 900, gateModelId: 901, stoneModelId: 902 };
  const figure = { index: 4, figure: [175, 14], flags: 2, faction: 1028, magnitude: 4, lift: 1.13 };
  const stone = { index: 6, figure: null, flags: 2, faction: 0, magnitude: 0, lift: 0 };
  let vaults = 0;
  for (const seed of [3, 4, 9, 21, 27, 40, 77, 400, 9001, 12345]) {
    const spec = { seed, storeys: 2, openings: [{ side: 1, cell: 7, storey: 0 }], start: true, people: forgePeopleOf('S0000180.RDB'), foes: [[145, 0, 0, 0]] };
    assert.deepEqual(forgeBlockRecord({ ...spec, riddles: [figure] }, { ...opts, gateModelId: null }).rdbBlock, forgeBlockRecord(spec, { ...opts, gateModelId: null }).rdbBlock, 'no portcullis to stand: as it was');
    for (const riddle of [figure, stone]) {
      const rec = forgeBlockRecord({ ...spec, riddles: [riddle] }, opts), L = rec.layout;
      const refs = rec.rdbBlock.modelReferenceList, objects = rec.rdbBlock.objectRootList[0].rdbObjects;
      const modelsOf = (id) => objects.filter((o) => o.type === RDB_RESOURCE_TYPES.Model && refs[o.resources.modelResource.modelIndex].modelIdNum === id);
      const gates = modelsOf(901);
      const vault = L.rooms.length - 1 >= 2 ? vaultOf(L, { exitRoom: exitSpot(L).room }) : null;
      if (!vault) {
        assert.equal(gates.length, 0, `seed ${seed}: no vault, no portcullis`);
        continue;
      }
      vaults++;
      assert.equal(gates.length, vault.ways.length, `seed ${seed}: a portcullis a doorway`);
      gates.forEach((gate, k) => {
        const mr = gate.resources.modelResource, a = mr.actionResource;
        assert.deepEqual([a.flags, a.axis, a.magnitude, a.duration, mr.triggerFlagStartingLock], [ACTION_FLAGS.Translation, RDB_ACTION_AXES.PositiveY, GATE.rise, GATE.duration, TRIGGER_FLAGS.None], 'lifted by the chain alone');
        assert.equal(a.nextObjectOffset, gates[k + 1]?.position ?? -1, 'each lifts the next');
      });
      assert.ok(GATE.rise * GLOBAL_SCALE > GATE.h, 'lifted clear of the doorway');
      const flats = objects.filter((o) => o.type === RDB_RESOURCE_TYPES.Flat);
      // a flat's storey by its height (y is its centre, a lift over the floor), its cell by where it stands
      const cellOf = (o) => [Math.round((o.yPos * GLOBAL_SCALE) / FORGE.storeyM), Math.floor((o.xPos * GLOBAL_SCALE) / FORGE.cellM), Math.floor((o.zPos * GLOBAL_SCALE) / FORGE.cellM)];
      const inVault = (o) => { const [level, x, z] = cellOf(o); return level === vault.area.storey && L.room[level][at(x, z)] === vault.area.id; };
      const inside = flats.filter(inVault).map((o) => o.resources.flatResource);
      assert.ok(inside.some((f) => f.textureArchive === 199 && f.textureRecord === FORGE_MARK.treasure), `seed ${seed}: its treasure`);
      assert.ok(inside.every((f) => f.textureArchive === 199 && f.textureRecord === FORGE_MARK.treasure || f.textureArchive === TORCH_FLAT[0]), `seed ${seed}: no quest place, person or foe shut in (${inside.map((f) => `${f.textureArchive}.${f.textureRecord}`)})`);
      const doors = modelsOf(900);
      for (const door of doors) for (const gate of gates) assert.ok(Math.hypot(door.xPos - gate.xPos, door.zPos - gate.zPos) * GLOBAL_SCALE > 0.5 || door.yPos !== gate.yPos, 'no wooden door in a portcullis\'s doorway');
      if (riddle.figure) {
        const asker = flats.find((o) => o.resources.flatResource.action === ACTION_FLAGS.ShowTextWithInput);
        const f = asker.resources.flatResource;
        assert.deepEqual([f.textureArchive, f.textureRecord, f.soundIndex, f.factionOrMobileId, f.flags, f.nextObjectOffset], [175, 14, 4, 1028, 2, gates[0].position], 'the riddle asks, then lifts the first');
        const [, x, z] = cellOf(asker);
        assert.equal(L.kind[vault.area.storey][at(x, z)], CELL.CORRIDOR, 'it stands outside, in the corridor');
      } else {
        const [rock] = modelsOf(902);
        const mr = rock.resources.modelResource;
        assert.deepEqual([mr.soundIndex, mr.triggerFlagStartingLock, mr.actionResource.flags, mr.actionResource.nextObjectOffset], [6, TRIGGER_FLAGS.Direct, ACTION_FLAGS.ShowTextWithInput, gates[0].position], 'the stone asks when touched');
      }
      const layout = layoutRdbBlock(forgeDfBlock('NF0000000000003.RDB', 3, 0, rec.rdbBlock), 3, true, (id) => rec.models.find(([m]) => m === id)?.[1] ?? null);
      const lifted = layout.placements.filter((p) => p.modelIdNum === 901);
      assert.ok(lifted.length === gates.length && lifted.every((p) => Math.abs(p.action.translation.y - GATE.rise * GLOBAL_SCALE) < 1e-9), 'the layout reads each as a lift');
    }
  }
  assert.ok(vaults >= 6, `vaults stood in most specs (${vaults})`);
});

test('a vault is sealed: over many blocks, every way out of the room chosen is a corridor doorway - none a stair or another room - and each is listed; shut, it cuts nothing else off', async () => {
  const { vaultOf } = await import('../../../src/world/forge/forgeRiddle.js');
  // the block with a room's cells turned to rock: how many walks it falls into
  const walksWithout = (layout, area) => forgeComponents({ ...layout, kind: layout.kind.map((k, level) => (level === area.storey ? k.map((v, i) => (layout.room[level][i] === area.id ? CELL.ROCK : v)) : k)) }).count;
  let chosen = 0, refused = 0, cutters = 0;
  for (let seed = 1; seed <= 400; seed++) {
    const layout = soundLayout(randomSpec(seed));
    const vault = vaultOf(layout);
    for (const area of layout.rooms) {
      let open = 0, ways = 0;
      for (let z = area.z; z < area.z + area.d; z++)
        for (let x = area.x; x < area.x + area.w; x++) {
          if (layout.room[area.storey][at(x, z)] !== area.id) continue;
          for (const [dx, dz] of FORGE_SIDES) {
            const nx = x + dx, nz = z + dz;
            if (nx < 0 || nz < 0 || nx >= N || nz >= N) continue;
            const kind = layout.kind[area.storey][at(nx, nz)];
            if (kind === CELL.CORRIDOR) ways++;
            else if (kind !== CELL.ROCK && layout.room[area.storey][at(nx, nz)] !== area.id) open++;
          }
        }
      if (vault?.area === area) {
        assert.equal(open, 0, `seed ${seed}: the vault has no way out but its doorways`);
        assert.equal(vault.ways.length, ways, `seed ${seed}: each doorway listed`);
        assert.equal(walksWithout(layout, area), 1, `seed ${seed}: the block stays one walk with its vault shut`);
        chosen++;
      } else if (open > 0) refused++;
      else if (ways > 0 && walksWithout(layout, area) > 1) cutters++;
    }
  }
  assert.ok(chosen > 100 && refused > 50 && cutters > 20, `vaults chosen (${chosen}), open rooms (${refused}) and rooms a way runs through (${cutters}) passed over`);
});

test('a block that asks a riddle takes its first sound layout with a room to seal; one that asks none, or has no portcullis, its first sound layout', async () => {
  const { vaultOf } = await import('../../../src/world/forge/forgeRiddle.js');
  const vaulted = (L, start) => {
    const exit = start ? exitSpot(L) : null;
    return L.rooms.length - (exit ? 1 : 0) >= 2 && !!vaultOf(L, { exitRoom: exit?.room });
  };
  let first = 0, preferred = 0;
  for (let seed = 1; seed <= 400; seed++) {
    const spec = { ...randomSpec(seed), start: seed % 2 === 0, style: { ...DEFAULT_STYLE, rooms: [2, 2] } };
    const asks = { ...spec, riddles: [{ index: 1, figure: null }] };
    assert.deepEqual(soundLayout(spec, { vault: true }).rooms, soundLayout(spec).rooms, `seed ${seed}: no riddle, the first sound layout`);
    assert.deepEqual(soundLayout(asks).rooms, soundLayout(spec).rooms, `seed ${seed}: no portcullis, the first sound layout`);
    const L = soundLayout(asks, { vault: true });
    assert.equal(forgeLayoutError(L), null, `seed ${seed}: sound`);
    if (vaulted(soundLayout(spec), spec.start)) first++;
    if (vaulted(L, spec.start)) preferred++;
  }
  assert.ok(preferred > first + 40, `vaults: ${first} in the first sound layouts, ${preferred} preferred`);
});

test('the riddle answered lifts every portcullis of its vault, through the game\'s own action system; a wrong answer lifts none', async () => {
  const { ActionSystem, classifyPlacementAction, EFFECT_ACTION_FLAGS } = await import('../../../src/world/actionSystem.js');
  const { GATE } = await import('../../../src/world/forge/forgeRiddle.js');
  const opts = { models: (s) => 100 + s, exitModel: 199, doorModelId: 900, gateModelId: 901, stoneModelId: 902 };
  const riddle = { index: 4, figure: [175, 14], flags: 2, faction: 1028, magnitude: 4, lift: 1.13 };
  const recOf = (seed) => forgeBlockRecord({ seed, storeys: 2, openings: [{ side: 1, cell: 7, storey: 0 }], start: true, riddles: [riddle] }, opts);
  const seed = [3, 4, 9, 21, 27, 40, 77, 400].find((k) => recOf(k).rdbBlock.modelReferenceList.filter((r) => r.modelIdNum === 901).length && recOf(k).rdbBlock.objectRootList[0].rdbObjects.filter((o) => o.type === RDB_RESOURCE_TYPES.Model && recOf(k).rdbBlock.modelReferenceList[o.resources.modelResource.modelIndex].modelIdNum === 901).length >= 2);
  assert.ok(seed !== undefined, 'a vault of two doorways or more');
  const rec = recOf(seed), models = new Map(rec.models);
  const getModel = (id) => models.get(id) ?? null;
  const layout = layoutRdbBlock(forgeDfBlock('NF0000000000004.RDB', 4, 0, rec.rdbBlock), 4, true, getModel);
  const actions = new ActionSystem({ addMesh: () => {}, removeBucket: () => {}, removeMesh: () => {}, raycast: () => Infinity });
  for (const p of layout.placements) {
    if (!p.action) continue;
    const cls = classifyPlacementAction(p.action.actionFlag, false);
    if (cls === 'move') actions.addAction(0, p.position, getModel(p.modelIdNum), p.matrix, p.action);
    else actions.addRelay(0, p.position, p.action, null, [p.matrix[12], p.matrix[13], p.matrix[14]]);
  }
  for (const f of layout.flats) if (f.action && !EFFECT_ACTION_FLAGS.has(f.action.actionFlag)) actions.addRelay(0, f.position, f.action, null, [f.x, f.y, f.z]);
  const gates = layout.placements.filter((p) => p.modelIdNum === 901).map((p) => actions.objects.get(`act:0:${p.position}`));
  const asker = actions.objects.get(`act:0:${layout.flats.find((f) => f.action?.actionFlag === 12).position}`);
  let asked = null, submit = null;
  actions.onShowTextInput = (id, answer) => { asked = id; submit = answer; };
  actions.receive(asker, 'Direct');
  assert.equal(asked, 5404, 'its own riddle asked');
  submit('nonsense');
  assert.ok(gates.every((g) => g.state === 'start'), 'a wrong answer lifts none');
  submit('Bow');
  const base = gates.map((g) => g.base[13]);
  for (let t = 0; t < GATE.duration / 20 + 0.5; t += 1 / 60) actions.update(1 / 60);
  gates.forEach((g, k) => {
    assert.equal(g.state, 'end', `portcullis ${k} lifted`);
    assert.ok(Math.abs(g.matrix[13] - base[k] - GATE.rise * GLOBAL_SCALE) < 1e-6, `portcullis ${k} clear of its doorway`);
  });
});

test('every block\'s population, over many specs: a way out in every way-in block, its markers on room floor, every room lit, no torch in a passage or over the door, four quest places', () => {
  const styles = [
    { ...DEFAULT_STYLE },
    { ...DEFAULT_STYLE, shape: 'cave', roomCells: [3, 6] },
    { ...DEFAULT_STYLE, shape: 'mixed', roomCells: [3, 7] },
    { ...DEFAULT_STYLE, rooms: [4, 6], roomCells: [2, 3] },
  ];
  for (let seed = 1; seed <= 240; seed++) {
    const spec = { ...randomSpec(seed), style: styles[seed % styles.length], start: seed % 2 === 0 };
    const rec = forgeBlockRecord(spec, { models: (level) => 10 + level, exitModel: 19, doorModelId: 20 });
    const lay = rec.layout;
    const objects = rec.rdbBlock.objectRootList[0].rdbObjects;
    const where = (o) => [o.xPos * GLOBAL_SCALE, -o.yPos * GLOBAL_SCALE, o.zPos * GLOBAL_SCALE];
    const flatsOf = (archive, record) =>
      objects.filter((o) => o.type === RDB_RESOURCE_TYPES.Flat && o.resources.flatResource.textureArchive === archive && o.resources.flatResource.textureRecord === record);
    const cellOf = (o) => {
      const [x, y, z] = where(o);
      const level = Math.round(-(y - 0.8) / FORGE.storeyM);
      return { level, x: Math.floor(x / FORGE.cellM), z: Math.floor(z / FORGE.cellM) };
    };
    const exit = rec.models.find(([id]) => id === 19);
    if (spec.start) assert.ok(exit, `seed ${seed}: the way-in block has its exit door`);
    for (const o of flatsOf(199, FORGE_MARK.start)) {
      const c = cellOf(o);
      assert.equal(lay.kind[c.level][at(c.x, c.z)], CELL.ROOM, `seed ${seed}: the start marker on a room's floor`);
    }
    assert.equal(flatsOf(199, FORGE_MARK.questSpawn).length, 2, `seed ${seed}: two quest spawns`);
    assert.equal(flatsOf(199, FORGE_MARK.questItem).length, 2, `seed ${seed}: two quest items`);
    const torches = flatsOf(...TORCH_FLAT);
    for (const area of lay.rooms)
      assert.ok(
        torches.some((o) => {
          const c = cellOf(o);
          return c.level === area.storey && lay.room[area.storey][at(c.x, c.z)] === area.id;
        }),
        `seed ${seed}: room ${area.id} lit`,
      );
    for (const o of torches) {
      const [x, y, z] = where(o);
      // only a rim cell lies within a cell of the edge, and its one side there is an opening: a torch nearer is in the way out
      assert.ok(x > 0.5 && z > 0.5 && x < RDB_SIDE - 0.5 && z < RDB_SIDE - 0.5, `seed ${seed}: a torch inside its block, never in a passage out`);
      if (exit && y > 0) {
        const door = exit[1].doors[0];
        const doorMid = [(door.vert0.x + door.vert2.x) / 2, (door.vert0.z + door.vert2.z) / 2];
        assert.ok(Math.hypot(x - doorMid[0], z - doorMid[1]) > 0.6, `seed ${seed}: no torch over the exit door`);
      }
    }
  }
});

test('a cramped block still keeps its four quest places: when quiet floor runs out, any free floor of a room', () => {
  for (let seed = 1; seed <= 60; seed++) {
    const openings = [0, 1, 2, 3].flatMap((side) => [{ side, cell: 4, storey: 0 }, { side, cell: 11, storey: 0 }]);
    const spec = { seed, storeys: 1, openings, style: { ...DEFAULT_STYLE, rooms: [1, 2], roomCells: [2, 2] } };
    const rec = forgeBlockRecord(spec, { models: (level) => 10 + level, exitModel: 19 });
    const flats = rec.rdbBlock.objectRootList[0].rdbObjects.filter((o) => o.type === RDB_RESOURCE_TYPES.Flat).map((o) => o.resources.flatResource);
    const count = (record) => flats.filter((f) => f.textureArchive === 199 && f.textureRecord === record).length;
    assert.equal(count(FORGE_MARK.questSpawn) + count(FORGE_MARK.questItem), 4, `seed ${seed}`);
  }
});

test('a block stands its type\'s scenery on its rooms\' floors against a wall, at its lift, never on a marker\'s cell or in the court; as it was without a set', async () => {
  const { forgeSceneryOf, forgeTrapOf } = await import('../../../src/world/forge/forgeScenery.js');
  const opts = { models: (s) => 100 + s, exitModel: 199, doorModelId: 900, gateModelId: 901, stoneModelId: 902 };
  const types = Object.values(DUNGEON_TYPES).filter((v) => v < 255);
  let stood = 0;
  const sets = new Set();
  for (let seed = 1; seed <= 120; seed++) {
    const type = types[seed % types.length], set = forgeSceneryOf(type);
    const people = seed % 4 ? [] : forgePeopleOf('S0000180.RDB');
    const spec = { ...randomSpec(seed), start: seed % 3 === 0, people };
    assert.deepEqual(forgeBlockRecord({ ...spec, scenery: [] }, opts).rdbBlock, forgeBlockRecord(spec, opts).rdbBlock, 'no set: as it was');
    const rec = forgeBlockRecord({ ...spec, scenery: set, trap: forgeTrapOf(type) }, opts), L = rec.layout;
    const flats = rec.rdbBlock.objectRootList[0].rdbObjects.filter((o) => o.type === RDB_RESOURCE_TYPES.Flat);
    // a flat's storey by its height over its floor (an RDB flat's y is its centre), its cell by where it stands
    const cellOf = (o, lift) => [Math.round((o.yPos * GLOBAL_SCALE + lift) / FORGE.storeyM), Math.floor((o.xPos * GLOBAL_SCALE) / FORGE.cellM), Math.floor((o.zPos * GLOBAL_SCALE) / FORGE.cellM)];
    const markers = new Set(flats.filter((o) => o.resources.flatResource.textureArchive === 199).map((o) => cellOf(o, MARK_M).join()));
    const court = people.length ? courtRoom(L, spec.start ? exitSpot(L).room : undefined) : null;
    for (const o of flats) {
      const f = o.resources.flatResource;
      const entry = set.find(([a, r]) => a === f.textureArchive && r === f.textureRecord);
      if (!entry) continue;
      stood++;
      sets.add(`${f.textureArchive}.${f.textureRecord}`);
      const [level, x, z] = cellOf(o, entry[2]);
      const room = L.room[level]?.[at(x, z)] ?? -1;
      assert.ok(room >= 0, `seed ${seed}: ${f.textureArchive}.${f.textureRecord} on a room's floor`);
      assert.ok(Math.abs(-o.yPos * GLOBAL_SCALE + level * FORGE.storeyM - entry[2]) < 0.03, `seed ${seed}: at its lift`);
      assert.ok(FORGE_SIDES.some(([dx, dz]) => L.kind[level][at(x + dx, z + dz)] === CELL.ROCK), `seed ${seed}: against a wall`);
      assert.ok(!markers.has([level, x, z].join()), `seed ${seed}: never on a marker's cell`);
      assert.ok(!court || room !== court.id || level !== court.storey, `seed ${seed}: never in the court`);
    }
  }
  assert.ok(stood > 300 && sets.size > 30, `scenery stood (${stood}, ${sets.size} records)`);
});

test('a block lays its type\'s traps: pressure plates in passages, never in the way-in block or a castle\'s, run by the action system as Daggerfall\'s traps are', async () => {
  const { forgeTrapOf, trapPlateModel, PLATE } = await import('../../../src/world/forge/forgeScenery.js');
  const { ActionSystem, classifyPlacementAction } = await import('../../../src/world/actionSystem.js');
  const { trapsOf, trapKindOf } = await import('../../../src/systems/dungeon/trapLaw.js');
  const { trapsPart } = await import('../../../src/scenes/dungeon/trapsPart.js');
  const { ACTION_FLAGS, TRIGGER_FLAGS } = await import('../../../src/world/rdbLayout.js');
  const opts = { models: (s) => 100 + s, exitModel: 199, doorModelId: 900, gateModelId: 901, stoneModelId: 902, plateModelId: 903 };
  const kinds = new Map();
  let plates = 0, blocks = 0;
  for (let seed = 1; seed <= 200; seed++) {
    const type = [DUNGEON_TYPES.Crypt, DUNGEON_TYPES.SpiderNest, DUNGEON_TYPES.Coven, DUNGEON_TYPES.Prison][seed % 4];
    const trap = forgeTrapOf(type);
    const spec = { ...randomSpec(seed), trap, start: seed % 10 === 0, castle: seed % 10 === 5 };
    assert.deepEqual(forgeBlockRecord(spec, { ...opts, plateModelId: null }).rdbBlock, forgeBlockRecord({ ...spec, trap: null }, opts).rdbBlock, `seed ${seed}: no plate model, no trap`);
    const rec = forgeBlockRecord(spec, opts), L = rec.layout;
    const refs = rec.rdbBlock.modelReferenceList;
    const laid = rec.rdbBlock.objectRootList[0].rdbObjects.filter((o) => o.type === RDB_RESOURCE_TYPES.Model && refs[o.resources.modelResource.modelIndex].modelIdNum === 903);
    blocks++;
    if (spec.start || spec.castle) assert.equal(laid.length, 0, `seed ${seed}: none in the way in's or a castle's block`);
    for (const o of laid) {
      plates++;
      const mr = o.resources.modelResource, a = mr.actionResource;
      assert.deepEqual([a.flags, mr.triggerFlagStartingLock], [trap.flag, TRIGGER_FLAGS.Collision01], `seed ${seed}: walked on, it bites`);
      assert.ok(a.axis >= trap.bite[0] && a.axis <= trap.bite[1]);
      const level = Math.round((o.yPos * GLOBAL_SCALE) / FORGE.storeyM), x = Math.floor((o.xPos * GLOBAL_SCALE) / FORGE.cellM), z = Math.floor((o.zPos * GLOBAL_SCALE) / FORGE.cellM);
      const side = FORGE_SIDES.map(([dx, dz]) => L.kind[level][at(x + dx, z + dz)]);
      assert.equal(L.kind[level][at(x, z)], CELL.CORRIDOR, `seed ${seed}: in a passage`);
      assert.ok(side.every((k) => k === CELL.ROCK || k === CELL.CORRIDOR) && side.filter((k) => k === CELL.CORRIDOR).length === 2, `seed ${seed}: between two others, no room or stair beside it`);
    }
    if (!laid.length) continue;
    // as the host registers a placement that acts: an effect, its box its collider's
    const getModel = (id) => rec.models.find(([m]) => m === id)?.[1] ?? null;
    const layout = layoutRdbBlock(forgeDfBlock('NF0000000000005.RDB', 5, 0, rec.rdbBlock), 5, false, getModel);
    const hurt = [];
    const actions = new ActionSystem({ addMesh: () => {}, removeBucket: () => {}, removeMesh: () => {}, raycast: () => Infinity }, { damagePlayer: (d) => hurt.push(d), playerLevel: () => 4 });
    const placed = layout.placements.filter((p) => p.modelIdNum === 903);
    assert.equal(placed.length, laid.length);
    for (const p of placed) {
      assert.equal(classifyPlacementAction(p.action.actionFlag, false), 'effect');
      actions.addEffect(0, p.position, p.action, [p.matrix[12], p.matrix[13], p.matrix[14]], p.modelIdNum);
    }
    const traps = trapsOf(actions.objects.values());
    assert.equal(traps.length, placed.length, `seed ${seed}: the traps law finds each`);
    const part = trapsPart({ plan: {}, ctx: { api: { actions }, visitSeed: 1 } });
    assert.deepEqual(part?.state().traps, traps.map((t) => t.key), `seed ${seed}: the engine's traps part stands for them`);
    part.destroy();
    for (const t of traps) kinds.set(trapKindOf(t), (kinds.get(trapKindOf(t)) ?? 0) + 1);
    if (trap.flag === ACTION_FLAGS.Hurt22) {
      actions.receive(traps[0], 'WalkOn');
      assert.deepEqual(hurt, [traps[0].axisRaw * 4], 'its bite a level');
    }
  }
  assert.deepEqual([...kinds.keys()].sort(), ['drain', 'hurt', 'poison']);
  assert.ok(plates > blocks / 3, `plates laid (${plates} in ${blocks} blocks)`);
  const plate = trapPlateModel();
  const ys = [];
  for (let i = 1; i < plate.positions.length; i += 3) ys.push(plate.positions[i]);
  assert.ok(Math.min(...ys) === 0 && Math.abs(Math.max(...ys) - PLATE.h) < 1e-6, 'the plate stands on its floor');
});

test('the door turns clear of its jamb: hinged half its thickness off the jamb\'s face, a whole number of the layout\'s units', () => {
  assert.ok(Math.abs(DOOR.w - (2 * DOORWAY_HALF_M - DOOR.t)) < 1e-9, 'as wide as the gap the inset leaves');
  const inset = DOORWAY_HALF_M - DOOR.t / 2;
  assert.ok(Math.abs(inset / GLOBAL_SCALE - Math.round(inset / GLOBAL_SCALE)) < 1e-9, 'the hinge lands on the layout\'s grid');
  // opened a quarter turn, the slab spans the hinge line +- half its thickness: its outer face on the jamb's, no further
  assert.ok(inset + DOOR.t / 2 <= DOORWAY_HALF_M + 1e-9);
});

/** A location as MapsFile reads one: interior squares in a cross, two border caps. */
function location(type = DUNGEON_TYPES.Crypt) {
  const sq = (x, z, name, start = false) => ({ x, z, blockName: name, isStartingBlock: start, blockNumber: 1, blockIndex: 1 });
  return {
    name: 'Test Barrow',
    hasDungeon: true,
    mapTableData: { mapId: 4242, dungeonType: type },
    dungeon: {
      recordElement: { header: { locationId: 77 } },
      blocks: [sq(0, 0, 'N0000001.RDB', true), sq(1, 0, 'N0000002.RDB'), sq(0, 1, 'S0000003.RDB'), sq(-1, 0, 'B0000004.RDB'), sq(0, -1, 'B0000005.RDB')],
    },
  };
}

test('the dungeon: its caps gone, every two blocks side by side opening onto each other at the same cell and storey', () => {
  const spec = forgeDungeonSpec(location());
  assert.equal(spec.blocks.length, 3);
  const by = new Map(spec.blocks.map((b) => [`${b.x},${b.z}`, b]));
  for (const b of spec.blocks)
    for (const o of b.openings) {
      const [dx, dz] = FORGE_SIDES[o.side];
      const other = by.get(`${b.x + dx},${b.z + dz}`);
      assert.ok(other, 'an opening only where a block stands');
      assert.ok(other.openings.some((p) => p.side === (o.side + 2) % 4 && p.cell === o.cell && p.storey === o.storey), 'mirrored');
      assert.ok(o.storey < Math.min(b.storeys, other.storeys));
    }
  assert.ok(by.get('0,0').openings.length >= 2, 'the way-in block meets both its neighbours');
  assert.deepEqual(forgeDungeonSpec(location()), spec, 'every client the same');
  assert.notDeepEqual(forgeDungeonSpec({ ...location(), mapTableData: { mapId: 4243, dungeonType: 0 } }).blocks[0].seed, spec.blocks[0].seed);
  assert.deepEqual(forgeStyleOf(DUNGEON_TYPES.NaturalCave).sets[0], 120);
});

test('the spec hands each block its source\'s kind and its type\'s scenery and trap, a castle\'s block none; the location carries the kind for the landmarks', async () => {
  const { forgeSceneryOf, forgeTrapOf, FORGE_SCENERY } = await import('../../../src/world/forge/forgeScenery.js');
  const { DRESS_ARCHIVES } = await import('../../../src/world/dungeon/dungeonDressing.js');
  const nest = location(DUNGEON_TYPES.SpiderNest);
  nest.dungeon.blocks[1] = { ...nest.dungeon.blocks[1], blockName: 'W0000002.RDB' };
  const spec = forgeDungeonSpec(nest);
  assert.deepEqual(spec.blocks.map((b) => b.kind), ['N', 'W', 'S']);
  for (const b of spec.blocks) {
    assert.deepEqual(b.scenery, forgeSceneryOf(DUNGEON_TYPES.SpiderNest));
    assert.deepEqual(b.trap, forgeTrapOf(DUNGEON_TYPES.SpiderNest));
  }
  assert.deepEqual(forgeLocation(nest).dungeon.blocks.map((b) => b.kind), ['N', 'W', 'S']);
  const palace = location();
  palace.dungeon.blocks[0] = { ...palace.dungeon.blocks[0], blockName: 'S0000160.RDB' };
  const [hall, other] = forgeDungeonSpec(palace).blocks;
  assert.deepEqual([hall.scenery, hall.trap], [[], null], 'a castle\'s court: no scenery, no trap');
  assert.ok(other.scenery.length > 0 && other.trap);
  assert.notDeepEqual(forgeSceneryOf(DUNGEON_TYPES.Crypt), forgeSceneryOf(DUNGEON_TYPES.NaturalCave), 'a crypt dressed as a crypt, a cave as a cave');
  assert.deepEqual(forgeSceneryOf(255), forgeSceneryOf(DUNGEON_TYPES.HumanStronghold), 'a type the table does not know: a keep\'s');
  assert.ok(FORGE_SCENERY.every(([archive, , lift]) => DRESS_ARCHIVES.includes(archive) && lift > 0 && lift <= 2), 'scenery, standing within the dressing law\'s reach');
});

test('a name keeps every bit of its two 32-bit hashes; the third dungeon made lets the oldest\'s meshes and blocks go, its names kept; the names go after FORGE_KEEP_LOCATED more', async () => {
  for (const [high, low] of [[0, 0], [1, 2 ** 31], [2 ** 32 - 1, 2 ** 32 - 1], [123456789, 987654321]]) {
    const name = forgeBlockName(high, low);
    assert.ok(isForgeName(name), name);
    assert.deepEqual([parseInt(name.slice(2, 9), 36), parseInt(name.slice(9, 16), 36)], [high >>> 0, low >>> 0]);
  }
  assert.notEqual(forgeBlockName(1, 2), forgeBlockName(2, 1));
  const { getDFBlockReplacementData } = await import('../../../src/formats/worldData/worldDataReplacement.js');
  const at = (mapId) => ({ ...location(), mapTableData: { mapId, dungeonType: 0 } });
  const read = (b) => getDFBlockReplacementData(b.blockIndex, b.blockName);
  const modelsOf = (b) => read(b).rdbBlock.modelReferenceList.map((ref) => ref.modelIdNum).filter((id) => id !== FORGE_DOOR_MODEL);
  const firstBlock = forgeLocation(at(7001)).dungeon.blocks[0];
  const firstModels = modelsOf(firstBlock);
  assert.ok(firstModels.length > 0 && firstModels.every((id) => customModelFor(id)));
  read(forgeLocation(at(7002)).dungeon.blocks[0]);
  assert.ok(firstModels.every((id) => customModelFor(id)), 'the dungeon before is kept');
  read(forgeLocation(at(7003)).dungeon.blocks[0]);
  assert.ok(firstModels.every((id) => customModelFor(id) == null), 'the oldest made: its meshes unregistered');
  assert.ok(customModelFor(FORGE_DOOR_MODEL), 'the shared door stays');
  assert.deepEqual(modelsOf(firstBlock), firstModels, 'its name kept: read again, made again');
  assert.ok(firstModels.every((id) => customModelFor(id)), 'and its meshes with it');
  for (let k = 1; k <= FORGE_KEEP_LOCATED; k++) forgeLocation(at(8000 + k));
  assert.equal(read(firstBlock), null, 'named by none of the last FORGE_KEEP_LOCATED: its names let go');
  assert.ok(firstModels.every((id) => customModelFor(id) == null), 'and its meshes');
  const again = forgeLocation(at(7001)).dungeon.blocks[0];
  assert.deepEqual([again.blockName, again.x, again.z], [firstBlock.blockName, firstBlock.x, firstBlock.z], 'laid again: the same name');
  assert.notEqual(again.blockIndex, firstBlock.blockIndex, 'a new index: one is never handed out twice');
  assert.ok(read(again), 'made again');
});

test('the dungeon the world lays is pinned: quests that read many other dungeons never take its meshes or names; a dungeon let go whole gives its window up', async () => {
  const { getDFBlockReplacementData } = await import('../../../src/formats/worldData/worldDataReplacement.js');
  const { layoutDungeon } = await import('../../../src/world/dungeon/dungeonLayout.js');
  const { pinnedForgeName, pinForgeLocation } = await import('../../../src/world/forge/forgePin.js');
  const { forgeHeld } = await import('../../../src/world/forge/forgeDungeon.js');
  const at = (mapId) => ({ ...location(), mapTableData: { mapId, dungeonType: 0 }, climate: { worldClimate: 0 } });
  const read = (b) => getDFBlockReplacementData(b.blockIndex, b.blockName);
  const stood = forgeLocation(at(6001));
  const byIndex = new Map(stood.dungeon.blocks.map((b) => [b.blockIndex, b]));
  const blocksFile = { getBlockIndex: (n) => stood.dungeon.blocks.find((b) => b.blockName === n)?.blockIndex ?? -1, getBlock: (i) => read(byIndex.get(i)) };
  const laid = layoutDungeon(stood, blocksFile, (id) => customModelFor(id));
  assert.equal(pinnedForgeName(), stood.dungeon.blocks[0].blockName, 'the layout pins the dungeon it lays');
  assert.deepEqual(laid.blocks.map((b) => b.kind), ['N', 'N', 'S'], 'each laid block its source\'s kind, for its landmark');
  const models = laid.blocks.flatMap((b) => b.layout.placements.map((p) => p.modelIdNum)).filter((id) => id >= FORGE_MODEL_BASE);
  assert.ok(models.length > 0 && models.every((id) => customModelFor(id)));
  for (let k = 1; k <= FORGE_KEEP_LOCATED + 4; k++) read(forgeLocation(at(6100 + k)).dungeon.blocks[0]);
  assert.ok(models.every((id) => customModelFor(id)), 'its meshes kept, however many others are made');
  assert.ok(stood.dungeon.blocks.every((b) => read(b)), 'and its names');
  const held = forgeHeld();
  assert.ok(held.made <= 3 && held.located <= FORGE_KEEP_LOCATED && held.windows <= FORGE_KEEP_LOCATED, `held: ${JSON.stringify(held)}`);
  pinForgeLocation({ hasDungeon: true, dungeon: { blocks: [{ blockName: 'N0000001.RDB' }] } });
  assert.equal(pinnedForgeName(), null, 'a dungeon in Daggerfall\'s blocks pins none');
  read(forgeLocation(at(6301)).dungeon.blocks[0]);
  read(forgeLocation(at(6302)).dungeon.blocks[0]);
  assert.ok(models.every((id) => customModelFor(id) == null), 'unpinned, its meshes go as any other\'s');
});

test('no two dungeons of a session share a block index or a model id, and the print names a Forge model by its place, whatever window it took', async () => {
  const { getDFBlockReplacementData } = await import('../../../src/formats/worldData/worldDataReplacement.js');
  const { layoutDigest } = await import('../../../src/world/dungeon/plan/dungeonPlan.js');
  const owner = new Map(), indices = new Set();
  for (let k = 0; k < 40; k++) {
    const forged = forgeLocation({ ...location(), mapTableData: { mapId: 9100 + k, dungeonType: 0 } });
    for (const b of forged.dungeon.blocks) {
      assert.ok(!indices.has(b.blockIndex), `index ${b.blockIndex} taken once`);
      indices.add(b.blockIndex);
      for (const ref of getDFBlockReplacementData(b.blockIndex, b.blockName).rdbBlock.modelReferenceList) {
        if (ref.modelIdNum < FORGE_MODEL_BASE) continue; // the door, the portcullis and the riddle stone: one mesh each, shared
        assert.ok((owner.get(ref.modelIdNum) ?? k) === k, `model ${ref.modelIdNum}: one dungeon's`);
        owner.set(ref.modelIdNum, k);
      }
    }
  }
  const laid = (name, window) => [{ name, originX: 0, originZ: 0, layout: {
    placements: [{ modelIdNum: FORGE_MODEL_BASE + window * FORGE_MODEL_WINDOW + 8 + 2, position: 1, matrix: IDENTITY, action: null }],
    actionDoors: [{ modelIdNum: FORGE_DOOR_MODEL, position: 2, matrix: IDENTITY }] } }];
  const forgeName = forgeBlockName(7, 9);
  assert.equal(layoutDigest(laid(forgeName, 3)), layoutDigest(laid(forgeName, 250)), 'a Forge block: its models by their place');
  assert.notEqual(layoutDigest(laid(forgeName, 3)), layoutDigest(laid(forgeName, 3).map((b) => ({ ...b, layout: { ...b.layout, placements: [{ ...b.layout.placements[0], modelIdNum: b.layout.placements[0].modelIdNum + 1 }] } }))), 'another storey, another print');
  assert.notEqual(layoutDigest(laid('N0000001.RDB', 3)), layoutDigest(laid('N0000001.RDB', 250)), 'any other block: its ids as they are');
});

test('a family\'s block let go is made again at its next read', async () => {
  const { registerPortBlockFamily, forgetPortBlock, getDFBlockReplacementData } = await import('../../../src/formats/worldData/worldDataReplacement.js');
  let made = 0;
  registerPortBlockFamily({ indexOf: (name) => (name === 'NFTESTZZ.RDB' ? 999_000_001 : -1), nameOf: () => null, make: (name) => (made++, forgeDfBlock(name, 999_000_001, 0, { modelReferenceList: [], objectRootList: [] })) });
  getDFBlockReplacementData(999_000_001, 'NFTESTZZ.RDB');
  getDFBlockReplacementData(999_000_001, 'NFTESTZZ.RDB');
  assert.equal(made, 1, 'kept');
  forgetPortBlock('NFTESTZZ.RDB');
  getDFBlockReplacementData(999_000_001, 'NFTESTZZ.RDB');
  assert.equal(made, 2, 'let go, made again');
});

test('the location as the Forge lays it: names, indices and model ids of its own ranges; each block served with its meshes', async () => {
  const forged = forgeLocation(location());
  assert.equal(forged.forge, FORGE_VERSION);
  assert.equal(forged.dungeon.blocks.length, 3);
  assert.ok(forged.dungeon.blocks.every((b) => isForgeName(b.blockName) && b.blockIndex >= FORGE_BLOCK_INDEX && b.blockIndex < 2 ** 31));
  assert.equal(forged.dungeon.blocks.filter((b) => b.isStartingBlock).length, 1);
  assert.deepEqual(forgeLocation(location()).dungeon.blocks, forged.dungeon.blocks, 'the same names on every client');
  assert.ok(isForgeName(forgeBlockName(0, 0)) && isForgeName(forgeBlockName(2 ** 32 - 1, 2 ** 32 - 1)));
  const { getDFBlockReplacementData } = await import('../../../src/formats/worldData/worldDataReplacement.js');
  const first = forged.dungeon.blocks[0];
  const block = getDFBlockReplacementData(first.blockIndex, first.blockName);
  assert.equal(block.name, first.blockName);
  const refs = block.rdbBlock.modelReferenceList;
  assert.ok(refs.length >= 2 && refs.every((r) => r.modelIdNum === FORGE_DOOR_MODEL || (r.modelIdNum >= FORGE_MODEL_BASE && r.modelIdNum < 2 ** 31)));
  for (const r of refs) assert.ok(customModelFor(r.modelIdNum)?.positions?.length > 0, `model ${r.modelIdNum} registered`);
});
