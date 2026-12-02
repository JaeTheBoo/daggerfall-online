// The play fleet's judge (tools/playFleet.mjs): what each answer from the servers says of an act, and the report on a
// run read off its journal and the servers' log lines. An honest bot's act the servers refused or cut is a suspected
// anti-cheat fault; a cheat whose gain the server kept is a hole. Every row a bot writes passes journalSafe first, so a
// run file never holds a key, a token, a secret or a password.

/** Field names a journal row never carries, whatever nests them. */
const SECRET_FIELD =
  /^(secret|asecret|psecret|rsecret|tok|token|key|loadKey|password|lease|authorization|pass|sig|vaultKey|sessionId|session)$/i;

/** `row` with every secret-named field taken out, at any depth, and long strings cut. @param {any} row @returns {any} */
export function journalSafe(row, depth = 0) {
  if (row == null || typeof row !== 'object')
    return typeof row === 'string' && row.length > 300 ? `${row.slice(0, 297)}...` : row;
  if (depth > 6) return '{..}';
  if (Array.isArray(row)) return row.slice(0, 40).map((v) => journalSafe(v, depth + 1));
  const out = /** @type {Record<string, unknown>} */ ({});
  for (const [k, v] of Object.entries(row)) {
    if (SECRET_FIELD.test(k) || typeof v === 'function') continue;
    out[k] = journalSafe(v, depth + 1);
  }
  return out;
}

/** Answers' words that say the wire failed, not that a server judged. */
const WIRE_WORDS = new Set(['offline', 'timeout', 'error', 'lost', 'left']);
/** Words that say a claim is kept for a cause still to come: an honest page's claim waits, and is paid then. */
const KEPT_WORDS = new Set(['kept', 'wait']);

/**
 * What an answer says of the act that asked it: `ok` taken whole; `kept` held until its cause arrives; `cut` taken
 * for less than asked; `refused`; `none` when no answer came (the wire, not a verdict). `sent` is what was asked.
 * @param {string} kind @param {any} a @param {any} [sent]
 * @returns {'ok' | 'kept' | 'cut' | 'refused' | 'none'}
 */
export function answerVerdict(kind, a, sent = null) {
  if (a == null) return 'none';
  if (typeof a !== 'object') return a ? 'ok' : 'refused';
  const why = a.why ?? a.error;
  if (a.ok === false) {
    if (typeof why === 'string' && WIRE_WORDS.has(why)) return 'none';
    return 'refused';
  }
  if (kind === 'gain' && Array.isArray(a.rs)) {
    const asked = new Map((sent?.cs ?? []).map((c, k) => [k, c.c]));
    let cut = false;
    let kept = false;
    for (const [k, r] of a.rs.entries()) {
      if (KEPT_WORDS.has(r?.why)) kept = true;
      else if (r?.why || r?.again) return r?.c > 0 ? 'cut' : 'refused';
      else if (Number.isFinite(asked.get(k)) && Number(r?.c ?? 0) < Number(asked.get(k))) cut = true;
    }
    return cut ? 'cut' : kept ? 'kept' : 'ok';
  }
  if (kind === 'pack' && Array.isArray(a.rs)) {
    let kept = false;
    for (const r of a.rs) {
      if (KEPT_WORDS.has(r?.no)) kept = true;
      else if (r?.no) return 'refused';
    }
    return kept ? 'kept' : 'ok';
  }
  if (kind.startsWith('act:') && a.ok !== true) return 'refused';
  // caught is the dice's outcome, not a refusal: the watch's own play follows
  if (kind === 'steal') return a.ok === false ? 'refused' : 'ok';
  return 'ok';
}

/** A realm character's id as the servers' lines name it. */
export const CHAR_ID_RE = /\br[0-9a-f]{20}\b/g;
/** A log line's watched words: `watch-` flags, and the game server's own flags by name. */
const WATCH_RE = /\bwatch-[a-z0-9-]+/g;
const FLAG_RE = /\bflag(?:ged)?[: ]+([a-z][a-z-]{2,30})/;
const ERROR_RE =
  /\b(uncaught|unhandled|exception|TypeError|ReferenceError|RangeError|SyntaxError|ECONNRESET|EADDRINUSE|crash(?:ed)?|fatal)\b/i;

/**
 * A server's log line as the judge reads it: `[ms, side, text]` (a local run's own), or a plain line (journalctl -o cat
 * on the box), which has no time. @param {string} raw
 */
