// @ts-check
// CARRIAGE STOPS: a caravan stand outside every city gate - the game's own Caravan with its team of two in front and
// a driver at its front. A walled city's gates are four gate blocks, WALLAA08 to WALLAA11, in whichever layout serves
// them: Daggerfall's own, or Beautiful Cities' gates and its composites on them (`WALLAA08.FARMAA00`). The stand is a
// world-data layer laid onto every such file served, and onto Daggerfall's own block where none is. Cities past the
// Bay and the capitals move the same stand to clear ground at their own gates (world/townWalls.js gateFurniture,
// world/capitalCarriages.js). It is laid out in its gate's frame: `along` the wall, positive to a traveller's right
// walking out, and `out`, positive away from town.

import { registerWorldDataLayer } from '../formats/worldData/worldDataReplacement.js';
import { isWallCarrier } from './townShape.js';
import { WAGON_KINDS } from '../systems/wagon/wagonKinds.js';
import { MEASURED, TEAM } from './wagonMeasures.js';
import { CARRIAGE_DRIVERS_FACTION_ID, carriageDriverFlatOf } from '../systems/travel/carriageDriver.js';
import { blockMetresToRecord, frameToPlane, rotationFacing, placedHeadingPosition } from './rmbRecordSpace.js';

/** A gate block's file on the door, its gate the name's first part: `WALLAA08.RMB.json`, `WALLAA08.FARMAA00.RMB.json`. */
export const CARRIAGE_GATE_FILE = /^(WALLAA(?:08|09|10|11))(?:\.[A-Z0-9]+)?\.RMB\.json$/;
/** Each gate block's frame, measured on Daggerfall's blocks: the gate model's (446) origin in the block's own metres
 *  (x east, z north) and its outward normal. */
export const GATE_FRAMES = Object.freeze({
  WALLAA08: Object.freeze({ at: Object.freeze([38.4, 11.2]), out: Object.freeze([0, 1]) }),
  WALLAA09: Object.freeze({ at: Object.freeze([11.2, 64]), out: Object.freeze([1, 0]) }),
  WALLAA10: Object.freeze({ at: Object.freeze([38.4, 91.2]), out: Object.freeze([0, -1]) }),
  WALLAA11: Object.freeze({ at: Object.freeze([91.2, 38.4]), out: Object.freeze([-1, 0]) }),
});

/** The stand's caravan: the game's own Caravan model (world/carriageCaravanModel.js registers it under the id its
 *  picture is drawn by), its origin on the ground under its rear axle. */
export const STAND_CARAVAN = WAGON_KINDS.caravan;
/** Daggerfall's sprites the stand is dressed with: the team's horse (TEXTURE.201 record 0), three street fixtures
 *  (TEXTURE.212: the arrow-board road sign, a hay pile, a water pump) and a lantern post (TEXTURE.210). */
export const STOP_SPRITES = Object.freeze({
  teamHorse: Object.freeze({ archive: 201, record: 0 }),
  roadSign: Object.freeze({ archive: 212, record: 6 }),
  hay: Object.freeze({ archive: 212, record: 1 }),
  waterPump: Object.freeze({ archive: 212, record: 8 }),
  lanternPost: Object.freeze({ archive: 210, record: 29 }),
});
/** Where the caravan's rear axle stands, [along, out] metres from the gate: clear of the gate's towers behind it. */
const CARAVAN_AT = Object.freeze([-7.5, 6.8]);
/** How far beyond the caravan's side its driver stands, metres. */
const DRIVER_OFF_SIDE = 0.9;
/** How far ahead of the rear axle the driver stands: beside the front bench. */
const DRIVER_AHEAD = 5.5;
/** The stand on the road's left, [along, out] metres from the gate: the caravan facing out; its two horses before it,
 *  either side of its pole at its hitch (systems/wagon/wagonKinds.js, world/wagonMeasures.js TEAM); the driver beside
 *  its front on the road's side; the road sign and a lantern by the road, short of the gate's start marker further out
 *  (an arrival lands there); the hay and a pump on its far side. Clear of every model and flat in all 60 gate files
 *  (test/world/carriagestops.test.js, with the game's files). */
export const STOP_LAYOUT = Object.freeze({
  caravan: CARAVAN_AT,
  leftHorse: Object.freeze([CARAVAN_AT[0] - TEAM.side, CARAVAN_AT[1] + STAND_CARAVAN.hitch]),
  rightHorse: Object.freeze([CARAVAN_AT[0] + TEAM.side, CARAVAN_AT[1] + STAND_CARAVAN.hitch]),
  driver: Object.freeze([CARAVAN_AT[0] + MEASURED.caravan.sideX + DRIVER_OFF_SIDE, CARAVAN_AT[1] + DRIVER_AHEAD]),
  roadSign: Object.freeze([-4.2, 9.8]),
  lanternPost: Object.freeze([-4.4, 7.2]),
  hay: Object.freeze([-10.9, 10.8]),
  waterPump: Object.freeze([-10.7, 13.2]),
});
/** Beautiful Cities' gate-and-tavern composites whose tavern, stable or own road sign stands left of the road: the
 *  stand stands on the right there. */
