// @ts-check
// A PERSON DRAWN IN WHAT THEY WEAR. A class archive's look draws Daggerfall's class outfit; a dressed look draws the
// same body in the same records, in the armour, clothes and weapon a character has (forgeWardrobe.js wornLook), each
// piece in its own metal. Each distinct look gets an archive pair when first asked: its records at an even number past
// DRESSED_ARCHIVE, the forge's own moves at the odd one beside it. Its frames are composed when first drawn, as the
// class looks' are. A look is used only once every layer it needs is drawn in every animation it plays. Its hair is
// its face's (forgeHair.js), uncovered.
import LOOKS from './forgeLooks.json' with { type: 'json' };
import { EQUIP_SLOTS } from '../equip.js';
import { MATERIAL_NAMES } from '../item/itemInfo.js';
import { wornLook, SHEATH_OF_TEMPLATE } from './forgeWardrobe.js';
import { forgeBowLayerOf, forgeBowDye } from './forgeBows.js';
import { forgeCrossbowLayerOf, forgeCrossbowDye } from './forgeCrossbows.js';
import { forgeStaffLayerOf, forgeStaffDye } from './forgeStaffs.js';
import { forgeHairOf, hairCovered, hairHung, hairCloaked } from './forgeHair.js';
import { shortSwordLayer } from './forgeShortSwords.js';
import { composeFrame, composeRecord, composeGroup, layerPath, lookCell, heldLayerOf, forgeLookAnims, buildKeptHeld, laidOnGround, beastOf, lookAs, ownOnRecord, frameMaker, LAYER_DIR, AT_REST, BOW_HOLD, HORSE_LAYER, TORCH_LAYER, SPARK_LAYER } from './forgeLayers.js';
import { BLOW_STROKES, DRESSED_ARCHIVE, DRESSED_KEPT, FORGE_MOVES, FORGE_MOVES_SCALE, blowDrawn, blowMove, blowRecords, holdOf, isDressedArchive } from './forgeMoves.js';
import { forgeGunLayerOf, forgeGunHoldOf, gunLook, offAnims } from './forgeGuns.js';
import { addForgeArchive } from './forgePoints.js';
import { releaseVendorArchive } from '../textureReplacement.js';
import { isBodyMove, bodyMovePlays, bodyMoveDrawn } from './forgeBodyMoves.js';
import { forgeRecycles, forgeRecycled, emptyFrames } from './forgeRecycle.js';

/** The kinds held as a blade: drawn as the sword is, swung as the sword swings. */
const BLADES = new Set(['dagger', 'sword', 'greatsword']);
/** The blunt weapons by template (blunts3p.py LAYERS): the layer each is held as and the swing it plays. A mace is held
 *  in one hand, where the sword is; a flail or a warhammer in both, where the axe is (DFU ItemEquipTable.GetItemHands). */
const BLUNTS = Object.freeze({ 124: ['mace', 'attack_sword'], 125: ['flail', 'attack_axe'], 126: ['warhammer', 'attack_axe'] });
/** The swing each held layer plays, by its kind: the class layer's own where a kind has none here. */
const swingOf = (/** @type {string} */ layer) => (/^(axe|flail|warhammer)(_|$)/.test(layer) ? 'attack_axe' : 'attack_sword');
/** A layer drawn by design in a few frames only: a worn weapon (sheaths.py `anims_of`), a shield in hand (onehand.py),
 *  a torch lit (torch3p.py `ANIMS`: out in a fall, off the wall), a cast's spark (casting.py). */
const wornWeapon = (/** @type {string} */ layer) => /^(sheath_|scabbard_|slung_shield_|shield_)/.test(layer) || layer === 'quiver' ||
  layer === TORCH_LAYER || layer === SPARK_LAYER;

/**
 * The layer a weapon is held as: its metal's own (`sword_iron`, `axe_steel`, `dagger_mithril`, `mace_iron`) where the
 * body has it, else the class layer of its kind (`sword`, `axe`; a mace as the sword, a flail or a hammer as the axe).
 * A short blade is held as its metal's short sword where it has one (forgeShortSwords.js). A gun is held as its own
 * (forgeGuns.js) where the body has it, and never as a class weapon.
 * @param {any} item @param {Record<string, string[]>} drawn the body's layers
 */
