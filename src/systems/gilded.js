// @ts-check
// ═══════════════════════════════════════════════════════════════════
// THE GILDED RUNG (bible/06-Systems/Gilded.md).
//
// The ladder's TOP rung (systems/loot/lootRarity.js RARITIES: rank 6, over the Artifact's 5): gold leaf, two stars for
// pips, a frame, a price. NOTHING ROLLS IT: the ladder's roll (applyRarity) takes the rolled tiers alone, so no drop,
// pile, shelf, Broker or Reforge lands on it. Each record is a STATIC ROLL - every number its record's, minted whole and
// KNOWN, never rolled, reforged, honed, socketed, imprinted or cursed (the item maker's rows sit beside them) - so the
// wire holds it to its record EXACTLY (validGildedMarks). Its lines stand at the Legendary band's top, and its power is
// the one thing nothing else has (systems/loot/lootPowers.js does them).
//
// THE RECORDS AND THEIR DROPS. Each is the last roll of a world boss's spoils, so every earlier draw stays its seed's:
// the Hourlock (a Dwarven Long Bow) off the Brass Remnant (systems/superDungeon/sdSpoils.js), the Dragonfire Oath off
// the gate's Warden (systems/gate/gateSpoils.js), the Sunken Sovereign off the Old Coil's hoard for a ship that dealt
// (systems/serpent/serpentSpoils.js), Volendrung's Echo and the Ketchmaster's Word - two Dwarven crossbows - off the
// Sky-Ketch's Tonal Warden (systems/ketch/ketchSpoils.js), and Retribution's Call off an invasion's champion. A record
// that moved to another weapon keeps its ERA: the shape a held piece was minted in, lawful as minted, never minted again
// (GILDED_ERAS, read through gildedRecordOf).
// ═══════════════════════════════════════════════════════════════════

import { WEAPON_MATERIALS, WEAPONS } from '../characters/weapons.js';
import { CROSSBOW_TEMPLATE, crossbowMetal } from '../characters/crossbowIds.js';
import { createCrossbow } from './crossbow.js'; // the Ketch's two and the crossbow eras, on the crossbow's own mint
import { createWeapon } from '../combat/enemyEquipment.js'; // GILDED2: a DFU weapon's own mint (CreateWeapon)
import { itemBaseValue } from './item/itemTemplates.js';
import { affixesWorth, validAffix, registerGildedRecords } from './loot/lootRarity.js';
import { makerLaid } from './enchanting.js'; // GILDED-MAKER: the item maker's own rows, the one kind a Gilded piece carries
import { SKILLS } from './skills.js';

/** The tier's id, as `item.rarity` wears it. */
export const GILDED = 'gilded';
/** What a Gilded piece adds to its price, over its make and its affixes - the Aetheric's 2500 five times over. */
export const GILDED_WORTH = 12500;
/** The share of the Brass Remnant's earned receipts whose spoils carry the Hourlock: one in a hundred (GILDED-RARER; it was
 *  one in fifty). */
export const GILDED_CHANCE = 1 / 100;
/** GILDED2: the share of the gate Warden's spoils that carry the Dragonfire Oath - one in two hundred and fifty (a gate every
 *  two hours; GILDED-RARER - it was one in a hundred). */
export const GATE_GILDED_CHANCE = 1 / 250;
/** GILDED2: the share of a dealing ship's serpent hoards that carry the Sunken Sovereign - one in two hundred and fifty (a
 *  serpent every four hours, a ship that stood never; GILDED-RARER - it was one in a hundred). */
export const SERPENT_GILDED_CHANCE = 1 / 250;
/** KETCH: the share of the Tonal Warden's earned receipts whose spoils carry each of the Ketch's two - Volendrung's Echo and
 *  the Ketchmaster's Word, each its own draw: one in a hundred apiece (a voyage a week, one receipt an account a voyage). */
export const KETCH_GILDED_CHANCE = 1 / 100;

