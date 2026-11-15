// @ts-check
// Daggerfall's placed people drawn in the forge's own art, by rule. A person's role is their faction's, as the
// Morrowind bodies read it (peopleBodies.js wardrobeOf): a knightly order wears the knights' own plate, a temple's
// priest robes, a mage a robe and a staff, a noble formal clothes, the street its own. Their race is their place's:
// past the Bay one of the place's own people by their seed (provinceFolk.js), on the Bay their region's
// (REGION_RACES, regions 0..70). Their sex is their record's, their clothes one of their role's outfits by their seed,
// and their dyes their role's colours. Their pose is their picture's: a smith at the anvil, a beggar with a bowl, a
// musician playing (forgeLooks.json `people`, read off FLATS.CFG by peopleLooks.mjs). Everyone else stands.
import LOOKS from './forgeLooks.json' with { type: 'json' };
import { EQUIP_SLOTS } from '../equip.js';
import { DYE_COLORS } from '../../characters/dyes.js';
import { wornLook } from './forgeWardrobe.js';
import { beastBodyOf, composeFrame, layerPath, layersOf, lookCell, LAYER_DIR } from './forgeLayers.js';
import { FORGE_MOVES_SCALE } from './forgeMoves.js';
import { FORGE_PEOPLE_ARCHIVE, FORGE_PEOPLE_LAST, standingFactions } from './forgePeopleIds.js';
import { KIND_ROLE, DAEDRA_PRINCES_ARCHIVE, wardrobeOf } from '../../characters/peopleBodies.js';
import { CHILDREN_FACTION_ID, isChildNPCTexture, positionHash, raceFromFactionRace } from '../../characters/staticNpc.js';
import { FACTION_TYPES } from '../../formats/factionFile.js';
import { REGION_RACES } from '../../formats/mapsTables.js';
import { folkRace, folkWhere, regionWhere } from '../../characters/provinceFolk.js';
import { isNpcFlat } from '../../world/npcFlatArchives.js';
import { forgeRaceOf } from './forgeRaces.js';
import { ownArtDraws } from './forgeYields.js';
import { FACES, forgeHairOf, hairCloaked, hairCovered, hairHung } from './forgeHair.js';
import { RACES } from '../races.js';
import { forgeRecycles, forgeRecycled, forgeShownNow, emptyFrames } from './forgeRecycle.js';

const { Blue, Grey, Red, DarkBrown, Purple, LightBrown, White, Aquamarine, Yellow, Green } = DYE_COLORS;
const HELM = 107, CUIRASS = 102, GAUNTLETS = 103, GREAVES = 104, PAULDRONS = 105, BOOTS = 108;
const LEATHER = 0, CHAIN = 256, IRON = 512, STEEL = 513;

/**
 * Each role's outfits by sex: the clothes by slot as [template, variant] (forgeWardrobe.js GARMENTS_OF_TEMPLATE), its
 * armour (a guild's own `set`, or a metal a seed picks from `metals`), and what it holds standing (a seed's pick).
 * @type {Record<string, { male: Record<string, number[]>[], female: Record<string, number[]>[], set?: string,
 *   metals?: number[], pieces?: number[], held?: string[], dyes: number[] }>}
 */
