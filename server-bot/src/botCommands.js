// @ts-check
// Every slash command the application has, declared in code. The deploy writes this whole list to the server, so a
// command added here appears there and one removed is gone. The game's own commands stay declared beside the account
// service that answers them; the bot adds its own and forwards the game's.

import { DISCORD_COMMANDS as GAME_COMMANDS } from '../../server-account/src/discordCommands.js';
import { MODULE_COMMANDS } from './botRegistry.js';

const MANAGE_MESSAGES = String(1 << 13);

/** /panel: a private link to the bot's panel for this server. */
export const PANEL_COMMAND = Object.freeze({
  name: 'panel',
  description: 'Open the DFO bot panel for this server',
  type: 1,
  // A door's look, not its lock: the panel itself checks each person's level.
  default_member_permissions: MANAGE_MESSAGES,
  contexts: [0],
});

/** The bot's own commands. */
export const BOT_COMMANDS = Object.freeze([PANEL_COMMAND, ...MODULE_COMMANDS]);

/** The names the bot answers itself; every other command is the game's. */
export const BOT_COMMAND_NAMES = new Set(BOT_COMMANDS.map((command) => command.name));

/** The list the deploy writes: the game's commands and the bot's. */
export const ALL_COMMANDS = Object.freeze([...GAME_COMMANDS, ...BOT_COMMANDS]);

/** The custom id prefix of every button, menu and form the bot draws. Anything else belongs to the game. */
export const BOT_COMPONENT_PREFIX = 'bot:';
