// @ts-check
// The bard's instruments as items: the Lute, the Flute, the Recorder and the
// Tambourine, the four Daggerfall's own musicians play in its townsfolk's pictures. Each is a custom template past DFU's
// table (566-569), filed with the General Store's and the Pawn Shop's miscellany, so their shelves stock it by DFU's own
// custom-item loop and its rarity gate (shopStock.js). Its Use raises it into both hands (instrumentPlay.js); its picture
// in the pack is the forge's own (archive 566, a record a kind).
import {
  registerCustomTemplates,
  registerCustomItemsForGroup,
  registerItemUseHandler,
  registerTemplateLore,
  registerOwnItemImage,
  mintCondition,
  setItemFields,
} from '../item/itemTemplates.js';
import { addVendorTextures, vendorTextureCount } from '../textureReplacement.js';
import { APP_ROOT } from '../appRoot.js';
import { hudText } from '../notify.js';
import {
  LUTE_TEMPLATE,
  FLUTE_TEMPLATE,
  RECORDER_TEMPLATE,
  TAMBOURINE_TEMPLATE,
  INSTRUMENT_ARCHIVE,
  INSTRUMENT_KINDS,
  instrumentKind,
} from './instrumentIds.js';
import { raiseInstrument } from './instrumentPlay.js';

export { LUTE_TEMPLATE, FLUTE_TEMPLATE, RECORDER_TEMPLATE, TAMBOURINE_TEMPLATE, INSTRUMENT_ARCHIVE };

/** The group they are filed in: the miscellany the General Store and the Pawn Shop shelve. */
export const INSTRUMENT_GROUP = 'UselessItems2';

/** A row in DFU's ItemTemplates.txt columns. Rarity gates a shelf: none below a shop of that quality, and fewer the
 *  rarer (DaggerfallLoot.cs's custom loop). */
const row = (index, name, baseWeight, basePrice, rarity, record) =>
  Object.freeze({
    index,
    name,
    baseWeight,
    hitPoints: 400,
    capacityOrTarget: 0,
    basePrice,
    enchantmentPoints: 0,
    rarity,
    variants: 0,
    drawOrderOrEffect: 0,
    isBluntWeapon: false,
    isLiquid: false,
    isOneHanded: false,
    isIngredient: false,
    worldTextureArchive: INSTRUMENT_ARCHIVE,
    worldTextureRecord: record,
    playerTextureArchive: 0,
    playerTextureRecord: 0,
    stackable: false,
  });

export const INSTRUMENT_TEMPLATES = Object.freeze([
  row(LUTE_TEMPLATE, 'Lute', 1.5, 180, 12, 0),
  row(FLUTE_TEMPLATE, 'Flute', 0.3, 60, 8, 1),
  row(RECORDER_TEMPLATE, 'Recorder', 0.2, 35, 6, 2),
  row(TAMBOURINE_TEMPLATE, 'Tambourine', 0.6, 45, 6, 3),
]);
registerCustomTemplates(INSTRUMENT_TEMPLATES);

/** What each is, under its name. */
export const INSTRUMENT_LORE = Object.freeze({
  lute: 'A lute with a bowl of many narrow staves and a pegbox bent back. Six gut strings run over its carved rose. Bards play it in every court and tavern.',
  flute: 'A boxwood flute, held to the side and blown across its mouth hole. It has six finger holes and bone rings at its joints.',
  recorder: 'A pearwood recorder, blown through its beak. It has seven holes in front and one for the thumb. It is a shepherd\'s pipe, easy to learn.',
  tambourine: 'A frame drum of bent wood and vellum, with five pairs of brass jingles in its hoop. Strike it or shake it to keep the beat.',
});
INSTRUMENT_KINDS.forEach((kind, i) => registerTemplateLore(LUTE_TEMPLATE + i, INSTRUMENT_LORE[kind]));

/** The HUD's word as one is raised. */
export const RAISED_TEXT = 'Keys 1 to 8 play its notes. Attack plays the last note again. Use it again to put it away.';

export const instrumentItemsForGroup = (group) =>
  group === INSTRUMENT_GROUP ? INSTRUMENT_TEMPLATES.map((template) => template.index) : [];
registerCustomItemsForGroup(instrumentItemsForGroup);

/** Its Use: raised into both hands, the pack closed so it is seen; used again, lowered. */
export function useInstrument(item, collection = null, { say = hudText } = {}) {
  void collection;
  if (!instrumentKind(item?.templateIndex)) return null;
  const kind = raiseInstrument(item);
  if (kind) say(RAISED_TEXT);
  return { kind: 'instrument', popToHUD: true };
}
for (const template of INSTRUMENT_TEMPLATES) registerItemUseHandler(template.index, useInstrument);

/** Mint one. */
export function createInstrument(templateIndex) {
  if (!instrumentKind(templateIndex)) return null;
  return mintCondition(
    setItemFields({ group: INSTRUMENT_GROUP, templateIndex, material: 0, flags: 0, variant: 0, message: 0, stackCount: 1 }),
  );
}

// ── THEIR PICTURES ──────────────────────────────────────────────────
// Rendered by the forge (tools/sprite-forge/fpinstruments.py --icons) from the same models the hands hold, graded onto
// Daggerfall's tones and outlined dark as its icons are. Archive 566 exists only as this art (`standIn`).
export const INSTRUMENT_ICON_FILES = Object.freeze(
  INSTRUMENT_KINDS.map((kind, record) => Object.freeze({ archive: INSTRUMENT_ARCHIVE, record, frame: 0, file: `instruments/${kind}-icon.png` })),
);
for (const template of INSTRUMENT_TEMPLATES) {
  registerOwnItemImage(template.index, () => ({ archive: INSTRUMENT_ARCHIVE, record: template.worldTextureRecord }));
}

export const instrumentIconUrl = (file) =>
  new URL(`art/${file}`, APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/').href;

let _installed = false;
/** Register the pictures once. `fetchBytes` is the test's door. */
export function installInstrumentIcons({ fetchBytes = null } = {}) {
  if (_installed && vendorTextureCount() > 0) return 0;
  _installed = true;
  const load =
    fetchBytes ??
    (async (name) => {
      const response = await fetch(instrumentIconUrl(name));
      if (!response.ok) throw new Error(`${name}: ${response.status}`);
      return new Uint8Array(await response.arrayBuffer());
    });
  return addVendorTextures(
    INSTRUMENT_ICON_FILES.map(({ archive, record, frame, file }) => ({
      archive,
      record,
      frame,
      fileName: file,
      standIn: true,
      load: () => load(file),
    })),
  );
}
