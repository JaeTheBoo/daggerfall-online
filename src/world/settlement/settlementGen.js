// @ts-check
// A SETTLEMENT LAID OUT ON ITS GROUND. A ring town wraps
// a square; a row town follows an arc - round a hillside, along a shore. Its layout (settlementLayout.js, stages A to C) cuts
// it into cells, each a flat pad near its natural height, terraced so every step is climbable. This dresses a layout -
// streets, plots, a building on each plot big enough, the archetype's services on the best of them, features, keys -
// and checks the plan. Deterministic from its inputs on every engine (exactMath.js). Not a DFU member.
import { hash32 } from '../blockHash.js';
import { dsin, dcos, datan2, dhypot } from './exactMath.js';
import { BUILDING_TYPES, isResidence } from '../buildingNames.js';
import { GUILD_FACTION_IDS, DIVINES } from '../../systems/guild/guildFactions.js';
import { SETTLEMENT_CONTRACT_VERSION, validateSettlement } from './settlementContract.js';
import { emptyIdLedger, reconcileBuildingIds, anchorLedger } from './settlementIds.js';
import { SETTLEMENT_STYLES, SETTLEMENT_ARCHETYPES } from './settlementStyles.js';
import { FORT_WALL, FORT_TOWER, FEATURE_CLEAR, MARKET_RING, featureReach } from './settlementLimits.js';
import { distanceToSegment, pointInRing, edgeDistance, ringWithin } from './settlementGeometry.js';
import { dressTree } from './settlementTree.js';
import { dressRibbon } from './settlementRibbon.js';
import { layoutSettlement, polarFrame, along, splits, cm, clampWithin, compassBearing, ringCentroid, TAU, GENERATOR_ID, SETTLEMENT_GENERATOR_VERSION, CUT_STEPS_MAX, districtDraw, yardTrees, onRoad } from './settlementLayout.js';

export { GENERATOR_ID, SETTLEMENT_GENERATOR_VERSION, ARC_STEP, ISLAND_GAP, DECK_CLEAR, ROW_RADIUS, SHORE_RADIUS, layoutSettlement, yardTrees, onRoad } from './settlementLayout.js';

/** @typedef {import('./settlementContract.js').SettlementPlan} SettlementPlan @typedef {import('./settlementContract.js').Building} Building */
/** @typedef {import('./settlementIds.js').IdLedger} IdLedger @typedef {readonly [number, number]} Pt */
const LAYOUT_OF = (input) => layoutSettlement(input, /** @type {any} */ (input.env));
/**
 * Lay out a settlement: its layout on `input.env`, dressed.
 * @param {import('./settlementLayout.js').SettlementInput} input
 * @returns {{ plan: SettlementPlan, ledger: IdLedger, report: any }}
 */
export const generateSettlement = (input) => dressSettlement(input, LAYOUT_OF(input));


/**
 * Stages D to G on a layout: the terrain worker's, or layoutSettlement's. `check` false skips the contract's check (a host
 * standing a plan its generator's tests and the publish already hold to it).
 * @param {import('./settlementLayout.js').SettlementInput} input @param {ReturnType<typeof layoutSettlement>} laidOut @param {{ check?: boolean }} [opts]
 * @returns {{ plan: SettlementPlan, ledger: IdLedger, report: any }}
 */
