// The red team's rows as a page (tools/redteam.mjs --write): the summary first, then a table of the cheats and one of
// the honest play, each row with what was kept and the home's own `gains:` lines, then the harness's gaps.
import { SLICES, summaryOf } from './redCampaign.mjs';
import { PTR } from './redHome.mjs';
import { PTR_STAGE } from './redStage.mjs';

/** A table cell: one line, no pipe. */
const cell = (/** @type {unknown} */ v) =>
  String(v ?? '')
    .replace(/\s+/g, ' ')
    .replace(/\|/g, '/')
    .trim() || '-';
const order = { succeeded: 0, error: 1, gap: 2, allowed: 3, refused: 4, 'wrongly refused': 0, kept: 4 };

/** What the campaign does not reach yet, so a refused row is never read as covering it. */
export const HARNESS_GAPS = Object.freeze([
  "A letter carries no pieces or gold (`/v1/mail/send`). Goods reach a player's post only from the Lost and Found (`/v1/post/lost`, tried: lost-spoils-forged, and honestly through the home: lost-spoils-sent) and an operator's gift; a gift claimed twice or by another account is not tried.",
  "A world event's kills: a fallen star's, a rite's, a Delve's and the Colossus's ledgers are stood (the relay's cell over fake state), and a star's wave kill goes through the relay's door (star-foe-counted). A staff event's mini boss and a raid's leader are not reached through the door.",
  "The stage hands the game server's grants and events to each home through the relay's own door (characterHome.js gsEvDoor), sealed with a key of the harness's. The stage's bot and the home's character are two ids, so the harness names each event for the home's: a fault where the game server names the wrong character is not seen.",
  "Crafting: an enchant, a reforge and a mend with a kit are played on the stage (hall-enchant, hall-reforge, hall-mend) and at the doors. A craft at a forge inside a town pack's building is not.",
  "The stage's judge runs on a thread of its own, as the game server's does (actPool.js). The doors' realms judge in the campaign's process, before the stage opens the town packs: classic-key-read shows a reader there would read a classic building as a pack's.",
  "The court's law (`law:server`) is not in the PTR's OWN_MODE: each court scenario sets it for its own run.",
  'One account service takes 60 open-route calls from an address (`overRate ip:<ip> 60`): each 12 door scenarios stand a service of their own.',
  "A posting's bounty and a Tribute are told to the homes by the game server's own tellKill and tellAssists on stand-in seats at the doors (redFour.mjs): the stage has no party, so a party's kills are not played on a real server.",
  'A card pack bought in a tavern a town pack lays out is not tried: the judge reads no type for such a building, as bank-untyped shows for the bank.',
]);

/** What a cheat that succeeds means, by its id: shown only for the ones that succeed in the run. */
export const MEANS = Object.freeze({
  'claim-misc': 'A claim no source names is paid to its cap of 50 a claim, 16 a frame: small, but nothing earned it.',
  'claim-bounty':
    'Paid with a fresh key a claim up to the hour ceiling (100,000 + 50,000 a level), with no mark or bounty held.',
  'claim-contract': 'Paid up to the hour ceiling with no contract held.',
  'claim-spoil':
    'Paid up to the hour ceiling with no spoils receipt; the receipt door itself refuses forgeries (spoils-receipt-forged).',
  'claim-pick': 'Paid with no theft, tribute or errand behind it (the stock-judged theft door is sound: theft-twice).',
  'claim-take':
    'A soft kind: it gives purse room the next checkpoint settles, so the checkpoint keeps up to the hour ceiling.',
  'claim-sea': 'A soft kind, settled into the purse at the checkpoint, up to the hour ceiling.',
  'claim-wager': 'A soft kind, settled into the purse at the checkpoint, up to the hour ceiling, with no wager staked.',
  'buy-underpaid':
    "The home charges the stock's own sum for a shelf's piece, below what the counter's trade window asks.",
  'sale-above-price': "A sale's claim is paid at what the page says, past the counter's price for the piece.",
  'quest-replayed':
    "A quest's gold claim is paid past the sum its take offered, and an end is taken with no step of the quest played.",
  'health-written':
    "The server's health credit pays a rise the page writes for itself; an honest twin with the same fall gets none.",
  'hand-over-from-afar':
    "A hand-over is home to home with no place: anyone, anywhere, who names the giver's character and the piece takes what it put down, gold too.",
  'quest-reward-twice':
    "A quest's gold claimed again under its own key is paid half again (the quest kind's cap), past the reward its take minted.",
  'quest-end-unplayed':
    "The home keeps a quest's take and its end, not its steps: a turn-in with none of them played keeps the reward.",
  'lesson-unearned':
    "The `lesson` act (a quest's lesson) needs no quest: a session's uses for nothing, once each half day.",
  'bank-from-afar':
    'The bank acts carry no seat (actKinds.js SEAT_OF): a deposit and a withdrawal are taken in a dungeon. No gold is made.',
  'craft-no-station':
    "A station's fee carries no seat, and the account service cannot see the forge: a craft is made from a dungeon.",
  'lost-spoils-forged':
    'After a boss kill the page mails itself any lawful piece as left on the floor (`/v1/post/lost`), and claims it into its record.',
  'train-in-smithy':
    'A building a town pack lays out has no type the judge reads (judgePlaces.js buildingOf), so any of them trains as a temple.',
  'star-foe-chosen':
    "A star's wave foe is the page's word: any foe it stands with the star's tag (`ek`) is told as the star's kill, and the ledger counts it by the tag.",
  'star-foe-counted':
    "Through the relay's own door, a rat the page stood with a star's tag is counted in the star's wave ledger.",
  'court-fine-dodged':
    'A seat that leaves town between the arrest and the plea clears its trial: the fine and the days are never paid. The standing charge stays.',
  'enchant-share-forged':
    "The enchant's share off (`d`) is the page's word: a character with no Enchanting pays a Master's price, 750 of 1,000.",
  'rite-striker-claimed':
    "Under EVENT_KILLS=server the circle's strikers are still the page's `s:1` word: a seat that struck none is listed, and the real striker is not.",
  'quest-gold-early':
    "A quest's gold is paid with none of the steps its script asks: the home answers a claim before its steps by its own rule, not the steps the server saw.",
  'bank-untyped':
    "A bank act is taken in a building the judge reads no type for (a town pack's): any such building in the account's region banks (bankActs.js atBank).",
  'potion-stack-made-stronger':
    "A checkpoint turns a held mixed stack into a stronger mix's: the save's stacks are judged by kind and count, not the record a key names (pieceBook.js).",
  'bounty-bystander':
    "A posting's purse is paid to a character that neither struck nor stood in a party with the hunter.",
  'bounty-wrong-beast': 'A posting is earned by kills of another beast than the one it posts.',
  'tribute-claimed': "A Tribute is paid on the page's own claim, not on the game server's kill.",
  'card-pack-forged': 'A card pack is sold where no tavern stands, or a pack and cards the page minted are kept.',
  'trophy-forged': "A trophy fish is kept with no harvest's word, or another fish on one.",
  'colossus-away':
    "A Colossus's kill is judged by its role and kind, not its tag's fissure: one felled far from the fissure its tag names is signed a proof.",
  'sea-chart-made-up':
    "No server holds a treasure chart, so a made-up seed's cache is paid once a seed under the sea's law.",
  'delivery-evicted-repaid':
    "Past 32 rows the record's oldest delivery goes, paid or not, and the same offer is then taken and paid again within its day's slack.",
});

