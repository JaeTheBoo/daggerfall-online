// The captains as the JS sails them (crates/dfo-sea, `captain`): `navalAI.js` stepCaptain over seeded scenarios -
// several ships and players' boats, winds, land, night and gunfire - stepped many frames. Each frame's answer
// ({ volleys, barrels, grapple, runOuts }) is kept whenever it says anything, and each ship's state every few frames;
// the Rust test must sail the same scenarios to the same numbers. Numbers JSON cannot hold are strings (`enc`).
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'sea-captain');
const src = (p) => new URL(`../../src/${p}`, import.meta.url).href;

const ai = await import(src('systems/naval/navalAI.js'));
const ships = await import(src('systems/naval/navalShips.js'));
const ether = await import(src('systems/naval/etherShips.js'));
const { mulberry32 } = await import(src('combat/blood/bloodArt.js'));

const enc = (x) => {
  if (typeof x !== 'number') return x;
  if (Number.isNaN(x)) return 'NaN';
  if (x === Infinity) return 'Inf';
  if (x === -Infinity) return '-Inf';
  if (Object.is(x, -0)) return '-0';
  return x;
};
const encAll = (v) =>
  Array.isArray(v)
    ? v.map(encAll)
    : v && typeof v === 'object'
      ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, encAll(x)]))
      : enc(v);

// ── the tables the port hard-codes ──────────────────────────────────────────────────────────────────────────────────
const tables = {
  classes: ships.SHIP_CLASSES.map((c) => ({
    id: c.id,
    faction: c.faction,
    hull: c.hull,
    hullHp: c.hullHp,
    crew: c.crew,
    speed: c.speed,
    turn: c.turn,
    skill: c.skill,
    range: c.range,
    flagship: c.flagship,
    tactic: c.tactic,
    reloadK: ether.legendOfClass(c.id)?.trait === 'gunnery' ? ether.LEGEND_RELOAD_K : 1,
    power: ai.classPower(c),
  })),
  hulls: [0, 1, 2, 3, 4].map((h) => {
    const b = ships.hullBuild(h);
    return {
      hullHp: b.hullHp,
      top: b.top,
      rig: b.rig.length ? ai.rigBand(b) : null,
      rangeOfHull: ai.rangeOfHull(h),
      turnOfHull: ai.turnOfHull(h),
    };
  }),
  layMin: [],
  strike: [],
  tempers: [],
};
for (let h = 0; h < 5; h++)
  for (const side of ['starboard', 'port', 'bow', 'stern'])
    for (let t = 0; t < 5; t++) tables.layMin.push([h, side, t, ai.layMin(h, side, t)]);
const powers = tables.classes.map((c) => c.power);
for (let i = 0; i < powers.length; i++)
  for (let j = 0; j < powers.length; j += 3)
    tables.strike.push([i, j, ai.strikeTime(powers[i], powers[j]), ai.odds(powers[i], powers[j])]);
for (let seed = 0; seed < 40; seed++) {
  const c = ships.SHIP_CLASSES[seed % ships.SHIP_CLASSES.length];
  tables.tempers.push([c.id, seed * 2654435761, ai.temperOf(c, seed * 2654435761)]);
}

// ── the scenarios ───────────────────────────────────────────────────────────────────────────────────────────────────
/** The land: a round island and a coast north of `coast` (no land at all where both are absent). */
const waterOf = (land) => (x, z) => {
  if (!land) return true;
  if (land.island) {
    const [cx, cz, r] = land.island;
    if ((x - cx) * (x - cx) + (z - cz) * (z - cz) <= r * r) return false;
  }
  return !(land.coast != null && z > land.coast);
};

