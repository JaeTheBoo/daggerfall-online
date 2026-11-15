// The red team's campaign, run from the command line: player-like bots and cheating bots against the real game server,
// character homes, vault, account service, judge and stock in this process, every switch set as a PTR with all of
// them on (tools/lib/redHome.mjs PTR, tools/lib/redStage.mjs). Prints one line a scenario and a summary.
//   node tools/redteam.mjs [--part doors|stage|all] [--only <regex>] [--notes] [--json <file>] [--write <file.md>]
// `--write` writes the table as a page (redteam.md); `--json` the rows, as tools/redteamBaseline.json holds them.
import { writeFileSync } from 'node:fs';
import { isMain } from './lib/isMain.mjs';

/** The settings the game server reads off its process when its modules load: set before any is imported. */
export function ptrProcess() {
  process.env.GS_PLACES ??= 'on';
}

/**
 * The campaign: the homes' doors and the stage's play, or one `part` of it. Answers the rows.
 * @param {{ arena2: string, part?: string, only?: RegExp | null, said?: (row: any) => void }} o
 */
export async function campaign({ arena2, part = 'all', only = null, said = () => {} }) {
  ptrProcess();
  const { runAll } = await import('./lib/redCampaign.mjs');
  const rows = [];
  if (part === 'all' || part === 'doors') {
    const { openRealm } = await import('./lib/redHome.mjs');
    const { DOOR_CHEATS, DOOR_HONEST } = await import('./lib/redDoors.mjs');
    const realm = await openRealm({ arena2 });
    try {
      rows.push(...(await runAll([...DOOR_HONEST.map((s) => ({ ...s, side: 'honest' })), ...DOOR_CHEATS.map((s) => ({ ...s, side: 'cheat' }))], realm, { only, said })));
    } finally {
      realm.release();
    }
  }
  if (part === 'all' || part === 'stage') {
    const { STAGE_SCENARIOS } = await import('./lib/redStage.mjs');
    rows.push(...(await runAll(STAGE_SCENARIOS, { arena2 }, { only, said })));
  }
  return rows;
}

if (isMain(import.meta.url)) {
  const args = process.argv.slice(2);
  const opt = (/** @type {string} */ name) => {
    const i = args.indexOf(name);
    return i >= 0 ? args[i + 1] : null;
  };
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) {
    console.error('ARENA2_PATH is not set (sh tools/fetch-data.sh)');
    process.exit(2);
  }
  const { rowLine, summaryLines } = await import('./lib/redCampaign.mjs');
  const out = (/** @type {string} */ s) => process.stdout.write(`${s}\n`);
  const t0 = performance.now();
  const rows = await campaign({ arena2, part: opt('--part') ?? 'all', only: opt('--only') ? new RegExp(String(opt('--only'))) : null, said: (r) => out(rowLine(r) + (args.includes('--notes') && r.note ? `\n         ${r.note}` : '')) });
  out('');
  for (const line of summaryLines(rows)) out(line);
  out(`${rows.length} scenarios in ${((performance.now() - t0) / 1000).toFixed(1)} s`);
  const json = opt('--json');
  if (json) writeFileSync(json, `${JSON.stringify(Object.fromEntries(rows.map((r) => [r.id, r.verdict])), null, 2)}\n`);
  const page = opt('--write');
  if (page) {
    const { pageOf } = await import('./lib/redPage.mjs');
    writeFileSync(page, pageOf(rows));
  }
  process.exit(0);
}
