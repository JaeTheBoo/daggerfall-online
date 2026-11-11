// @ts-check
// Daggerfall's placed people (the NPC flats: shopkeepers, nobles, guards, children) in the forge's own art. Each record
// is a person of its own, drawn at the forge's scale in a stand-in archive beside its own (FORGE_PEOPLE_ARCHIVE plus
// its number, the same record), since each NPC archive stands at a pixel density of its own. Kept light: drawnFlat
// (nudeFlats.js) reads it wherever a placed person is stood.

/** The base of the forged people's archives: 61000 plus the NPC archive's number. */
export const FORGE_PEOPLE_ARCHIVE = 61000;
/** The last of them: an archive's number is at most 511. */
export const FORGE_PEOPLE_LAST = FORGE_PEOPLE_ARCHIVE + 511;

/** @type {Set<string>} each `${archive}_${record}` the studio draws in the forge's art */
const _drawn = new Set();

/** The forged picture of placed person `archive` `record`: [its stand-in archive, its record], or null while the studio
 *  draws none. @param {number} archive @param {number} record @returns {[number, number] | null} */
export function forgedPerson(archive, record) {
  return _drawn.has(`${archive}_${record}`) ? [FORGE_PEOPLE_ARCHIVE + archive, record] : null;
}

/** Whether `archive` is one of the forged people's. @param {number} archive */
export const isForgePeopleArchive = (archive) => archive >= FORGE_PEOPLE_ARCHIVE && archive <= FORGE_PEOPLE_LAST;

/** The studio holds every strip of `archive` `record`: drawn from now. @param {number} archive @param {number} record */
export function markForgedPerson(archive, record) {
  _drawn.add(`${archive}_${record}`);
}

/** The studio's people forgotten, before it registers its pictures again. */
export function clearForgedPeople() {
  _drawn.clear();
}
