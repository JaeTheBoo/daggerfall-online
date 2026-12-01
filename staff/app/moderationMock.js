// Made-up answers for the Characters tab's moderation cards (struck, banned, watchlist, staff notes, direct chat,
// message states and rename), in the shapes the staff routes answer. An act answers as done and changes nothing.

const HOUR = 3600;
const DAY = 24 * HOUR;

/**
 * The data a staff route would answer, or null when this file has none for it.
 * @param {string} path @param {any} body @param {number} nowSeconds
 */
export function moderationMockData(path, body, nowSeconds) {
  if (path === '/v1/staff/struck') {
    return {
      players: [
        { id: 'mock000004', name: 'Copyhand', handle: 'Copyhand', strikes: 3, lastAt: nowSeconds - 2 * HOUR, lastKind: 'mute', mutedUntil: nowSeconds + HOUR, bannedUntil: 0, banForever: false, next: 'ban' },
        { id: 'mock000002', name: 'Sela', handle: 'Sela', strikes: 1, lastAt: nowSeconds - 3 * DAY, lastKind: 'mute', mutedUntil: 0, bannedUntil: 0, banForever: false, next: 'mute' },
      ],
      next: null,
    };
  }
  if (path === '/v1/staff/banned') {
    return {
      banned: [
        { id: 'mock000009', name: 'Gloomfang', handle: 'Gloomfang', bannedUntil: nowSeconds + 6 * DAY, banForever: false, banReason: 'Spam in World chat', bannedBy: { id: 'mock000001', name: 'Mock Aedra' }, bannedAt: nowSeconds - DAY, banAdmin: true },
      ],
      next: null,
      sort: 'urgent',
    };
  }
  if (path === '/v1/staff/watch') {
    return { watch: [{ sub: 'mock000004', name: 'Copyhand', at: nowSeconds - 2 * DAY }], max: 50, next: null };
  }
  if (path === '/v1/staff/watch/events') {
    return {
      online: [{ sub: 'mock000004', name: 'Copyhand', at: nowSeconds - 120 }],
      events: [
        { id: 'trade:1:a', kind: 'trade', at: nowSeconds - HOUR, sub: 'mock000004', name: 'Copyhand', with: 'mock000002', withName: 'Sela', gold: 40_000, items: 2 },
        { id: 'report:7', kind: 'report', at: nowSeconds - 5 * HOUR, sub: 'mock000004', name: 'Copyhand', reason: 'harassment', case: 'mock-case-1' },
      ],
      next: null,
      total: 2,
      cursor: nowSeconds,
      since: nowSeconds - DAY,
    };
  }
  if (path === '/v1/staff/watch/add' || path === '/v1/staff/watch/remove') return { ok: true, sub: body.target, name: 'Mock player' };
  if (path === '/v1/staff/notes') {
    return {
      target: body.target,
      name: 'Mock player',
      notes: [{ id: 2, at: nowSeconds - DAY, by: 'mock000001', byName: 'Mock Aedra', text: 'Warned in person about trade spam.' }],
      next: null,
    };
  }
  if (path === '/v1/staff/notes/add') return { ok: true, note: { id: 3, at: nowSeconds, by: 'mock000001', byName: 'Mock Aedra', text: body.text } };
  if (path === '/v1/staff/chat') {
    return {
      target: body.target,
      name: 'Mock player',
      open: true,
      why: 'talk',
      playerIn: true,
      frozen: null,
      lines: [
        { id: 2, at: nowSeconds - 60, staff: false, text: 'Hello? What did I do?' },
        { id: 1, at: nowSeconds - 120, staff: true, text: 'Hi, a quick word about the trade channel.', by: 'Mock Aedra' },
      ],
      next: null,
    };
  }
  if (path === '/v1/staff/talk') return { ok: true, target: body.target, name: 'Mock player', why: 'talk', playerIn: false };
  if (path === '/v1/staff/chat-send') return { ok: true, target: body.target, line: { id: 3, at: nowSeconds, staff: true, text: body.text, by: 'Mock Aedra' }, live: true };
  if (path === '/v1/staff/chat-close') return { ok: true, target: body.target };
  if (path === '/v1/staff/message') {
    return { ok: true, message: { id: 'mock-message-1', at: nowSeconds, target: body.target, text: body.text, state: 'delivered', label: 'Delivered', okAt: null } };
  }
  if (path === '/v1/staff/messages') {
    return { messages: [{ id: 'mock-message-1', at: nowSeconds - 30, target: body.target, text: 'Please stop trading in World chat.', state: 'ok', label: 'they pressed OK', okAt: nowSeconds - 5 }], next: null };
  }
  if (path === '/v1/staff/player/rename') return { ok: true, target: body.target, ...(body.char ? { char: body.char } : {}), from: 'Old name', to: body.to };
  return null;
}
