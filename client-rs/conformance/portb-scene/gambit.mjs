// src/render/gambitTableDraw.js against dfo_scene::gambit_draw: the atlases' keys and UVs, the painters' canvas calls,
// the models' hashes, gambitPieceDraws and createGambitTableDraw's frames as one stream of renderer calls.
import { recorder, model, fnv, write } from './_util.mjs';

const G = await import('../../../src/render/gambitTableDraw.js');
const { gambitPlaces } = await import('../../../src/world/gambitCloth.js');
const { KG_COLS, KG_ROWS, KG_TILE } = await import('../../../src/net/kingsGambit.js');

const out = {};
out.atlasKeys = [...G.GAMBIT_ATLAS_KEYS];
out.atlasH = G.GAMBIT_ATLAS_H;
out.cellUv = ['u4', 'k2', 'back', 'nope'].map((k) => [k, G.gambitCellUv(G.gambitAtlasCell(k))]);
out.fxUv = G.GAMBIT_FX_KEYS.flatMap((k) => [0, 0.05, 0.1].map((i) => [k, i, G.gambitFxUv(k, i)]));

{
  const r = recorder();
  G.paintGambitFx(r.ctx);
  out.fxOps = r.calls;
}

const tiles = Array.from({ length: KG_COLS * KG_ROWS }, (_, i) => (i < 30 ? 0 : [0, 0, 1, 0, 2, 3, 0][i % 7]));
const piece = (id, side, col, row, king = false, unit = 9, hp) => ({ id, side, col, row, king, unit, ...(hp ? { hp, maxHp: 10 } : {}) });
const looks = [
  { layout: 'open-field', tiles: new Array(KG_COLS * KG_ROWS).fill(KG_TILE.floor), hazards: [], pieces: [piece(1, 0, 3, 3)] },
  {
    layout: 'pillared-hall',
    tiles,
    hazards: [
      { col: 2, row: 5, kind: 'fire', active: true },
      { col: 4, row: 6, kind: 'spikes', active: true },
      { col: 6, row: 7, kind: 'poison', active: true },
      { col: 8, row: 8, kind: 'fire', active: false },
    ],
    pieces: [piece(1, 0, 7, 12, true), piece(2, 0, 5, 11, false, 9, 6), piece(3, 1, 7, 0, true), piece(4, 1, 9, 1, false, 143, 3)],
    selected: 2,
    lit: [[5, 10], [6, 11]],
    range: [[5, 9]],
    targets: [4],
    cursor: [3, 3],
    staged: { col: 5, row: 10 },
  },
  { layout: 'moat-and-bridges', tiles, hazards: [], pieces: [piece(1, 1, 0, 0)], selected: 9 },
];
out.looks = looks;
out.matOps = looks.map((l) => {
  const r = recorder();
  G.paintGambitMat(r.ctx, l);
  return r.calls;
});

const placesCases = [
  [[0.4, 0.8, -1.2], 0.3, [0.4, 0, 0.2], false],
  [[0, 0.78, 0], 1.2, [1.6, 0, 0.1], true],
];
const placesOf = ([centre, axisYaw, feet, flip]) => gambitPlaces({ centre, axisYaw }, feet, { flip });
out.placesCases = placesCases;
out.models = placesCases.map((pc) => {
  const P = placesOf(pc);
  const st = G.stoneModel(P, tiles);
  return { matFlat: model(G.matModel(P)), mat: model(G.matModel(P, tiles)), stone: st ? model(st) : null };
});
out.tiles = tiles;
out.pieceModels = {
  discs: G.GAMBIT_FX_KEYS.filter((k) => k.startsWith('stand-')).map((k) => [k, model(G.discModel(k))]),
  quads: ['well', 'fill', 'ring', 'ripple', 'flame', '7'].flatMap((k) => [false, true].map((f) => [k, f, model(G.fxQuadModel(k, f))])),
  spikes: model(G.spikesModel()),
  plates: ['u4', 'k0', 'back'].map((k) => [k, model(G.gambitPlateModel(k))]),
};

