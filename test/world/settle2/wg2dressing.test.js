// WG2 A TOWN'S DRESSING: each culture's props (settle2Dressing.js, settle2DressModels.js) - every culture its own five to
// eight kinds, none shared; each kind a model inside its footprint below a body's head, its footing reaching down; every
// culture's kinds all standing in its towns; none on a way, a door's front, a stair, a path, a wall, a gate, a yard, a
// terrace, a platform, a well, a stall, a dock, a bridge, a field, the water or another prop, each measured against the
// features' own models; each on the ground the stream draws, never floating or sunk, or on its stilt house's deck, or
// hung on its building's face; the same every time; standing in the town's blocks, solid and shut to its walkers; and
// the town's record untouched. Mutation-checked (tools/mutants/wg2dressing.json).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readBake, BAKE_DIR } from '../../../tools/wg2Bake.mjs';
import { decodeBake } from '../../../src/world/gen2/bakeCodec.js';
import { gen2Install } from '../../../src/world/gen2/gen2Ground.js';
import { regionSampler } from '../../../src/world/gen2/regionSampler.js';
import * as W from '../../../src/formats/worldData/worldDataReplacement.js';
import { layoutRmbBlock } from '../../../src/world/rmbLayout.js';
import { isSolidModel } from '../../../src/world/customModels.js';
import * as T from '../../../src/world/settle2/settle2Towns.js';
import * as Bk from '../../../src/world/settle2/settle2Blocks.js';
import { settle2Features, featureShapeOf, featureModel, isSettle2ModelId, dressId } from '../../../src/world/settle2/settle2Features.js';
import { settle2Dressing, STYLE_DRESS, drawnSpan, DRESS_LAW } from '../../../src/world/settle2/settle2Dressing.js';
import { DRESS_KINDS, DRESS_INDEX, dressCode, dressShapeOf, dressModel, DRESS_STEP_M, DRESS_FOOT_STEPS, DRESS_VARIANTS, ringOf, STYLE_FEATURE_LOOK, STALL_CLOTH } from '../../../src/world/settle2/settle2DressModels.js';
import { generateBakedTown, townRectOf, overlaps, wayGap, STYLES } from '../../../src/world/gen2/settle/settlementGen.js';
import { TEST_SETTLEMENTS } from '../../../src/world/gen2/settle/testSettlements.js';
import { drawnAt, groundOnPad } from '../../../src/world/gen2/padLaw.js';

const bakes = ['hammerfell-test', 'blackmarsh-test'].map((id) => readBake(`${BAKE_DIR}/${id}.wg2.gz`)), fit = decodeBake(bakes[0]).header.fit;
gen2Install(bakes, fit); W.installWorldDataReplacement(); Bk.installSettle2();
const TOWNS = T.settle2Towns(), P = 819.2, B = 102.4, HEAD = 2.2;
/** A town on its ground, its features and its dressing: `ground` the region's with the town's pads, `water` its. */
function dressed(town, ground, water) {
  const placed = settle2Features(town, ground, water).placed;
  return { town, ground, water, placed, props: settle2Dressing(town, ground, water, placed) };
}
const SHIPPED = TOWNS.map((at) => dressed(at.town, (x, y) => at.region.heightAt(x, y), (x, y) => at.region.waterAt(x, y)));
// a town of every culture on the test regions' ground, each type its own features: a river town's docks, a village's
// fields, a walled town's gates; the raised cultures on the marsh as well
const BARE = Object.fromEntries(['hammerfell-test', 'blackmarsh-test'].map((id, k) => [id, regionSampler(decodeBake(bakes[k]), { bare: true })]));
const SYNTHETIC = STYLES.flatMap((style) => [[3, 'riverTown'], [0, 'village'], [2, 'fortifiedTown'], ...(style.raised ? [[4, 'stiltVillage']] : [])].map(([base, type]) => {
  const spec = { ...TEST_SETTLEMENTS[base], id: `x-${style.key}-${type}`, style: style.key, type }, sampler = BARE[spec.region];
  const town = { ...generateBakedTown(sampler, spec), ordinal: 40 + base }, pads = town.terrainOps.filter((op) => op.kind === 'pad');
  const ground = (x, y) => { let height = sampler.heightAt(x, y); for (const pad of pads) height = groundOnPad(pad, x, y, height); return height; };
  return dressed(town, ground, (x, y) => sampler.waterAt(x, y));
}));
const ALL = [...SHIPPED, ...SYNTHETIC];
const local = (town) => (x, y) => [(x - town.plaza.x) * P, (y - town.plaza.y) * P];
const rectOf = (town, prop) => townRectOf(local(town)(prop.at[0], prop.at[1]), prop.dir, featureShapeOf(prop.id).size, 0);

