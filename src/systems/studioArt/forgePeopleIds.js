// @ts-check
// Daggerfall's placed people (the NPC flats: shopkeepers, nobles, guards, children) in the forge's own art. Each person
// is dressed by rule (forgeStanding.js), and each distinct look is a picture of its own: an archive from
// FORGE_PEOPLE_ARCHIVE, taken the first time that look is drawn. Kept light: drawnFlat (nudeFlats.js) asks it wherever
// a placed person is stood, and the studio sets its door once its strips are listed.

/** The first of the forged people's archives. */
export const FORGE_PEOPLE_ARCHIVE = 61000;
/** The last of them: 512 looks in all. */
export const FORGE_PEOPLE_LAST = FORGE_PEOPLE_ARCHIVE + 511;

/** Whether `archive` is one of the forged people's. @param {number} archive */
export const isForgePeopleArchive = (archive) => archive >= FORGE_PEOPLE_ARCHIVE && archive <= FORGE_PEOPLE_LAST;

/** @type {Map<number, any> | null} the faction table a person's role is read from (townTalk.js sets it) */
let _factions = null;
/** The faction table (FACTION.TXT's rows by id), once read. @param {Map<number, any> | null} dict */
export function setStandingFactions(dict) {
  _factions = dict ?? null;
  if (_factions) _landed?.();
}
/** The faction table, or null before it is read. */
export const standingFactions = () => _factions;

/** How long a place's people wait for the faction table, ms, once: the boot reads it beside the first place. */
export const FACTIONS_WAIT_MS = 4000;
/** @type {Promise<void> | null} */
let _waiting = null;
/** @type {(() => void) | null} */
let _landed = null;
let _waited = false;
/**
 * What a place's builder awaits before it dresses its people (drawnFlat is asked once a place): the faction table, while
 * the studio dresses people and the table is not read, at most FACTIONS_WAIT_MS and only the first time. Null where
 * there is nothing to wait for.
 */
export function standingFactionsReady(atMost = FACTIONS_WAIT_MS) {
  if (_factions || !_door || _waited) return null;
  _waiting ??= new Promise((resolve) => {
    const timer = setTimeout(resolve, atMost);
    _landed = () => { clearTimeout(timer); resolve(undefined); };
  }).then(() => { _waited = true; _landed = null; });
  return _waiting;
}

/** Test seam: the faction table's wait not yet taken. */
export function _resetFactionsWait() {
  _waiting = null;
  _landed = null;
  _waited = false;
}

/** @typedef {(who: any, archive: number, record: number, drawn: [number, number]) => ([number, number] | null)} PeopleDoor */
/** @type {PeopleDoor | null} */
let _door = null;

/** The studio's door to the forged people, or null to draw none. @param {PeopleDoor | null} door */
export function setForgePeopleDoor(door) {
  _door = typeof door === 'function' ? door : null;
}

/** The forged picture of placed person `who`, born as `archive` `record` and drawn without the forge as `drawn` (a
 *  clothed stand-in, or the flat itself): [its archive, its record], or null while the studio draws none of its look.
 *  @param {any} who @param {number} archive @param {number} record @param {[number, number]} [drawn] */
export function forgedPerson(who, archive, record, drawn = [archive, record]) {
  return who && _door ? _door(who, archive, record, drawn) : null;
}
