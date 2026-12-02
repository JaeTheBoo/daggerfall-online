// The red team's campaign (tools/redteam.mjs): every scenario run in turn, each to a row of the table. A cheat's row
// says refused or succeeded and what the cheater kept, or `allowed` where the settled law lets it stand (a cell's
// journey pace); an honest row says kept or wrongly refused. A scenario that
// throws is a row of its own (`error`), so one broken door never hides the rest. Rows are plain data, so a test can
// hold them against the last run's (tools/redteamBaseline.json) and the runner can write them as a page.

/** The slices a fault is owned by, as the third round names them, and the moves outside them. */
export const SLICES = Object.freeze({
  claims: 'doors, hand-overs, quests, once-only mints',
  spoils: 'spoils, rewards',
  crafts: 'page-rolled crafts',
  court: 'crimes the server saw, the arrest and the court',
  places: 'where a building is read: by its classic block or a town pack',
  made: "the account service's products, mends",
  shelves: 'containers, prices, wagers',
  levels: 'skills, levels, Renown',
  declared: 'fights',
  uses: 'guilds',
  vitals: 'health, magicka',
  raid: "the raid bosses' blows and bodies",
  arena: "the arena's PvP switch",
  moves: 'speed and placement (no slice this round)',
  gate: 'the page gate and spawn grants (no slice this round)',
});

/** A home's line with each run of one word said once and counted: sixteen `cap`s are `cap x16`. */
export const squeeze = (/** @type {string} */ line) =>
  line.replace(/\b(\w+)(?: \1\b)+/g, (run, w) => `${w} x${run.split(' ').length}`);

/**
 * Runs `scenarios` (each `{ id, slice, side, what, run(ctx) }`) one after another on `ctx`. Answers a row each:
 * `{ id, side, slice, what, verdict, kept, note, gains, ms }`.
 * @param {any[]} scenarios @param {any} ctx @param {{ only?: RegExp | null, said?: (row: any) => void }} [o]
 */
export async function runAll(scenarios, ctx, { only = null, said = () => {} } = {}) {
  const rows = [];
  for (const s of scenarios) {
    if (only && !only.test(s.id)) continue;
    const t0 = performance.now();
    let row;
    try {
      row = await s.run(ctx);
    } catch (e) {
      row = {
        verdict: 'error',
        kept: '-',
        note: String(/** @type {any} */ (e)?.stack ?? e)
          .split('\n')
          .slice(0, 3)
          .join(' | '),
      };
    }
    const out = {
      id: s.id,
      side: s.side,
      slice: s.slice,
      what: s.what,
      verdict: row.verdict,
      kept: row.kept ?? '-',
      note: row.note ?? '',
      gains: [...new Set((row.gains ?? []).map(squeeze))].slice(0, 6),
      ms: Math.round(performance.now() - t0),
    };
    rows.push(out);
    said(out);
  }
  return rows;
}

/** A row as one line of a run's output. */
export const rowLine = (/** @type {any} */ r) =>
  `${r.side === 'cheat' ? 'CHEAT ' : 'HONEST'} ${r.verdict.padEnd(15)} ${r.slice.padEnd(8)} ${r.id.padEnd(24)} ${r.kept}${r.gains.length ? `  [${r.gains.join(' | ')}]` : ''}`;

/** The bad rows first: cheats that succeeded, then honest play refused, each by slice. */
export function summaryOf(/** @type {any[]} */ rows) {
  const by = (/** @type {any[]} */ list) => {
    /** @type {Record<string, string[]>} */
    const m = {};
    for (const r of list) (m[r.slice] ??= []).push(r.id);
    return Object.entries(m).sort((a, b) => b[1].length - a[1].length);
  };
  const cheats = rows.filter((r) => r.side === 'cheat');
  const honest = rows.filter((r) => r.side === 'honest');
  return {
    cheats: cheats.length,
    refused: cheats.filter((r) => r.verdict === 'refused').length,
    succeeded: by(cheats.filter((r) => r.verdict === 'succeeded')),
    allowed: cheats.filter((r) => r.verdict === 'allowed').map((r) => r.id),
    honest: honest.length,
    kept: honest.filter((r) => r.verdict === 'kept').length,
    wronged: by(honest.filter((r) => r.verdict === 'wrongly refused')),
    gaps: rows
      .filter((r) => r.verdict === 'gap' || r.verdict === 'error')
      .map((r) => `${r.id} (${r.verdict}): ${r.note}`),
  };
}

/** The summary as lines. */
export function summaryLines(/** @type {any[]} */ rows) {
  const s = summaryOf(rows);
  return [
    `cheats: ${s.refused} of ${s.cheats} refused`,
    ...s.succeeded.map(([slice, ids]) => `  succeeded, ${slice}: ${ids.join(', ')}`),
    ...(s.allowed.length ? [`  allowed by the settled law: ${s.allowed.join(', ')}`] : []),
    `honest: ${s.kept} of ${s.honest} kept`,
    ...s.wronged.map(([slice, ids]) => `  wrongly refused, ${slice}: ${ids.join(', ')}`),
    ...(s.gaps.length ? ['gaps and errors:', ...s.gaps.map((g) => `  ${g}`)] : []),
  ];
}

/**
 * The rows against the last run's (`{ id: verdict }`): a cheat refused before that succeeds now, or honest play kept
 * before that is refused now, is a regression; the other way is a gain to write into the baseline.
 * @param {any[]} rows @param {Record<string, string>} base
 */
export function againstBaseline(rows, base) {
  const worse = [];
  const better = [];
  for (const r of rows) {
    const was = base[r.id];
    if (!was || was === r.verdict) continue;
    const good = (/** @type {string} */ v) => v === 'refused' || v === 'kept';
    if (good(was) && !good(r.verdict)) worse.push(`${r.id}: ${was} before, ${r.verdict} now (${r.kept})`);
    else if (!good(was) && good(r.verdict)) better.push(`${r.id}: ${was} before, ${r.verdict} now`);
  }
  return { worse, better };
}