export const OUTFITS = Object.freeze({
  commoner: {
    male: [{ chest: [169, 0], legs: [151, 0], feet: [149, 0] }, { chest: [171, 2], legs: [152, 0], feet: [147, 0] },
      { chest: [158, 0], legs: [151, 0], feet: [149, 1] }],
    female: [{ chest: [184, 0], legs: [212, 0], feet: [186, 0] }, { chest: [197, 0], feet: [186, 0] },
      { chest: [206, 2], legs: [212, 0], feet: [188, 0] }],
    dyes: [LightBrown, DarkBrown, Grey, Green, White],
  },
  merchant: {
    male: [{ chest: [172, 0], legs: [152, 0], feet: [148, 0] }, { chest: [168, 2], legs: [152, 0], feet: [149, 1] },
      { chest: [159, 0], legs: [152, 0], feet: [148, 0] }],
    female: [{ chest: [196, 0], feet: [186, 0] }, { chest: [209, 0], legs: [212, 0], feet: [186, 0] },
      { chest: [208, 2], legs: [212, 0], feet: [187, 0] }],
    dyes: [Green, Blue, LightBrown, Red],
  },
  noble: {
    male: [{ chest: [159, 0], legs: [152, 0], feet: [148, 0], cloak: [155, 0] },
      { chest: [157, 0], legs: [152, 0], feet: [148, 0], cloak: [155, 0] }, { chest: [176, 0], legs: [152, 0], feet: [148, 0] }],
    female: [{ chest: [195, 0], feet: [186, 0], cloak: [192, 0] }, { chest: [196, 0], feet: [186, 0], cloak: [192, 0] },
      { chest: [194, 0], legs: [212, 0], feet: [186, 0] }],
    dyes: [Blue, Purple, Red, White, Yellow],
  },
  priest: { male: [{ chest: [164, 0], feet: [150, 0] }], female: [{ chest: [201, 0], feet: [189, 0] }], dyes: [White, Grey, Yellow] },
  mage: {
    male: [{ chest: [163, 1], feet: [150, 0] }, { chest: [163, 0], feet: [147, 0] }],
    female: [{ chest: [200, 1], feet: [189, 0] }, { chest: [200, 0], feet: [186, 0] }],
    held: ['staff_iron', 'staff_steel', 'staff_silver', 'staff_elven'], dyes: [Blue, Purple, Aquamarine, Grey],
  },
  scholar: {
    male: [{ chest: [163, 0], feet: [147, 0] }, { chest: [167, 2], legs: [152, 0], feet: [147, 0] }],
    female: [{ chest: [200, 0], feet: [186, 0] }, { chest: [204, 2], legs: [212, 0], feet: [186, 0] }],
    dyes: [Grey, Blue, DarkBrown],
  },
  rogue: {
    male: [{ chest: [167, 2], legs: [152, 0], feet: [149, 1], cloak: [154, 2] }, { chest: [169, 2], legs: [151, 0], feet: [149, 0] }],
    female: [{ chest: [204, 2], legs: [213, 0], feet: [188, 1], cloak: [191, 2] }, { chest: [206, 2], legs: [213, 0], feet: [188, 0] }],
    dyes: [DarkBrown, Grey],
  },
  knight: {
    male: [{ cloak: [155, 0] }, { cloak: [154, 0] }], female: [{ cloak: [192, 0] }, { cloak: [191, 0] }],
    set: 'Knights', pieces: [HELM, CUIRASS, PAULDRONS, GAUNTLETS, GREAVES, BOOTS], held: ['sword_steel'], dyes: [Blue, Red, White],
  },
  fighter: {
    male: [{ chest: [169, 2], legs: [151, 0] }, { chest: [171, 0], legs: [152, 0] }],
    female: [{ chest: [206, 0], legs: [213, 0] }, { chest: [208, 0], legs: [213, 0] }],
    metals: [LEATHER, CHAIN, IRON, STEEL], pieces: [CUIRASS, GAUNTLETS, BOOTS],
    held: ['axe_steel', 'sword_steel', 'axe_iron', 'sword_iron'], dyes: [DarkBrown, Grey, Red],
  },
});

const SLOT = { chest: EQUIP_SLOTS.ChestClothes, legs: EQUIP_SLOTS.LegsClothes, feet: EQUIP_SLOTS.Feet, cloak: EQUIP_SLOTS.Cloak1 };
const ARMOUR_SLOT = { [CUIRASS]: EQUIP_SLOTS.ChestArmor, [GAUNTLETS]: EQUIP_SLOTS.Gloves, [GREAVES]: EQUIP_SLOTS.LegsArmor,
  [PAULDRONS]: EQUIP_SLOTS.RightArm, [HELM]: EQUIP_SLOTS.Head, [BOOTS]: EQUIP_SLOTS.Feet };

/** The props each pose sets out (tools/sprite-forge/people.py PROPS_OF); the smith's hammer is one of them. */
export const POSE_PROPS = Object.freeze({ lean_cane: ['cane'], serve: ['tray'], carry: ['yoke'], juggle: ['balls'],
  smith: ['anvil', 'hammer'], sweep: ['broom'], charm: ['snake_basket'], beg: ['bowl'], hold: ['bowl'], drink: ['bottle'],
  sit: ['stool'] });
/** The instrument each playing pose holds (playing.py, people.py PLAYS). */
export const POSE_PLAYS = Object.freeze({ play_lute: 'lute', play_flute: 'flute', play_recorder: 'recorder',
  play_tambourine: 'tambourine', charm: 'flute' });
