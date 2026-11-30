// @ts-check
// Staff moved this character's record while the home held it, so no commit of the held save can land and its player
// still holds what staff took: the home lets the character go now, and its page goes to the title screen.

/**
 * A service move from the relay's law door (staffMove.js). One for another player's checkout, or one the held save
 * stands at or past (a join after the act), moves nothing. @param {any} home @param {any} ask `{ player, sq }`
 * @returns {Promise<{ ok: true, lost: boolean } | { error: string }>}
 */
export async function homeServiceMoved(home, ask) {
  if (typeof ask?.player !== 'string' || !Number.isSafeInteger(ask?.sq)) return { error: 'body' };
  return home._serial(async () => {
    await home._ready();
    const held = home.held;
    if (!held || held.player !== ask.player || !(Number(held.seq) < ask.sq)) return { ok: true, lost: false };
    await home._lose('moved');
    return { ok: true, lost: true };
  });
}