test('WG2-DRESS EVERY CULTURE ITS OWN: each of the nine cultures names five to eight kinds, every kind is one culture\'s alone, and each set\'s every place names one of its own (mutants: a kind lent to another culture)', () => {
  assert.deepEqual(Object.keys(STYLE_DRESS).sort(), STYLES.map((style) => style.key).sort(), 'a set for every culture in styles.json');
  const owner = new Map();
  for (const [style, set] of Object.entries(STYLE_DRESS)) {
    const kinds = new Set([...set.centre, ...set.rim, set.street, set.shop, set.tavern, set.temple, ...set.house, set.work, set.civic, ...set.docks, ...set.fields, set.gate, set.wayIn].filter(Boolean));
    assert.ok(kinds.size >= 5 && kinds.size <= 8, `${style}: ${kinds.size} kinds`);
    for (const key of kinds) {
      assert.ok(DRESS_KINDS[DRESS_INDEX[key]]?.key === key, `${style}: ${key} a kind`);
      assert.ok(!owner.has(key) || owner.get(key) === style, `${key} both ${owner.get(key)}'s and ${style}'s`);
      owner.set(key, style);
    }
  }
  assert.equal(owner.size, DRESS_KINDS.length, 'every kind a culture\'s');
});

test('WG2-DRESS A CULTURE\'S WELL AND STALLS: a town\'s well wears its culture\'s roof and its stalls its culture\'s cloth, Daggerfall\'s own hangings (mutants: the cloth unread, the roof unread)', () => {
  assert.deepEqual(Object.keys(STYLE_FEATURE_LOOK).sort(), STYLES.map((style) => style.key).sort());
  assert.ok(new Set(Object.values(STYLE_FEATURE_LOOK).map((look) => `${look.wellRoof},${look.cloth}`)).size >= 5, 'the cultures told apart');
  let stalls = 0;
  for (const one of ALL) {
    const look = STYLE_FEATURE_LOOK[one.town.style];
    for (const feature of one.placed.filter((f) => f.kind === 'well' || f.kind === 'stall')) {
      const shape = featureShapeOf(feature.id), pictures = featureModel(feature.id).subMeshes.map((sub) => `${sub.textureArchive}_${sub.textureRecord}`);
      if (feature.kind === 'well') assert.ok(shape.roofRec === look.wellRoof && pictures.includes(`169_${look.wellRoof}`), `${one.town.id}: its well's roof`);
      else { assert.ok(shape.roofRec === look.cloth && pictures.includes(STALL_CLOTH[look.cloth].join('_')), `${one.town.id}: its stall's cloth`); stalls++; }
    }
  }
  assert.ok(stalls > 100);
});

