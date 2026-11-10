// The harbour quarter's plan (world/harbourQuarter.js): its round plaza before the yard's gate, its lanes out from the
// rim, its buildings facing the plaza or a lane on free shore ground, a path from every door, the gate and a place near
// it to the plaza or a lane, its lamps, well and boats, and the way to the town kept clear.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { planHarbour, HARBOUR, YARD_QUARTER, LIGHT_QUARTER } from '../../src/world/harbourQuarter.js';
import { shoreGrid, shorePortSites, rectGap, PORT_SHORE } from '../../src/world/portShore.js';
import { siteToLocation } from '../../src/world/portSites.js';

const SEA = 34;
/** A coast running east-west: the sea south of z = -40, a beach rising 6 cm a metre north of it; the town's blocks north. */
const beach = (over = {}) => ({
  height: (x, z) => SEA + 0.06 * (z + 40),
  wet: () => false,
  sea: SEA,
  closed: () => false,
  town: [0, 0, 100, 100],
  bounds: [-180, -180, 280, 280],
  ...over,
});
const FOOT = {
  market: { hx: 4.5, hz: 3 },
  tavern: { hx: 5.5, hz: 4.5 },
  warehouse: { hx: 6, hz: 4.5 },
  chandlery: { hx: 3.8, hz: 3.2 },
  netshed: { hx: 2.6, hz: 2.2 },
  smokehouse: { hx: 2.2, hz: 2.2 },
  cottage: { hx: 3.2, hz: 2.7 },
  boat: { hx: 1.2, hz: 2.8 },
};
const footOf = (kind) => FOOT[kind.replace(/\d+$/, '')];
const FRONTS = [
  [0, 1],
  [1, 0],
  [0, -1],
  [-1, 0],
];
/** The yard moved to the beach, and its quarter laid round it. */
function lay(land = beach(), kinds = YARD_QUARTER) {
  const grid = shoreGrid(land);
  const [yard] = shorePortSites([{ kind: 'shipyard', key: 'y', turn: 1, yaw: 90, x: 50, z: 60 }], land, false, grid);
  const plan = planHarbour({ grid, anchor: { ...yard, rect: yard.shore.rect }, others: [], town: land.town, gate: [1.2, 8], footOf, kinds });
  return { grid, yard, plan, land };
}
const wetAt = (land, x, z) => land.height(x, z) < SEA || land.wet(x, z);
const segDist = (p, a, b) => {
  const ex = b[0] - a[0], ez = b[1] - a[1], l = ex * ex + ez * ez, t = l ? Math.max(0, Math.min(1, ((p[0] - a[0]) * ex + (p[1] - a[1]) * ez) / l)) : 0;
  return Math.hypot(p[0] - a[0] - t * ex, p[1] - a[1] - t * ez);
};
/** How far a point stands from the plaza's rim (inside: none) and its lanes - none where it is on one. */
const offWays = (plan, p) => Math.min(Math.max(0, Math.hypot(p[0] - plan.plaza.at[0], p[1] - plan.plaza.at[1]) - plan.plaza.r), ...plan.lanes.map(([a, b, c, d]) => segDist(p, [a, b], [c, d])));
const rectOff = (rect, p) => Math.hypot(Math.max(rect[0] - p[0], 0, p[0] - rect[2]), Math.max(rect[1] - p[1], 0, p[1] - rect[3]));
/** The beach's yard's quarter planned on other ground: `land`'s grid, its town and the places already standing. */
function layOn(land, others = []) {
  const { yard } = lay();
  return planHarbour({ grid: shoreGrid(land), anchor: { ...yard, rect: yard.shore.rect }, others, town: land.town, gate: [1.2, 8], footOf, kinds: YARD_QUARTER });
}