export function readLogLine(raw) {
  const m = /^(\d{13})\t([a-z]+)\t(.*)$/.exec(raw);
  if (m) return { at: Number(m[1]), side: m[2], text: m[3] };
  return { at: null, side: 'log', text: raw };
}

/** The median, 95th and worst of a list of milliseconds. @param {number[]} ms */
export function spreadOfMs(ms) {
  if (!ms.length) return { n: 0, p50: null, p95: null, max: null };
  const s = [...ms].sort((a, b) => a - b);
  const at = (/** @type {number} */ p) => s[Math.min(s.length - 1, Math.floor(p * s.length))];
  return { n: s.length, p50: at(0.5), p95: at(0.95), max: s[s.length - 1] };
}

/**
 * The report on a run: `rows` the journal's rows, `lines` the servers' log lines (raw text). Answers its parts:
 * honest acts refused, cheats that got through, cheats refused by family, what was watched, the errors, the timings,
 * and the acts by persona.
 * @param {any[]} rows @param {string[]} lines
 */
export function judgeRun(rows, lines) {
  const logs = lines.map(readLogLine);
  const byChar = new Map();
  for (const l of logs)
    for (const id of l.text.match(CHAR_ID_RE) ?? []) {
      if (!byChar.has(id)) byChar.set(id, []);
      byChar.get(id).push(l);
    }
  const near = (/** @type {any} */ row) => {
    const own = byChar.get(row.ch) ?? [];
    const timed = own.filter((l) => l.at == null || Math.abs(l.at - row.at) < 15_000);
    return timed.slice(-3).map((l) => l.text.slice(0, 240));
  };
  const honestRefused = [];
  /** A cheater's honest goals refused: after its own cheat a refusal may be the cheat's wake, so they stand apart. */
  const afterCheat = [];
  /** What the server counted where a bot can only read it after the fact: reported, never a verdict. */
  const notes = [];
  const refusal = (/** @type {any} */ r, /** @type {any} */ h) =>
    (r.persona === 'cheater' ? afterCheat : honestRefused).push(h);
  const timings = /** @type {Record<string, number[]>} */ ({});
  const acts = /** @type {Record<string, Record<string, number>>} */ ({});
  const errors = [];
  const cheats = [];
  const expects = [];
  const flagsSeen = /** @type {Record<string, number>} */ ({});
  for (const r of rows) {
    if (r.t === 'act') {
      (timings[r.kind] ??= []).push(r.ms);
      const p = (acts[r.persona] ??= {});
      p[r.kind] = (p[r.kind] ?? 0) + 1;
      if (r.verdict === 'none')
        errors.push({
          bot: r.bot,
          persona: r.persona,
          what: `${r.kind}: no answer (${r.answer?.why ?? r.answer?.error ?? '?'})`,
          at: r.at,
        });
      if (!r.cheat && (r.verdict === 'refused' || r.verdict === 'cut') && !r.mayRefuse)
        refusal(r, {
          bot: r.bot,
          persona: r.persona,
          ch: r.ch,
          act: r.kind,
          sent: r.sent,
          said: r.answer,
          verdict: r.verdict,
          log: near(r),
        });
    } else if (r.t === 'expect' && !r.cheat && !r.ok) {
      expects.push(r);
      refusal(r, {
        bot: r.bot,
        persona: r.persona,
        ch: r.ch,
        act: r.what,
        sent: null,
        said: r.found,
        verdict: 'not kept',
        log: near(r),
      });
    } else if (r.t === 'note') notes.push(r);
    else if (r.t === 'cheat') cheats.push(r);
    else if (r.t === 'error' || r.t === 'lost')
      errors.push({
        bot: r.bot,
        persona: r.persona,
        what: r.t === 'lost' ? `the home session was lost: ${r.why}` : r.error,
        at: r.at,
      });
    else if (r.t === 'flag') flagsSeen[`gs flag ${r.why}`] = (flagsSeen[`gs flag ${r.why}`] ?? 0) + (r.n ?? 1);
  }
  const through = cheats.filter((c) => c.kept === true);
  const refusedBy = /** @type {Record<string, { refused: number, through: number }>} */ ({});
  for (const c of cheats) {
    const f = (refusedBy[c.family] ??= { refused: 0, through: 0 });
    if (c.kept === true) f.through += 1;
    else f.refused += 1;
  }
  const watched = { ...flagsSeen };
  for (const l of logs) {
    for (const w of l.text.match(WATCH_RE) ?? []) watched[w] = (watched[w] ?? 0) + 1;
    const f = FLAG_RE.exec(l.text);
    if (f && !/^watch-/.test(f[1])) watched[`flag ${f[1]}`] = (watched[`flag ${f[1]}`] ?? 0) + 1;
    if (ERROR_RE.test(l.text)) errors.push({ bot: null, persona: l.side, what: l.text.slice(0, 240), at: l.at });
  }
  return {
    bots: new Set(rows.filter((r) => r.bot != null).map((r) => r.bot)).size,
    acts,
    honestRefused,
    afterCheat,
    notes,
    through,
    refusedBy,
    watched,
    errors,
    timings: Object.fromEntries(Object.entries(timings).map(([k, ms]) => [k, spreadOfMs(ms)])),
  };
}

