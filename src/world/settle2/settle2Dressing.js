// @ts-check
// A WORLD 2.0 TOWN'S DRESSING: each culture's props (settle2DressModels.js) stood about its town, so a town reads as its
// province at a glance - a centrepiece beside the well, props round the plaza's rim, the culture's lamps along its ways,
// dressing at doors by the building's role, and a few by its gates, ways in, docks and fields. Made at run time from the
// town's record alone, each choice a hash of its ordinal and the spot, each test sums, products and Math.sqrt: every
// client stands the same props and no bake moves. Each keeps off every way's running width, a door's front, stairs,
// paths, walls, gates, yards, terraces, platforms, docks, bridges, fields, the water and every other prop, and stands on
// the ground the stream draws (padLaw.js drawnAt) or a stilt house's deck, its footing down to the lowest of it.
import { DRESS_KINDS, DRESS_INDEX, DRESS_STEP_M, DRESS_FOOT_STEPS, dressCode } from './settle2DressModels.js';
import { dressId, featureShapeOf, FEATURE_M } from './settle2Features.js';
import {
  townRectOf,
  overlaps,
  wayGap,
  polyDist,
  resample,
  RAYS,
  STALL_FOOT,
  STALL_BACK,
} from '../gen2/settle/settlementGen.js';
import { drawnAt, DRAWN_NODES, PAD_MARGIN_M, STAIR_M } from '../gen2/padLaw.js';
import { hash32 } from '../blockHash.js';
import { TERRAIN_SIZE } from '../terrain/terrainSampler.js';

const PIXEL_M = TERRAIN_SIZE;

/**
 * EACH CULTURE'S SET (data/styles.json's keys): `centre` its plaza's centrepieces, `rim` the props round its plaza,
 * `street` its lamp, a door's dressing by its building's role (`shop`, `tavern`, `temple`, `house` - a list, chosen by
 * the house - `work` for a smithy, a mine, a warehouse or a barn, `civic` for a guild, a bank or a barracks), and those by
 * its `docks`, its `fields`, inside its `gate` and at each `wayIn`. Every kind of a culture is in its set.
 */
