// @ts-check
// THE FORGES' MODELS: the model Daggerfall Online stands for a classic id - the Prop Forge's, the Building Forge's or the Room
// Kit's - so a model a host builds from a classic piece (a town's wall from its towers and gate, a street's fence) is
// built from Daggerfall Online's own, as the world shows it, and never reads the piece out of ARCH3D.
import { customModelFor } from './customModels.js';
import { PROP_TABLE } from './props/propTable.js';
import { BUILDING_TABLE } from './buildings/buildingTable.js';
import { KIT_TABLE } from './kit/kitTable.js';

/** Whether a forge stands this id. @param {number} id */
export const isForgedId = (id) => !!(PROP_TABLE[id] || BUILDING_TABLE[id] || KIT_TABLE[id]);

/** The forged model for `id` (the custom-model door's, built once), or null where no forge stands it or none is
 *  registered yet. @param {number} id */
export const forgedModel = (id) => (isForgedId(id) ? customModelFor(id) : null);