const poses = [
  { id: 1, side: 0, king: true, unit: 0, at: [7, 12], hp: 10, maxHp: 10 },
  { id: 2, side: 0, king: false, unit: 9, at: [5.4, 10.2], hp: 6, maxHp: 10, shake: [0.05, -0.02], tip: [0.1, -0.3], flash: true },
  { id: 3, side: 1, king: true, unit: 0, at: [7, 0], hp: 0, maxHp: 0, glow: true },
  { id: 4, side: 1, king: false, unit: 143, at: [9, 1], hp: 3, maxHp: 10, fall: { dir: [0.6, 0.8], k: 0.4 } },
  { id: 5, side: 0, king: false, unit: 9, at: [2, 6], hp: 3, maxHp: 10, fall: { dir: [0, 0], k: 0.9 } },
  { id: 6, side: 1, king: false, unit: 9, at: [3, 2], hp: 3, maxHp: 10, thrown: { from: [3, -2], k: 0.4 } },
  { id: 7, side: 0, king: false, unit: 9, at: [3, 9], hp: 3, maxHp: 10, thrown: { from: [3, 14], k: 0.85 } },
  { id: 8, side: 1, king: false, unit: 9, at: [4, 4], hp: 0, maxHp: 10, pile: { at: [-1.5, 3], index: 2, k: 0.6 } },
  { id: 9, side: 0, king: false, unit: 9, at: [4, 8], hp: 0, maxHp: 10, pile: { at: [15.5, 9], index: 0, k: 1 } },
];
out.poses = poses;
out.pieceDraws = placesCases.map((pc) =>
  G.gambitPieceDraws(placesOf(pc), poses, { selected: 2 }).map((d) => ({
    id: d.piece.id,
    plate: Array.from(d.plate),
    disc: d.disc,
    bar: d.bar,
    remap: d.remap ? [...d.remap.values()][0].split('_').pop() : null,
  })),
);
out.facing = [
  [[0, 0, 0], [1, 2, 3], 0.2, 0.1, false],
  [[1, 1, 1], [1, 5, 1], 0.3, 0.4, true],
  [[0.5, 0, -2], [-3, 1, 4], 1, 1, false],
].map(([a, e, w, h, l]) => [a, e, w, h, l, Array.from(G.facingMatrix(a, e, w, h, l))]);

// THE FRAMES: a fake renderer and document; every call one row of a stream.
const stream = [];
let next = 0;
const names = new Map();
const renderer = {
  createMesh: (m) => {
    const id = next++;
    stream.push(['make', id, m.positions.length / 3, m.subMeshes[0].textureRecord, fnv(new Float32Array(m.positions))]);
    names.set(id, id);
    return { id };
  },
  destroyMesh: (m) => stream.push(['destroy', m.id]),
  drawMesh: (m, mat, remap, opts) =>
    stream.push(['draw', m.id, Array.from(mat), remap ? [...remap.values()][0].split('_').pop() : null, !!opts?.noShadow]),
  uploadTexture: (a, r, c, opts) => stream.push(['upload', r, c.width, c.height, !!opts?.cutout]),
  releaseTexture: (a, r) => stream.push(['release', r]),
};
const U = new Proxy(function () {}, { get: () => U, apply: () => U, construct: () => U });
const doc = {
  createElement: () => ({
    width: 0,
    height: 0,
    getContext() {
      const { ctx } = recorder({
        getImageData: (x, y, w, h) => ({ data: new Uint8ClampedArray(w * h * 4) }),
        measureText: () => ({ width: 10 }),
        createLinearGradient: () => ({ addColorStop() {} }),
        createRadialGradient: () => ({ addColorStop() {} }),
        createPattern: () => U,
      });
      return ctx;
    },
  }),
};
const draw = G.createGambitTableDraw(renderer, { doc });
const P = placesOf(placesCases[0]);
const motion = {
  pieces: poses,
  floats: [{ at: [5, 10], text: '+12', rise: 0.3 }, { at: [9.2, 1], text: '-3x', rise: 0 }],
  shots: [{ from: [5, 11], to: [9, 1], k: 0.45 }],
};
const scenes = [
  { look: looks[1], crowns: [0, 2], now: 0 },
  { look: looks[1], crowns: [0, 2], now: 1234, poses: motion, eye: [0.2, 1.4, 0.9] },
  { look: { ...looks[1], selected: 4 }, crowns: [1, 3], now: 2500 },
  { look: looks[0], crowns: [1, 3], now: 4000 },
];
out.scenes = scenes;
out.frames = scenes.map((s) => {
  stream.length = 0;
  draw.draw({ places: P, ...s });
  return [...stream];
});
stream.length = 0;
draw.destroy();
out.destroyed = [...stream];
write('gambit', out);
