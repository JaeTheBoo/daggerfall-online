// @ts-check
// A pocket the home rolls (src/net/realm/pocketLaw.js), where it holds every skill and the game server rolls none of
// it. The home rolls on the save's own Pickpocket and level, tallies the use first as DFU does, keeps a person's
// failed pocket as the Pickpocketing the game server would have told it, and pays the coin into the copy as the
// game server's pocket is paid. A mark is tried once for as long as the home holds the character, as the game
// server's room tries its own once.
import { pocketFrameOk, pocketRolled } from '../../src/net/realm/pocketLaw.js';
import { GOLD_CHANGE_MOST } from '../../src/net/realm/homeChange.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { SKILLS } from '../../src/systems/skills.js';
import { sessionClaimMode } from './homeClaimSession.js';
import { theftJudged, pickpocketHeld } from './homeTheft.js';
import { judgedCredit } from './homeSkills.js';
import { lawCrimeAt } from './homeLaw.js';
import { seatFor } from './homeSeats.js';
import { metricsGold } from './homeMetrics.js';

/** The marks a held character's pockets keep; past it the oldest is let go, so memory stays bounded. */
export const POCKET_MARKS_MAX = 4096;

const saidHello = (/** @type {any} */ ws) => Boolean(ws?.deserializeAttachment?.()?.hello);
/** The home's own dice, in [0, 1). */
const homeDice = () => crypto.getRandomValues(new Uint32Array(1))[0] / 2 ** 32;

/** Whether mark `m` is new to held character `h`: it is kept then. @param {any} h @param {string} m */
function freshMark(h, m) {
  const marks = (h.pockets ??= new Set());
  if (marks.has(m)) return false;
  if (marks.size >= POCKET_MARKS_MAX) marks.delete(marks.values().next().value);
  marks.add(m);
  return true;
}

/**
 * A page's pocket: `m` its mark for the person or the foe, `lv` a foe's level. Answers `pocketed` with the roll
 * (`got`, `g` the coin), or a refusal: `off`, `shape`, `held`, `seat`, `again` (a mark tried before).
 * @param {any} home the Character @param {any} ws @param {any} m
 * @param {{ rolls?: () => number }} [o]
 */
export function pocketAsked(home, ws, m, { rolls = homeDice } = {}) {
  return home._serial(async () => {
    await home._ready();
    const h = home.held;
    const q = Number.isSafeInteger(m?.q) ? m.q : null;
    const no = (/** @type {string} */ why) => home._tellOne(ws, { t: 'pocketed', q, ok: false, why });
    if (!h?.owned || !saidHello(ws)) return no('hello');
    if (sessionClaimMode(home) === 'off' || !theftJudged()) return no('off');
    if (!pocketFrameOk(m)) return no('shape');
    if (h.lent || h.dead || h.going || typeof h.save !== 'string') return no('held');
    if (!home.gains.take()) return no('busy');
    const o = h.owned;
    if (!seatFor(o.rooms ?? [], 'any')) return no('seat');
    if (!freshMark(h, m.m)) return no('again');
    const credited = judgedCredit(home, h, { [SKILLS.Pickpocket]: 1 });
    const lv = home._fieldsOf(h).level;
    const level = Number.isSafeInteger(lv) && lv >= 1 ? lv : 1;
    const r = pocketRolled(pickpocketHeld(home._sheetOf(h)), level, m.lv ?? null, rolls);
    const paid = r.g > 0 && Number.isSafeInteger(o.pc + r.g) && o.pc + r.g <= GOLD_CHANGE_MOST;
    if (paid) o.pc += r.g;
    if (paid) metricsGold(home, 'in', 'pocket', r.g);
    home._tellOne(ws, { t: 'pocketed', q, ok: true, got: r.ok, g: paid ? r.g : 0 });
    if (credited) home._tell({ t: 'own', ...credited });
    if (paid) home._tell({ t: 'own', ...home._change(o, { c: r.g }) });
    if (credited || paid) await home._keepOwn();
    // a person's pocket that failed is a crime the home saw, where it holds the legal standing; a foe's turns the foe
    if (!r.ok && m.lv === undefined && lawCrimeAt(h, CRIMES.Pickpocketing)) await home._keep();
  });
}