export function dressSettlement(input, laidOut, { check = true } = {}) {
  const { place, origin, seed, params = {} } = input;
  const archetype = SETTLEMENT_ARCHETYPES[input.archetype], style = SETTLEMENT_STYLES[input.style];
  if (!archetype) throw new RangeError(`no settlement archetype '${input.archetype}' (settlementStyles.js SETTLEMENT_ARCHETYPES)`);
  if (!style) throw new RangeError(`no settlement style '${input.style}' (settlementStyles.js SETTLEMENT_STYLES)`);
  const rngOf = districtDraw(input);   // each plot drawn by its own cell and number
  const density = clampWithin(params.density ?? 1, 0.5, 2), openShare = clampWithin(params.open ?? 0.08, 0, 0.9);
  const frame = polarFrame(laidOut.c), inset = (radius, metres) => frame.du(metres, radius);
  const { ring, inner, uStart, uSpan, vOut, edges, radii, reachOf, grids, gateSectors, gateBand, gap, ws: streetWidth, wl: laneWidth, plotDepth, bands, sectors, size, keepHalf, made, datum, pads, layout } = laidOut;
  const planLinks = laidOut.links;
  const cells = new Map(laidOut.cells.map((cell) => [cell.id, cell]));
  const outR = (j) => radii[j][reachOf[j]];
  const cellId = (k, j) => (k === 0 ? 'plaza' : `c${k}.${j}`);
  const kept = { length: laidOut.keptCount };

  // D - each band's street along its inner edge, each sector's lane; districts by sector (a tree's own: settlementTree.js)
  const tree = layout === 'tree' ? dressTree(input, laidOut, { density, openShare, kind: archetype.centreFeature }) : layout === 'ribbon' ? dressRibbon(input, laidOut, { density, openShare }) : null;   // a street tree's own, or a grown town's along its roads
  const streets = tree?.streets ?? [], plots = tree?.plots ?? [], features = tree?.features ?? [], districts = tree?.districts ?? [];
  for (let j = 0; j < (tree ? 0 : sectors); j++) {
    if (laidOut.core && reachOf[j] < 1) continue;   // a sector its town's roads left unbuilt is no district
    const [startU, endU] = edges[j], innerR = laidOut.core ? radii[j][0] : ring ? inner : inner + vOut;
    const poly = [...along(frame, grids[j], startU, endU, outR(j)), ...(innerR > 1 ? along(frame, grids[j], startU, endU, innerR).reverse() : [frame.c])];
    districts.push({ id: `d${j}`, purpose: gateSectors.includes(j) ? 'market' : 'residential', poly: dedupe(poly) });
  }
  for (const cell of cells.values()) {
    if (cell.k < 1 || tree) continue;
    const streetR = cell.a + streetWidth / 2, streetStartU = cell.u0 + inset(streetR, gap / 2 + 0.5), streetEndU = cell.u1 - inset(streetR, gap / 2 + 0.5);
    streets.push({ id: `s${cell.k}.${cell.j}`, rank: cell.k === 1 ? 'main' : 'side', width: streetWidth, pad: cell.id, path: along(frame, grids[cell.j], streetStartU, streetEndU, streetR) });
    const laneU = (radius) => cell.u0 + inset(radius, gap / 2 + laneWidth / 2);
    streets.push({ id: `w${cell.k}.${cell.j}`, rank: gateSectors.includes(cell.j) ? 'main' : 'alley', width: laneWidth, pad: cell.id, path: [frame.toW(laneU(cell.a + 0.5), cell.a + 0.5), frame.toW(laneU(cell.b - 0.5), cell.b - 0.5)] });
  }

  // E, F - plots behind each street; a building on each big enough, its door to the street
  const proposed = tree?.proposed ?? [];
  for (const cell of [...cells.values()].sort((x, y) => (x.k - y.k) || (x.j - y.j))) {
    if (cell.k < 1 || tree) continue;
    const frontR = cell.a + streetWidth, depth = Math.min(plotDepth, cell.b - style.back - frontR);
    if (depth < style.depth[0] * 0.7) continue;
    const frontStartU = cell.u0 + inset(frontR, gap / 2 + laneWidth), frontEndU = cell.u1 - inset(frontR, gap / 2);
    const draw = rngOf(cell.j), choose = (/** @type {readonly number[]} */ range, /** @type {number[]} */ ...salt) => range[0] + (range[1] - range[0]) * draw(...salt);
    const n = Math.floor(((frontEndU - frontStartU) * frontR) / (choose(style.frontage, 8, cell.k, cell.j) / density));
    if (n < 1) continue;
    for (const [local, [splitStart, splitEnd]] of splits(draw, n, frontEndU - frontStartU, 9 + cell.k * 31 + cell.j).entries()) {   // a plot's number is its split's: one dropped renames none
      const plotStartU = frontStartU + splitStart, plotEndU = frontStartU + splitEnd;
      if (cell.road && onRoad(cell.road, plotStartU, plotEndU, inset(frontR, 3))) continue;   // the road runs here - its plots either side
      const id = `${cell.id}.p${local}`;
      const poly = [...along(frame, grids[cell.j], plotStartU, plotEndU, frontR), ...along(frame, grids[cell.j], plotStartU, plotEndU, frontR + depth).reverse()];
      plots.push({ id, pad: cell.id, poly, street: `s${cell.k}.${cell.j}`, district: `d${cell.j}` });
      // a chord sags inside its arc: the front wall's across the whole plot, the plot's back edge's across one grid step
      const half = (plotEndU - plotStartU) / 2, sag = frontR * (1 - dcos(half));
      const step = (cell.u1 - cell.u0) / Math.max(1, grids[cell.j].length - 1), backSag = (frontR + depth) * (1 - dcos(Math.min(half, step / 2)));
      const set = 0.5 + draw(16, cell.k, cell.j, local) * 1.2;
      const wallR = frontR + set + sag, buildingDepth = Math.min(depth - set - 0.05 - sag - backSag, choose(style.depth, 10, cell.k, cell.j, local)), backR = wallR + buildingDepth;
      const halfGap = style.gap / 2, leftU = (radius) => plotStartU + inset(radius, halfGap), rightU = (radius) => plotEndU - inset(radius, halfGap);
      const buildingRing = [frame.toW(leftU(wallR), wallR), frame.toW(rightU(wallR), wallR), frame.toW(rightU(backR), backR), frame.toW(leftU(backR), backR)];
      const width = dhypot(buildingRing[1][0] - buildingRing[0][0], buildingRing[1][1] - buildingRing[0][1]);
      if (width < 5 || buildingDepth < 5 || draw(17, cell.k, cell.j, local) < openShare || !ringWithin(buildingRing, poly)) {   // too small, left open, or past its plot's curve
        features.push({ id: `g${id}`, kind: 'garden', pad: cell.id, at: ringCentroid(poly) });
        continue;
      }
      const door = /** @type {Pt} */ ([cm((buildingRing[0][0] + buildingRing[1][0]) / 2), cm((buildingRing[0][1] + buildingRing[1][1]) / 2)]);
      const facing = degrees(compassBearing(-dsin((plotStartU + plotEndU) / 2), -dcos((plotStartU + plotEndU) / 2)));   // toward the street: the frame's centre
      const prestige = (1 - (cell.k - 1) / Math.max(1, bands)) * 0.6 + (gateSectors.includes(cell.j) ? 0.3 : 0) + draw(11, cell.k, cell.j, local) * 0.1;
      proposed.push({ id, c: cell, fp: buildingRing, door, facing, prestige, area: width * buildingDepth, tall: choose(style.storeys, 12, cell.k, cell.j, local) });
    }
  }
  if (input.archetype === 'outskirts' && laidOut.core) openGround(features, plots, cells, rngOf);
  const mound = cells.get('mound');
  if (mound) {
    const keepBearing = mound.gb, buildingRing = [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([dx, dz]) => frame.toW(keepBearing + datan2(dx, dz), keepHalf * Math.SQRT2));
    const door = /** @type {Pt} */ ([cm((buildingRing[2][0] + buildingRing[3][0]) / 2), cm((buildingRing[2][1] + buildingRing[3][1]) / 2)]);
    proposed.unshift({ id: 'keep', c: mound, fp: buildingRing, door, facing: degrees(keepBearing), prestige: 2, area: 4 * keepHalf * keepHalf, keep: true, tall: style.storeys[1] });
  }

  // the services take their plots: near the square (the inner bands), near a gate, or the best left
  const types = BUILDING_TYPES, taken = new Map();
  if (mound) taken.set('keep', { type: types.Palace, factionId: 0 });
  const order = [...proposed].sort((x, y) => y.prestige - x.prestige || (x.id < y.id ? -1 : 1));
  // Every service first keeps the plot it was published on while that plot stands; one whose plot is gone takes a
  // plot drawn afresh (its anchor new, or its district's seed its own) before another district's - so none moves a house
  const was = new Map((input.published ?? []).map((building) => [building.anchor, building.type]));
  const serve = (/** @type {any} */ plot, /** @type {any} */ service) => taken.set(plot.id, { type: types[service.type], factionId: types[service.type] === types.Temple ? DIVINES[style.temple] : service.guild ? GUILD_FACTION_IDS[service.guild] : 0 });
  const homeless = archetype.services.filter((service) => {
    const kept = order.find((plot) => !taken.has(plot.id) && was.get(plot.id) === types[service.type]);
    if (kept) serve(kept, service);
    return !kept;
  });
  const fresh = (/** @type {any} */ plot) => !was.has(plot.id) || input.districtSeeds?.[`d${plot.c.j}`] !== undefined;
  for (const service of homeless) {
    const score = (plot) => (service.near === 'plaza' ? -plot.c.k : service.near === 'gate' ? (gateSectors.includes(plot.c.j) ? 10 : 0) + (ring || tree ? plot.c.k : -plot.c.k) : 0) * 10 + plot.prestige + (service.type === 'Temple' ? plot.area / 100 : 0);
    const free = order.filter((plot) => !taken.has(plot.id)), open = free.filter(fresh);
    if (!free.length) break;
    serve((open.length ? open : free).reduce((x, y) => (score(y) > score(x) ? y : x)), service);
  }
  const buildings = proposed.map((proposal) => {
    const assigned = taken.get(proposal.id) ?? { type: proposal.prestige > 0.75 ? types.House2 : types.House1, factionId: 0 };
    return /** @type {Building} */ ({
      key: 0, source: 'procedural', anchor: proposal.id, pad: proposal.c.id, at: ringCentroid(proposal.fp), yaw: proposal.facing, lift: 0, footprint: proposal.fp,
      storeys: proposal.keep ? style.storeys[1] + 1 : clampWithin(Math.round(proposal.tall + (proposal.prestige > 0.8 ? 1 : 0)), 1, style.storeys[1] + 1),   // its plot's draw: a neighbour gone re-rolls none
      exterior: { kind: 'procedural', style: input.style }, interior: { kind: 'generated', plan: proposal.id }, entrances: [{ n: 0, at: proposal.door, facing: proposal.facing }],
      type: assigned.type, factionId: assigned.factionId, quality: clampWithin(Math.round(1 + 19 * (archetype.wealth * 0.6 + Math.min(1, proposal.prestige) * 0.4)), 1, 20),
      nameSeed: hash32(place >>> 0, ...[...proposal.id].map((character) => character.charCodeAt(0))) & 0x7fffffff, access: isResidence(assigned.type) ? 'private' : 'public',
    });
  });

  // G - the square's feature, the yards' trees, the walls and towers, the docks
  // the outskirts' heart is their town; a row town's is an open plot near its middle
  const centre = archetype.centreFeature === 'none' ? null : tree ? tree.centre : cells.has('plaza') ? centreSpot(archetype.centreFeature, frame, laidOut, uStart + 0.3, Math.min(inner * 0.7, inner - 2)) : ring ? null : rowSquare(archetype.centreFeature, frame, laidOut, features, proposed, uStart + uSpan / 2, new Map(plots.map((plot) => [plot.id, plot])));
  if (centre?.garden) features.splice(features.indexOf(centre.garden), 1);
  if (centre) features.push({ id: 'centre', kind: archetype.centreFeature, pad: centre.pad ?? 'plaza', at: centre.at, ...(centre.size === undefined ? {} : { size: centre.size }) });
  for (const yardTree of yardTrees(input, laidOut)) features.push({ id: yardTree.id, kind: 'tree', pad: yardTree.pad, at: yardTree.at });
  for (const w of laidOut.walls) features.push({ id: w.id, kind: 'wall', path: w.path, ground: w.ground });
  for (const tower of laidOut.towers) features.push({ id: tower.id, kind: 'tower', at: tower.at, y: tower.y });
  for (const dock of laidOut.docks) features.push({ id: dock.id, kind: 'dock', path: dock.path });
  // the outline holds every pad, a fort's walls and towers past its rim, a river town's docks out over its water
  const beyond = laidOut.walls.length + laidOut.towers.length ? FORT_WALL.thick + 2 * FORT_TOWER.r + 3 * FEATURE_CLEAR : 0;
  const outer = (/** @type {number} */ j) => (beyond ? Math.max(outR(j), outR((j + 1) % sectors), outR((j + sectors - 1) % sectors)) + beyond : outR(j));
  const quay = Math.min(inner + vOut, ...laidOut.docks.map((dock) => dhypot(dock.path[1][0] - laidOut.c[0], dock.path[1][1] - laidOut.c[1]) - 1));
  const allStops = grids.flat().filter((stop, i, a) => i === 0 || stop - a[i - 1] > 1e-9);
  const footprint = tree ? dedupe(null, tree.footprint) : dedupe(laidOut.c, [...edges.flatMap(([startU, endU], j) => along(frame, grids[j], startU, endU, outer(j))), ...(ring ? [] : along(frame, allStops, uStart, uStart + uSpan, quay).reverse())]);

  // A grown town's keys are its anchors' own; a published settlement keeps its ledger
  const ledger0 = input.keys === 'anchored' ? anchorLedger(place, buildings.map((b) => b.anchor)) : input.ledger ?? emptyIdLedger(place);
  const ids = reconcileBuildingIds(ledger0, buildings, { protectedKeys: input.protectedKeys, published: input.published });
  const gates = tree ? tree.gates : gateSectors.filter((j) => cells.has(cellId(gateBand, j))).map((j, i) => {
    const cell = cells.get(cellId(gateBand, j));
    const gateR = ring ? cell.b - 1 : cell.a + streetWidth / 2;
    const gateU = ring ? cell.u0 + inset(gateR, gap / 2 + laneWidth / 2) : j === 0 ? cell.u0 + inset(gateR, gap / 2 + 1) : cell.u1 - inset(gateR, gap / 2 + 1);
    return { id: `gate${i}`, pad: cell.id, at: frame.toW(gateU, gateR) };
  });
  if (laidOut.core) gates.unshift({ id: 'gate-core', pad: 'plaza', at: /** @type {Pt} */ ([cm(laidOut.core.centre[0]), cm(laidOut.core.centre[1])]) });   // The outskirts' way in is their town
  /** @type {SettlementPlan} */
  const plan = {
    contract: SETTLEMENT_CONTRACT_VERSION, place, source: 'procedural', generator: { id: GENERATOR_ID, version: SETTLEMENT_GENERATOR_VERSION, seed: seed >>> 0 }, revision: 0,
    origin, footprint, pads, links: planLinks, gates, streets, districts, buildings: ids.buildings, plots, features,
  };
  const cut = [...cells.values()].filter((cell) => !cell.raised).map((cell) => Math.abs(cell.h - cell.natural));
  const problems = check ? validateSettlement(plan) : [];   // unchecked, a host's: the plan is held to the contract where it is made
  // fit: a site the archetype cannot stand on (a cut town on a marsh, a cliff) lays out too little or cuts too deep
  const fit = { kept: made ? cm(kept.length / made) : 0, buildings: buildings.length, least: archetype.services.length + 2, cutMax: cm(Math.max(0, ...cut)), cutLimit: cm(CUT_STEPS_MAX * style.terrace) };
  return {
    plan, ledger: ids.ledger,
    report: {
      ok: !problems.length && !ids.conflicts.length && fit.buildings >= fit.least && fit.cutMax <= fit.cutLimit, fit,
      layout, centre: frame.c, shore: laidOut.shore, ...(tree ? { bearing: laidOut.bearing } : {}), datum, problems, conflicts: ids.conflicts,
      counts: { pads: pads.length, links: planLinks.length, plots: plots.length, buildings: buildings.length, features: features.length },
      services: buildings.filter((b) => !isResidence(b.type)).length, relief: pads.length ? cm(Math.max(...pads.map((pad) => pad.y)) - Math.min(...pads.map((pad) => pad.y))) : 0,
    },
  };
}