test('WG2-DRESS THE MODELS: every kind builds at every footing and variant; below a body\'s head it stays inside its footprint, a hung one flat to its wall behind it; its footing reaches its code\'s depth; its code reads back; the rings are exact circles (mutants: a footing cut short, the foot unread, the variant unread)', () => {
  for (const [index, kind] of DRESS_KINDS.entries()) {
    for (const foot of [0, 4, DRESS_FOOT_STEPS]) for (const variant of [0, 5, DRESS_VARIANTS - 1]) {
      const code = dressCode(index, foot, variant), shape = dressShapeOf(code), model = dressModel(shape), [w, depth] = kind.size;
      assert.deepEqual([shape.dress, shape.foot, shape.variant, featureShapeOf(dressId(code)).dress], [kind.key, foot * DRESS_STEP_M, variant, kind.key], `${kind.key} read back`);
      assert.ok(model.indices.length >= 12 && model.positions.every(Number.isFinite), `${kind.key}: a model`);
      let low = Infinity, high = -Infinity;
      for (let v = 0; v < model.positions.length; v += 3) {
        const [x, y, z] = [model.positions[v], model.positions[v + 1], model.positions[v + 2]];
        low = Math.min(low, y); high = Math.max(high, y);
        if (y < HEAD || kind.hung) assert.ok(Math.abs(x) <= w / 2 + 0.02 && Math.abs(z) <= depth / 2 + 0.02, `${kind.key}: (${x.toFixed(2)}, ${y.toFixed(2)}, ${z.toFixed(2)}) outside its ${w} x ${depth} m`);
      }
      assert.ok(high <= kind.tall + 0.01, `${kind.key}: ${high.toFixed(2)} m over its ${kind.tall}`);
      if (!kind.hung) assert.ok(low <= -foot * DRESS_STEP_M + 1e-6 && low >= -foot * DRESS_STEP_M - 0.05, `${kind.key}: its footing to ${low} for ${-foot * DRESS_STEP_M}`);
      else assert.ok(low > 1, `${kind.key}: hung over a body's head and shoulders`);
    }
  }
  for (const [sides, turned] of [[4, false], [6, false], [8, false], [12, false], [16, false], [4, true], [6, true], [8, true]]) {
    const ring = ringOf(sides, turned);
    assert.equal(ring.length, sides);
    ring.forEach(([c, s], k) => {
      assert.ok(Math.abs(c * c + s * s - 1) < 1e-15, 'on the circle');
      const [nc, ns] = ring[(k + 1) % sides];
      assert.ok(Math.abs(c * nc + s * ns - ring[1][0] * ring[0][0] - ring[1][1] * ring[0][1]) < 1e-12, 'evenly spaced');
    });
  }
});

test('WG2-DRESS EACH CULTURE STANDS ITS KINDS: the test towns and a town of every culture by its river, a village and a walled town stand every kind of its set - a centrepiece, its rim, its lamps along its ways, its doors dressed, and its docks\', fields\', gates\' and ways in\'s own (mutants: the rim unread, the lamps never stood, the docks\' kinds one alone)', () => {
  for (const [style, set] of Object.entries(STYLE_DRESS)) {
    const towns = ALL.filter((one) => one.town.style === style), stood = new Set(towns.flatMap((one) => one.props.map((prop) => prop.dress)));
    const kinds = new Set([...set.centre, ...set.rim, set.street, set.shop, set.tavern, set.temple, ...set.house, set.work, set.civic, ...set.docks, ...set.fields, set.gate, set.wayIn].filter(Boolean));
    assert.deepEqual([...kinds].filter((key) => !stood.has(key)), [], `${style}: its kinds standing`);
    for (const one of towns) assert.ok(one.props.every((prop) => kinds.has(prop.dress)), `${one.town.id}: only its own culture's`);
  }
  for (const one of SHIPPED) {
    const sites = {};
    for (const prop of one.props) sites[prop.site] = (sites[prop.site] ?? 0) + 1;
    assert.ok(sites.centre >= 1 && sites.rim >= 4 && sites.street >= 10 && sites.door >= 5, `${one.town.id}: ${JSON.stringify(sites)}`);
    if (one.town.features.some((f) => f.kind === 'dock')) assert.ok(sites.dock >= 1, `${one.town.id}: by its dock`);
    if (one.town.features.some((f) => f.kind === 'field')) assert.ok(sites.field >= 2, `${one.town.id}: by its fields`);
  }
  assert.ok(SHIPPED.find((one) => one.town.style === 'argonian').props.some((prop) => prop.mode === 'deck'), 'a stilt house\'s deck dressed');
  assert.ok(SYNTHETIC.some((one) => one.props.some((prop) => prop.mode === 'hung')), 'a Nord house\'s shield on its wall');
});

