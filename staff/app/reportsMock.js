// Made-up answers for the Reports and Audit log tabs (cases, a case, strikes, the audit log), in the shapes the staff
// routes answer. An act answers as done and changes nothing.

const MINUTE = 60;
const HOUR = 3600;
const DAY = 24 * HOUR;

/** The made-up open cases: one high and held by nobody, one medium this member holds, one low. */
function mockCases(nowSeconds) {
  return [
    {
      id: 'mockcase0001', target: 'mock000004', kind: 'chat', name: 'Copyhand', reports: 3, credible: 3, reasons: ['harassment', 'threat'],
      level: 'high', why: ['3 reporters', 'AI check: threat, high', '3 trusted reporters within an hour'],
      ai: { category: 'threat', severity: 3, confidence: 0.92, state: 'done' }, auto: null,
      openedAt: nowSeconds - 40 * MINUTE, updatedAt: nowSeconds - 10 * MINUTE, lastReport: nowSeconds - 10 * MINUTE, claim: null,
    },
    {
      id: 'mockcase0002', target: 'mock000002', kind: 'chat', name: 'Sela', reports: 2, credible: 1, reasons: ['spam'],
      level: 'medium', why: ['2 reporters', '1 strike'], ai: null, auto: null,
      openedAt: nowSeconds - 3 * HOUR, updatedAt: nowSeconds - 2 * HOUR, lastReport: nowSeconds - 2 * HOUR,
      claim: { by: 'mock-staff', name: 'Mock Aedra', until: nowSeconds + 20 * MINUTE, mine: true, idle: false },
    },
    {
      id: 'mockcase0003', target: 'mock000003', kind: 'chat', name: 'Orvald', reports: 1, credible: 0, reasons: ['other'],
      level: 'low', why: ['1 reporter', 'reporters all guests or new'], ai: { category: 'none', severity: 1, confidence: 0.6, state: 'done' }, auto: null,
      openedAt: nowSeconds - 2 * DAY, updatedAt: nowSeconds - 2 * DAY, lastReport: nowSeconds - 2 * DAY,
      claim: { by: 'mock-other', name: 'Grimbold', until: nowSeconds + 5 * MINUTE, mine: false, idle: false },
    },
  ];
}

/** A made-up strike record for an account. */
function mockRecord(target, name, nowSeconds) {
  const struck = target === 'mock000002';
  return {
    ok: true, target, name, strikes: struck ? 1 : 0, next: struck ? 1440 : 30, mutedUntil: 0, bannedUntil: 0, banReason: null,
    history: struck ? [{ kind: 'mute', until: nowSeconds - 5 * DAY, reason: 'spam in World', by: 'Mock Aedra (staff panel)', case: 'mockcase0000', at: nowSeconds - 6 * DAY }] : [],
  };
}

/** A made-up case read whole: its lines, the reporters' notes and the AI check's verdict. */
function mockCase(target, nowSeconds) {
  const listed = mockCases(nowSeconds).find((item) => item.target === target) ?? mockCases(nowSeconds)[0];
  const lineAt = (minutesAgo) => (nowSeconds - minutesAgo * MINUTE) * 1000;
  const lines = [
    { at: lineAt(45), sub: 'mock000001', name: 'Grimbold', tab: 'world', text: 'Anyone for the gate tonight?' },
    { at: lineAt(44), sub: listed.target, name: listed.name, tab: 'world', text: 'Nobody wants you there.' },
    { at: lineAt(43), sub: 'mock000001', name: 'Grimbold', tab: 'world', text: 'Easy now.' },
    { at: lineAt(42), sub: listed.target, name: listed.name, tab: 'world', text: 'Say that again and see what happens.' },
  ];
  const ai = listed.ai?.category && listed.ai.category !== 'none'
    ? { category: listed.ai.category, severity: listed.ai.severity, confidence: listed.ai.confidence, mode: 'shadow', reason: 'A veiled threat at another player.', line: { at: lines[3].at, sub: lines[3].sub } }
    : null;
  return {
    case: {
      id: listed.id, target: listed.target, kind: listed.kind, name: listed.name, status: 'open', reports: listed.reports, credible: listed.credible,
      reasons: listed.reasons, notes: ['He keeps following me around the gate.'], ai, auto: listed.auto, lines,
    },
    record: mockRecord(listed.target, listed.name, nowSeconds),
    claim: listed.claim ? { by: listed.claim.by, name: listed.claim.name, until: listed.claim.until, mine: listed.claim.mine } : null,
  };
}

