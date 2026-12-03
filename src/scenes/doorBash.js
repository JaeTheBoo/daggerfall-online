// @ts-check
// A front door bashed in the street (PlayerActivate.ActivateStaticDoor's two bash arms, which the world host's
// activateStaticDoor reaches with `isBash`). The first arm, on a door not standing open, is `FailedRoll(25 - lock)`:
// a failure ends the swing, and is noticed 10 times in 100, Attempted_Breaking_And_Entering. A door that gave, or
// stood open, is noticed 10 in 100 too, Breaking_And_Entering, but a shop whose quality shows in a box defers that
// roll past the door and never makes it. Where the server holds the law and its game server runs the street, the
// server rolls both arms and tells the crime (game-server/src/seatBash.js); the page shows its answer, and no answer
// is a swing that did nothing. Elsewhere the page rolls them.
import { CRIMES } from '../systems/crimes.js';
import { shopQualityPresentation } from '../systems/buildingGreeting.js';
import { askBash, deedServed } from '../systems/deedDoor.js';
import { groupHeld } from '../net/realm/heldGroups.js';
import { deedMarkOf } from '../net/gsDeedLaw.js';
import { DEED_LOCK_MOST, bashRolled } from '../net/gsBashLaw.js';

/** Whether the server rolls a bash: it holds the law, and its game server runs the street the page stands in. */
export const bashServed = () => groupHeld('law') && deedServed();

/**
 * A bash on building door `mark` (its town's book and building key, as a picked door's lock key names it): `lock` the
 * building's lock, `opened` whether its door stood open, `shop` whether it is a shop. `noticed(crime)` is called for a
 * crime the bash was seen doing. Answers whether the door gave.
 * @param {{ lock: number, opened: boolean, shop: boolean, mark: string, noticed: (crime: number) => void, rand?: () => number }} o
 */
export async function doorBash({ lock, opened, shop, mark, noticed, rand = Math.random }) {
  const deferred = shop && shopQualityPresentation() === 'popup';
  const m = deedMarkOf(mark);
  if (m && bashServed()) {
    const lv = Math.max(0, Math.min(DEED_LOCK_MOST, Math.trunc(lock) || 0));
    const a = await askBash({ m, o: opened ? 1 : 0, lv, g: deferred ? 1 : 0 });
    if (a?.noticed) noticed(a.open ? CRIMES.Breaking_And_Entering : CRIMES.Attempted_Breaking_And_Entering);
    return a?.open === true;
  }
  const r = bashRolled(lock, opened, deferred, rand);
  if (r.crime) noticed(r.crime);
  return r.open;
}