/** THE HOUR TOLLS - the Hourlock's power (systems/loot/lootPowers.js does it, kind 'toll'). `every` landed shots, the last
 *  strikes `pct`% harder; `refund`: a foe it fells gives its shot back (an arrow off the bow, a bolt off the crossbow
 *  era's). Read once at import, frozen. */
export const HOUR_TOLLS = Object.freeze({
  name: 'The Hour Tolls',
  kind: 'toll',
  every: 3,
  pct: 100,
  refund: true,
  brief: 'Every 3rd hit x2; kills refund', // inside the card's row (sigilSets.js BRIEF_MAX)
  text: 'Every third shot that lands tolls the Hour and deals double damage. A kill returns the shot',
});

/** GILDED2: DRAGONFIRE - the Dragonfire Oath's power (systems/loot/lootPowers.js, kind 'dragonfire'). A landed blow on a foe of
 *  `group` burns it again for `share`% of the blow, and every OTHER foe of it within `metres` for as much - Akatosh's fire,
 *  which no Daedra resists (no element's share is taken of it). AUDIT WORLD-REWARDS B1: the struck one's burn is what
 *  reaches a body the relay runs (the gate's Warden and his host, an Elite Gate's legion) - owed to its blow's own claim,
 *  as Open Hand's second blow is (playerDoor.js oweFoe); the burst on the others reaches only the foes the world runs.
 *  Read once at import, frozen. */
export const DRAGONFIRE = Object.freeze({
  name: 'Dragonfire',
  kind: 'dragonfire',
  group: 'daedra',
  share: 33,
  metres: 3,
  brief: 'Daedra burn +33%, and all in 3m', // inside the card's row (sigilSets.js BRIEF_MAX)
  text: 'Each hit on a Daedra burns it with Dragonfire for a third of the damage, and burns every other Daedra within 3 m for the same. No Daedra resists it',
});
/** GILDED2: UNDERTOW - the Sunken Sovereign's power (systems/loot/lootPowers.js, kind 'undertow'). Each of its blows that LANDS on
 *  a foe drags it deeper: its next blows on that foe strike `pct`% harder for each landed before, up to `max`, while the
 *  tide holds - a foe it has not struck for `seconds` is let go (AUDIT WORLD-REWARDS B4: a body kept for a whole fight, a
 *  crystal of the next Reckoning, kept its stacks for good); a foe it fells gives `heal`% of my health back. Read once at
 *  import, frozen. */
export const UNDERTOW = Object.freeze({
  name: 'Undertow',
  kind: 'undertow',
  pct: 10,
  max: 5,
  seconds: 6,
  heal: 10,
  brief: '+10%/hit on a foe; kills heal', // inside the card's row (sigilSets.js BRIEF_MAX)
  text: 'Each hit drags the foe deeper: +10% damage to your next hits on it for 6 s, up to +50%. A kill heals you for 10% of your health',
});

/** KETCH: HAMMERFALL - Volendrung's Echo's power (systems/loot/lootPowers.js, kind 'hammerfall'). A shot of it that LANDS
 *  rings on: every OTHER foe within `metres` of the one it struck takes `share`% of the shot as shock - the note the Rourken
 *  strung to the Hammer's flight, struck again where it falls. Earthshaker's reach (a melee blow's) on a shot, in the
 *  shot's own element. Read once at import, frozen. */
export const HAMMERFALL = Object.freeze({
  name: 'Hammerfall',
  kind: 'hammerfall',
  share: 50,
  metres: 3.5,
  brief: 'Hits ring 50% shock within 3.5m', // inside the card's row (sigilSets.js BRIEF_MAX)
  text: 'Each shot that lands rings on: every other foe within 3.5 m of the one it struck takes half the shot as shock',
});
/** KETCH: BROADSIDE - the Ketchmaster's Word's power (systems/loot/lootPowers.js, kind 'broadside'). A shot of it that LANDS
 *  marks the foe for `seconds`: the next blow of the OTHER hand on it - a second crossbow's bolt, a blade's cut - strikes
 *  `pct`% harder, and the mark is spent. The Ketch's boarding drill: one hand calls the mark, the other answers. Read
 *  once at import, frozen. */