/** The forge's animation a pose plays: on horseback the mounted idle. */
export const POSE_ANIM = Object.freeze({ ride: 'horseidle' });
/** Each animation's frames (layers.py ANIMS) that a placed person may take. */
export const POSE_FRAMES = Object.freeze({ idle: 1, idle_staff: 1, horseidle: 1, play_lute: 4, play_flute: 4,
  play_recorder: 4, play_tambourine: 4, crouch: 1, sit: 1, sit_ground: 1, kneel: 1, beg: 1, lie: 1, lean_cane: 1, serve: 1,
  carry: 1, pray: 1, gesture: 1, hold: 1, drink: 1, dance: 6, juggle: 6, smith: 4, sweep: 4, charm: 4 });
/** The poses a role in armour or with a weapon is drawn in: standing, whatever its picture. */
const ARMED = new Set(['knight', 'fighter']);
/** Each of Tamriel's peoples as the forge skins them: Cyrodiil's Imperials as Bretons, as the region table has them. */
const FOLK_FORGE = Object.freeze({ Breton: 'breton', Redguard: 'redguard', Nord: 'nord', DarkElf: 'darkelf',
  HighElf: 'highelf', WoodElf: 'woodelf', Khajiit: 'khajiit', Argonian: 'argonian', Imperial: 'breton' });

/** A pose's frames as the record's `frames`, spread evenly: null where they are one to one. @param {number} frames @param {number} n */
export function standingKeysOf(frames, n) {
  if (frames === n) return null;
  return Array.from({ length: frames }, (_, i) => Math.min(n - 1, Math.floor((i * n) / frames)));
}

function mix(hash) {
  hash = Math.imul(hash ^ (hash >>> 16), 0x85ebca6b);
  hash = Math.imul(hash ^ (hash >>> 13), 0xc2b2ae35);
  return (hash ^ (hash >>> 16)) >>> 0;
}
const pick = (/** @type {any[]} */ list, /** @type {number} */ seed) => list[(seed >>> 0) % list.length];

export { setStandingFactions } from './forgePeopleIds.js';

/** A person's race where they stand: a named one's own, past the Bay one of the place's people, on the Bay the
 *  region's. @param {any} faction @param {number[] | null} feet @param {number} seed */
function placeRace(faction, feet, seed) {
  if (faction?.type === FACTION_TYPES.Individual && faction.race >= 0 && faction.race <= 7)
    return forgeRaceOf(raceFromFactionRace(faction.race)) ?? 'breton';
  const folk = folkWhere(feet);
  if (folk) return FOLK_FORGE[/** @type {keyof typeof FOLK_FORGE} */ (folkRace(folk, seed))] ?? 'breton';
  const region = regionWhere(feet);
  return forgeRaceOf(region != null && REGION_RACES[region] != null ? REGION_RACES[region] + 1 : RACES.Breton) ?? 'breton';
}

/**
 * Who a placed person is, for their look: their role, race, sex, whether a child, and their seed. Null for no person
 * the forge dresses (the Daedra Princes, a faction of no mortals) or before the faction table is read.
 * @param {any} who a placed person's record (its born archive and record, faction, flags and place)
 */
export function standingKind(who) {
  const archive = who?.textureArchive, record = who?.textureRecord;
  const factions = standingFactions();
  if (!isNpcFlat(archive) || archive === DAEDRA_PRINCES_ARCHIVE || !factions) return null;
  const faction = factions.get(who.factionID ?? 0) ?? null;
  const kind = wardrobeOf(faction);
  if (kind === 'none') return null;
  const at = (/** @type {string} */ k) => who[`raw${k}`] ?? Math.round(who[k.toLowerCase()] ?? 0);   // a room's person has no raw place
  const seed = (mix(positionHash(at('X'), at('Y'), at('Z')) ^ mix((archive << 7) + record)) ^ (who.position ?? 0)) >>> 0;
  const feet = [who.x, who.y, who.z].every(Number.isFinite) ? [who.x, who.y, who.z] : null;
  return { role: KIND_ROLE[/** @type {keyof typeof KIND_ROLE} */ (kind)], race: placeRace(faction, feet, seed),
    female: ((who.flags ?? 0) & 32) === 32, child: isChildNPCTexture(archive, record) || who.factionID === CHILDREN_FACTION_ID,
    seed };
}

/**
 * A placed person's hair: their race's for the face their seed picks (forgeHair.js), hung for the armour and the cloak
 * they wear. None under a hood or a helm, nor where the table names no hair (a child, a bald face).
 * @param {string} body @param {string} race @param {number} seed
 * @param {{ gear: string[], plated?: boolean, pauldrons?: boolean }} worn wornLook's
 * @returns {{ layer: string, colour: string } | null}
 */
