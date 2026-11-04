// @ts-check
// DEEDS: the Stats rail's Deeds page shows only what the account service already keeps —
// time played and the Record (duels, gates, raids, …). No local career counters: those have
// no server history to show. DFU has no career sheet of this kind.
import { t } from './textManager.js';
import { duelRecordText } from '../net/duel/duelRecord.js';
import { gateRecordText } from '../net/gate/gateClaims.js';
import { raidRecordText } from '../net/raid/raidClaims.js';
import { serpentRecordText } from '../net/serpent/serpentClaims.js';
import { dragonRecordText } from '../net/dragon/dragonClaims.js';
import { sdRecordText } from '../net/superDungeon/sdClaims.js';
import { starRecordText } from '../net/starfall/starClaims.js';
import { ketchRecordText } from '../net/ketch/ketchClaims.js';
import { marksText } from '../net/marksLaw.js';

/** Hours and minutes — same precision as the account card (five-minute beats). */
export function playedText(seconds) {
  const minutes = Math.floor((Number.isFinite(seconds) && seconds > 0 ? seconds : 0) / 60);
  const hours = Math.floor(minutes / 60);
  return hours
    ? t('account.card.playedHours', '{h}h {m}m', { h: hours, m: minutes % 60 })
    : t('account.card.playedMinutes', '{m}m', { m: minutes });
}

/**
 * Account Record + time played. Empty when no account (not signed in, not loaded).
 * Same words as the account card (`enhancedAccount.js`) — its `account.card.*` keys.
 */
export function accountDeedRows(account) {
  if (!account || typeof account !== 'object') return [];
  /** @type {[string, string][]} */
  const rows = [[t('account.card.played', 'Time played'), playedText(account.playedS)]];
  const push = (label, text) => {
    if (text) rows.push([label, text]);
  };
  push(t('account.card.duels', 'Duels'), duelRecordText(account.duels));
  push(t('account.card.gates', 'Breaches closed'), gateRecordText(account.gates));
  push(t('account.card.raids', 'Towns defended'), raidRecordText(account.raids));
  push(t('account.card.serpents', 'Serpents slain'), serpentRecordText(account.serpents));
  push(t('account.card.dragons', 'Dragons slain'), dragonRecordText(account.dragons));
  push(t('account.card.hours', 'Hours broken'), sdRecordText(account.sds));
  push(t('account.card.stars', 'Stars held'), starRecordText(account.stars));
  push(t('account.card.voyages', 'Voyages sailed'), ketchRecordText(account.ketch));
  if (Number.isSafeInteger(account.marks)) rows.push([t('account.card.silver', 'Silver'), marksText(account.marks)]);
  return rows;
}

/**
 * Sections for the Deeds page: only the account's server facts.
 * @param {{ account?: object|null }} [extra]
 */
export function deedsSections(extra = {}) {
  const rows = accountDeedRows(extra.account);
  return rows.length ? [{ title: t('account.card.tag', 'Account'), rows }] : [];
}
