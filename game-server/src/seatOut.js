// A seat the room holds out of the fight (seatVitals.js out): dead on the server's count until its page says it
// rose. Its frames do nothing, and a frame that did nothing and said nothing left its page waiting: a foe it asked
// for was never asked for again, so it was never held and its body was empty. Here each kind that has a refusal
// of its own is answered with it, so the page's own handling of a refusal applies. A kind with none is dropped.
import { readGsStand } from '../../src/net/gsWire.js';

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
  return false;
}