export function heldWeaponLayer(item, drawn) {
  const gun = forgeGunLayerOf(item);
  if (gun) return drawn[gun] ? gun : null;
  const kind = SHEATH_OF_TEMPLATE[/** @type {number} */ (item?.templateIndex)];
  const metal = (MATERIAL_NAMES[item?.material ?? -1] ?? '').toLowerCase();
  const blunt = BLUNTS[/** @type {keyof typeof BLUNTS} */ (item?.templateIndex)];
  if (blunt) return metal && drawn[`${blunt[0]}_${metal}`] ? `${blunt[0]}_${metal}` : blunt[1] === 'attack_axe' ? 'axe' : 'sword';
  const short = kind === 'sword' ? shortSwordLayer(item, metal) : null;
  if (short && drawn[short]) return short;
  const own = !metal ? null : kind === 'axe' ? `axe_${metal}` : kind === 'dagger' ? `dagger_${metal}` : BLADES.has(kind) ? `sword_${metal}` : null;
  if (own && drawn[own]) return own;
  return kind === 'axe' ? 'axe' : BLADES.has(kind) ? 'sword' : null;
}

/** What a character wears and holds on class archive `base`'s body and records: its armour and clothes (wornLook; the
 *  left hand's sheathed unless a brace holds it), each dyed; the right hand's gun (forgeGuns.js), bow, crossbow, staff
 *  or blade. A bow at rest is in the left fist (AT_REST), and a bow (not a crossbow) is held in both hands in its own
 *  hold and walk where every layer of the look is drawn there (BOW_HOLD); a blade in an axe's class swings as the sword
 *  does. `race`
 *  its race, `face` (0..9) its hair (forgeHair.js), hung for the armour and cloak worn. Null with no class look.
 *  @param {number} base @param {any} slots an equip table's slots
 *  @param {{ race?: string | null, face?: number | null, looks?: any }} [o] */
export function dressedLook(base, slots, { race = null, face = null, looks = LOOKS } = {}) {
  const look = looks.looks?.[base];
  if (!look) return null;
  const drawn = looks.bodies?.[look.body]?.layers ?? {};
  const right = slots?.[EQUIP_SLOTS.RightHand] ?? null, left = slots?.[EQUIP_SLOTS.LeftHand] ?? null;
  const hold = forgeGunHoldOf(right, left);
  const worn = wornLook(slots, drawn, true, hold === 'brace');
  // a person gains the body's moves only where drawn whole (forgeBodyMoves.js), so none rides in from the class look;
  // and blows none but the weapon in hand's hold's, below
  const moves = blowRecords(look.own.filter((/** @type {any} */ rec) => !isBodyMove(rec.anim)), null);
  /** @type {any} */
  const out = { base, body: look.body, gear: worn.gear, dyes: { ...worn.dyes }, weapon: look.weapon, records: look.records, own: moves };
  if (race) out.race = race;
  const own = hairCovered(worn.gear) ? null : forgeHairOf(look.body, race, face);
  const hair = own && { ...own, layer: hairHung(own.layer, { plated: worn.plated || worn.pauldrons, cloaked: hairCloaked(worn.gear) }) };
  if (hair && drawn[hair.layer]) out.hair = hair;
  if (hold) return gunLook(out, hold, right, left, looks, lookCell);
  const bow = forgeBowLayerOf(right) ?? forgeCrossbowLayerOf(right);
  if (bow && drawn[bow]) {
    out.bow = bow;
    const dye = forgeBowDye(bow) ?? forgeCrossbowDye();
    if (dye != null) out.dyes[bow] = dye;
    const skin = out.race && drawn[`body_${out.race}`] ? `body_${out.race}` : 'body';   // a race's own body where drawn
    const layers = [bow, skin, ...out.gear, ...(out.hair ? [out.hair.layer] : [])];
    const rest = (/** @type {any} */ rec) => {
      const own = forgeBowLayerOf(right) ? BOW_HOLD[/** @type {keyof typeof BOW_HOLD} */ (rec.anim)] : null;
      if (own && layers.every((layer) => drawn[layer]?.includes(own))) return { ...rec, anim: own };
      const twin = AT_REST[/** @type {keyof typeof AT_REST} */ (rec.anim)];
      return twin && drawn[bow].includes(twin) ? { ...rec, anim: twin } : rec;
    };
    out.records = look.records.map(rest);
    out.own = moves.map(rest);
    return out;
  }
  if (look.weapon === 'staff') {
    const staff = forgeStaffLayerOf(right);
    if (staff && drawn[staff]) {
      out.staff = staff;
      const dye = forgeStaffDye(staff);
      if (dye != null) out.dyes[staff] = dye;
    } else {   // the staff records hold no other weapon: one held in the right hand is worn in its sheath, not drawn out
      const sheathed = wornLook(slots, drawn, false);
      out.gear = sheathed.gear;
      out.dyes = { ...sheathed.dyes };
    }
    return out;
  }
  const held = heldWeaponLayer(right, drawn);
  if (!held) return out;
  out.weapon = held;   // a class sword or axe in its own grey, as the class looks draw it
  // a weapon swings its own kind's swing in the class's attack records, whose canvases hold both (tools/forgeCanvas.mjs)
  const swing = swingOf(held);
  out.records = look.records.map((/** @type {any} */ rec) => (/^attack_(axe|sword)$/.test(rec.anim) && rec.anim !== swing ? { ...rec, anim: swing } : rec));
  return withHold(out, holdOf(right), looks);
}

