// @ts-check
// The skills as a character's home holds them (characterHome.js). Under `ownMode` `skills:server` every skill slot is
// the server's (saveOwners.js holdAllSkills): the game server's uses fold into the save, the referees' credits with
// them, the merge keeps the home's values, uses and progress against the page's, and each answer tells the page so
// (`ss`), which then tallies none of them itself, and the kills the game server credits go to the vault for the
// character's Renown. Otherwise only the five motion and Stealth slots are, as before. The acts the home judges
// itself earn their uses the same way: a night it takes, and a trade it priced.
import { holdAllSkills, skillsAllHeld, SERVER_SKILL_SLOTS } from '../../src/net/realm/saveOwners.js';
import { VAULT_RENOWN_PATH, VAULT_RENOWN_KILLS_MAX } from '../../src/net/realm/vaultWire.js';
import { HELD_NIGHT_MINUTES } from '../../src/net/realm/heldClock.js';
import { SKILLS } from '../../src/systems/skills.js';
import { BANDAGE_TEMPLATE } from '../../src/systems/roleplayRealismItems/rriRealism.js';
import { stackKeyOf, giveVerdict } from '../../src/net/realm/pieceBook.js';
import { questStepsDone } from '../../src/net/realm/questBook.js';
import { KILL_SHARE_WHOLE } from '../../src/net/realm/killRenown.js';

/** The slots held set by the home's modes (ownedFields.js ownModesOf). Answers whether every slot is held. @param {Record<string, string>} modes */
export function skillsHeldBy(modes) {
  holdAllSkills(modes?.skills === 'server');
  return skillsAllHeld();
}

/** What an answer tells the page of the slots held: `ss` 1 while every slot is the server's, else nothing. */
export const skillsSaid = () => (skillsAllHeld() ? { ss: 1 } : {});

/**
 * The referees' credits the copy just weighed (ownUses.js), placed to fold as the game server's are while every slot
 * is held: the copy's rise of each slot, from `was`, its uses before. Answers the uses added to the change told.
 * @param {(s: string, n: number, u: Record<string, number>) => void} place the home's _placeUses for this character
 * @param {number[]} was @param {number[]} now
 */
export function relayedUses(place, was, now) {
  /** @type {Record<string, number>} */
  const u = {};
  if (!skillsAllHeld()) return u;
  for (const i of SERVER_SKILL_SLOTS) {
    const n = (now[i] ?? 0) - (was[i] ?? 0);
    if (Number.isSafeInteger(n) && n > 0) place(String(i), n, u);
  }
  return u;
}

/** The hours of a night the home takes (heldClock.js heldNight): DFU's rest window tallies Medical once each. */
export const NIGHT_MEDICAL_USES = HELD_NIGHT_MINUTES / 60;

/**
 * The uses a night the home just took earns while every slot is held: Medical once a rested hour, as
 * DaggerfallRestWindow.TickVitals tallies it, for the eight hours the held clock adds. A night broken after its first
 * hour stamps a night too, and the home cannot tell it from a whole one, so it earns the eight as its clock adds them.
 * @param {number | null | undefined} was the held clock's night mark before the checkpoint @param {any} now the held clock after
 */
export function nightUses(was, now) {
  if (!skillsAllHeld() || now?.night == null || now.night === was) return {};
  return { [SKILLS.Medical]: NIGHT_MEDICAL_USES };
}

/**
 * The uses a buy earns while every slot is held: Mercantile once, as DaggerfallTradeWindow's confirmed trade tallies
 * it, for a pack frame in which the home took pieces off a shelf for gold (`bought`). A confirmed buy lands every piece
 * in the pack at once, so one read of the pack carries it. @param {number} bought
 */
export const boughtUses = (bought) => (skillsAllHeld() && bought > 0 ? { [SKILLS.Mercantile]: 1 } : {});

/**
 * The uses a sale earns while every slot is held: Mercantile once for each sale's gold the home paid out of the room
 * its sold pieces gave (claimBook.js saleRoomed). A confirmed sale pays its gold in one claim, while its pieces may
 * reach the home over two reads, so the claim is the trade. Gold paid with no such room (`room`) is none.
 * @param {any[]} cs the gain frame's claims @param {any[]} rs the home's answers to them
 */