test('THE QUARTER ROUND THE YARD: a round plaza before its gate on dry ground, its lanes out from the rim; and round them each building of the quarter on free shore ground, facing the plaza or a lane, apart from the yard, the plaza, the lanes and each other, never more than HARBOUR.rise over the land, within HARBOUR.reach (mutants: the ring unread, the facing unread, the rise unread, the plaza on wet ground, the lanes unwalked)', () => {
  const { yard, plan, land } = lay();
  assert.ok(plan && plan.plaza && plan.plaza.r === HARBOUR.plaza.r, 'a plaza');
  const [cx, cz] = plan.plaza.at, r = plan.plaza.r;
  assert.ok(rectOff(yard.shore.rect, [cx, cz]) >= r + 0.5, 'off the yard');
  for (let x = cx - r; x <= cx + r; x += 1) for (let z = cz - r; z <= cz + r; z += 1) if (Math.hypot(x - cx, z - cz) <= r) assert.ok(!wetAt(land, x, z), 'the plaza dry');
  assert.ok(plan.lanes.length >= 2, `${plan.lanes.length} lanes`);
  for (const [a, b, c, d] of plan.lanes) {
    assert.ok(Math.abs(Math.hypot(a - cx, b - cz) - r) < 1e-9, 'a lane leaves from the rim');
    const len = Math.hypot(c - a, d - b);
    assert.ok(len >= HARBOUR.lane.least - 1e-9 && len <= HARBOUR.lane.long + 1e-9, `a lane of ${len.toFixed(1)} m`);
    for (let k = 0; k <= len; k += 1) assert.ok(!wetAt(land, a + ((c - a) * k) / len, b + ((d - b) * k) / len), 'a lane on dry ground');
  }
  assert.equal(plan.buildings.length, YARD_QUARTER.length, 'every building of the quarter found its ground');
  const rects = [yard.shore.rect];
  for (const b of plan.buildings) {
    for (const other of rects) assert.ok(rectGap(b.rect, other) >= HARBOUR.ring - 1e-9, `${b.kind} apart`);
    rects.push(b.rect);
    assert.ok(rectOff(b.rect, [cx, cz]) - r >= HARBOUR.lane.half + 0.6 - 1e-9, `${b.kind} off the plaza`);
    for (const [a, bz, c, d] of plan.lanes) for (let k = 0; k <= 20; k++) assert.ok(rectOff(b.rect, [a + ((c - a) * k) / 20, bz + ((d - bz) * k) / 20]) >= HARBOUR.lane.half + 0.6 - 0.05, `${b.kind} off a lane`);
    for (let x = b.rect[0]; x <= b.rect[2]; x += 1) for (let z = b.rect[1]; z <= b.rect[3]; z += 1) assert.ok(!wetAt(land, x, z), `${b.kind} on dry ground`);
    assert.ok(b.level - b.low <= HARBOUR.rise, `${b.kind}'s rise`);
    // its front to the plaza or a lane: its door nearer it than its back is
    const door = siteToLocation(b, 0, footOf(b.kind).hz + 0.6), back = siteToLocation(b, 0, -footOf(b.kind).hz - 0.6);
    assert.ok(offWays(plan, door) < offWays(plan, back), `${b.kind} faces the plaza or a lane`);
    const front = siteToLocation(b, 0, footOf(b.kind).hz);
    assert.ok(Math.hypot(front[0] - plan.focus[0], front[1] - plan.focus[1]) <= HARBOUR.reach, `${b.kind} within reach`);
  }
  // the market and the tavern by the plaza, the cottages farther out
  const far = (kind) => Math.min(...plan.buildings.filter((b) => b.kind === kind).map((b) => Math.hypot(b.x - plan.focus[0], b.z - plan.focus[1])));
  assert.ok(far('market') < far('cottage2') && far('tavern') < far('cottage2'), 'the plaza\'s trade by it');
  assert.deepEqual(lay().plan, plan, 'the same quarter every time');
  // a steep bank behind a narrow beach: what cannot stand within the rise is left out, never stood tall
  const bank = layOn(beach({ height: (x, z) => SEA + 0.06 * (z + 40) + (z > -33 ? 0.6 * (z + 33) : 0) }));
  assert.ok(bank.buildings.length > 0 && bank.buildings.length < YARD_QUARTER.length, `${bank.buildings.length} on the beach`);
  for (const b of bank.buildings) assert.ok(b.level - b.low <= HARBOUR.rise, `${b.kind}'s rise on the bank: ${b.level - b.low}`);
});