export function standingHairOf(body, race, seed, worn) {
  if (hairCovered(worn.gear)) return null;
  const own = forgeHairOf(body, race, mix(seed ^ 0xa17) % FACES);
  return own && { ...own, layer: hairHung(own.layer, { plated: !!(worn.plated || worn.pauldrons), cloaked: hairCloaked(worn.gear) }) };
}

/** A role's outfit for a sex, by seed, as equip-table slots. @param {string} role @param {boolean} female @param {number} seed */
export function outfitSlots(role, female, seed) {
  const outfit = OUTFITS[role] ?? OUTFITS.commoner;
  const clothes = pick(female ? outfit.female : outfit.male, seed);
  const dye = pick(outfit.dyes, mix(seed ^ 0xd7e));
  /** @type {any[]} */
  const slots = [];
  for (const [slot, [templateIndex, variant]] of Object.entries(clothes))
    slots[SLOT[/** @type {keyof typeof SLOT} */ (slot)]] = { templateIndex, variant, dye };
  const material = outfit.metals ? pick(outfit.metals, mix(seed ^ 0x3e7)) : null;
  for (const templateIndex of outfit.pieces ?? []) {
    slots[ARMOUR_SLOT[templateIndex]] = outfit.set ? { templateIndex, set: outfit.set } : { templateIndex, material };
  }
  return slots;
}

/**
 * A placed person's look in their pose: body, race, worn layers and dyes, what they hold, and the pose's frames keyed
 * onto their record's. @param {any} kind standingKind's @param {[number, string | null] | undefined} rec the record's
 * [frames, pose] (forgeLooks.json `people`)
 */
export function standingLook(kind, rec, looks = LOOKS) {
  const female = kind.female;
  const body = kind.child ? (female ? 'girl' : 'boy') : female ? 'female' : 'male';
  const drawn = looks.bodies?.[body]?.layers ?? looks.bodies?.[female ? 'female' : 'male']?.layers ?? {};
  const outfit = OUTFITS[kind.role] ?? OUTFITS.commoner;
  const own = rec?.[1] ?? null;
  const pose = own && !ARMED.has(kind.role) ? own : outfit.held?.[0]?.startsWith('staff_') ? 'idle_staff' : 'idle';
  const anim = POSE_ANIM[/** @type {keyof typeof POSE_ANIM} */ (pose)] ?? pose;
  const worn = wornLook(outfitSlots(kind.role, female, kind.seed), drawn);
  const { gear, dyes } = worn;
  const props = (POSE_PROPS[/** @type {keyof typeof POSE_PROPS} */ (pose)] ?? []).map((prop) => `prop_${prop}`);
  const held = POSE_PLAYS[/** @type {keyof typeof POSE_PLAYS} */ (pose)]
    ?? (pose === 'idle' || pose === 'idle_staff' ? (outfit.held ? pick(outfit.held, mix(kind.seed ^ 0x4e1d)) : null) : null);
  const frames = rec?.[0] ?? 1;
  // worn only where the studio draws it in the pose, so a look stays whole until it is
  const hair = standingHairOf(body, kind.race, kind.seed, worn);
  return { body, race: kind.race, gear: [...gear, ...props], dyes, weapon: held, records: [], own: [], anim, frames,
    ...(hair && drawn[hair.layer]?.includes(anim) ? { hair } : {}),
    // the pose's frames as its body's strip draws them, a key past them reading the next picture's rows
    keys: standingKeysOf(frames, looks.bodies?.[body]?.anims?.[anim]?.frames ?? POSE_FRAMES[/** @type {keyof typeof POSE_FRAMES} */ (anim)] ?? 1) };
}

/** Whether the studio holds every strip a look stacks in its pose, a beast's own body among them.
 *  @param {any} look @param {Set<string>} listed */
export function standingWhole(look, listed, looks = LOOKS) {
  const drawn = looks.bodies?.[look.body]?.layers ?? {};
  const own = beastBodyOf(look, drawn);
  if ((look.race === 'khajiit' || look.race === 'argonian') && !drawn[own]?.includes(look.anim)) return false;
  if (!look.gear.every((/** @type {string} */ piece) => drawn[piece]?.includes(look.anim))) return false;
  return layersOf(look, look.anim, looks).every((layer) =>
    listed.has(layerPath(look.body, layer, look.anim)) && listed.has(layerPath(look.body, layer, look.anim, true)));
}