export const STYLE_DRESS = Object.freeze({
  redguard: {
    centre: ['obelisk', 'tiledFountain'],
    rim: ['palm', 'waterJars', 'brazier'],
    street: 'brazier',
    shop: 'awning',
    tavern: 'waterJars',
    temple: 'brazier',
    house: ['waterJars', 'palm'],
    work: 'waterJars',
    civic: 'brazier',
    docks: ['waterJars'],
    fields: ['waterJars'],
    gate: 'brazier',
    wayIn: 'palm',
  },
  nord: {
    centre: ['runestone'],
    rim: ['fireCauldron', 'meadBarrels', 'woodpile'],
    street: 'lanternPost',
    shop: 'meadBarrels',
    tavern: 'meadBarrels',
    temple: 'fireCauldron',
    house: ['woodpile', 'shield', 'antlers'],
    work: 'woodpile',
    civic: 'shield',
    docks: ['meadBarrels'],
    fields: ['woodpile'],
    gate: 'lanternPost',
    wayIn: 'runestone',
  },
  dunmer: {
    centre: ['tribunalShrine'],
    rim: ['guarTrough', 'netchRack', 'saltriceBaskets'],
    street: 'paperLantern',
    shop: 'saltriceBaskets',
    tavern: 'guarTrough',
    temple: 'paperLantern',
    house: ['ancestorWard', 'saltriceBaskets'],
    work: 'netchRack',
    civic: 'paperLantern',
    docks: ['netchRack'],
    fields: ['guarTrough', 'saltriceBaskets'],
    gate: 'paperLantern',
    wayIn: 'ancestorWard',
  },
  bosmer: {
    centre: ['yffreShrine'],
    rim: ['boneTotem', 'hideRack', 'rotmethJars'],
    street: 'resinLantern',
    shop: 'huntStall',
    tavern: 'rotmethJars',
    temple: 'boneTotem',
    house: ['hideRack', 'rotmethJars'],
    work: 'hideRack',
    civic: 'boneTotem',
    docks: ['hideRack'],
    fields: ['boneTotem'],
    gate: 'boneTotem',
    wayIn: 'boneTotem',
  },
  argonian: {
    centre: ['histShrine'],
    rim: ['fishRack', 'reedBaskets', 'eelTraps'],
    street: 'carvedPost',
    shop: 'reedBaskets',
    tavern: 'fishRack',
    temple: 'carvedPost',
    house: ['reedBaskets', 'fishRack'],
    work: 'eelTraps',
    civic: 'carvedPost',
    docks: ['dugout', 'fishRack', 'eelTraps'],
    fields: ['reedBaskets'],
    gate: 'carvedPost',
    wayIn: 'carvedPost',
  },
  breton: {
    centre: ['marketCross'],
    rim: ['heraldicBanner', 'hayCart', 'flowerBox'],
    street: 'lampPost',
    shop: 'flowerBox',
    tavern: 'heraldicBanner',
    temple: 'wayshrine',
    house: ['flowerBox'],
    work: 'hayCart',
    civic: 'heraldicBanner',
    docks: ['hayCart'],
    fields: ['hayCart'],
    gate: 'heraldicBanner',
    wayIn: 'wayshrine',
  },
  altmer: {
    centre: ['reflectingPool'],
    rim: ['marbleStatue', 'topiary', 'goldBanner', 'marbleBench'],
    street: 'crystalPylon',
    shop: 'topiary',
    tavern: 'marbleBench',
    temple: 'marbleStatue',
    house: ['topiary'],
    work: 'marbleBench',
    civic: 'goldBanner',
    docks: ['marbleBench'],
    fields: ['topiary'],
    gate: 'goldBanner',
    wayIn: 'marbleStatue',
  },
  khajiit: {
    centre: ['moonShrine'],
    rim: ['carpetLine', 'caravanWagon', 'spiceStall'],
    street: 'lanternString',
    shop: 'spiceStall',
    tavern: 'rugPile',
    temple: 'moonShrine',
    house: ['rugPile'],
    work: 'caravanWagon',
    civic: 'carpetLine',
    docks: ['rugPile'],
    fields: ['caravanWagon'],
    gate: 'lanternString',
    wayIn: 'caravanWagon',
  },
  imperial: {
    centre: ['dragonStatue', 'imperialFountain'],
    rim: ['imperialBanner', 'amphorae', 'legionStandard'],
    street: 'ironLamp',
    shop: 'amphorae',
    tavern: 'amphorae',
    temple: 'imperialBanner',
    house: ['amphorae'],
    work: 'amphorae',
    civic: 'legionStandard',
    docks: ['amphorae'],
    fields: ['amphorae'],
    gate: 'legionStandard',
    wayIn: 'milestone',
  },
});
/** A building's role's place in its culture's set. */
const ROLE_GROUP = Object.freeze({
  shop: 'shop',
  store: 'shop',
  tavern: 'tavern',
  temple: 'temple',
  house: 'house',
  barn: 'work',
  smith: 'work',
  mine: 'work',
  warehouse: 'work',
  harbour: 'work',
  guild: 'civic',
  bank: 'civic',
  barracks: 'civic',
});
/** The kinds whose variant is the town's own, not the spot's: one house's colours on every banner of a town. */
const TOWN_VARIANT = new Set(['heraldicBanner']);

/** In metres: the gap kept between two props, past a way's half-width, inside the pixel's edge; the most the drawn ground
 *  may fall across a prop; a lamp's spacing along a main way, a street and a lane; how many in a hundred houses are
 *  dressed; how far a door's dressing stands beside its door's middle, past its frame. */
export const DRESS_LAW = Object.freeze({
  gap: 0.5,
  road: 0.4,
  edge: 2,
  span: 1,
  lampMain: 18,
  lampStreet: 22,
  lampLane: 28,
  houses: 60,
  beside: 1.5,
});
/** A door's front kept clear, [across, out] metres from its face. */
export const DOOR_FRONT = /** @type {[number, number]} */ (/** @type {unknown} */ (Object.freeze([2.8, 3.2])));
const FACE_GAP = 0.25,
  BUILDING_PAD = 0.15,
  DECK_OUT = 1.2,
  DECK_AT = 0.65;

