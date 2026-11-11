// @ts-check
// A FELLED TREE COMES DOWN AND BREAKS APART. The tree itself falls - its 3D tree near the eye and its picture farther off,
// turned about its root by the renderer (renderer.setFell) - away from the one who felled it, slowly and then all at
// once. Where it strikes the ground it breaks: its trunk into logs that bounce and lie along the line it fell on, its
// crown into leafy clumps and branches thrown about where it landed, and a cloud of dust and bark-meal rising off it.
// The standing tree is gone from that moment (its flat sunk by the tree kind). The logs lie until walked over or for
// LIE_S; the rest settles and sinks away. The pieces are the gathering's own pictures (systems/gatherDebrisArt.js),
// each burst a dynamic batch of its pixel's, freed with it.
import { GATHER_ART_ARCHIVE, GATHER_ART, GATHER_ART_SIZE } from '../systems/gatherDebrisArt.js';
import { chunkLandingOf } from '../systems/gatherBlow.js';
import { setBatchDissolve } from '../systems/dissolve.js';

/** The fall: how long it takes to strike the ground (s, the felling's sound is cut to it), and the angle it lies at. */
export const FALL = Object.freeze({ s: 1.5, lie: Math.PI / 2 - 0.04 });
/** The pieces: how long a log lies (s) before it sinks away, how long the rest lie, how long a sinking takes, how near a
 *  log is taken by the feet (m), the dust's rise (m/s) and its fade (s). */
export const DEBRIS = Object.freeze({ logLieS: 45, lieS: 9, sinkS: 1.2, takeM: 1.3, dustRise: 0.45, dustS: 2.2, gravity: 9.81 });
/** The dust's own colour as it thins. */
const DUST_TINT = Object.freeze([0.65, 0.58, 0.45]);

/** The angle a fall has leaned `t` seconds after it began: slowly, then all at once (as it accelerates). Pure. */
export const fallAngle = (t) => (t <= 0 ? 0 : t >= FALL.s ? FALL.lie : FALL.lie * (t / FALL.s) ** 2);

/** The way a tree falls from `root`, struck from `from` (both the world's): away from the striker, as a heading (radians,
 *  0 toward +z, a quarter turn toward +x) and its unit direction. Pure. */
export function fallWay(root, from) {
  let dx = root[0] - from[0],
    dz = root[2] - from[2];
  const l = Math.hypot(dx, dz);
  if (l < 1e-6) [dx, dz] = [0, 1];
  else [dx, dz] = [dx / l, dz / l];
  return { heading: Math.atan2(dx, dz), dx, dz };
}

/**
 * THE PIECES A FELLED TREE BREAKS INTO, laid in the tree's own frame (its pixel's): `root` its foot, `way` its fall's
 * direction, `height` the tree's. Logs along the trunk's line, a hop each; leaves and branches about where the crown
 * struck, thrown up and out; dust along the line. Each `{ kind, p, v }`. Pure but for `rand`.
 * @param {number[]} root @param {{ dx: number, dz: number }} way @param {number} height @param {() => number} rand
 */
export function breakApart(root, way, height, rand = Math.random) {
  const h = Math.max(3, Number(height) || 6);
  const across = [-way.dz, way.dx];
  const at = (along, side, up) => [root[0] + way.dx * along + across[0] * side, root[1] + up, root[2] + way.dz * along + across[1] * side];
  const out = [];
  const logs = Math.max(3, Math.min(6, Math.round(h / 2.2)));
  for (let i = 0; i < logs; i++) {
    const along = 0.9 + ((h * 0.62 - 0.9) * (i + 0.5)) / logs;
    const side = (rand() * 2 - 1) * 0.25;
    out.push({ kind: 'log', p: at(along, side, 0.35), v: [across[0] * (rand() * 2 - 1) * 0.8, 1 + rand() * 1.4, across[1] * (rand() * 2 - 1) * 0.8] });
  }
  const crown = h * 0.78;
  for (let i = 0; i < 9; i++) {
    const kind = i % 3 === 2 ? 'twig' : 'leaves';
    const out2 = 1 + rand() * 2.4,
      side = (rand() * 2 - 1) * 2.2;
    out.push({
      kind,
      p: at(crown + (rand() * 2 - 1) * h * 0.15, side * 0.4, 0.5 + rand() * 0.6),
      v: [way.dx * out2 * 0.5 + across[0] * side, 1.8 + rand() * 2.4, way.dz * out2 * 0.5 + across[1] * side],
    });
  }
  for (let i = 0; i < 4; i++) out.push({ kind: 'dust', p: at(h * (0.25 + 0.18 * i), (rand() * 2 - 1) * 0.6, 0), v: [0, DEBRIS.dustRise, 0] });
  for (let i = 0; i < 6; i++) {
    const a = rand() * Math.PI * 2;
    out.push({ kind: 'chip', p: at(0.1, 0, 0.5), v: [Math.cos(a) * (1 + rand() * 1.5), 1.5 + rand() * 1.5, Math.sin(a) * (1 + rand() * 1.5)] });
  }
  return out;
}

