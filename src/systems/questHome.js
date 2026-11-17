// @ts-check
// The page's quests under its home (net/realm/questBook.js). The home decides what a quest pays: it hands the page a
// seed as it says hello, and the page mints each quest's items on it (quest/item.js), so what an offer shows is what
// the judge mints on the same seed. A quest taken is told to the home, whose answer carries what the judge minted;
// where a piece differs it is laid over the page's own, in the same record. A quest that ends is told too. With no
// home, a quest mints on its own dice and nothing is told.
import { setQuestItemDice } from './quest/item.js';
import { seededRolls } from './seededRolls.js';
import { isGoldPieces } from './inventory.js';
import { printOf } from '../net/realm/pieceBook.js';
import {
  questDiceName, questKeyOf, QUEST_SEED_RE, QUEST_RANK_MOST, QUEST_POWER_MOST, QUEST_PRICE_MOST, QUEST_OUTCOME_RE,
  QUEST_SYMBOL_RE,
} from '../net/realm/questBook.js';

/** @type {{ session: any, sd: string, n: number } | null} the home's session, its seed and the next roll's number */
let home = null;
const whole = (/** @type {unknown} */ v, /** @type {number} */ most) => Math.min(most, Math.max(0, Math.trunc(Number(v) || 0)));

/** The dice an item of `quest` is minted on: the quest keeps the number of the roll its first item was minted on.
 *  @param {any} quest @param {string} symbol */
function questDice(quest, symbol) {
  if (!home || typeof quest?.questName !== 'string' || !symbol) return null;
  quest.questRoll ??= home.n;
  return {
    rolls: seededRolls(questDiceName(home.sd, quest.questRoll, quest.questName, symbol)),
    key: questKeyOf(quest.questName, quest.questRoll, symbol),
  };
}

/** The home's session quests are told through and the seed it said (`qs`: seed and next roll), or null for none.
 *  @param {any} session @param {{ sd?: unknown, n?: unknown } | null} [qs] */
export function setQuestHome(session, qs = null) {
  const ok = !!session && typeof session.quest === 'function' && typeof qs?.sd === 'string' && QUEST_SEED_RE.test(qs.sd);
  home = ok ? { session, sd: /** @type {string} */ (qs?.sd), n: whole(qs?.n, 1_000_000_000) } : null;
  setQuestItemDice(home ? questDice : null);
}
/** `session` has left: quests mint on their own dice again. @param {any} session */
export function questLeft(session) {
  if (home?.session === session) setQuestHome(null);
}

/** The fields of a piece that are where it is and whose it is, kept when the home's mint is laid over it. */
const KEPT = Object.freeze(['uid', 'equipSlot', 'questItem', 'questUID', 'questSymbol', 'questKey']);
/** The key the home proves a piece of `quest` by, once the quest has its roll, else null. @param {any} quest @param {string} sym */
const questPieceKey = (quest, sym) => (typeof quest?.questName === 'string' && Number.isSafeInteger(quest.questRoll) ? questKeyOf(quest.questName, quest.questRoll, sym) : null);
/** The quests being taken late, so a tick asks each once. @type {WeakSet<object>} */
const adopting = new WeakSet();
/**
 * A quest the page runs that its home never took: begun before the home was heard, as a new character's start is, or
 * loaded from a save made so. Once a home is heard it draws the next roll, each of its pieces takes the home's key,
 * and the home is told, whose mint is laid over the pieces. Without it the home knows no such quest, and takes its
 * piece back as one with no source. A quest with no piece draws no roll, as ever. Answers whether it was asked.
 * @param {any} quest
 */
export function questAdopted(quest) {
  const h = home;
  if (!h || !quest || typeof quest.questName !== 'string' || Number.isSafeInteger(quest.questRoll) || adopting.has(quest)) return false;
  const pieces = [...(quest.resources?.values?.() ?? [])].filter((r) => r?.isItem && r.daggerfallUnityItem && typeof r.symbol?.original === 'string');
  if (!pieces.length) return false;
  quest.questRoll = h.n;
  for (const r of pieces) if (!isGoldPieces(r.daggerfallUnityItem)) r.daggerfallUnityItem.questKey = questKeyOf(quest.questName, quest.questRoll, r.symbol.original);
  adopting.add(quest);
  void questTook(quest);
  return true;
}

/**
 * What the home minted laid over the items the page minted for `quest`, each in its own record: a gold item not yet
 * paid takes the home's coin, and a piece that is not the home's piece becomes it. Answers how many changed.
 * @param {any} quest @param {Record<string, number> | null | undefined} gold @param {Record<string, any> | null | undefined} items
 */