/** A look whose own records hold the blows of hold `hold` (forgeMoves.js blowRecords) where the index draws them, or
 *  none. @param {any} look @param {string | null} hold */
export const withHold = (look, hold, looks = LOOKS) => settledBlows({ ...look, hold, own: blowRecords(look.own, hold) }, null, looks);

/** A look's blows each kept only where every layer it stacks is drawn in it, both strips listed where a listing is
 *  given (`dressedWhole`); else the thrust stands in for that stroke, so a blow not yet drawn never keeps the look from
 *  being worn. @param {any} look @param {Set<string> | null} listed */
export function settledBlows(look, listed, looks = LOOKS) {
  const kept = BLOW_STROKES.filter((stroke) => blowDrawn(look, stroke));
  if (!kept.length) return look;
  const whole = (/** @type {string} */ stroke) => dressedWhole({ ...look, records: [], own: look.own.filter((/** @type {any} */ rec) => rec.anim === blowMove(stroke, look.hold)) }, listed, looks);
  const drawn = new Set(kept.filter(whole));
  return drawn.size === kept.length ? look : { ...look, own: blowRecords(look.own, look.hold, (stroke) => drawn.has(stroke)) };
}

/** The views a foe's run is drawn from, front to back. */
const RUN_VIEWS = 5;
/**
 * A foe's dressed look (dressedLook) with the run it plays while pursuing (foeOwnMoves.js), its weapon held: last of its
 * own records, where FORGE_MOVES numbers it, and only where every layer it stacks is drawn in the run and both strips
 * are listed (forgeBodyMoves.js bodyMovePlays). A look whose own records are more than the class moves (a gun's reload
 * follows them), or whose run is half drawn, keeps none, so the run never undresses a foe. @param {any} look
 * @param {Set<string> | null | undefined} listed
 */
export function foeRunLook(look, listed, looks = LOOKS) {
  if (!look || look.own.length !== FORGE_MOVES.run || heldLayerOf(look, 'run', looks) == null ||
    !bodyMovePlays(look, 'run', false, listed, looks)) return look;
  const anim = bodyMoveDrawn(look, 'run', false), frames = looks.bodies[look.body].anims[anim].frames;
  const playedAs = anim !== 'run' ? { as: 'run' } : {};
  return { ...look, own: [...look.own, ...Array.from({ length: RUN_VIEWS }, (_, view) => ({ anim, view, frames, ...playedAs }))] };
}