/** A piece set flying: where it comes down (on `ground` where there is one, else the root's floor). Pure. */
export function launch(piece, floor, ground = null) {
  if (piece.kind === 'dust') return { ...piece, t: 0, land: Infinity, floor, lie: 0 };
  // ground the heightmap cannot answer (off its edge) is the root's own floor
  const at = ground ? (x, z) => { const y = ground(x, z); return Number.isFinite(y) ? y : floor; } : null;
  const down = chunkLandingOf(piece.p, piece.v, floor, at);
  return { ...piece, t: 0, land: down.t, floor: down.y, lie: -1 };
}

/** One piece's frame: the arc flown to its landing (dust rising), then lying. Answers its share sunk (0 to 1), or -1
 *  once it is gone. */
export function stepPiece(c, dt) {
  const D = DEBRIS;
  if (c.kind === 'dust') {
    c.t += dt;
    c.p[1] += D.dustRise * dt * Math.max(0, 1 - c.t / D.dustS);
    return c.t >= D.dustS ? -1 : c.t / D.dustS;
  }
  if (c.lie < 0) {
    const left = c.land - c.t,
      s = Math.max(0, Math.min(dt, left));
    c.p[0] += c.v[0] * s;
    c.p[2] += c.v[2] * s;
    c.p[1] += c.v[1] * s - 0.5 * D.gravity * s * s;
    c.v[1] -= D.gravity * s;
    c.t += s;
    if (left > dt) return 0;
    c.p[1] = c.floor;
    c.lie = dt - s;
    return 0;
  }
  c.lie += dt;
  const lieS = c.kind === 'log' ? D.logLieS : D.lieS;
  if (c.lie < lieS) return 0;
  const sunk = (c.lie - lieS) / D.sinkS;
  return sunk >= 1 ? -1 : sunk;
}

/**
 * The falls and the pieces of the trees felled this session. `fall(o)` starts one, `frame(dt, ctx)` steps them all,
 * `refused(key)` takes a fall and its pieces back (the service refused the harvest), `dropped(entry)` forgets a pixel's.
 * @param {{ renderer: any, getTexture?: ((a: number) => Promise<any>) | null, uploadRecord?: ((a: number, r: number) => void) | null,
 *   rand?: () => number }} deps
 */
