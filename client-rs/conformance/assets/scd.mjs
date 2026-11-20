// The drawing files of scenes part D, run in Node: each section is the JS's answer over scripted inputs, as numbers or
// FNV hashes (no game bytes). Read by crates/dfo-trades/tests/wagon_parts.rs, crates/dfo-scene/tests/lpt_door.rs and
// the other scd_*.rs tests of the crates that hold each port.
import { Arch3dFile } from '../../../src/formats/arch3dFile.js';
import { dfMeshToModel } from '../../../src/world/meshReader.js';
import * as W from '../../../src/systems/wagon/wagon41214.js';
import { nearestRgba, topDownOf, lptAlphaOf } from '../../../src/systems/lowPolyTreesAssets.js';
import { fnv, readArena2 } from './_util.mjs';
import { model } from './_mesh.mjs';

/** xorshift128 on 32-bit words, the seeded stream the fixtures share. */
function rng(seed) {
  let a = 123456789 ^ seed,
    b = 362436069,
    c = 521288629,
    d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b;
    b = c;
    c = d;
    d = d ^ (d >>> 19) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}

function wagon(arena2) {
  const arch = new Arch3dFile();
  if (!arch.load(readArena2(arena2, 'ARCH3D.BSA'))) throw new Error('ARCH3D.BSA did not load');
  const m = dfMeshToModel(arch.getMesh(arch.getRecordIndex(41214)), () => ({ width: 1, height: 1 }));
  const p = W.buildWagonParts(m);
  const piece = (x) => ({ name: x.name, ...model(x) });
  // A model the builder refuses: the wagon with its first sub-mesh dropped.
  let refused = null;
  try {
    W.buildWagonParts({ ...m, subMeshes: m.subMeshes.slice(1) });
  } catch (e) {
    refused = e.message;
  }
  return {
    body: piece(p.body),
    shaftLeft: piece(p.shaftLeft),
    shaftRight: piece(p.shaftRight),
    wheelLeft: piece(p.wheelLeft),
    wheelRight: piece(p.wheelRight),
    wheelLeftPivot: p.wheelLeftPivot,
    wheelRightPivot: p.wheelRightPivot,
    wheelRadius: p.wheelRadius,
    bounds: p.bounds,
    refused,
    cargo: [0, 24, 25, 50, 74.9, 75, 90, 100].map((t) =>
      W.cargoPiecesShown(t).map((d) => W.cargoPieceName(d, W.CARGO_DEFINITIONS.indexOf(d))),
    ),
  };
}

function trees() {
  const R = rng(41);
  const pics = [];
  for (const [pw, ph, w, h] of [
    [8, 8, 8, 8],
    [16, 8, 7, 5],
    [5, 9, 13, 4],
    [64, 32, 32, 64],
  ]) {
    const data = Uint8Array.from({ length: pw * ph * 4 }, () => Math.floor(R() * 256));
    pics.push({
      pw,
      ph,
      w,
      h,
      seed: fnv(data),
      nearest: fnv(nearestRgba({ width: pw, height: ph, data }, w, h).data),
      topDown: fnv(topDownOf({ width: pw, height: ph, colors: data }).data),
    });
  }
  const alpha = [
    [true, 0.3],
    [false, null],
    [false, 0.25],
    [false, 0],
    [false, 0.9],
  ].map(([opaque, cutoff]) => [opaque, cutoff, lptAlphaOf(cutoff == null ? { opaque } : { opaque, cutoff })]);
  return { seed: 41, pics, alpha };
}

export default function scd(arena2) {
  return { wagon: wagon(arena2), trees: trees() };
}
