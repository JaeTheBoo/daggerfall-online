// @ts-check
// The casting hands' forged frames: the first-person forge's casting arm (tools/sprite-forge/specs/CAST.json), fitted
// to Daggerfall's casting hand record for record, and each element's light drawn round it (tools/sprite-forge/fpspell.py).
// A record is layers, drawn in order: the arm's garments (the sleeve under the glove, as the climbing arms wear them),
// then the element's light, already cut where the hand lies in front of it. Every element shares the hand's layers, so
// armour swaps one garment for all five. In an armour set's gauntlets the whole arm is one layer, the set's
// (tools/sprite-forge/fparmset.py), under the same light. Both hands of a cast, and the spell hand beside a weapon, draw
// them; the classic archives stay the fallback while a frame is not in.

import { CLIMB_LAYERS, CLIMB_OUTFIT } from './climbForge.js';

/** Where the frames are served from: a folder a garment and a folder an element. */
export const CAST_FORGE_DIR = 'art/cast/';

/** The arm's layers and the garment each wears unless armour says otherwise: the climbing arms', the same arm. */
export const CAST_LAYERS = CLIMB_LAYERS;
export const CAST_OUTFIT = CLIMB_OUTFIT;

/** Each element's light, by the classic element index (fpsSpellCasting.js ELEMENT_TYPES: fire, cold, poison, shock,
 *  magic). */
export const CAST_LIGHTS = Object.freeze(['fire', 'frost', 'poison', 'shock', 'magic']);

/** Each record's canvas, as CAST.json lays it: the classic casting record's size, the same for every element. */
export const CAST_RECORDS = Object.freeze(
  [
    [49, 47],
    [127, 200],
    [132, 200],
    [135, 200],
    [158, 200],
    [111, 93],
  ].map(([width, height]) => Object.freeze({ width, height })),
);

/** A layer's frame of record `r`, as served: `layer` a garment, an armour set's whole arm or an element's light. */
export const castFrameFile = (record, layer) => `${CAST_FORGE_DIR}${layer}/cast-${record}.png`;

/** The layers a record of `element` wears, drawn in this order: in `set`'s gauntlets (fistArmour.js armourSetOf's
 *  names) the set's arm and the light, else `outfit`'s garments and the light; null for an element with no light. */
export function castLayerNames(element, outfit = CAST_OUTFIT, set = null) {
  const light = CAST_LIGHTS[element];
  if (!light) return null;
  if (set) return [set, light];
  return [...CAST_LAYERS.map((layer) => outfit[layer] ?? CAST_OUTFIT[layer]), light];
}

/** Every frame of an armour set's arm, as served. */
export const castSetFiles = (set) => CAST_RECORDS.map((_, record) => castFrameFile(record, set));

/** Every forged frame the casting hands wear in `outfit`, every element's, as served. */
export const castForgeFiles = (outfit = CAST_OUTFIT) => [
  ...new Set(
    CAST_LIGHTS.flatMap((_, e) =>
      CAST_RECORDS.flatMap((_, record) => /** @type {string[]} */ (castLayerNames(e, outfit)).map((layerName) => castFrameFile(record, layerName))),
    ),
  ),
];
