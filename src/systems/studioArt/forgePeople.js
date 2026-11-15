// @ts-check
// THE PLAYERS IN WHAT THEY WEAR. The player's own sprite and every other player's are dressed as a class foe is
// (forgeDressed.js), on the class body whose records fit the right hand: the Archer's for a bow or a crossbow, the
// Mage's for a staff, the Warrior's for anything else. Each class's archive is its EnemyBasics row's, in the person's
// own body. DFU draws no player in the world, so this is the game's own; the looks are the forge's class looks.
import LOOKS from './forgeLooks.json' with { type: 'json' };
import { ENEMY_BASICS } from '../../characters/enemy/enemyBasics.js';
import { MOBILE_TYPES } from '../../characters/mobile/mobileTypes.js';
import { EQUIP_SLOTS } from '../equip.js';
import { RACES } from '../races.js';
import { forgeBowLayerOf } from './forgeBows.js';
import { forgeCrossbowLayerOf } from './forgeCrossbows.js';
import { forgeStaffLayerOf } from './forgeStaffs.js';
import { dressedArchive } from './forgeDressed.js';
import { personDressLook, leadSlots, pairedBlades } from './forgePersonLook.js';
import { forgeRaceOf } from './forgeRaces.js';
import { forgeArtOn, studioForgeStrips, studioGeneration } from './studioArt.js';
import { addVendorTextures, preloadTextureArchive } from '../textureReplacement.js';

/** The class a person is drawn as, by the item in their right hand: its body holds that weapon in every record. */
export function personClassOf(/** @type {any} */ right) {
  if (forgeBowLayerOf(right) || forgeCrossbowLayerOf(right)) return MOBILE_TYPES.Archer;
  if (forgeStaffLayerOf(right)) return MOBILE_TYPES.Mage;
  return MOBILE_TYPES.Warrior;
}

/** The class archive a person's look is drawn on: their class's in their body, or null where the forge has no look of
 *  it in that body. @param {string | null | undefined} gender @param {any} right */
export function personBase(gender, right, looks = LOOKS) {
  const female = gender === 'female';
  const row = /** @type {any} */ (ENEMY_BASICS)[personClassOf(right)];
  const base = female ? row?.femaleTexture : row?.maleTexture;
  return /** @type {any} */ (looks).looks?.[base]?.body === (female ? 'female' : 'male') ? base : null;
}

/**
 * A person's dressed archive (forgePersonLook.js): `slots` (an equip table's) worn on their base, in their body and race
 * (a name or an id), the hand in use (`lead`, 'L' or 'R') drawn as the right, two weapons held as a pair (`paired`), a
 * torch lit (`torch`); in the saddle (`mounted`) on a horse in coat `coat`; on a bench wagon's bench (`seated`). Answers
 * `{ archive, base, mobileType, gender }`, or null with the forge's art off, its strips not installed, the look not
 * whole, or every archive taken. @param {{ gender?: string | null, race?: string | number | null, face?: number | null,
 *   slots?: any, lead?: string, paired?: boolean, mounted?: boolean, coat?: number, seated?: boolean, torch?: boolean }} person
 */
export function personArchive(person, { on = forgeArtOn, strips = studioForgeStrips(), register = addVendorTextures, looks = LOOKS } = {}) {
  if (!person || !on()) return null;
  // a pair of blades plays the twin moves as it stands; any other pair turns to the hand that struck
  const slots = person.paired && pairedBlades(person.slots) ? person.slots : leadSlots(person.slots, person.lead);
  const right = slots?.[EQUIP_SLOTS.RightHand] ?? null;
  const base = personBase(person.gender, right, looks);
  if (base == null) return null;
  const raceId = typeof person.race === 'string' ? RACES[/** @type {keyof typeof RACES} */ (person.race)] : person.race;
  const look = personDressLook(base, slots, { race: forgeRaceOf(raceId), face: person.face ?? null, paired: !!person.paired,
    mounted: !!person.mounted, coat: person.coat ?? 0, seated: !!person.seated, torch: !!person.torch, looks,
    listed: strips?.listed ?? null });
  const archive = look ? dressedArchive(look, { strips, register, looks }) : null;
  return archive == null ? null : { archive, base, mobileType: personClassOf(right), gender: person.gender === 'female' ? 'female' : 'male' };
}