test('THE QUARTER KEEPS OFF WHAT IS HELD: a road through it, the way to the town kept clear, the town\'s own ground (mutants: closed unread, the way unread)', () => {
  const road = beach({ closed: (x) => x > 70 && x < 76 });
  const { plan } = lay(road);
  for (const b of plan.buildings) assert.ok(b.rect[2] <= 70 || b.rect[0] >= 76, `${b.kind} off the road: ${b.rect}`);
  // the way from the plaza to the town: no building within HARBOUR.way of it
  const { plan: open } = lay();
  const [ax, az] = open.focus,
    [bx, bz] = open.toTown;
  for (const b of open.buildings)
    for (let k = 0; k <= 40; k++) {
      const x = ax + ((bx - ax) * k) / 40,
        z = az + ((bz - az) * k) / 40;
      const dx = Math.max(b.rect[0] - x, 0, x - b.rect[2]),
        dz = Math.max(b.rect[1] - z, 0, z - b.rect[3]);
      assert.ok(Math.hypot(dx, dz) >= HARBOUR.way - 1e-6, `${b.kind} off the way to the town`);
    }
  // only a lane of ground free between the plaza and a town farther off: the houses beside the way, none across it
  const lane = beach({ closed: (x) => Math.abs(x - open.focus[0]) > 14, town: [0, 30, 100, 130] });
  const laned = layOn(lane);
  assert.ok(laned.buildings.length > 0, 'houses along the lane');
  for (const b of laned.buildings) assert.ok(b.rect[2] <= laned.toTown[0] - HARBOUR.way + 1e-9 || b.rect[0] >= laned.toTown[0] + HARBOUR.way - 1e-9 || b.rect[3] <= laned.focus[1], `${b.kind} across the way: ${b.rect}`);
  // all held: no ground, no quarter
  const grid = shoreGrid(beach());
  const held = shoreGrid(beach({ closed: () => true }));
  const [yard] = shorePortSites([{ kind: 'shipyard', key: 'y', turn: 1, yaw: 90, x: 50, z: 60 }], beach(), false, grid);
  assert.equal(planHarbour({ grid: held, anchor: { ...yard, rect: yard.shore.rect }, others: [], town: [0, 0, 100, 100], gate: [1.2, 8], footOf, kinds: YARD_QUARTER }), null);
});

