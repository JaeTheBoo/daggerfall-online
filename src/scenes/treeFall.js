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
export const TREE_FALL = Object.freeze({ s: 1.5, lie: Math.PI / 2 - 0.04 });
/** The pieces: how long a log lies (s) before it sinks away, how long the rest lie, how long a sinking takes, how near a
 *  log is taken by the feet (m), the dust's rise (m/s) and its fade (s). */
export const DEBRIS = Object.freeze({ logLieS: 45, lieS: 9, sinkS: 1.2, takeM: 1.3, dustRise: 0.45, dustS: 2.2, gravity: 9.81 });
/** The dust's own colour as it thins. */
const DUST_TINT = Object.freeze([0.65, 0.58, 0.45]);

/** The angle a fall has leaned `t` seconds after it began: slowly, then all at once (as it accelerates). Pure. */
export const fallAngle = (seconds) => (seconds <= 0 ? 0 : seconds >= TREE_FALL.s ? TREE_FALL.lie : TREE_FALL.lie * (seconds / TREE_FALL.s) ** 2);

/** The way a tree falls from `root`, struck from `from` (both the world's): away from the striker, as a heading (radians,
 *  0 toward +z, a quarter turn toward +x) and its unit direction. Pure. */
export function fallWay(root, from) {
  let dx = root[0] - from[0],
    dz = root[2] - from[2];
  const length = Math.hypot(dx, dz);
  if (length < 1e-6) [dx, dz] = [0, 1];
  else [dx, dz] = [dx / length, dz / length];
  return { heading: Math.atan2(dx, dz), dx, dz };
}

/**
 * THE PIECES A FELLED TREE BREAKS INTO, laid in the tree's own frame (its pixel's): `root` its foot, `way` its fall's
 * direction, `height` the tree's. Logs along the trunk's line, a hop each; leaves and branches about where the crown
 * struck, thrown up and out; dust along the line. Each `{ kind, p, v }`. Pure but for `rand`.
 * @param {number[]} root @param {{ dx: number, dz: number }} way @param {number} height @param {() => number} rand
 */
