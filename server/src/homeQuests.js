// @ts-check
// A home's quests (src/net/realm/questBook.js): the quest book as the held clock carries it, the judge asked to mint
// a taken quest's items on the home's seed, and the pieces of a pack frame that a take proves. The home's own
// methods call these, hold its queue and write its flags and its log; nothing here writes a store.
import { JUDGE_KEY_HEADER, JUDGE_PATH, JUDGE_WAIT_MS } from '../../src/net/realm/actKinds.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { QUEST_ROLL_KIND, questBookOf, questBookSeeded, questsAdopted, questPieceProved, guildRankHeld, questTakeByScript, questRegardGiven } from '../../src/net/realm/questBook.js';
import { questKeyParts, questStepsDone, questKilled, QUEST_FOES_MAX } from '../../src/net/realm/questBook.js';
import { questStepsAllDone, GUILD_INITIATIONS, questPieceMarks } from '../../src/net/realm/questBook.js';
import { groupHeld } from '../../src/net/realm/heldGroups.js';
import { printOf, stacks, stackKeyOf, countOf } from '../../src/net/realm/pieceBook.js';
import { judgeOn, askJudge } from './homeActs.js';
import { STANDING_KIND } from '../../src/net/realm/actKinds.js';
import { withServerSet } from '../../src/net/realm/saveOwners.js';
import { heldRepsOver } from '../../src/net/realm/standingReps.js';

/** @typedef {import('../../src/net/realm/questBook.js').QuestBook} QuestBook */
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/** The quest book of held character `h`, or null. @param {any} h @returns {QuestBook | null} */
export const questBookHeld = (h) => /** @type {any} */ (heldOf(h.heldClock) ?? newHeld()).qb ?? null;
/** The held clock `held` with the quest book `book`. @param {unknown} held @param {unknown} book */
export function clockQuested(held, book) {
  const clock = /** @type {any} */ ({ ...(heldOf(held) ?? newHeld()) });
  delete clock.qb;
  const qb = questBookOf(book);
  return qb ? { ...clock, qb } : clock;
}

/**
 * The book of `h` made ready as its page says hello: a seed where it had none, and once, the quests the save holds
 * taken in as they stand. Answers the book. @param {any} h @param {any} save @param {() => string} mint
 */
export function questsReady(h, save, mint) {
  const clock = heldOf(h.heldClock) ?? newHeld();
  const seeded = questBookSeeded(/** @type {any} */ (clock).qb ?? null, mint);
  return questsAdopted(seeded, save, printOf, clock.seconds);
}

/**
 * What the judge is asked to mint a take's items by: the script, the seed and the roll, the level the home holds,
 * the questor's faction and the region's prices as the page said them, and the questor's guild only where the save
 * the home holds has its character a member, at no higher a rank than that save says.
 * @param {any} m the page's take @param {QuestBook} book @param {any} save @param {number} level
 */
export function questAskOf(m, book, save, level) {
  const rank = record(m.g) ? guildRankHeld(save, m.g.gg) : null;
  const g = rank == null ? {} : { g: { gg: m.g.gg, rk: Math.min(m.g.rk, rank), pw: m.g.pw } };
  // the character's own gender, as its save holds it: a magic piece and an artifact are made for the one who earns them
  const gd = save?.gender === 'female' ? { gd: 1 } : {};
  return { k: QUEST_ROLL_KIND, s: m.s, sd: book.sd, n: m.n, lv: level, f: m.f, rp: m.rp, ...g, ...gd };
}

/**
 * The judge's mint for `ask`: `{ gold, items }` by symbol, the kinds of foe the script names (`foes`) and each reward's
 * steps (`steps`, questSteps.js), and the questor faction the take keeps (`qf`), or null
 * when it cannot be reached, holds no such script or did not answer well. @param {any} env @param {Record<string, unknown>} ask
 * @returns {Promise<{ gold: Record<string, number>, items: Record<string, any>, foes: number[], steps: unknown, qf: number } | null>}
 */
