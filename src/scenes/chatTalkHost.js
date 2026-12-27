// @ts-check
// WHERE A TYPED LINE GOES: the channel the player talks in, for the chat's picker beside the field and for a channel
// command said alone (/w, /r, /t, /lfg, /g, /l, /p, /lc). The chat's tabs only show lines; this decides where a line
// is said. The picker lists the channels the player can talk in now, and choosing Trade or LFG joins it. The host
// (scenes/world.js) wires it to the chat panel's `channels` and to its onSend.
//
// Not a DFU member: Daggerfall Unity has no chat.
import { OPT_CHANNELS, STAFF_TAB_ID, PM_TAB_ID, NO_GUILD_TEXT, NO_LANG_TEXT } from '../net/chat.js';
import { CHAT_VIEW_KINDS, chatKindLabel, chatTabTitle } from '../net/chatViews.js';
import { NO_PARTY_TEXT } from '../ui/socialPanel.js';
import { setPref } from '../systems/uiPrefs.js';

/** The channels the picker offers, in its order: the tabs' channel kinds, then the Staff thread. A private line is
 *  begun with /pm, which names its player, so the list leaves the private channel out. */
const TALK_ORDER = Object.freeze([...CHAT_VIEW_KINDS.filter((kind) => kind !== 'system' && kind !== PM_TAB_ID), STAFF_TAB_ID]);

/** Why a channel cannot be talked in, for the channels on the bar only while the player is in one. */
const NOT_IN_TEXT = Object.freeze({ party: NO_PARTY_TEXT, guild: NO_GUILD_TEXT, lang: NO_LANG_TEXT });

/**
 * The talk channel's doors. `joined(id)` says whether the player listens to Trade or LFG; `join(id, on, { say })` is
 * the host's /join door (it keeps the choice, opens the channel, makes it the talk channel and says so);
 * `listenFrame()` moves the Trade and LFG links to the kept choice at once.
 * @param {{ log: import('../net/chat.js').ChatLog, joined: (id: string) => boolean, join: (id: string, on: boolean, options?: { say?: boolean }) => void, listenFrame: () => void }} doors
 */
export function createChatTalkHost({ log, joined, join, listenFrame }) {
  /** Trade and LFG: joined by choice, so a choice to talk there joins. */
  const isOptional = (id) => Object.hasOwn(OPT_CHANNELS, id);
  /** Whether the player can talk in `id` now: a channel on the bar, or Trade or LFG, which the choice joins. */
  const canTalk = (id) => isOptional(id) || log.tab(id)?.shown === true;

  /** The picker's rows: `[{ id, label, title }]`, every channel the player can talk in now. */
  const list = () =>
    TALK_ORDER.filter((id) => canTalk(id) && log.tab(id)).map((id) => ({
      id,
      label: chatKindLabel(id),
      title: chatTabTitle(log.tab(id)),
    }));

  /** Talk in `id` from now: Trade or LFG not yet joined is joined first, which makes it the talk channel. */
  const pick = (id) => {
    if (isOptional(id) && !joined(id)) {
      join(id, true, { say: true });
      return;
    }
    log.select(id);
  };

  /**
   * A channel command said alone: talk in that channel from now, or say why the player cannot. The field clears and
   * the chat stays open ('read'), so the next line goes there.
   * @param {string} id @param {(line: string) => void} note a line only the player sees
   */
  const switchTo = (id, note) => {
    if (canTalk(id)) pick(id);
    else note(NOT_IN_TEXT[id] ?? '');
    return 'read';
  };

  /**
   * A line said with a channel command: once it went, the player talks in that channel from now. An aside (/ooc)
   * moves nothing. Answers what the send answered.
   * @param {{ tab: string, wrap?: string|null }} command @param {unknown} went
   */
  const sent = (command, went) => {
    if (went !== false && !command.wrap && canTalk(command.tab)) log.select(command.tab);
    return went;
  };

  /** Listen to Trade or LFG, or stop, with nothing said: the chat's tabs decide it (ui/chatPanel.js). */
  const listen = (id, on) => {
    if (!isOptional(id)) return;
    setPref(OPT_CHANNELS[id].pref, !!on);
    listenFrame();
  };

  return { list, pick, switchTo, sent, listen, joined };
}
