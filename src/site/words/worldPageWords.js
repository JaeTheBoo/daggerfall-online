// @ts-check
// The World page's words: the shared clock and the chart of Tamriel.
import { t } from '../../systems/textManager.js';

export const worldWords = () => ({
  title: t('site.world.title', 'World - DFO Online'),
  desc: t('site.world.desc', 'The shared clock of DFO Online. See when the next breach opens, when the sea serpent rises and where the Sky-Ketch keeps station.'),
  head: t('site.world.head', 'The world right now'),
  lede: t('site.world.lede', 'Every player shares one clock. These are its next moments, counted on your device by the same rules the game runs.'),

  eventsHead: t('site.world.eventsHead', 'World events'),
  ketchHead: t('site.world.ketchHead', 'The Sky-Ketch'),
  ketchLede: t('site.world.ketchLede', 'She visits eight capitals in turn. A party of up to eight boards her while she is on station.'),
  seatHead: t('site.world.seatHead', 'The seat week'),
  seatLede: t('site.world.seatLede', 'Guilds pledge and earn influence through the week. At the Turning the Charters are granted.'),
  resetHead: t('site.world.resetHead', 'Resets'),
  chartHead: t('site.world.chartHead', 'Tamriel'),
  chartLabel: t('site.world.chartLabel', 'A chart of Tamriel with its nine provinces and their capitals'),
  chartNote: t('site.world.chartNote', 'A lit city has the Sky-Ketch on station.'),

  noScript: t('site.world.noScript', 'The clock needs JavaScript. In the game, the Timers window shows the same times.'),
  where: t('site.world.where', 'A breach and a serpent show where they are in the game, on your map and in the sky.'),
  play: t('site.world.play', 'Play now'),

  provHighRock: t('site.world.provHighRock', 'High Rock'),
  provHammerfell: t('site.world.provHammerfell', 'Hammerfell'),
  provSkyrim: t('site.world.provSkyrim', 'Skyrim'),
  provMorrowind: t('site.world.provMorrowind', 'Morrowind'),
  provImperial: t('site.world.provImperial', 'Cyrodiil'),
  provBlackMarsh: t('site.world.provBlackMarsh', 'Black Marsh'),
  provElsweyr: t('site.world.provElsweyr', 'Elsweyr'),
  provValenwood: t('site.world.provValenwood', 'Valenwood'),
  provSumurset: t('site.world.provSumurset', 'Summerset'),
});