/** A person's look composed whole before it is shown: its records and its own moves beside them (the weapon worn, the
 *  saddle's), so none of them blinks in on first sight. Answers how many pictures it composed. @param {{ archive: number }} got */
export const composeDressed = (got, preload = preloadTextureArchive) =>
  Promise.all([preload(got.archive), preload(got.archive + 1)]).then(([a, b]) => a + b);

/** What a person's look is drawn from: their body, race, face and each piece worn, as one string. @param {any} person */
export function personKey(person) {
  if (!person) return '';
  let out = `${person.gender}|${person.race}|${person.face ?? ''}|${person.lead ?? ''}${person.paired ? '2' : ''}|${person.mounted ? `m${person.coat ?? 0}` : ''}${person.seated ? 's' : ''}${person.torch ? '|t' : ''}`;
  const slots = person.slots ?? [];
  for (let slot = 0; slot < slots.length; slot++) {
    const item = slots[slot];
    // a Gilded finish and a guild's set are drawn as layers of their own (forgeGuns.js, forgeWardrobe.js armourSet)
    if (item) out += `|${slot}:${item.templateIndex}:${item.material ?? ''}:${item.dye ?? ''}:${item.variant ?? ''}${item.rarity === 'gilded' ? ':g' : ''}${item.set != null ? `:s${item.set}` : ''}`;
  }
  return out;
}

/** A dressing's key: the kit's, the switch's and the studio's registrations, so turning the art on or off, or strips
 *  landing late, asks again. @param {any} person @param {string} [kit] */
export const dressingKey = (person, kit = personKey(person)) => `${forgeArtOn() ? 1 : 0}:${studioGeneration()}:${kit}`;

/**
 * One person's dressed look as their kit changes. `step(person, key)` once a frame asks for the look when the key
 * moves and composes it (`compose(got)`, its answer kept as `made`, null a failure). `shown()` is the look composed
 * last: it stands while the next composes, so nobody is drawn from an archive with nothing in it, and goes once the
 * kit has no look. `hold(archives)` is told what it draws or composes, and with `keep` past one the looks it showed
 * just before, so a pair that turns between two hands keeps both composed. `step` answers whether `shown()` changed.
 * @param {{ compose: (got: any) => any, hold?: (archives: number[]) => void, archiveOf?: (person: any) => any, keep?: number }} o
 */
export function createDressing({ compose, hold = () => {}, archiveOf = personArchive, keep = 1 }) {
  let key = /** @type {string | null} */ (null), moved = false, holding = '';
  let shown = /** @type {any} */ (null), next = /** @type {any} */ (null);
  /** @type {number[]} the looks shown last, newest first */
  let recent = [];
  const held = () => {
    if (shown && recent[0] !== shown.archive) recent = [shown.archive, ...recent.filter((a) => a !== shown.archive)].slice(0, Math.max(1, keep));
    if (!shown && !next) recent = [];   // a kit with no look lets every one go
    const archives = [...new Set([shown?.archive, next?.archive, ...recent].filter((archive) => archive != null))];
    if (archives.join() === holding) return;   // told only of a change
    holding = archives.join();
    hold(archives);
  };
  function start(/** @type {any} */ got) {
    next = got;
    held();
    const settle = (/** @type {any} */ made) => {
      if (next !== got) return;
      next = null;
      if (made != null) { shown = { ...got, made }; moved = true; }
      held();
    };
    Promise.resolve().then(() => compose(got)).then(settle, () => settle(null));
  }
  return {
    step(/** @type {any} */ person, at = dressingKey(person)) {
      if (at !== key) {
        key = at;
        const got = person ? archiveOf(person) : null;
        if (!got) {
          next = null;
          if (shown) { shown = null; moved = true; }
          held();
        } else if (got.archive === shown?.archive) { next = null; held(); }
        else if (got.archive !== next?.archive) start(got);
      }
      const was = moved;
      moved = false;
      return was;
    },
    shown: () => shown,
    /** Let it all go: nothing is drawn or composed for this person any more. */
    drop() { key = null; next = null; shown = null; recent = []; held(); },
  };
}
