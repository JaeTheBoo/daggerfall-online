// @ts-check
// THE PORT'S OWN PICTURES IN WINTER. Daggerfall's winter is a second picture of each exterior record: a roof whole under
// snow, a wall barely touched. The port's own pictures had none, so a grown town's thatch stood bare in a white land.
// Each archive a town's or a harbour's models wear has a twin holding a winter picture for the records the snow lies
// on: a roof's, and a ground's laid on a face turned up (the capitals' top records, the paving, a harbour's yards).
// Every other record (a wall, a door, a dome's gold) keeps its picture. world/climateSwaps.js applyClimate swaps to the
// twin as Daggerfall swaps to its winter set: in winter, never in a desert. world/winterArt.js paints the twins.
import { CAPITAL_ARCHIVE, CAPITAL_WINTER_ARCHIVE, CAPITAL_ART, CAPITAL_TOP } from './capitalShapes.js';
import { URBAN_ARCHIVE, URBAN_WINTER_ARCHIVE, URBAN_KINDS, URBAN_STYLE_KEYS } from './urban/urbanRecords.js';
import { PORT_ARCHIVE, PORT_WINTER_ARCHIVE, PORT_REC } from './portRecords.js';

/** The capitals' pictures a roof wears: snow over all in winter. */
export const CAPITAL_ROOFS = Object.freeze(['roof', 'blueSlate', 'terracotta', 'hide', 'thatch', 'woodShingle', 'leaves'].map((name) => CAPITAL_ART[/** @type {keyof typeof CAPITAL_ART} */ (name)]));
/** The capitals' pictures a ground is laid in, each with its top record (CAPITAL_TOP past it): snow in patches. */
export const CAPITAL_TOPS = Object.freeze(['marble', 'wallStone', 'bridgeStone', 'rock', 'timber', 'nordStone', 'sandstone', 'mossStone', 'planterBed', 'earth'].map((name) => CAPITAL_ART[/** @type {keyof typeof CAPITAL_ART} */ (name)]));
/** The harbour's roofs - shingles, slates and the fishers' thatch - and its yards' ground: the cobbles of the light
 *  and the quarter's square, the shipyard's sawdust and the keeper's bed of greens. */
export const PORT_ROOFS = Object.freeze([PORT_REC.shingle, PORT_REC.slate, PORT_REC.thatch]);
export const PORT_GROUNDS = Object.freeze([PORT_REC.cobble, PORT_REC.sawdust, PORT_REC.greens]);
/** Each style's paving, the towns' fabric's: its setts, its flags and its cobbles. */
export const URBAN_PAVING = Object.freeze(URBAN_STYLE_KEYS.flatMap((_, k) => [URBAN_KINDS.setts, URBAN_KINDS.flags, URBAN_KINDS.cobbles].map((kind) => k * 8 + kind)));

/**
 * The winter pictures a twin holds: each its record, its law (world/winterArt.js WINTER_LAWS) and the summer record it is
 * painted from.
 * @param {number} twin CAPITAL_WINTER_ARCHIVE, URBAN_WINTER_ARCHIVE or PORT_WINTER_ARCHIVE
 * @returns {ReadonlyArray<{ record: number, law: 'roof'|'ground', from: number }>}
 */
export function winterRecords(twin) {
  if (twin === CAPITAL_WINTER_ARCHIVE) return [...CAPITAL_ROOFS.map((record) => ({ record, law: /** @type {const} */ ('roof'), from: record })), ...CAPITAL_TOPS.map((record) => ({ record: CAPITAL_TOP + record, law: /** @type {const} */ ('ground'), from: record }))];
  if (twin === URBAN_WINTER_ARCHIVE) return URBAN_PAVING.map((record) => ({ record, law: /** @type {const} */ ('ground'), from: record }));
  if (twin === PORT_WINTER_ARCHIVE) return [...PORT_ROOFS.map((record) => ({ record, law: /** @type {const} */ ('roof'), from: record })), ...PORT_GROUNDS.map((record) => ({ record, law: /** @type {const} */ ('ground'), from: record }))];
  return [];
}

/** A face turned up at least this much (its normal's y) wears its ground's top record. */
export const TOP_FACING = 0.7;
/** @type {Map<number, ReadonlyArray<number>>} */
const TOP_OF = new Map(CAPITAL_TOPS.map((record) => [record, Object.freeze([CAPITAL_ARCHIVE, CAPITAL_TOP + record])]));
/**
 * The picture a face wears: a ground stone's top record where the face turns up (TOP_FACING) - a pad, a plinth's top, a
 * wall's walk - so the snow lies there and never down the stone's sides; else its own. The port's mesh builder asks it of
 * every face where it lays tops (world/detStandIns.js MeshBuilder `tops`).
 * @param {ArrayLike<number>} tex [archive, record] @param {ArrayLike<number>} normal
 */
export const facePicture = (tex, normal) => (normal[1] > TOP_FACING && tex[0] === CAPITAL_ARCHIVE ? (TOP_OF.get(tex[1]) ?? tex) : tex);

const WINTERS = new Map([
  [CAPITAL_ARCHIVE, { twin: CAPITAL_WINTER_ARCHIVE, records: new Set(winterRecords(CAPITAL_WINTER_ARCHIVE).map((w) => w.record)) }],
  [URBAN_ARCHIVE, { twin: URBAN_WINTER_ARCHIVE, records: new Set(winterRecords(URBAN_WINTER_ARCHIVE).map((w) => w.record)) }],
  [PORT_ARCHIVE, { twin: PORT_WINTER_ARCHIVE, records: new Set(winterRecords(PORT_WINTER_ARCHIVE).map((w) => w.record)) }],
]);
/** Whether an archive is one of the port's own that winter can turn. @param {number} archive */
export const isPortWinterArchive = (archive) => WINTERS.has(archive);
/** The archive a port picture is drawn from in winter: its twin where the snow lies on it, else its own. @param {number} archive @param {number} record */
export function portWinterOf(archive, record) {
  const w = WINTERS.get(archive);
  return w && w.records.has(record) ? w.twin : archive;
}