/** The rectangle (town metres) a feature's model stands on below a body's head: its vertices' reach across and along. */
function modelRect(town, feature) {
  const model = featureModel(feature.id);
  let half = 0, near = Infinity, far = -Infinity;
  for (let v = 0; v < model.positions.length; v += 3) {
    if (model.positions[v + 1] > HEAD + 1) continue;
    half = Math.max(half, Math.abs(model.positions[v]));
    near = Math.min(near, model.positions[v + 2]);
    far = Math.max(far, model.positions[v + 2]);
  }
  const c = local(town)(feature.at[0], feature.at[1]), mid = -(near + far) / 2;
  return townRectOf([c[0] + feature.dir[0] * mid, c[1] + feature.dir[1] * mid], feature.dir, [2 * half, far - near], 0);
}
test('WG2-DRESS KEPT CLEAR: no prop on a way\'s running width, a door\'s front, a building, a field, the water or another prop, nor on any feature\'s model - a wall, a gate, a yard, a terrace\'s ring, a stair, a path, a platform, the well, a stall, a dock or a bridge (mutants: the ways unread, the features unread, the doors\' fronts, the stairs, the props\' gap, the water)', () => {
  let n = 0;
  for (const one of ALL) {
    const { town, placed, props } = one, toLocal = local(town), roads = town.roads.map((road) => ({ ...road, pts: road.pts.map(([x, y]) => toLocal(x, y)) }));
    const models = placed.filter((feature) => feature.kind !== 'dress').map((feature) => ({ feature, rect: modelRect(town, feature) }));
    const fields = town.features.filter((f) => f.kind === 'field').map((f) => townRectOf(toLocal(f.at[0], f.at[1]), f.dir, [f.size[1], f.size[0]], 0));
    const buildings = town.buildings.map((b, i) => ({ i, rect: townRectOf(toLocal(b.at.x, b.at.y), b.at.dir, b.footprint, 0) }));
    const doors = town.buildings.filter((b) => b.doors.length).map((b) => townRectOf(toLocal(b.doors[0].x + (b.doors[0].dir[0] * 1.5) / P, b.doors[0].y + (b.doors[0].dir[1] * 1.5) / P), b.doors[0].dir, [2.4, 3], 0));
    props.forEach((prop, k) => {
      const rect = rectOf(town, prop), what = `${town.id} ${prop.dress} (${prop.site}) at ${rect.c.map((v) => v.toFixed(1))}`;
      for (const road of roads) assert.ok(wayGap(road.pts, rect) >= road.width / 2 + DRESS_LAW.road - 1e-9, `${what}: on a ${road.kind}`);
      for (const { feature, rect: other } of models) {
        const own = prop.mode === 'deck' && feature.kind === 'platform' && feature.at[0] === town.buildings[prop.building].at.x;
        assert.ok(own || !overlaps(other, rect), `${what}: on a ${feature.kind}`);
      }
      for (const field of fields) assert.ok(!overlaps(field, rect), `${what}: in a field`);
      for (const door of doors) assert.ok(!overlaps(door, rect), `${what}: before a door`);
      for (const b of buildings) assert.ok(!overlaps(b.rect, rect) || (prop.mode === 'hung' && b.i === prop.building), `${what}: in a building`);
      for (const other of props.slice(k + 1)) assert.ok(!overlaps(townRectOf(rect.c, prop.dir, featureShapeOf(prop.id).size, DRESS_LAW.gap - 0.01), rectOf(town, other)), `${what}: on a ${other.dress}`);
      if (prop.mode === 'ground') assert.ok([...rect.corners, rect.c].every(([x, y]) => !one.water(town.plaza.x + x / P, town.plaza.y + y / P)), `${what}: in the water`);
      n++;
    });
  }
  assert.ok(n > 2000, `${n} props`);
});