export function breakApart(root, way, height, rand = Math.random) {
  const tall = Math.max(3, Number(height) || 6);
  const across = [-way.dz, way.dx];
  const at = (along, side, up) => [root[0] + way.dx * along + across[0] * side, root[1] + up, root[2] + way.dz * along + across[1] * side];
  const out = [];
  const logs = Math.max(3, Math.min(6, Math.round(tall / 2.2)));
  for (let i = 0; i < logs; i++) {
    const along = 0.9 + ((tall * 0.62 - 0.9) * (i + 0.5)) / logs;
    const side = (rand() * 2 - 1) * 0.25;
    out.push({ kind: 'log', p: at(along, side, 0.35), v: [across[0] * (rand() * 2 - 1) * 0.8, 1 + rand() * 1.4, across[1] * (rand() * 2 - 1) * 0.8] });
  }
  const crown = tall * 0.78;
  for (let i = 0; i < 9; i++) {
    const kind = i % 3 === 2 ? 'twig' : 'leaves';
    const out2 = 1 + rand() * 2.4,
      side = (rand() * 2 - 1) * 2.2;
    out.push({
      kind,
      p: at(crown + (rand() * 2 - 1) * tall * 0.15, side * 0.4, 0.5 + rand() * 0.6),
      v: [way.dx * out2 * 0.5 + across[0] * side, 1.8 + rand() * 2.4, way.dz * out2 * 0.5 + across[1] * side],
    });
  }
  for (let i = 0; i < 4; i++) out.push({ kind: 'dust', p: at(tall * (0.25 + 0.18 * i), (rand() * 2 - 1) * 0.6, 0), v: [0, DEBRIS.dustRise, 0] });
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
export function stepPiece(piece, dt) {
  if (piece.kind === 'dust') {
    piece.t += dt;
    piece.p[1] += DEBRIS.dustRise * dt * Math.max(0, 1 - piece.t / DEBRIS.dustS);
    return piece.t >= DEBRIS.dustS ? -1 : piece.t / DEBRIS.dustS;
  }
  if (piece.lie < 0) {
    const left = piece.land - piece.t,
      span = Math.max(0, Math.min(dt, left));
    piece.p[0] += piece.v[0] * span;
    piece.p[2] += piece.v[2] * span;
    piece.p[1] += piece.v[1] * span - 0.5 * DEBRIS.gravity * span * span;
    piece.v[1] -= DEBRIS.gravity * span;
    piece.t += span;
    if (left > dt) return 0;
    piece.p[1] = piece.floor;
    piece.lie = dt - span;
    return 0;
  }
  piece.lie += dt;
  const lieS = piece.kind === 'log' ? DEBRIS.logLieS : DEBRIS.lieS;
  if (piece.lie < lieS) return 0;
  const sunk = (piece.lie - lieS) / DEBRIS.sinkS;
  return sunk >= 1 ? -1 : sunk;
}

/**
 * The falls and the pieces of the trees felled this session. `fall(o)` starts one, `frame(dt, ctx)` steps them all,
 * `refused(key)` takes a fall and its pieces back (the service refused the harvest), `dropped(entry)` forgets a pixel's.
 * @param {{ renderer: any, getTexture?: ((a: number) => Promise<any>) | null, uploadRecord?: ((a: number, r: number) => void) | null,
 *   rand?: () => number }} deps
 */
export function createTreeFalls({ renderer, getTexture = null, uploadRecord = null, rand = Math.random }) {
  /** the falls coming down: `{ key, entry, root, local, way, height, t, landed, onLanded, ground, batch }` */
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
  async function mint(pile) {
    if (!renderer || !getTexture) return;
    const texture = await getTexture(GATHER_ART_ARCHIVE);
    const record = GATHER_ART[/** @type {keyof typeof GATHER_ART} */ (pile.kind)];
    if (pile.gone || !texture || record >= texture.recordCount) return;
    uploadRecord?.(GATHER_ART_ARCHIVE, record);
    const size = { ...GATHER_ART_SIZE[/** @type {keyof typeof GATHER_ART_SIZE} */ (pile.kind)] };
    const b = renderer.createBillboardBatch(GATHER_ART_ARCHIVE, record, size, pile.pieces.map((piece) => [...piece.p]), { dynamic: true });
    const spread = pile.reach + 3;
    b._box = [pile.root[0] - spread, pile.root[1] - 2, pile.root[2] - spread, pile.root[0] + spread, pile.root[1] + 6, pile.root[2] + spread];
    b.noShadow = pile.kind !== 'log';
    pile.entry.batches.push(b);
    pile.batch = b;
    pile.fresh = true;   // laid once more next frame, whatever went while its picture came
  }
  function breakFall(felled) {
    const ground = felled.ground ?? null;
    const pieces = breakApart(felled.local, felled.way, felled.height, rand).map((piece) => launch(piece, felled.local[1], ground));
    for (const kind of ['log', 'leaves', 'twig', 'dust', 'chip']) {
      const mine = pieces.filter((piece) => piece.kind === kind);
      if (!mine.length) continue;
      const pile = { key: felled.key, entry: felled.entry, kind, pieces: mine, batch: null, gone: false, root: felled.local, reach: felled.height };
      bursts.push(pile);
      mint(pile);
    }
  }
  /** A fall's wood is a mover in the shadows while it comes down, so its shadow falls with it; still again once down. */
  const settle = (felled) => {
    if (felled.batch) felled.batch._falling = false;
  };
  /** A fall struck the ground: the tree taken away, its pieces flying. */
  function land(felled) {
    if (felled.landed) return;
    felled.landed = true;
    settle(felled);
    if (shown === felled) {
      shown = null;
      renderer?.setFell?.(null);
    }
    try {
      felled.onLanded?.();
    } catch (e) {
      console.warn('[gather] a fall\'s landing', e);
    }
    breakFall(felled);
  }
  return {
    land,
    /**
     * A tree begins to fall: `root` its foot (the world's) and `local` the same in its pixel's frame, `from` the striker's
     * eye, `height` the tree's, `entry` its pixel, `batch` the wood's batch that stands it, `ground` the ground about it
     * ((x, z) => height, its pixel's frame), `onLanded` told as it strikes the ground (the standing tree taken away then).
     * @param {{ key: string, root: number[], local: number[], from: number[], height: number, entry: any, batch?: any,
     *   ground?: ((x: number, z: number) => number) | null, onLanded?: (() => void) | null }} o
     */
    fall({ key, root, local, from, height, entry, batch = null, ground = null, onLanded = null }) {
      for (const felled of falls) if (!felled.landed) land(felled);   // one tree comes down at a time: an earlier one lies at once
      const way = fallWay(root, from);
      if (batch) batch._falling = true;
      falls.push({ key, entry, root: [...root], local: [...local], way, height, t: 0, landed: false, onLanded, ground, batch });
    },
    /**
     * Every frame: the falls come down; the pieces fly, lie and sink, and a log is taken by the feet near it. `feet` the
     * world's; `translation(entry)` a pixel's, or null once it is gone; `say` a beat of the gathering's ear.
     * @param {number} dt
     * @param {{ feet?: ArrayLike<number> | null, translation?: (entry: any) => (number[] | null), say?: ((name: string) => void) | null }} [o]
     */
    frame(dt, { feet = null, translation = () => null, say = null } = {}) {
      const step = Math.max(0, Math.min(0.25, Number(dt) || 0));
      for (const felled of falls) {
        if (felled.landed) continue;
        felled.t += step;
        shown = felled;
        // its root where its pixel stands now: the world's origin may move under a fall
        const at = translation(felled.entry);
        lean[0] = at ? felled.local[0] + at[0] : felled.root[0];
        lean[1] = at ? felled.local[2] + at[2] : felled.root[2];
        lean[2] = felled.way.heading;
        lean[3] = fallAngle(felled.t);
        renderer?.setFell?.(lean);
        if (felled.t >= TREE_FALL.s) land(felled);
      }
      if (falls.some((felled) => felled.landed)) falls = falls.filter((felled) => !felled.landed);
      for (const pile of bursts) {
        let live = false;
        let worst = 0;
        let moved = pile.kind === 'dust';   // dust rises all its life; a piece lying still leaves its batch as it is
        const shift = translation(pile.entry);
        for (const piece of pile.pieces) {
          if (piece.gone) continue;
          const was = lyingStill(piece);
          const sunk = stepPiece(piece, step);
          if (sunk < 0) {
            piece.gone = true;
            moved = true;
            continue;
          }
          if (pile.kind === 'log' && feet && shift && piece.lie >= 0 && Math.hypot(piece.p[0] + shift[0] - feet[0], piece.p[2] + shift[2] - feet[2]) <= DEBRIS.takeM) {
            piece.gone = true;
            moved = true;
            say?.('logs');
            continue;
          }
          if (!was || !lyingStill(piece)) moved = true;
          live = true;
          worst = Math.max(worst, sunk);
        }
        if (!live || !shift) {
          pile.gone = true;
          drop(pile.entry, pile.batch);
          pile.batch = null;
          continue;
        }
        if (!pile.batch || !(moved || pile.fresh)) continue;
        pile.fresh = false;
        const tall = pile.batch.size?.h ?? 0;
        if (pile.kind === 'dust') setBatchDissolve(pile.batch, worst, DUST_TINT);
        renderer?.moveBillboardBatch?.(
          pile.batch,
          pile.pieces.map((piece) => (piece.gone ? [piece.p[0], piece.p[1] - 50, piece.p[2]] : pile.kind === 'dust' ? [...piece.p] : [piece.p[0], piece.p[1] - stepSink(piece, tall), piece.p[2]])),
        );
      }
      if (bursts.some((pile) => pile.gone)) bursts = bursts.filter((pile) => !pile.gone);
    },
    /** A harvest refused: its tree's fall and its pieces taken back - the tree stands again. */
    refused(key) {
      for (const felled of falls)
        if (felled.key === key && !felled.landed) {
          felled.landed = true;
          settle(felled);
        }
      if (shown?.key === key) {
        shown = null;
        renderer?.setFell?.(null);
      }
      falls = falls.filter((felled) => felled.key !== key);
      for (const pile of bursts) if (pile.key === key) {
        pile.gone = true;
        drop(pile.entry, pile.batch);
        pile.batch = null;
      }
      bursts = bursts.filter((pile) => !pile.gone);
    },
    /** A pixel torn down: its falls and pieces went with its batches. */
    dropped(entry) {
      for (const felled of falls) if (felled.entry === entry) {
        felled.landed = true;
        settle(felled);
        if (shown === felled) {
          shown = null;
          renderer?.setFell?.(null);
        }
      }
      falls = falls.filter((felled) => felled.entry !== entry);
      for (const pile of bursts) if (pile.entry === entry) pile.gone = true;
      bursts = bursts.filter((pile) => !pile.gone);
    },
    /** What stands for the pins: the falls under way and the pieces lying. */
    get falling() {
      return falls.filter((felled) => !felled.landed).map((felled) => ({ key: felled.key, angle: fallAngle(felled.t) }));
    },
    get lying() {
      return bursts.map((pile) => ({ key: pile.key, kind: pile.kind, n: pile.pieces.filter((piece) => !piece.gone).length }));
    },
  };
}

/** How far a lying piece has sunk into the ground, metres, of its height `tall`. */
/** A piece on the ground, not yet sinking: where it lay last frame. */
function lyingStill(piece) {
  return piece.kind !== 'dust' && piece.lie >= 0 && piece.lie < (piece.kind === 'log' ? DEBRIS.logLieS : DEBRIS.lieS);
}
function stepSink(piece, tall) {
  if (piece.lie < 0) return 0;
  const lieS = piece.kind === 'log' ? DEBRIS.logLieS : DEBRIS.lieS;
  return piece.lie < lieS ? 0 : Math.min(1, (piece.lie - lieS) / DEBRIS.sinkS) * tall;
}