export const RIGHT_SIDE_GATE_FILES = Object.freeze(
  new Set([
    'WALLAA08.TVRNBS02.RMB.json',
    'WALLAA09.TVRNAS01.RMB.json',
    'WALLAA10.TVRNAS00.RMB.json',
    'WALLAA10.TVRNAS02.RMB.json',
  ]),
);
/** Beautiful Cities' gate-and-tavern composites whose tavern, stable or lantern stands close beyond the stand: there it
 *  is compact - the caravan, its team, the driver, the road sign and the lantern, without the hay and the pump. */
export const COMPACT_GATE_FILES = Object.freeze(
  new Set(['WALLAA08.TVRNBS01.RMB.json', 'WALLAA09.TVRNAS01.RMB.json', 'WALLAA09.TVRNBS01.RMB.json']),
);

/** A record's height that stands its origin on the ground: a misc model sits PROPS_OFFSET_Y under its record
 *  (world/rmbLayout.js), and the caravan's origin is on the ground under its wheels; a sprite stands as Daggerfall's
 *  own blocks stand their horses and people. */
const GROUND_RECORD_Y = -4;

/**
 * A point of a gate's frame as the block's own record coordinates (`XPos`, `ZPos`).
 * @param {import('./rmbRecordSpace.js').GateFrame} frame the gate's origin and outward normal, in the block's metres
 * @param {readonly number[]} pointInFrame [along, out] metres, laid out on the road's left
 * @param {number} sideSign 1 to stand it as laid out (the road's left), -1 to mirror it to the road's right
 */
function recordCoordinates(frame, pointInFrame, sideSign) {
  const [alongAsLaidOut, outFromGate] = pointInFrame;
  return blockMetresToRecord(...frameToPlane(frame, sideSign * alongAsLaidOut, outFromGate));
}

/**
 * The stand's records for gate block `gateName` ('WALLAA08' or 'WALLAA08.RMB'), in the block's own coordinates and
 * DFU's world-data shape: `{ Misc3dObjectRecords, MiscFlatObjectRecords }`, or null for a name that is no gate.
 * `rightSide` mirrors the stand to the road's right; `compact` leaves out the hay and the pump.
 * @param {string} gateName @param {{ rightSide?: boolean, compact?: boolean }} [options]
 */
export function stopRecords(gateName, { rightSide = false, compact = false } = {}) {
  const gate = String(gateName ?? '')
    .toUpperCase()
    .replace(/\.RMB$/, '');
  const frame = GATE_FRAMES[/** @type {keyof typeof GATE_FRAMES} */ (gate)];
  if (!frame) return null;
  const sideSign = rightSide ? -1 : 1;
  const facingOutRotation = rotationFacing(frame.out); // the caravan and its team face out of town
  /** A sprite record at `pointInFrame`: a non-zero `factionId` makes it a person who can be talked to, and a team horse
   *  carries its heading in its Position (world/rmbRecordSpace.js) so its 3D horse faces the way it pulls. */
  const flatRecord = (
    /** @type {readonly number[]} */ pointInFrame,
    /** @type {{ archive: number, record: number }} */ sprite,
    { factionId = 0, faceOut = false } = {},
  ) => ({
    Position: faceOut ? placedHeadingPosition(facingOutRotation) : 0,
    ...recordCoordinates(frame, pointInFrame, sideSign),
    YPos: GROUND_RECORD_Y,
    TextureArchive: sprite.archive,
    TextureRecord: sprite.record,
    FactionID: factionId,
    Flags: 0,
  });
  return {
    Misc3dObjectRecords: [
      {
        ModelId: String(STAND_CARAVAN.icon),
        ModelIdNum: STAND_CARAVAN.icon,
        ObjectType: 0,
        ...recordCoordinates(frame, STOP_LAYOUT.caravan, sideSign),
        YPos: GROUND_RECORD_Y,
        XScale: 1,
        YScale: 1,
        ZScale: 1,
        XRotation: 0,
        YRotation: facingOutRotation,
        ZRotation: 0,
      },
    ],
    MiscFlatObjectRecords: [
      flatRecord(STOP_LAYOUT.leftHorse, STOP_SPRITES.teamHorse, { faceOut: true }),
      flatRecord(STOP_LAYOUT.rightHorse, STOP_SPRITES.teamHorse, { faceOut: true }),
      flatRecord(STOP_LAYOUT.driver, carriageDriverFlatOf(gate), { factionId: CARRIAGE_DRIVERS_FACTION_ID }),
      flatRecord(STOP_LAYOUT.roadSign, STOP_SPRITES.roadSign),
      flatRecord(STOP_LAYOUT.lanternPost, STOP_SPRITES.lanternPost),
      ...(compact
        ? []
        : [flatRecord(STOP_LAYOUT.hay, STOP_SPRITES.hay), flatRecord(STOP_LAYOUT.waterPump, STOP_SPRITES.waterPump)]),
    ],
  };
}

