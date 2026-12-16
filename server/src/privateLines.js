// @ts-check
// A PRIVATE LINE: a player's words to one other player online (`{t:'chat', ch:'pm', to, text}`), said on the hub link
// and heard by the two of them alone. The hub holds a socket of everyone online, every shard's through its bus, so it is
// the one room that can find the player named. It finds them by the name's fold (hubShards.js foldFind), so case,
// spaces and apostrophes do not matter, and never a hidden staff socket. A line it cannot pass on is answered to its
// sender alone (`{t:'pmfail', to, why}`, net/wire.js PM_FAIL_WHYS). Like a party's line it is stamped and never fed to
// the reviewer: a private line reaches a moderator only in a report.

// Not a DFU member: Daggerfall Unity has no chat.
import { isSocialRoom, tokenGate, PM_CHAT_ROOM_HZ_MAX } from '../../src/net/wire.js';
import { foldFind } from '../../src/net/hubShards.js';
import { frozenAt } from './staffFreeze.js';

/**
 * The sockets of the one player online whose name folds to `folded`, but never the sender's own account: `{ found }`
 * with their name and sockets, or `{ why }` for a line that goes nowhere ('offline': nobody by that name; 'unsent': only
 * the sender, or more than one player, or a frozen one).
 * @param {any} room the hub @param {any} sender the sender's attachment @param {string} folded @param {number} nowS
 */
function playerNamed(room, sender, folded, nowS) {
  /** @type {Map<string, { name: string, sockets: any[], frozen: boolean }>} */
  const players = new Map();
  let senderMatched = false;
  for (const [socket, attachment] of room._all()) {
    if (attachment.hid || !attachment.id || room._dead.has(socket) || room._gone.has(socket)) continue;
    let fold = room._folds.get(attachment);
    if (fold === undefined) room._folds.set(attachment, (fold = foldFind(attachment.name)));
    if (fold !== folded) continue;
    const account = attachment.sub ?? attachment.id;
    if (account === (sender.sub ?? sender.id)) {
      senderMatched = true;
      continue;
    }
    const player = players.get(account) ?? { name: attachment.name, sockets: [], frozen: false };
    player.sockets.push(socket);
    player.frozen ||= frozenAt(attachment, nowS);
    players.set(account, player);
  }
  if (players.size === 0) return { why: senderMatched ? 'unsent' : 'offline' };
  const [player] = players.values();
  if (players.size > 1 || player.frozen) return { why: 'unsent' };
  return { found: player };
}

/**
 * A PRIVATE LINE (index.js `_sayLine`): on the hub link alone, from a verified account, on the hub's budget for them and
 * a new voice's pace. Passed to every socket of the player named and echoed to the sender, which is the sender's receipt.
 * @param {any} room the hub @param {any} ws the sender's socket @param {any} sender its attachment
 * @param {any} frame the line as the hub says it, its `to` the name the sender typed @param {number} now
 */
export async function privateLine(room, ws, sender, frame, now) {
  if (frame.t !== 'chat') return;   // a roll is said in a channel, never to one player
  if (!isSocialRoom(sender.key)) { room._junk(ws); return; }
  const fail = (why) => room._send(ws, JSON.stringify({ t: 'pmfail', to: frame.to, why }));
  const folded = foldFind(frame.to);
  if (!sender.sub || !folded) { fail('unsent'); return; }
  const wait = room._newVoiceWait(sender, now);
  if (wait > 0) { room._send(ws, JSON.stringify({ t: 'slowed', ms: Math.ceil(wait) })); return; }
  const budget = tokenGate(room._pmChat, now, PM_CHAT_ROOM_HZ_MAX);
  room._pmChat = budget.bucket;
  if (!budget.pass) return;
  const { found, why } = playerNamed(room, sender, folded, Math.floor(now / 1000));
  if (!found) { fail(why); return; }
  room._newVoiceSpends(sender, now);
  const stamped = await room._stamped(ws, sender, 'pm', frame);
  if (!stamped) return;
  const line = JSON.stringify({ ...stamped, ch: 'pm', to: found.name });
  for (const socket of [...found.sockets, ws]) room._send(socket, line);
}