const SCENARIOS = [
  {
    name: 'duel',
    seed: 11,
    dt: 0.1,
    frames: 1600,
    wind: [1.2, 0, 0.9],
    land: { island: [300, 900, 120] },
    ships: [
      { id: 'n1', seed: 101, cls: 'navyCutter', pos: [0, 0, 0], yaw: 0.3 },
      { id: 'p1', seed: 102, cls: 'pirateBrig', pos: [260, 0, 380], yaw: 2.6, temper: 'bold' },
    ],
  },
  {
    name: 'galley',
    seed: 12,
    dt: 0.125,
    frames: 1400,
    wind: [0, 0, -2.4],
    ships: [
      { id: 'g1', seed: 201, cls: 'navyGalley', pos: [0, 0, 0], yaw: -1 },
      { id: 's1', seed: 202, cls: 'pirateSloop', pos: [-300, 0, 200], yaw: 1.2, temper: 'bold' },
      { id: 'l1', seed: 203, cls: 'legendRegent', pos: [500, 0, -200], yaw: 0, crown: 'Wayrest' },
    ],
  },
  {
    name: 'board',
    seed: 13,
    dt: 0.1,
    frames: 1500,
    wind: [0.8, 0, 0.3],
    land: { coast: 260 },
    ships: [{ id: 'p2', seed: 301, cls: 'pirateSloop', pos: [-200, 0, -150], yaw: 1, temper: 'bold' }],
    players: [
      { id: 'me', pos: [0, 0, 200], vel: [0, 0, 0], yaw: 0.5, hull: 1, hullShare: 0.8, crippled: true },
    ],
  },
  {
    name: 'still',
    seed: 14,
    dt: 0.2,
    frames: 900,
    wind: [-1, 0, 1],
    ships: [{ id: 'p3', seed: 401, cls: 'pirateBrig', pos: [100, 0, 100], yaw: 3, temper: 'wary' }],
    players: [
      { id: 'me', pos: [0, 0, 0], vel: [0, 0, 0], yaw: 0, hull: 1, hullShare: 0.3, power: 'n' },
      { id: 'peer', pos: [600, 0, -100], vel: [-1.5, 0, 0.5], hull: 2, hullShare: 1, peer: true, boarders: false, power: 'm' },
    ],
  },
  {
    name: 'flee',
    seed: 15,
    dt: 0.1,
    frames: 1300,
    night: true,
    wind: [0.6, 0, -1.6],
    ships: [
      { id: 'm1', seed: 501, cls: 'merchantGalleon', pos: [0, 0, 0], yaw: 0, provoked: [['me', 0]] },
      { id: 'p4', seed: 502, cls: 'pirateBrig', pos: [-180, 0, -90], yaw: 0.4, temper: 'bold' },
      { id: 'c1', seed: 503, cls: 'merchantCoaster', pos: [150, 0, 260], yaw: 2, hurt: { hull: 150, crew: 1 } },
    ],
    players: [{ id: 'me', pos: [60, 0, -120], vel: [0.5, 0, 2], yaw: 0.25, hull: 2, lit: true }],
  },
  {
    name: 'prize',
    seed: 16,
    dt: 0.1,
    frames: 1500,
    wind: [1.5, 0, 0],
    land: { island: [-150, 260, 90] },
    ships: [
      { id: 'p5', seed: 601, cls: 'pirateBrig', pos: [0, 0, 0], yaw: 0.2, temper: 'bold' },
      { id: 'w1', seed: 602, cls: 'merchantCoaster', pos: [-60, 0, 330], yaw: 1.5, hurt: { hull: 190 }, struckTo: 'p5' },
      { id: 'k1', seed: 603, cls: 'merchantCarrack', pos: [800, 0, 0], yaw: 0, hurt: { hull: 2000 } },
      { id: 'n2', seed: 604, cls: 'navyCutter', pos: [-1300, 0, 300], yaw: 1.5 },
      { id: 'q1', seed: 605, cls: 'pirateFlagship', pos: [-900, 0, -500], yaw: 0, prize: true, adrift: true },
    ],
    gunfire: [{ pos: [-200, 0, 100], at: 0, by: 'x' }],
  },
  {
    name: 'cruise',
    seed: 17,
    dt: 0.25,
    frames: 1200,
    wind: [0, 0, 1.8],
    land: { island: [0, 500, 200], coast: 1100 },
    ships: [
      { id: 'c2', seed: 701, cls: 'merchantCoaster', pos: [0, 0, 0], yaw: 0 },
      { id: 'f1', seed: 702, cls: 'fishingSkiff', pos: [80, 0, 60], yaw: 1 },
      { id: 'r1', seed: 703, cls: 'pirateGalley', pos: [-300, 0, 100], yaw: 0, course: [-300, 3000], temper: 'wary' },
      { id: 'c3', seed: 704, cls: 'fishingSmack', pos: [40, 0, 230], yaw: 0, lashed: 'c2' },
      { id: 'b1', seed: 705, cls: 'merchantGalleon', pos: [300, 0, 300], yaw: 2, boarded: true },
    ],
  },
  {
    name: 'aid',
    seed: 18,
    dt: 0.1,
    frames: 1400,
    wind: [-1.1, 0, -1.1],
    ships: [
      { id: 'n3', seed: 801, cls: 'navyCutter', pos: [0, 0, -400], yaw: 0, crown: 'Daggerfall', sight: 900 },
      { id: 'p6', seed: 802, cls: 'pirateSloop', pos: [100, 0, 150], yaw: -2, temper: 'bold' },
      { id: 'p7', seed: 803, cls: 'pirateBrig', pos: [-500, 0, 300], yaw: 1, temper: 'bold', hurt: { hull: 400 } },
    ],
    players: [
      { id: 'me', pos: [0, 0, 120], vel: [1, 0, 0.4], yaw: 1.2, hull: 2, power: 'm', notoriety: 5 },
      { id: 'bad', pos: [-200, 0, -350], vel: [0, 0, 0.8], hull: 1, notoriety: 80 },
    ],
  },
];
const STATE_EVERY = 30;
const SEA_Y = 0.5;
const notorietyOf = (crown) => (crown === 'Wayrest' ? 60 : crown === 'Daggerfall' ? 20 : 0);

