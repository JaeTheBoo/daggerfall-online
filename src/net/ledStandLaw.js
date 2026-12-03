// @ts-check
// How far from its asker's body the game server stands a foe of a page's own, shared by the server that judges an
// ask (game-server/src/ledFoes.js) and the page that makes one (scenes/gsLedHost.js). A leaf, with no imports.

/** The farthest a foe is stood from the body that asks for it, in metres. */
export const LED_STAND_M = 250;

/**
 * How far a foe's asked spot `ask.p` stands off its asker's `body`, both in the room's frame: across the ground, up,
 * and whether past the reach. @param {ArrayLike<number>} body @param {{ p: ArrayLike<number> }} ask
 */
export function ledStandOff(body, ask) {
  const up = ask.p[1] - body[1];
  const off = Math.hypot(ask.p[0] - body[0], ask.p[2] - body[2]);
  return { off, up, far: Math.hypot(off, up) > LED_STAND_M };
}