export const BROADSIDE = Object.freeze({
  name: 'Broadside',
  kind: 'broadside',
  pct: 60,
  seconds: 2.5,
  brief: 'Hit marks: other hand +60% on it', // inside the card's row (sigilSets.js BRIEF_MAX)
  text: 'Each shot that lands marks the foe for 2.5 s: the next blow of your other hand on it strikes 60% harder',
});

/** RETRIBUTION - Retribution's Call's power (systems/loot/lootPowers.js, kind 'brand'): every blow of it carries `flat` of
 *  `element`, a foe's resistance taken of it. Its +8 fire is the strongest flat a hit any power carries (tools/powerCeiling.mjs),
 *  a power, not a line. Read once at import, frozen. */
export const RETRIBUTION = Object.freeze({
  name: 'Retribution',
  kind: 'brand',
  element: 'fire',
  flat: 8,
  brief: '+8 fire damage a hit', // inside the card's row (sigilSets.js BRIEF_MAX)
  text: 'Each hit deals 8 extra fire damage. Enemies that resist fire take half, and immune ones take none',
});

/** A record's line, frozen. */
const line = (id, value, param) => Object.freeze(param === undefined ? { id, value } : { id, param, value });

/** THE HOURLOCK - the Gilded rung's first record: a Dwarven Long Bow, gilded; its lines the Legendary band's top
 *  (lootRarity.js AFFIX_RANGES); its power HOUR_TOLLS. Its id is the Remnant's spoils', the codex's and every save's. */
export const HOURLOCK = Object.freeze({
  id: 'the-hourlock',
  name: 'The Hourlock',
  group: 'Weapons',
  templateIndex: WEAPONS.Long_Bow,
  material: WEAPON_MATERIALS.Dwarven,
  affixes: Object.freeze([
    line('damage', 40),
    line('stat', 15, 'agility'),
    line('skill', 30, SKILLS.Archery),
    line('elemental', 10, 'shock'),
  ]),
  power: HOUR_TOLLS,
  lore: 'Struck in the Hour that never ended, from the brass of a god that walked. Its gilding has never dulled.',
});
/** THE HOURLOCK'S CROSSBOW ERA - a Dwarven crossbow, the record's lines and lore: an Hourlock a save held in the shape
 *  the record had before it was a bow is mended into this (systems/item/retireGuns.js), lawful as it stands; never
 *  minted. */
export const HOURLOCK_CROSSBOW_ERA = Object.freeze({ ...HOURLOCK, templateIndex: CROSSBOW_TEMPLATE });

/** GILDED2: THE DRAGONFIRE OATH - the gate Warden's. A Daedric Dai-Katana (two hands, Long Blade): an Akaviri Dragonguard's
 *  blade, carried through the first gate and never carried back. Its lines the Legendary band's top; its power DRAGONFIRE
 *  (AUDIT WORLD-REWARDS B1: its fourth line Endurance, no longer a slayer of the Daedra - the power's burn on the struck
 *  Daedra is its edge there now, and the two together were three quarters over the best of the melee). */
export const DRAGONFIRE_OATH = Object.freeze({
  id: 'the-dragonfire-oath',
  name: 'The Dragonfire Oath',
  group: 'Weapons',
  templateIndex: WEAPONS.Dai_Katana,
  material: WEAPON_MATERIALS.Daedric,
  affixes: Object.freeze([
    line('damage', 40),
    line('stat', 15, 'strength'),
    line('skill', 30, SKILLS.LongBlade),
    line('stat', 15, 'endurance'),
  ]),
  power: DRAGONFIRE,
  lore: 'A Dragonguard carried it through the first gate and never carried it back. The Deadlands blackened its steel; the Dragonfire in its gilding never went out.',
  hint: 'Said to fall from the Warden of the Burning Gate, once in a long while',
});
/** GILDED2: THE SUNKEN SOVEREIGN - the Old Coil's. An Ebony Saber (one hand, Long Blade - a shield beside it): a Sentinel
 *  admiral's, swallowed with her flagship. Its id is the serpent's hoard's and every save's; its power UNDERTOW. */
