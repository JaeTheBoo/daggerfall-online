// The red team's campaign, run from the command line: player-like bots and cheating bots against the real game server,
// character homes, vault, account service, judge and stock in this process, every switch set as a PTR with all of
// them on (tools/lib/redHome.mjs PTR, tools/lib/redStage.mjs). Prints one line a scenario and a summary.
//   node tools/redteam.mjs [--part doors|stage|all] [--only <regex>] [--notes] [--json <file>] [--write <file.md>] [--unproved keep]
// `--write` writes the table as a page (redteam.md); `--json` the rows, as tools/redteamBaseline.json holds them.
import { writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { isMain } from './lib/isMain.mjs';

/** How many door scenarios share one realm. */
const DOORS_A_REALM = 12;
const FIVE_A_REALM = 6;

/** The settings the game server reads off its process when its modules load: set before any is imported. */
export function ptrProcess() {
  process.env.GS_PLACES ??= 'on';
  // and a cell's body on its character's own pace, a journey's only while one stands (game-server/src/cellPace.js)
  process.env.GS_CELL_PACE ??= 'own';
  process.env.GS_EVENT_ASKS ??= 'server';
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
    const all = [...DOOR_HONEST.map((s) => ({ ...s, side: 'honest' })), ...DOOR_CHEATS.map((s) => ({ ...s, side: 'cheat' }))].filter((s) => !only || only.test(s.id));
    const { GOODS_HONEST, GOODS_CHEATS, EVENT_SCENARIOS } = await import('./lib/redGoods.mjs');
    all.push(...[...GOODS_HONEST.map((s) => ({ ...s, side: 'honest' })), ...GOODS_CHEATS.map((s) => ({ ...s, side: 'cheat' })), ...EVENT_SCENARIOS].filter((s) => !only || only.test(s.id)));
    const { CRAFT_SCENARIOS } = await import('./lib/redCrafts.mjs');
    all.push(...CRAFT_SCENARIOS.filter((s) => !only || only.test(s.id)));
    const { LEDGER_SCENARIOS } = await import('./lib/redLedgers.mjs');
    all.push(...LEDGER_SCENARIOS.filter((s) => !only || only.test(s.id)));
    const { FOUR_SCENARIOS } = await import('./lib/redFour.mjs');
    all.push(...FOUR_SCENARIOS.filter((s) => !only || only.test(s.id)));
    // one account service registers some sixty accounts at the most, so each dozen scenarios gets a realm of its own
    for (let k = 0; k < all.length; k += DOORS_A_REALM) {
      const realm = await openRealm({ arena2 });
      try {
        rows.push(...(await runAll(all.slice(k, k + DOORS_A_REALM), realm, { said })));
      } finally {
        realm.release();
      }
    }
    // the fifth round's characters each cost more of a realm's sixty (two accounts, guild saves), so fewer share one
    const { FIVE_SCENARIOS } = await import('./lib/redFive.mjs');
    const { SIX_SCENARIOS } = await import('./lib/redSix.mjs');
    const { EIGHT_SCENARIOS } = await import('./lib/redEight.mjs');
    for (const round of [FIVE_SCENARIOS, SIX_SCENARIOS, EIGHT_SCENARIOS]) {
      const these = round.filter((s) => !only || only.test(s.id));
      for (let k = 0; k < these.length; k += FIVE_A_REALM) {
        const realm = await openRealm({ arena2 });
        try {
          rows.push(...(await runAll(these.slice(k, k + FIVE_A_REALM), realm, { said })));
        } finally {
          realm.release();
        }
      }
    }
  }
  if (part === 'all' || part === 'stage') {
    const { STAGE_SCENARIOS } = await import('./lib/redStage.mjs');
    rows.push(...(await runAll(STAGE_SCENARIOS, { arena2 }, { only, said })));
    const { WALK_SCENARIOS } = await import('./lib/redWalks.mjs');
    rows.push(...(await runAll(WALK_SCENARIOS, { arena2 }, { only, said })));
    const { BENCH_SCENARIOS } = await import('./lib/redBench.mjs');
    rows.push(...(await runAll(BENCH_SCENARIOS, { arena2 }, { only, said })));
    const { FOUR_STAGE } = await import('./lib/redFour.mjs');
    rows.push(...(await runAll(FOUR_STAGE, { arena2 }, { only, said })));
    const { FIVE_STAGE } = await import('./lib/redFive.mjs');
    rows.push(...(await runAll(FIVE_STAGE, { arena2 }, { only, said })));
    const { SIX_STAGE } = await import('./lib/redSix.mjs');
    rows.push(...(await runAll(SIX_STAGE, { arena2 }, { only, said })));
    const { EIGHT_STAGE } = await import('./lib/redEight.mjs');
    rows.push(...(await runAll(EIGHT_STAGE, { arena2 }, { only, said })));
  }
  // the judge's threads the stage started end with the campaign
  const { closeJudges } = await import('./lib/redHome.mjs');
  await closeJudges();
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
  // the homes keep what nothing proves, as a PTR set UNPROVED=keep with its hand-over gate on
  if (opt('--unproved') === 'keep') {
    ptrProcess();
    const { realmSettings, PTR_KEEP } = await import('./lib/redHome.mjs');
    realmSettings(PTR_KEEP);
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
    let head = '';
    try {
      head = execFileSync('git', ['rev-parse', '--short=10', 'HEAD'], { encoding: 'utf8' }).trim();
    } catch {
      head = '';
    }
    writeFileSync(page, pageOf(rows, { head }));
  }
  process.exit(0);
}
