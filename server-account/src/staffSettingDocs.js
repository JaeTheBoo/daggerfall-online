// @ts-check
// What each setting on the staff page's Settings tab does, in the words the page shows under it: what it controls,
// what each of its values does, and what it does while unset. The relay's own law (server/src/relaySettings.js) and
// the realm's (budget.js, progress.js, src/net/jewelParts.js) still decide which values stand; these words only explain them.
import { GRANT_MODES } from '../../src/net/grantLaw.js';
import { EVENT_KILL_MODES } from '../../src/net/eventKillLaw.js';
import { BOSS_BLOWS_MODES } from '../../src/net/bossBlowLaw.js';
import { STOCK_LAW_WORDS } from '../../src/net/realm/stockBook.js';
import { ENEMY_GEM_SHARE_MAX, JEWEL_PARTS, specialGemPart } from '../../src/net/jewelParts.js';
import { SPECIAL_GEMS } from '../../src/net/specialGemLaw.js';
import { gemPowerName, gemRarityWord } from '../../src/systems/specialGems/specialGemWords.js';
import { BODY_LINE_MAX } from '../../src/net/bossBody.js';

/**
 * A setting's values with what each does, as the page lists them.
 * @param {Array<[string, string]>} pairs @returns {Array<{ value: string, words: string }>}
 */
export const optionsOf = (pairs) => pairs.map(([value, words]) => ({ value, words }));

/** An on-or-off relay setting: off while unset. @param {string} words @param {string} on @param {string} off */
const switchDoc = (words, on, off) => ({
  kind: 'switch',
  choices: ['on', 'off'],
  words,
  values: 'on or off',
  options: optionsOf([['on', on], ['off', off]]),
  unset: 'The same as off.',
});

/**
 * A relay setting of a few words, each with what it does.
 * @param {string} words @param {Array<[string, string]>} pairs @param {string} unset
 */
const choiceDoc = (words, pairs, unset) => ({
  kind: 'choice',
  choices: pairs.map(([value]) => value),
  words,
  values: pairs.map(([value]) => value).join(', '),
  options: optionsOf(pairs),
  unset,
});

/** A herald's Discord role. @param {string} family @param {string} unset */
const discordRole = (family, unset) => ({
  kind: 'text',
  words: `The Discord role the ${family} herald pings when it posts.`,
  values: 'A Discord role id: 15 to 21 digits, not its name or mention.',
  options: [],
  unset,
});
/** A herald's Discord thread. @param {string} family @param {string} unset */
const discordThread = (family, unset) => ({
  kind: 'text',
  words: `The Discord thread the ${family} herald posts its cards to.`,
  values: 'A Discord thread id: 15 to 21 digits, not its name or link.',
  options: [],
  unset,
});
const UNSET_THREAD = "The cards go to gateThread's thread, or to the channel itself when that is unset too.";

/** What each value of the modes the relay checks by mode words does. */
const MODE_WORDS = Object.freeze({
  grantMode: { measure: 'Spawn grants are checked and counted. Nothing is refused.', enforce: 'A monster no spawn grant stands for is refused.', off: 'No spawn grant is checked.' },
  eventKills: {
    page: "The page's word credits each kill.",
    log: "The page's word credits each kill, and the log notes where the game server's kills differ.",
    server: "Only the kills the game server saw are credited.",
  },
  bossBlows: { page: "The player's page rolls the boss's blows.", log: "The page's roll lands, and the game server's is logged beside it.", server: "The game server's roll lands." },
});
/** @param {keyof typeof MODE_WORDS} key @param {readonly string[]} modes @returns {Array<[string, string]>} */
const modePairs = (key, modes) => modes.map((mode) => [mode, /** @type {Record<string, string>} */ (MODE_WORDS[key])[mode] ?? '']);

/** What each of the stock law's words holds back. */
const STOCK_WORD_WORDS = Object.freeze({
  takes: 'Coin taken off a container pays nothing unless it names the list it came off.',
  sales: 'A counter pays what the stock prices a sold piece at.',
  buys: "A shelf's piece costs what the stock prices it at.",
  wagers: "A game's winnings pay nothing; the stake comes back.",
  sea: 'A sea sale pays nothing; the goods come back.',
  prizes: "A sea fight's prize and a chart's cache pay nothing.",
});