function powerOf(p) {
  if (p.power === 'n') return 4;
  if (p.power === 'm') return ai.fightingPower({ hull: p.hull, hullHp: ships.hullBuild(p.hull).hullHp, hullShare: p.hullShare ?? 1, player: true });
  return undefined;
}

function solutionWord(s) {
  return {
    side: s.side,
    gun: s.gun,
    shot: s.shot,
    elevation: s.elevation,
    range: s.range,
    maxRange: s.maxRange,
    dir: s.dir,
    land: s.landings[s.landings.length >> 1]?.point ?? null,
  };
}

/** A ship's state, as one row: her pose and way, her helm, her mind, her guns. */
function stateWord(s) {
  const snap = s.guns.snapshot();
  return [
    ...s.pos,
    s.yaw,
    s.speed,
    s.sails,
    s.heel,
    s.yawRate,
    s.heelVel,
    s.sweeps,
    s.aground,
    s.clock,
    s.mode,
    s.target,
    s.berthSide,
    s.waypoint,
    s.wantRate,
    s.avoid.swing,
    s.avoid.heading,
    s.avoid.dir,
    s.present ? s.present.side : null,
    s.tack ? s.tack.side : null,
    [snap.clocks.starboard, snap.clocks.port, snap.clocks.bow, snap.clocks.stern],
    [snap.loads.broadside, snap.loads.bow, snap.loads.stern],
    [...s.runOut.keys()].sort(),
  ];
}

