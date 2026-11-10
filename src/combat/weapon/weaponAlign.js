// WeaponBasics' Alignment, and nothing else.
//
// FPSWeapon.cs's three alignments (AlignLeft / AlignCenter /
// AlignRight) decide where a weapon image sits on the 320x200 surface,
// and four readers want them: fpsWeapon.js (which re-exports this, so
// its surface is unchanged and it is still the enum's front door),
// weaponWidget.js, shieldWidget.js and the crossbow's own frame
// (combat/crossbow/crossbowRig.js).
//
// It is a LEAF so that three integers cost nothing to import: the
// module they stood in reaches the CIF reader, the inventory, the dye
// tables and - through nativePanel's HUD - the Morrowind arms and a
// vendored mod's mesh folder. Nothing here imports anything.
export const ALIGN = Object.freeze({ Left: 0, Center: 1, Right: 2 });
