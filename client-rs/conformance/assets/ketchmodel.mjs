// The skyship ketch's made level (src/world/ketch/ketchModel.js): the static ship (its mesh, its collider's soup, its
// lamps and their lights), every part that moves, the anchor-lift lowered and the land below, each packed and hashed;
// the outline, the aft deck, the lamps' spots, the chains, the sill and the bosun's line as numbers. The deck's law
// (net/ketch/ketchDeck.js) is recorded as `deck`: the Rust takes it as input. Procedural: no ARENA2 bytes are read.
// Checked by crates/dfo-scene/tests/ketchmodel.rs.
import './_worldpins.mjs';
import * as KD from '../../../src/net/ketch/ketchDeck.js';
import {
  buildKetchShip,
  buildKetchParts,
  buildKetchAnchorLift,
  buildKetchGround,
  ketchHullOutline,
  ketchAftDeck,
  ketchLampSpots,
  ketchCheckpointChains,
  ketchGangwaySill,
  bosunLineAt,
  hullRunSolid,
} from '../../../src/world/ketch/ketchModel.js';
import { packKetchHit } from '../../../src/world/ketch/ketchKit.js';
import { fnv } from './_util.mjs';

const model = (m) => ({
  positions: fnv(m.positions),
  normals: fnv(m.normals),
  uvs: fnv(m.uvs),
  indices: fnv(m.indices),
  subMeshes: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
});
const hit = (h) => (h ? fnv(packKetchHit(h).positions) : null);
const part = (p) => ({ model: model(p.model), hit: hit(p.hit) });
const f64 = (a) => fnv(Float64Array.from(a.flat(3)));

/** The deck law's numbers the made level reads. */
const DECK = [
  'KT_ANCHOR', 'KT_WAIST', 'KT_GALLERY', 'KT_LANDING', 'KT_HOLD', 'KT_HATCH', 'KT_HOLD_HATCH', 'KT_QUARTER_WALL',
  'KT_ANCHOR_LIFT', 'KT_LIFT', 'KT_MAIN_TOP', 'KT_YARD', 'KT_LINE', 'KT_LINE_LAND', 'KT_RAIL_R', 'KT_RAIL_GAPS',
  'KT_GUN_ZS', 'KT_GUN_DEPTH', 'KT_COURSE', 'KT_COURSE_SPEC', 'KT_GANGWAY', 'KT_BRIDGE', 'KT_HELM', 'KT_CONSOLE',
  'KT_RESONATORS', 'KT_BRIDGE_CRADLES', 'KT_SECTIONS', 'KT_CABIN', 'KT_CABIN_DOOR', 'KT_VAULT', 'KT_STERN_LIFT',
  'KT_WAIST_COVER', 'KT_WARDEN_POSTS', 'KT_ENGINE', 'KT_SOCKETS', 'KT_CRADLES', 'KT_VENTS', 'KT_HAMMER', 'KT_STEAM',
  'KT_ARCS', 'KT_DECK_H', 'KT_MAIN_MAST', 'KT_BOW',
];

export default async function () {
  const ship = buildKetchShip();
  const P = buildKetchParts();
  const lift = buildKetchAnchorLift();
  const spots = ketchLampSpots();
  const outline = ketchHullOutline();
  return {
    deck: Object.fromEntries(DECK.map((k) => [k, KD[k]])),
    outline: f64(outline),
    outline4: f64(ketchHullOutline(4)),
    solid: outline.map((a, i) => (hullRunSolid(a, outline[(i + 1) % outline.length]) ? 1 : 0)),
    aft: f64(ketchAftDeck()),
    aft5: f64(ketchAftDeck(5)),
    spots: { up: f64(spots.up), below: f64(spots.below), cabin: f64(spots.cabin), n: [spots.up.length, spots.below.length, spots.cabin.length] },
    lights: fnv(Float64Array.from(ship.lights.flatMap((l) => [l.x, l.y, l.z, l.range, ...l.color]))),
    zones: ship.lights.map((l) => l.zone),
    chains: f64(KD.KT_COURSE.checkpoints.map(ketchCheckpointChains)),
    sill: f64(ketchGangwaySill()),
    bosun: f64(Array.from({ length: 21 }, (_, i) => bosunLineAt(i / 16 - 0.125))),
    ship: { model: model(ship.model), hit: hit(ship.hit), lamps: model(ship.lamps) },
    parts: {
      hammer: part(P.hammer),
      cage: part(P.cage),
      gateHold: part(P.gateHold),
      gateTop: part(P.gateTop),
      grateWatch: [part(P.grateWatch.left), part(P.grateWatch.right), hit(P.grateWatch.hit)],
      grateHold: [part(P.grateHold.left), part(P.grateHold.right), hit(P.grateHold.hit)],
      doors: [part(P.doors.left), part(P.doors.right), hit(P.doors.hit)],
      sections: P.sections.map(part),
      resonator: [part(P.resonator.true), part(P.resonator.false)],
      cell: part(P.cell),
      fork: part(P.fork),
      arc: P.arc.map(part),
      line: part(P.line),
      lodestone: part(P.lodestone),
    },
    lift: { cage: model(lift.cage), chain: model(lift.chain) },
    ground: model(buildKetchGround()),
  };
}
