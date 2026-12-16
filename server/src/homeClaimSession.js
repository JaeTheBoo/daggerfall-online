// @ts-check
// The home's side of claimSession.js. The mode a held character's session is judged under comes from the page's boot
// record on the held clock, which a boot hello writes. A session the setting moved away from ends with `reload` after
// the grace: at its next kept checkpoint, or at once when it sent none in time. Ending it after a kept checkpoint
// leaves the page nothing unsent, so its reload plays the home's save and loses nothing.
import { HOME_CLOSE, HOME_LINGER_MS } from '../../src/net/realm/charHome.js';
import { claimsBooted, claimsNoted, claimsOfSession, claimsSessionEnd } from '../../src/net/realm/claimSession.js';
import { claimModeNow } from './characterHome.js';

/** The frames a session past its end still sends: a hello is judged on its own, and a goodbye lets the character go. */
const FRAMES_PAST_END = Object.freeze(['hello', 'bye']);

const saidHello = (/** @type {any} */ ws) => Boolean(ws?.deserializeAttachment?.()?.hello);

/**
 * The mode the held character's session is judged under (claimSession.js claimsOfSession). With no character held,
 * the setting's own.
 * @param {any} home the Character
 * @returns {import('../../src/net/realm/claimSession.js').ClaimMode}
 */
export function sessionClaimMode(home) {
  const relayMode = claimModeNow(home.env);
  const clock = home.held?.heldClock;
  return clock ? claimsOfSession(clock.cm, relayMode) : relayMode;
}

/**
 * A page's boot hello: the held clock notes the mode it boots under, so its session is judged by it.
 * @param {any} home the Character
 */
export function claimsBootNoted(home) {
  const held = home.held;
  if (held?.heldClock) held.heldClock = { ...held.heldClock, cm: claimsBooted(claimModeNow(home.env)) };
}

/**
 * The held session's boot record, with the moment the setting first stood apart from it noted on the clock.
 * @param {any} home the Character
 * @param {string} relayMode the setting's mode now
 * @returns {import('../../src/net/realm/claimSession.js').ClaimsBoot | null}
 */
function bootNotedNow(home, relayMode) {
  const held = home.held;
  if (!held?.heldClock) return null;
  const was = held.heldClock.cm;
  const boot = claimsNoted(was, /** @type {any} */ (relayMode), Date.now());
  // a record that says nothing yet is not written, so a session from before boot records changes no clock
  if (boot !== was && (was || boot.ss != null)) held.heldClock = { ...held.heldClock, cm: boot };
  return boot;
}

/**
 * Socket `ws` told to reload, and why logged: its session was judged under a mode the setting has moved away from.
 * @param {any} home the Character @param {any} ws @param {string} relayMode
 */
function sessionEnded(home, ws, relayMode) {
  const held = home.held;
  const bootMode = held?.heldClock?.cm?.m ?? 'unknown';
  console.log(`claims: ${held?.id} booted under ${bootMode}, the setting is ${relayMode}: told to reload`);
  home._close(ws, HOME_CLOSE.refused, 'reload');
}

/**
 * Whether frame `frame` from socket `ws` comes after its session's end, which closes the socket. A session that sent
 * no checkpoint in the room the grace left it plays nothing more, so a page cannot hold an old mode by sending none.
 * @param {any} home the Character @param {any} ws @param {any} frame
 * @returns {Promise<boolean>}
 */
export async function claimsSessionOver(home, ws, frame) {
  if (FRAMES_PAST_END.includes(frame?.t) || !saidHello(ws)) return false;
  await home._ready();
  const relayMode = claimModeNow(home.env);
  const boot = bootNotedNow(home, relayMode);
  if (claimsSessionEnd(boot, Date.now()) !== 'now') return false;
  sessionEnded(home, ws, relayMode);
  return true;
}

/**
 * Whether a reconnect's hello is refused: its session is past its end. The character waits for a reconnect as after
 * any close, then goes, so a checkout made for this hello is let go too.
 * @param {any} home the Character @param {any} ws
 * @returns {Promise<boolean>}
 */
export async function claimsReconnectRefused(home, ws) {
  const relayMode = claimModeNow(home.env);
  const boot = bootNotedNow(home, relayMode);
  if (claimsSessionEnd(boot, Date.now()) !== 'now') return false;
  sessionEnded(home, ws, relayMode);
  home.held.linger ??= Date.now() + HOME_LINGER_MS;
  await home._keep();
  await home._arm();
  return true;
}

/**
 * After a checkpoint the home kept: a session past its grace ends here, with nothing left unsent on the page.
 * @param {any} home the Character @param {any} ws
 */
export function claimsCheckpointKept(home, ws) {
  const relayMode = claimModeNow(home.env);
  const boot = bootNotedNow(home, relayMode);
  if (claimsSessionEnd(boot, Date.now()) !== 'play') sessionEnded(home, ws, relayMode);
}
