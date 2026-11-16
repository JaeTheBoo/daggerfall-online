// @ts-check
// The Discord bot's page: its title and the words around the panel. The panel's own words are the game's, in English.
import { t } from '../../systems/textManager.js';

export const panelPageWords = () => ({
  title: t('site.panel.title', 'Discord bot - DFO Online'),
  desc: t('site.panel.desc', 'Manage the DFO Online bot for your Discord server: welcome messages, roles, levels, moderation and links to the game.'),
  head: t('site.panel.head', 'Discord bot'),
  lede: t('site.panel.lede', 'Sign in with Discord to set up the bot for a server you run.'),
  noScript: t('site.panel.noScript', 'The panel needs JavaScript.'),
  loading: t('site.panel.loading', 'Loading the panel.'),
  english: t('site.panel.english', 'The panel is in English for now.'),
});
