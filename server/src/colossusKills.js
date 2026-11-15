// @ts-check
// A Brass Colossus's kill as the game server tells it (src/net/eventKillLaw.js), handed to the cell it was stood in by
// the room's door (eventKills.js). The Colossus is a chief by the server's own mark, so a kill counts only with that
// role and the Colossus's kind, and only told from the cell of the fissure its tag names: a Colossus stands nowhere
// else. Under `server` each account the server saw strike it is signed a proof
// (net/maulProof.js), sent to that account's sockets in this cell, which the account service asks of a Maul's claim.
// A kill sent again signs nothing. Under `log` the kill is logged with how many struck, and nothing is signed.
import { eventKillFresh, EVENT_ROLE_CHIEF } from '../../src/net/eventKillLaw.js';
import { mintMaulProof, MAUL_COLOSSUS_KIND, colossusOfKillTag } from '../../src/net/maulProof.js';
import { worldRoom } from './relay.js';

/** Where a cell keeps which kills it has heard of a Colossus, so one told again signs nothing more. */
const HEARD_KEY = 'colossuskills';

/** A fresh ask's id: sixteen hex, the relay's draw. */
const ridOf = () => [...crypto.getRandomValues(new Uint8Array(8))].map((b) => b.toString(16).padStart(2, '0')).join('');

/**
 * The Colossus kills of one batch that fell in `cell`. Answers how many were taken.
 * @param {any} room the cell's Room (index.js) @param {string} cell @param {string} producer @param {any[]} kills
 * @param {string} mode `log` or `server` @param {number} now
 */
export async function colossusKills(room, cell, producer, kills, mode, now) {
  const heard = (await room.state.storage.get(HEARD_KEY)) ?? {};
  let taken = 0;
  for (const kill of kills) {
    if (kill.r !== EVENT_ROLE_CHIEF || kill.t !== MAUL_COLOSSUS_KIND || !eventKillFresh(heard, producer, kill)) continue;
    const f = colossusOfKillTag(kill.e);
    if (!f || worldRoom(f.px, f.py) !== cell) {
      console.log(`[event kills] colossus ${kill.e} told from ${cell}, not its fissure's cell: no proof`);
      continue;
    }
    taken++;
    const strikers = [...new Set([kill.nb === 1 ? null : kill.a, ...kill.w].filter((a) => typeof a === 'string' && a))];
    if (mode !== 'server') {
      console.log(`[event kills] colossus ${kill.e} in ${cell}: fell to the game server, ${strikers.length} struck`);
      continue;
    }
    const key = await room._receiptKeyOf();
    for (const s of strikers) {
      const p = await mintMaulProof({ s, n: ridOf() }, key, { subtle: crypto.subtle, nowS: Math.floor(now / 1000) });
      if (!p) continue;
      const said = JSON.stringify({ t: 'maul', p });
      for (const [ws, b] of [...room._all()]) if (b?.sub === s) room._send(ws, said);
    }
  }
  if (taken) await room.state.storage.put(HEARD_KEY, heard);
  return taken;
}
