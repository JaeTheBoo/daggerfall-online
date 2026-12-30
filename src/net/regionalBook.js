// @ts-check
// The page's copy of the regional tables' versions (regionalVersions.js), asked from the account service. A pixel's
// nodes stand by the version in force when its roll's half hour began. The book answers at once from what it holds,
// the code's own tables before its first answer, and asks again when a roll began past what its last answer covers.
// An answer that changes the versions is told, so the gathering host stands its pixels again. The answer says the gems'
// switches too: whether gem veins stand for this page, whether its crafts take gems, whether sockets can be tried for,
// whether worn armour adds spell cost, whether new gear rolls the newer affixes, and the share of the enemies' gems.
import { regionalVersionsOf, tablesInForce } from './regionalVersions.js';
import { setEnemyGemShare } from './enemyGemShare.js';
import { setSpecialGemWord, unknownGemsFound } from './specialGemSwitch.js';

/** How long the book waits after an ask that failed before it asks again, in milliseconds. */
export const REGIONAL_RETRY_MS = 30_000;

/** How long an answer's word on armour's spell cost, the newer affixes and harder enemies is kept before it is asked
 *  again, in milliseconds. */
export const SPELL_COST_KEEP_MS = 10 * 60_000;

/** The page's book, the one its professions keep (profBook.js), or none. @type {{ tablesAt: (startMs: number) => any } | null} */
let pageBook = null;

/** Names the page's book. @param {{ tablesAt: (startMs: number) => any } | null} book */
export function setPageRegionalBook(book) {
  pageBook = book;
}

/** The tables a roll of this page that began at `startMs` draws by: its book's, else the code's own.
 *  @param {number} startMs */
export const pageTablesAt = (startMs) => (pageBook ? pageBook.tablesAt(startMs) : tablesInForce([], startMs));

/** The versions' numbers and starts, to tell whether an answer changed them.
 *  @param {readonly import('./regionalVersions.js').RegionalVersion[]} versions */
const printOf = (versions) => versions.map((version) => `${version.v}@${version.from}`).join(',');

/**
 * @param {{ ask: () => Promise<any>, now: () => number }} deps `ask` answers the service's `{ ok, data }` for the
 *   versions and the gems' switches (`/v1/prof/tables`); `now` the shared clock's milliseconds
 */