export const SUNKEN_SOVEREIGN = Object.freeze({
  id: 'the-sunken-sovereign',
  name: 'The Sunken Sovereign',
  group: 'Weapons',
  templateIndex: WEAPONS.Saber,
  material: WEAPON_MATERIALS.Ebony,
  affixes: Object.freeze([
    line('damage', 40),
    line('stat', 15, 'agility'),
    line('skill', 30, SKILLS.LongBlade),
    line('leech', 10),
  ]),
  power: UNDERTOW,
  lore: "A Sentinel admiral's saber, swallowed with her flagship off Stros M'kai. The Old Coil gave back only the blade, and the sea never touched its gilding.",
  hint: "Said to lie in the Old Coil's belly, once in a long while",
});

/** THE SOVEREIGN'S CROSSBOW ERA - a Mithril crossbow (the nearest metal a crossbow is made in to the saber's Ebony) with
 *  an Archery line where the saber has Long Blade: a Sovereign a save held in the shape the record had between its two
 *  sabers is mended into this (systems/item/retireGuns.js), lawful as it stands and reading its own lore; never minted. */
export const SOVEREIGN_CROSSBOW_ERA = Object.freeze({
  ...SUNKEN_SOVEREIGN,
  templateIndex: CROSSBOW_TEMPLATE,
  material: crossbowMetal(SUNKEN_SOVEREIGN.material),
  affixes: Object.freeze(
    SUNKEN_SOVEREIGN.affixes.map((a) => (a.id === 'skill' ? Object.freeze({ ...a, param: SKILLS.Archery }) : a)),
  ),
  lore: "A Sentinel admiral's crossbow, swallowed with her flagship off Stros M'kai. The Old Coil gave back only the crossbow, and the sea never touched its gilding.",
});

/** KETCH: VOLENDRUNG'S ECHO - a Gilded Dwarven crossbow, the Tonal Warden's (bible/11-Multiplayer/Sky-Ketch.md). The
 *  Rourken threw Volendrung, the Hammer of Might, out of Morrowind and built their city where it fell. Its lines the
 *  Legendary band's top - the Hourlock's own (+40% damage, +15 Agility, +30 Archery, +10 shock a shot); its power
 *  HAMMERFALL. */
export const VOLENDRUNGS_ECHO = Object.freeze({
  id: 'volendrungs-echo',
  name: "Volendrung's Echo",
  group: 'Weapons',
  templateIndex: CROSSBOW_TEMPLATE,
  material: WEAPON_MATERIALS.Dwarven,
  affixes: Object.freeze([
    line('damage', 40),
    line('stat', 15, 'agility'),
    line('skill', 30, SKILLS.Archery),
    line('elemental', 10, 'shock'),
  ]),
  power: HAMMERFALL,
  lore: "The Rourken threw Volendrung out of Morrowind and built where it fell. Their smiths strung it to the note the Hammer sang in flight, and gilded it for the steersman bound to the ship's helm. Every bolt still carries the echo.",
  hint: 'Said to ride the Dwarven airship over Daggerfall, once in a long while',
});
/** KETCH: THE KETCHMASTER'S WORD - a Gilded Dwarven crossbow, the Tonal Warden's. The Mzunthar's master carried it on the
 *  day the Dwemer vanished, and her word was the last the ship obeyed. Its lines the band's top (+40% damage, +15 Speed,
 *  +30 Archery, +10 shock a shot); its power BROADSIDE - which a second crossbow, or a blade, in the other hand answers. */
