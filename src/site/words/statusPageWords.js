// @ts-check
// The Server status page's words.
import { t } from '../../systems/textManager.js';

export const statusWords = () => ({
  title: t('site.status.title', 'Server status - DFO Online'),
  desc: t('site.status.desc', 'Whether the DFO Online game servers and the account service are up, and how they did over the last 30 days.'),
  head: t('site.status.head', 'Server status'),
  lede: t('site.status.lede', 'The two services behind the online game, checked now.'),
  checking: t('site.status.checking', 'Checking the servers.'),
  noScript: t('site.status.noScript', 'The status needs JavaScript.'),

  nowHead: t('site.status.nowHead', 'Now'),
  accounts: t('site.status.accounts', 'Accounts and saves'),
  accountsText: t('site.status.accountsText', 'Sign-in, cloud saves, guilds, the market and everything the world keeps.'),
  relay: t('site.status.relay', 'Game servers'),
  relayText: t('site.status.relayText', 'The rooms players share: movement, chat and world events.'),
  historyHead: t('site.status.historyHead', 'The last 30 days'),
  historyText: t('site.status.historyText', 'One bar a day. A full bar is a day with no trouble seen.'),
  historyNone: t('site.status.historyNone', 'There is no history yet.'),
  helpHead: t('site.status.helpHead', 'Still stuck?'),
  helpText: t('site.status.helpText', 'If the servers are up and you cannot get in, reload the game first.'),
  support: t('site.status.support', 'Get help'),
});
