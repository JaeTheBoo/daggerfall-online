// The retired handheld guns: their old template numbers and what each one is now. A save, a stash, the wire and the
// account service's ledger can still carry one of these numbers, so each reader turns it into the crossbow or the bolts
// that replaced it. This leaf holds the mapping alone (the wire and the ledger read it, and keep a flat graph); the item
// itself is mended by systems/item/retireGuns.js.

import { CROSSBOW_TEMPLATE, BOLT_TEMPLATE, crossbowMetal } from './crossbowIds.js';

/**
 * The old rows, by template: what each was called and priced at (the mend moves an item's price by the difference),
 * and what it is now. The Dwarven Thunderlock and the Dwarven Pistolet are crossbows; the Dwemer Pellet is a bolt.
 */
export const RETIRED_GUN_ROWS = Object.freeze({
  560: Object.freeze({ name: 'Dwarven Thunderlock', basePrice: 480, now: CROSSBOW_TEMPLATE }),
  561: Object.freeze({ name: 'Dwemer Pellet', basePrice: 4, now: BOLT_TEMPLATE }),
  562: Object.freeze({ name: 'Dwarven Pistolet', basePrice: 260, now: CROSSBOW_TEMPLATE }),
});

/** Is this an old gun's or its shot's template? */
export const isRetiredGunTemplate = (templateIndex) => Object.hasOwn(RETIRED_GUN_ROWS, templateIndex);
/** The template an old one is now, or null for any other. */
export const retiredGunTemplate = (templateIndex) => (isRetiredGunTemplate(templateIndex) ? RETIRED_GUN_ROWS[templateIndex].now : null);
/** The material its replacement is made in: the crossbow's nearest metal (a finer one is its finest), the bolts none. */
export const retiredGunMaterial = (templateIndex, material) =>
  retiredGunTemplate(templateIndex) === BOLT_TEMPLATE ? 0 : crossbowMetal(material);

/** One worn item of a peer's look: an old gun is drawn as its crossbow, in the metal the mend gives it. */
export function retiredLookItem(it) {
  if (!it || !isRetiredGunTemplate(it.templateIndex)) return it;
  return { ...it, templateIndex: retiredGunTemplate(it.templateIndex), material: retiredGunMaterial(it.templateIndex, it.material) };
}

/** The ledger's print of a piece (`template:material`, server-account/src/judge.js ledgerPrintOf) moved by the mend: an
 *  old gun's print become its crossbow's, in the metal the mend gives it. The one move of a print this mapping makes. */
export function retiredGunPrint(was, now) {
  const [wt, wm] = String(was).split(':'),
    [nt, nm] = String(now).split(':');
  const t = Number(wt);
  if (!isRetiredGunTemplate(t) || Number(nt) !== retiredGunTemplate(t)) return false;
  return nm === String(retiredGunMaterial(t, wm === '-' ? undefined : Number(wm)));
}