/**
 * Whether every layer a dressed look draws is drawn in every animation it plays, both strips listed - its body (a
 * beast race's own, helmed under a helm or a hood, with its own face there: forgeLayers.js beastOf), its hair, each
 * piece worn and the weapon in hand; a worn weapon only where it is drawn by design. With no listing, the index's
 * word alone. @param {any} look @param {Set<string> | null} listed the studio's listed strips (forgeLayers.js
 * forgeStripsOf)
 */
export function dressedWhole(look, listed, looks = LOOKS) {
  const drawn = looks.bodies?.[look.body]?.layers ?? {};
  const has = (/** @type {string} */ layer, /** @type {string} */ anim) => !!drawn[layer]?.includes(anim) &&
    (!listed || (listed.has(layerPath(look.body, layer, anim)) && listed.has(layerPath(look.body, layer, anim, true))));
  if (look.race && drawn[`body_${look.race}`] && !forgeLookAnims(look).every((anim) => has(`body_${look.race}`, anim))) return false;
  const seen = new Set();
  return [...look.records, ...look.own].every((rec) => {
    const stacked = lookAs(look, rec, looks), anim = rec.anim, at = `${anim}|${rec.worn ?? ''}|${rec.mirror ? 'mirror' : ''}`;
    if (seen.has(at)) return true;
    seen.add(at);
    const beast = beastOf(stacked, anim, looks);
    // a beast's own face where the index draws one; else none, never a man's (layersOf)
    const own = (/** @type {string} */ layer) => (beast && beast.face(layer) !== layer && !drawn[beast.face(layer)]) || has(beast ? beast.face(layer) : layer, anim);
    const held = heldLayerOf(stacked, anim, looks);   // a person's bare fist or weapon worn holds nothing
    return (!stacked.hair || has(stacked.hair.layer, anim)) &&
      stacked.gear.every((/** @type {string} */ layer) => wornWeapon(layer) || own(layer)) &&
      has(beast?.body ?? 'body', anim) && (held ? has(held, anim) : !!look.person) &&
      (!look.mounted || has(HORSE_LAYER, anim));
  }) && offAnims(look).every((anim) => has(look.off, anim));   // a brace's or a pair's left-hand weapon in its own frames
}

/** @type {Map<string, number>} each dressed look's archive, by its key */
const dressed = new Map();
/** Each dressed archive's look key, the least recently asked first. @type {Map<number, string>} */
const keyOf = new Map();
/** The dressed archives whose pictures were let go (forgetDressed), each registered afresh when its look is asked. */
const forgotten = new Set();
let registrations = 0;

/** @type {Map<number, any>} each dressed archive's look */
const dressedLooks = new Map();
/** The look a dressed archive draws, or null. @param {number} archive */
export const dressedLookOf = (archive) => dressedLooks.get(archive) ?? null;

/** A dressed look's key: everything its pictures are drawn from. @param {any} look */
export const dressedKey = (look) => JSON.stringify([look.base, look.race ?? '', look.weapon, look.off ?? '', look.bow ?? '', look.staff ?? '',
  look.gear, Object.entries(look.dyes ?? {}).sort(), look.records.map((/** @type {any} */ rec) => rec.anim).join(),
  look.hair ? `${look.hair.layer} ${look.hair.colour}` : '', look.own.map((/** @type {any} */ rec) => `${rec.anim}${rec.worn ? `:${rec.worn}` : ''}`).join(),
  look.sheath ? [look.sheath.gear, Object.entries(look.sheath.dyes ?? {}).sort()] : '', look.coat ?? 0]);

/**
 * A dressed look's archive: registered with the texture door the first time the look is asked (its records' frames
 * and its own moves', composed when first drawn), the same archive after. Null where the studio's strips are not
 * installed, the look is not whole, or every archive is taken and none can be given to it (recycledFor). A look
 * forgotten is registered again, so its frames are composed together again, under its own archive.
 * @param {any} asked @param {{ strips: { listed: Set<string>, strip: (path: string) => Promise<any> } | null,
 *   register: (entries: any[]) => number, looks?: any }} io
 */