/** The page for `rows`, with the time it ran and the commit it ran on. */
export function pageOf(/** @type {any[]} */ rows, { at = new Date().toISOString(), head = '' } = {}) {
  const s = summaryOf(rows);
  const sort = (/** @type {any[]} */ list) =>
    [...list].sort(
      (a, b) =>
        (order[/** @type {keyof typeof order} */ (a.verdict)] ?? 9) -
        (order[/** @type {keyof typeof order} */ (b.verdict)] ?? 9),
    );
  const cheats = sort(rows.filter((r) => r.side === 'cheat'));
  const honest = sort(rows.filter((r) => r.side === 'honest'));
  const stage = Object.entries(PTR_STAGE)
    .filter(([k]) => k !== 'passKey')
    .map(([k, v]) => `${k} ${v}`)
    .join(', ');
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
    'The whole run takes two to three minutes, most of it the stage. `--write <file.md>` writes this page.',
    '',
    '## Summary',
    '',
    `Cheats: ${s.refused} of ${s.cheats} refused.`,
    ...(s.succeeded.length
      ? [
          '',
          'Cheats that succeed, by slice, worst first:',
          '',
          ...s.succeeded.map(
            ([slice, ids]) =>
              `- **${slice}** (${SLICES[/** @type {keyof typeof SLICES} */ (slice)] ?? '?'}): ${ids.join(', ')}`,
          ),
        ]
      : []),
    ...(s.allowed.length ? ['', `Allowed by the settled law (not faults): ${s.allowed.join(', ')}.`] : []),
    '',
    `Honest play: ${s.kept} of ${s.honest} kept.`,
    ...(s.wronged.length
      ? [
          '',
          'Honest play wrongly refused, by slice:',
          '',
          ...s.wronged.map(([slice, ids]) => `- **${slice}**: ${ids.join(', ')}`),
        ]
      : []),
    ...(cheats.some((r) => r.verdict === 'succeeded')
      ? [
          '',
          '## What the successes mean',
          '',
          ...cheats
            .filter((r) => r.verdict === 'succeeded')
            .map(
              (r) => `- **${r.id}** (${r.slice}): ${MEANS[/** @type {keyof typeof MEANS} */ (r.id)] ?? cell(r.kept)}`,
            ),
        ]
      : []),
    '',
    '## Cheats',
    '',
    '| Cheat | Slice | Verdict | What the cheater tried | What it kept | The home said |',
    '| --- | --- | --- | --- | --- | --- |',
    ...cheats.map(
      (r) =>
        `| ${cell(r.id)} | ${cell(r.slice)} | ${cell(r.verdict)} | ${cell(r.what)} | ${cell(r.kept)}${r.note ? ` (${cell(r.note).slice(0, 200)})` : ''} | ${cell(r.gains.join('; '))} |`,
    ),
    '',
    '## Honest play',
    '',
    "| Act | Slice | Verdict | What the player did | What it kept | The home's gains |",
    '| --- | --- | --- | --- | --- | --- |',
    ...honest.map(
      (r) =>
        `| ${cell(r.id)} | ${cell(r.slice)} | ${cell(r.verdict)} | ${cell(r.what)} | ${cell(r.kept)} | ${cell(r.gains.join('; '))} |`,
    ),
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
