// @ts-check
// The bot's modules as the panel lists them: each one's name, what it does, who may change it, and the shape of its
// settings. The bot reads the same list to validate a save, so a module added here appears in the panel and is
// enforced by the bot together.

import { CHANNEL_KIND } from './botConfigLaw.js';

/** @typedef {import('./botConfigLaw.js').Schema} Schema */
/** @typedef {import('./botAccessLaw.js').Level} Level */
/** `view` and `edit` are the panel levels that may see and change the module; `alwaysOn` has no off switch.
 * @typedef {{ id: string, title: string, blurb: string, group: 'Bot' | 'Moderation' | 'Community' | 'Engagement' | 'Game',
 *   view: Level, edit: Level, alwaysOn?: boolean, schema: Schema }} BotModule */

/** @type {ReadonlyArray<BotModule>} */
export const BOT_MODULES = Object.freeze([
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

/** @param {string} id */
export const moduleOf = (id) => BOT_MODULES.find((mod) => mod.id === id) ?? null;