function run(sc) {
  const isWater = waterOf(sc.land);
  const fleet = sc.ships.map((d) => {
    const s = ai.createSeaShip({ id: d.id, seed: d.seed, classId: d.cls, pos: d.pos, yaw: d.yaw, temper: d.temper ?? null });
    if (d.crown) s.names = { crown: d.crown };
    if (d.hurt) s.damage.apply({ hull: d.hurt.hull ?? 0, sail: d.hurt.sail ?? 0, crew: d.hurt.crew ?? 0 }, 0);
    for (const [by, at] of d.provoked ?? []) ai.provoke(s, by, at);
    if (d.course) s.course = d.course;
    if (d.sight) s.sight = d.sight;
    if (d.lashed) s.lashed = { id: d.lashed };
    if (d.boarded) s.boarded = true;
    if (d.adrift) s.adrift = true;
    return s;
  });
  // a prize: struck and taken (the host's word, `prize`)
  const states = new Map();
  for (const [i, d] of sc.ships.entries()) if (d.prize) states.set(i, 'prize');
  const players = (sc.players ?? []).map((p) => ({ ...p, pos: [...p.pos], vel: [...p.vel] }));
  const random = mulberry32(sc.seed);
  const gunfire = (sc.gunfire ?? []).map((g) => ({ ...g }));
  const outs = [];
  const grapples = [];
  const snaps = [];
  const stateOf = (s, i) => states.get(i) ?? s.damage.state;
  const init = fleet.map((s, i) => ({
    temper: s.temper,
    damage: {
      state: stateOf(s, i),
      hull: s.damage.hull,
      maxHull: s.damage.maxHull,
      crew: s.damage.crew,
      maxCrew: s.damage.maxCrew,
      wayShare: s.damage.wayShare(),
    },
  }));
  // the host's state for a prize: the damage's own word stands in, read through a getter
  for (const [i, st] of states) {
    const d = fleet[i].damage;
    fleet[i].damage = Object.create(d, { state: { get: () => st } });
  }
  for (let frame = 0; frame < sc.frames; frame++) {
    const now = frame * sc.dt;
    for (let i = 0; i < fleet.length; i++) {
      const contacts = [
        ...fleet.map((s, j) => ({
          id: s.id,
          kind: 'ship',
          faction: s.cls.faction,
          pos: [...s.pos],
          vel: ai.velocityOf(s),
          speed: s.speed,
          yaw: s.yaw,
          hull: s.hull,
          struck: stateOf(s, j) === 'struck',
          struckTo: sc.ships[j].struckTo ?? null,
          ship: s,
        })),
        ...players.map((p) => ({
          id: p.id,
          kind: 'player',
          pos: [...p.pos],
          vel: [...p.vel],
          speed: Math.hypot(p.vel[0], p.vel[2]),
          yaw: p.yaw,
          hull: p.hull,
          hullShare: p.hullShare,
          crippled: !!p.crippled,
          peer: !!p.peer,
          boarders: p.boarders,
          lit: !!p.lit,
          notoriety: p.notoriety != null ? () => p.notoriety : undefined,
          power: powerOf(p),
        })),
      ];
      const s = fleet[i];
      const o = ai.stepCaptain(s, {
        now,
        dt: sc.dt,
        seaY: SEA_Y,
        wind: sc.wind,
        night: !!sc.night,
        isWater: (x, z) => isWater(x, z),
        contacts,
        gunfire,
        notoriety: notorietyOf,
        random,
      });
      for (const v of o.volleys) gunfire.push({ pos: [...s.pos], at: now, by: s.id });
      if (!o.volleys.length && !o.barrels.length && !o.runOuts.length && o.grapple) grapples.push([frame, i, o.grapple]);
      else if (o.volleys.length || o.barrels.length || o.grapple || o.runOuts.length)
        outs.push({
          frame,
          ship: i,
          volleys: o.volleys.map((v) => ({ side: v.side, solution: solutionWord(v.solution) })),
          barrels: o.barrels.map(solutionWord),
          grapple: o.grapple,
          runOuts: o.runOuts,
        });
    }
    for (const p of players) {
      p.pos[0] += p.vel[0] * sc.dt;
      p.pos[2] += p.vel[2] * sc.dt;
    }
    if (frame % STATE_EVERY === STATE_EVERY - 1) snaps.push({ frame, ships: fleet.map(stateWord) });
  }
  return { ...sc, seaY: SEA_Y, stateEvery: STATE_EVERY, init, outs, grapples, snaps };
}

mkdirSync(out, { recursive: true });
writeFileSync(join(out, 'tables.json'), JSON.stringify(encAll(tables)));
let total = 0;
for (const sc of SCENARIOS) {
  const r = run(sc);
  const text = JSON.stringify(encAll(r));
  total += text.length;
  writeFileSync(join(out, `${sc.name}.json`), text);
  const modes = new Set(r.snaps.flatMap((s) => s.ships.map((x) => x[12])));
  console.log(
    `sea-captain ${sc.name}: ${r.snaps.length} states, ${r.outs.length} answers, ` +
      `${r.outs.reduce((n, o) => n + o.volleys.length, 0)} volleys, ${r.grapples.length + r.outs.filter((o) => o.grapple).length} grapples, ` +
      `modes ${[...modes].join('/')}, ${text.length} B`,
  );
}
console.log(`sea-captain: ${total} B`);
