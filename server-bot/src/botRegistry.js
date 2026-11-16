// @ts-check
// Every server-side module, in one list. Commands, buttons, Gateway events, the clock and the panel's tables and acts
// are all routed from here, so a module is added by writing its file and one line below.

import { moderationModule } from './botModeration.js';
import { logsModule } from './botLogs.js';
import { automodModule } from './botAutomod.js';
import { antiraidModule } from './botAntiraid.js';
import { welcomeModule } from './botWelcome.js';
import { levelsModule } from './botLevels.js';
import { roleMenusModule } from './botRoleMenus.js';
import { tagsModule } from './botTags.js';
import { announceModule } from './botAnnounce.js';
import { giveawaysModule } from './botGiveaways.js';
import { pollsModule, suggestModule } from './botPolls.js';
import { starboardModule } from './botStarboard.js';
import { ticketsModule } from './botTickets.js';
import { birthdaysModule } from './botBirthdays.js';
import { tempVoiceModule } from './botTempVoice.js';
import { invitesModule } from './botInvites.js';
import { statsModule } from './botStats.js';
import { socialsModule } from './botSocials.js';

/**
 * A module's server side. Each part is optional. `events` run only in a server where the module is on, and get its
 * settings; `command` and `component` get them too. A component's custom id is `bot:<module id>:<words>`.
 * @typedef {{ id: string, commands?: ReadonlyArray<any>, events?: Record<string, EventHandler>,
 *   command?: CommandHandler, component?: ComponentHandler, minute?: (ctx: BotCtx) => Promise<void>,
 *   views?: Record<string, ViewReader>, actions?: Record<string, ActionRunner>, saved?: SaveStep }} ServerModule
 */
export const SERVER_MODULES = Object.freeze(
  /** @type {ServerModule[]} */ ([
    moderationModule,
    logsModule,
    automodModule,
    antiraidModule,
    welcomeModule,
    levelsModule,
    roleMenusModule,
    tagsModule,
    announceModule,
    giveawaysModule,
    pollsModule,
    starboardModule,
    ticketsModule,
    suggestModule,
    birthdaysModule,
    tempVoiceModule,
    invitesModule,
    statsModule,
    socialsModule,
  ]),
);
/** @typedef {import('./botKit.js').BotCtx} BotCtx */
/** @typedef {{ id: string, name: string, avatar?: string | null, roles: string[], perms: bigint, owner: boolean }} Actor */
/** @typedef {(ctx: BotCtx, data: any, config: any) => Promise<void>} EventHandler */
/** @typedef {(ctx: BotCtx, interaction: any, config: any) => Promise<any>} CommandHandler */
/** @typedef {(ctx: BotCtx, interaction: any, words: string[], config: any) => Promise<any>} ComponentHandler */

/** @param {string} id */
export const serverModule = (id) => SERVER_MODULES.find((mod) => mod.id === id) ?? null;
/** @typedef {(ctx: BotCtx, guildId: string, query: URLSearchParams) => Promise<{ rows: any[], next?: string, note?: string }>} ViewReader */
/** @typedef {(ctx: BotCtx, guildId: string, input: any, actor: Actor, config: any) => Promise<{ ok: boolean, message: string }>} ActionRunner */
/** @typedef {(ctx: BotCtx, guildId: string, config: any, enabled: boolean) => Promise<string>} SaveStep */

/** Every module's slash commands. */
export const MODULE_COMMANDS = Object.freeze(SERVER_MODULES.flatMap((mod) => mod.commands ?? []));

/** @type {Map<string, ServerModule>} */
const byCommand = new Map(
  SERVER_MODULES.flatMap((mod) => (mod.commands ?? []).map((spec) => [String(spec.name), mod])),
);
/** The module that answers a slash command. @param {string} name */
export const commandOwner = (name) => byCommand.get(name) ?? null;

/** The server an event belongs to: its `guild_id`, or its own id for an event about the server itself. @param {string} type @param {any} data */
export function guildOfEvent(type, data) {
  if (typeof data?.guild_id === 'string') return data.guild_id;
  if (type.startsWith('GUILD_') && typeof data?.id === 'string' && !('user' in (data ?? {}))) return data.id;
  return '';
}

/**
 * The Gateway's handlers for every module, by event name: each one runs only where its module is on.
 * @param {BotCtx} ctx
 * @returns {Record<string, Array<(type: string, data: any) => Promise<void>>>}
 */
export function moduleHandlers(ctx) {
  /** @type {Record<string, Array<(type: string, data: any) => Promise<void>>>} */
  const out = {};
  for (const mod of SERVER_MODULES) {
    for (const [type, handler] of Object.entries(mod.events ?? {})) {
      (out[type] ??= []).push(async (eventType, data) => {
        const guildId = guildOfEvent(eventType, data);
        if (!guildId) return;
        const found = await ctx.config(guildId, mod.id);
        if (found?.enabled) await handler(ctx, data, found.config);
      });
    }
  }
  return out;
}
