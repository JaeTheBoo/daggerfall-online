// @ts-check
// The regard a quest gives where the server holds the guilds (src/net/realm/actKinds.js STANDING_KIND), read from what
// the server holds: a script's own `change repute with` line, its amount and how often the script says it, and the
// faction its person may stand in as the script declares that person; and a questline's ending, the standing its sheet
// names (questlines/qlRewards.js). The page says which line ran and which ending settled; nothing else is its word.
import { questLines } from './questRolls.js';
import { Quest } from '../../src/systems/quest/quest.js';
import { LegalRepute } from '../../src/systems/quest/actions.js';
import { Person, getIndividualFactionID } from '../../src/systems/quest/person.js';
import { factionsTable } from '../../src/systems/quest/tables.js';
import { parseInt as questParseInt } from '../../src/systems/quest/parseUtils.js';
import { sheetFor } from '../../src/systems/questlines/qlSheets.js';
import { standingMovesOf } from '../../src/systems/questlines/qlRewards.js';
import { FACTION_TYPES } from '../../src/formats/factionFile.js';
import { ORDERS } from '../../src/systems/guild/guildFactions.js';
import { GUILD_REP_FACTIONS } from '../../src/net/realm/guildReps.js';
import { QUEST_NAME_RE, QUEST_SYMBOL_RE, QUEST_OUTCOME_RE, QUEST_REGARD_MOST } from '../../src/net/realm/questBook.js';

/** @typedef {[number, number, boolean]} Move a faction, the regard it moves by, and whether through its allies and tree */
const T = FACTION_TYPES;
const HELD = new Set(GUILD_REP_FACTIONS);
const whole = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
/** The script's lines past `qbn:`, its comments left out, as the parser reads its tasks. @param {string[]} lines */
const tasksOf = (lines) => {
  const at = lines.findIndex((l) => /^\s*qbn:/i.test(l));
  return at < 0 ? [] : lines.slice(at + 1).filter((l) => !/^\s*-/.test(l));
};
const LINE = /change repute with (?<target>[a-zA-Z0-9_.-]+) by (?<sign>[+-])(?<amount>\d+)/;

/** How many lines of `lines` move person `t`'s regard by `v`. @param {string[]} lines @param {string} t @param {number} v */
export function regardLinesOf(lines, t, v) {
  let n = 0;
  for (const l of tasksOf(lines)) {
    const g = LINE.exec(l)?.groups;
    if (g && g.target === t && (g.sign === '-' ? -1 : 1) * questParseInt(g.amount) === v) n++;
  }
  return n;
}

/** The quest action's own reader of a `legal repute` line (quest/actions.js LegalRepute), its amount signed. */
const LEGAL_LINE = new LegalRepute(null).pattern;
/** How many lines of `lines` move the legal standing by `v`. @param {string[]} lines @param {number} v */
export function legalLinesOf(lines, v) {
  let n = 0;
  for (const l of tasksOf(lines)) {
    const g = LEGAL_LINE.exec(l)?.groups;
    if (g && questParseInt(g.amount) === v) n++;
  }
  return n;
}

/** Person `t` as script `s` declares it, read as the game reads it with no world, or null. @param {string} s
 *  @param {string[]} lines @param {string} t */
function personOf(s, lines, t) {
  const decl = tasksOf(lines).find((l) => /^\s*person\s/i.test(l) && l.trim().split(/\s+/)[1] === t);
  if (!decl) return null;
  const quest = new Quest({ hooks: {} });
  quest.questName = s;
  try {
    return new Person(quest, decl.trim());
  } catch {
    return null;
  }
}

/** Whether faction `f` is questor faction `qf` or of its own tree, as a guild's hall seats its questor (person.js). */
const kinOf = (/** @type {number} */ f, /** @type {number} */ qf, /** @type {Map<number, any>} */ dict) =>
  qf > 0 && (f === qf || dict.get(f)?.parent === qf || dict.get(qf)?.parent === f);

/** Whether `f` may be the faction a person of faction type `name` stands in (person.js _getFactionTypeFactionID).
 *  @param {string} name @param {number} f @param {Map<number, any>} dict */
function typeFits(name, f, dict) {
  const table = factionsTable();
  if (!table.hasValue(name)) return false;
  const type = questParseInt(table.getValue('p3', name));
  const of = dict.get(f)?.type;
  if (type === -1) return [T.Daedra, T.God, T.Group, T.Subgroup].includes(of);
  if (type === T.KnightlyGuard) return Object.values(ORDERS).includes(/** @type {any} */ (f));
  if (type === T.MagicUser) return f === 40;
  if (type === T.Generic) return f === 450 || f === 844;
  if (type === T.Thieves) return f === 42;
  return of === type && !(type === T.Temple && f === 450);
}

/**
 * Whether person `p` may stand in faction `f`, by the ladder the game climbs (person.js setResource): a named person's
 * and an alliance's faction is the table's; a questor's is the take's questor's tree; a career's is its own, or the
 * region's people; a faction type's is one of that type. Where only the region would tell, a faction whose regard the
 * server holds is refused. @param {any} p @param {number} f @param {number} qf @param {Map<number, any>} dict
 */
export function personFits(p, f, qf, dict) {
  if (p.individualNPCName) return f === getIndividualFactionID(p.individualNPCName);
  if (p.careerAllianceName) {
    if (/^questor$/i.test(p.careerAllianceName)) return kinOf(f, qf, dict);
    const id = p._getCareerFactionID({ currentRegionPeople: () => -1 }, p.careerAllianceName);
    return id === -1 ? dict.get(f)?.type === T.People && !HELD.has(f) : f === id;
  }
  if (p.factionTypeName) return typeFits(p.factionTypeName, f, dict);
  return f === getIndividualFactionID(p.factionAllianceName);
}

/**
 * The moves `a` asks of the regard a quest gives (the home's ask: homeQuests.js), as the script and the sheet hold
 * them: `r` a line that ran (person `p`, amount `v`, faction `f`, the take's questor `qf`, given `c` times before),
 * once more than given only while the script says it that often; `o` the ending script `s` settled on, its standing
 * flat, a failure's none (online a failure costs no faction: qlLayer.js). @param {any} a @param {Map<number, any>} dict
 * @returns {Move[]}
 */
export function regardMovesOf(a, dict) {
  if (!a || typeof a.s !== 'string' || !QUEST_NAME_RE.test(a.s)) return [];
  const lines = questLines(a.s);
  if (!lines) return [];
  /** @type {Move[]} */
  const out = [];
  if (typeof a.o === 'string' && QUEST_OUTCOME_RE.test(a.o)) {
    const ending = (sheetFor(a.s)?.outcomes ?? []).find((/** @type {any} */ x) => x.id === a.o);
    if (ending && !ending.failure) for (const st of standingMovesOf(ending)) out.push([st.factionId, st.amount, false]);
  }
  const r = a.r;
  if (r && QUEST_SYMBOL_RE.test(r.p) && Number.isSafeInteger(r.v) && r.v !== 0 && Math.abs(r.v) <= QUEST_REGARD_MOST) {
    const p = whole(r.f) && whole(r.qf) && whole(r.c) && regardLinesOf(lines, r.p, r.v) > r.c ? personOf(a.s, lines, r.p) : null;
    if (p && personFits(p, r.f, r.qf, dict)) out.push([r.f, r.v, true]);
  }
  return out;
}
