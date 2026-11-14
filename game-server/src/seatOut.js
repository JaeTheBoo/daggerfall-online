// A seat the room holds out of the fight (seatVitals.js out): dead on the server's count until its page says it
// rose. Its frames do nothing, and a frame that did nothing and said nothing left its page waiting: a foe it asked
// for was never asked for again, a swing played nothing, a cast's magicka was not given back. Here each kind that
// has a refusal of its own is answered with it, so the page's own handling of a refusal applies: an ask, a blow,
// a cast and a take. A kind with none (a shot, a held foe's swing) is dropped as it was.
import { readGsStand, readGsHit, readGsCast, readGsClaim } from '../../src/net/gsWire.js';

/**
 * The refusal of frame `m` from `seat`, sent where the seat is out of the fight and the frame's kind has one.
 * Answers whether the frame was answered here: the caller then reads it no further. A malformed frame is left
 * to the caller, which closes its socket.
 * @param {{ get: (key: string) => any }} rooms @param {any} seat @param {any} m
 */
export function answerOut(rooms, seat, m) {
  const foes = seat.shadow ? rooms.get(seat.roomKey)?.foes : null;
  if (foes?.vitals?.out?.(seat) !== true) return false;
  if (m.t === 'stand') {
    const ask = readGsStand(m);
    // a body's ask is not refused for good by its page, so it is left unanswered and asked again
    if (!ask || ask.carry) return false;
    foes.vitals.refuses(seat, 'stand');
    seat.send({ t: 'stood', n: ask.n, no: 1 });
    return true;
  }
  if (m.t === 'hit') {
    // a blow's verdict, refused: its page plays no hit and no miss for it, and says the blow did not count
    const hit = readGsHit(m);
    if (!hit) return false;
    foes.vitals.refuses(seat, 'blow');
    seat.send({ t: 'blow', i: hit.i, ...(hit.xs ? { xs: 1 } : {}), d: 0, no: 1, ...(hit.q != null ? { q: hit.q } : {}) });
    return true;
  }
  if (m.t === 'cast') {
    // a cast's verdict, refused: its page gives back the magicka it took for the cast
    const cast = readGsCast(m);
    if (!cast) return false;
    foes.vitals.refuses(seat, 'cast');
    const count = foes.vitals.castRead?.(seat, cast.n) ?? null;
    seat.send({ t: 'spell', n: cast.n, c: 0, ...(count != null ? { m: count } : {}), no: 1 });
    return true;
  }
  if (m.t === 'claim' && foes.loot) {
    // a take is judged by the room's loot, which refuses a seat out of the fight by that reason (loot.js refusal)
    const claim = readGsClaim(m);
    if (!claim) return false;
    foes.vitals.refuses(seat, 'claim');
    foes.loot.claim(seat, claim);
    return true;
  }
  return false;
}
