// @ts-check
// A fallen star's kills as the game server tells them (src/net/eventKillLaw.js), handed to the star's cell by the
// room's door (eventKills.js). A star's foe carries its star and the wave it was stood for, and the master its page's
// naming (`er`). Under `server` a kill is the ledger's: a wave's death on its own wave, and the master's fall once it
// has stood its floor (starfallLaw.js foldStarKill); the owner's word says neither (index.js _starWord). Under `log`
// the wave's deaths are counted beside the owner's word, and a count that differs is logged once.
import { starOfKillTag, starLedgerId, starOver, foldStarKill, starLedgerState, P_WAVE, P_HELD } from '../../src/net/starfall/starfallLaw.js';
import { eventKillFresh, eventTally, eventDisagreement, EVENT_ROLE_NAMED } from '../../src/net/eventKillLaw.js';
import { worldRoom } from './relay.js';

/**
 * The kills of one batch that fell at a star in `cell`, each once a ledger. Answers how many were taken.
 * @param {any} room the cell's Room (index.js) @param {string} cell @param {string} producer @param {any[]} kills
 * @param {string} mode `log` or `server` @param {number} now
 */
export async function starKills(room, cell, producer, kills, mode, now) {
  let taken = 0;
  for (const kill of kills) {
    const t = starOfKillTag(kill.e);
    if (!t || worldRoom(t.px, t.py) !== cell) continue;
    const led = await room._starLedgerOf(starLedgerId(t));
    if (!led || starOver(led) || !eventKillFresh(led, producer, kill)) continue;
    taken++;
    const chief = kill.r === EVENT_ROLE_NAMED;
    if (mode === 'server') {
      const moved = foldStarKill(led, kill, t.w, chief, now);
      // held: said once its receipts are minted, as a word that holds it is
      if (led.p === P_HELD && !led.said) {
        await room._starHold(led, now);
        continue;
      }
      await room._starSave(led, now);
      if (moved) room._starFan(starLedgerState(led));
      continue;
    }
    const sk = eventTally(led);
    if (sk.w !== led.w) Object.assign(sk, { w: led.w, kn: 0 });
    if (!chief && led.p === P_WAVE && t.w === led.w) sk.kn = Math.min((sk.kn | 0) + 1, led.wz);
    const line = eventDisagreement(led, `wave ${led.w}`, led.kn, sk.kn, now);
    if (line) console.log(`[event kills] star ${starLedgerId(t)}: ${line}`);
    await room._starSave(led, now);
  }
  return taken;
}
