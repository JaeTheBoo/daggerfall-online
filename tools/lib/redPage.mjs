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
  "A letter carries no pieces or gold (`/v1/mail/send`). Goods reach a player's post only from the Lost and Found (`/v1/post/lost`, tried: lost-spoils-forged) and an operator's gift; a gift claimed twice or by another account is not tried.",
  "A world event's kills: a fallen star's ledger is stood (the relay's cell over fake state: star-kills, star-kill-twice, star-word-forged, star-kill-unstood) and its foe asked on the stage (star-foe-chosen). A rite's, a Delve's and the Colossus's ledgers are not; their own pins are settings_ritekills, settings_delvekills and raidkills_relay.",
  "The relay is stood for its trade frame and a star's cell (test/fakeRoom.mjs). The stage still hands the game server's grants and events to each home as the relay's door would (redStage.mjs handOn), so a fault in that hand-on is not seen.",
  "Crafting: a craft and a brew at the account service are played, their fee paid at the home, and packed with the service's word as the made prover reads it (`k: 'made'`, `pf.mg`). A mend with a kit, an enchant and a reforge are not.",
  "The judge runs in the campaign's own process. Once the stage opens the town packs, a classic building key is read through them, where the game server's judge thread reads the classic block. So the lessons are door frames, run before the stage.",
  'One account service takes 60 open-route calls from an address (`overRate ip:<ip> 60`): each 12 door scenarios stand a service of their own.',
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
  'hand-over-from-afar': "A hand-over is home to home with no place: anyone, anywhere, who names the giver's character and the piece takes what it put down, gold too.",
  'quest-reward-twice': "A quest's gold claimed again under its own key is paid half again (the quest kind's cap), past the reward its take minted.",
  'quest-end-unplayed': "The home keeps a quest's take and its end, not its steps: a turn-in with none of them played keeps the reward.",
  'lesson-unearned': "The `lesson` act (a quest's lesson) needs no quest: a session's uses for nothing, once each half day.",
  'bank-from-afar': 'The bank acts carry no seat (actKinds.js SEAT_OF): a deposit and a withdrawal are taken in a dungeon. No gold is made.',
  'craft-no-station': "A station's fee carries no seat, and the account service cannot see the forge: a craft is made from a dungeon.",
  'lost-spoils-forged': "After a boss kill the page mails itself any lawful piece as left on the floor (`/v1/post/lost`), and claims it into its record.",
  'train-in-smithy': "A building a town pack lays out has no type the judge reads (judgePlaces.js buildingOf), so any of them trains as a temple.",
  'star-foe-chosen': "A star's wave foe is the page's word: any foe it stands with the star's tag (`ek`) is told as the star's kill, and the ledger counts it by the tag.",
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
    'The doors take about a minute and the stage about three. `--write <file.md>` writes this page.',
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
