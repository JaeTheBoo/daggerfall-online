// Travel Options' follow journey (crates/dfo-travel follow.rs): the real createTravelOptions over stub deps, driven
// through the follow key, a leg's arrival, the ring walk and the junction map on made-up path bytes, locations, places
// and facings, each step's state and host calls written down for tests/follow.rs to match. Pixels run past the Bay's
// table (x to 1300, y past 500), whose bytes come through setRoadsPastTable. No ARENA2 data.
import { travelCases } from './travelCases.mjs';

import * as to from '../../src/systems/travel/travelOptions.js';
import { setRoadsPastTable } from '../../src/world/road/pathData.js';
import { MAP_W, MAP_H } from '../../src/world/road/roadNetwork.js';
import { mapPixelWorldOrigin, MID_LO, MID_HI, MP_WORLD_UNITS } from '../../src/systems/travel/travelPaths.js';

const { add, write } = travelCases();

let seed = 0x5eed1234;
const rnd = () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const int = (n) => Math.floor(rnd() * n);
const pick = (a) => a[int(a.length)];
const bit = () => 1 << int(8);

/** A pixel's path byte: none, one way, two ways (a straight or a bend), or any. */
function pathByte() {
  const r = rnd();
  if (r < 0.25) return 0;
  if (r < 0.35) return bit();
  if (r < 0.8) {
    const a = bit();
    let b = bit();
    while (b === a) b = bit();
    return a | b;
  }
  return int(256);
}

const net = { roads: new Uint8Array(MAP_W * MAP_H), tracks: new Uint8Array(MAP_W * MAP_H) };
let table = new Map();
const key = (x, y) => `${x},${y}`;
setRoadsPastTable((kind, x, y) => table.get(key(x, y))?.[kind] ?? 0);
const onTable = (x, y) => x >= 0 && y >= 0 && x < MAP_W && y < MAP_H;

const YAWS = [0, 22.5, 45, 67.5, 90, 112.5, 135, 180, 202.5, 225, 270, 292.5, 315, 337.5, 360, -45, -22.5, 405, 22.4, 22.6, 45.5, 90.5, 135.5, 180.5, 225.5, 270.5, 315.5];
const yawOf = () => (rnd() < 0.5 ? pick(YAWS) : rnd() * 720 - 180);

/** A place in pixel (x, y): the middle bands, the town's border ring, or anywhere. */
function placeIn(x, y, cell) {
  const o = mapPixelWorldOrigin(x, y);
  const band = () => MID_LO + rnd() * (MID_HI - MID_LO);
  const r = rnd();
  let lx, lz;
  const bits = [128, 64, 32, 16, 8, 4, 2, 1].filter((b) => ((cell?.roads ?? 0) | (cell?.tracks ?? 0)) & b);
  if (bits.length && r < 0.3) {
    // on one of the pixel's own edges, between its middle and the edge it leaves through
    const b = pick(bits), t = rnd() * MP_WORLD_UNITS / 2, d = (rnd() - 0.5) * 600, h = MP_WORLD_UNITS / 2;
    const [ux, uz] = { 128: [0, 1], 64: [1, 1], 32: [1, 0], 16: [1, -1], 8: [0, -1], 4: [-1, -1], 2: [-1, 0], 1: [-1, 1] }[b];
    return [o.x + h + ux * t + d, o.z + h + uz * t + d];
  }
  if (r < 0.45) [lx, lz] = rnd() < 0.5 ? [band(), rnd() * MP_WORLD_UNITS] : [rnd() * MP_WORLD_UNITS, band()];
  else if (r < 0.55) {
    const t = rnd() * MP_WORLD_UNITS, d = (rnd() - 0.5) * 900;
    [lx, lz] = rnd() < 0.5 ? [t + d, t] : [t + d, MP_WORLD_UNITS - t];
  } else if (r < 0.85 && cell?.loc) {
    const { locationRect: L, locationBorderRect: B } = to.locationRectsOf(o.x, o.z, cell.loc.tileRect, cell.loc.city);
    const s = int(4), u = rnd();
    const wx = B.xMin + rnd() * (L.xMin - B.xMin), ex = L.xMax + rnd() * (B.xMax - L.xMax);
    const sz = B.zMin + rnd() * (L.zMin - B.zMin), nz = L.zMax + rnd() * (B.zMax - L.zMax);
    const ax = B.xMin + u * (B.xMax - B.xMin), az = B.zMin + u * (B.zMax - B.zMin);
    return [[wx, az], [ex, az], [ax, sz], [ax, nz]][s];
  } else [lx, lz] = [rnd() * MP_WORLD_UNITS, rnd() * MP_WORLD_UNITS];
  return [o.x + lx, o.z + lz];
}

