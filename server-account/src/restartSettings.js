// @ts-check
// The settings the servers read only at start, and the law the staff page changes them by on a one-box realm. Each
// names the env files on the box that hold it, the units that read it, what it controls and what each value does.
// The account service checks a value here before it asks the box's settings door (infra/realm/settingsDoor.mjs),
// and the door checks it here again before it writes a file. A box without the door, or a setting locked here,
// shows its value read only.

import { ownModeRefusal } from '../../src/net/realm/ownedFields.js';
import { regionsSharded } from '../../src/net/hubShards.js';
import { optionsOf, onOff, choiceOf } from './settingShapes.js';

/** The header the account service hands the door its key in, and the account.env name the key is kept under. */
export const SETTINGS_DOOR_HEADER = 'x-dfo-settings-door';
export const SETTINGS_DOOR_KEY_VAR = 'SETTINGS_DOOR_KEY';
/** How long the account service waits for the door's answer. */
export const SETTINGS_DOOR_MS = 5_000;

/** Each server a setting's save restarts: its systemd unit's name after the realm's prefix (`dfo-beta`, `dfo-live`),
 *  and its name on the page. */
export const RESTART_UNITS = Object.freeze({ gs: 'gs.service', relay: 'relay.target', accounts: 'accounts.service' });
export const SERVER_NAMES = Object.freeze({ gs: 'game server', relay: 'relay', accounts: 'account service' });
/** What a restart of each server does to the players online. */
const RESTART_COST = Object.freeze({
  relay: 'Every player online is dropped and reconnects.',
  gs: "Every dungeon the game server runs starts again, and its players reconnect.",
  accounts: 'Sign-in and saving stop for up to a minute, and this page reloads.',
});

/**
 * @typedef {{ name: string, where: string, files: string[], units: Array<keyof typeof RESTART_UNITS>, kind: 'choice'|'text',
 *   choices?: string[], check?: (value: string) => boolean, words: string, values: string,
 *   options: Array<{ value: string, words: string }>, unset: string, locked?: string }} RestartSetting
 */

/** Whether a REGION_SHARDS value is `all` or distinct region numbers the hub splits (hubShards.js regionsSharded). @param {string} value */
const regionListOk = (value) => {
  if (value === 'all') return true;
  const parts = value.split(',');
  return parts.every((part) => /^\d{1,2}$/.test(part)) && new Set(parts).size === parts.length && regionsSharded(value).size === parts.length;
};
/** A check for a whole number of at most `digits` digits and no less than `least`. @param {number} least @param {number} digits */
const wholeNumberFrom = (least, digits) => (/** @type {string} */ value) => new RegExp(`^\\d{1,${digits}}$`).test(value) && Number(value) >= least;
/**
 * Whether a GS_AHEAD_M value is metres the game server starts with: 0.5 to 3 (game-server/src/shadow.js aheadFromEnv).
 * A plain decimal of two places at most, so a form such as 1e0 or 0x1, which Number also reads, is refused.
 * @param {string} value
 */
const aheadMetresOk = (value) => /^\d(\.\d{1,2})?$/.test(value) && Number(value) >= 0.5 && Number(value) <= 3;
/**
 * A feature the account service opens by a switch: off, dev or on. At dev only the developers have it, and a Discord
 * Admin counts as one (titles.js isDeveloper).
 * @param {string} on what on gives @param {string} off what off shuts
 */
const featureSwitch = (on, off) => choiceOf([
  ['off', off],
  ['dev', 'Only developers and Admins have it.'],
  ['on', on],
]);
/** The unset words of a setting the account service's own config sets, which stands while the box's file holds none. @param {string} fallback */
const deployConfigOr = (fallback) => `What the deploy's config says, else ${fallback}`;
/** The account service's own settings, each in its file alone and read by it alone. */
const ACCOUNT_ONLY = Object.freeze({ where: 'account service', files: ['account.env'], units: /** @type {Array<keyof typeof RESTART_UNITS>} */ (['accounts']) });
/** The game server's own settings. */
const GAME_SERVER_ONLY = Object.freeze({ where: 'game server', files: ['gs.env'], units: /** @type {Array<keyof typeof RESTART_UNITS>} */ (['gs']) });

