// @ts-check
// The forged people's pictures (forgePeopleIds.js): each NPC flat record forgeLooks.json `people` names, composed from
// the bodies' and the wardrobe's layers in its own pose, every frame its record has in Daggerfall (so its flat animates
// as before), facing the camera as a flat does. A record is drawn only when the studio holds every strip it stacks;
// until then its person keeps Daggerfall's picture.
import LOOKS from './forgeLooks.json' with { type: 'json' };
import { composeFrame, layerPath, layersOf, lookCell, LAYER_DIR } from './forgeLayers.js';
import { FORGE_MOVES_SCALE } from './forgeMoves.js';
import { FORGE_PEOPLE_ARCHIVE, clearForgedPeople, markForgedPerson } from './forgePeopleIds.js';

/** A placed person's look: its body, its race's skin, what it wears and dyes, and what it holds. @param {any} who */
export const personLook = (who) => ({ body: who.body, race: who.race ?? null, gear: who.gear ?? [], dyes: who.dyes ?? {},
  weapon: who.held ?? null, records: [], own: [] });

/** Whether the studio holds every strip `who` stacks in its pose: each layer the body draws there, both its strips.
 *  @param {any} who @param {Set<string>} listed */
export function personWhole(who, listed, looks = LOOKS) {
  const look = personLook(who);
  const drawn = looks.bodies?.[look.body]?.layers ?? {};
  if (!look.gear.every((g) => drawn[g]?.includes(who.anim))) return false;   // a garment not drawn there: never bare
  return layersOf(look, who.anim, looks).every((layer) =>
    listed.has(layerPath(look.body, layer, who.anim)) && listed.has(layerPath(look.body, layer, who.anim, true)));
}

/**
 * The texture door's entries for every placed person the studio holds whole: each frame of its record in its stand-in
 * archive, at the forge's scale, built when first asked; each marked drawn for drawnFlat.
 * @param {{ listed: Set<string>, strip: (path: string) => Promise<any> }} strips forgeLayers.js forgeStripsOf
 */
export function forgePeopleEntries(strips, looks = LOOKS) {
  clearForgedPeople();
  const out = [];
  for (const [num, recs] of Object.entries(/** @type {any} */ (looks).people ?? {})) {
    const archive = FORGE_PEOPLE_ARCHIVE + Number(num);
    for (const [r, who] of Object.entries(/** @type {Record<string, any>} */ (recs))) {
      if (!personWhole(who, strips.listed, looks)) continue;
      const record = Number(r);
      const look = personLook(who);
      const { cell, root } = lookCell(look, who.anim, looks);
      const fileName = `studio:${LAYER_DIR}/${look.body}#people${num}`;
      for (let frame = 0; frame < who.frames; frame++) {
        const key = who.keys?.[frame] ?? frame;
        out.push({ archive, record, frame, studio: true, standIn: true, fileName,
          build: async () => ({ ...(await composeFrame(look, who.anim, 0, key, cell, root, strips.strip, looks)),
            scale: FORGE_MOVES_SCALE }) });
      }
      markForgedPerson(Number(num), record);
    }
  }
  return out;
}
