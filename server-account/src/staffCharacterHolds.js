// @ts-check
// One character's trade hold, for the staff page's Characters tab: why it stands, since when and until when, who laid it,
// what the law found, the law's count, and every hold laid or lifted that the findings still keep. This only reads:
// staffRealm.js lays and lifts a hold, and verdict.js is the judge's own.
import { STRIKES_FOR_TIMED } from './judge.js';
import { LAW_FADE_S } from './verdict.js';
import { REALM_FINDINGS_KEEP_S } from './review.js';
import { lawOf, pieceNameOf } from './staffPlayers.js';

/** The most lines of history one read answers. */
export const HOLD_HISTORY_MAX = 20;
/** The newest findings one read looks through: staff acts that touch no hold lie among them. */
const FINDINGS_READ_MAX = 100;
const DAY_S = 86_400;
/** The staff acts that lay a hold or lift one. A purse mend lifts one only where its finding says `lifted`. */
const HOLD_ACTS = new Set(['hold', 'clear', 'timed', 'rollback']);

const parse = (/** @type {unknown} */ text) => {
  try {
    return typeof text === 'string' ? JSON.parse(text) : null;
  } catch {
    return null;
  }
};

/**
 * The law's findings as staff read them: each code once for each kind of piece, with the piece's name and how many.
 * `piece` is null for a finding on the character itself, such as its purse.
 * @param {unknown} findings a law finding's `findings` (judge.js) @returns {{ code: string, piece: string | null, count: number }[]}
 */
export function foundOf(findings) {
  /** @type {Map<string, { code: string, piece: string | null, count: number }>} */
  const found = new Map();
  for (const finding of Array.isArray(findings) ? findings : []) {
    if (typeof finding?.code !== 'string') continue;
    const key = `${finding.code}:${finding.t ?? ''}`;
    const seen = found.get(key);
    if (seen) seen.count += 1;
    else found.set(key, { code: finding.code, piece: finding.t == null ? null : pieceNameOf({ templateIndex: finding.t }), count: 1 });
  }
  return [...found.values()];
}

/** A finding as one line of the holds' history, or null for one that laid and lifted none. @param {any} row */
function historyLine(row) {
  const detail = parse(row.detail) ?? {};
  // a finding staff had excused already holds nothing
  if (row.kind === 'law') return detail.excused === true ? null : { at: row.at, act: 'law', found: foundOf(detail.findings) };
  if (row.kind === 'budget') return { at: row.at, act: 'budget', over: detail.over ?? null };
  if (!HOLD_ACTS.has(detail.act) && !(detail.act === 'mend' && detail.lifted === true)) return null;
  return { at: row.at, act: detail.act, by: detail.by ?? null, note: detail.note ?? null, was: detail.was ?? null };
}

/**
 * A character's trade hold and its history, newest first, with the read's audit row in the same batch. `hold` is null for
 * one free to trade. Its `until` is the law's timed hold alone, while it runs.
 * @param {any} db @param {any} character its realm_characters row @param {number} nowS @param {any} auditRow the read's audit statement
 */
export async function characterHolds(db, character, nowS, auditRow) {
  const [[findings], law] = await Promise.all([
    db.batch([
      db
        .prepare(
          `SELECT at, kind, detail FROM realm_findings WHERE char_id = ?1 AND kind IN ('law', 'budget', 'staff')
          ORDER BY at DESC, id DESC LIMIT ?2`,
        )
        .bind(character.id, FINDINGS_READ_MAX),
      auditRow,
    ]),
    character.held === 'law' ? lawOf(db, character) : null,
  ]);
  const lines = (findings?.results ?? []).map(historyLine).filter((/** @type {any} */ line) => line !== null);
  const laidByStaff = character.held === 'staff' ? lines.find((/** @type {any} */ line) => line.act === 'hold') : null;
  const strikes = Number(character.strikes) || 0;
  const timedHolds = Number(character.law_holds) || 0;
  return {
    character: { id: character.id, name: character.name },
    hold: character.held
      ? {
          why: character.held,
          since: character.held_at ?? null,
          until: character.held === 'law' && Number(character.held_until) > nowS ? character.held_until : null,
          by: laidByStaff?.by ?? null,
          note: laidByStaff?.note ?? null,
          found: foundOf(law?.findings),
          allowance: character.allowance ?? null,
        }
      : null,
    law: {
      strikes,
      strikesForTimed: STRIKES_FOR_TIMED,
      timedHolds,
      forgottenAt: (strikes || timedHolds) && character.law_at != null ? character.law_at + LAW_FADE_S : null,
    },
    copies: Number(character.dupes) || 0,
    history: lines.slice(0, HOLD_HISTORY_MAX),
    historyDays: REALM_FINDINGS_KEEP_S / DAY_S,
  };
}
