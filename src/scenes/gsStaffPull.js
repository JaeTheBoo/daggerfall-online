// @ts-check
// A staff pull told to the game server (game-server/src/staffPull.js): the staff member's page names the player it
// brings on its own game server socket, before it asks the relay, and the server lets that player's body land at the
// member's feet. The socket is the shadow host's (gsShadowHost.js), which hands its sender here.

/** @type {((frame: object) => boolean) | null} */
let say = null;

/** The shadow host's sender. @param {((frame: object) => boolean) | null} fn */
export function setGsPullSay(fn) {
  say = fn;
}

/** The pull's frame for a player as the staff page names it: `{ id }`, `{ acct }` or `{ name }`. @param {any} target */
export const gsPullFrame = (target) =>
  target?.id != null ? { t: 'pull', id: String(target.id) } : target?.acct != null ? { t: 'pull', a: String(target.acct) } : { t: 'pull', nm: String(target?.name ?? '') };

/** Tells the game server whom this staff member brings. Answers whether the word went. @param {any} target */
export const tellGsPull = (target) => !!say?.(gsPullFrame(target));
