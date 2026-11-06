// The harbour quarter's plan (world/harbourQuarter.js): its square before the yard's gate, its buildings round the
// square facing it on free shore ground, its lamps, well, boats and paths, and the way to the town kept clear.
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
/** The beach's yard's quarter planned on other ground: `land`'s grid, its town and the places already standing. */
function layOn(land, others = []) {
  const { yard } = lay();
  return planHarbour({ grid: shoreGrid(land), anchor: { ...yard, rect: yard.shore.rect }, others, town: land.town, gate: [1.2, 8], footOf, kinds: YARD_QUARTER });
}

test('THE QUARTER ROUND THE YARD: a square before its gate on dry ground, and round it each building of the quarter on free shore ground, facing the square, apart from the yard, the square and each other by HARBOUR.ring, never more than HARBOUR.rise over the land, within HARBOUR.reach (mutants: the ring unread, the facing unread, the rise unread)', () => {
  const { yard, plan, land } = lay();
  assert.ok(plan && plan.square, 'a square');
  const sq = plan.square;
  assert.ok(rectGap(sq, yard.shore.rect) >= 0.5, 'off the yard');
  for (let x = sq[0]; x <= sq[2]; x += 1) for (let z = sq[1]; z <= sq[3]; z += 1) assert.ok(!wetAt(land, x, z), 'the square dry');
  assert.equal(plan.buildings.length, YARD_QUARTER.length, 'every building of the quarter found its ground');
  const rects = [yard.shore.rect, sq];
  for (const b of plan.buildings) {
    for (const other of rects) assert.ok(rectGap(b.rect, other) >= HARBOUR.ring - 1e-9, `${b.kind} apart`);
    rects.push(b.rect);
    for (let x = b.rect[0]; x <= b.rect[2]; x += 1) for (let z = b.rect[1]; z <= b.rect[3]; z += 1) assert.ok(!wetAt(land, x, z), `${b.kind} on dry ground`);
    assert.ok(b.level - b.low <= HARBOUR.rise, `${b.kind}'s rise`);
    const [fx, fz] = FRONTS[b.turn];
    assert.ok(fx * (plan.focus[0] - b.x) + fz * (plan.focus[1] - b.z) > 0, `${b.kind} faces the square`);
    const front = siteToLocation(b, 0, footOf(b.kind).hz);
    assert.ok(Math.hypot(front[0] - plan.focus[0], front[1] - plan.focus[1]) <= HARBOUR.reach, `${b.kind} within reach`);
  }
  // the market and the tavern by the square, the cottages farther out
  const far = (kind) => Math.min(...plan.buildings.filter((b) => b.kind === kind).map((b) => Math.hypot(b.x - plan.focus[0], b.z - plan.focus[1])));
  assert.ok(far('market') < far('cottage2') && far('tavern') < far('cottage2'), 'the square\'s trade by it');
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
  // the way from the square to the town: no building within HARBOUR.way of it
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
  // only a lane of ground free between the square and a town farther off: the houses beside the way, none across it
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

test('ITS LAMPS, WELL, BOATS AND PATHS: lamps at the square\'s corners on dry ground off every building, a well on the square, boats drawn up a few metres from the water, apart, their bows to it, and a path from each door that reaches the square (mutants: the boats in the water, the boats far from it, the paths through a house)', () => {
  const { plan, land } = lay();
  assert.ok(plan.lamps.length >= 4);
  for (const [x, z] of plan.lamps) {
    assert.ok(!wetAt(land, x, z));
    for (const b of plan.buildings) assert.ok(x < b.rect[0] - 0.4 || x > b.rect[2] + 0.4 || z < b.rect[1] - 0.4 || z > b.rect[3] + 0.4, 'a lamp off each building');
  }
  const sq = plan.square;
  assert.ok(plan.well[0] > sq[0] && plan.well[0] < sq[2] && plan.well[1] > sq[1] && plan.well[1] < sq[3], 'the well on the square');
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
  assert.ok(plan.paths.length >= 3);
  for (const [, , ex, ez] of plan.paths) assert.ok(ex >= sq[0] - 1e-9 && ex <= sq[2] + 1e-9 && ez >= sq[1] - 1e-9 && ez <= sq[3] + 1e-9, 'each path ends on the square');
  for (const [ax, az, bx, bz] of plan.paths)
    for (const b of plan.buildings)
      for (let k = 1; k < 10; k++) {
        const x = ax + ((bx - ax) * k) / 10,
          z = az + ((bz - az) * k) / 10;
        assert.ok(!(x > b.rect[0] && x < b.rect[2] && z > b.rect[1] && z < b.rect[3]), `a path through ${b.kind}`);
      }
  assert.ok(PORT_SHORE.cell > 0);
});

test('A LONE LIGHT\'S HAMLET: a light standing apart takes the smaller list - its net shed, smokehouse and cottages (mutants: the list unread)', () => {
  const land = beach();
  const grid = shoreGrid(land);
  const [light] = shorePortSites([{ kind: 'lighthouse', key: 'l', turn: 0, yaw: 0, x: 20, z: 80 }], land, false, grid);
  const plan = planHarbour({ grid, anchor: { ...light, rect: light.shore.rect }, others: [], town: land.town, gate: [0, 6.5], footOf, kinds: LIGHT_QUARTER });
  assert.deepEqual(plan.buildings.map((b) => b.kind), LIGHT_QUARTER.map(([kind]) => kind));
});