/** Made-up audit rows, newest first, `before` an id. */
function mockAudit(body, nowSeconds) {
  const rows = [
    { act: 'mute', target: 'mock000002', detail: { name: 'Sela', minutes: 60, reason: 'spam in World', case: 'mockcase0002' } },
    { act: 'cases-read', target: null, detail: { sort: 'urgent' } },
    { act: 'item-hold', target: 'mock000004', detail: { char: 'r00000000000000000001', name: 'Copyhand', note: 'Seen copied in the trade log' } },
    { act: 'refused', target: null, detail: { path: '/v1/staff/config/set', need: 'admin' }, outcome: 'denied' },
    { act: 'message', target: 'mock000003', detail: { name: 'Orvald', chars: 42, id: 'mockmessage01' } },
    { act: 'rename', target: 'mock000005', detail: { from: 'Brenna', to: 'Brenna', error: 'rename-same' }, outcome: 'failed' },
  ].map((row, index) => ({
    id: 600 - index, at: nowSeconds - index * 17 * MINUTE, actor: 'mock-staff', actorName: 'Mock Aedra', role: 'admin', keyId: 'mock-key', outcome: 'ok', ...row,
  }));
  return rows
    .filter((row) => !body.before || row.id < body.before)
    .filter((row) => !body.act || row.act === body.act)
    .filter((row) => !body.target || row.target === body.target)
    .filter((row) => !body.actor || row.actor === body.actor);
}

/**
 * The data a staff route would answer, or null when this file has none for it.
 * @param {string} path @param {any} body @param {number} nowSeconds
 */
export function reportsMockData(path, body, nowSeconds) {
  if (path === '/v1/staff/cases') {
    const cases = mockCases(nowSeconds);
    if (body?.sort === 'newest') cases.sort((a, b) => b.openedAt - a.openedAt);
    const first = !body?.from;
    return {
      cases: first ? cases : [], next: null, total: cases.length, high: cases.filter((item) => item.level === 'high').length,
      lost: first ? [{ id: 'mockcase0009', target: 'mock000006', name: 'Talis', by: 'Grimbold' }] : [],
    };
  }
  if (path === '/v1/staff/case') return mockCase(body?.target, nowSeconds);
  if (path === '/v1/staff/strikes') {
    const listed = mockCases(nowSeconds).find((item) => item.target === body?.target);
    return { record: mockRecord(body?.target ?? 'mock000004', listed?.name ?? 'Copyhand', nowSeconds), claim: null };
  }
  if (path === '/v1/staff/claim') return { ok: true, case: body?.case ?? 'mockcase0001', until: nowSeconds + 30 * MINUTE };
  if (path === '/v1/staff/release') return { ok: true, case: body?.case ?? 'mockcase0001' };
  if (path === '/v1/staff/dismiss') return { ok: true, target: body?.target, case: body?.case ?? null };
  if (path === '/v1/staff/mute') {
    const minutes = Number(body?.minutes) || 0;
    return { ok: true, target: body?.target, until: minutes ? nowSeconds + minutes * MINUTE : 0, case: body?.case ?? null };
  }
  if (path === '/v1/staff/ban') {
    const days = Number(body?.days) || 0;
    return { ok: true, target: body?.target, until: days ? nowSeconds + days * DAY : 0, forever: days === 0, case: body?.case ?? null };
  }
  if (path === '/v1/staff/audit') return { rows: mockAudit(body ?? {}, nowSeconds) };
  return null;
}
