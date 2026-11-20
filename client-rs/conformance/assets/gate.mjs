// The Oblivion gate's drawing (src/world/gate): the gate's stone off Mac's bake (gateModel.js buildGateModel, its
// measures, the opening's profile, the stone's solids and points inside them), every picture gateArt.js paints, and the
// Burning Court (gateArena.js) for each kind of night: its model, the walkway slab's, the floor triangles, spires,
// braziers, lights, slabs and their matrices as they rise, the exit door's box. The court's law (gateBrain.js) is the
// rules thread's; it is recorded here as the input dfo_scene::gate::arena takes. Procedural: no ARENA2 bytes are read.
// Checked by crates/dfo-scene/tests/gate.rs.
import './_worldpins.mjs';
import {
  buildGateModel,
  gateArchProfile,
  gateSolids,
  insideGateStone,
  gateSpines,
  gatePieces,
  GATE_HEIGHT,
  GATE_HALF_W,
  ARCH_Y1,
  GATE_OPEN_HALF_W,
} from '../../../src/world/gate/gateModel.js';
import { gateArt, archArt, riteArt, courtArt } from '../../../src/world/gate/gateArt.js';
import {
  buildCourtModel,
  buildWalkSlabModel,
  courtFloorTris,
  courtSpireAxes,
  allCourtBraziers,
  courtLights,
  walkSlabs,
  slabMatrix,
  portalDoor,
  courtDoorAabb,
  arrivalOf,
} from '../../../src/world/gate/gateArena.js';
import {
  COURT_CENTRE,
  COURT_R,
  BOSS_REACH_R,
  COURTS,
  COURTS_HIS,
  WALKS,
  WALK_HALF_W,
  WALK_LEAD_MS,
  WALK_FORM_MS,
  nightPlan,
} from '../../../src/net/gate/gateBrain.js';
import { fnv } from './_util.mjs';

const model = (m) => ({
  positions: fnv(m.positions),
  normals: fnv(m.normals),
  uvs: fnv(m.uvs),
  indices: fnv(m.indices),
  subMeshes: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
});
const f64 = (a) => fnv(Float64Array.from(a.flat(Infinity)));
const pics = (list) => list.map(([rec, a]) => [rec, fnv(a.albedo.colors), fnv(a.emission.colors), a.albedo.width]);

/** The nights recorded: a plain one and each portent's plan (and an unknown portent, read as plain). */
const NIGHTS = [null, ['sunder'], ['vanguard'], ['captive'], ['vanguard', 'captive'], ['nonsense']];

export default async function () {
  const gate = buildGateModel();
  const law = {
    centre: [...COURT_CENTRE],
    r: COURT_R,
    reach: BOSS_REACH_R,
    his: COURTS_HIS,
    courts: COURTS.map((c) => [...c]),
    walks: WALKS.map((w) => ({ ...w })),
    walkHalfW: WALK_HALF_W,
    walkLeadMs: WALK_LEAD_MS,
    walkFormMs: WALK_FORM_MS,
  };
  const probes = [];
  for (let x = -9; x <= 9; x += 1.5) for (let y = -0.5; y <= 17; y += 2.5) probes.push([x, y, 0.3]);
  const nights = NIGHTS.map((pt) => {
    const P = nightPlan(pt);
    const plan = { key: P.key, root: P.root, floors: [...P.floors], walks: [...P.walks] };
    const slabs = walkSlabs(pt);
    const xa = WALKS.map((_, k) => (k % 2 ? 1000 * k : null));
    const times = [0, 1500, 2600, 4000, 6100, 9000];
    const door = portalDoor(arrivalOf(P).at);
    const box = courtDoorAabb(door);
    return {
      plan,
      court: model(buildCourtModel(pt)),
      floorTris: fnv(courtFloorTris(pt)),
      spires: f64(P.floors.map((k) => courtSpireAxes(k, P).map((s) => [s.i, ...s.b, ...s.t]))),
      braziers: f64(allCourtBraziers(P).map(([id, p]) => [id, ...p])),
      lights: f64(courtLights(P).map((l) => [l.x, l.y, l.z, l.range, ...l.color])),
      slabs: f64(slabs.map((s) => [s.walk, s.j, s.n, s.x, s.z, s.yaw, s.len])),
      matrices: fnv(Float32Array.from(slabs.flatMap((s) => times.flatMap((t) => [...slabMatrix(s, xa, t)])))),
      xa,
      times,
      door: f64([...box.min, ...box.max]),
    };
  });
  return {
    gate: { ...model(gate), parts: fnv(gate.parts) },
    measures: [GATE_HEIGHT, GATE_HALF_W, ARCH_Y1, GATE_OPEN_HALF_W],
    profile: fnv(gateArchProfile(gate)),
    profileWide: fnv(gateArchProfile(gate, 0.6)),
    pieces: gatePieces(),
    spines: gateSpines(),
    solids: gateSolids().map((s) => fnv(s)),
    probes,
    inside: probes.map((p) => insideGateStone(p)),
    art: pics([...gateArt(), ...archArt(), ...riteArt(), ...courtArt()]),
    law,
    nights,
    slab: model(buildWalkSlabModel()),
  };
}