export const KETCHMASTERS_WORD = Object.freeze({
  id: 'the-ketchmasters-word',
  name: "The Ketchmaster's Word",
  group: 'Weapons',
  templateIndex: CROSSBOW_TEMPLATE,
  material: WEAPON_MATERIALS.Dwarven,
  affixes: Object.freeze([
    line('damage', 40),
    line('stat', 15, 'speed'),
    line('skill', 30, SKILLS.Archery),
    line('elemental', 10, 'shock'),
  ]),
  power: BROADSIDE,
  lore: "The Mzunthar's master carried it on the day the Dwemer vanished, and gave the last order with it. Its string has never slackened.",
  hint: 'Said to ride the Dwarven airship over Daggerfall, once in a long while',
});

/** RETRIBUTION'S CALL - a Gilded Daedric Katana, the invasion boss's rarest reward (systems/toybox/invasionRewards.js). The
 *  owner's numbers: +40% damage, +30 Long Blade, +15 Critical Strike, and its power RETRIBUTION's +8 fire a hit. */
export const RETRIBUTIONS_CALL = Object.freeze({
  id: 'retributions-call',
  name: "Retribution's Call",
  group: 'Weapons',
  templateIndex: WEAPONS.Katana,
  material: WEAPON_MATERIALS.Daedric,
  affixes: Object.freeze([
    line('damage', 40),
    line('skill', 30, SKILLS.LongBlade),
    line('skill', 15, SKILLS.CriticalStrike),
  ]),
  power: RETRIBUTION,
  lore: 'Forged for the one who stood when the realm was invaded. It burns hotter for every wave that falls.',
  hint: "Said to fall from an invasion's champion, once in a long while",
});

/** EVERY GILDED RECORD - the Hourlock, the gate's, the serpent's, the airship's two and the invasion's; the one list every
 *  reader asks. */
/** @type {readonly GildedRecord[]} */
export const GILDED_RECORDS = Object.freeze([
  HOURLOCK,
  DRAGONFIRE_OATH,
  SUNKEN_SOVEREIGN,
  VOLENDRUNGS_ECHO,
  KETCHMASTERS_WORD,
  RETRIBUTIONS_CALL,
]);
export const gildedById = (id) => GILDED_RECORDS.find((r) => r.id === id) ?? null;
/** The eras a record's id stands in besides its record - each lawful as it stands, none minted. */
export const GILDED_ERAS = Object.freeze([HOURLOCK_CROSSBOW_ERA, SOVEREIGN_CROSSBOW_ERA]);
/** The record AN ITEM was minted to: its record, or the era of that record its template stands in (an Hourlock or a
 *  Sovereign that is a crossbow). */
export function gildedRecordOf(item) {
  const r = gildedById(item?.gilded);
  return GILDED_ERAS.find((e) => e.id === r?.id && e.templateIndex === item?.templateIndex) ?? r;
}
/** Is this a Gilded piece (its tier's own field)? */
export const isGilded = (item) => item?.rarity === GILDED;
// the ladder reads a Gilded piece's power and lore through these (it imports nothing of this file - this file imports it)
registerGildedRecords({
  powerOf: (id) => gildedById(id)?.power ?? null,
  loreOf: (item) => gildedRecordOf(item)?.lore ?? null,
}); // an era's piece reads its own lore

/** @typedef {{ id: string, name: string, group: string, templateIndex: number, material: number, affixes: readonly any[], power: any, lore: string, hint?: string }} GildedRecord */
/**
 * Mint a record as an item: a DFU weapon's own mint (CreateWeapon - its make's value, its span and its condition), or a
 * crossbow's by its own (systems/crossbow.js createCrossbow - its condition from the weapons' one pool at its make): the
 * Ketch's two, and a crossbow era's piece - the shape a mended save holds - its name, its tier, its lines (a copy),
 * KNOWN, and its price. A fresh item every call.
 * @param {GildedRecord} r
 */
export function mintGilded(r) {
  const item =
    r.templateIndex === CROSSBOW_TEMPLATE ? createCrossbow({ material: r.material }) : createWeapon(r.templateIndex, r.material);
  const affixes = r.affixes.filter(validAffix).map((a) => ({ ...a }));
  item.name = r.name;
  item.rarity = GILDED;
  item.gilded = r.id;
  item.affixes = affixes;
  item.isIdentified = true;
  item.value = itemBaseValue(item) + affixesWorth(affixes) + GILDED_WORTH;
  return item;
}
/** The Hourlock, minted. */
export const mintHourlock = () => mintGilded(HOURLOCK);

