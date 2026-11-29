// Made-up answers for the Actions tab, in the shapes the staff routes answer, for a page asked to show made-up
// numbers (`?mock=1`, or a developer's own machine with no service). An act answers as done and changes nothing.

const HOUR = 3600;

/** The answer a staff route would give. @param {string} path @param {any} body @param {number} nowMs */
export function actionsMockAnswer(path, body = {}, nowMs = Date.now()) {
  const nowSeconds = Math.floor(nowMs / 1000);
  const data = mockData(path, body, nowSeconds);
  return data ? { ok: true, data, status: 200 } : { ok: false, error: 'not-found', status: 404 };
}

function mockData(path, body, nowSeconds) {
  if (path === '/v1/staff/game-door') {
    return { session: 'mock-staff-session', role: 'admin', handle: 'Mock Admin', owner: false, expiresAt: nowSeconds + 8 * HOUR };
  }
  if (path === '/v1/staff/struck') {
    return {
      players: [
        { id: 'mock000001', name: 'Grimbold', strikes: 3, lastAt: nowSeconds - HOUR, lastKind: 'ban', mutedUntil: 0, bannedUntil: nowSeconds + 48 * HOUR, banForever: false, next: 'ban' },
        { id: 'mock000002', name: 'Sela the Quick', strikes: 1, lastAt: nowSeconds - 5 * HOUR, lastKind: 'mute', mutedUntil: nowSeconds + HOUR, bannedUntil: 0, banForever: false, next: 'mute' },
        { id: 'mock000003', name: 'Orvald', strikes: 2, lastAt: nowSeconds - 30 * HOUR, lastKind: 'mute', mutedUntil: 0, bannedUntil: 0, banForever: false, next: 'mute' },
      ],
      next: null,
    };
  }
  if (path === '/v1/staff/banned') {
    return {
      banned: [
        { id: 'mock000001', name: 'Grimbold', handle: 'Grimbold', bannedUntil: nowSeconds + 48 * HOUR, banForever: false, banReason: 'Spam in trade chat', bannedBy: { id: 'mock000009', name: 'Mock Admin' }, bannedAt: nowSeconds - HOUR, banAdmin: false },
        { id: 'mock000004', name: 'Copyhand', handle: 'Copyhand', bannedUntil: 4102444800, banForever: true, banReason: 'Copied items for sale', bannedBy: null, bannedAt: nowSeconds - 72 * HOUR, banAdmin: true },
      ],
      next: null,
      sort: 'urgent',
    };
  }
  if (path === '/v1/staff/strikes') {
    const name = typeof body.name === 'string' && body.name ? body.name : 'Orvald';
    return {
      record: {
        ok: true, target: 'mock000003', name, strikes: 2, next: 60, mutedUntil: 0, bannedUntil: 0, banReason: null,
        history: [
          { kind: 'mute', until: nowSeconds - 20 * HOUR, reason: 'Insults', by: 'Mock Admin', case: null, at: nowSeconds - 30 * HOUR },
          { kind: 'mute', until: nowSeconds - 50 * HOUR, reason: 'Spam', by: 'Mock Admin', case: null, at: nowSeconds - 60 * HOUR },
        ],
      },
    };
  }
  if (path === '/v1/staff/contested') {
    const record = (char, name, handle) => ({ char, name, player: `p-${char}`, handle, at: nowSeconds - 6 * HOUR });
    const pieces = [
      { uid: 'mock-piece-1', item: { t: 120, m: 3, name: 'Ebony Longsword' }, kind: null, foundAt: nowSeconds - 2 * HOUR, level: 'high', why: ['no trail check', '4 contested pieces on this character'], copy: record('rmock0000000000000001', 'Copyhand', 'Copyhand'), first: record('rmock0000000000000002', 'Brenna', 'Brenna'), claimant: null, trail: null, now: { state: 'held', char: 'rmock0000000000000001' } },
      { uid: 'mock-piece-2', item: { t: 130, m: 5, name: 'Daedric Cuirass' }, kind: null, foundAt: nowSeconds - 9 * HOUR, level: 'low', why: ['trail checked: copier'], copy: record('rmock0000000000000001', 'Copyhand', 'Copyhand'), first: record('rmock0000000000000003', 'Talis', 'Talis'), claimant: null, trail: { at: nowSeconds - 8 * HOUR, by: 'mock000009', byName: 'Mock Admin', found: 'copier', note: 'Seen in the trade log' }, now: { state: 'held', char: 'rmock0000000000000001' } },
    ];
    // as the service does: `open` keeps only the pieces no trail check has reached
    return { pieces: body.open === true ? pieces.filter((piece) => !piece.trail) : pieces, next: null };
  }
  if (path === '/v1/staff/trade-holds') {
    return {
      characters: [
        { id: 'rmock0000000000000001', name: 'Copyhand', account: { id: 'mock000004', name: 'Copyhand' }, held: 'law', since: nowSeconds - 3 * HOUR, until: null, strikes: 0, lawHolds: 1, copies: 4, wealth: 90_000, allowance: 20_000, review: null, finding: null, staffNote: null, level: 'high', why: ['judge finding: item-unmade', '4 copies found'], playing: false, dead: false },
      ],
      next: null,
      total: 1,
    };
  }
  if (path === '/v1/staff/item/take' && body.confirm !== true) {
    return { character: { id: body.id, name: 'Copyhand', account: { id: 'mock000004', name: 'Copyhand' } }, seq: 7, at: [0, 2], piece: { name: body.key === 'mock-piece-2' ? 'Daedric Cuirass' : 'Ebony Longsword' }, key: body.key, worth: 4200, contested: true, trail: null, playing: false };
  }
  if (path.startsWith('/v1/staff/')) return { ok: true };
  return null;
}