/**
 * A grown town's open plots, dressed in place: by each road in, its innermost open plot that has the room a well or a
 * wayside shrine (its sector's draw) facing its road, and the largest open plot left a small market - so the outskirts are no
 * ring of gardens alone. Only an open plot is taken, so no building, no key and no street moves.
 * @param {any[]} features @param {any[]} plots @param {Map<string, any>} cells @param {(j: number) => (...salt: number[]) => number} rngOf
 */
export function openGround(features, plots, cells, rngOf) {
  const plotOf = new Map(plots.map((plot) => [plot.id, plot]));
  const room = (/** @type {any} */ feature) => {
    const poly = plotOf.get(feature.id.slice(1))?.poly;
    return poly ? Math.min(...poly.map((corner, i) => distanceToSegment(feature.at, corner, poly[(i + 1) % poly.length]))) : 0;
  };
  const fits = (/** @type {any} */ feature, /** @type {string} */ kind, /** @type {number|undefined} */ size = undefined) => room(feature) >= featureReach({ kind, size }) + FEATURE_CLEAR;
  const byRoad = new Set(), inward = (/** @type {any} */ feature) => cells.get(feature.pad)?.k ?? Infinity;
  for (const feature of [...features].sort((one, other) => inward(one) - inward(other))) {   // the innermost first, either side of its road
    const cell = cells.get(feature.pad);
    if (feature.kind !== 'garden' || !cell?.road?.length || byRoad.has(cell.j)) continue;
    const kind = rngOf(cell.j)(41, cell.j) < 0.5 ? 'well' : 'statue';
    if (!fits(feature, kind)) continue;
    feature.kind = kind;
    byRoad.add(cell.j);
    if (kind === 'statue' && cell.frame) feature.yaw = degrees(datan2(-cell.frame.out[0], -cell.frame.out[1]));   // a wayside shrine faces its road
  }
  const open = features.filter((feature) => feature.kind === 'garden').sort((x, y) => room(y) - room(x) || (x.id < y.id ? -1 : 1));
  for (const size of [MARKET_RING, MARKET_RING * 0.85, MARKET_RING * 0.7, MARKET_RING * 0.6]) {
    const spot = open.find((feature) => fits(feature, 'market', size));
    if (spot) { spot.kind = 'market'; spot.size = size; return; }
  }
}