test('WG2-DRESS ON ITS GROUND: a prop stands at the highest of the ground the stream draws under it and its footing reaches the lowest - never sunk, never floating - the span measured exactly; a stilt house\'s on its deck; a hung one on its building\'s face beside its door (mutants: the span\'s crossings unread, its level the lowest, the footing rounded down, the deck\'s place, the hung one off its wall)', () => {
  let ground = 0, deck = 0, hung = 0;
  for (const one of ALL) {
    const { town, props } = one, px = Math.floor(town.centre.x), py = Math.floor(town.centre.y);
    for (const prop of props) {
      const shape = featureShapeOf(prop.id), rect = rectOf(town, prop), world = ([x, y]) => [town.plaza.x + x / P, town.plaza.y + y / P], what = `${town.id} ${prop.dress}`;
      if (prop.mode === 'ground') {
        let lo = Infinity, hi = -Infinity;
        for (let a = -1; a <= 1.0001; a += 0.125) for (let b = -1; b <= 1.0001; b += 0.125) {
          const point = world([rect.c[0] + rect.axes[0][0] * rect.half[0] * a + rect.axes[1][0] * rect.half[1] * b, rect.c[1] + rect.axes[0][1] * rect.half[0] * a + rect.axes[1][1] * rect.half[1] * b]);
          const height = drawnAt(one.ground, point[0], point[1]);
          lo = Math.min(lo, height); hi = Math.max(hi, height);
        }
        const [spanLo, spanHi] = drawnSpan(one.ground, rect.corners.map(world), px, py);
        assert.ok(spanLo <= lo + 1e-9 && spanHi >= hi - 1e-9, `${what}: the span ${spanLo}..${spanHi} holds the lattice's ${lo}..${hi}`);
        assert.ok(prop.z >= hi - 1e-9, `${what}: sunk ${(hi - prop.z).toFixed(3)} m`);
        assert.ok(prop.z - shape.foot <= lo + 1e-9, `${what}: floating ${(prop.z - shape.foot - lo).toFixed(3)} m`);
        assert.ok(hi - lo <= DRESS_LAW.span + 1e-9, `${what}: on a slope of ${(hi - lo).toFixed(2)} m`);
        ground++;
      } else {
        const b = town.buildings[prop.building], n = b.at.dir, centre = local(town)(b.at.x, b.at.y), off = [rect.c[0] - centre[0], rect.c[1] - centre[1]];
        const along = off[0] * n[0] + off[1] * n[1], across = Math.abs(-off[0] * n[1] + off[1] * n[0]), [w, depth] = shape.size;
        assert.deepEqual(prop.dir, n, `${what}: facing as its building`);
        assert.equal(shape.foot, 0, `${what}: no footing`);
        if (prop.mode === 'deck') {
          assert.equal(prop.z, b.ground.level, `${what}: on its deck`);
          assert.ok(b.ground.kind === 'stilts' && along - depth / 2 > b.footprint[1] / 2 && along + depth / 2 <= b.footprint[1] / 2 + 1.2 && across + w / 2 <= (b.footprint[0] + 0.4) / 2, `${what}: within its deck`);
          deck++;
        } else {
          assert.equal(prop.z, b.doors[0].z, `${what}: at its door's floor`);
          assert.ok(Math.abs(along - depth / 2 - b.footprint[1] / 2) < 1e-9 && across + w / 2 <= b.footprint[0] / 2 && across - w / 2 >= 1, `${what}: on its face beside its door`);
          hung++;
        }
      }
    }
  }
  assert.ok(ground > 2000 && deck >= 20 && hung >= 20, `${ground} on the ground, ${deck} on decks, ${hung} hung`);
});

