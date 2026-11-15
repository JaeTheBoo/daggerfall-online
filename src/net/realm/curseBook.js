// @ts-check
// The curses the home holds while the `curses` group is the server's (ownedFields.js OWN_HELD_GROUPS): an infection
// the game server rolled on a foe's blow, and the curse it turns into, on the save's activeEffects. A merge takes the
// page's effects but for these: a curse the home does not hold is dropped, and one it holds stands, with the page's
// view of its inner state (a dream played, a beast's shape) under the home's word on what it is. The keys are the
// systems' own (pinned by test), named here so the relay need not carry the systems.

/** The three infections that end in a curse, as infection.js INFECTION keys them. */
export const CURSE_INFECTIONS = Object.freeze(['Vampirism-Infection', 'Werewolf-Infection', 'Wereboar-Infection']);
/** The two curses, as lycanthropy.js and vampirism.js key their entries. */
export const CURSE_KEYS = Object.freeze(['Lycanthropy-Curse', 'Vampirism-Curse']);
/** A lifelong disease's days of symptoms, the marker an infection carries (diseases.js PERMANENT_DISEASE_VALUE). */
export const CURSE_PERMANENT_DAYS = 0xff;
/** Held minutes an infection waits before it may turn: four whole days (infection.js TURN_AFTER_DAYS is `> 3`). */
export const CURSE_TURN_HELD_MINUTES = 4 * 24 * 60;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/** Whether `a` is a curse's entry: an infection of the three, or a curse of the two. @param {any} a */
export const isCurseEntry = (a) =>
  record(a) &&
  ((a.kind === 'disease' && CURSE_INFECTIONS.includes(a.infection)) ||
    (a.kind === 'racialOverride' && CURSE_KEYS.includes(a.key)));

/** An entry's name among the curses: an infection by its key, a curse by its own. @param {any} a */
const nameOf = (a) => (a.kind === 'disease' ? `i:${a.infection}` : `c:${a.key}`);

/** What the home's word on an entry is: what it is, where and when it was caught, and whether it has ended. */
const OWN_KEYS = Object.freeze(['kind', 'permanent', 'infection', 'disease', 'startingDay', 'regionIndex', 'hm', 'deployed', 'ended', 'racial', 'key', 'infectionType', 'clan']);

/**
 * The page's effects with the curses the home holds, in the page's order: its other entries as they stand, each curse
 * the home holds as the page shows it under the home's own word (OWN_KEYS), and after them each the page shows none
 * of, as the home holds it. Answers the page's own list when that is what it already says.
 * @param {unknown} page @param {unknown} have @returns {any}
 */
export function cursesOver(page, have) {
  const theirs = Array.isArray(page) ? page : [];
  const held = new Map((Array.isArray(have) ? have : []).filter(isCurseEntry).map((h) => [nameOf(h), h]));
  const out = [];
  for (const p of theirs) {
    if (!isCurseEntry(p)) out.push(p);
    else if (held.has(nameOf(p))) {
      const h = held.get(nameOf(p));
      held.delete(nameOf(p));
      // in the page's own order, so a page that says the home's word is answered with its own list
      const shown = { ...p };
      for (const k of OWN_KEYS) {
        if (Object.hasOwn(h, k)) shown[k] = h[k];
        else delete shown[k];
      }
      out.push(shown);
    }
  }
  out.push(...held.values());
  return Array.isArray(page) && JSON.stringify(out) === JSON.stringify(page) ? page : out;
}

/**
 * An infection the game server rolled laid on `save` (infection.js startInfection's gates): a character below level
 * 2 catches nothing, nor one that carries a curse, the same infection, or the other lycanthropy. `day` is the day of
 * the save's own clock, `hm` the home's held minute. Answers whether it was laid.
 * @param {any} save @param {string} key @param {{ day: number, hm: number, regionIndex?: number }} at
 */
export function curseCaught(save, key, { day, hm, regionIndex = -1 }) {
  if (!record(save) || !CURSE_INFECTIONS.includes(key) || !((save.level ?? 0) >= 2)) return false;
  const effects = Array.isArray(save.activeEffects) ? save.activeEffects : [];
  const live = effects.filter((a) => isCurseEntry(a) && !a.ended);
  if (save.racialOverridePending || live.some((a) => a.kind === 'racialOverride')) return false;
  const were = (/** @type {string} */ k) => k !== CURSE_INFECTIONS[0];
  if (live.some((a) => a.infection === key || (were(key) && were(a.infection)))) return false;
  save.activeEffects = [...effects, infectionEntry(key, { day, hm, regionIndex })];
  return true;
}

/**
 * The save text `text` with the infections of events `evs` laid on it (curseCaught), caught on the save's own day and
 * the held minute `hm`, or null when it lays none. @param {unknown} text @param {any[]} evs @param {number} hm
 */
export function cursesOnText(text, evs, hm) {
  let save = null;
  try {
    save = typeof text === 'string' ? JSON.parse(text) : null;
  } catch {
    save = null;
  }
  if (!record(save)) return null;
  const sky = Number(save.classicMinutes);
  const day = Number.isFinite(sky) ? Math.floor(sky / 1440) : 0;
  const laid = evs.filter((ev) => curseCaught(save, ev?.i, { day, hm, regionIndex: ev?.r ?? -1 }));
  return laid.length ? JSON.stringify(save) : null;
}

/** An infection's entry as infection.js createInfection makes it, with the held minute it was caught. */
function infectionEntry(/** @type {string} */ key, /** @type {{ day: number, hm: number, regionIndex: number }} */ at) {
  return {
    kind: 'disease',
    permanent: true,
    infection: key,
    disease: null,
    daysOfSymptomsLeft: CURSE_PERMANENT_DAYS,
    statMods: {},
    startingDay: at.day,
    dreamScheduled: false,
    dreamPlayed: false,
    deathScheduled: false,
    deployed: false,
    regionIndex: at.regionIndex,
    hm: at.hm,
  };
}