const plus = (a, b) => [a[0] + b[0], a[1] + b[1]];
const times = (a, k) => [a[0] * k, a[1] * k];
const across = (dir) => [-dir[1], dir[0]];
const back = (dir) => [-dir[0], -dir[1]];
/** The box [x0, y0, x1, y1] round points, and whether two boxes come within `reach` of each other. */
const boxOf = (pts) => [
  Math.min(...pts.map((point) => point[0])),
  Math.min(...pts.map((point) => point[1])),
  Math.max(...pts.map((point) => point[0])),
  Math.max(...pts.map((point) => point[1])),
];
const meets = (a, b, reach) =>
  a[0] - reach <= b[2] && b[0] <= a[2] + reach && a[1] - reach <= b[3] && b[1] <= a[3] + reach;

/**
 * THE DRAWN GROUND UNDER A FOOTPRINT, exactly: its least and its most. The stream draws two triangles a 6.4 m quad
 * (drawnAt), so over a convex footprint they lie at its corners, where its edges cross the quads' sides and diagonals,
 * or at a node inside it. `corners` world pixels in turn; `heightAt` the region's.
 * @param {(x: number, y: number) => number} heightAt @param {number[][]} corners @param {number} px @param {number} py
 */
export function drawnSpan(heightAt, corners, px, py) {
  const n = DRAWN_NODES,
    nodes = corners.map(([x, y]) => [(x - px) * n, (py + 1 - y) * n]),
    samples = [...nodes];
  for (let k = 0; k < nodes.length; k++) {
    const a = nodes[k],
      b = nodes[(k + 1) % nodes.length],
      runX = b[0] - a[0],
      runZ = b[1] - a[1],
      at = (share) => [a[0] + runX * share, a[1] + runZ * share];
    const crossings = (from, to) => {
      if (from === to) return;
      for (let line = Math.ceil(Math.min(from, to)); line <= Math.floor(Math.max(from, to)); line++)
        samples.push(at((line - from) / (to - from)));
    };
    crossings(a[0], b[0]);
    crossings(a[1], b[1]);
    crossings(a[0] - a[1], b[0] - b[1]);
  }
  const lowX = Math.ceil(Math.min(...nodes.map((node) => node[0]))),
    highX = Math.floor(Math.max(...nodes.map((node) => node[0]))),
    lowZ = Math.ceil(Math.min(...nodes.map((node) => node[1]))),
    highZ = Math.floor(Math.max(...nodes.map((node) => node[1])));
  for (let i = lowX; i <= highX; i++)
    for (let j = lowZ; j <= highZ; j++) if (insideConvex(nodes, i, j)) samples.push([i, j]);
  let lo = Infinity,
    hi = -Infinity;
  for (const [i, j] of samples) {
    const height = drawnAt(heightAt, px + i / n, py + 1 - j / n);
    if (height < lo) lo = height;
    if (height > hi) hi = height;
  }
  return [lo, hi];
}
/** Whether a point lies in a convex polygon (its corners in turn, either way round): cross products alone. */
function insideConvex(poly, x, y) {
  let sign = 0;
  for (let k = 0; k < poly.length; k++) {
    const a = poly[k],
      b = poly[(k + 1) % poly.length],
      side = (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
    if (side === 0) continue;
    if (sign === 0) sign = side > 0 ? 1 : -1;
    else if ((side > 0 ? 1 : -1) !== sign) return false;
  }
  return true;
}

/**
 * A TOWN'S DRESSING PLACED: each `{ kind: 'dress', id, at: [x, y] world pixels, z: metres over the sea, dir: map, dress,
 * mode, site, building }` - the model's anchor (its footprint's middle) and its frame's -z; `mode` 'ground', 'deck' (a
 * stilt house's) or 'hung' (on a building's face, its back to it); `site` centre, gate, wayIn, rim, door, dock, field or
 * street; a door's `building` its index. `ground(x, y)` and `water(x, y)` the town's region's; `placed` its features
 * (settle2Features.js), kept clear of.
 * @param {any} town @param {(x: number, y: number) => number} ground @param {(x: number, y: number) => any} water @param {any[]} placed
 */
export function settle2Dressing(town, ground, water, placed) {
  const set = STYLE_DRESS[town.style];
  if (!set) return [];
  const ordinal = town.ordinal ?? 0,
    plaza = [town.plaza.x, town.plaza.y],
    px = Math.floor(town.centre?.x ?? town.plaza.x),
    py = Math.floor(town.centre?.y ?? town.plaza.y);
  const local = (x, y) => [(x - plaza[0]) * PIXEL_M, (y - plaza[1]) * PIXEL_M],
    world = ([x, y]) => [plaza[0] + x / PIXEL_M, plaza[1] + y / PIXEL_M];
  const roads = town.roads.map((road) => {
    const pts = road.pts.map(([x, y]) => local(x, y));
    return { kind: road.kind, from: road.from, half: road.width / 2, pts, box: boxOf(pts) };
  });
  const blocks = obstaclesOf(town, placed, local),
    out = [],
    taken = [];

  /** Whether a kind stands at `centre` facing `dir` (`mode` its footing), and where: the placed prop, or null. */
  const tryPlace = (key, centre, dir, mode = 'ground', options = {}) => {
    const index = DRESS_INDEX[key],
      kind = DRESS_KINDS[index],
      rect = townRectOf(centre, dir, kind.size, 0),
      corners = rect.corners.map(world);
    if (
      corners.some(
        ([x, y]) =>
          x < px + DRESS_LAW.edge / PIXEL_M ||
          x > px + 1 - DRESS_LAW.edge / PIXEL_M ||
          y < py + DRESS_LAW.edge / PIXEL_M ||
          y > py + 1 - DRESS_LAW.edge / PIXEL_M,
      )
    )
      return null;
    const box = boxOf(rect.corners);
    if (
      roads.some(
        (road) =>
          meets(road.box, box, road.half + DRESS_LAW.road) && wayGap(road.pts, rect) < road.half + DRESS_LAW.road,
      )
    )
      return null;
    if (
      blocks.some(
        (block) =>
          block.tag !== options.own &&
          !(mode === 'hung' && block.tag === 'building') &&
          meets(block.box, box, 0) &&
          overlaps(block.rect, rect),
      )
    )
      return null;
    if (taken.some((other) => meets(other.box, box, 0) && overlaps(other.rect, rect))) return null;
    let z = options.level ?? 0,
      footSteps = 0;
    if (mode === 'ground') {
      const grown = townRectOf(centre, dir, kind.size, 0.5).corners.map(world);
      if ([...corners, ...grown, world(centre)].some(([x, y]) => water(x, y))) return null;
      const [lo, hi] = drawnSpan(ground, corners, px, py);
      if (!(hi - lo <= DRESS_LAW.span)) return null;
      z = hi;
      footSteps = Math.min(DRESS_FOOT_STEPS, Math.ceil((hi - lo) / DRESS_STEP_M - 1e-9) + 1);
    }
    const variant =
      (TOWN_VARIANT.has(key)
        ? hash32(ordinal, 0x7e1d)
        : hash32(ordinal, 0x7e1e, Math.round(centre[0] * 8), Math.round(centre[1] * 8))) % kind.variants;
    const prop = {
      kind: 'dress',
      id: dressId(dressCode(index, footSteps, variant)),
      at: world(centre),
      z,
      dir,
      dress: key,
      mode,
      site: options.site ?? 'door',
      ...(options.building === undefined ? {} : { building: options.building }),
    };
    out.push(prop);
    const kept = townRectOf(centre, dir, kind.size, DRESS_LAW.gap);
    taken.push({ rect: kept, box: boxOf(kept.corners) });
    return prop;
  };
  const sizeOf = (key) => DRESS_KINDS[DRESS_INDEX[key]].size;
  const halfDiagonal = (key) => {
    const [w, depth] = sizeOf(key);
    return Math.sqrt(w * w + depth * depth) / 2;
  };
  const pick = (list, ...salt) => list[hash32(ordinal, ...salt) % list.length];

  // a centrepiece beside the well, never on it, its front out to the plaza; a second one across the well from it
  if (town.plaza.r > 0)
    set.centre.forEach((key, which) => {
      const start = (hash32(ordinal, 0x3c1) + which * 8) % 16,
        out0 = 1.3 + 1.6 + halfDiagonal(key);
      for (let step = 0; step < 16; step++) {
        const ray = RAYS[(((start + step * 5) % 16) * 3) % 48];
        if (tryPlace(key, times(ray, out0), ray, 'ground', { site: 'centre' })) break;
      }
    });
  // inside each gate, either side of its way, facing into the town
  if (set.gate)
    for (const gate of placed.filter((feature) => feature.kind === 'gate')) {
      const centre = local(gate.at[0], gate.at[1]),
        [w, depth] = sizeOf(set.gate),
        inward = back(gate.dir);
      for (const side of [-1, 1])
        tryPlace(
          set.gate,
          plus(
            plus(centre, times(inward, FEATURE_M.tower / 2 + 1.2 + depth / 2)),
            times(across(gate.dir), side * (FEATURE_M.opening / 2 + 0.9 + w / 2)),
          ),
          inward,
          'ground',
          { site: 'gate' },
        );
    }
  // at each way in, beside its way, the first spot clear from 4 m out to 24 m in
  if (set.wayIn)
    for (const entrance of town.entrances ?? []) {
      const at = local(entrance.at[0], entrance.at[1]),
        [, depth] = sizeOf(set.wayIn);
      const spots = roads
        .filter((road) => road.kind !== 'boardwalk')
        .flatMap((road) => resample(road.pts, 2).map((spot) => ({ spot, road })))
        .filter(
          ({ spot }) => Math.sqrt((spot.x - at[0]) * (spot.x - at[0]) + (spot.y - at[1]) * (spot.y - at[1])) <= 24,
        )
        .map((one, i) => ({
          ...one,
          i,
          far: Math.sqrt((one.spot.x - at[0]) * (one.spot.x - at[0]) + (one.spot.y - at[1]) * (one.spot.y - at[1])),
        }))
        .sort((a, b) => a.far - b.far || a.i - b.i);
      let stood = null;
      for (const { spot, road } of spots) {
        if (spot.x * spot.x + spot.y * spot.y < (town.plaza.r + 4) * (town.plaza.r + 4)) continue;
        for (const side of [1, -1]) {
          const normal = times([-spot.ty, spot.tx], side);
          stood = tryPlace(
            set.wayIn,
            plus([spot.x, spot.y], times(normal, road.half + DRESS_LAW.road + 0.1 + depth / 2)),
            back(normal),
            'ground',
            { site: 'wayIn' },
          );
          if (stood) break;
        }
        if (stood) break;
      }
    }
  // round the plaza's rim, between its stalls and its edge, facing its well
  if (town.plaza.r > 0) {
    const wanted = Math.max(4, Math.min(10, Math.round(town.plaza.r / 2.5))),
      start = hash32(ordinal, 0x41d) % 16;
    let stood = 0;
    for (let step = 0; step < 16 && stood < wanted; step++) {
      const slot = (start + step * 5) % 16,
        ray = RAYS[(slot * 3) % 48],
        key = pick(set.rim, 0x41e, slot),
        [, depth] = sizeOf(key),
        outer = town.plaza.r - 1 - depth / 2,
        inner = 0.7 * town.plaza.r + 2.4 + depth / 2;
      for (const radius of outer >= inner ? [outer, (outer + inner) / 2] : [])
        if (tryPlace(key, times(ray, radius), back(ray), 'ground', { site: 'rim' })) {
          stood++;
          break;
        }
    }
  }
  // at each door, by its building's role: beside the door against its face, on a stilt house's deck, or hung on its face
  town.buildings.forEach((b, i) => {
    const door = b.doors?.[0],
      group = ROLE_GROUP[b.role];
    if (!door || !group || blocks.some((block) => block.tag === `ring:${i}`)) return;
    if (group === 'house' && hash32(ordinal, 0xd00, i) % 100 >= DRESS_LAW.houses) return;
    const key = group === 'house' ? pick(set.house, 0xd01, i) : set[group],
      kind = DRESS_KINDS[DRESS_INDEX[key]],
      [w, depth] = kind.size,
      n = b.at.dir,
      face = plus(local(b.at.x, b.at.y), times(n, b.footprint[1] / 2)),
      first = hash32(ordinal, 0xd02, i) % 2 ? 1 : -1;
    const stilts = b.ground?.kind === 'stilts';
    if (stilts && (depth > 0.9 || kind.hung || DRESS_LAW.beside + w > (b.footprint[0] + 0.4) / 2)) return;
    if (kind.hung && DRESS_LAW.beside + w > b.footprint[0] / 2) return;
    for (const side of [first, -first]) {
      const along = times(across(n), side * (DRESS_LAW.beside + w / 2));
      const stood = kind.hung
        ? tryPlace(key, plus(plus(face, along), times(n, depth / 2)), n, 'hung', { level: door.z, building: i })
        : stilts
          ? tryPlace(key, plus(plus(face, along), times(n, DECK_AT)), n, 'deck', {
              level: b.ground.level,
              own: `platform:${i}`,
              building: i,
            })
          : tryPlace(key, plus(plus(face, along), times(n, FACE_GAP + depth / 2)), n, 'ground', { building: i });
      if (stood && group !== 'temple') break;
    }
  });
  // by each dock's root on the land, either side of its way up from the water, facing the water: one of each dock kind
  placed
    .filter((feature) => feature.kind === 'dock')
    .forEach((dock, dockIndex) => {
      const root = local(dock.at[0], dock.at[1]),
        way = Math.max(
          1.5 + 0.8,
          ...roads.filter((road) => polyDist(road.pts, root[0], root[1]) < 2).map((road) => road.half + DRESS_LAW.road),
        ),
        first = hash32(ordinal, 0xd0c, dockIndex);
      for (let k = 0; k < set.docks.length; k++) {
        const key = set.docks[(first + k) % set.docks.length],
          [w, depth] = sizeOf(key);
        search: for (const out of [0.2, 2.2, 4.5])
          for (const inland of [1, 3, 6, 9])
            for (const side of [1, -1])
              if (
                tryPlace(
                  key,
                  plus(
                    plus(root, times(dock.dir, -(inland + depth / 2))),
                    times(across(dock.dir), side * (way + out + w / 2)),
                  ),
                  dock.dir,
                  'ground',
                  { site: 'dock' },
                )
              )
                break search;
      }
    });
  // at each field, on its side toward its track, facing the track
  town.features.forEach((field, fieldIndex) => {
    if (field.kind !== 'field') return;
    const centre = local(field.at[0], field.at[1]),
      fieldDir = field.dir ?? [1, 0],
      fieldAcross = across(fieldDir),
      key = pick(set.fields, 0xf1e, fieldIndex),
      [, depth] = sizeOf(key);
    const sides = [1, -1]
      .map((side) => ({ side, edge: plus(centre, times(fieldAcross, side * (field.size[1] / 2 + 1.2 + depth / 2))) }))
      .map((one) => ({ ...one, near: Math.min(...roads.map((road) => polyDist(road.pts, one.edge[0], one.edge[1]))) }))
      .sort((a, b) => a.near - b.near || a.side - b.side);
    for (const { side, edge } of sides)
      for (const share of [0, 0.25, -0.25, 0.4, -0.4])
        if (
          tryPlace(key, plus(edge, times(fieldDir, share * field.size[0])), times(fieldAcross, side), 'ground', {
            site: 'field',
          })
        )
          return;
  });
  // the culture's lamps along its ways, every so often, either side in turn, none on the plaza
  const lamps = [];
  if (set.street)
    roads.forEach((road, roadIndex) => {
      if (road.kind === 'boardwalk' || road.from === 'approach') return;
      const spacing =
          road.kind === 'main'
            ? DRESS_LAW.lampMain
            : road.kind === 'street'
              ? DRESS_LAW.lampStreet
              : DRESS_LAW.lampLane,
        [, depth] = sizeOf(set.street),
        turn = hash32(ordinal, 0x1a3, roadIndex) % 2;
      resample(road.pts, spacing).forEach((spot, k) => {
        if (k === 0 || spot.x * spot.x + spot.y * spot.y < (town.plaza.r + 1.5) * (town.plaza.r + 1.5)) return;
        if (
          lamps.some(([x, y]) => (x - spot.x) * (x - spot.x) + (y - spot.y) * (y - spot.y) < spacing * spacing * 0.36)
        )
          return;
        const first = (k + turn) % 2 ? 1 : -1;
        for (const side of [first, -first]) {
          const normal = times([-spot.ty, spot.tx], side);
          if (
            tryPlace(
              set.street,
              plus([spot.x, spot.y], times(normal, road.half + DRESS_LAW.road + 0.05 + depth / 2)),
              back(normal),
              'ground',
              { site: 'street' },
            )
          ) {
            lamps.push([spot.x, spot.y]);
            break;
          }
        }
      });
    });
  return out;
}

/**
 * WHAT A TOWN'S DRESSING KEEPS CLEAR OF, as oriented rectangles in town metres (townRectOf's), each tagged: its buildings,
 * its doors' fronts, its features as placed (settle2Features.js: each wall and yard piece, a gate's towers and its way
 * through, a terrace's ring and pad, a stair, a path, a stilt house's platform and its stair, the well, the stalls, the
 * docks and bridges) and its fields.
 */
function obstaclesOf(town, placed, local) {
  const out = [],
    add = (rect, tag) => out.push({ rect, tag, box: boxOf(rect.corners) }),
    rings = new Map();
  for (const feature of placed) {
    const shape = /** @type {any} */ (featureShapeOf(feature.id)),
      centre = local(feature.at[0], feature.at[1]),
      dir = feature.dir;
    if (!shape) continue;
    if (shape.kind === 'wall') add(townRectOf(centre, dir, [shape.len, FEATURE_M.wall], 0.8), 'wall');
    else if (shape.kind === 'yard') add(townRectOf(centre, dir, [shape.len, FEATURE_M.yard], 0.4), 'yard');
    else if (shape.kind === 'gate') {
      add(townRectOf(centre, dir, [FEATURE_M.opening + 2 * FEATURE_M.tower, FEATURE_M.tower], 0.8), 'gate');
      add(townRectOf(centre, dir, [FEATURE_M.opening + 1.5, 20], 0), 'gate');
    } else if (shape.kind === 'retaining')
      rings.set(`${feature.at[0]},${feature.at[1]}`, townRectOf(centre, dir, [shape.w + 0.8, shape.d + 0.8], 1));
    else if (shape.kind === 'stairs') {
      const treads = Math.max(1, shape.treads, Math.ceil(Math.abs(shape.rise) / STAIR_M.rise)),
        start = shape.sill ? 0 : PAD_MARGIN_M,
        run = treads * (shape.tread > 0 ? shape.tread : FEATURE_M.tread);
      add(townRectOf(plus(centre, times(dir, start + run / 2)), dir, [FEATURE_M.stair, run + 0.2], 0.3), 'stairs');
    } else if (shape.kind === 'path' || shape.kind === 'dock' || shape.kind === 'bridge')
      add(
        townRectOf(
          plus(centre, times(dir, shape.len / 2)),
          dir,
          [shape.wide, shape.len],
          shape.kind === 'path' ? 0.3 : 0.8,
        ),
        shape.kind,
      );
    else if (shape.kind === 'platform') {
      const run = Math.max(1, Math.ceil(shape.piles / STAIR_M.rise)) * FEATURE_M.tread,
        b = town.buildings.findIndex((one) => one.at.x === feature.at[0] && one.at.y === feature.at[1]);
      add(
        townRectOf(
          plus(centre, times(dir, (DECK_OUT - 0.2 + run) / 2)),
          dir,
          [shape.wide, shape.len + 0.2 + DECK_OUT + run],
          0.3,
        ),
        `platform:${b}`,
      );
    } else if (shape.kind === 'well') add(townRectOf(centre, [0, 1], [2.6, 2.6], 0.8), 'well');
    else if (shape.kind === 'stall')
      add(townRectOf(plus(centre, times(dir, -STALL_BACK)), dir, [STALL_FOOT[0], STALL_FOOT[1]], 0.6), 'stall');
  }
  town.buildings.forEach((b, i) => {
    const centre = local(b.at.x, b.at.y),
      n = b.at.dir,
      ring = rings.get(`${b.at.x},${b.at.y}`);
    add(townRectOf(centre, n, b.footprint, BUILDING_PAD), 'building');
    if (ring) add(ring, `ring:${i}`);
    if (b.doors?.[0])
      add(townRectOf(plus(centre, times(n, b.footprint[1] / 2 + DOOR_FRONT[1] / 2)), n, DOOR_FRONT, 0), 'door');
  });
  for (const field of town.features)
    if (field.kind === 'field')
      add(townRectOf(local(field.at[0], field.at[1]), field.dir ?? [1, 0], [field.size[1], field.size[0]], 1), 'field');
  return out;
}
