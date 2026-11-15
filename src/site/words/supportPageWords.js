// @ts-check
// The Support page's words: where to get help, how to report, and how the game keeps players safe.
import { t } from '../../systems/textManager.js';

export const supportWords = () => ({
  title: t('site.support.title', 'Support - DFO Online'),
  desc: t('site.support.desc', 'Help for DFO Online: where to ask, how to report a bug or a player, your account, and the rules of the game.'),
  head: t('site.support.head', 'Support'),
  lede: t('site.support.lede', 'Find help, report a problem, and read how the game keeps players safe.'),

  helpHead: t('site.support.helpHead', 'Get help'),
  guide: t('site.support.guide', 'Read the guide'),
  guideText: t('site.support.guideText', 'Files, controls, saves and what you need to play.'),
  guideGo: t('site.support.guideGo', 'Open the guide'),
  discord: t('site.support.discord', 'Ask on Discord'),
  discordText: t('site.support.discordText', 'Players and the team answer questions there.'),
  discordGo: t('site.support.discordGo', 'Join the Discord'),
  status: t('site.support.status', 'Check the servers'),
  statusText: t('site.support.statusText', 'See whether the game servers are up.'),
  statusGo: t('site.support.statusGo', 'Server status'),

  bugHead: t('site.support.bugHead', 'Report a bug or an exploit'),
  bugPrivate: t('site.support.bugPrivate', 'In the game'),
  bugPrivateText: t('site.support.bugPrivateText', 'Type /bug, or press Report a bug or exploit in the mailbox. Only the developers read these reports.'),
  bugPublic: t('site.support.bugPublic', 'In public'),
  bugPublicText: t('site.support.bugPublicText', 'For a bug that is safe to share, use the issue tracker and say what you did.'),
  bugPublicGo: t('site.support.bugPublicGo', 'Issue tracker'),
  bugNever: t('site.support.bugNever', 'Never post an exploit in public. Send it with /bug.'),

  safeHead: t('site.support.safeHead', 'Staying safe'),
  block: t('site.support.block', 'Block'),
  blockText: t('site.support.blockText', 'Block a player from the menu on any chat line. You stop seeing their lines, letters and invites, and they are not told.'),
  reportPlayer: t('site.support.reportPlayer', 'Report'),
  reportPlayerText: t('site.support.reportPlayerText', 'Report a player from the same menu. The lines you report are checked, so nobody can report words that were never said.'),
  rules: t('site.support.rules', 'The rules'),
  rulesText: t('site.support.rulesText', 'Type /rules in the game to read the code of conduct. Breaking it can bring a mute or a ban.'),

  accountHead: t('site.support.accountHead', 'Your account'),
  lost: t('site.support.lost', 'Lost password'),
  lostText: t('site.support.lostText', 'Use one of your recovery codes at the sign-in screen to set a new password.'),
  lostCodes: t('site.support.lostCodes', 'Lost codes too'),
  lostCodesText: t('site.support.lostCodesText', 'Ask the team on Discord. The game sends no password emails, so a code is the way back in.'),
  privacy: t('site.support.privacy', 'Your data'),
  privacyText: t('site.support.privacyText', 'The Privacy Policy says what the game keeps and why.'),
  privacyGo: t('site.support.privacyGo', 'Privacy Policy'),
  termsGo: t('site.support.termsGo', 'Terms of Service'),

  faqHead: t('site.support.faqHead', 'Common questions'),
  faqFree: t('site.support.faqFree', 'Is it free?'),
  faqEmail: t('site.support.faqEmail', 'Do I need an email address?'),
  faqAlone: t('site.support.faqAlone', 'Can I play alone?'),
  faqSaves: t('site.support.faqSaves', 'Where are my saves kept?'),
  faqPhone: t('site.support.faqPhone', 'Does it run on a phone?'),
});
