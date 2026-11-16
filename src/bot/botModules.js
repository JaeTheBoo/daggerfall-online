// @ts-check
// The bot's modules as the panel lists them: each one's name, what it does, who may change it, and the shape of its
// settings. The bot reads the same list to validate a save, so a module added here appears in the panel and is
// enforced by the bot together.

import { CHANNEL_KIND } from './botConfigLaw.js';
import { MODERATION_SHAPE } from './moderationShape.js';
import { LOGS_SHAPE } from './logsShape.js';
import { AUTOMOD_SHAPE } from './automodShape.js';
import { ANTIRAID_SHAPE } from './antiraidShape.js';
import { ANNOUNCE_SHAPE, LEVELS_SHAPE, ROLEMENUS_SHAPE, TAGS_SHAPE, WELCOME_SHAPE } from './communityShape.js';
import {
  BIRTHDAYS_SHAPE,
  GIVEAWAYS_SHAPE,
  INVITES_SHAPE,
  POLLS_SHAPE,
  SOCIALS_SHAPE,
  STARBOARD_SHAPE,
  STATS_SHAPE,
  SUGGEST_SHAPE,
  TEMPVOICE_SHAPE,
  TICKETS_SHAPE,
} from './engagementShape.js';

/** @typedef {import('./botConfigLaw.js').Schema} Schema */
/** @typedef {import('./botAccessLaw.js').Level} Level */
/** `view` and `edit` are the panel levels that may see and change the module; `alwaysOn` has no off switch.
 * @typedef {{ id: string, title: string, blurb: string, group: 'Bot' | 'Moderation' | 'Community' | 'Engagement' | 'Game',
 *   view: Level, edit: Level, alwaysOn?: boolean, schema: Schema, views?: ReadonlyArray<ModuleView>,
 *   actions?: ReadonlyArray<ModuleAction> }} BotModule */

/** @type {ReadonlyArray<BotModule>} */
export const BOT_MODULES = Object.freeze([
  MODERATION_SHAPE,
  LOGS_SHAPE,
  AUTOMOD_SHAPE,
  ANTIRAID_SHAPE,
  WELCOME_SHAPE,
  LEVELS_SHAPE,
  ROLEMENUS_SHAPE,
  TAGS_SHAPE,
  ANNOUNCE_SHAPE,
  GIVEAWAYS_SHAPE,
  POLLS_SHAPE,
  STARBOARD_SHAPE,
  TICKETS_SHAPE,
  SUGGEST_SHAPE,
  BIRTHDAYS_SHAPE,
  TEMPVOICE_SHAPE,
  INVITES_SHAPE,
  STATS_SHAPE,
  SOCIALS_SHAPE,
  {
    id: 'core',
    title: 'Bot settings',
    blurb: 'Who can open this panel, and where the bot reports its own problems.',
    group: 'Bot',
    view: 'manager',
    edit: 'owner',
    alwaysOn: true,
    schema: {
      panelGrants: {
        type: 'list',
        label: 'Panel access by role',
        help: 'Members with one of these roles can open the panel at the level you choose.',
        max: 20,
        default: [],
        of: {
          type: 'group',
          label: 'Grant',
          fields: {
            role: { type: 'role', label: 'Role', default: '' },
            level: {
              type: 'enum',
              label: 'Level',
              default: 'viewer',
              values: [
                { value: 'viewer', label: 'Viewer: can see settings and logs' },
                { value: 'moderator', label: 'Moderator: can act on members' },
                { value: 'manager', label: 'Manager: can change settings' },
              ],
            },
          },
        },
      },
      problemsChannel: {
        type: 'channel',
        kinds: [CHANNEL_KIND.TEXT],
        label: 'Bot problems channel',
        help: 'The bot posts here when it lacks a permission or Discord refuses it.',
        default: '',
      },
      accent: {
        type: 'text',
        label: 'Card colour',
        help: "The edge colour of the bot's cards, such as #8a5a2b.",
        max: 7,
        default: '#8a5a2b',
        pattern: '#[0-9a-fA-F]{6}',
        patternHelp: 'Use a # and six hex digits, such as #8a5a2b.',
      },
    },
  },
]);

/** A table the panel shows. @typedef {{ id: string, title: string, level: Level,
 *   columns: ReadonlyArray<{ key: string, label: string }> }} ModuleView */
/** An act the panel offers: its form's `inputs`, the level and the Discord permission (`perm`, a PERM name) it needs.
 * @typedef {{ id: string, label: string, level: Level, inputs: Schema, perm?: string, confirm?: string }} ModuleAction */
/** @param {string} id */
export const moduleOf = (id) => BOT_MODULES.find((mod) => mod.id === id) ?? null;
