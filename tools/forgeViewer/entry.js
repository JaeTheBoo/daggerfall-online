// The forge viewer's game half: the compositor and the wardrobe's rules exactly as the game runs them, bundled into the
// viewer page (tools/forgeViewer/build.mjs). The page hands it strips out of its packed sheets and a look built from
// what is equipped; nothing here is the viewer's own.
import { composeFrame, layersOf, lookCell, layerPath, beastBodyOf, LAYER_DIR } from '../../src/systems/studioArt/forgeLayers.js';
import { wornLook, garmentsOf, GARMENTS_OF_TEMPLATE, ARMOUR_PIECE } from '../../src/systems/studioArt/forgeWardrobe.js';
import { setDfLookPalette } from '../../src/world/dfLook.js';
import { DYE_COLORS } from '../../src/characters/dyes.js';
import { EQUIP_SLOTS } from '../../src/characters/paperdoll/paperdoll.js';
import { GUILD_SETS } from '../../src/systems/guildSets.js';
import LOOKS from '../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { forgeStaffDye } from '../../src/systems/studioArt/forgeStaffs.js';
import { forgeBowDye } from '../../src/systems/studioArt/forgeBows.js';

/** Lays the palette on (256 colours, flat RGB), so dyes and the palette snap read as the game's. @param {number[]} rgb */
function setPalette(rgb) {
  setDfLookPalette({ getRed: (i) => rgb[i * 3], getGreen: (i) => rgb[i * 3 + 1], getBlue: (i) => rgb[i * 3 + 2] });
}

globalThis.Forge = { composeFrame, layersOf, lookCell, layerPath, beastBodyOf, LAYER_DIR, wornLook, garmentsOf,
  GARMENTS_OF_TEMPLATE, ARMOUR_PIECE, DYE_COLORS, EQUIP_SLOTS, GUILD_SETS, LOOKS, setPalette, forgeStaffDye, forgeBowDye };