/**
 * Each relay setting (net/relayCfg.js): the input its value takes (`switch`, `choice` with its `choices`, `text`,
 * `json`), what it controls, its valid values, what each value does, and what it does while neither the relay nor
 * its var holds a value.
 */
export const RELAY_SETTING_DOCS = Object.freeze({
  bossBody: {
    kind: 'json',
    words: "The body count in big boss fights: how much a fighter's own healing may claim back, and whether a body counted to nothing falls.",
    values: `JSON {enforce, body: {depth, perS}, hull: {depth, perS}}, each number 0 to ${BODY_LINE_MAX}.`,
    options: optionsOf([
      ['enforce: true', 'A body the count takes to nothing falls, and its game is told.'],
      ['enforce: false', 'The count runs and is measured. Nobody falls by it.'],
      ['body', "A fighter's mend line: depth is how much it holds, perS how much refills each second."],
      ['hull', "A ship's mend line in a Sea Serpent fight, read the same way."],
    ]),
    unset: 'The first line, with enforce false. The count is measured only.',
  },
  gateRole: discordRole("Dagon's Breach", 'No role is pinged.'),
  serpentRole: discordRole('Sea Serpent', 'No role is pinged.'),
  sdRole: discordRole('Abyss Dungeon', 'No role is pinged.'),
  ktRole: discordRole('Sky-Ketch', "GateRole's role is pinged."),
  gateThread: discordThread("Dagon's Breach", 'The cards go to the channel itself.'),
  serpentThread: discordThread('Sea Serpent', UNSET_THREAD),
  sdThread: discordThread('Abyss Dungeon', UNSET_THREAD),
  egThread: discordThread('Elite Breach', UNSET_THREAD),
  ktThread: discordThread('Sky-Ketch', UNSET_THREAD),
  egDrain: switchDoc("Closes the Battlespire's road while a deploy drains it.", 'No new Elite Breach opens.', 'Elite Breaches open as usual.'),
  groundGate: switchDoc('Checks the ground a game build was made for.', 'A ground room refuses a build made for an older ground.', 'A build of any ground may join.'),
  grantMode: choiceDoc('The spawn grants law: whether a monster must stand on a grant the relay gave.', modePairs('grantMode', GRANT_MODES), 'The same as measure.'),
  grantRoll: switchDoc("Who picks an encounter's monster species.", "The spawn grant rolls the species from the encounter's seed.", 'The grant does not pick the species.'),
  grantStrip: switchDoc('What the relay does with a monster record no spawn grant stands for.', 'The relay drops the record.', 'The relay keeps the record.'),
  grantDoor: switchDoc('Checks that a game build uses spawn grants.', 'A monsters room refuses a build that does not use spawn grants.', 'Any build may join.'),
  cellSeed: choiceDoc(
    'The level the cell directory seeds its tree at.',
    [
      ['off', 'The tree stays at its first level, L0.'],
      ['1', 'The tree is seeded at level 1.'],
      ['2', 'The tree is seeded at level 2: 64-pixel cells.'],
      ['3', 'The tree is seeded at level 3.'],
      ['4', 'The tree is seeded at level 4.'],
    ],
    'The same as off.',
  ),
  leaseDoor: switchDoc('Checks that a game holds a lease from the hub.', 'A lease room refuses a game that hands on no lease from the hub.', 'No lease is asked for.'),
  lootDoor: switchDoc('Checks the loot a game build reads.', 'A loot room refuses a build that reads less loot than the relay.', 'Any build may join.'),
  sdCollapse: switchDoc(
    "What breaking an Abyss Dungeon's Hour does.",
    'The first party to break the Hour collapses the dungeon for everyone.',
    "Each party's win closes only its own Hour.",
  ),
  ownMode: {
    kind: 'text',
    words: "How the characters' homes save each value group. The account service keeps its own copy, OWN_MODE: change both.",
    values: 'page or measure for every group, or group:mode pairs such as gold:measure,skills:server. Groups: gold, items, skills, level, spells, standing.',
    options: optionsOf([
      ['page', "The page's values are saved."],
      ['measure', "The page's values are saved, and each difference from the server's copy is logged."],
      ['server', "The server's own values are saved. Skills only."],
    ]),
    unset: 'Every group is page.',
  },
  claims: choiceDoc(
    "How the characters' homes answer a claimed gain of gold or pieces.",
    [
      ['off', 'No claim rule runs. Every claim is paid.'],
      ['log', 'Every claim is paid, and what each rule would say is counted.'],
      ['on', 'A claim a rule refuses is held, not paid.'],
    ],
    'The same as off.',
  ),
  moves: choiceDoc(
    'The step watch: steps faster than a body can move, and jumps.',
    [
      ['off', 'No step is judged.'],
      ['log', 'A step past its speed and a jump are counted. Nobody is moved back.'],
      ['on', 'They are counted, and the body is put back where it stood.'],
    ],
    'The same as off.',
  ),
  eventKills: choiceDoc(
    "Who credits a world event's kills. The account service keeps its own copy, EVENT_KILLS: change both.",
    modePairs('eventKills', EVENT_KILL_MODES),
    'The same as page.',
  ),
  arenaPvp: choiceDoc(
    "The arena's bouts between players. The ladder and the exhibitions run either way.",
    [
      ['open', 'Matchmaking and private sessions are open.'],
      ['queue', "The hall's matchmaking is shut. Private sessions stay open."],
      ['closed', 'Matchmaking and private sessions are both shut.'],
    ],
    'The same as open.',
  ),
  stockLaw: {
    kind: 'text',
    words: 'What the homes hold back when the stock cannot prove a gain of coin or trade.',
    values: `none, all, or any of ${STOCK_LAW_WORDS.join(', ')} joined by commas.`,
    options: optionsOf([['none', 'Nothing is held back.'], ['all', 'Every word below holds.'], ...STOCK_LAW_WORDS.map((word) => /** @type {[string, string]} */ ([word, /** @type {Record<string, string>} */ (STOCK_WORD_WORDS)[word] ?? '']))]),
    unset: 'The same as none.',
  },
  bossBlows: choiceDoc('Who rolls the blows a big boss lands on a player.', modePairs('bossBlows', BOSS_BLOWS_MODES), 'The same as page.'),
});

