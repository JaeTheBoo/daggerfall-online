// WG2 THE WORLD EDITOR: a designer's tool over a region's bake - the map
// from above to edit on (brushes, biome paint, settlements, a district made again, a building removed), the pixel under
// the last click in 3D through the game's own renderer, named layers, undo and redo, the checks a town and protected
// property must pass, the road from draft to published, and packages in and out. Every change is data in the
// document (world/gen2/edit/); the bake is never written. Nothing runs until the page boots it.
import { decodeBake } from '../world/gen2/bakeCodec.js';
import { regionSampler, kernelUnits } from '../world/gen2/regionSampler.js';
const PIXEL_M = TERRAIN_SIZE;   // a world pixel's metres
import { TEST_REGIONS } from '../world/gen2/testRegions.js';
import { BIOME_TABLE, SOILS, ROCKS } from '../world/gen2/tables.js';
import { newDoc, addOp, addLayer, withLayer, editedSampler, docStale, madeTowns, nextOrdinal } from '../world/gen2/edit/editLayers.js';
import { historyOf, commitEdit, undo, redo } from '../world/gen2/edit/editHistory.js';
import { newHistory, saveDraft, advanceRevision, rollback, rollbackTarget, docDiff, docPrint, published } from '../world/gen2/edit/revisions.js';
import { propertyConflicts, retiredBy } from '../world/gen2/edit/propertyGuard.js';
import { exportPackage, importPackage } from '../world/gen2/edit/contentPackage.js';
import { generateBakedTown, STYLES, SETTLEMENT_KINDS } from '../world/gen2/settle/settlementGen.js';
import { settlementProblems } from '../world/gen2/settle/settlementValidate.js';
import { mintIds, settlementMapId } from '../world/gen2/settle/buildingRecord.js';
import { TEST_SETTLEMENTS } from '../world/gen2/settle/testSettlements.js';
import TOWN_LEDGER from '../world/gen2/data/townBooks.json' with { type: 'json' };
import { settlementOnPixel } from '../world/settlement/settlementPlaces.js';
import { setTamrielFit } from '../world/tamriel/tamrielFrame.js';
import { gunzipped, bakeUrl } from '../scenes/gen2Host.js';
import { canonReady } from '../world/gen2/canon.js';
import { downstreamOf } from '../world/gen2/continent.js';
import { Renderer } from '../render/renderer.js';
import { buildTerrainGrid, buildTerrainIndices, convertTilemap, TERRAIN_TILE_DIM } from '../world/terrain/terrainSurface.js';
import { generateTileData, assignTiles } from '../world/terrain/terrainTiles.js';
import { HEIGHTMAP_DIMENSION, MAX_TERRAIN_HEIGHT, TERRAIN_SIZE, STREAMING_TERRAIN_SCALE } from '../world/terrain/terrainSampler.js';
import { perspective, lookAt, identity, mirrorProjectionX } from '../world/mat4.js';

const TOOLS = ['look', 'raise', 'lower', 'smooth', 'flatten', 'biome', 'road', 'river', 'settlement', 'district', 'remove'];
/** The towns' books as the ledger holds them: what the bake mints every town from. */
const LEDGER_BOOKS = new Map(Object.entries(TOWN_LEDGER.towns ?? {}).map(([id, row]) => [id, row.book]));
/** How a town is made and minted, as the bake makes it (wg2Bake.mjs bakeBytes). */
const TOWN_LAW = Object.freeze({ generate: generateBakedTown, mint: mintIds, mapId: settlementMapId });
/** The documents whose towns are kept made before the keep is dropped. */
const TOWNS_KEPT = 16;

