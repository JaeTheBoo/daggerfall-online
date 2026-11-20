// The sea's scene hosts' display side against the JS: src/scenes/comeSailAway/shipPlaque.js (the name board's picture,
// lettering and fit on a hull made in code), naval/navalFeel.js, naval/navalTally.js, crewAshore.js and
// naval/passageHelm.js, portHost.js and comeSailAwayAboard.js (these two need the generated src/firstVisitPins.js).
// Reads no game data. Read by crates/dfo-hosts/tests/scb_sea.rs and crates/dfo-scene/tests/scb_sea.rs.
import { fnv } from './_util.mjs';

const P = await import('../../../src/scenes/comeSailAway/shipPlaque.js');
const F = await import('../../../src/scenes/naval/navalFeel.js');
const T = await import('../../../src/scenes/naval/navalTally.js');
const C = await import('../../../src/scenes/crewAshore.js');
const H = await import('../../../src/scenes/naval/passageHelm.js');
const PH = await import('../../../src/scenes/portHost.js');
const { GALLERY_Y } = await import('../../../src/world/lighthouseModel.js');
const AB = await import('../../../src/scenes/comeSailAway/comeSailAwayAboard.js');

function port() {
  const feet = [[0, 0, -1.7], [20, 0, 0], [0.3, 30, -1.5], [1, 22.5, -1.7], [2.3, 22.4, -1.7], [0, 5, 0], [4, 1, 3], [2.4, GALLERY_Y + 0.05, -1.7], [0, GALLERY_Y + 0.3, 1.5], [3.2, GALLERY_Y + 1, -1.7], [2.4, GALLERY_Y + 0.5, -1.7]];
  const sites = [
    { kind: 'lighthouse', at: [0, 0, 0], yaw: 0 },
    { kind: 'lighthouse', at: [10, -2, 4], yaw: 37 },
    { kind: 'shipyard', at: [-5, 1, 2], yaw: 90 },
  ];
  return {
    puffs: [[[0, 30, 0], 0], [[5, 22, -3], 1.234], [[0, 0, 0], -2.5]].map(([lamp, th]) => ({ lamp, th, v: PH.beamPuffs(lamp, th) })),
    fade: [[1, 4], [6, 4], [4, 4], [3.3, 2.1], [0, 1]].map(([e, s]) => ({ e, s, v: PH.nearFade(e, s) })),
    folk: ['', 'yard-12', 'Wayrest|harbour'].flatMap((k) => ['recruit', 'worker'].flatMap((r) => [0, 1, 2].map((i) => ({ k, r, i, v: PH.folkOf(k, r, i) })))),
    people: PH.peopleOf({ kind: 'shipyard', key: 'yard-7', keeper: { sex: 'female', variant: 2 }, crewmaster: { sex: 'male', variant: 1 } }),
    feet: sites.flatMap((s) => feet.map((f) => ({ s, f, inPort: PH.feetInPort({ kind: s.kind, yaw: s.yaw }, s.at, f), guardOn: PH.guardFor({ kind: s.kind, yaw: s.yaw }, s.at, f, true), guardOff: PH.guardFor({ kind: s.kind, yaw: s.yaw }, s.at, f, false) }))),
  };
}

function aboard() {
  const node = (p, r, parent = null) => ({ localPosition: p, localRotation: r, localScale: [1, 1, 1], parent });
  const q = (a, ax) => { const s = Math.sin(a / 2); return [ax[0] * s, ax[1] * s, ax[2] * s, Math.cos(a / 2)]; };
  const rootPose = { position: [100, 2, -50], rotation: q(0.6, [0, 1, 0]) };
  const root = { position: rootPose.position, rotation: rootPose.rotation };
  const mid = node([0, 0.4, 1.2], q(0.05, [0, 1, 0]), root);
  const mo = node([0.3, 1, 2], q(0.1, [1, 0, 0]), mid);
  const boat = { GameObject: root, MeshObject: mo };
  const d = AB.deckPose(boat);
  const pts = [[103, 4, -47], [0, 0, 0], [-12.5, 3.25, 8]];
  return {
    root: rootPose,
    links: [{ p: mid.localPosition, r: mid.localRotation }],
    mo: { p: mo.localPosition, r: mo.localRotation },
    deck: d,
    local: pts.map((p) => ({ p, v: AB.localOf(rootPose, p) })),
    world: pts.map((p) => ({ p, v: AB.worldOf(d, p) })),
  };
}

/** A hull made in code: her side a grid of quads at x = +-hw(z) over y 0..3, her bow narrowing past z 4 and flaring
 *  out toward her rail (a deck at 2.6). */
function hull() {
  const hw = (y, z) => Math.max(0.05, 2 * (1 - Math.max(0, (z - 4) / 6)) * (0.8 + 0.2 * (y / 3)));
  const positions = [],
    indices = [];
  const ys = [],
    zs = [];
  for (let y = 0; y <= 3.0001; y += 0.25) ys.push(y);
  for (let z = -10; z <= 10.0001; z += 0.5) zs.push(z);
  for (const side of [1, -1]) {
    const base = positions.length / 3;
    for (const z of zs) for (const y of ys) positions.push(side * hw(y, z), y, z);
    const row = ys.length;
    for (let i = 0; i + 1 < zs.length; i++)
      for (let j = 0; j + 1 < ys.length; j++) {
        const a = base + i * row + j,
          b = a + row,
          c = b + 1,
          d = a + 1;
        indices.push(a, b, c, a, c, d);
      }
  }
  return { positions, indices };
}