const OPS = ['enter', 'enter', 'follow', 'follow', 'follow', 'next', 'next', 'ring', 'ring', 'arrive', 'arrive', 'updateJ', 'disableJ', 'begin', 'rects', 'steer'];
const CENTRES = () => (rnd() < 0.5 ? [int(1000), int(500)] : rnd() < 0.5 ? [int(1300), 400 + int(220)] : pick([[999, 499], [1000, 500], [999, 500], [1000, 499]]));

const flags = () => rnd() < 0.5;
for (let c = 0; c < 240; c++) {
  const settings = {
    roadsJunctionMap: flags(),
    toggleMapOffPaths: flags(),
    persistentJunctionMap: flags(),
    locationPause: int(3),
    recklessTravelMultiplier: pick([1, 2.5, 4, 7.25]),
    cautiousTravelMultiplier: pick([0.5, 1, 1.5, 3]),
  };
  const [cx, cy] = CENTRES();
  const cells = [];
  table = new Map();
  for (let dy = -1; dy <= 1; dy++)
    for (let dx = -1; dx <= 1; dx++) {
      const x = cx + dx, y = cy + dy;
      const roads = pathByte() & (rnd() < 0.5 ? 255 : int(256));
      const tracks = pathByte();
      const loc = rnd() < 0.35
        ? { tileRect: { x: 20 + int(30), y: 20 + int(30), width: 20 + int(50), height: 20 + int(50) }, city: flags(), custom: rnd() < 0.2 }
        : null;
      const cell = { x, y, roads, tracks, loc };
      cells.push(cell);
      table.set(key(x, y), cell);
      if (onTable(x, y)) {
        net.roads[x + y * MAP_W] = roads;
        net.tracks[x + y * MAP_W] = tracks;
      }
    }
  const noNet = rnd() < 0.05;
  const hasJunctionMap = rnd() < 0.85;
  const destinationName = rnd() < 0.3 ? 'Daggerfall' : null;

  let events = [];
  let host = null;
  const ui = {
    isShowing: false,
    setDestinationName: (n) => events.push(['name', n]),
    closeWindow: () => events.push(['close']),
    setRate() {},
  };
  const t = to.createTravelOptions({
    settings,
    ui,
    say: (s) => events.push(['say', s]),
    roads: () => (noNet ? null : net),
    mapPixel: () => ({ x: host.px, y: host.py }),
    worldPos: () => ({ x: host.x, z: host.z }),
    yaw: () => host.yaw,
    locationTileRect: (mp) => {
      const l = table.get(key(mp.x, mp.y))?.loc;
      return l ? { tileRect: l.tileRect, locationType: l.city ? 0 : 2, hasCustomPosition: l.custom } : null;
    },
    hasCurrentLocation: () => host.inLoc,
    localizedCurrentLocationName: () => host.name,
    junctionMap: hasJunctionMap ? { draw: (mp, dir) => events.push(['draw', mp.x, mp.y, dir]) } : undefined,
    pushWindow: () => events.push(['init']),
    setMouseLookEnabled: () => events.push(['interrupt', null]),
    setFacing: (yaw, pitch) => { events[events.length - 1] = ['interrupt', yaw, pitch]; },
  });
  const st = t.state;
  st.destinationName = destinationName;

  const ops = [];
  const steps = [];
  const n = 3 + int(5);
  for (let i = 0; i < n; i++) {
    const ap = st.autopilot;
    const [px, py] = ap && rnd() < 0.5 ? [ap.destinationMapPixel.x, ap.destinationMapPixel.y] : (() => { const k = pick(cells); return rnd() < 0.6 ? [cx, cy] : [k.x, k.y]; })();
    const [x, z] = placeIn(px, py, table.get(key(px, py)));
    const here = table.get(key(px, py));
    const bits = [128, 64, 32, 16, 8, 4, 2, 1].filter((b) => ((here?.roads ?? 0) | (here?.tracks ?? 0)) & b);
    const ANG = { 128: 0, 64: 45, 32: 90, 16: 135, 8: 180, 4: 225, 2: 270, 1: 315 };
    const yaw = here?.loc && rnd() < 0.3 ? pick([45, 90, 135, 180, 225, 270, 315]) + rnd() * 0.99
      : bits.length && rnd() < 0.5 ?ANG[pick(bits)] + (rnd() < 0.5 ? 180 : 0) + (rnd() - 0.5) * 40 : yawOf();
    host = { x, z, px, py, yaw, inLoc: rnd() < 0.3, name: pick(['Daggerfall', 'Wayrest', 'Sentinel']) };
    const op = { op: i === 0 && rnd() < 0.5 ? 'rects' : pick(OPS), host };
    if (op.op === 'disableJ') op.force = flags();
    if (op.op === 'begin') { const k = pick(cells); op.target = [k.x, k.y]; }
    if (op.op === 'steer') op.yaw = yawOf();
    events = [];
    switch (op.op) {
      case 'follow': t.followPath(); break;
      case 'enter': t.setLocationRects({ x: px, y: py }); t.followPath(); break;
      case 'next': t.selectNextPath(); break;
      case 'ring': t.circumnavigateLocation(); break;
      case 'arrive': st.autopilot?.onArrival?.(); break;
      case 'updateJ': t.updateJunctionMap({ x: px, y: py }); break;
      case 'disableJ': t.disableJunctionMap(op.force); break;
      case 'begin': t.beginPathTravel({ x: op.target[0], y: op.target[1] }); break;
      case 'rects': t.setLocationRects({ x: px, y: py }); break;
      case 'steer': if (st.autopilot) { st.steeredBy = st.autopilot; st.autopilot.yaw = op.yaw; } break;
    }
    ops.push(op);
    const a = st.autopilot;
    steps.push({
      road: st.road,
      destinationName: st.destinationName,
      destinationCautious: st.destinationCautious,
      lastCrossed: st.lastCrossed,
      walk: st.walk,
      junctionMapOn: st.junctionMapOn,
      lastPlayerFacing: st.lastPlayerFacing,
      circ: st.circumnavigatePathsDataPt,
      detached: st.enterRectDetached,
      steered: !!a && st.steeredBy === a,
      loc: st.locationRect,
      border: st.locationBorderRect,
      corners: st.corners,
      ap: a ? { px: [a.destinationMapPixel.x, a.destinationMapPixel.y], rect: a.destinationWorldRect, speed: a.speedMultiplier, yaw: a.yaw, arrival: a.onArrival === t.selectNextPath ? 'next' : 'ring' } : null,
      events,
    });
  }
  add('follow', [settings, cells, noNet, hasJunctionMap, destinationName, ops], steps);
  for (const k of cells) if (onTable(k.x, k.y)) { net.roads[k.x + k.y * MAP_W] = 0; net.tracks[k.x + k.y * MAP_W] = 0; }
}

console.log(`travel/follow.json: ${write('follow.json')} cases`);