/** The realm's lines the account service keeps (budget.js, progress.js, dungeonDays.js), each JSON its own law reads. */
export const REALM_SETTING_DOCS = Object.freeze({
  budget: {
    kind: 'json',
    words: 'The wealth budget: the gold an hour of play may add at each level band.',
    values: 'JSON {enforce, bands: [{upTo, rate, cap}]}: 1 to 12 bands, whole numbers, each upTo higher than the last.',
    options: optionsOf([
      ['enforce: true', "A gain past the budget holds the character's trade until play refills it."],
      ['enforce: false', 'Every gain is measured against the budget. Nothing is held.'],
      ['upTo', "The band's top level."],
      ['rate', 'The gold an hour of play may add.'],
      ['cap', 'The most gold the budget can hold.'],
    ]),
    unset: 'The first line, with enforce false.',
  },
  progress: {
    kind: 'json',
    words: "The progression claims' buckets: renown, raids, bounties and more.",
    values: 'JSON {enforce, streams: {name: {rate, cap}}} with every stream named, whole numbers.',
    options: optionsOf([
      ['enforce: true', 'A claim on an empty bucket is refused.'],
      ['enforce: false', 'Every claim is measured. Nothing is refused.'],
      ['rate', "What an hour of play adds to the stream's bucket."],
      ['cap', 'The most the bucket holds.'],
    ]),
    unset: 'The first line, with enforce false.',
  },
  dungeons: {
    kind: 'json',
    words: 'The odds the dungeons past the Bay are drawn by each day. A day keeps the odds it began with, so a change starts the next UTC day.',
    values: 'JSON {kinds, dungeonTypes, sizes, richness, eliteShare}: whole-number weights from 0 to 1000000, and a share from 0 to 1.',
    options: optionsOf([
      ['kinds', 'A weight for each lair kind: 4 labyrinth, 7 keep, 10 ruin, 12 graveyard.'],
      ['dungeonTypes', 'For each kind, a weight for each dungeon type the Bay has of that kind.'],
      ['sizes', 'A weight for small, medium, full and huge. A player reads full as Large. A huge one has six to eight main blocks.'],
      ['richness', 'A weight for poor, normal and rich: how much the treasure piles hold.'],
      ['eliteShare', 'The share of spawned dungeons that are Elite.'],
    ]),
    unset: "The Bay's own mix of dungeons, the online sizes with one dungeon in 25 huge, as many poor as rich, and one Elite spawn in four.",
  },
});