export function dressedArchive(asked, { strips, register, looks = LOOKS }) {
  const key = dressedKey(asked);   // the look asked: the same archive each time, its blows settled as it is registered
  const known = dressed.get(key);
  if (known != null) {   // asked: the last to be given away
    keyOf.delete(known);
    keyOf.set(known, key);
  }
  if (known != null && !forgotten.has(known)) return known;
  if (!strips) return known ?? null;
  const look = settledBlows(asked, strips.listed, looks);
  if (known == null && !dressedWhole(look, strips.listed, looks)) return null;
  const old = known == null && dressed.size >= DRESSED_KEPT ? recycledFor(look) : null;
  const archive = known ?? old?.archive ?? (dressed.size < DRESSED_KEPT ? DRESSED_ARCHIVE + 2 * dressed.size : null);
  if (archive == null) return null;
  forgotten.delete(archive);
  const entries = dressedEntries(look, archive, strips.strip, looks);
  if (old) entries.push(...leftOver(old.look, look, archive));
  register(entries);
  if (known == null) {
    addForgeArchive(archive, look, false);
    addForgeArchive(archive + 1, look, true);
    dressed.set(key, archive);
    keyOf.set(archive, key);
    dressedLooks.set(archive, look);
  }
  return archive;
}

/**
 * An archive every block of which is taken, given to `look`: the least recently asked that no person and no foe holds,
 * a forgotten one first, with as many records and own moves as `look` (the stand-in an archive is first read with keeps
 * its record count). Everything keyed by it is let go (forgeRecycle.js). Null where none can be given.
 * @param {any} look @returns {{ archive: number, look: any } | null}
 */
function recycledFor(look) {
  if (!forgeRecycles()) return null;
  const fits = (/** @type {number} */ archive) => {
    const was = dressedLooks.get(archive);
    return !!was && was.records.length === look.records.length && was.own.length === look.own.length &&
      !wornByPeople(archive) && !foesHold(archive);
  };
  let archive = null;
  for (const at of keyOf.keys()) if (forgotten.has(at) && fits(at)) { archive = at; break; }
  if (archive == null) for (const at of keyOf.keys()) if (fits(at)) { archive = at; break; }
  if (archive == null) return null;
  const was = dressedLooks.get(archive);
  dressed.delete(/** @type {string} */ (keyOf.get(archive)));
  keyOf.delete(archive);
  dressedLooks.delete(archive);
  forgotten.delete(archive);
  forgeRecycled(archive);
  forgeRecycled(archive + 1);
  return { archive, look: was };
}

/** The frames `was` registered at `archive` and its own moves' that `look` has not: answered with nothing. */
function leftOver(/** @type {any} */ was, /** @type {any} */ look, /** @type {number} */ archive) {
  const fileName = `studio:${LAYER_DIR}/${look.body}#dressed-${archive}.${registrations}`;
  return [
    ...was.records.flatMap((/** @type {any} */ rec, /** @type {number} */ record) => emptyFrames(archive, record, look.records[record]?.frames ?? 0, rec.frames, fileName)),
    ...was.own.flatMap((/** @type {any} */ rec, /** @type {number} */ record) => emptyFrames(archive + 1, record, look.own[record]?.frames ?? 0, rec.frames, fileName)),
  ];
}

/** A dressed look's texture-door entries: its records at `archive`, its own moves beside it, each frame rebuilt by its
 *  `build` once its picture was let go (readOnly). */