test('WG2-DRESS DETERMINISTIC: a town is dressed the same however often and in whatever order, from its record alone, and its record is untouched (mutants: a count kept between towns)', () => {
  const again = (one) => settle2Dressing(one.town, one.ground, one.water, settle2Features(one.town, one.ground, one.water).placed);
  const before = SHIPPED.map((one) => JSON.stringify(one.town));
  const reversed = [...SHIPPED].reverse().map(again).reverse();
  SHIPPED.forEach((one, k) => {
    assert.deepEqual(reversed[k], one.props, `${one.town.id}: the same props`);
    assert.equal(JSON.stringify(one.town), before[k], `${one.town.id}: its record untouched`);
  });
  for (const one of ALL) for (const prop of one.props) assert.ok(featureShapeOf(prop.id).variant < DRESS_KINDS[DRESS_INDEX[prop.dress]].variants, `${prop.dress}: a look of its own`);
  const ids = new Set(SHIPPED.flatMap((one) => one.props.map((prop) => prop.id)));
  assert.ok([...ids].every((id) => id < 2 ** 31 && isSettle2ModelId(id)), 'each a model of the lane');
});

test('WG2-DRESS IN THE BLOCKS: every prop stands in its town\'s blocks as a model of the lane at its place and level, solid; a standing one\'s cells shut to the walkers; and the arrivals stand clear of them (mutants: the walkers\' cells open, the arrivals blind to them, the family not solid)', () => {
  const served = (name) => W.getDFBlockReplacementData(W.getNewDFBlockIndex(name), name);
  for (const [k, at] of TOWNS.entries()) {
    const { props } = SHIPPED[k], base = T.settle2Base(at.town), got = [];
    const blocks = new Map();
    for (let i = 0; i < 64; i++) {
      const bx = i % 8, by = Math.floor(i / 8), block = served(T.settle2BlockName(at.town.ordinal, bx, by));
      blocks.set(`${bx},${by}`, block);
      for (const m of layoutRmbBlock(block).models) if (m.recordIndex == null && featureShapeOf(m.modelIdNum)?.kind === 'dress') got.push({ id: m.modelIdNum, x: bx * B + m.matrix[12], y: m.matrix[13], z: by * B + m.matrix[14] });
    }
    assert.equal(got.length, props.length, `${at.town.id}: every prop stood`);
    const auto = (x, z) => { const bx = Math.floor(x / B), bz = Math.floor(z / B); return blocks.get(`${bx},${bz}`).rmbBlock.fldHeader.autoMapData[(63 - Math.floor((z - bz * B) / 1.6)) * 64 + Math.floor((x - bx * B) / 1.6)]; };
    for (const prop of props) {
      const c = [(prop.at[0] - at.px) * P, (at.py + 1 - prop.at[1]) * P], g = got.find((one) => one.id === prop.id && Math.hypot(one.x - c[0], one.z - c[1]) < 0.05);
      assert.ok(g, `${at.town.id} ${prop.dress} at ${c}`);
      assert.ok(Math.abs(base + g.y - T.sceneOf(prop.z)) < 0.013, `${prop.dress}: at its level`);
      assert.ok(isSolidModel(prop.id), `${prop.dress}: solid`);
      if (prop.mode !== 'hung') assert.notEqual(auto(c[0], c[1]), 0, `${at.town.id} ${prop.dress}: its cell shut`);
    }
    const arrivals = Bk.townArrivals(at, [...SHIPPED[k].placed, ...props]);
    for (const [x, y] of arrivals) for (const prop of props) {
      const [w, depth] = featureShapeOf(prop.id).size;
      assert.ok(Math.hypot((x - prop.at[0]) * P, (y - prop.at[1]) * P) > Math.hypot(w, depth) / 2 + 1, `${at.town.id}: an arrival on a ${prop.dress}`);
    }
  }
});