export function createRegionalBook({ ask, now }) {
  /** @type {import('./regionalVersions.js').RegionalVersion[]} */
  let versions = [];
  /** The epoch milliseconds the last answer covers: no version it did not name comes in force before then. */
  let until = -Infinity;
  /** @type {Promise<void> | null} */
  let asking = null;
  let failedAt = -Infinity;
  /** Whether gem veins and Amber Trees stand, by the last answer: none before the first. */
  let gemVeins = false;
  /** Whether the stations' crafts take gems, by the last answer: they do not before the first. */
  let gemCrafting = false;
  /** Whether a try for a socket is open to this page, by the last answer: it is not before the first. */
  let sockets = false;
  /** Whether the stations make mail, Brigandine and their leathers for this page, by the last answer. */
  let chainArmour = false;
  /** Whether worn armour adds spell cost, by the last answer: it does not before the first. */
  let spellCost = false;
  /** Whether new gear rolls the newer affixes, by the last answer: it does before the first. */
  let newAffixes = true;
  /** Whether gathering tools roll affixes, by the last answer: they do not before the first. */
  let toolAffixes = false;
  /** Whether new enemies come in bigger packs with more health, by the last answer: they do before the first. */
  let harderEnemies = true;
  /** Whether imprint gems can be made and set, by the last answer: they can before the first. */
  let imprintGems = true;
  /** When the last answer came. */
  let heardAt = -Infinity;
  /** The page waiting to hear whether they do. @type {(() => void) | null} */
  let wakePage = null;
  /** @type {Set<() => void>} */
  const listeners = new Set();

  /** Tell each listener the versions changed. */
  function told() {
    for (const hear of listeners) {
      try {
        hear();
      } catch (e) {
        console.warn('[regional] a listener failed', e);
      }
    }
  }

  /** @param {any} answer */
  function heard(answer) {
    if (answer?.ok !== true || !Number.isSafeInteger(answer.data?.until)) {
      failedAt = now();
      return;
    }
    const next = regionalVersionsOf(answer.data.versions);
    const veinsOpen = answer.data.gems?.veins === true;
    const changed = printOf(next) !== printOf(versions) || veinsOpen !== gemVeins;
    versions = next;
    gemVeins = veinsOpen;
    gemCrafting = answer.data.gems?.crafting === true;
    sockets = answer.data.gems?.sockets === true;
    chainArmour = answer.data.gems?.chain === true;
    spellCost = answer.data.gems?.spellCost === true;
    newAffixes = answer.data.gems?.newAffixes !== false;
    toolAffixes = answer.data.gems?.toolAffixes === true;
    harderEnemies = answer.data.gems?.harderEnemies !== false;
    imprintGems = answer.data.gems?.imprintGems !== false;
    heardAt = now();
    setEnemyGemShare(answer.data.gems?.enemyShare);
    setSpecialGemWord(answer.data.gems);
    until = answer.data.until;
    if (changed) told();
  }

  /** Ask for the versions: one ask at a time, and none for REGIONAL_RETRY_MS after one failed. */
  function askVersions() {
    if (asking || now() - failedAt < REGIONAL_RETRY_MS) return;
    asking = ask()
      .then(heard, () => {
        failedAt = now();
      })
      .finally(() => {
        asking = null;
        const wake = wakePage;
        wakePage = null;
        wake?.();
      });
  }

  /** Ask where no answer covers now, and tell `wake` once when one comes. @param {() => void} [wake] */
  function askOnce(wake) {
    if (now() >= until) askVersions();
    if (asking) wakePage = wake ?? wakePage;
  }

  return {
    /** The tables a roll whose half hour began at `startMs` draws by, from what the book holds. Asks again where the
     *  roll began past what the last answer covers. @param {number} startMs */
    tablesAt(startMs) {
      if (startMs >= until) askVersions();
      return tablesInForce(versions, startMs);
    },
    /** The tables in force now, as far as the book holds them: what the map's words read. */
    tablesNow: () => tablesInForce(versions, now()),
    /** Whether gem veins and Amber Trees stand for this page. */
    gemVeinsOpen: () => gemVeins,
    /** Whether the stations' crafts take gems. Asks where no answer covers now, and tells `wake` once when one comes.
     *  @param {() => void} [wake] */
    gemCraftingOpen(wake) {
      askOnce(wake);
      return gemCrafting;
    },
    /** Whether a try for a socket is open to this page, and so are the Socket Kits. Asks and wakes as gemCraftingOpen does.
     *  @param {() => void} [wake] */
    socketsOpen(wake) {
      askOnce(wake);
      return sockets;
    },
    /** Whether Unknown Gems are found and opened for this page now. Asks and wakes as gemCraftingOpen does.
     *  @param {() => void} [wake] */
    unknownGemsOpen(wake) {
      askOnce(wake);
      return unknownGemsFound();
    },
    /** Whether the stations make mail, Brigandine and their leathers for this page. Asks and wakes as gemCraftingOpen does.
     *  @param {() => void} [wake] */
    chainArmourOpen(wake) {
      askOnce(wake);
      return chainArmour;
    },
    /** Whether worn armour adds spell cost here. Each price of a cast reads this, so it asks again only where the last
     *  answer is SPELL_COST_KEEP_MS old. */
    spellCostOpen() {
      if (now() - heardAt >= SPELL_COST_KEEP_MS) askVersions();
      return spellCost;
    },
    /** Whether new gear rolls the newer affixes here. Asks again as spellCostOpen does. */
    newAffixesOpen() {
      if (now() - heardAt >= SPELL_COST_KEEP_MS) askVersions();
      return newAffixes;
    },
    /** Whether gathering tools roll affixes here. Asks again as spellCostOpen does. */
    toolAffixesOpen() {
      if (now() - heardAt >= SPELL_COST_KEEP_MS) askVersions();
      return toolAffixes;
    },
    /** Whether new enemies are built harder here. Asks again as spellCostOpen does. */
    harderEnemiesOpen() {
      if (now() - heardAt >= SPELL_COST_KEEP_MS) askVersions();
      return harderEnemies;
    },
    /** Whether imprint gems can be made and set here. Asks again as spellCostOpen does. */
    imprintGemsOpen() {
      if (now() - heardAt >= SPELL_COST_KEEP_MS) askVersions();
      return imprintGems;
    },
    /** Hear each answer that changed the versions or the gem veins' switch; answers the function that stops it. @param {() => void} hear */
    onChanged(hear) {
      listeners.add(hear);
      return () => listeners.delete(hear);
    },
  };
}