function dressedEntries(/** @type {any} */ look, /** @type {number} */ archive, /** @type {(path: string) => Promise<any>} */ strip, /** @type {any} */ looks) {
  const own = archive + 1;
  const fileName = `studio:${LAYER_DIR}/${look.body}#dressed-${archive}.${++registrations}`;   // a source of its own each time
  /** @type {any[]} */
  const entries = [];
  const group = composeGroup(), ownGroup = composeGroup(), made = frameMaker(archive), ownMade = frameMaker(own);
  look.records.forEach((/** @type {any} */ rec, /** @type {number} */ record) => {
    for (let frame = 0; frame < rec.frames; frame++) {
      const key = rec.keys?.[frame] ?? frame;   // the class record's keyed frame, as the class archive plays it
      entries.push({ archive, record, frame, studio: true, standIn: true, readOnly: true, fileName,
        build: made(record, frame, group.add(rec.anim, async () => ({ ...(await buildKeptHeld(archive, record, frame, composeRecord(look, look.base, record, rec, key, strip, looks))), scale: FORGE_MOVES_SCALE }))) });
    }
  });
  look.own.forEach((/** @type {any} */ rec, /** @type {number} */ record) => {
    const stacked = lookAs(look, rec, looks), batch = `${rec.anim}${rec.worn ? `:${rec.worn}` : ''}${rec.mirror ? ':mirror' : ''}`;
    // a move on a class record's canvas (a person's weapon worn) stands as that record does; any other on its own cell
    const onRecord = ownOnRecord(look, rec, looks);
    const { cell, root } = onRecord ? { cell: null, root: null } : lookCell(stacked, rec.anim, looks);
    for (let frame = 0; frame < rec.frames; frame++) {
      const pic = () => (onRecord ? composeRecord(stacked, look.base, /** @type {number} */ (rec.record), onRecord, rec.keys?.[frame] ?? frame, strip, looks)
        : composeFrame(stacked, rec.anim, rec.view, frame, /** @type {any} */ (cell), /** @type {any} */ (root), strip, looks).then((picture) => laidOnGround(rec.anim, picture)));
      entries.push({ archive: own, record, frame, studio: true, standIn: true, readOnly: true, fileName,
        build: ownMade(record, frame, ownGroup.add(batch, async () => ({ ...(await buildKeptHeld(own, record, frame, pic())), scale: FORGE_MOVES_SCALE }))) });
    }
  });
  return entries;
}

/**
 * Let a dressed look's pictures go, its records' and its own moves': none draws it now (characters/enemy/foeWeapon.js
 * sweepDressed). A frame still drawn is the GPU's; one asked again is composed again. Answers how many went.
 * @param {number} archive @param {(archive: number) => number} release the texture door's (releaseVendorArchive)
 */
export function forgetDressed(archive, release) {
  if (!isDressedArchive(archive) || forgotten.has(archive) || !keyOf.has(archive)) return 0;
  forgotten.add(archive);
  return release(archive) + release(archive + 1);
}

/** The people drawn in a dressed look - the player's own sprite, another player's - each with the archives it holds. */
const PEOPLE = new Map();
/** Whether a foe's billboard or stand still holds an archive: characters/enemy/foeWeapon.js answers once it loads. */
let foesHold = (/** @type {number} */ archive) => archive < 0;

/** Who answers whether a foe holds an archive (foeWeapon.js). @param {(archive: number) => boolean} test */
export function setFoeHolds(test) { foesHold = test; }

/** Whether some person draws or composes `archive`. @param {number} archive */
export function wornByPeople(archive) {
  for (const held of PEOPLE.values()) if (held.has(archive)) return true;
  return false;
}

/**
 * Hold the dressed archives `holder` draws or composes; none lets go of them all. A person's look stays on screen
 * after its foes are gone, so the foes' sweep keeps it (foeWeapon.js sweepDressed). One let go that no person and no
 * foe holds lets its pictures go at once; one a foe holds is left to the foes' sweep.
 * @param {any} holder @param {Iterable<number | null | undefined>} [archives] @param {(archive: number) => number} [release]
 */
export function holdDressed(holder, archives = [], release = releaseVendorArchive) {
  const was = PEOPLE.get(holder);
  const now = new Set([...archives].filter((archive) => isDressedArchive(archive)));
  if (now.size) PEOPLE.set(holder, now);
  else PEOPLE.delete(holder);
  for (const archive of was ?? []) if (!now.has(archive) && !wornByPeople(archive) && !foesHold(archive)) forgetDressed(archive, release);
}

/** Forget every dressed look (tests). */
export function _resetDressed() { dressed.clear(); keyOf.clear(); dressedLooks.clear(); forgotten.clear(); PEOPLE.clear(); }
