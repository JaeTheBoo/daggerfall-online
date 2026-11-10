// The crossbow's numbers and nothing else, with no imports: characters/weapons.js, the inventory and the item law ask
// them, and each is upstream of the crossbow's home (systems/crossbow.js), so importing the home would close a cycle.

/** The crossbow's and its bolts' template indices, past the Hand Wraps' 563 and before 570. */
export const CROSSBOW_TEMPLATE = 564;
export const BOLT_TEMPLATE = 565;
/** Their art archives: their own, the same numbers. */
export const CROSSBOW_ARCHIVE = 564;
export const BOLT_ARCHIVE = 565;

/** Its damage span, held once for characters/weapons.js and the home: one-handed, so a pair is two of them, and under a
 *  Long Bow's 4-19. */
export const CROSSBOW_SPAN = Object.freeze({ min: 5, max: 16 });

/** The metals it is made in, by the material ladder's index: the owner's six, each its own model and colours. */
export const CROSSBOW_METALS = Object.freeze({ Iron: 0, Steel: 1, Silver: 2, Elven: 3, Dwarven: 4, Mithril: 5 });
const MADE = Object.values(CROSSBOW_METALS);

/** A material it is made in, kept; past them (Adamantium and up), the finest it is made in. */
export const crossbowMetal = (material) =>
  MADE.includes(material) ? material : Math.max(...MADE.filter((made) => made <= (material ?? 0)), MADE[0]);

export const isCrossbowTemplate = (templateIndex) => templateIndex === CROSSBOW_TEMPLATE;
export const isBoltTemplate = (templateIndex) => templateIndex === BOLT_TEMPLATE;

/** What a ranged weapon spends: the crossbow its bolts, anything else nothing here (the bow's Arrow stays with the bow,
 *  inventory.js). On the leaf because systems/inventory.js asks it and is upstream of the crossbow's home. */
export const ammoTemplateFor = (item) => (isCrossbowTemplate(item?.templateIndex) ? BOLT_TEMPLATE : null);

/** How far in front of the eye a bolt is born, along the ray through the drawn crossbow's tip: a little past one step of
 *  its flight and the 0.2 near plane, so it leaves the crossbow and is never born inside the viewmodel. */
export const SHOT_FORWARD = 0.5;