test('ITS LAMPS, WELL, BOATS AND PATHS: lamps round the plaza\'s rim on dry ground off every building and out of the town lane\'s mouth, its well at its heart, boats drawn up a few metres from the water, apart, their bows to it, and a path from each door, the yard\'s gate and a light near it to the plaza or a lane - dry, through no house (mutants: the boats in the water, the boats far from it, the paths through a house, a door unlinked, the gate unlinked, the light unlinked, the paths over water, the well off the heart)', () => {
  const { yard, plan, land } = lay();
  const [cx, cz] = plan.plaza.at, r = plan.plaza.r;
  assert.ok(plan.lamps.length >= 4);
  assert.ok(plan.lamps.filter(([x, z]) => Math.abs(Math.hypot(x - cx, z - cz) - (r - 0.8)) < 1e-9).length >= 3, 'lamps round the rim');
  // none in the mouth of the way to the town, where its lane leaves the rim
  const townLen = Math.hypot(plan.toTown[0] - cx, plan.toTown[1] - cz), mouth = [cx + ((plan.toTown[0] - cx) / townLen) * r, cz + ((plan.toTown[1] - cz) / townLen) * r];
  for (const [x, z] of plan.lamps) assert.ok(Math.hypot(x - mouth[0], z - mouth[1]) >= 2, `a lamp in the town lane's mouth (${x.toFixed(1)}, ${z.toFixed(1)})`);
  for (const [x, z] of plan.lamps) {
    assert.ok(!wetAt(land, x, z));
    for (const b of plan.buildings) assert.ok(x < b.rect[0] - 0.4 || x > b.rect[2] + 0.4 || z < b.rect[1] - 0.4 || z > b.rect[3] + 0.4, 'a lamp off each building');
  }
  assert.deepEqual(plan.well, [cx, cz], 'the well at the plaza\'s heart');
  assert.ok(plan.boats.length >= 2);
  for (const boat of plan.boats) {
    assert.ok(!wetAt(land, boat.x, boat.z), 'drawn up on dry ground');
    for (const [x, z] of [[boat.rect[0], boat.rect[1]], [boat.rect[2], boat.rect[3]]]) assert.ok(!wetAt(land, x, z), 'the whole boat out of the water');
    const [fx, fz] = FRONTS[boat.turn];
    assert.ok(land.height(boat.x + fx * 3, boat.z + fz * 3) < land.height(boat.x, boat.z), 'its bow down to the water');
    assert.ok(wetAt(land, boat.x + fx * 6.5, boat.z + fz * 6.5), 'a few metres from it');
    for (const other of plan.boats) if (other !== boat) assert.ok(Math.hypot(other.x - boat.x, other.z - boat.z) >= 6);
  }
  // the shore held but for the wash: no boat stands in the sea for want of room
  const wash = layOn(beach(), [[-180, -35.5, 280, -34]]);
  for (const boat of wash.boats) assert.ok(!wetAt(land, boat.rect[0], boat.rect[1]) && !wetAt(land, boat.rect[2], boat.rect[3]), `a boat in the sea: ${boat.rect}`);
  // every door's path ends on the plaza's rim or a lane, and so do the gate's and a light's near it
  const meets = ([, , ex, ez]) => offWays(plan, [ex, ez]) < 1e-6;
  for (const b of plan.buildings) {
    const door = siteToLocation(b, 0, footOf(b.kind).hz + 0.6);
    assert.ok(offWays(plan, door) < 1e-6 || plan.paths.some((path) => Math.hypot(path[0] - door[0], path[1] - door[1]) < 1e-6 && meets(path)), `${b.kind}'s door a path to the plaza or a lane`);
  }
  const gate = siteToLocation(yard, 1.2, 8);
  assert.ok(plan.paths.some((path) => Math.hypot(path[0] - gate[0], path[1] - gate[1]) < 1e-6 && meets(path)), 'the yard\'s gate a path to the plaza');
  const light = [plan.lanes[0][2], plan.lanes[0][3] + 12], { yard: same } = lay();
  const linked = planHarbour({ grid: shoreGrid(land), anchor: { ...same, rect: same.shore.rect }, others: [], links: [light, [cx + HARBOUR.link + 20, cz + 5]], town: land.town, gate: [1.2, 8], footOf, kinds: YARD_QUARTER });
  assert.deepEqual(linked.linked, [true, false], 'a light within reach linked, one past it not');
  assert.ok(linked.paths.some((path) => Math.hypot(path[0] - light[0], path[1] - light[1]) < 1e-6 && offWays(linked, [path[2], path[3]]) < 1e-6), 'the light\'s path to the plaza or a lane');
  for (const [ax, az, bx, bz] of plan.paths) for (let k = 0; k <= 10; k++) assert.ok(!wetAt(land, ax + ((bx - ax) * k) / 10, az + ((bz - az) * k) / 10), 'a path on dry ground');
  assert.equal(planHarbour({ grid: shoreGrid(land), anchor: { ...same, rect: same.shore.rect }, others: [], links: [[cx, cz - 70]], town: land.town, gate: [1.2, 8], footOf, kinds: YARD_QUARTER }).linked[0], false, 'no path across the water');
  for (const [ax, az, bx, bz] of plan.paths)
    for (const b of plan.buildings)
      for (let k = 1; k < 10; k++) {
        const x = ax + ((bx - ax) * k) / 10,
          z = az + ((bz - az) * k) / 10;
        assert.ok(!(x > b.rect[0] && x < b.rect[2] && z > b.rect[1] && z < b.rect[3]), `a path through ${b.kind}`);
      }
  assert.ok(PORT_SHORE.cell > 0);
});