function plaque() {
  const names = ['Sea Wolf', 'the black pearl', "Dagon's Kiss!", '  ', 'x', 'Ölmer & Co.', 'ab cd'];
  const pics = names.map((n) => {
    const p = P.paintPlaque(n, P.BLOCK_LETTERS);
    return { name: n, width: P.nameWidth(n.trim(), P.BLOCK_LETTERS), pic: p ? { w: p.width, h: p.height, hash: fnv(p.data) } : null };
  });
  const m = hull();
  const build = { deck: 2.6, bowZ: 10, aftZ: -10, halfWidth: 2 };
  const surface = [m];
  const planking = P.plankingOf(surface, build);
  const stations = [1, -1].map((side) => P.bowStation(m, build, side));
  const rails = [-2, 0, 5, 8, 9.5].map((z) => P.railOf(m, build, 1, z, 0.1));
  const boards = [
    [1, 4, 0.5],
    [-1, 4, 0.5],
    [1, 12, 0.6],
    [1, 2, 1],
  ].map(([side, aspect, share]) => {
    const g = P.plaqueOnBow(m, build, side, aspect, share);
    return g
      ? { side, aspect, share, length: g.length, height: g.height, n: g.positions.length, pos: [...g.positions], nrm: fnv(new Uint8Array(g.normals.buffer)), uvs: [...g.uvs], idx: [...g.indices] }
      : { side, aspect, share, none: true };
  });
  return { pics, hull: m, build, planking, stations, rails, letter: P.letterOf(build), boards };
}

function feel() {
  const seeds = [0, 1, 7, 12345, 0xdeadbeef, 4000000000, 99];
  return {
    share: seeds.flatMap((s) => [0x6a91, 0x2b7, 1].map((salt) => ({ s, salt, v: F.seedShare(s, salt) }))),
    magazine: seeds.map((s) => ({ s, v: F.magazineOf(s) })),
    side: [
      [[0, 0, 1], [0, 0, -1]],
      [[0, 0, 1], [0, 0, 1]],
      [[0, 0, 1], [1, 0, 0]],
      [[0, 0, 1], [-1, 0, 0.2]],
      [[1, 0, 1], [0.3, 0, -1]],
      [[0, 0, 0], [1, 0, 1]],
    ].map(([fwd, dir]) => ({ fwd, dir, v: F.blowSide(fwd, dir) })),
    deck: [
      [{ position: [10, 1, -5], rotation: [0, 0, 0, 1] }, { deck: 2, aftZ: -6, bowZ: 7 }],
      [{ position: [-3, 0.5, 40], rotation: [0, Math.sin(0.6), 0, Math.cos(0.6)] }, { deck: 3.4, aftZ: -12, bowZ: 15 }],
    ].map(([pose, build]) => ({ pose, build, v: F.deckLine(pose, build) })),
  };
}

function tally() {
  let clock = 0;
  const t = T.createVolleyTally({ onSea: (id) => String(id).startsWith('ship'), clock: () => clock });
  const out = [];
  t.fired('v1', 4);
  t.count({ volley: 'v1', type: 'hit', target: 'ship:a', zone: 'holed' });
  t.count({ volley: 'v1', type: 'hit', target: 'ship:a', zone: 'rig' });
  t.men({ volley: 'v1' }, 0.4);
  t.count({ volley: 'v1', type: 'splash' });
  t.count({ volley: 'v1', type: 'hit', target: 'serpent:3', zone: 'body' });
  clock = 2;
  out.push(t.shown(2, 5));
  t.count({ volley: 'v1', type: 'hit', target: 'rock', zone: 'hull' });
  out.push(t.shown(3, 5));
  t.men({ volley: 'v1' }, 0.7);
  out.push(t.shown(3, 5));
  out.push(t.shown(8, 5));
  return out;
}

export default async function () {
  return {
    plaque: plaque(),
    feel: feel(),
    tally: tally(),
    person: [
      { person: 7 },
      { person: -1, boat: 'b1', name: 'Hal' },
      { key: 'rev:Ysmir' },
      { boat: 'ship-2', name: 'Ælfric' },
      { person: 4294967295 },
      { person: 1.5, boat: 'x', name: 'y' },
    ].map((c) => ({ c, key: C.companionKeyOf(c), v: C.companionPerson(c) })),
    card: [
      [{ hull: 2, charter: { to: { name: 'Wayrest', px: 10, py: 20 }, ship: 'Gull' } }, { live: true }, { heavy: true, timeDial: 1, timeScale: 2, timeScaleIndex: 1, timeScaleMax: 3 }],
      [{ hull: 2, charter: { to: { name: 'Wayrest', px: 10, py: 20 } } }, { live: false }, null],
      [{ hull: 1 }, { live: true }, null],
      [{ hull: 3, charter: { to: { name: 'Sentinel', px: 1, py: 2 }, ship: 'Kraken' } }, { live: true }, null],
    ].map(([boat, journey, helm]) => ({ boat, journey, helm, v: H.passengerCard(boat, journey, helm) })),
    keys: H.PASSENGER_KEYS,
    port: port(),
    aboard: aboard(),
  };
}