/** @type {Map<string, number>} each look's archive, by its key */
const _taken = new Map();
/** Each archive's look key and when it was last asked, the least recently asked first. @type {Map<number, { key: string, at: number }>} */
const _asked = new Map();
/** Each archive's frames as registered, the old looks' it has drawn among them. @type {Map<number, number>} */
const _framesOf = new Map();
let _registrations = 0;
/** How long since a look was last asked before its archive may be given to another, ms: a place being built asks its
 *  people's looks before it puts their pictures up. */
export const STANDING_IDLE_MS = 30_000;
const lookKey = (/** @type {any} */ look) => JSON.stringify([look.body, look.race, look.gear, Object.entries(look.dyes).sort(),
  look.weapon, look.anim, look.frames, look.keys, look.hair ?? null]);
const nowMs = () => globalThis.performance?.now?.() ?? Date.now();

/**
 * A look's archive: registered with the texture door the first time it is asked (its record 0, every frame its record
 * has, facing ahead, composed when first drawn), the same archive after. Its pictures go to the GPU and leave the CPU,
 * as a dressed look's do. Every archive taken, the one least recently asked that has no picture on the GPU is given to
 * it (forgeRecycle.js). Null where the studio's strips are not installed, the look is not whole, or none can be given.
 * @param {any} look @param {{ strips: { listed: Set<string>, strip: (path: string) => Promise<any> } | null,
 *   register: (entries: any[]) => number, looks?: any, now?: number }} io
 */
export function standingArchive(look, { strips, register, looks = LOOKS, now = nowMs() }) {
  const key = lookKey(look);
  const known = _taken.get(key);
  if (known != null) {
    _asked.delete(known);
    _asked.set(known, { key, at: now });
    return known;
  }
  if (!strips || !standingWhole(look, strips.listed, looks)) return null;
  const archive = FORGE_PEOPLE_ARCHIVE + _taken.size <= FORGE_PEOPLE_LAST ? FORGE_PEOPLE_ARCHIVE + _taken.size : recycled(now);
  if (archive == null) return null;
  const { cell, root } = lookCell(look, look.anim, looks);
  const fileName = `studio:${LAYER_DIR}/${look.body}#people-${archive}.${++_registrations}`;   // a source of its own each time
  const entries = Array.from({ length: look.frames }, (_, frame) => ({ archive, record: 0, frame, studio: true, standIn: true,
    readOnly: true, fileName, build: async () => ({ ...(await composeFrame(look, look.anim, 0, look.keys?.[frame] ?? frame, cell, root, strips.strip, looks)),
      scale: FORGE_MOVES_SCALE }) }));
  const was = _framesOf.get(archive) ?? 0;
  register([...entries, ...emptyFrames(archive, 0, look.frames, was, fileName)]);
  _taken.set(key, archive);
  _asked.set(archive, { key, at: now });
  _framesOf.set(archive, Math.max(was, look.frames));
  return archive;
}

/** The archive least recently asked, not asked for a while and with no picture on the GPU, let go for another look;
 *  null where none is. @param {number} now */
function recycled(now) {
  if (!forgeRecycles()) return null;
  const shown = forgeShownNow() ?? new Set();
  for (const [archive, asked] of _asked) {
    if (now - asked.at < STANDING_IDLE_MS) break;   // the rest were asked later still
    if (shown.has(archive)) continue;
    _taken.delete(asked.key);
    _asked.delete(archive);
    forgeRecycled(archive);
    return archive;
  }
  return null;
}

/**
 * The studio's door (forgePeopleIds.js setForgePeopleDoor): a placed person's forged picture, [archive, 0], or null to
 * keep the flat `drawn` (Daggerfall's, or the player's own picture or a mod's of it, which outranks the forge's).
 * @param {{ strips: any, register: (entries: any[]) => number }} studio
 */
export const standingDoor = (studio, looks = LOOKS) => (/** @type {any} */ who, /** @type {number} */ archive, /** @type {number} */ record,
  /** @type {[number, number]} */ drawn = [archive, record]) => {
  const kind = standingKind(who);
  if (!kind || ownArtDraws(drawn[0], drawn[1])) return null;
  const rec = /** @type {any} */ (looks).people?.[archive]?.[record];
  const at = standingArchive(standingLook(kind, rec, looks), { ...studio, looks });
  return at == null ? null : /** @type {[number, number]} */ ([at, 0]);
};

/** Forget every look's archive (tests, and a studio installed again). */
export function _resetStanding() {
  _taken.clear();
  _asked.clear();
  _framesOf.clear();
}