export async function askQuestRoll(env, ask) {
  if (!judgeOn(env)) return null;
  const init = {
    method: 'POST',
    headers: { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: String(env.GS_JUDGE_KEY) },
    body: JSON.stringify(ask),
    signal: AbortSignal.timeout(JUDGE_WAIT_MS),
  };
  try {
    const svc = env.JUDGE;
    const res =
      typeof svc?.fetch === 'function'
        ? await svc.fetch(new Request(`https://judge${JUDGE_PATH}`, init))
        : await fetch(`${env.GS_JUDGE_URL}${JUDGE_PATH}`, init);
    const out = await res.json().catch(() => null);
    if (out?.ok !== true || !record(out.gold) || !record(out.items)) return null;
    const foes = (Array.isArray(out.foes) ? out.foes : []).filter((t) => Number.isSafeInteger(t) && t >= 0).slice(0, QUEST_FOES_MAX);
    // the questor faction the judge let the take keep, none where it named none (game-server/src/questorFaction.js)
    const qf = Number.isSafeInteger(out.qf) && out.qf >= 0 ? out.qf : 0;
    return { gold: out.gold, items: out.items, foes, steps: out.steps ?? null, qf };
  } catch {
    return null;
  }
}

/** The print of each piece of a mint, how many it is, whether it is known and its wear, by its symbol.
 *  @param {Record<string, any>} items @returns {Record<string, [string, number, number, number]>} */
export const questPrints = (items) =>
  Object.fromEntries(
    Object.entries(items).map(([sym, it]) => [
      sym,
      [printOf(it), countOf(it), it?.isIdentified === true ? 1 : 0, Number.isSafeInteger(it?.currentCondition) && it.currentCondition >= 0 ? it.currentCondition : -1],
    ]),
  );

/** The piece `it` as the judge minted it, by its marks: known or not, at its wear. @param {any} it
 *  @param {{ known: boolean, wear: number | null }} marks */
export function mintedCopy(it, marks) {
  const out = { ...it };
  if (marks.known) out.isIdentified = true;
  else if (out.isIdentified !== undefined) out.isIdentified = false;
  if (marks.wear !== null) out.currentCondition = marks.wear;
  return out;
}

/**
 * The arrivals of a pack frame that a take proves: a piece that names a quest's item by its key and is the piece the
 * judge minted for it, once the server holds the steps its script asks before it gives that piece, the character
 * seated in `rooms` (questBook.js questStepsDone); before, where the home holds the rules, it waits. Answers the book
 * after, the arrivals proved and those that wait by their ids, the room each stacking kind is given, and each single
 * piece proved as the judge minted it (`copies`: what is known of it and its wear are the mint's).
 * @param {QuestBook | null} book @param {any[]} arrivals @param {{ rooms?: readonly string[], log?: boolean }} [at]
 */
export function questArrivals(book, arrivals, { rooms = [], log = true } = {}) {
  let b = questBookOf(book);
  /** @type {Set<string>} */
  const proved = new Set();
  /** @type {Set<string>} */
  const waits = new Set();
  /** @type {Record<string, number>} */
  const room = {};
  /** @type {Map<string, any>} */
  const copies = new Map();
  for (const a of arrivals) {
    if (a?.k !== 'quest' || typeof a.it?.questKey !== 'string') continue;
    const k = questKeyParts(a.it.questKey);
    const take = k ? (b?.t ?? []).find((t) => t.s === k.s && t.n === k.n) : null;
    if (take && k && !log && !questStepsDone(take, k.sym, rooms)) {
      waits.add(a.i);
      continue;
    }
    const v = questPieceProved(b, a.it.questKey, printOf(a.it));
    if (!v.ok) continue;
    b = v.book;
    proved.add(a.i);
    if (stacks(a.it)) room[stackKeyOf(a.it)] = (room[stackKeyOf(a.it)] ?? 0) + v.many;
    const marks = !stacks(a.it) && take && k ? questPieceMarks(take, k.sym) : null;
    if (marks) copies.set(a.i, mintedCopy(a.it, marks));
  }
  return { book: b, proved, waits, room, copies };
}

/** The book after the game server told kills of foe kinds `kinds`, one take each (questBook.js questKilled).
 *  @param {QuestBook | null} book @param {number[]} kinds */
