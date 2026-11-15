#!/usr/bin/env node
// THE KIT'S MEASURE: whether Daggerfall's interior blocks can be cut into a kit a generator could build new blocks
// from (DUNGEONS_2.0.md section 14). It cuts every interior block into chunks - a 6.4 m cell, or the cells one room
// piece joins - measures each chunk's open faces on its own geometry (tools/kit/kitCensus.mjs), and reports the facts
// that decide it:
//   - the standard frame: where interior blocks open onto their neighbours, and how many share it;
//   - a quarter turn: how many blocks keep their edge openings when turned;
//   - sockets: how often two chunks side by side in a real block show each other the same face;
//   - cutting: how many blocks have room to replace, and how many one-cell chunks are joined inside;
//   - rims: how often a 2 x 2 rectangle's rim opens at all.
//
//   ARENA2_PATH=/path/to/arena2 node tools/kitProbe.mjs
import { isMain } from './lib/isMain.mjs';
import { loadData } from './climbDungeonProbe.mjs';
import { hostModelReader } from './dungeonFireProbe.mjs';
import { blockChunks, chunkSockets, joinedInside, KIT_DIRS, KIT_OPPOSITE, KIT_GRID } from './kit/kitCensus.mjs';

const levelsOf = (key) => (key ? key.split(',').map((part) => part.split(':')[0]).join('/') : '');
const share = (part, whole) => `${part}/${whole} (${((100 * part) / Math.max(1, whole)).toFixed(1)}%)`;

/** Every interior block's chunks, and the faces each of its cells shows where its block stands it. */
export function cutAll(data, getModel) {
  const out = [];
  for (let i = 0; i < data.blocks.count; i++) {
    const name = data.blocks.getBlockName(i);
    if (!/^[NWSM].*\.RDB$/i.test(name)) continue;
    const dfBlock = data.blocks.getBlock(i);
    const chunks = blockChunks(name, dfBlock, getModel);
    const faces = new Map();
    for (const chunk of chunks) {
      const x0 = Math.min(...chunk.cells.map((cell) => cell[0])),
        z0 = Math.min(...chunk.cells.map((cell) => cell[1]));
      for (const socket of chunkSockets(chunk, 0, getModel)) faces.set(`${socket.cell[0] + x0},${socket.cell[1] + z0},${socket.dir}`, socket.key);
    }
    out.push({ name, dfBlock, chunks, faces });
  }
  return out;
}

/** The facts, as lines. */
export function kitFacts(cuts, getModel) {
  const lines = [];
  // the frame, and a quarter turn of it
  const frames = new Map();
  let turnKeeps = 0;
  for (const cut of cuts) {
    const whole = { cells: [], placements: cut.chunks.flatMap((chunk) => chunk.placements), objects: [] };
    for (let gz = 0; gz < KIT_GRID; gz++) for (let gx = 0; gx < KIT_GRID; gx++) whole.cells.push([gx, gz]);
    const edge = (turn) =>
      chunkSockets(whole, turn, getModel)
        .filter((socket) => socket.key)
        .map((socket) => `${socket.cell},${socket.dir},${levelsOf(socket.key)}`)
        .sort()
        .join(' ');
    const frame = edge(0);
    frames.set(frame, (frames.get(frame) ?? 0) + 1);
    if (frame && edge(1) === frame) turnKeeps++;
  }
  const [top, topCount] = [...frames].sort((a, b) => b[1] - a[1])[0];
  lines.push(`frame: ${share(topCount, cuts.length)} interior blocks open at ${top}`);
  lines.push(`a quarter turn keeps the edge openings of ${share(turnKeeps, cuts.length)} blocks`);
  // sockets side by side
  let faces = 0,
    same = 0,
    sameLevels = 0;
  for (const cut of cuts)
    for (const [k, key] of cut.faces) {
      const [gx, gz, dir] = k.split(',').map(Number);
      const [dx, dz] = KIT_DIRS[dir];
      if (dir % 2) continue;
      const other = cut.faces.get(`${gx + dx},${gz + dz},${KIT_OPPOSITE[dir]}`);
      if (other === undefined) continue;
      faces++;
      if (other === key) same++;
      if (levelsOf(other) === levelsOf(key)) sameLevels++;
    }
  lines.push(`sockets side by side: the same face ${share(same, faces)}, the same levels ${share(sameLevels, faces)}`);
  // what can be cut
  let roomy = 0,
    singles = 0,
    joined = 0;
  for (const cut of cuts) {
    const inner = cut.chunks.filter((chunk) => chunk.keep && chunk.cells.every(([gx, gz]) => gx > 0 && gx < KIT_GRID - 1 && gz > 0 && gz < KIT_GRID - 1));
    if (inner.reduce((n, chunk) => n + chunk.cells.length, 0) >= 12) roomy++;
    for (const chunk of cut.chunks) {
      if (chunk.cells.length !== 1 || !chunk.keep || !chunkSockets(chunk, 0, getModel).some((socket) => socket.key)) continue;
      singles++;
      if (joinedInside(chunk, 0, getModel)) joined++;
    }
  }
  lines.push(`blocks with 12 or more inner cells a kit may replace: ${share(roomy, cuts.length)}`);
  lines.push(`one-cell chunks with an opening that are joined inside: ${share(joined, singles)}`);
  // rims
  let rims = 0,
    closed = 0;
  for (const cut of cuts)
    for (let z0 = 1; z0 + 2 <= KIT_GRID - 1; z0++)
      for (let x0 = 1; x0 + 2 <= KIT_GRID - 1; x0++) {
        rims++;
        let open = false;
        for (let gz = z0; gz < z0 + 2; gz++)
          for (let gx = x0; gx < x0 + 2; gx++)
            KIT_DIRS.forEach(([dx, dz], dir) => {
              const inside = gx + dx >= x0 && gx + dx < x0 + 2 && gz + dz >= z0 && gz + dz < z0 + 2;
              if (!inside && cut.faces.get(`${gx},${gz},${dir}`)) open = true;
            });
        if (!open) closed++;
      }
  lines.push(`2 x 2 rectangles whose rim never opens: ${share(closed, rims)}`);
  return lines;
}

if (isMain(import.meta.url)) {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) {
    console.error('ARENA2_PATH is not set');
    process.exit(2);
  }
  const data = loadData(arena2);
  const getModel = hostModelReader(data.arch);
  for (const line of kitFacts(cutAll(data, getModel), getModel)) console.log(line);
}