/** Every setting read at start alone, in the order the page lists them. @type {readonly RestartSetting[]} */
export const RESTART_SETTINGS = Object.freeze([
  {
    name: 'DISCORD_LOGIN',
    ...ACCOUNT_ONLY,
    ...choiceOf([
      ['only', 'Discord is the one way in, for a member with a beta role. Guest and password sign-in are refused.'],
      ['on', "Discord sign-in sits beside guest and password sign-in, for any Discord account. The server's roles give staff powers and The Prototype, and let nobody in. Live is on."],
    ]),
    words: 'How players sign in.',
    unset: 'Discord sign-in is off, and guest and password sign-in are open.',
    locked: "Each realm's deploy sets its way in, so only a redeploy changes this.",
  },
  {
    name: 'OWN_MODE',
    ...ACCOUNT_ONLY,
    kind: 'text',
    check: (value) => ownModeRefusal(value) === null,
    words: "The account service's copy of how the homes save each value group. It must agree with the relay's ownMode: change both.",
    values: 'page or measure for every group, or group:mode pairs such as gold:measure,skills:server.',
    options: optionsOf([
      ['page', "The page's values are saved."],
      ['measure', "The page's values are saved, and each difference from the server's copy is logged."],
      ['server', "The server's own values are saved. Skills only."],
    ]),
    unset: 'Every group is page.',
  },
  {
    name: 'EVENT_KILLS',
    ...ACCOUNT_ONLY,
    ...choiceOf([
      ['page', "The page's word is credited."],
      ['log', "The page's word is credited, and where the game server's kills differ is logged."],
      ['server', "A Maul is paid only on the relay's proof. With the relay's eventKills not server, every Maul claim is refused."],
    ]),
    words: "The account service's copy of who credits a world event's kills. It must agree with the relay's eventKills: change both.",
    unset: 'The same as page.',
  },
  {
    name: 'HOME_DOOR',
    ...ACCOUNT_ONLY,
    ...choiceOf([
      ['refuse', 'Such a save or put-in is refused.'],
      ['measure', 'Such a save or put-in is logged and let through.'],
    ]),
    words: "What the vault does with a save that goes around a character's home: a tab joining a character, a second tab's save, or a device copy that changes values. Also goods put into the Stores that the home did not sign for.",
    unset: 'The same as refuse.',
  },
  {
    name: 'LOST_SPOILS',
    ...ACCOUNT_ONLY,
    ...choiceOf([
      ['page', "The player's page sends them."],
      ['home', "The character's home sends the proved pieces, and the page's own send is refused. With the relay's claims off, nobody sends them."],
    ]),
    words: "Who sends a boss's lost spoils to the players who earned them.",
    unset: 'The same as page.',
  },
  {
    name: 'STAFF_METRICS',
    where: 'account service, relay and game server',
    files: ['account.env', 'relay.env', 'gs.env'],
    units: ['gs', 'relay', 'accounts'],
    ...onOff('The relay and the game server count the measure, and the account service keeps it.', 'Nothing is counted, and the Metrics tab is empty.'),
    words: "Whether the servers count the staff's measure for the Metrics tab.",
    unset: 'The same as off.',
  },
  {
    name: 'MOD_AI',
    ...ACCOUNT_ONLY,
    ...choiceOf([
      ['off', 'It reads nothing.'],
      ['shadow', 'Its verdicts show beside each case, and nothing is acted on.'],
      ['on', 'It also mutes for half an hour on its most severe, most confident verdicts.'],
    ]),
    words: "The chat reviewer, which reads public chat for moderation. Without an API key in the box's file it reads nothing.",
    unset: deployConfigOr('off.'),
  },
  {
    name: 'MOD_AI_DAILY_MAX',
    ...ACCOUNT_ONLY,
    kind: 'text',
    check: wholeNumberFrom(0, 6),
    words: 'How many calls the chat reviewer may make a UTC day. Public chat stops at three quarters of them, so reports always have the rest.',
    values: 'a whole number from 0, such as 1500.',
    options: optionsOf([
      ['1500', 'Up to 1,500 calls a day.'],
      ['0', 'No calls, so the reviewer reads nothing.'],
    ]),
    unset: deployConfigOr('1,500 a day.'),
  },
  {
    name: 'CLAUDE_STAFF',
    ...ACCOUNT_ONLY,
    ...onOff("It reads the feeds and writes its suggestions. Without an API key in the box's file it reads nothing.", 'It reads nothing and calls nothing.'),
    words: 'Claude as a staff member: it reads the stored feeds and suggests acts for staff to accept or dismiss. It never acts itself.',
    unset: deployConfigOr('off.'),
  },
  {
    name: 'CLAUDE_STAFF_DAILY_MAX',
    ...ACCOUNT_ONLY,
    kind: 'text',
    check: wholeNumberFrom(0, 6),
    words: 'How many calls Claude as staff may make a UTC day.',
    values: 'a whole number from 0, such as 200.',
    options: optionsOf([
      ['200', 'Up to 200 calls a day.'],
      ['0', 'No calls, so it suggests nothing.'],
    ]),
    unset: deployConfigOr('200 a day.'),
  },
  {
    name: 'CLAUDE_STAFF_QUIET_MIN',
    ...ACCOUNT_ONLY,
    kind: 'text',
    check: wholeNumberFrom(0, 6),
    words: 'Below this many players online, Claude as staff reads the feeds every two hours instead of every fifteen minutes.',
    values: 'a whole number from 0, such as 50.',
    options: optionsOf([
      ['50', 'Under 50 players online, it reads every two hours.'],
      ['0', 'It always reads every fifteen minutes.'],
    ]),
    unset: deployConfigOr('50.'),
  },
  {
    name: 'ADMIT_RATE',
    ...ACCOUNT_ONLY,
    kind: 'text',
    check: wholeNumberFrom(1, 7),
    words: 'How many players a second the sign-in line lets in. The rest wait their turn, so a wave of sign-ins after a restart does not overload the database.',
    values: 'a whole number from 1, such as 5.',
    options: optionsOf([
      ['5', '5 a second.'],
      ['20', '20 a second: shorter waits, and more load on the database.'],
    ]),
    unset: '5 a second.',
  },
  {
    name: 'ADMIT_BURST',
    ...ACCOUNT_ONLY,
    kind: 'text',
    check: wholeNumberFrom(1, 7),
    words: 'How many players the sign-in line lets in at once while nobody waits, before its pace a second takes over.',
    values: 'a whole number from 1, such as 25.',
    options: optionsOf([
      ['25', '25 at once.'],
      ['100', '100 at once: a short rush passes with no wait, and the database takes it all.'],
    ]),
    unset: '25 at once.',
  },
  {
    name: 'REALM_CUSTOMS',
    ...ACCOUNT_ONLY,
    ...choiceOf([
      ['open', 'An offline character may come into the realm.'],
      ['closed', 'No offline character comes in. Characters already in stay.'],
    ]),
    words: 'Whether customs lets an offline character into the realm.',
    unset: 'The same as closed.',
  },
  {
    name: 'CENSUS_BACKFILL',
    ...ACCOUNT_ONLY,
    ...onOff('Each character with no tally yet is counted from its stored record, once, between 07:00 and 11:00 UTC.', 'A character is counted only when it saves online.'),
    words: 'Whether the item and gold census also counts the characters that have not saved online since it began.',
    unset: 'The same as off.',
  },
  {
    name: 'MARKS_OPEN',
    ...ACCOUNT_ONLY,
    ...featureSwitch('Everyone may earn and spend Marks.', 'Nobody earns or spends Marks.'),
    words: "Marks, the realm's currency.",
    unset: deployConfigOr('off.'),
  },
  {
    name: 'BOARD_OPEN',
    ...ACCOUNT_ONLY,
    ...featureSwitch('Everyone reads and pins on the Notice Board.', "Everyone has Daggerfall's own rumour board."),
    words: 'The Notice Board. Its Work and Market tabs also need PROFESSIONS_OPEN and MARKS_OPEN.',
    unset: deployConfigOr('off.'),
  },
  {
    name: 'PROFESSIONS_OPEN',
    ...ACCOUNT_ONLY,
    ...featureSwitch('Everyone has the professions, and new writs are posted each day.', 'Nobody has the professions.'),
    words: 'The professions: gathering, storing and filling Court writs. New writs are posted each day only under on.',
    unset: deployConfigOr('off.'),
  },
  {
    name: 'GATHER_SPAWNS',
    ...ACCOUNT_ONLY,
    ...choiceOf([
      ['off', "A harvest of a node of the day's is taken."],
      ['measure', "A harvest of a node of the day's is taken, and the service logs each one."],
      ['on', "A harvest of a node of the day's is refused, so a character with no home gathers nothing on the land."],
    ]),
    words: "What the service does with a gathering node of the day's, which no character's home rolled.",
    unset: deployConfigOr('off.'),
  },
  {
    name: 'CHAPTERS_OPEN',
    ...ACCOUNT_ONLY,
    ...featureSwitch("The service keeps everyone's guild standing.", "Guild standing stays the save's. Nothing settles and no hall writ is posted."),
    words: "The Chapters: a guild's standing kept by the service, the halls' writs and the weekly Turning.",
    unset: deployConfigOr('off.'),
  },
  {
    name: 'FIRMAMENT_OPEN',
    ...ACCOUNT_ONLY,
    ...featureSwitch('Everyone plans and pays for their tree.', 'Nobody has the Firmament.'),
    words: 'The Firmament, the passive tree for everything a character does online.',
    unset: deployConfigOr('off.'),
  },
  {
    name: 'QUESTLINES_OPEN',
    ...ACCOUNT_ONLY,
    ...featureSwitch("Everyone's claims are paid.", 'Every claim is refused. The lines still move in the game.'),
    words: "Whether the service pays a questline's rewards: its title, held for good, and the Covens' Hoard's Weir Key.",
    unset: deployConfigOr('off.'),
  },
  {
    name: 'FESTIVAL_OPEN',
    ...ACCOUNT_ONLY,
    ...featureSwitch('Open to everyone in its days.', 'Nothing is found, sold or set out. Every count is kept.'),
    words: "The Witches' Festival: its finds, the Wyrd Sisters' sales and the Hearth Offerings. Outside its own days it is shut whatever this says.",
    unset: deployConfigOr('off.'),
  },
  {
    name: 'PASS_OPEN',
    ...ACCOUNT_ONLY,
    ...featureSwitch('Everyone has the Battle Pass.', 'Nobody has the Battle Pass.'),
    words: 'The Battle Pass: its finds, its tracks and the items bought on it.',
    unset: deployConfigOr('off.'),
  },
  {
    name: 'AURUM_OPEN',
    ...ACCOUNT_ONLY,
    ...featureSwitch('Everyone may buy the daily wares for Aurum.', 'Nothing is bought for Aurum. What is held is kept.'),
    words: 'Aurum and its daily wares. Aurum is never sold for money.',
    unset: deployConfigOr('off.'),
  },
  {
    name: 'TOWNS_OPEN',
    ...ACCOUNT_ONLY,
    ...onOff('Towns count what their players do.', "The towns' doors are shut and nothing is counted. Sales and raids still go through."),
    words: "The towns' economy: a town's footsteps, trade and raids counted toward its players' share, and the regions' daily clock.",
    unset: 'The same as on.',
  },
  {
    name: 'CHAR_HOME',
    where: 'relay',
    files: ['relay.env'],
    units: ['relay'],
    ...onOff(
      "Each character's home opens on the relay. It needs the vault key and the game server's judge.",
      "Homes are off. LOST_SPOILS home and OWN_MODE's server groups stop working.",
    ),
    words: 'Whether each realm character lives in its own home on the relay, which saves it to the vault.',
    unset: 'The same as off.',
  },
  {
    name: 'HANDOVER',
    where: 'relay and account service',
    files: ['relay.env', 'account.env'],
    units: ['relay', 'accounts'],
    ...choiceOf([
      ['off', 'Nothing is checked.'],
      ['log', 'Such a move is counted, not refused.'],
      ['on', 'Such a move is refused.'],
    ]),
    words: 'Whether value a home took in unproved may be handed on: in a trade, a listing, a deposit, a payment or a pile.',
    unset: 'The same as off.',
  },
  {
    name: 'UNPROVED',
    where: 'relay',
    files: ['relay.env'],
    units: ['relay'],
    ...choiceOf([
      ['refuse', 'It is refused.'],
      ['keep', 'It is taken in, marked unproved, and the log says why. Gear, gold and anything past the game\'s bounds are still refused.'],
    ]),
    words: "What a character's home does with a piece, a count or a change its rules would refuse. It acts only while the relay's claims are on.",
    unset: 'The same as refuse.',
  },
  {
    name: 'REGION_SHARDS',
    where: 'relay',
    files: ['relay.env'],
    units: ['relay'],
    kind: 'text',
    check: regionListOk,
    words: "Which Bay regions' chat channels the hub splits into four shards, so a crowd at one gate is spread out.",
    values: 'all, or Bay region numbers joined by commas, such as 0,23.',
    options: optionsOf([
      ['all', 'Every Bay region is split.'],
      ['0,23', 'Only the regions named are split.'],
    ]),
    unset: "The deploy's config: no region is split.",
  },
  {
    name: 'GS_FOES',
    ...GAME_SERVER_ONLY,
    ...choiceOf([
      ['1', "The game server runs each dungeon's monsters."],
      ['0', "The players' pages run them."],
    ]),
    words: "Whether the game server runs each dungeon's monsters.",
    unset: "The deploy's word: 1 unless it named another.",
    locked: "The relay's config follows this at a deploy, so only a redeploy changes it.",
  },
  {
    name: 'GS_REACH',
    where: 'relay and game server',
    files: ['relay.env', 'gs.env'],
    units: ['gs', 'relay'],
    ...choiceOf([
      ['bay', "The Bay's public dungeons only."],
      ['dungeons', 'Private instances and whole public rooms too.'],
      ['indoors', 'Buildings too.'],
      ['all', "The open world's cells too."],
    ]),
    words: "How far the game server's rooms reach past the Bay's public dungeons. The relay and the game server read the one word.",
    unset: 'The same as bay.',
  },
  {
    name: 'GS_VITALS',
    ...GAME_SERVER_ONLY,
    ...choiceOf([
      ['measure', 'Health is counted and logged. Nothing is cut.'],
      ['enforce', 'A rise it cannot account for is cut, and a death is called at 0.'],
      ['all', 'As enforce, and magicka and fatigue are cut too.'],
    ]),
    words: "How the game server's dungeons count a player's health. It acts only where the game server runs the monsters.",
    unset: "The deploy's word: enforce unless it named another.",
  },
  {
    name: 'GS_FOE_SPELLS',
    ...GAME_SERVER_ONLY,
    ...choiceOf([
      ['page', "The player's page lands it."],
      ['server', 'The game server lands it on its own copy of the player.'],
    ]),
    words: "Who lands a foe's spell on a player in a dungeon the game server runs.",
    unset: 'The same as page.',
  },
  {
    name: 'GS_HELD_SWINGS',
    ...GAME_SERVER_ONLY,
    ...choiceOf([
      ['page', "A held foe swings when the player's page says."],
      ['log', 'As page, and the game server counts the blows it would swing.'],
      ['server', 'The game server swings a foe in reach that its page has kept from fighting too long.'],
    ]),
    words: "Who makes a held foe swing at a player. A held foe stands in open country or a town: the page moves it, and the game server keeps its health and loot.",
    unset: 'The same as page.',
  },
  {
    name: 'GS_RISE',
    ...GAME_SERVER_ONLY,
    ...choiceOf([
      ['log', 'The player rises, and the log says so.'],
      ['refuse', 'The player stays dead.'],
    ]),
    words: 'What a dead player rising in place meets when the game server heard no reason for it, such as a Resurrect. It acts only under GS_VITALS enforce or all.',
    unset: 'The same as log.',
  },
  {
    name: 'GS_GRANTS',
    ...GAME_SERVER_ONLY,
    ...choiceOf([
      ['off', 'No grant is asked for.'],
      ['log', 'Nothing is refused, and the log says what on would refuse.'],
      ['on', 'A marked foe the grant does not stand is refused.'],
    ]),
    words: "Whether a foe a page asks the game server to stand as an elite, a champion, a leader or a mini boss needs the relay's spawn grant. Its marks decide its loot.",
    unset: 'The same as off.',
  },
  {
    name: 'GS_DECLARED',
    ...GAME_SERVER_ONLY,
    ...choiceOf([
      ['log', 'It stands, and the log names each one.'],
      ['refuse', "It stands only where the game server backs it. A fall and a quest's own kill still stand."],
    ]),
    words: "What a damage number the player's page names on a held foe meets.",
    unset: 'The same as log.',
  },
  {
    name: 'GS_STAND_FAR',
    ...GAME_SERVER_ONLY,
    ...choiceOf([
      ['refuse', "It is not stood, and stays the page's own."],
      ['log', "It is stood, so its fight and its loot are the game server's, and the log says how far off it was."],
    ]),
    words: 'What a foe a page asks the game server to stand more than 250 metres from the player meets.',
    unset: 'The same as refuse.',
  },
  {
    name: 'GS_PLACES',
    ...GAME_SERVER_ONLY,
    ...choiceOf([
      ['log', 'It stands by spending a few banked jumps, and the log says so.'],
      ['on', 'It is flagged as a warp, and the body is put back while GS_ENFORCE is 1.'],
    ]),
    words: "What a body placed with no cause the game server knows meets. A cause is a door, a teleporter, a Recall, a respawn or a staff member's word.",
    unset: 'The same as log.',
  },
  {
    name: 'GS_CELL_PACE',
    ...GAME_SERVER_ONLY,
    ...choiceOf([
      ['journey', "Up to the character's fastest carrier at a journey's top pace, whether a journey runs or not."],
      ['log', 'As journey, and the log says what own would hold.'],
      ['own', "The character's own pace on what carries it, and a journey's pace only while one runs."],
    ]),
    words: "How fast a player's body may move in an outdoor cell the game server runs.",
    unset: 'The same as journey.',
  },
  {
    name: 'GS_MEMORY',
    ...GAME_SERVER_ONLY,
    ...onOff('They are kept on disk, so a restart or a crash forgets none.', 'They are kept in memory alone, so a restart forgets them.'),
    words: "Whether the game server keeps its dungeons' dead and loot, its characters' carried items and its shops' stock on disk.",
    unset: 'The same as off.',
  },
  {
    name: 'GS_EVENT_ASKS',
    ...GAME_SERVER_ONLY,
    ...choiceOf([
      ['page', "Any event's tag is taken."],
      ['log', 'Any tag is taken, and the log names one the event never rolled.'],
      ['server', 'A tag is taken only for the place, time, wave and kind the event rolled.'],
    ]),
    words: "What a page's ask for a world event's foe meets: a fallen star's, a rite's or a Brass Colossus's. That foe's kill counts for the event.",
    unset: 'The same as page.',
  },
  {
    name: 'GS_VIT_BANK',
    ...GAME_SERVER_ONLY,
    ...onOff("A quarter of each count's most is kept as credit, which pays any rise and refills at a steady rate.", 'No credit: only a cause the game server knows raises a count, and a heal stops at full.'),
    words: "Whether the game server's count of a player's health, magicka and fatigue keeps a credit for rises it cannot explain.",
    unset: 'The same as on.',
  },
  {
    name: 'GS_AHEAD_M',
    ...GAME_SERVER_ONLY,
    kind: 'text',
    check: aheadMetresOk,
    words: "How far a player's body may run ahead of the game server's replay before it is flagged, in metres a second. A page and the server part on stairs and ledges.",
    values: 'a number of metres from 0.5 to 3, such as 1.5.',
    options: optionsOf([
      ['0.5', 'The strictest: a body put back on stairs is a player pulled back mid-step.'],
      ['3', 'The loosest the game server takes.'],
    ]),
    unset: 'The same as 0.5.',
  },
]);

