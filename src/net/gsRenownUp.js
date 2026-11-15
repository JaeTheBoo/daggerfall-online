// @ts-check
// A Renown level the account service signed while its player stands in a room (net/online.js sendRenownOrder) goes to
// the game server too, on the seat's own socket, once a socket and a level. The server lays the online layer the order
// signs on the seat's record (game-server/src/seatRenown.js). Until it hears the order, it counts the seat at the
// Renown its hello's token signed. Pure: the shadow host sends the frame.

/** The page's half: `welcome()` on each new socket, `pump(held, send)` each frame with the order the page holds. */
export function createGsRenownUp() {
  let told = 0;
  return {
    /** A new socket has been told no level. */
    welcome() {
      told = 0;
    },
    /**
     * The held order `held` (`{ order, lv }`, or null) down the socket by `send`, when it signs a level this socket
     * has not been told. Answers whether it went. @param {{ order?: unknown, lv?: unknown } | null | undefined} held
     * @param {(frame: object) => void} send
     */
    pump(held, send) {
      const lv = Number(held?.lv);
      if (typeof held?.order !== 'string' || !Number.isSafeInteger(lv) || lv <= told) return false;
      told = lv;
      send({ t: 'renown', order: held.order });
      return true;
    },
  };
}
