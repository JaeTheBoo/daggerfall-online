// @ts-check
// The Roll (server-account/src/rollServed.js) where the server holds the guilds: the save this home holds is the
// character's standing, and the Roll follows it. Each commit that lands, the home tells the vault the twenty-two the
// committed save holds and the last of the account service's own lines that save took (`rg`, its held clock's); the
// vault sets the Roll to them and answers the lines past it (a hall writ's, a crafting writ's, a receipt's). The home
// lays each line it has not laid yet on the save it holds, so the next commit carries it and the vault lets it go.
import { VAULT_ROLL_PATH } from '../../src/net/realm/vaultWire.js';
import { groupHeld } from '../../src/net/realm/heldGroups.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { HOME_FLUSH_LATER_MS } from '../../src/net/realm/charHome.js';
import { GUILD_REP_FACTIONS } from '../../src/net/realm/guildReps.js';
import { withServerSet } from '../../src/net/realm/saveOwners.js';
import { MIN_REPUTATION, MAX_REPUTATION } from '../../src/systems/guild/guildFactions.js';
import { vaultAsk } from './characterHome.js';

const saveOf = (/** @type {unknown} */ text) => {
  try {
    const v = typeof text === 'string' ? JSON.parse(text) : null;
    return v && typeof v === 'object' && !Array.isArray(v) ? v : null;
  } catch {
    return null;
  }
};

/** The last of the service's lines a held clock took, 0 for none. @param {unknown} held */
export const rollTakenOf = (held) => {
  const rg = /** @type {any} */ (heldOf(held))?.rg;
  return Number.isSafeInteger(rg) && rg > 0 ? rg : 0;
};

/** What the vault is told of committed save `save`: `f` its regard with each of the twenty-two it holds, `g` the last
 *  line it took. @param {any} save */
export function rollToldOf(save) {
  const fr = save?.factionRep;
  const ids = Array.isArray(fr?.ids) && Array.isArray(fr?.rep) ? fr.ids : [];
  /** @type {[number, number][]} */
  const f = [];
  for (const id of GUILD_REP_FACTIONS) {
    const i = ids.indexOf(id);
    if (i >= 0 && Number.isSafeInteger(fr.rep[i])) f.push([id, fr.rep[i]]);
  }
  return { g: rollTakenOf(save?.held), f };
}

/**
 * Save `save` with each of the lines `given` past `taken` laid on: its regard added to its faction's, within
 * Daggerfall's bounds, as the Roll credits it. Answers `{ save, last }`, or null where no line was new.
 * @param {any} save @param {number} taken @param {unknown} given `[seq, faction, amount][]`
 */
export function rollGivenLaid(save, taken, given) {
  const fr = save?.factionRep;
  if (!Array.isArray(given) || !Array.isArray(fr?.ids) || !Array.isArray(fr?.rep)) return null;
  const rep = [...fr.rep];
  let last = taken;
  for (const line of given) {
    const [seq, f, n] = Array.isArray(line) ? line : [];
    if (!Number.isSafeInteger(seq) || seq <= last || !Number.isSafeInteger(n) || !GUILD_REP_FACTIONS.includes(f)) continue;
    last = seq;
    const i = fr.ids.indexOf(f);
    if (i >= 0 && Number.isSafeInteger(rep[i])) rep[i] = Math.min(MAX_REPUTATION, Math.max(MIN_REPUTATION, rep[i] + n));
  }
  return last > taken ? { save: withServerSet(save, { factionRep: { ...fr, rep } }), last } : null;
}

/**
 * The commit of save text `text` landed for character `h` of home `home`: the vault told, unawaited, and the lines it
 * answers laid on the save held, one change at a time with the home's others. Nothing where the page holds the guilds.
 * @param {any} home @param {any} h @param {unknown} text
 */
export function rollTell(home, h, text) {
  const save = groupHeld('guilds') && h?.id && h.lease ? saveOf(text) : null;
  if (!save) return;
  void vaultAsk(home.env, VAULT_ROLL_PATH, { id: h.id, lease: h.lease, epoch: h.epoch, ...rollToldOf(save) }).then((r) => {
    // a last commit's word can reach the vault after the character's release: the next checkout's first commit tells it
    const late = r?.error === 'stale' && home.held !== h;
    if (r?.error && r.error !== 'not-found' && !late) console.warn(`[home] ${h.id}: the Roll did not follow the commit: ${r.error}`);
    if (!Array.isArray(r?.given) || !r.given.length) return;
    return home._serial(async () => {
      if (home.held !== h) return;
      const clock = /** @type {any} */ (heldOf(h.heldClock) ?? newHeld());
      const laid = rollGivenLaid(saveOf(h.save), rollTakenOf(clock), r.given);
      if (!laid) return;
      // the mark rides the save, so the commit that carries the lines is the one that lets them go
      h.heldClock = { ...clock, rg: laid.last };
      h.save = JSON.stringify({ ...laid.save, held: h.heldClock });
      h.dirty = true;
      h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
      await home._keepLight();
      await home._arm();
    });
  });
}