/** The report as the owner reads it, a list of lines. @param {ReturnType<typeof judgeRun>} j */
export function reportLines(j) {
  const out = [];
  const total = Object.values(j.acts).reduce((s, p) => s + Object.values(p).reduce((a, b) => a + b, 0), 0);
  out.push(`== ${j.bots} bots, ${total} acts`);
  for (const [p, kinds] of Object.entries(j.acts).sort())
    out.push(
      `   ${p}: ${Object.values(kinds).reduce((a, b) => a + b, 0)} acts (${Object.entries(kinds)
        .sort((a, b) => b[1] - a[1])
        .map(([k, n]) => `${k} ${n}`)
        .join(', ')})`,
    );
  out.push(`== HONEST REFUSED: ${j.honestRefused.length} (each a suspected anti-cheat fault)`);
  for (const h of j.honestRefused) {
    out.push(
      `   bot ${h.bot} (${h.persona}) ${h.act} ${h.verdict}: sent ${JSON.stringify(h.sent ?? null).slice(0, 200)}; said ${JSON.stringify(h.said ?? null).slice(0, 240)}`,
    );
    for (const l of h.log) out.push(`      log: ${l}`);
  }
  out.push(`== A CHEATER'S HONEST GOALS REFUSED, after a cheat: ${j.afterCheat.length}`);
  const after = new Map();
  for (const h of j.afterCheat) {
    const k = `${h.act} ${h.verdict}: ${JSON.stringify(h.said ?? null).slice(0, 120)}`;
    after.set(k, (after.get(k) ?? 0) + 1);
  }
  for (const [k, n] of [...after].sort((a, b) => b[1] - a[1])) out.push(`   ${n} x ${k}`);
  out.push(`== NOTES (what the server counted, not a verdict): ${j.notes.length}`);
  for (const n of j.notes) out.push(`   bot ${n.bot} ${n.what}: ${n.found}`);
  out.push(`== CHEATS THAT GOT THROUGH: ${j.through.length} (each a hole)`);
  for (const c of j.through)
    out.push(`   bot ${c.bot} ${c.family}/${c.id}: tried ${c.tried}; kept ${c.gained}${c.how ? ` (${c.how})` : ''}`);
  const fams = Object.entries(j.refusedBy).sort();
  out.push(
    `== CHEATS REFUSED: ${fams.reduce((s, [, f]) => s + f.refused, 0)} of ${fams.reduce((s, [, f]) => s + f.refused + f.through, 0)}`,
  );
  for (const [fam, f] of fams) out.push(`   ${fam}: ${f.refused} refused, ${f.through} through`);
  const w = Object.entries(j.watched).sort((a, b) => b[1] - a[1]);
  out.push(`== WATCHED: ${w.length} kinds`);
  for (const [k, n] of w) out.push(`   ${k}: ${n}`);
  out.push(`== ERRORS: ${j.errors.length}`);
  const errs = new Map();
  for (const e of j.errors) errs.set(e.what, (errs.get(e.what) ?? 0) + 1);
  for (const [what, n] of [...errs].sort((a, b) => b[1] - a[1]).slice(0, 40)) out.push(`   ${n} x ${what}`);
  out.push('== TIMINGS (ms: median, 95th, worst)');
  for (const [k, t] of Object.entries(j.timings).sort())
    out.push(`   ${k.padEnd(22)} n ${String(t.n).padStart(5)}  ${t.p50} / ${t.p95} / ${t.max}`);
  return out;
}