/**
 * The square's feature: at its preferred bearing and distance from the middle, else the nearest that keeps its body on
 * the square, off the keep's mound and clear of every way onto it; a market's ring drawn in on a small square. Null where
 * none fits. @param {string} kind @param {ReturnType<typeof polarFrame>} frame @param {ReturnType<typeof layoutSettlement>} layout
 * @param {number} bearing @param {number} distance
 */
export function centreSpot(kind, frame, layout, bearing, distance) {
  const plaza = layout.cells.find((cell) => cell.id === 'plaza'), mound = layout.cells.find((cell) => cell.id === 'mound');
  const rim = Math.min(...plaza.poly.map((corner, i) => distanceToSegment(frame.c, corner, plaza.poly[(i + 1) % plaza.poly.length])));   // its chords' nearest
  const ways = layout.links.filter((link) => link.from === 'plaza' || link.to === 'plaza');
  for (const size of kind === 'market' ? [MARKET_RING, MARKET_RING * 0.85, MARKET_RING * 0.7] : [undefined]) {
    const reach = featureReach({ kind, size }), least = mound ? mound.b + reach + FEATURE_CLEAR : 0, most = rim - reach - FEATURE_CLEAR;
    if (most < least) continue;
    const out = [], start = clampWithin(distance, least, most);
    for (let step = start; step > least; step -= 1) out.push(step);
    out.push(least);
    for (let step = start + 1; step <= most; step += 1) out.push(step);   // then outward, toward the rim
    for (const away of out) {
      for (let k = 0; k < (away > 0 ? 48 : 1); k++) {
        const at = frame.toW(bearing + (k % 2 ? 1 : -1) * Math.ceil(k / 2) * (TAU / 48), away);
        if (ways.every((link) => distanceToSegment(at, link.a, link.b) >= reach + link.width / 2 + FEATURE_CLEAR)) return { at, size };
      }
    }
  }
  return null;
}