/**
 * Why `value` is no value of setting `name`, or null when it is one. Null hands the setting back to the deploy's word:
 * its lines are taken out of the box's files.
 * @param {unknown} name @param {unknown} value
 */
export function restartValueRefusal(name, value) {
  const setting = RESTART_SETTINGS.find((each) => each.name === name);
  if (!setting) return 'No such setting.';
  if (setting.locked) return setting.locked;
  if (value === null) return null;
  const refused = `${setting.name} is ${setting.kind === 'choice' ? 'one of ' : ''}${setting.values}`;
  if (typeof value !== 'string' || !value || value.length > 96 || /[^A-Za-z0-9:,_.-]/.test(value)) return refused;
  if (setting.choices) return setting.choices.includes(value) ? null : refused;
  return setting.check?.(value) ? null : refused;
}

/** The warning words a restart setting's save shows first: the servers it restarts and what that does. @param {RestartSetting} setting */
export const restartOf = (setting) => ({
  servers: setting.units.map((unit) => SERVER_NAMES[unit]),
  words: [...new Set(setting.units.map((unit) => RESTART_COST[unit]))].join(' '),
});

/**
 * One ask of the box's settings door: its answer's body, or null when there is no door or it did not answer.
 * @param {any} env @param {'/look'|'/set'} path @param {object} body
 */
export async function askSettingsDoor(env, path, body) {
  const key = env?.[SETTINGS_DOOR_KEY_VAR];
  if (typeof env?.SETTINGS_DOOR?.fetch !== 'function' || typeof key !== 'string' || !key) return null;
  try {
    const answer = await env.SETTINGS_DOOR.fetch(
      new Request(`http://settings-door${path}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', [SETTINGS_DOOR_HEADER]: key },
        body: JSON.stringify(body),
        signal: AbortSignal.timeout(SETTINGS_DOOR_MS),
      }),
    );
    return await answer.json().catch(() => null);
  } catch (e) {
    console.warn('[settings] the box door', /** @type {any} */ (e)?.message ?? e);
    return null;
  }
}

/** Whether this service can reach a settings door at all. @param {any} env */
export const settingsDoorBound = (env) => typeof env?.SETTINGS_DOOR?.fetch === 'function' && typeof env?.[SETTINGS_DOOR_KEY_VAR] === 'string' && !!env[SETTINGS_DOOR_KEY_VAR];