/**
 * A Jewelcrafting part's switch. @param {string} words what the part is @param {string} on what on does
 * @param {string} off what off does
 */
const partDoc = (words, on, off) =>
  choiceDoc(
    words,
    [
      ['on', on],
      ['dev', 'Only developers and Admins have it.'],
      ['off', off],
    ],
    'The same as on.',
  );

/** The switches of the Jewelcrafting release, by part (src/net/jewelParts.js). @type {Readonly<Record<string, any>>} */
export const JEWEL_PART_DOCS = Object.freeze({
  gemCrafting: partDoc('Gems in crafting, and the combining of gems.', 'Gear takes gems as it is made, and gems combine.', 'Gear can still be made but takes no gems, and gems do not combine.'),
  gemVeins: partDoc('Gem veins and Amber Trees. An open game follows a change within half an hour.', 'They stand in the world, and ore veins give no gems.', 'No new ones appear, and ore veins give gems again.'),
  enemyGems: {
    kind: 'text',
    words:
      'The gems enemies drop, as a share of the odds before the release. Dungeons follow a change within five minutes, and open games within half an hour.',
    values: `A whole number from 0 to ${ENEMY_GEM_SHARE_MAX}, in per cent.`,
    options: optionsOf([['0', 'Enemies drop no gems.'], ['33', 'Enemies drop a third as many.'], ['100', 'Enemies drop as many as before the release.']]),
    unset: `The same as ${JEWEL_PARTS.enemyGems}.`,
  },
  sockets: partDoc('Sockets and Socket Kits.', 'Gear can gain sockets, and kits can be made and used.', 'Nobody can try for a socket, or make or use a kit.'),
  unknownGems: partDoc('Unknown Gems and the refining of them.', 'They are found, and refined at the bench.', 'None are found, and none can be refined.'),
  imprintGems: partDoc('Imprint gems. Open games and the game server follow a change within ten minutes.', 'They can be made and set.', 'None can be made or set. Gear that has one keeps its power.'),
  chainArmour: partDoc('Chain and brigandine armour of every metal.', 'The new recipes are open.', 'The new recipes close.'),
  spellCost: partDoc('The spell cost that worn armour adds. Open games and dungeons follow a change within ten minutes.', 'Heavier armour makes spells cost more.', 'Armour adds no spell cost.'),
  newAffixes: partDoc('The new affixes on gear, such as Vigour and Magic Find. Open games and dungeons follow a change within ten minutes.', 'New gear can roll them.', 'New gear stops rolling them. Gear that has one keeps it.'),
  harderEnemies: partDoc('Bigger enemy packs with more health.', 'New packs are bigger, with more health.', 'New packs have the size and health of before the release.'),
  toolAffixes: partDoc('Affixes on gathering tools. Open games and dungeons follow a change within ten minutes.', 'Tools are made with gems, drop as loot, and roll affixes.', 'Tools are made and sold plain, and none drop. A tool that has affixes keeps them.'),
});

/** Each special gem's switch, by its part: the gem, its rarity and type, and what it gives. @type {Readonly<Record<string, any>>} */
export const SPECIAL_GEM_DOCS = Object.freeze(
  Object.fromEntries(
    SPECIAL_GEMS.map((gem) => [
      specialGemPart(gem.id),
      partDoc(
        `${gem.name}: ${gemPowerName(gem)}. ${gemRarityWord(gem.rarity)}, ${gem.type}.`,
        'Its effect works.',
        'It stays set and does nothing.',
      ),
    ]),
  ),
);

/** A status limit's two numbers, the same for every metric. */
export const LIMIT_OPTIONS = Object.freeze(
  optionsOf([
    ['amber', 'The tile turns amber at this number or above.'],
    ['red', 'The tile turns red at this number or above.'],
    ['empty', 'No limit at that colour.'],
  ]),
);
