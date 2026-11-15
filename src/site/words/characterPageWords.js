// @ts-check
// The Character page's words.
import { t } from '../../systems/textManager.js';

export const characterWords = () => ({
  title: t('site.character.title', 'A character of DFO Online'),
  desc: t('site.character.desc', 'A character of DFO Online, shown by its player.'),
  noScript: t('site.character.noScript', 'This page needs JavaScript.'),
  fallen: t('site.character.fallen', 'This character has fallen.'),
  card: t('site.character.card', 'Open the share card'),
  copy: t('site.character.copy', 'Copy the link'),
  play: t('site.character.play', 'Play DFO Online'),
});