/**
 * A row town's heart: the open plot nearest the middle of its arc, a nearer band's before a further one's, its feature in
 * the plot's middle where its body keeps clear of every house, every way and its pad's rim. Null where none does.
 * @param {string} kind @param {ReturnType<typeof polarFrame>} frame @param {ReturnType<typeof layoutSettlement>} layout
 * @param {any[]} features its gardens among them @param {Array<{ fp: Pt[] }>} proposed @param {number} middle @param {Map<string, any>|null} [plots]
 */
export function rowSquare(kind, frame, layout, features, proposed, middle, plots = null) {
  const reach = featureReach({ kind }), room = reach + FEATURE_CLEAR, pads = new Map(layout.pads.map((pad) => [pad.id, pad])), band = new Map(layout.cells.map((cell) => [cell.id, cell.k]));
  const apart = (/** @type {Pt} */ at) => { const turn = compassBearing(at[0] - frame.c[0], at[1] - frame.c[1]) - middle; return Math.abs(datan2(dsin(turn), dcos(turn))); };
  const open = features.filter((feature) => feature.kind === 'garden').sort((x, y) => band.get(x.pad) - band.get(y.pad) || apart(x.at) - apart(y.at) || (x.id < y.id ? -1 : 1));
  for (const garden of open) {
    const at = garden.at, clear = (/** @type {readonly Pt[]} */ ring) => !pointInRing(at, ring) && edgeDistance(at, ring) >= room;
    const plot = plots?.get(garden.id.slice(1));
    if (edgeDistance(at, pads.get(garden.pad).poly) < room || (plot && edgeDistance(at, plot.poly) < reach) || !proposed.every((house) => clear(house.fp))) continue;   // its body on its own plot
    if (layout.links.every((link) => distanceToSegment(at, link.a, link.b) >= room + link.width / 2)) return { at, pad: garden.pad, garden };
  }
  return null;
}

const degrees = (/** @type {number} */ rad) => cm((((rad * 180) / Math.PI) % 360 + 360) % 360);

/** A ring with no point within 5 cm of the one before it (two sectors' radii a hair apart). Given the frame's centre `c`, of
 *  two such points the farther from it stays, so an outline still holds every pad behind it.
 *  @param {readonly number[]|null} centre @param {Pt[]} [ring] */
function dedupe(centre, ring) {
  if (!ring) { ring = /** @type {Pt[]} */ (/** @type {unknown} */ (centre)); centre = null; }
  const far = (point) => (centre ? dhypot(point[0] - centre[0], point[1] - centre[1]) : 0);
  const near = (point, other) => dhypot(point[0] - other[0], point[1] - other[1]) <= 0.05;
  const out = [];
  for (const point of ring) {
    const last = out[out.length - 1];
    if (!last || !near(point, last)) out.push(point);
    else if (far(point) > far(last)) out[out.length - 1] = point;
  }
  while (out.length > 1 && near(out[0], out[out.length - 1])) { const last = /** @type {Pt} */ (out.pop()); if (far(last) > far(out[0])) out[0] = last; }
  return out;
}
