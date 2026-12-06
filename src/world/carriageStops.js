// @ts-check
// CARRIAGE STOPS: a coaching stand outside every city gate - the carriage, two horses and a driver. A walled city's
// gates are four gate blocks, WALLAA08 to WALLAA11, in whichever layout serves them: Daggerfall's own, or Beautiful
// Cities' gates and its composites on them (`WALLAA08.FARMAA00`). The stand is a world-data layer laid onto every such
// file served, and onto Daggerfall's own block where none is. Cities past the Bay and the capitals move the same stand
// to clear ground at their own gates (world/townWalls.js gateFurniture, world/capitalCarriages.js). It is laid out in
// its gate's frame: `along` the wall, positive to a traveller's right walking out, and `out`, positive away from town.

import { registerWorldDataLayer } from '../formats/worldData/worldDataReplacement.js';
import { isWallCarrier } from './townShape.js';
import { WAGON_MODEL_ID, HITCHED_HORSE_LOCAL_Z } from '../systems/horse/horseCartLaw.js';
import { CARRIAGE_DRIVERS_FACTION_ID, CARRIAGE_DRIVER_FLAT } from '../systems/travel/carriageDriver.js';
import { blockMetresToRecord, frameToPlane, rotationFacing } from './rmbRecordSpace.js';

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

/** Daggerfall's sprites the stand is dressed with: its two horses (TEXTURE.201 records 0 and 1), three street fixtures
 *  (TEXTURE.212: the arrow-board road sign, a hay pile, a water pump) and a lantern post (TEXTURE.210). */
export const STOP_SPRITES = Object.freeze({
  brownHorse: Object.freeze({ archive: 201, record: 0 }),
  greyHorse: Object.freeze({ archive: 201, record: 1 }),
  roadSign: Object.freeze({ archive: 212, record: 6 }),
  hay: Object.freeze({ archive: 212, record: 1 }),
  waterPump: Object.freeze({ archive: 212, record: 8 }),
  lanternPost: Object.freeze({ archive: 210, record: 29 }),
});
/** The stand on the road's left, [along, out] metres from the gate: the carriage facing out with its horse between the
 *  shafts (the wagon's own hitch, systems/horse/horseCartLaw.js) and the driver beside it on the road's side; the road
 *  sign and a lantern by the road; beyond the carriage a second horse at the hay, and a pump. Clear of every model and
 *  flat in all 60 gate files (test/world/carriagestops.test.js, with the game's files). */
export const STOP_LAYOUT = Object.freeze({
  carriage: Object.freeze([-7.5, 9]),
  horse: Object.freeze([-7.5, 9 + HITCHED_HORSE_LOCAL_Z]),
  driver: Object.freeze([-5.4, 7.6]),
  roadSign: Object.freeze([-4.2, 12.6]),
  lanternPost: Object.freeze([-4.4, 6]),
  hay: Object.freeze([-10.5, 10.4]),
  secondHorse: Object.freeze([-10.7, 8.2]),
  waterPump: Object.freeze([-10.3, 12.6]),
});
/** Beautiful Cities' two gate-and-tavern composites whose tavern or stable stands left of the road: the stop stands on
 *  the right there. */
export const RIGHT_SIDE_GATE_FILES = Object.freeze(
  new Set(['WALLAA09.TVRNAS01.RMB.json', 'WALLAA10.TVRNAS00.RMB.json']),
);
/** Beautiful Cities' gate-and-tavern composites whose tavern, stable or lantern stands close behind the stand: there it
 *  is compact - the carriage, its horse, the driver, the road sign and the lantern, without the hay, horse and pump. */
export const COMPACT_GATE_FILES = Object.freeze(
  new Set(['WALLAA08.TVRNBS01.RMB.json', 'WALLAA09.TVRNAS01.RMB.json', 'WALLAA09.TVRNBS01.RMB.json']),
);

/** The carriage record's height: model 41214's wheels reach 0.86 m under its origin, so its origin stands that far
 *  up, past the props' own offset (world/rmbLayout.js PROPS_OFFSET_Y). */
const CARRIAGE_RECORD_Y = -38;
/** A sprite's height, as Daggerfall's own blocks stand their horses and people. */
const FLAT_RECORD_Y = -4;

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
 * The stop's records for gate block `gateName` ('WALLAA08' or 'WALLAA08.RMB'), in the block's own coordinates and
 * DFU's world-data shape: `{ Misc3dObjectRecords, MiscFlatObjectRecords }`, or null for a name that is no gate.
 * `rightSide` mirrors the stand to the road's right; `compact` leaves out the hay, the second horse and the pump.
 * @param {string} gateName @param {{ rightSide?: boolean, compact?: boolean }} [options]
 */
export function stopRecords(gateName, { rightSide = false, compact = false } = {}) {
  const gate = String(gateName ?? '')
    .toUpperCase()
    .replace(/\.RMB$/, '');
  const frame = GATE_FRAMES[/** @type {keyof typeof GATE_FRAMES} */ (gate)];
  if (!frame) return null;
  const sideSign = rightSide ? -1 : 1;
  const facingOutRotation = rotationFacing(frame.out); // the carriage faces out of town
  /** A sprite record at `pointInFrame`; a non-zero `factionId` makes it a person who can be talked to. */
  const flatRecord = (
    /** @type {readonly number[]} */ pointInFrame,
    /** @type {{ archive: number, record: number }} */ sprite,
    factionId = 0,
  ) => ({
    Position: 0,
    ...recordCoordinates(frame, pointInFrame, sideSign),
    YPos: FLAT_RECORD_Y,
    TextureArchive: sprite.archive,
    TextureRecord: sprite.record,
    FactionID: factionId,
    Flags: 0,
  });
  return {
    Misc3dObjectRecords: [
      {
        ModelId: String(WAGON_MODEL_ID),
        ModelIdNum: WAGON_MODEL_ID,
        ObjectType: 0,
        ...recordCoordinates(frame, STOP_LAYOUT.carriage, sideSign),
        YPos: CARRIAGE_RECORD_Y,
        XScale: 1,
        YScale: 1,
        ZScale: 1,
        XRotation: 0,
        YRotation: facingOutRotation,
        ZRotation: 0,
      },
    ],
    MiscFlatObjectRecords: [
      flatRecord(STOP_LAYOUT.horse, STOP_SPRITES.brownHorse),
      flatRecord(STOP_LAYOUT.driver, CARRIAGE_DRIVER_FLAT, CARRIAGE_DRIVERS_FACTION_ID),
      flatRecord(STOP_LAYOUT.roadSign, STOP_SPRITES.roadSign),
      flatRecord(STOP_LAYOUT.lanternPost, STOP_SPRITES.lanternPost),
      ...(compact
        ? []
        : [
            flatRecord(STOP_LAYOUT.hay, STOP_SPRITES.hay),
            flatRecord(STOP_LAYOUT.secondHorse, STOP_SPRITES.greyHorse),
            flatRecord(STOP_LAYOUT.waterPump, STOP_SPRITES.waterPump),
          ]),
    ],
  };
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
