// @ts-check
// The Credits page's words: whose work the game stands on.
import { t } from '../../systems/textManager.js';

export const creditsWords = () => ({
  title: t('site.credits.title', 'Credits - DFO Online'),
  desc: t('site.credits.desc', 'The people and projects DFO Online is built on: Daggerfall Unity, Bethesda, the Daggerfall Workshop, UESP and OpenTESArena.'),
  head: t('site.credits.head', 'Credits'),
  lede: t('site.credits.lede', 'DFO Online stands on the work of many people.'),

  dfu: t('site.credits.dfu', 'Daggerfall Unity'),
  dfuText: t('site.credits.dfuText', 'Interkarma and contributors, MIT licence. DFO Online began as a translation of its C# and still reads it first. Without it there would be nothing to build on.'),
  bethesda: t('site.credits.bethesda', 'The Elder Scrolls II: Daggerfall'),
  bethesdaText: t('site.credits.bethesdaText', 'Bethesda Softworks, 1996. DFO Online is a fan project and ships none of the files of the game.'),
  docs: t('site.credits.docs', 'Daggerfall Workshop and UESP'),
  docsText: t('site.credits.docsText', 'The format documentation the file readers were checked against.'),
  arena: t('site.credits.arena', 'OpenTESArena'),
  arenaText: t('site.credits.arenaText', 'The OpenTESArena Developers, MIT licence. The readers for the files of Arena follow its work.'),
  mods: t('site.credits.mods', 'Mod authors'),
  modsText: t('site.credits.modsText', 'Art and ideas from Daggerfall Unity mods ship with the permission of their authors. The About page in the game names each one.'),
  maker: t('site.credits.maker', 'Lattymoy'),
  makerText: t('site.credits.makerText', 'Built DFO Online. Its open-source edition is on GitHub.'),
  faces: t('site.credits.faces', 'Typefaces'),
  facesText: t('site.credits.facesText', 'Set in Jacquard 12 and Pixelify Sans from Google Fonts, with a five from Silkscreen.'),
});