export function createTreeFalls({ renderer, getTexture = null, uploadRecord = null, rand = Math.random }) {
  /** the falls coming down: `{ key, entry, root, local, way, height, t, landed, onLanded, ground }` */
  let falls = [];
  /** the bursts lying: `{ key, entry, kind, pieces, batch, gone }` */
  let bursts = [];
  /** the fall the renderer is turning now */
  let shown = null;
  const lean = [0, 0, 0, 0];

  function drop(entry, b) {
    if (!b) return;
    const i = entry?.batches?.indexOf(b) ?? -1;
    if (i >= 0) entry.batches.splice(i, 1);
    renderer?.destroyBatch?.(b);
  }
  async function mint(bu) {
    if (!renderer || !getTexture) return;
    const t = await getTexture(GATHER_ART_ARCHIVE);
    const record = GATHER_ART[/** @type {keyof typeof GATHER_ART} */ (bu.kind)];
    if (bu.gone || !t || record >= t.recordCount) return;
    uploadRecord?.(GATHER_ART_ARCHIVE, record);
    const size = { ...GATHER_ART_SIZE[/** @type {keyof typeof GATHER_ART_SIZE} */ (bu.kind)] };
    const b = renderer.createBillboardBatch(GATHER_ART_ARCHIVE, record, size, bu.pieces.map((c) => [...c.p]), { dynamic: true });
    const r = bu.reach + 3;
    b._box = [bu.root[0] - r, bu.root[1] - 2, bu.root[2] - r, bu.root[0] + r, bu.root[1] + 6, bu.root[2] + r];
    b.noShadow = bu.kind !== 'log';
    bu.entry.batches.push(b);
    bu.batch = b;
  }
  function burst(f) {
    const ground = f.ground ?? null;
    const pieces = breakApart(f.local, f.way, f.height, rand).map((p) => launch(p, f.local[1], ground));
    for (const kind of ['log', 'leaves', 'twig', 'dust', 'chip']) {
      const mine = pieces.filter((p) => p.kind === kind);
      if (!mine.length) continue;
      const bu = { key: f.key, entry: f.entry, kind, pieces: mine, batch: null, gone: false, root: f.local, reach: f.height };
      bursts.push(bu);
      mint(bu);
    }
  }
  /** A fall struck the ground: the tree taken away, its pieces flying. */
  function land(f) {
    if (f.landed) return;
    f.landed = true;
    if (shown === f) {
      shown = null;
      renderer?.setFell?.(null);
    }
    try {
      f.onLanded?.();
    } catch (e) {
      console.warn('[gather] a fall\'s landing', e);
    }
    burst(f);
  }
  return {
    land,
    /**
     * A tree begins to fall: `root` its foot (the world's) and `local` the same in its pixel's frame, `from` the striker's
     * eye, `height` the tree's, `entry` its pixel, `ground` the ground about it ((x, z) => height, its pixel's frame),
     * `onLanded` told as it strikes the ground (the standing tree taken away then).
     * @param {{ key: string, root: number[], local: number[], from: number[], height: number, entry: any,
     *   ground?: ((x: number, z: number) => number) | null, onLanded?: (() => void) | null }} o
     */
    fall({ key, root, local, from, height, entry, ground = null, onLanded = null }) {
      for (const f of falls) if (!f.landed) land(f);   // one tree comes down at a time: an earlier one lies at once
      const way = fallWay(root, from);
      falls.push({ key, entry, root: [...root], local: [...local], way, height, t: 0, landed: false, onLanded, ground });
    },
    /**
     * Every frame: the falls come down; the pieces fly, lie and sink, and a log is taken by the feet near it. `feet` the
     * world's; `translation(entry)` a pixel's, or null once it is gone; `say` a beat of the gathering's ear.
     * @param {number} dt
     * @param {{ feet?: ArrayLike<number> | null, translation?: (entry: any) => (number[] | null), say?: ((name: string) => void) | null }} [o]
     */
    frame(dt, { feet = null, translation = () => null, say = null } = {}) {
      const step = Math.max(0, Math.min(0.25, Number(dt) || 0));
      for (const f of falls) {
        if (f.landed) continue;
        f.t += step;
        shown = f;
        lean[0] = f.root[0];
        lean[1] = f.root[2];
        lean[2] = f.way.heading;
        lean[3] = fallAngle(f.t);
        renderer?.setFell?.(lean);
        if (f.t >= FALL.s) land(f);
      }
      if (falls.some((f) => f.landed)) falls = falls.filter((f) => !f.landed);
      for (const bu of bursts) {
        let live = false;
        let worst = 0;
        const tr = translation(bu.entry);
        for (const c of bu.pieces) {
          if (c.gone) continue;
          const sunk = stepPiece(c, step);
          if (sunk < 0) {
            c.gone = true;
            continue;
          }
          if (bu.kind === 'log' && feet && tr && c.lie >= 0 && Math.hypot(c.p[0] + tr[0] - feet[0], c.p[2] + tr[2] - feet[2]) <= DEBRIS.takeM) {
            c.gone = true;
            say?.('logs');
            continue;
          }
          live = true;
          worst = Math.max(worst, sunk);
        }
        if (!live || !tr) {
          bu.gone = true;
          drop(bu.entry, bu.batch);
          bu.batch = null;
          continue;
        }
        if (!bu.batch) continue;
        const h = bu.batch.size?.h ?? 0;
        if (bu.kind === 'dust') setBatchDissolve(bu.batch, worst, DUST_TINT);
        renderer?.moveBillboardBatch?.(
          bu.batch,
          bu.pieces.map((c) => (c.gone ? [c.p[0], c.p[1] - 50, c.p[2]] : bu.kind === 'dust' ? [...c.p] : [c.p[0], c.p[1] - stepSink(c, h), c.p[2]])),
        );
      }
      if (bursts.some((bu) => bu.gone)) bursts = bursts.filter((bu) => !bu.gone);
    },
    /** A harvest refused: its tree's fall and its pieces taken back - the tree stands again. */
    refused(key) {
      for (const f of falls) if (f.key === key && !f.landed) f.landed = true;
      if (shown?.key === key) {
        shown = null;
        renderer?.setFell?.(null);
      }
      falls = falls.filter((f) => f.key !== key);
      for (const bu of bursts) if (bu.key === key) {
        bu.gone = true;
        drop(bu.entry, bu.batch);
        bu.batch = null;
      }
      bursts = bursts.filter((bu) => !bu.gone);
    },
    /** A pixel torn down: its falls and pieces went with its batches. */
    dropped(entry) {
      for (const f of falls) if (f.entry === entry) {
        f.landed = true;
        if (shown === f) {
          shown = null;
          renderer?.setFell?.(null);
        }
      }
      falls = falls.filter((f) => f.entry !== entry);
      for (const bu of bursts) if (bu.entry === entry) bu.gone = true;
      bursts = bursts.filter((bu) => !bu.gone);
    },
    /** What stands for the pins: the falls under way and the pieces lying. */
    get falling() {
      return falls.map((f) => ({ key: f.key, angle: fallAngle(f.t) }));
    },
    get lying() {
      return bursts.map((bu) => ({ key: bu.key, kind: bu.kind, n: bu.pieces.filter((c) => !c.gone).length }));
    },
  };
}

/** How far a lying piece has sunk into the ground, metres, of its height `h`. */
function stepSink(c, h) {
  if (c.lie < 0) return 0;
  const lieS = c.kind === 'log' ? DEBRIS.logLieS : DEBRIS.lieS;
  return c.lie < lieS ? 0 : Math.min(1, (c.lie - lieS) / DEBRIS.sinkS) * h;
}