export const questKillsSeen = (book, kinds) => kinds.reduce((b, t) => questKilled(b, t), questBookOf(book));
/**
 * What the home's log says of kills `kinds` against `book`, where a take counts kills at all: each kind with the
 * take it is counted for, or that none wanted it. Null where no take counts a kill.
 * @param {any} book @param {number[]} kinds
 */
export function questKillsWord(book, kinds) {
  let b = questBookOf(book);
  if (!(b?.t ?? []).some((take) => (take.fo ?? []).length)) return null;
  const said = [];
  for (const t of kinds.slice(0, 8)) {
    const take = (b?.t ?? []).find((x) => (x.fo ?? []).includes(t) && !(x.kt ?? []).includes(t)) ?? null;
    said.push(take ? `${t} for ${take.s}|${take.n}${take.w ? ' (won)' : ''}` : `${t} for none`);
    b = questKilled(b, t);
  }
  return said.join(', ');
}

/**
 * The home's save `text` with a quest's regard counted where the server holds the guilds: the judge moves it on the
 * save as `a` asks (game-server/src/questRegard.js: a success's to questor faction `q`, script `s`'s ending `o`, or
 * its line `r`; or a raid's region `rd`, guildActs.js raidStood), and the held regard is kept from its answer
 * (standingReps.js: the guilds', or every faction's). Null where it moved nothing.
 * @param {any} env @param {string} id @param {string} text @param {Record<string, unknown>} a
 */
export async function questStanding(env, id, text, a) {
  const r = await askJudge(env, id, STANDING_KIND, a, text);
  const save = r.ok ? JSON.parse(text) : null;
  if (!save || !r.set?.factionRep) return null;
  // an initiation's join answers the memberships beside the regard (guildActs.js initiationJoined)
  const joined = r.set.guildMemberships ? { guildMemberships: r.set.guildMemberships } : {};
  return JSON.stringify(withServerSet(save, { factionRep: heldRepsOver(save.factionRep, r.set.factionRep), ...joined }));
}

/**
 * The judge's ask for what a quest's end gives where the server holds the guilds, or null for none: a success's regard
 * to its take's questor, the ending its questline's sheet names, and for a guild's initiation (`j`) the join, once
 * the server holds the steps of every reward it gives with the character seated in `rooms` (or the home only watches,
 * `log`). A script the home took no part in gives nothing.
 * @param {QuestBook | null} book @param {any} m the page's end @param {{ rooms?: readonly string[], log?: boolean }} [at]
 */
export function questEndAsk(book, m, { rooms = [], log = false } = {}) {
  const take = questTakeByScript(book, m.s);
  const q = m.ok === 1 && take?.f ? { q: take.f } : {};
  const o = take && typeof m.o === 'string' ? { s: m.s, o: m.o } : {};
  const j = m.ok === 1 && take && GUILD_INITIATIONS.includes(take.s) && (log || questStepsAllDone(take, rooms)) ? { j: take.s } : {};
  return q.q || o.o || j.j ? { ...q, ...o, ...j } : null;
}

/** What a won initiation's end tells its page where the server holds the guilds: the memberships of the home's save
 *  `text`, joined or not, so the page's own join is the home's. @param {any} take @param {any} m @param {string} text */
export function questJoinTold(take, m, text) {
  const save = groupHeld('guilds') && m.ok === 1 && GUILD_INITIATIONS.includes(take?.s) ? JSON.parse(text) : null;
  return save?.guildMemberships ? { set: { guildMemberships: save.guildMemberships } } : {};
}

/**
 * The judge's ask for a `change repute with` line the page says ran (questBook.js `rep`), or null where the home took
 * no part in its script: the line's person, amount and faction, the take's questor and how often the line was given.
 * @param {QuestBook | null} book @param {any} m
 */
export function questLineAsk(book, m) {
  const take = questTakeByScript(book, m.s);
  return take ? { s: m.s, r: { p: m.p, v: m.v, f: m.f, qf: take.f ?? 0, c: questRegardGiven(take, m.p, m.v) } } : null;
}