/** THE DROP'S ROLL, the Brass Remnant's spoils' last: null most times; else the Hourlock. One draw, always. */
export function rollHourlock(rolls = Math.random) {
  return rolls() < GILDED_CHANCE ? mintHourlock() : null;
}
/** GILDED2: the gate Warden's spoils' last roll - null most times; else the Dragonfire Oath. One draw, always. */
export function rollDragonfireOath(rolls = Math.random) {
  return rolls() < GATE_GILDED_CHANCE ? mintGilded(DRAGONFIRE_OATH) : null;
}
/** GILDED2: a dealing ship's serpent hoard's last roll - null most times; else the Sunken Sovereign. One draw, always. */
export function rollSunkenSovereign(rolls = Math.random) {
  return rolls() < SERPENT_GILDED_CHANCE ? mintGilded(SUNKEN_SOVEREIGN) : null;
}
/** KETCH: the Tonal Warden's spoils' two last rolls - each null most times, else its crossbow: Volendrung's Echo, then the
 *  Ketchmaster's Word. Two draws, always, in that order. */
export function rollKetchGilded(rolls = Math.random) {
  const echo = rolls() < KETCH_GILDED_CHANCE ? mintGilded(VOLENDRUNGS_ECHO) : null;
  const word = rolls() < KETCH_GILDED_CHANCE ? mintGilded(KETCHMASTERS_WORD) : null;
  return [echo, word].filter(Boolean);
}

/** The fields a static roll keeps off itself: every mark another door lays on a piece (a sigil, a Legendary's or an
 *  Aetheric's record, the Reforge's line, imprint, hones and socket, a curse, an Exalted's line) - each would make it
 *  something its record is not. */
const NEVER_ON_GILDED = Object.freeze([
  'sigil',
  'legendary',
  'aetheric',
  'imprint',
  'cursed',
  'socket',
  'sockets',
  'reforged',
  'reforges',
  'honed',
  'exalted',
]); // GEM1: nor a socket list; REFORGE-REPLACE: nor the Reforge's count

/**
 * THE MARKS AGREE WITH THE ITEM (the wire's check - systems/loot/loot.js validLootItem, beside the Aetheric's validSetMarks):
 * a Gilded piece only as its record mints it - a record that exists, its group, its template and its make, its lines
 * EXACTLY its record's (a static roll has no band to sit inside: one number off is a forgery), and nothing else laid on
 * it. GILDED-MAKER: its DFU rows the item maker's own alone, which the item law holds to the maker's law (makerFindings).
 * A piece that names no Gilded record and wears no Gilded tier passes untouched. Answers the item or null.
 * @param {any} item an item whose fields are each their declared kind (itemFields.js validItemFields)
 */
export function validGildedMarks(item) {
  if (!item || typeof item !== 'object') return null;
  if (item.rarity !== GILDED && item.gilded == null) return item;
  const r = gildedRecordOf(item); // the record it was minted to - an era's for a piece that stands in one
  if (
    !r ||
    item.rarity !== GILDED ||
    r.group !== item.group ||
    r.templateIndex !== item.templateIndex ||
    item.material !== r.material
  )
    return null;
  const want = r.affixes,
    have = Array.isArray(item.affixes) ? item.affixes : [];
  if (have.length !== want.length) return null;
  for (let i = 0; i < want.length; i++) {
    const a = have[i],
      w = want[i];
    if (a?.id !== w.id || (a.param ?? null) !== (w.param ?? null) || a.value !== w.value) return null;
  }
  for (const k of NEVER_ON_GILDED) if (item[k] != null) return null;
  if (
    item.customEnchantments?.length ||
    (Array.isArray(item.enchantments) && item.enchantments.some((e) => !makerLaid(e)))
  )
    return null;
  return item;
}