/** Boot the editor on a document (the page's own). @param {Document} doc */
export async function bootWorldEditor(doc) {
  const byId = (id) => /** @type {any} */ (doc.getElementById(id));
  const state = { bakes: new Map(), region: null, S: null, bare: null, E: null, hist: null, revs: newHistory(), revsOf: new Map(), protected: null, staged: new Set(), layer: 0, tool: 'look', towns: new Map(), pick: null, course: [] };
  for (const region of TEST_REGIONS) byId('region').append(new globalThis.Option(region.id, region.id));
  for (const b of BIOME_TABLE) byId('biome').append(new globalThis.Option(b.name, String(b.id)));
  for (const kind of SETTLEMENT_KINDS) byId('stype').append(new globalThis.Option(kind.name, kind.key));
  for (const style of STYLES) byId('sstyle').append(new globalThis.Option(style.name, style.key));
  for (const tool of TOOLS) { const b = doc.createElement('button'); b.textContent = tool; b.onclick = () => { state.tool = tool; drawTools(); }; byId('tools').append(b); }
  const drawTools = () => { state.course = []; [...byId('tools').children].forEach((b) => b.classList.toggle('on', b.textContent === state.tool)); };
  drawTools();

  async function load(id) {
    if (!state.bakes.has(id)) {
      const res = await fetch(bakeUrl(`${id}.wg2`));
      state.bakes.set(id, decodeBake(await gunzipped(new Uint8Array(await res.arrayBuffer()))));
    }
    const decoded = state.bakes.get(id);
    // the towns are made on the ground without the shipped towns' pads, as the bake makes them
    state.region = decoded; state.S = regionSampler(decoded); state.bare = regionSampler(decoded, { bare: true }); state.hist = historyOf(newDoc(id, decoded.print)); state.layer = 0; state.towns.clear();
    // the settlements' pixels under the region's own fit; this region's revisions
    setTamrielFit(decoded.header.fit);
    state.revs = state.revsOf.get(id) ?? newHistory();
    byId('layoutLink').href = `/play/?wg2=${id}&layout`;   // the town layout editor, in the game, over the region in hand
    refresh();
  }
  const docNow = () => state.hist.now;
  function change(next) { state.hist = commitEdit(state.hist, next); refresh(); }
  function refresh() {
    state.E = editedSampler(state.S, docNow());
    drawLayers(); drawMap(); check();
  }

  // ── the map from above
  const map = byId('map'), ctx = map.getContext('2d');
  const view = () => { const rect = state.region.header.rect, scale = Math.min(map.width / rect.w, map.height / rect.h); return { r: rect, sc: scale, ox: (map.width - rect.w * scale) / 2, oy: (map.height - rect.h * scale) / 2 }; };
  const toWorld = (event) => { const b = map.getBoundingClientRect(), mapView = view(); return [mapView.r.x + ((event.clientX - b.left) * (map.width / b.width) - mapView.ox) / mapView.sc, mapView.r.y + ((event.clientY - b.top) * (map.height / b.height) - mapView.oy) / mapView.sc]; };
  function drawMap() {
    map.width = map.clientWidth * (globalThis.devicePixelRatio || 1); map.height = map.clientHeight * (globalThis.devicePixelRatio || 1);
    const fields = state.region.fields, w = fields.elev.w, height = fields.elev.h, img = ctx.createImageData(w, height), show = byId('show').value, [lo, hi] = fields.elev.range();
    for (let j = 0; j < height; j++) for (let i = 0; i < w; i++) {
      const k = j * w + i, x = fields.elev.x0 + (i + 0.5) / fields.elev.res, y = fields.elev.y0 + (j + 0.5) / fields.elev.res;
      const e = state.E.heightAt(x, y), shade = 0.75 + 0.25 * Math.max(-1, Math.min(1, (state.E.heightAt(x - 0.4, y - 0.4) - e) / 40));
      let colour;
      const env = /** @type {any} */ (state.E.env(x, y));
      if (show === 'biome') colour = BIOME_TABLE[env.biome].color;
      else if (show === 'soil') colour = SOILS[fields.soil.data[k]].color;
      else if (show === 'rock') colour = ROCKS[fields.rock.data[k]].color;
      else if (show === 'precip') { const level = Math.min(1, fields.precip.data[k] / 2500); colour = [255 * (1 - level), 200 * level + 40, 255 * level]; }
      else if (show === 'temp') { const level = Math.min(1, Math.max(0, (fields.temp.data[k] + 10) / 40)); colour = [255 * level, 80, 255 * (1 - level)]; }
      else { const level = (e - lo) / (hi - lo + 1); colour = [90 + 140 * level, 110 + 110 * level, 70 + 120 * level]; }
      if (fields.water.data[k] & 2) colour = [50, 90, 140];
      img.data.set([colour[0] * shade, colour[1] * shade, colour[2] * shade, 255], k * 4);
    }
    const tmp = doc.createElement('canvas'); tmp.width = w; tmp.height = height; tmp.getContext('2d').putImageData(img, 0, 0);
    const mapView = view();
    ctx.imageSmoothingEnabled = false; ctx.fillStyle = '#000'; ctx.fillRect(0, 0, map.width, map.height);
    ctx.drawImage(tmp, mapView.ox, mapView.oy, mapView.r.w * mapView.sc, mapView.r.h * mapView.sc);
    const toCanvas = (x, y) => [mapView.ox + (x - mapView.r.x) * mapView.sc, mapView.oy + (y - mapView.r.y) * mapView.sc];
    ctx.strokeStyle = '#5aa0e0'; ctx.lineWidth = 1.5;
    for (const river of state.region.header.rivers) { ctx.beginPath(); river.pts.forEach((point, n) => ctx[n ? 'lineTo' : 'moveTo'](...toCanvas(point[0], point[1]))); ctx.stroke(); }
    for (const [list, colour] of [[state.E.ways.roads, '#c8b48a'], [state.E.ways.rivers, '#3f7fd0']]) {
      ctx.strokeStyle = colour; ctx.lineWidth = 2.5;
      for (const course of list) { ctx.beginPath(); course.pts.forEach((point, n) => ctx[n ? 'lineTo' : 'moveTo'](...toCanvas(point[0], point[1]))); ctx.stroke(); }
    }
    if (state.course.length) { ctx.strokeStyle = '#ffffff'; ctx.setLineDash([4, 3]); ctx.beginPath(); state.course.forEach((point, n) => ctx[n ? 'lineTo' : 'moveTo'](...toCanvas(point[0], point[1]))); ctx.stroke(); ctx.setLineDash([]); }
    for (const town of towns()) {
      ctx.strokeStyle = '#e0c080'; ctx.lineWidth = 1;
      for (const road of town.roads) { ctx.beginPath(); road.pts.forEach((point, n) => ctx[n ? 'lineTo' : 'moveTo'](...toCanvas(point[0], point[1]))); ctx.stroke(); }
      ctx.fillStyle = '#d06040';
      for (const b of town.buildings) { const [x, y] = toCanvas(b.at.x, b.at.y), size = Math.max(1.5, (b.footprint[0] / PIXEL_M) * mapView.sc); ctx.fillRect(x - size / 2, y - size / 2, size, size); }
    }
  }

  // ── the region's towns as its bake makes them for a document (editLayers.js madeTowns): its prototypes and the
  // settlements the document places, on the document's ground, each minted from its book in the ledger. No view mints
  // a book of its own, so the ids, slots and home keys shown are the ones the bake gives. Kept by document.
  const prototypes = () => TEST_SETTLEMENTS.filter((prototype) => prototype.region === state.region.header.id);
  /** The ground a document's towns are made on: no document is the bake as it ships. @param {any} doc */
  const townGround = (doc) => (doc ? editedSampler(state.bare, doc) : state.bare);
  /** @param {any} doc a document, or null for none */
  function towns(doc = docNow()) {
    const key = doc ? docPrint(doc) : '';
    if (!state.towns.has(key)) {
      if (state.towns.size >= TOWNS_KEPT) state.towns.clear();
      state.towns.set(key, madeTowns(townGround(doc), prototypes(), doc, LEDGER_BOOKS, TOWN_LAW).map((made) => made.town));
    }
    return state.towns.get(key);
  }
  /** Every ordinal given: the prototypes', the ledger's and every settlement the document places, shown or not. */
  const ordinalsTaken = () => [...TEST_SETTLEMENTS.map((settlement) => settlement.ordinal), ...Object.values(TOWN_LEDGER.towns ?? {}).map((row) => row.ordinal),
    ...docNow().layers.flatMap((layer) => layer.ops.filter((edit) => edit.kind === 'settlement').map((edit) => edit.spec.ordinal))];

  // ── the tools
  map.addEventListener('click', (event) => {
    const [x, y] = toWorld(event), radius = Number(byId('radius').value), strength = Number(byId('strength').value);
    state.pick = [x, y];
    try {
      if (['raise', 'lower', 'smooth'].includes(state.tool)) change(addOp(docNow(), state.layer, { kind: state.tool, x, y, r: radius, strength: strength, falloff: 'smooth' }));
      else if (state.tool === 'flatten') change(addOp(docNow(), state.layer, { kind: 'flatten', x, y, r: radius, level: Number(byId('level').value), falloff: 'smooth' }));
      else if (state.tool === 'biome') change(addOp(docNow(), state.layer, { kind: 'biome', x, y, r: radius, biome: Number(byId('biome').value) }));
      else if (state.tool === 'road' || state.tool === 'river') { state.course.push([x, y]); drawMap(); }
      else if (state.tool === 'settlement') {
        const holder = settlementOnPixel(Math.floor(x), Math.floor(y));
        if (holder) throw new Error(`${holder.name} holds this pixel: a town stands on another`);
        const ordinal = nextOrdinal(ordinalsTaken()), id = `set-ed-${state.region.header.id}-${ordinal}`;
        change(addOp(docNow(), state.layer, { kind: 'settlement', spec: { id, ordinal, name: `Settlement ${ordinal}`, type: byId('stype').value, style: byId('sstyle').value, x, y, seed: Number(byId('seed').value) } }));
      } else if (state.tool === 'district' || state.tool === 'remove') editTown(x, y);
      else drawPreview(x, y);
    } catch (e) { byId('out').textContent = String(/** @type {Error} */ (e).message); }
  });
  function editTown(x, y) {
    let best = null, bestDistance = Infinity;
    for (const town of towns()) for (const b of town.buildings) { const distanceSquared = (b.at.x - x) ** 2 + (b.at.y - y) ** 2; if (distanceSquared < bestDistance) { bestDistance = distanceSquared; best = { t: town, b }; } }
    if (!best) return;
    if (state.tool === 'remove') { change(addOp(docNow(), state.layer, { kind: 'building', id: best.b.id, remove: true })); return; }
    // the district made again: the next drawing of its plots (the town's own seed keeps its shape, roads and districts,
    // so the streets kept round it still meet it)
    const remade = (spec) => ({ ...spec, variant: (spec.variant ?? 0) + 1, regenerate: [best.b.district], keep: { roads: best.t.roads, buildings: best.t.buildings, features: best.t.features, terrainOps: best.t.terrainOps } });
    const layerIndex = docNow().layers.findIndex((layer) => layer.ops.some((operation) => operation.kind === 'settlement' && operation.spec.id === best.t.id));
    if (layerIndex < 0) {   // a prototype: a settlement of its id stands in its place
      change(addOp(docNow(), state.layer, { kind: 'settlement', spec: remade(prototypes().find((prototype) => prototype.id === best.t.id)) }));
      return;
    }
    const ops = docNow().layers[layerIndex].ops.map((operation) => (operation.kind === 'settlement' && operation.spec.id === best.t.id ? { ...operation, spec: remade(operation.spec) } : operation));
    change(withLayer(docNow(), layerIndex, { ...docNow().layers[layerIndex], ops: Object.freeze(ops) }));
  }

  // ── layers, undo, packages
  function drawLayers() {
    byId('layers').replaceChildren(...docNow().layers.map((docLayer, i) => {
      const row = doc.createElement('div'); row.className = i === state.layer ? 'active' : '';
      const vis = doc.createElement('input'); vis.type = 'checkbox'; vis.checked = docLayer.visible; vis.onchange = () => change(withLayer(docNow(), i, { ...docLayer, visible: vis.checked }));
      const lock = doc.createElement('button'); lock.textContent = docLayer.locked ? 'locked' : 'open'; lock.onclick = () => change(withLayer(docNow(), i, { ...docLayer, locked: !docLayer.locked }));
      const name = doc.createElement('span'); name.textContent = `${docLayer.name} (${docLayer.ops.length})`; name.onclick = () => { state.layer = i; drawLayers(); };
      row.append(vis, lock, name);
      return row;
    }));
  }
  byId('addLayer').onclick = () => change(addLayer(docNow(), `Layer ${docNow().layers.length + 1}`));
  byId('undo').onclick = () => { state.hist = undo(state.hist); refresh(); };
  byId('redo').onclick = () => { state.hist = redo(state.hist); refresh(); };
  // a road or a river: clicks lay its points, Enter (or a double click) finishes it, Escape drops it
  const finishCourse = () => {
    if (state.course.length < 2) { state.course = []; return; }
    const width = Number(byId('width').value), pts = state.course;
    state.course = [];
    try {
      change(addOp(docNow(), state.layer, state.tool === 'road' ? { kind: 'road', pts, width } : { kind: 'river', pts, width, depth: Number(byId('depth').value) }));
    } catch (e) { byId('out').textContent = String(/** @type {Error} */ (e).message); }
  };
  map.addEventListener('dblclick', () => finishCourse());
  doc.addEventListener('keydown', (event) => {
    if (event.key === 'Enter') finishCourse();
    if (event.key === 'Escape') { state.course = []; drawMap(); }
  });
  doc.addEventListener('keydown', (event) => {
    if (!(event.ctrlKey || event.metaKey)) return;
    if (event.key === 'z') { state.hist = undo(state.hist); refresh(); } else if (event.key === 'y') { state.hist = redo(state.hist); refresh(); }
  });
  byId('export').onclick = () => {
    const a = doc.createElement('a');
    a.href = URL.createObjectURL(new Blob([JSON.stringify(exportPackage(docNow()), null, 1)], { type: 'application/json' }));
    a.download = `${state.region.header.id}-edit.json`; a.click();
  };
  byId('import').onchange = async () => {
    const got = importPackage(JSON.parse(await byId('import').files[0].text()), state.region.print);
    if (got.refused) { byId('out').textContent = `Refused:\n${got.refused.join('\n')}`; return; }
    change(got.doc);
  };

  // ── the checks and the publishing
  /** A document's checks, written out: answers its problems (an open document's or a revision's own). */
  function check(doc = docNow()) {
    const ground = townGround(doc);   // the ground the bake judges its towns on
    const lines = [], stale = docStale(doc, state.region.header.rect, (rect) => downstreamOf(state.region.header.fit, rect)), problems = [];
    lines.push(`Stale for a re-bake: ${[...stale.keys()].join(', ') || 'nothing'}`);
    for (const town of towns(doc)) {
      const townProblems = settlementProblems(ground, town, { minted: true });
      problems.push(...townProblems.map((w) => `${town.name}: ${w}`));
      lines.push(`${town.name} (${town.type}, ${town.style}): ${town.buildings.length} buildings, ${townProblems.length ? `${townProblems.length} problems\n  ${townProblems.slice(0, 8).join('\n  ')}` : 'sound'}`);
    }
    const conflicts = protectedConflicts(doc);
    lines.push(`Protected property: ${conflicts.map((conflict) => conflict.why).join('; ') || 'no conflict'}`);
    byId('out').textContent = lines.join('\n');
    return problems;
  }
  /** The conflicts with the protected records imported of the change from `from` (the live publication; none: the bake
   *  as it ships) to `doc`: what its operations do, and every building that stood and stands no more. None imported is
   *  itself a conflict, never a pass. @param {any} doc @param {any} [from] */
  const protectedConflicts = (doc, from = published(state.revs)?.doc ?? null) => (state.protected
    ? propertyConflicts(from, doc, state.protected, { retired: retiredBy(towns(from), towns(doc)) })
    : [{ why: 'no protected records loaded - import the homes before publishing' }]);
  const at = () => new Date().toISOString().slice(0, 10);
  const setRevs = (history) => { state.revs = history; state.revsOf.set(state.region.header.id, history); drawRevs(); };
  byId('draft').onclick = () => setRevs(saveDraft(state.revs, docNow(), { author: byId('who').value, note: byId('note').value, at: at() }));
  byId('advance').onclick = () => {
    const last = state.revs.revisions[state.revs.revisions.length - 1];
    if (!last) return;
    const got = advanceRevision(state.revs, last.n, { by: byId('who').value, at: at(), problems: check(last.doc), staged: state.staged.has(last.print), conflicts: protectedConflicts(last.doc) });
    if (got.refused) byId('out').textContent = `Refused:\n${got.refused.join('\n')}`; else setRevs(got.history);
  };
  // staging is a world that tried the revision: its result is recorded against the revision's print, never assumed
  byId('staged').onclick = () => {
    const last = state.revs.revisions[state.revs.revisions.length - 1];
    if (last?.state !== 'staging') { byId('out').textContent = 'Only a revision in staging can pass staging.'; return; }
    state.staged.add(last.print); drawRevs();
  };
  byId('homes').onchange = async () => {
    const got = JSON.parse(await byId('homes').files[0].text()), records = Array.isArray(got) ? got : got?.records;
    if (!Array.isArray(records)) { byId('out').textContent = 'Refused: the file holds no list of protected records.'; return; }
    state.protected = records; check();
  };
  byId('rollback').onclick = () => {
    const target = rollbackTarget(state.revs), got = rollback(state.revs, { by: byId('who').value, at: at(), conflicts: target ? protectedConflicts(target.doc) : [] });
    if (got.refused) byId('out').textContent = got.refused.join('\n'); else setRevs(got.history);
  };
  function drawRevs() {
    const live = published(state.revs);
    byId('revs').textContent = state.revs.revisions.map((revision) => `#${revision.n} ${revision.state}${state.staged.has(revision.print) ? ' (staged)' : ''} ${revision.print} by ${revision.author}: ${revision.note}`).join('\n')
      + (live ? `\n\nLive: #${live.n}. Changes since: ${docDiff(live.doc, docNow()).map((layerDiff) => `${layerDiff.layer} +${layerDiff.added.length} -${layerDiff.removed.length}`).join(', ') || 'none'}` : '');
  }

  // ── the pixel in 3D, through the game's renderer: the edited ground at the kernel's 129 x 129, flat colours a biome
  const view3d = byId('view3d');
  view3d.getContext('webgl2', { antialias: false });
  const renderer = new Renderer(view3d);
  const layers = BIOME_TABLE.map((b) => { const colors = new Uint8Array(64 * 64 * 4); for (let i = 0; i < 64 * 64; i++) colors.set([...b.color, 255], i * 4); return { width: 64, height: 64, colors }; });
  while (layers.length < 64) layers.push(layers[0]);
  renderer.uploadTileArray(900, layers);
  let surface = null, tilemapTex = null, spin = 0, centreY = 0;
  function drawPreview(x, y) {
    const px = Math.floor(x), py = Math.floor(y), dimension = HEIGHTMAP_DIMENSION, heights = new Float32Array(dimension * dimension), tiles = new Uint8Array(TERRAIN_TILE_DIM * TERRAIN_TILE_DIM);
    for (let a = 0; a < dimension; a++) for (let b = 0; b < dimension; b++) heights[a * dimension + b] = kernelUnits(state.E.heightAt(px + a / (dimension - 1), py + 1 - b / (dimension - 1))) / MAX_TERRAIN_HEIGHT;
    const tileData = generateTileData(heights, 40, 40, dimension);
    assignTiles(tileData, tiles, true);
    for (let j = 0; j < TERRAIN_TILE_DIM; j++) for (let i = 0; i < TERRAIN_TILE_DIM; i++) tiles[j * TERRAIN_TILE_DIM + i] = /** @type {any} */ (state.E.env(px + (i + 0.5) / TERRAIN_TILE_DIM, py + 1 - (j + 0.5) / TERRAIN_TILE_DIM)).biome << 2;
    centreY = heights[(dimension >> 1) * dimension + (dimension >> 1)] * MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE;   // the camera rides the ground it looks at
    const grid = buildTerrainGrid(heights, 1);
    surface = renderer.createTerrainSurface(grid.positions, grid.normals, buildTerrainIndices(1));
    tilemapTex = renderer.uploadTilemapTexture(convertTilemap(tiles), TERRAIN_TILE_DIM);
    state.pick = [px, py];
  }
  function frame() {
    if (surface) {
      const w = view3d.clientWidth, height = view3d.clientHeight;
      if (view3d.width !== w || view3d.height !== height) { view3d.width = w; view3d.height = height; }
      spin += 0.004;
      const centre = TERRAIN_SIZE / 2, eye = [centre + Math.sin(spin) * 900, centreY + 700, centre + Math.cos(spin) * 900];
      const proj = mirrorProjectionX(perspective(1, w / height, 1, 8000)), viewM = lookAt(eye, [centre, centreY, centre], [0, 1, 0]);
      const light = new Float32Array([0.4, 0.8, 0.3]);
      renderer.setLighting(new Float32Array([0.45, 0.45, 0.48]), 0.8, new Float32Array([1, 0.95, 0.85]));
      renderer.setLightDir(light); renderer.setClearColor([0.05, 0.06, 0.08, 1]); renderer.setFog('exp2', 0.0001, 0, 0, [0.05, 0.06, 0.08]);
      renderer.beginFrame(proj, viewM, light);
      renderer.drawTerrain(surface, identity(), renderer.tileArrays.get(900), tilemapTex, 6.4);
    }
    globalThis.requestAnimationFrame(frame);
  }
  globalThis.requestAnimationFrame(frame);

  byId('region').onchange = () => load(byId('region').value);
  byId('show').onchange = () => drawMap();
  globalThis.addEventListener('resize', () => drawMap());
  await canonReady();   // the continent's drainage (the stale stages' basin) reads the relief
  await load(TEST_REGIONS[0].id);
}

if (globalThis.document) bootWorldEditor(globalThis.document).catch((e) => { globalThis.document.body.textContent = `The editor failed to start: ${e?.message ?? e}`; });