test('THE PLAZA AND ITS PATHS ON HARDER GROUND: a pond where the plaza would first stand moves it to dry ground, and one too wide for it anywhere takes a less plaza, nothing on the yard\'s stair; a stream between it and a light leaves the light unlinked; on a tilted beach a road runs through, no path crosses a house (mutants: the plaza on wet ground, the paths over water, the paths through a house)', () => {
  const { plan: open } = lay();
  const [px, pz] = open.plaza.at;
  const pond = beach({ wet: (x, z) => Math.hypot(x - px, z - pz) < 3 });
  const moved = layOn(pond);
  assert.ok(moved.plaza, 'a plaza still');
  for (let x = -moved.plaza.r; x <= moved.plaza.r; x += 0.5) for (let z = -moved.plaza.r; z <= moved.plaza.r; z += 0.5)
    if (Math.hypot(x, z) <= moved.plaza.r) assert.ok(!wetAt(pond, moved.plaza.at[0] + x, moved.plaza.at[1] + z), 'the plaza off the pond');
  // a stream across the beach east of the plaza, a light past it
  const streamX = px + open.plaza.r + 12, stream = beach({ wet: (x) => Math.abs(x - streamX) < 1.5 });
  const { yard } = lay();
  const light = [streamX + 6, pz];
  const across = planHarbour({ grid: shoreGrid(stream), anchor: { ...yard, rect: yard.shore.rect }, others: [], links: [light], town: stream.town, gate: [1.2, 8], footOf, kinds: YARD_QUARTER });
  assert.deepEqual(across.linked, [false], 'no path across the stream');
  for (const [ax, az, bx, bz] of across.paths) for (let k = 0; k <= 20; k++) assert.ok(!wetAt(stream, ax + ((bx - ax) * k) / 20, az + ((bz - az) * k) / 20), 'no path through the stream');
  // a pond too wide for the plaza at any of its spots: a less plaza, and the quarter still laid round it
  const wide = beach({ wet: (x, z) => Math.hypot(x - px, z - pz) < 6 });
  const less = layOn(wide);
  assert.ok(less.plaza && less.plaza.r < HARBOUR.plaza.r && HARBOUR.plaza.less.includes(less.plaza.r), `a less plaza (${less.plaza?.r})`);
  for (let x = -less.plaza.r; x <= less.plaza.r; x += 0.5) for (let z = -less.plaza.r; z <= less.plaza.r; z += 0.5)
    if (Math.hypot(x, z) <= less.plaza.r) assert.ok(!wetAt(wide, less.plaza.at[0] + x, less.plaza.at[1] + z), 'the less plaza off the pond');
  assert.ok(less.buildings.length >= 8, `the quarter laid round it (${less.buildings.length})`);
  // nothing on the yard's stair and the ground before its gate, wherever the plaza went
  const { yard: stairYard } = lay(), stair = [siteToLocation(stairYard, -0.3, 0), siteToLocation(stairYard, 2.7, 8 + HARBOUR.doorYard)];
  const strip = [Math.min(stair[0][0], stair[1][0]), Math.min(stair[0][1], stair[1][1]), Math.max(stair[0][0], stair[1][0]), Math.max(stair[0][1], stair[1][1])];
  for (const plan of [moved, less]) for (const b of plan.buildings) assert.ok(rectGap(b.rect, strip) > 0, `${b.kind} on the yard's stair`);
  // a long stair, the gate 12 m past the yard's front: room before it for the market, and none stands on it
  const longStair = planHarbour({ grid: shoreGrid(beach()), anchor: { ...stairYard, rect: stairYard.shore.rect }, others: [], town: beach().town, gate: [1.2, 20], footOf, kinds: YARD_QUARTER });
  const run = [siteToLocation(stairYard, -0.3, 8), siteToLocation(stairYard, 2.7, 20 + HARBOUR.doorYard)];
  const flight = [Math.min(run[0][0], run[1][0]), Math.min(run[0][1], run[1][1]), Math.max(run[0][0], run[1][0]), Math.max(run[0][1], run[1][1])];
  assert.ok(longStair.buildings.length >= 2);
  for (const b of longStair.buildings) assert.ok(rectGap(b.rect, flight) > 0, `${b.kind} on the long stair`);
  // tilted, a road through it, its town nearer
  const tilt = 0.17911681663244963, bump = 0.01197059327736497, roadX = 60.75920213479549, townZ = 14.891768619418144;
  const tilted = beach({ height: (x, z) => SEA + 0.06 * (z + 40 + tilt * x) + bump * Math.max(0, z), closed: (x) => x > roadX && x < roadX + 5, town: [0, townZ, 100, townZ + 100] });
  const { plan: crowd } = lay(tilted);
  for (const [ax, az, bx, bz] of crowd.paths)
    for (const b of crowd.buildings)
      for (let k = 1; k < 10; k++) {
        const x = ax + ((bx - ax) * k) / 10, z = az + ((bz - az) * k) / 10;
        assert.ok(!(x > b.rect[0] && x < b.rect[2] && z > b.rect[1] && z < b.rect[3]), `a path through ${b.kind}`);
      }
});

test('A LONE LIGHT\'S HAMLET: a light standing apart takes the smaller list - its net shed, smokehouse and cottages (mutants: the list unread)', () => {
  const land = beach();
  const grid = shoreGrid(land);
  const [light] = shorePortSites([{ kind: 'lighthouse', key: 'l', turn: 0, yaw: 0, x: 20, z: 80 }], land, false, grid);
  const plan = planHarbour({ grid, anchor: { ...light, rect: light.shore.rect }, others: [], town: land.town, gate: [0, 6.5], footOf, kinds: LIGHT_QUARTER });
  assert.deepEqual(plan.buildings.map((b) => b.kind), LIGHT_QUARTER.map(([kind]) => kind));
});
