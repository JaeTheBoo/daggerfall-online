// What the watch's parts share: the stub collider whose ring is plain arithmetic the Rust test repeats (a wall 30 m
// east of any eastward ray, the ground at floor(x / 10) * 0.5, the space north of z = 40 taken), and whose sight ray
// and cover answer at random, each ask recorded in the trace with its answer.
export function stubCollider(rng) {
  return (trace) => {
    const pick = (dist) => [Infinity, NaN, dist * rng(), dist + 1, dist - 5e-4, 0][Math.floor(rng() * 6)];
    return {
      heightAt: (x) => Math.floor(x / 10) * 0.5,
      raycastHit: (o, d) => (d[0] > 0.6 && Math.abs(d[1]) < 0.5 ? { dist: 30, normal: [-1, 0, 0] } : { dist: Infinity, normal: null }),
      sphereOverlaps: (p) => p[2] > 40,
      raycast: (eye, dir, dist) => { const v = pick(dist); trace.push(['ray', [...eye], [...dir], dist, v]); return v; },
      cover: { on: () => true, hit: (eye, dir, dist) => { const v = pick(dist); trace.push(['cover', [...eye], [...dir], dist, v]); return v; } },
      move: (spot, dx, _dy, dz) => { spot[0] += dx; spot[2] += dz; return { grounded: !(spot[0] > 3) }; },
    };
  };
}

/** The roster as the Rust reads it. */
export const rosterOf = (g) => g.guards.map((x) => ({
  feet: [...x.ai.feet], height: x.ai.height, dead: !!x.dead, corpse: !!x.corpse, defender: !!x.defender, leaving: !!x.leaving,
  beset: !!x.beset, bearer: !!x.raidBearer, hunter: !!x.hunter, fleeing: !!x.fleeing, hostile: x.ai.isHostile !== false,
  ally: x.entity?.team === 'PlayerAlly', fleeLeft: x.ai.fleeLeft ?? 0,
}));
