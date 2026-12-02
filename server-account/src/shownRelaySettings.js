// @ts-check
// The relay's settings read at start that the staff page shows and never changes: the Worker's vars and secrets, and
// the box's relay.conf. Each says what it controls, what each value does and what the relay does while it is unset,
// so staff can read a value without reading the code. A secret's row says only whether it is set.
import { choiceOf, textOf, secretOf } from './settingShapes.js';

/** The relay's read-only settings, in the order the page lists them. @type {readonly import('./settingShapes.js').ShownSetting[]} */
export const RELAY_SHOWN = Object.freeze([
  {
    name: 'CELL_SPLIT_AT',
    servers: ['relay'],
    ...textOf('a whole number from 1, such as 150. It must be above CELL_MERGE_AT, or all four cell numbers take their defaults.', [
      ['150', 'A node splits once it holds more than 150 players for the whole wait.'],
    ]),
    words: "How many players a node of the open world's cell tree must stay over, for CELL_SPLIT_DWELL_MS, before it splits in four. Its players reconnect at each move. The tree moves only while cellSeed names a level.",
    unset: 'The same as 150, as is a value that is not a whole number of up to nine digits.',
  },
  {
    name: 'CELL_SPLIT_DWELL_MS',
    servers: ['relay'],
    ...textOf('a whole number of milliseconds from 0, such as 60000.', [
      ['60000', 'One minute.'],
      ['0', 'A node splits at the first count over the line.'],
    ]),
    words: 'How long, in milliseconds, a node must stay over CELL_SPLIT_AT before it splits.',
    unset: 'The same as 60000, one minute, as is a value that is not a whole number of up to nine digits.',
  },
  {
    name: 'CELL_MERGE_AT',
    servers: ['relay'],
    ...textOf('a whole number from 0, such as 40. It must be under CELL_SPLIT_AT, or all four cell numbers take their defaults.', [
      ['40', 'Four nodes merge once they hold fewer than 40 players together for the whole wait.'],
      ['0', 'Nodes never merge back.'],
    ]),
    words: 'Four sibling nodes merge back into one when they hold fewer than this many players together for CELL_MERGE_DWELL_MS. The gap below the split line keeps a split from merging straight back.',
    unset: 'The same as 40, as is a value that is not a whole number of up to nine digits.',
  },
  {
    name: 'CELL_MERGE_DWELL_MS',
    servers: ['relay'],
    ...textOf('a whole number of milliseconds from 0, such as 600000.', [['600000', 'Ten minutes.']]),
    words: 'How long, in milliseconds, four sibling nodes must stay under CELL_MERGE_AT together before they merge.',
    unset: 'The same as 600000, ten minutes, as is a value that is not a whole number of up to nine digits.',
  },
  {
    name: 'EG_VOID_BEFORE',
    servers: ['relay'],
    ...textOf('a whole number of milliseconds since 1970.'),
    words: 'A moment, in milliseconds since 1970, that a forced relay deploy sets. An Elite Breach that opened before it and has not ended is voided when its room wakes, and its stakes come back.',
    unset: 'No Elite Breach is voided, as with 0 or a value that is not a whole number.',
  },
  {
    name: 'GAME_SERVER_FOES',
    servers: ['relay'],
    ...textOf('a ws or wss address with a host and nothing after it, such as wss://gs.example.com.'),
    words: "The game server's public address, which the relay gives each page to join. Set, the game server runs the monsters of each dungeon it lays out. The beta's deploy sets it exactly when GS_FOES is 1.",
    unset: "The players' pages run every dungeon's monsters, and the relay names no game server. A value that is not a ws or wss address counts as unset.",
  },
  {
    name: 'GATE_DISCORD_WEBHOOK',
    servers: ['relay'],
    ...secretOf(),
    words: "The Discord webhook the relay's heralds post event cards through: Dagon's Breach, the Sea Serpent, the Abyss Dungeon, the Battlespire and the Sky-Ketch. Only the relay holds it.",
    unset: 'Nothing is posted to Discord. A set value that is not a Discord webhook posts nothing too, and the log says so.',
  },
  {
    name: 'GATE_SIGNING_KEY',
    servers: ['relay'],
    ...secretOf(),
    words: 'The key the relay signs with: every kill and event receipt, each chat line, and every feed to the account service. The account service and the game server hold its public half, which must match.',
    unset: 'Receipts go out unsigned, so the account service honours none. No feed is posted, no dragon comes down, and no hidden staff member enters a private home.',
  },
  {
    name: 'GRANT_FEED_URL',
    servers: ['relay'],
    ...textOf("an https address ending in the account service's /v1/mod/grant-feed."),
    words: 'Where each open-world cell posts its spawn grant asks, for the account service to keep. Each post says, by account, the asks and what the limits would have refused.',
    unset: "Nothing is posted, and each cell's count is dropped. A value that does not start with https:// counts as unset.",
  },
  {
    name: 'GS_JUDGE_URL',
    servers: ['relay'],
    ...textOf('an http or https address with no path, such as https://judge.example.com.'),
    words: "The game server judge's address, read only while RELAY_JUDGE links no judge. The character homes ask it to run each act. Under bossBlows log or server, big boss fights ask it too.",
    unset: 'With RELAY_JUDGE unset too, the homes refuse every act, and a relay process with homes on does not start.',
  },
  {
    name: 'HIDDEN_SEEN_URL',
    servers: ['relay'],
    ...textOf("an https address ending in the account service's /v1/mod/hidden-seen."),
    words: "Where the relay tells the account service's staff audit log that a hidden staff member entered a player's private home.",
    unset: 'No hidden staff member may enter a private home, since the entry could not be logged. The same holds without GATE_SIGNING_KEY, or with a value not starting https://.',
  },
  {
    name: 'HUB_POLL',
    servers: ['relay'],
    ...choiceOf([['driven', 'No shard asks on its own, so its players hear nothing from the hub until a test asks for them.']]),
    words: "A switch for the relay's tests alone: whether each hub shard asks the hub for its players' messages by itself.",
    unset: 'Each shard asks the hub by itself while it holds a player. Any value but driven does the same.',
  },
  {
    name: 'IDENTITY_MAX_TTL_S',
    servers: ['relay'],
    ...textOf('a whole number of seconds from 1, such as 300. More than 300 counts as 300.', [
      ['300', 'Five minutes, the most the relay takes.'],
    ]),
    words: 'The longest life, in seconds, a sign-in token may have for the relay to take it. The account service makes tokens that live 300 seconds, so a lower value refuses every token.',
    unset: 'The same as 300, as is 0 or a value that is not a whole number.',
  },
  {
    name: 'MOD_FEED_URL',
    servers: ['relay'],
    ...textOf("an https address ending in the account service's /v1/mod/feed."),
    words: "Where the relay posts public chat for the account service's chat reviewer. Only World, Region, language, Trade and LFG lines go. The service drops them unread while the reviewer is off.",
    unset: 'No line is kept or posted. A value that does not start with https:// counts as unset.',
  },
  {
    name: 'RAID_TOWNS_SHA256',
    servers: ['relay'],
    ...textOf('64 hex digits: the SHA-256 that tools/raidTowns.mjs prints from the game files.'),
    words: "The SHA-256 of the towns table raids are drawn from. Set, the hub keeps the first table a player's game sends that matches it. Each raid's town and place are then checked too.",
    unset: "No table is kept: a raid is checked against the day's draws alone, its start, party and target. A value that is not 64 hex digits counts as unset.",
  },
  {
    name: 'REACTION_FEED_URL',
    servers: ['relay'],
    ...textOf("an https address ending in the account service's /v1/mod/reaction-feed."),
    words: "Where the relay posts the staff page's bot check: how fast each player reacts to a natural encounter's monsters. Nothing a player receives changes for it.",
    unset: 'Nothing is timed and nothing is posted. A value that does not start with https:// counts as unset.',
  },
  {
    name: 'STAFF_NET_FEED_URL',
    servers: ['relay'],
    ...textOf("an https address ending in the account service's /v1/staff/net-feed."),
    words: 'Where the relay posts its network and monster counts for the staff page. It reports only the players over a network or monster limit.',
    unset: 'Nothing is counted and nothing is posted. A value that does not start with https:// counts as unset.',
  },
  {
    name: 'VAULT_URL',
    servers: ['relay'],
    ...textOf('an http or https address with no path, such as https://accounts.example.com.'),
    words: "The address the character homes reach the account service's vault at. Only a relay with no direct link to the account service reads it, such as a local test run.",
    unset: 'A relay with that link reaches the vault through it. One without it finds the vault offline.',
  },
  {
    name: 'RELAY_PROCS',
    servers: ['relay'],
    ...textOf('a whole number from 1, such as 8.', [
      ['1', 'One process holds every room.'],
      ['8', 'Eight processes, each holding about an eighth of the rooms.'],
    ]),
    words: 'How many relay processes share the rooms. Each room belongs to one process by its id. A count the stored rooms are not laid out for stops every process from starting. More than one needs RELAY_PEER_KEY.',
    unset: 'The same as 1.',
  },
  {
    name: 'RELAY_ACCOUNTS',
    servers: ['relay'],
    ...textOf('a host and port, such as 127.0.0.1:8787. A value that is not one stops the process from starting.'),
    words: "Where each relay process on the box reaches the account service. The character homes' vault and every feed the relay posts go through it.",
    unset: 'The same as 127.0.0.1:8787, the account service on the same box.',
  },
  {
    name: 'RELAY_JUDGE',
    servers: ['relay'],
    ...textOf('a host and port, such as 127.0.0.1:8791. A value that is not one stops the process from starting.'),
    words: "Where each relay process on the box reaches the game server's judge. The character homes ask it to run each act. Under bossBlows log or server, big boss fights ask it too.",
    unset: 'No judge is linked, so the relay asks the one at GS_JUDGE_URL. With neither, the homes refuse every act, and a relay process with homes on does not start.',
  },
  {
    name: 'RELAY_PEER_KEY',
    servers: ['relay'],
    ...secretOf(),
    words: "The key the relay's processes prove themselves to each other with. Every process on the box reads the same one, and nothing else holds it.",
    unset: 'With more than one relay process, none starts. One process alone needs no key.',
  },
  {
    name: 'VAULT_KEY',
    servers: ['relay', 'accounts'],
    ...secretOf(),
    words: "The key the relay's character homes reach the account service's vault with. It also signs crafting station vouchers and guards the restart warning door. The account service must hold the same key.",
    unset: "Character homes stay off whatever CHAR_HOME says, and no restart warning reaches players. The account service's vault answers no home, and each page pays its own station fees.",
  },
]);
