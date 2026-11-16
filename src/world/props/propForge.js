// @ts-check
// THE PROP FORGE: Daggerfall Online's own props, made in code, standing where each of Daggerfall's pieces stood - under its
// model id, so a room, a container, a seat, a door and a tooltip read it as they read the classic one - fitted to the
// box the classic piece filled (propTable.js) and dressed in the pictures it wore. Its shape is its family's, never the
// classic model's: a family builds from the box, the side it stands against, its pictures and its doors alone.
import { registerCustomModel, hasCustomModel } from '../customModels.js';
import { FURNITURE } from '../interior/fabricInteriorKit.js';
import { PROP_TABLE } from './propTable.js';
import { PROP_ROLES } from './propRoles.js';
import { propParts, boxFrame, towardDoor, PROP_WOOD, PROP_TEXELS_M } from './propParts.js';
import { withDoors, DOOR_FRAME_M } from './propDoors.js';
import { HOME_FAMILIES, PROP_SEAT_M } from './propFamiliesHome.js';
import { INDOOR_FAMILIES } from './propFamiliesIndoor.js';
import { OUTDOOR_FAMILIES } from './propFamiliesOutdoor.js';
import { GRAVE_FAMILIES } from './propFamiliesGrave.js';

export { PROP_ROLES, PROP_WOOD, PROP_TEXELS_M, PROP_SEAT_M, DOOR_FRAME_M };

/** Every family, by name. */
export const PROP_FAMILIES = Object.freeze({
  ...HOME_FAMILIES,
  ...INDOOR_FAMILIES,
  ...OUTDOOR_FAMILIES,
  ...GRAVE_FAMILIES,
});

/**
 * THE PIECE'S MODEL (renderer.createMesh's shape, and the collider's): its family's parts in its box, in its pictures,
 * its front turned to its door, or away from the side the interior kit says it stands against; its doors kept. Null for
 * an id the Prop Forge does not stand. Pure.
 * @param {number} id
 */
export function propModel(id) {
  const role = PROP_ROLES[/** @type {keyof typeof PROP_ROLES} */ (id)],
    measure = PROP_TABLE[id];
  if (!role || !measure) return null;
  const parts = propParts();
  const fit = boxFrame(measure);
  // A piece built from its measured outline, parts, bend or radii stands in the classic's own frame, never turned.
  const view =
    measure.outline || measure.parts || measure.bend || measure.radial
      ? { add: parts, fit, doors: measure.doors ?? [] }
      : measure.doors?.length
        ? towardDoor(parts, fit, measure.doors)
        : { add: FURNITURE[id]?.[5] === '+z' ? parts.mirror(fit.z0 + fit.z1) : parts, fit, doors: [] };
  const looks = /** @type {any} */ (measure.looks.length ? measure.looks : [PROP_WOOD]);
  PROP_FAMILIES[role](view.add, view.fit, looks, { ...measure, doors: view.doors }, id);
  return withDoors(parts.model(), measure, fit);
}

/** Every piece the Prop Forge stands, on the custom-model door the pipeline asks before ARCH3D, each registered where
 *  the door holds none (once, and again after the door is cleared); its pictures swapped by the climate as the
 *  classic piece's were. */
export function registerPropModels() {
  for (const id of Object.keys(PROP_TABLE).map(Number))
    if (PROP_ROLES[/** @type {keyof typeof PROP_ROLES} */ (id)] && !hasCustomModel(id))
      registerCustomModel(id, () => propModel(id));
}
