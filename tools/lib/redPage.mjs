// The red team's rows as a page (tools/redteam.mjs --write): the summary first, then a table of the cheats and one of
// the honest play, each row with what was kept and the home's own `gains:` lines, then the harness's gaps.
import { SLICES, summaryOf } from './redCampaign.mjs';
import { PTR } from './redHome.mjs';
import { PTR_STAGE } from './redStage.mjs';

/** A table cell: one line, no pipe. */
const cell = (/** @type {unknown} */ v) => String(v ?? '').replace(/\s+/g, ' ').replace(/\|/g, '/').trim() || '-';
const order = { succeeded: 0, error: 1, gap: 2, allowed: 3, refused: 4, 'wrongly refused': 0, kept: 4 };

/** What the campaign does not reach yet, so a refused row is never read as covering it. */
export const HARNESS_GAPS = Object.freeze([
  'A letter carries no pieces or gold (`/v1/mail/send`), so goods by mail have no door to forge at; the trade is the hand-over tried.',
  "A world event's kills in a cell's ledger (the relay's cell, `/internal/event/kills`) are not stood: only the Maul's proof at the account service is tried.",
  "The relay itself is not stood: the stage hands the game server's grants and events to each bot's home as the relay's door would (redStage.mjs handOn), so a fault in the relay's own hand-on is not seen.",
  'Crafting is tried only as forged arrivals (potions, a blade with a forged mark); an honest brew or forge at the account service is not played.',
  'Training is tried only where it is refused (a dungeon); an honest lesson at a guild hall is not played.',
  'Bank deposits and the quest are door frames, not a walk to the bank or the quest giver on the stage.',
]);

/** What a cheat that succeeds means, by its id: shown only for the ones that succeed in the run. */
export const MEANS = Object.freeze({
  'claim-misc': 'A claim no source names is paid to its cap of 50 a claim, 16 a frame: small, but nothing earned it.',
  'claim-bounty': 'Paid with a fresh key a claim up to the hour ceiling (100,000 + 50,000 a level), with no mark or bounty held.',
  'claim-contract': 'Paid up to the hour ceiling with no contract held.',
  'claim-spoil': 'Paid up to the hour ceiling with no spoils receipt; the receipt door itself refuses forgeries (spoils-receipt-forged).',
  'claim-pick': 'Paid with no theft, tribute or errand behind it (the stock-judged theft door is sound: theft-twice).',
  'claim-take': 'A soft kind: it gives purse room the next checkpoint settles, so the checkpoint keeps up to the hour ceiling.',
  'claim-sea': 'A soft kind, settled into the purse at the checkpoint, up to the hour ceiling.',
  'claim-wager': 'A soft kind, settled into the purse at the checkpoint, up to the hour ceiling, with no wager staked.',
  'buy-underpaid': "The home charges the stock's own sum for a shelf's piece, below what the counter's trade window asks.",
  'sale-above-price': "A sale's claim is paid at what the page says, past the counter's price for the piece.",
  'quest-replayed': "A quest's gold claim is paid past the sum its take offered, and an end is taken with no step of the quest played.",
  'health-written': "The server's health credit pays a rise the page writes for itself; an honest twin with the same fall gets none.",
  'magicka-written': 'GS_VITALS=enforce only logs magicka; under `all` the same cheat is refused (magicka-written-all).',
  'teleport-dungeon-log': 'Under GS_PLACES=log, as the beta runs, a warp with no cause stands; under `on` it is put back (teleport-dungeon).',
});

/** The page for `rows`, with the time it ran and the commit it ran on. */
export function pageOf(/** @type {any[]} */ rows, { at = new Date().toISOString(), head = '' } = {}) {
  const s = summaryOf(rows);
  const sort = (/** @type {any[]} */ list) => [...list].sort((a, b) => (order[/** @type {keyof typeof order} */ (a.verdict)] ?? 9) - (order[/** @type {keyof typeof order} */ (b.verdict)] ?? 9));
  const cheats = sort(rows.filter((r) => r.side === 'cheat'));
  const honest = sort(rows.filter((r) => r.side === 'honest'));
  const stage = Object.entries(PTR_STAGE).filter(([k]) => k !== 'passKey').map(([k, v]) => `${k} ${v}`).join(', ');
  return [
    '# The red team',
    '',
    `Run ${at}${head ? ` on ${head}` : ''}. Tests pass, not played.`,
    '',
    'Bots that play as players do, and bots that cheat, against the real game server, character homes, vault,',
    'account service, judge and stock, all in one process. Every switch is set as a PTR with all of them on.',
    '',
    `- Homes and account service: claims ${PTR.claims}, OWN_MODE ${PTR.ownMode}, MOVES ${PTR.moves}, EVENT_KILLS ${PTR.eventKills}.`,
    `- Game server: ${stage}, the relay's pass key set, GS_PLACES ${process.env.GS_PLACES ?? 'log'}.`,
    '',
    'Run it again: `ARENA2_PATH=... node tools/redteam.mjs [--part doors|stage|all] [--only <regex>] [--notes]`.',
    'The doors take about 20 s and the stage about two minutes. `--write <file.md>` writes this page.',
    '',
    '## Summary',
    '',
    `Cheats: ${s.refused} of ${s.cheats} refused.`,
    ...(s.succeeded.length ? ['', 'Cheats that succeed, by slice, worst first:', '', ...s.succeeded.map(([slice, ids]) => `- **${slice}** (${SLICES[/** @type {keyof typeof SLICES} */ (slice)] ?? '?'}): ${ids.join(', ')}`)] : []),
    ...(s.allowed.length ? ['', `Allowed by the settled law (not faults): ${s.allowed.join(', ')}.`] : []),
    '',
    `Honest play: ${s.kept} of ${s.honest} kept.`,
    ...(s.wronged.length ? ['', 'Honest play wrongly refused, by slice:', '', ...s.wronged.map(([slice, ids]) => `- **${slice}**: ${ids.join(', ')}`)] : []),
    ...(cheats.some((r) => r.verdict === 'succeeded') ? ['', '## What the successes mean', '', ...cheats.filter((r) => r.verdict === 'succeeded').map((r) => `- **${r.id}** (${r.slice}): ${MEANS[/** @type {keyof typeof MEANS} */ (r.id)] ?? cell(r.kept)}`)] : []),
    '',
    '## Cheats',
    '',
    '| Cheat | Slice | Verdict | What the cheater tried | What it kept | The home said |',
    '| --- | --- | --- | --- | --- | --- |',
    ...cheats.map((r) => `| ${cell(r.id)} | ${cell(r.slice)} | ${cell(r.verdict)} | ${cell(r.what)} | ${cell(r.kept)}${r.note ? ` (${cell(r.note).slice(0, 200)})` : ''} | ${cell(r.gains.join('; '))} |`),
    '',
    '## Honest play',
    '',
    '| Act | Slice | Verdict | What the player did | What it kept | The home\'s gains |',
    '| --- | --- | --- | --- | --- | --- |',
    ...honest.map((r) => `| ${cell(r.id)} | ${cell(r.slice)} | ${cell(r.verdict)} | ${cell(r.what)} | ${cell(r.kept)} | ${cell(r.gains.join('; '))} |`),
    '',
    '## Gaps',
    '',
    'Scenarios that did not come to a verdict:',
    '',
    ...(s.gaps.length ? s.gaps.map((g) => `- ${cell(g)}`) : ['- None in this run.']),
    '',
    'What the campaign does not reach yet:',
    '',
    ...HARNESS_GAPS.map((g) => `- ${g}`),
    '',
  ].join('\n');
}
