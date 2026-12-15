// @ts-check
// The game server's settings the staff page shows and never changes: what each controls, what each value does and
// what the server does while it is unset, as its code reads them. The server reads each once at start.
import { choiceOf, textOf, secretOf } from './settingShapes.js';

/** The game server's read-only settings, in the order the page lists them. @type {readonly import('./settingShapes.js').ShownSetting[]} */
export const GAME_SERVER_SHOWN = Object.freeze([
  {
    name: 'ARENA2_PATH',
    servers: ['gs'],
    ...textOf("a folder on the box that holds the game's own files."),
    words: "The folder of Daggerfall's own game files. From them the game server builds its rooms, rolls magic items and reads the map and spells its judge needs.",
    unset: "No room is built from the game's files, so each reads its walls from a place file. No magic item is rolled, and the judge refuses every journey.",
  },
  {
    name: 'GS_ACCOUNT_URL',
    servers: ['gs'],
    ...textOf("the account service's full web address."),
    words: "The account service's address. The game server reads character records there and sends it the loot it grants. Its judge reads the chapter sheet there.",
    unset: "The game server uses the account service's default Cloudflare address.",
  },
  {
    name: 'GS_BUILD',
    servers: ['gs'],
    ...textOf('a commit hash of 7 to 40 characters, 0 to 9 and a to f. Any other value is the same as unset.'),
    words: 'The build of the game this game server plays. A page of another build is refused and told a new version is loading.',
    unset: 'A page of any build is seated.',
  },
  {
    name: 'GS_CHARACTERS',
    servers: ['gs'],
    ...choiceOf([
      ['off', 'No character is held in memory.'],
      ['load', 'Each realm character that joins is read from the store, held in memory and saved back about a minute after it changes. It needs GS_GRANT_KEY and a store address.'],
    ]),
    words: 'Whether the game server holds each realm character that joins in its own memory. Any other value stops the start.',
    unset: 'The same as off.',
  },
  {
    name: 'GS_ENFORCE',
    servers: ['gs'],
    ...choiceOf([
      ['1', "A flagged move, such as through a wall or too far ahead, puts the player's body back where the game server last believed it."],
      ['0', 'A flagged move is only logged.'],
    ]),
    words: "Whether the game server corrects a player's movement. It replays each move in a room with walls and flags one its own copy of the body could not make.",
    unset: 'The same as 0.',
  },
  {
    name: 'GS_FEED_DIR',
    servers: ['gs'],
    ...textOf('a folder on the box the game server may write to.'),
    words: "The folder where the game server keeps what outlives a restart: unsent grants and home events, and the held characters' journal. Under GS_MEMORY on, its rooms, carried items and shops' stock go there too.",
    unset: 'Nothing is kept on disk, so a restart can lose unsent grants and home events. GS_MEMORY on keeps nothing.',
  },
  {
    name: 'GS_GRANT_KEY',
    servers: ['gs'],
    ...secretOf(),
    words: "The game server's private signing key. It signs the loot it grants and what it sends the account service, the character store and the characters' homes. The account service and the relay hold its public half, GS_GRANT_PUBLIC_KEY.",
    unset: 'The game server signs nothing. The account service records no grant from it, the homes hear nothing, and the judge holds no chapter sheet. No character is held and no staff measure is sent.',
  },
  {
    name: 'GS_HOME_URL',
    servers: ['gs'],
    ...textOf('the full web address of the relay that holds the homes.'),
    words: "The address of the relay that holds the characters' homes. The game server reads a character's record there first, and tells its home the loot, kills, deaths and skill uses it sees.",
    unset: 'Records come from the account service alone. The homes hear nothing from the game server, and mentor mode finds no partner.',
  },
  {
    name: 'GS_HOST',
    servers: ['gs'],
    ...textOf('an address of this machine, such as 127.0.0.1.', [['127.0.0.1', 'Only programs on this machine reach the game server.']]),
    words: 'The one address the game server listens on. Its judge listens on 127.0.0.1 whatever this says.',
    unset: 'The game server listens on every address of the machine.',
  },
  {
    name: 'GS_JUDGE_PORT',
    servers: ['gs'],
    ...textOf('a port number, such as 8791.'),
    words: "The port the game server's judge listens on, on this machine alone. It is read only while GS_JUDGE_KEY is set. A value that is not a port stops the start.",
    unset: 'The judge uses port 8791.',
  },
  {
    name: 'GS_JUDGE_WORKERS',
    servers: ['gs'],
    ...textOf('a whole number from 1, such as 2.'),
    words: "How many threads the game server's judge runs acts on. Each reads the game's files. A value that is not a whole number from 1 stops the start.",
    unset: '2 threads.',
  },
  {
    name: 'GS_METRICS_URL',
    servers: ['gs'],
    ...textOf('a full web address.'),
    words: "The whole address the game server posts the staff's measure to, for the Metrics tab. It is read only while STAFF_METRICS is on.",
    unset: "The account service's address, GS_ACCOUNT_URL, with /v1/gs/metrics on its end.",
  },
  {
    name: 'GS_PLACE_FILES',
    servers: ['gs'],
    ...textOf('a folder on the box.'),
    words: "The folder of place files the game server reads a room's walls from when it cannot build the room from the game's files. A room with neither turns its players away.",
    unset: 'The game server reads the place files in its own game-server/places folder.',
  },
  {
    name: 'GS_PORT',
    servers: ['gs'],
    ...textOf('a port number, such as 8790.'),
    words: 'The port the game server listens on for players.',
    unset: 'The game server uses port 8790. So does 0 or a value that is not a number.',
  },
  {
    name: 'GS_SPAWN_KEY',
    servers: ['gs'],
    ...textOf("the relay's public key: 43 letters, digits, dashes and underscores."),
    words: "The public half of the relay's signing key. The game server checks the relay's spawn grants with it while GS_GRANTS is log or on.",
    unset: 'No grant can be checked, so GS_GRANTS log and on act as off. A value that is not such a key does the same.',
  },
  {
    name: 'GS_STORE_URL',
    servers: ['gs'],
    ...textOf("the full web address of the character database's door."),
    words: 'The address where the game server reads each held character and saves its changes. It is read only under GS_CHARACTERS load.',
    unset: 'The same as GS_ACCOUNT_URL. With both unset, no character is held.',
  },
  {
    name: 'GS_WORKERS',
    servers: ['gs'],
    ...textOf('a whole number from 0, such as 24.', [
      ['24', '24 room workers.'],
      ['0', 'No workers: every room runs on the main thread.'],
    ]),
    words: 'How many room workers the game server runs. Each is a thread of its own that holds some of the rooms. A value that is not a whole number stops the start.',
    unset: "Half the machine's threads, and at least 1.",
  },
  {
    name: 'GS_PASS_KEY',
    servers: ['gs', 'relay'],
    ...secretOf(),
    words: "The key the relay seals each player's pass to a game server room with, and the game server its asks to the relay. Both must hold the same key. One the game server cannot read stops its start.",
    unset: 'The game server takes the relay id a page names, and one sign-in token opens any number of seats. Without it, the relay seals no pass. Mentor mode finds no partner.',
  },
  {
    name: 'GS_JUDGE_KEY',
    servers: ['gs', 'relay', 'accounts'],
    ...secretOf(),
    words: "The key the relay and the account service show the game server's judge. The judge runs the realm acts and reads a harvest's ground. One key for all three: one the judge cannot take stops its start.",
    unset: "The game server runs no judge. A relay without the key refuses every realm act. An account service without it checks a harvest's ground against the players' reports only.",
  },
]);
