// The relay's pass as the door into a room's fight. On a server that holds the relay's key (GS_PASS_KEY), a token
// proves who a player is, not that the relay let it into this room: a page could seat itself in any dungeon,
// another party's instance or any building and take what the server signs there. So a seat stands out of its room's
// fight and loot (seatVitals.js `out`) until a pass the relay sealed for its account, character and room opens, in
// its hello or in an `id` frame. Its welcome goes as any other, so its page listens to the server's foes. A page
// whose hello beat the relay's welcome sends the pass in an `id` frame as soon as it comes. Without the key the gate
// stands open, as the client's word on the id does.

/**
 * As the seat is made: whether its hello's pass opened, and each pass it shows later. With the key the hello's id is
 * the pass's word alone (gameServer.js), so a hello that names an id showed a pass that opened.
 * @param {any} seat @param {() => number} clock
 */
export function openPassGate(seat, clock) {
  if (!seat.passOf) return;
  seat.passed = seat.rid != null;
  const open = seat.passOf;
  seat.passOf = (/** @type {unknown} */ pass) =>
    open(pass).then((/** @type {string|null} */ id) => {
      if (id) passOpened(seat, clock);
      return id;
    });
}

/**
 * At the welcome: a seat no pass has opened for stands out of the fight from now. What held it out before (a seat
 * with no health count) holds it still once its pass opens.
 * @param {any} seat @param {() => number} clock @param {(line: string) => void} log
 */
export function holdUnpassed(seat, clock, log) {
  if (!seat.passOf || seat.passed || seat.unpassed) return;
  // what held it out before, but for a record still to come (seatUnread.js), which lifts its own hold
  seat.unpassed = { was: seat.unserved === true && seat.unreadOut !== true, at: clock() };
  seat.unserved = true;
  log(`pass: ${seat.name} in ${seat.roomKey} showed no pass the relay sealed for this room: out of the fight and its loot until one opens`);
}

/** A pass for the seat's account, character and room opened: the seat is in the fight from now. */
function passOpened(/** @type {any} */ seat, /** @type {() => number} */ clock) {
  seat.passed = true;
  const held = seat.unpassed;
  if (!held || seat.left) return;
  seat.unpassed = null;
  seat.unserved = held.was || seat.unreadOut === true;
  seat.log?.(`pass: ${seat.name} in ${seat.roomKey} opened its pass ${Math.round(clock() - held.at)} ms after its welcome: in the fight`);
}
