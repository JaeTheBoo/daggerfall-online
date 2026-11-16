// The account card's Discord row: see the account linked and unlink it, or go to the account page to link it. A link
// is a way in, so only Discord's own sign-in makes one, begun by an account that proves its password: the game asks
// for no password, and the account page does both. Drawn with the card's own element helpers. A registered account only.
import { t } from '../../systems/textManager.js';
import { accountPageUrl, openAccountPage } from './signInElsewhere.js';

/**
 * The row, or null when the account cannot link (a guest, or a service before the PDA).
 * @param {{ flow: any, el: (tag: string, cls?: string, txt?: string) => any, act: (label: string, onclick: () => any, o?: any) => any,
 *   keyedAs?: (node: any, key: string) => any, open?: (href: string) => void, pageOf?: (hash: string) => string }} o
 */
export function discordRow({ flow, el, act, open = openAccountPage, pageOf = accountPageUrl }) {
  const d = flow.discord;
  if (!d || !d.canLink || !flow.account?.handle) return null;
  const box = el('div', 'acctwear acctdiscord');
  box.append(el('span', 'fieldlabel', t('account.discord.label', 'Discord')));
  const row = el('div', 'acctwearrow');
  if (d.linked) {
    row.append(el('span', 'acctdiscordstate', t('account.discord.linked', 'Linked as {name}', { name: d.name || '?' })));
    row.append(act(t('account.discord.unlink', 'Unlink'), () => flow.unlinkDiscord(), { disabled: !!flow.busy, key: 'discord:unlink' }));
    box.append(row);
    return box;
  }
  // the player's own press opens the page: a browser opens a new window only for a click
  const link = () => {
    flow.awayToLinkDiscord();
    open(pageOf(''));
  };
  row.append(act(t('account.discord.link', 'Link Discord'), link, { primary: true, disabled: !!flow.busy, key: 'discord:link' }));
  box.append(row);
  box.append(
    el(
      'p',
      'meta',
      flow.discordAway
        ? t('account.discord.away', 'Link Discord on your account page, then come back here.')
        : t('account.discord.why', 'Keep your journal in Discord: letters, guild, market, expeditions and polls.'),
    ),
  );
  return box;
}