/** How far a long model's clearance reaches past its own side, metres, as a short one's (world/townWalls.js
 *  GATE_CLEAR.model, 2.4 m round a 3.7 m wagon's middle) less that wagon's half width. */
const LONG_MODEL_MARGIN = 0.4;
/** How many points along a long model's length its clearance is asked at. */
const LONG_MODEL_PROBES = 4;
/**
 * Where a placed record's clearance is asked, for a city past the Bay or a capital moving the stand to clear ground:
 * `[dx, dz, reach]` offsets in the block's metres from the record's place, with the reach each needs. A model as long
 * as the stand's caravan is asked at points along its length, its half width and a margin round each; any other record
 * at its place alone (`reach` null: the caller's own reach for it).
 * @param {any} record a record in DFU's world-data shape
 * @returns {Array<[number, number, number | null]>}
 */
export function clearanceProbesOf(record) {
  if (record?.ModelIdNum !== STAND_CARAVAN.icon) return [[0, 0, null]];
  const { rearZ, frontZ, sideX } = MEASURED.caravan;
  const heading = (-(record.YRotation ?? 0) * Math.PI) / 1024; // DFU turns a record by -YRotation, 2048 a turn
  const [forwardX, forwardZ] = [Math.sin(heading), Math.cos(heading)];
  const step = (frontZ - rearZ) / LONG_MODEL_PROBES;
  const reach = Math.hypot(sideX, step / 2) + LONG_MODEL_MARGIN;
  return Array.from({ length: LONG_MODEL_PROBES }, (_, index) => {
    const along = rearZ + step * (index + 0.5);
    return /** @type {[number, number, number]} */ ([forwardX * along, forwardZ * along, reach]);
  });
}

/** The stop's records for gate `gateName` as a city past the Bay or a capital stands them at its own gate, moved there
 *  to clear ground (world/townWalls.js gateFurniture, world/capitalCarriages.js); null for a name that is no gate. */
export const carriageRecordsOf = (/** @type {string} */ gateName) => stopRecords(gateName);

/** Whether a town stands a carriage at its gate: one of its exterior blocks is a gate block, or the carrier of a wall
 *  on its outline (world/townWalls.js gateFurniture). A capital asks world/capitalCarriages.js isCarriageTown. */
export const hasCarriageGate = (/** @type {any} */ loc) =>
  (loc?.exterior?.exteriorData?.blockNames ?? []).some(
    (/** @type {any} */ name) =>
      CARRIAGE_GATE_FILE.test(`${String(name ?? '').toUpperCase()}.json`) || isWallCarrier(name),
  );

/** The served file with `records` added to its two misc arrays: a new document, the served one untouched.
 *  @param {any} json @param {{ Misc3dObjectRecords: any[], MiscFlatObjectRecords: any[] } | null} records */
export function layGateRecords(json, records) {
  const block = json?.RmbBlock;
  if (!block || !records) return json;
  const next = { ...block };
  for (const key of /** @type {const} */ (['Misc3dObjectRecords', 'MiscFlatObjectRecords'])) {
    if (!records[key]?.length) continue;
    next[key] = [...(Array.isArray(block[key]) ? block[key] : []), ...records[key].map((record) => ({ ...record }))];
  }
  return { ...json, RmbBlock: next };
}

/** The stop on the world-data door: laid onto every gate file served, and onto Daggerfall's own gate blocks. Answers
 *  whether the layer went on. */
export function installCarriageStops() {
  return registerWorldDataLayer({
    vendor: 'carriage-stops',
    onClassic: true,
    isOn: () => true,
    match: (/** @type {string} */ fileName) => CARRIAGE_GATE_FILE.test(fileName),
    apply: (/** @type {any} */ json, /** @type {string} */ fileName) =>
      layGateRecords(
        json,
        stopRecords(CARRIAGE_GATE_FILE.exec(fileName)?.[1] ?? '', {
          rightSide: RIGHT_SIDE_GATE_FILES.has(fileName),
          compact: COMPACT_GATE_FILES.has(fileName),
        }),
      ),
  });
}