export function questMintLaid(quest, gold, items) {
  let n = 0;
  for (const r of quest?.resources?.values?.() ?? []) {
    const rec = r?.daggerfallUnityItem;
    const sym = r?.symbol?.original;
    if (!r?.isItem || !rec || typeof sym !== 'string') continue;
    if (isGoldPieces(rec)) {
      const coin = gold?.[sym];
      if (!Number.isSafeInteger(coin) || /** @type {number} */ (coin) <= 0 || r.goldPaid || rec.stackCount === coin) continue;
      rec.stackCount = coin;
      n++;
      continue;
    }
    const made = items?.[sym];
    if (!made || typeof made !== 'object') continue;
    // the home's piece is claimed by its key, which no print holds: a record the page minted before its home was
    // heard carries none, though it is the same piece
    const key = questPieceKey(quest, sym);
    if (key && rec.questKey !== key) {
      rec.questKey = key;
      n++;
    }
    if (printOf(rec) === printOf(made)) continue;
    const kept = Object.fromEntries(KEPT.filter((k) => rec[k] !== undefined).map((k) => [k, rec[k]]));
    for (const k of Object.keys(rec)) delete rec[k];
    Object.assign(rec, structuredClone(made), kept);
    n++;
  }
  return n;
}

/**
 * A quest the machine just took, told to the home with what the gold formula read of the questor's guild and the
 * region's prices. The home's answer is laid over the quest's items. Answers whether the home took it.
 * @param {any} quest
 */
export async function questTook(quest) {
  const h = home;
  if (!h || typeof quest?.questName !== 'string' || !Number.isSafeInteger(quest.questRoll)) return false;
  h.n = Math.max(h.n, quest.questRoll + 1);
  /** @type {any} */
  let guild = null;
  let rp = 0;
  try {
    guild = quest.factionId ? (quest.hooks?.getGuild?.(quest.factionId) ?? null) : null;
    rp = quest.hooks?.regionPriceAdjustment?.() ?? 0;
  } catch {
    guild = null;
  }
  const g = guild && !guild.isNonMember ? { g: { gg: whole(guild.guildGroup, 1_000_000), rk: whole(guild.rank, QUEST_RANK_MOST), pw: whole(guild.power, QUEST_POWER_MOST) } } : {};
  /** @type {any} */
  let r = null;
  try {
    r = await h.session.quest({ k: 'take', s: quest.questName, n: quest.questRoll, f: whole(quest.factionId, 1_000_000), rp: whole(rp, QUEST_PRICE_MOST), ...g });
  } catch {
    r = null;
  }
  // the home's number is the one the next quest is minted on
  if (home === h && Number.isSafeInteger(r?.n)) h.n = r.n;
  if (r?.ok !== true) return false;
  questMintLaid(quest, r.gold, r.items);
  return true;
}

/** A quest that ended, told to the home with the ending its questline's sheet settled on: its take is over.
 *  @param {any} quest */
export function questOver(quest) {
  const h = home;
  if (!h || typeof quest?.questName !== 'string') return;
  const o = typeof quest.ql?.outcome === 'string' && QUEST_OUTCOME_RE.test(quest.ql.outcome) ? { o: quest.ql.outcome } : {};
  void Promise.resolve()
    .then(() => h.session.quest({ k: 'end', s: quest.questName, ok: quest.questSuccess ? 1 : 0, ...o }))
    .then((r) => {
      endHeard?.(r);
      // the ending's gear the home minted, which its questline offers (questlines/qlLayer.js gearHeard)
      quest.hooks?.questGear?.(quest, r);
    })
    .catch(() => null);
}
/** Whether `quest` was taken under its character's home, which mints its ending's gear. @param {any} quest */
export const questHomeHolds = (quest) => !!home && Number.isSafeInteger(quest?.questRoll);
/** Who hears the home's answer to a quest's end (guildHeld.js: an initiation's memberships). @type {((r: any) => void) | null} */
let endHeard = null;
/** @param {unknown} fn */
export function setQuestEndHeard(fn) {
  endHeard = typeof fn === 'function' ? /** @type {any} */ (fn) : null;
}

/**
 * A `change repute with` line of `quest` that ran, told to the home: person `p` of faction `f` by `v`. Where the
 * server holds the guilds it gives the regard the script names, and the next checkpoint says it.
 * @param {any} quest @param {unknown} p @param {unknown} f @param {unknown} v
 */
export function questRegardTold(quest, p, f, v) {
  const h = home;
  if (!h || typeof quest?.questName !== 'string' || typeof p !== 'string' || !QUEST_SYMBOL_RE.test(p)) return;
  if (!Number.isSafeInteger(f) || /** @type {number} */ (f) <= 0 || !Number.isSafeInteger(v) || v === 0) return;
  void Promise.resolve()
    .then(() => h.session.quest({ k: 'rep', s: quest.questName, p, f, v }))
    .catch(() => null);
}

/**
 * A `legal repute` line of `quest` that ran, told to the home: `v` the amount. Where the server holds the legal
 * standing it gives the line the script names, and the next checkpoint says it.
 * @param {any} quest @param {unknown} v
 */
export function questLawTold(quest, v) {
  const h = home;
  if (!h || typeof quest?.questName !== 'string' || !Number.isSafeInteger(v) || v === 0) return;
  void Promise.resolve()
    .then(() => h.session.quest({ k: 'law', s: quest.questName, v }))
    .catch(() => null);
}

/** For the tests: the next roll's number the page holds, or null with no home. */
export const _questRollNext = () => home?.n ?? null;