/** The use a sale the home paid as its pieces were taken earns, while every slot is held: Mercantile once. @param {number} paid */
export const soldUses = (paid) => (skillsAllHeld() && paid > 0 ? { [SKILLS.Mercantile]: 1 } : {});

export function saleUses(cs, rs) {
  if (!skillsAllHeld()) return {};
  const paid = new Set(rs.filter((r) => r?.c > 0 && r.why !== 'room').map((r) => r.i));
  const n = cs.filter((c) => c?.k === 'sale' && paid.has(c.i)).length;
  return n > 0 ? { [SKILLS.Mercantile]: n } : {};
}

/**
 * The uses a counter's paid service earns while every slot is held: Mercantile once, as DaggerfallTradeWindow's
 * confirmed repair and identification tally it, for an act the judge priced. A lot asked in parts earns it on its
 * first part alone (`x`). @param {string} k @param {any} a
 */
export const serviceUses = (k, a) => (skillsAllHeld() && (k === 'repair' || k === 'identify') && a?.x !== 1 ? { [SKILLS.Mercantile]: 1 } : {});
/** A ship bought or sold back at the yard's haggle tallies Mercantile once, as the shipyard's window does, for an act the
 *  judge priced while every slot is held. @param {string} k */
export const yardUses = (k) => (skillsAllHeld() && (k === 'shipyardBuy' || k === 'shipyardSell') ? { [SKILLS.Mercantile]: 1 } : {});

/**
 * Whether act `k` is a quest's lesson asked under `modes` that hold every slot: refused, since a lesson is owed only
 * by a quest's word and the server judges no quest's end, so its uses would be the page's own.
 * @param {Record<string, string>} modes the home's modes now (characterHome.js ownModesNow) @param {string} k
 */
export const lessonUnowed = (modes, k) => skillsHeldBy(modes) && k === 'lesson';

/** The realism kit's bandage as a pack frame's offer names its stack kind (rriKits.js useBandage). */
export const BANDAGE_KEY = stackKeyOf({ group: 'UselessItems2', templateIndex: BANDAGE_TEMPLATE });

/**
 * A bandage the page says it used (`used`), offered and let go by the home: taken off what it offers, so nobody
 * claims it after. One of a stack is named by its kind; the last of its kind is a piece the home holds by its id.
 * Answers the book after and how many, or null when it is none of the home's bandages.
 * @param {any} book @param {any} o the offer, already let go (pieceBook.js offerVerdict)
 * @param {{ by: Map<string, any> }} hands the pieces the home holds, by id
 */
export function bandageUsed(book, o, hands) {
  if (o?.used !== 1) return null;
  const mine = typeof o.uid === 'string' ? hands.by.get(o.uid) : null;
  if (mine && mine.group === 'UselessItems2' && mine.templateIndex === BANDAGE_TEMPLATE) {
    const offered = (book?.of ?? []).find((/** @type {[string, string]} */ [u]) => u === o.uid);
    const v = offered ? giveVerdict(book, { uid: o.uid, print: offered[1] }) : null;
    return v?.ok ? { book: v.book, n: 1 } : null;
  }
  if (o.key !== BANDAGE_KEY) return null;
  const v = giveVerdict(book, { key: o.key, n: o.n });
  return v.ok ? { book: v.book, n: /** @type {number} */ (o.n) } : null;
}

/** The uses bandages the home let go earn while every slot is held: Medical once each, as UseBandage tallies it. @param {number} n */
export const bandageUses = (n) => (skillsAllHeld() && n > 0 ? { [SKILLS.Medical]: n } : {});

/**
 * Uses an act the home judged (`uses`, by slot) placed to fold as the game server's are, and the change that tells
 * them, numbered: null when nothing was placed. `home` is the character's home, `h` the character held.
 * @param {any} home @param {any} h @param {Record<string, number>} uses
 */
export function judgedCredit(home, h, uses) {
  const o = h?.owned;
  if (!o || !Object.keys(uses).length) return null;
  /** @type {Record<string, number>} */
  const u = {};
  for (const [s, n] of Object.entries(uses)) if (SERVER_SKILL_SLOTS.includes(Number(s))) home._placeUses(h, o, s, n, u);
  return Object.keys(u).length ? home._change(o, { u }) : null;
}

