// @ts-check
// WHERE A FORGE PICTURE'S BODY STANDS. The forge posed every frame it drew, so it wrote where each of the Aura
// Armory's seventeen points stands in the picture (tools/sprite-forge/forgepoints.py, forgePoints-<body>.json). This
// reads them for a class archive's record and frame, in the picture's own pixels, for armoryPose.js poseFromForge.
// Each body's table is read once, when first asked; until it is, a frame has none and the armory's guess stands in.
import LOOKS from './forgeLooks.json' with { type: 'json' };
import { forgeMovesArchive } from './forgeMoves.js';
import { lookCell, recordCanvas, recordLift, lookAs, ownOnRecord } from './forgeLayers.js';
import { depthKept } from './forgeDepth.js';
import { LOCAL_BUILD } from '../../localBuild.js';

/** The rest pose's crown over the feet (m): a body's size is its standing crown's over it (armoryPose.js REST_POINTS). */
export const REST_CROWN_M = 1.77;

/** @type {Record<string, any>} each body's table, once read */
const tables = {};
/** @type {Record<string, Promise<any> | undefined>} */
const asked = {};
/** A body's table. On the dev server it is fetched as the file it is: the server rewrites a dynamic JSON import to
 *  script, and the browser refuses script for a JSON module. The build bundles the import, and Node imports it. */
const readTable = (/** @type {string} */ body) => {
  if (LOCAL_BUILD) {
    const url = body === 'female' ? new URL('./forgePoints-female.json', import.meta.url) : new URL('./forgePoints-male.json', import.meta.url);
    return fetch(url).then((response) => (response.ok ? response.json() : null));
  }
  return body === 'female'
    ? import('./forgePoints-female.json', { with: { type: 'json' } })
    : import('./forgePoints-male.json', { with: { type: 'json' } });
};

/** A body's table, or null until it is read (asked for the first time here). @param {string} body */
export function forgePointsTable(body, read = readTable) {
  if (tables[body]) return tables[body];
  asked[body] ??= Promise.resolve(read(body))
    .then((loaded) => (tables[body] = loaded?.default ?? loaded))
    .catch(() => null);
  return null;
}

/** @type {Map<number, { look: any, own: boolean, base: number }>} each archive the forge draws: its look, whether its
 *  own moves, and the class archive whose records it plays */
const ARCHIVES = new Map();
for (const [num, look] of Object.entries(LOOKS.looks ?? {})) {
  ARCHIVES.set(Number(num), { look, own: false, base: Number(num) });
  ARCHIVES.set(forgeMovesArchive(Number(num)), { look, own: true, base: Number(num) });
}

/** A dressed look's archive (forgeDressed.js): its records, or `own` its forge moves, posed as that look's body is.
 *  @param {number} archive @param {any} look @param {boolean} own */
export function addForgeArchive(archive, look, own) {
  ARCHIVES.set(archive, { look, own, base: look.base });
}

/** Whether the forge draws an archive's pictures (a class archive's or its own). @param {number} archive */
export const isForgeArchive = (archive) => ARCHIVES.has(archive);

/** A forge frame's points: `pts` four numbers a point (across and down the picture, its depth, 1 hidden), `w` by `h`
 *  the picture, `mpp` its metres a pixel (`metresWide` over `w`), `flip` as drawn, `scale` its crown over the rest
 *  pose's, `view` the forge's view, `rootX` and `rootY` its painted feet, `depth` its body's depth (forgeDepth.js, null
 *  until built) - or null with none drawn or its table unread. The frame's own answer, refilled each call: a keeper
 *  copies it. @param {number} archive @param {number} record @param {number} frame @param {number} metresWide
 *  @param {boolean} flip */
export function forgeFramePoints(archive, record, frame, metresWide, flip = false, looks = LOOKS, read = readTable) {
  const at = ARCHIVES.get(archive);
  if (!at) return null;
  let frames = framesOf.get(archive);
  if (!frames) framesOf.set(archive, (frames = new Map()));
  const slot = record * 256 + frame;
  let got = frames.get(slot);
  if (!got) {
    got = framePoints(at, record, frame, looks, read);
    if (!got) return null;   // its body's table not read yet: asked again next time
    if (got.settled) frames.set(slot, got);
  }
  const mpp = Math.abs(metresWide) / got.w;
  if (!(mpp > 0)) return null;
  const answer = got.out;   // the frame's own answer, filled in place: the draw path allocates nothing
  answer.mpp = mpp;
  answer.flip = !!flip;
  answer.scale = got.standPx > 0 ? (got.standPx * mpp) / REST_CROWN_M : 1;
  answer.depth = depthKept(archive, record, frame);   // the body's depth at each pixel, once the frame is built
  return answer;
}

/** @type {Map<number, Map<number, any>>} each archive's frames' points as the picture lays them, once worked out */
const framesOf = new Map();

/** A frame's points laid on its picture (its canvas's pixels), its picture's size and its body's standing crown (px). */
function framePoints(/** @type {any} */ at, /** @type {number} */ record, /** @type {number} */ frame, /** @type {any} */ looks, /** @type {any} */ read) {
  const rec = (at.own ? at.look.own : at.look.records)?.[record];
  if (!rec) return null;
  const table = forgePointsTable(at.look.body, read);
  const anim = table?.anims?.[rec.anim];
  // a person's own record on a class record's canvas stands as that record does (forgeLayers.js ownOnRecord)
  const onRecord = at.own ? ownOnRecord(at.look, rec, looks) : rec, stacked = lookAs(at.look, rec);
  const keyed = onRecord ? rec.keys?.[frame] ?? frame : frame;
  const got = anim?.views?.[rec.view]?.[keyed];
  if (!got) return null;
  // the picture: a class record's forge canvas with its root at its place; the forge's own records are the look's cell
  const grown = onRecord ? recordCanvas(looks, at.base, at.own ? rec.record : record, onRecord) : null;
  const known = grown ? recordLift(stacked, onRecord, keyed, looks) : 0;   // its soles on the bottom row
  const lift = known ?? 0;   // its body not read yet: as fitted, and asked again next time
  const { cell, root } = grown ? { cell: grown.canvas, root: grown.place } : lookCell(stacked, rec.anim, looks);
  const [width, height] = cell, dx = anim.root[0] - root[0], dy = anim.root[1] - root[1] - lift;
  const pts = new Float32Array(got.length * 4);
  got.forEach((/** @type {number[]} */ point, /** @type {number} */ i) => {
    pts[i * 4] = point[0] - dx;
    pts[i * 4 + 1] = point[1] - dy;
    pts[i * 4 + 2] = point[2];
    pts[i * 4 + 3] = point[3];
  });
  const stand = table.anims.idle?.views?.[0]?.[0], crown = Math.max(0, table.points?.indexOf('crown') ?? 1);
  const standPx = stand ? table.anims.idle.root[1] - stand[crown][1] : 0;
  return { w: width, standPx, settled: known != null,
    out: { pts, w: width, h: height, mpp: 0, flip: false, scale: 1, view: rec.view ?? 0, rootX: root[0], rootY: root[1] + lift, depth: null } };   // the painted feet, lifted with the soles
}
