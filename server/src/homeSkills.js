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
export function saleUses(cs, rs) {
  if (!skillsAllHeld()) return {};
  const paid = new Set(rs.filter((r) => r?.c > 0 && r.why !== 'room').map((r) => r.i));
  const n = cs.filter((c) => c?.k === 'sale' && paid.has(c.i)).length;
  return n > 0 ? { [SKILLS.Mercantile]: n } : {};
}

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
 * keeps its own id, so one the vault took whose answer was lost is not credited again. One telling at a time.
 * @param {(path: string, body: unknown) => Promise<any>} ask the home's vaultAsk @param {any} h the character held
 * @param {number[]} levels
 */
export function renownKills(ask, h, levels) {
  if (!skillsAllHeld() || !h?.id || !h.lease) return;
  const owed = killsOwed.get(h) ?? { q: /** @type {{ l: number[], rid: string }[]} */ ([]), busy: false };
  killsOwed.set(h, owed);
  if (levels.length) owed.q.push({ l: levels.slice(0, VAULT_RENOWN_KILLS_MAX), rid: ridOf() });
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
