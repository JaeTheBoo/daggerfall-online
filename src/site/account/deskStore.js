// @ts-check
// The desk's store and pages rows: the Aurum packs on sale, each with the service's own Buy page, and the account's
// characters, each with the switch that shows it on the website.
import { t } from '../../systems/textManager.js';
import { SHOP_WARE_NAME, SHOP_CURRENCY } from '../../net/shopLaw.js';

const line = (/** @type {any} */ doc, /** @type {string} */ tag, /** @type {string} */ text, cls = '') => {
  const node = doc.createElement(tag);
  if (cls) node.className = cls;
  node.textContent = text;
  return node;
};

/** A price as its reader writes one. @param {number} cents @param {string} locale */
export function packPriceText(cents, locale) {
  try {
    return new Intl.NumberFormat(locale, { style: 'currency', currency: SHOP_CURRENCY.toUpperCase() }).format(cents / 100);
  } catch {
    return `${(cents / 100).toFixed(2)} ${SHOP_CURRENCY.toUpperCase()}`;
  }
}

/** Whether an address is the account service's own Buy page, the only place a Buy button may lead. @param {unknown} link @param {string} base */
export const buyAddressOk = (link, base) => typeof link === 'string' && link.startsWith(`${base}/v1/shop/buy?t=`);

/**
 * The Aurum packs on sale. A pack's Buy opens the service's own page, which asks once more before Stripe's.
 * @param {any} doc @param {any} into @param {any} shop the account read's card @param {string} base the service's address @param {string} locale
 */
export function drawStore(doc, into, shop, base, locale) {
  const packs = (shop?.wares ?? []).filter((/** @type {any} */ ware) => ware && Number.isSafeInteger(ware.cents) && ware.sale);
  if (!shop?.on || !packs.length) {
    into.replaceChildren(line(doc, 'p', t('site.desk.storeNone', 'Nothing is on sale right now.'), 'note'));
    return 0;
  }
  into.replaceChildren(
    ...packs.map((/** @type {any} */ ware) => {
      const row = doc.createElement('li');
      row.className = 'panel';
      row.append(line(doc, 'span', /** @type {Record<string, string>} */ (SHOP_WARE_NAME)[ware.id] ?? String(ware.id), 'name'));
      row.append(line(doc, 'span', packPriceText(ware.cents, locale), 'place'));
      if (buyAddressOk(ware.buy, base)) {
        const buy = line(doc, 'a', t('site.desk.buy', 'Buy'), 'btn small');
        buy.setAttribute('href', ware.buy);
        buy.setAttribute('target', '_blank');
        buy.setAttribute('rel', 'noopener');
        row.append(buy);
      }
      return row;
    }),
  );
  return packs.length;
}

/**
 * The account's characters, each with whether it has a page and the button that turns it on or off.
 * @param {any} doc @param {any} into @param {any[]} characters @param {(character: any, button: any) => void} onToggle
 */
export function drawPublicChars(doc, into, characters, onToggle) {
  const good = (characters ?? []).filter((each) => each && typeof each.id === 'string');
  if (!good.length) {
    into.replaceChildren(line(doc, 'p', t('site.desk.pagesNone', 'No characters yet.'), 'note'));
    return 0;
  }
  into.replaceChildren(
    ...good.map((each) => {
      const row = doc.createElement('li');
      row.className = 'panel';
      row.append(line(doc, 'span', String(each.name), 'name'));
      if (each.open) {
        const page = line(doc, 'a', t('site.desk.pageOpen', 'Open its page'), 'place');
        page.setAttribute('href', `../character/?id=${each.id}`);
        row.append(page);
      }
      const button = line(doc, 'button', each.open ? t('site.desk.pageHide', 'Hide') : t('site.desk.pageShow', 'Show on the website'), 'btn small');
      button.setAttribute('type', 'button');
      button.addEventListener('click', () => onToggle(each, button));
      row.append(button);
      return row;
    }),
  );
  return good.length;
}

/** What the worker shows, in the reader's language: handed to it when this browser subscribes. */
export const pushWords = () => ({
  title: t('site.push.title', 'DFO Online'),
  'appeal-answered': t('site.push.appealAnswered', 'Your appeal was answered.'),
});
