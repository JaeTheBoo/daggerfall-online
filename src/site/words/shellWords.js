// @ts-check
// The words every page of the site carries: the top bar, the foot, and the few lines shared by more than one page.
import { t } from '../../systems/textManager.js';

/** Read when it is asked, so the answer is in the language chosen by then. */
export const shellWords = () => ({
  brand: t('site.shell.brand', 'DFO Online'),
  skip: t('site.shell.skip', 'Skip to content'),
  menu: t('site.shell.menu', 'Menu'),
  navLabel: t('site.shell.navLabel', 'Site pages'),

  navGame: t('site.shell.navGame', 'The Game'),
  navWorld: t('site.shell.navWorld', 'World'),
  navNews: t('site.shell.navNews', 'News'),
  navGuide: t('site.shell.navGuide', 'Guide'),
  navSupport: t('site.shell.navSupport', 'Support'),
  navStatus: t('site.shell.navStatus', 'Server status'),
  navDownload: t('site.shell.navDownload', 'Download'),
  navCredits: t('site.shell.navCredits', 'Credits'),
  navAccount: t('site.shell.navAccount', 'Account'),
  navHalls: t('site.shell.navHalls', 'Halls of champions'),
  navPlay: t('site.shell.navPlay', 'Play'),
  navPlayLong: t('site.shell.navPlayLong', 'Play in your browser'),
  navTerms: t('site.shell.navTerms', 'Terms of Service'),
  navPrivacy: t('site.shell.navPrivacy', 'Privacy Policy'),
  navSource: t('site.shell.navSource', 'Source code'),
  navDiscord: t('site.shell.navDiscord', 'Discord'),
  navPanel: t('site.shell.navPanel', 'Discord bot'),

  footPlay: t('site.shell.footPlay', 'Play'),
  footGame: t('site.shell.footGame', 'The game'),
  footHelp: t('site.shell.footHelp', 'Help'),
  footAbout: t('site.shell.footAbout', 'About'),
  footAbout2: t('site.shell.footAbout2', 'A free online RPG across all of Tamriel. You bring your own copy of Daggerfall.'),
  footLabel: t('site.shell.footLabel', 'More pages'),
  footLanguage: t('site.shell.footLanguage', 'Language'),
  footBuild: t('site.shell.footBuild', 'Build'),
  footFan: t(
    'site.shell.footFan',
    'A fan project. Not affiliated with or endorsed by Bethesda or ZeniMax. The Elder Scrolls and Daggerfall are trademarks of ZeniMax Media Inc.',
  ),

  supportPatreon: t('site.shell.supportPatreon', 'Support on Patreon'),
  supportKofi: t('site.shell.supportKofi', 'Support on Ko-fi'),
});
