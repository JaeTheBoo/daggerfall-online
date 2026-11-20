// A boss's spoils as gateSpew.js throws them: the launches of a seeded fan, each piece flown over a floor a frame at a
// time (what each frame did and where it stands), where each rests, and the launches kept on a court.
import './_worldpins.mjs';
import { f64s } from './_mesh.mjs';

const S = await import('../../../src/world/gate/gateSpew.js');
const { seededRng } = await import('../../../src/systems/wind/wind.js');

const WHAT = { fly: 0, bounce: 1, rest: 2 };
const FROM = [3, 4.5, -2];

export default async function () {
  const fans = [1, 2, 5, 9].map((n, i) => S.spewLaunches(seededRng(0x5e00 + i), n, 0.7 * i - 1));
  const launches = fans.map((f) => f64s(f.flatMap((l) => [l.at, ...l.dir, l.speed])));
  const flights = fans.map((f) => {
    const rows = [];
    for (const l of f) {
      const p = S.spewPiece(FROM, l);
      const ray = S.floorRayAt(0.25);
      for (let k = 0; k < 420; k++) rows.push(WHAT[S.flySpew(p, 1 / 60, ray)], ...p.pos, p.bounces);
    }
    return f64s(rows);
  });
  const rests = f64s(fans.flat().flatMap((l) => S.restOf(FROM, l, -1)));
  const keeps = [
    { centre: [0, 0, 0], r: 30, floorY: 0 },
    { centre: [5, 0, 2], r: 4, floorY: 0 },
    { centre: [3, 0, -2], r: 0.5, floorY: 0 },
    { centre: [-20, 0, 9], r: 1, floorY: 0.5 },
  ];
  const kept = f64s(keeps.flatMap((k) => fans.flat().flatMap((l) => { const o = S.keepLaunch(FROM, l, k); return [o.at, ...o.dir, o.speed]; })));
  return { launches, flights, rests, kept };
}