/** The kills a home keeps to tell the vault, by the character held: what the vault did not answer goes again. */
const killsOwed = new WeakMap();
/** The most tellings kept while the vault does not answer: about a minute of a hard fight's batches. */
const KILLS_OWED_MAX = 64;
const ridOf = () => [...crypto.getRandomValues(new Uint8Array(8))].map((x) => x.toString(16).padStart(2, '0')).join('');

/**
 * The levels of the foes the game server credited the character held with killing, told to the vault while every
 * skill slot is the server's: its Renown is then the server's too (server-account/src/renownServed.js). Each telling
 * keeps its own id, so one whose answer was lost is not credited again; one at a time. Each kill names the party it
 * paid for (`parties`, a kill the seat fought but did not fell among them), its region (`regions`, -1 for none) and the
 * share of its Renown it pays (`shares`, in thousandths).
 * @param {(path: string, body: unknown) => Promise<any>} ask the home's vaultAsk @param {any} h the character held
 * @param {number[]} levels @param {number[]} [parties] one for each level, 1 for a kill alone @param {number[]} [regions]
 * @param {number[]} [shares]
 */
export function renownKills(ask, h, levels, parties = [], regions = [], shares = []) {
  if (!skillsAllHeld() || !h?.id || !h.lease) return;
  const owed = owedOf(h);
  for (let at = 0; at < levels.length; at += VAULT_RENOWN_KILLS_MAX) {
    const p = levels.slice(at, at + VAULT_RENOWN_KILLS_MAX).map((_, j) => parties[at + j] ?? 1);
    const g = levels.slice(at, at + VAULT_RENOWN_KILLS_MAX).map((_, j) => regions[at + j] ?? -1);
    const s = levels.slice(at, at + VAULT_RENOWN_KILLS_MAX).map((_, j) => shares[at + j] ?? KILL_SHARE_WHOLE);
    owed.q.push({ l: levels.slice(at, at + VAULT_RENOWN_KILLS_MAX), ...(p.some((n) => n > 1) ? { p } : {}), ...(g.some((r) => r >= 0) ? { g } : {}), ...(s.some((n) => n < KILL_SHARE_WHOLE) ? { s } : {}), rid: ridOf() });
  }
  tellOwed(ask, h, owed);
}

/** The tellings the vault owes the character held, made the first time. @param {any} h */
function owedOf(h) {
  const owed = killsOwed.get(h) ?? { q: /** @type {{ l: number[], p?: number[], g?: number[], s?: number[], qs?: number[], rid: string }[]} */ ([]), busy: false };
  killsOwed.set(h, owed);
  return owed;
}

/**
 * A quest the character held won (`take`, its take in the quest book), told to the vault while every skill slot is
 * the server's: its Renown at the character's level `level`, as the page prices a quest done (renownQuestXp), and only
 * for a take whose steps the server holds, seated where it is now (questStepsDone). Answers whether it was told.
 * @param {(path: string, body: unknown) => Promise<any>} ask @param {any} h @param {any} take @param {unknown} level
 */
export function renownQuest(ask, h, take, level) {
  if (!skillsAllHeld() || !h?.id || !h.lease || !take) return false;
  if (!questStepsDone(take, '*', h.owned?.rooms ?? [])) return false;
  const lv = Number.isSafeInteger(level) && /** @type {number} */ (level) >= 1 ? /** @type {number} */ (level) : 1;
  const owed = owedOf(h);
  owed.q.push({ l: [], qs: [lv], rid: ridOf() });
  tellOwed(ask, h, owed);
  return true;
}

/** The tellings owed, one at a time. @param {(path: string, body: unknown) => Promise<any>} ask @param {any} h @param {any} owed */
function tellOwed(ask, h, owed) {
  if (owed.q.length > KILLS_OWED_MAX) owed.q.splice(0, owed.q.length - KILLS_OWED_MAX);
  if (owed.busy || !owed.q.length) return;
  owed.busy = true;
  void (async () => {
    while (owed.q.length) {
      const r = await ask(VAULT_RENOWN_PATH, { id: h.id, lease: h.lease, epoch: h.epoch, ...owed.q[0] });
      // no answer: kept for the home's next batch of events
      if (r?.error === 'offline' || r?.error === 'server') break;
      if (r?.error) console.warn(`[home] ${h.id}: the vault took no Renown for its kills: ${r.error}`);
      owed.q.shift();
    }
    owed.busy = false;
  })();
}
