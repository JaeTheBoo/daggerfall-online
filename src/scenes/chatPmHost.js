// @ts-check
// PRIVATE LINES IN THE CHAT: `/pm` and the channel that talks to one player. The private channel (net/chat.js PM_TAB_ID)
// keeps the player the next line goes to as its `place`. A line said there rides the hub's link with `ch: 'pm'`, and
// the hub's echo of it is its receipt. When the hub passes a line to nobody, or no receipt comes in PM_RECEIPT_MS, the
// player alone is told in red. The host (scenes/world.js) wires it to the hub's link and the chat's commands.
//
// Not a DFU member: Daggerfall Unity has no chat.
import { PM_TAB_ID } from '../net/chat.js';
import { badPmText } from '../net/chatCommands.js';
import { pmTargetOf } from '../net/wire.js';
import { t } from '../systems/textManager.js';

/** How long a private line waits for the hub's echo before the player is told it was not received, ms: an open link
 *  echoes in well under a second, and a line the hub dropped never echoes. */
export const PM_RECEIPT_MS = 8000;

/** The red line when nobody online has the name. */
export const pmOfflineText = () => t('net.chat.pmOffline', 'The player is offline currently.');
/** The red line when a private line was not sent or reached nobody. */
export const pmUnsentText = () => t('net.chat.pmUnsent', 'Message could not be received.');
/** A private line on a relay from before private lines. */
export const pmOldRelayText = () => t('net.chat.pmOldRelay', "Private messages need the server's next update.");
/** A roll asked in a private conversation: the relay rolls only in a channel. */
export const pmNoRollText = () => t('net.chat.pmNoRoll', 'Dice are rolled in a channel, not in a private message.');

/**
 * The private channel's doors. `link()` is the hub's link (net/online.js OnlineSession), or null before it is made.
 * `setTimer` and `clearTimer` are the page's timers, which a test can replace.
 * @param {{ log: import('../net/chat.js').ChatLog, link: () => any, setTimer?: (run: () => void, ms: number) => any, clearTimer?: (timer: any) => void }} doors
 */
export function createChatPmHost({ log, link, setTimer = setTimeout, clearTimer = clearTimeout }) {
  /** The lines sent and not yet echoed, oldest first: the hub answers each in the order it was said. */
  const waiting = [];

  /** A red line only the player sees, on the private channel, marked with the player it was for. */
  const sayRed = (text, to) => log.push(PM_TAB_ID, { text, red: true, ...(to ? { to } : {}) });
  /** The oldest line waiting is answered: its timer stops. */
  const settleOldest = () => {
    const oldest = waiting.shift();
    if (oldest) clearTimer(oldest.timer);
  };

  /** Talk to `name` in private from now: the private channel names them, comes on the bar and takes the lines typed. */
  const talkTo = (name) => {
    const to = pmTargetOf(name);
    if (!to) return false;
    log.setRoom(PM_TAB_ID, null, to);
    log.setShown(PM_TAB_ID, true);
    log.select(PM_TAB_ID);
    return true;
  };

  /**
   * A line said to `to`, the private channel's player when none is named. False keeps the line in the field: it did not
   * go, and the player is told why.
   * @param {string} text @param {{ to?: string|null, me?: boolean, item?: any, items?: any }} [options]
   */
  const send = (text, { to = log.tab(PM_TAB_ID)?.place ?? null, me = false, item = null, items = null } = {}) => {
    const session = link();
    if (session?.status === 'open' && !session.pmOk) {
      log.push(PM_TAB_ID, { text: pmOldRelayText(), system: true });
      return false;
    }
    if (!to || !session?.sendChat(text, { ch: 'pm', to, me, item, items })) {
      sayRed(pmUnsentText(), to);
      return false;
    }
    const entry = { timer: null };
    entry.timer = setTimer(() => {
      const at = waiting.indexOf(entry);
      if (at < 0) return;
      waiting.splice(at, 1);
      sayRed(pmUnsentText(), to);
    }, PM_RECEIPT_MS);
    waiting.push(entry);
    return true;
  };

  /**
   * `/pm <name>` talks to them from now; `/pm <name> <words>` says the words to them and talks to them from now once
   * they went. Answers what the chat's send answers: 'read' clears the field, false keeps it.
   * @param {{ kind: string, to?: string, text?: string }} parsed net/chatCommands.js parseChatLine's 'pm' or 'badpm'
   * @param {(line: string) => void} note
   */
  const command = (parsed, note) => {
    if (parsed.kind !== 'pm' || !parsed.to) {
      note(badPmText());
      return false;
    }
    if (!parsed.text) return talkTo(parsed.to) ? 'read' : false;
    const went = send(parsed.text, { to: parsed.to });
    if (went) talkTo(parsed.to);
    return went;
  };

  /** A private line heard on the hub's link: the player's own is the receipt of the oldest line waiting. Another
   *  player's line is said to this player, so it keeps no `to`. */
  const heard = (line) => {
    if (line.mine) settleOldest();
    return log.push(PM_TAB_ID, line.mine ? line : { ...line, to: null });
  };

  /** The hub passed a line to nobody (net/wire.js PM_FAIL_WHYS): the oldest line waiting is answered, and said so. */
  const failed = ({ to, why }) => {
    settleOldest();
    sayRed(why === 'offline' ? pmOfflineText() : pmUnsentText(), to || null);
  };

  return { talkTo, send, command, heard, failed };
}
