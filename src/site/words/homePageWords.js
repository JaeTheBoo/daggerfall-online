// @ts-check
// The home page's words.
import { t } from '../../systems/textManager.js';

export const homeWords = () => ({
  title: t('site.home.title', 'DFO Online: all of Tamriel, online'),
  desc: t(
    'site.home.desc',
    'A free online RPG across all of Tamriel. Play in your browser, on your phone or in the desktop app, with your own copy of Daggerfall.',
  ),

  tagline: t('site.home.tagline', 'All of Tamriel, online.'),
  dek: t(
    'site.home.dek',
    'Walk, sail and fight across the whole continent with other players. Join a guild, hold a region, and face the bosses of the world together.',
  ),
  play: t('site.home.play', 'Play now'),
  app: t('site.home.app', 'Get the app'),
  need: t(
    'site.home.need',
    'Free to play. You need your own copy of The Elder Scrolls II: Daggerfall, free since 2009. Your game files stay on your device.',
  ),

  down: t('site.home.down', 'See the game'),

  nowEyebrow: t('site.home.nowEyebrow', 'Live'),
  nowHead: t('site.home.nowHead', 'The world right now'),
  nowLede: t('site.home.nowLede', 'These events run on a clock every player shares.'),
  nowMap: t('site.home.nowMap', 'Open the live map'),

  pillarsEyebrow: t('site.home.pillarsEyebrow', 'The game'),
  pillarsHead: t('site.home.pillarsHead', 'What you do here'),
  worldHead: t('site.home.worldHead', 'Cross a continent'),
  worldText: t(
    'site.home.worldText',
    'The Iliac Bay and the nine provinces round it. Townsfolk keep homes, work and remember how you treated them. Weather and seasons follow the calendar.',
  ),
  fightHead: t('site.home.fightHead', 'Fight together'),
  fightText: t(
    'site.home.fightText',
    'A breach of Oblivion opens every two hours. A sea serpent hunts the shipping lanes. An airship raid takes a party of eight.',
  ),
  landHead: t('site.home.landHead', 'Hold the land'),
  landText: t(
    'site.home.landText',
    'Found a guild of up to 75. Earn the Charter of a region, set its tithe, build its walls, and defend them in a siege.',
  ),
  tradeHead: t('site.home.tradeHead', 'Make a living'),
  tradeText: t(
    'site.home.tradeText',
    'Gather, craft and sell on a market run by players. Buy a house in any town and furnish it.',
  ),
  more: t('site.home.more', 'See everything in the game'),

  statsHead: t('site.home.statsHead', 'The game in numbers'),
  statRegions: t('site.home.statRegions', 'regions of Tamriel'),
  statClasses: t('site.home.statClasses', 'classes'),
  statPaths: t('site.home.statPaths', 'specialisations'),
  statStars: t('site.home.statStars', 'stars in the Firmament'),
  statGuild: t('site.home.statGuild', 'members to a guild'),
  statParty: t('site.home.statParty', 'players to a party'),

  whereEyebrow: t('site.home.whereEyebrow', 'Platforms'),
  whereHead: t('site.home.whereHead', 'Play anywhere'),
  browserHead: t('site.home.browserHead', 'Browser'),
  browserText: t('site.home.browserText', 'Chrome, Edge, Firefox or Safari. There is nothing to install.'),
  phoneHead: t('site.home.phoneHead', 'Phone'),
  phoneText: t('site.home.phoneText', 'Touch controls, gyro aim and an icon on your home screen.'),
  desktopHead: t('site.home.desktopHead', 'Desktop app'),
  desktopText: t('site.home.desktopText', 'Windows, macOS and Linux. Your saves are real files, and it works offline.'),

  newsEyebrow: t('site.home.newsEyebrow', 'Patch notes'),
  newsHead: t('site.home.newsHead', 'Latest news'),
  newsAll: t('site.home.newsAll', 'All news'),

  startEyebrow: t('site.home.startEyebrow', 'New here'),
  startHead: t('site.home.startHead', 'Start in three steps'),
  stepFiles: t('site.home.stepFiles', 'Get Daggerfall'),
  stepFilesText: t('site.home.stepFilesText', 'It is free on Steam and GOG.'),
  stepPlay: t('site.home.stepPlay', 'Press Play'),
  stepPlayText: t('site.home.stepPlayText', 'Pick your ARENA2 folder when the game asks. It asks once.'),
  stepGo: t('site.home.stepGo', 'Make a character'),
  stepGoText: t('site.home.stepGoText', 'Choose Online to join everyone, or Offline to play alone.'),
  guide: t('site.home.guide', 'Read the full guide'),

  joinHead: t('site.home.joinHead', 'Join the community'),
  joinText: t('site.home.joinText', 'News, groups and help are on Discord. Supporters keep the servers running.'),
  joinDiscord: t('site.home.joinDiscord', 'Join the Discord'),
});
