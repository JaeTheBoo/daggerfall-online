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
export function playedText(s) {
  const m = Math.floor((Number.isFinite(s) && s > 0 ? s : 0) / 60);
  const h = Math.floor(m / 60);
  return h ? t('account.card.playedHours', '{h}h {m}m', { h, m: m % 60 }) : t('account.card.playedMinutes', '{m}m', { m });
}

/**
 * Account Record + time played. Empty when no account (not signed in, not loaded).
 * Same words as the account card (`enhancedAccount.js`).
 */
export function accountDeedRows(account) {
  if (!account || typeof account !== 'object') return [];
  /** @type {[string, string][]} */
  const rows = [['Time played', playedText(account.playedS)]];
  const push = (label, text) => {
    if (text) rows.push([label, text]);
  };
  push('Duels', duelRecordText(account.duels));
  push('Breaches closed', gateRecordText(account.gates));
  push('Towns defended', raidRecordText(account.raids));
  push('Serpents slain', serpentRecordText(account.serpents));
  push('Dragons slain', dragonRecordText(account.dragons));
  push('Hours broken', sdRecordText(account.sds));
  push('Stars held', starRecordText(account.stars));
  push('Voyages sailed', ketchRecordText(account.ketch));
  if (Number.isSafeInteger(account.marks)) rows.push(['Silver', marksText(account.marks)]);
  return rows;
}

/**
 * Sections for the Deeds page: only the account's server facts.
 * @param {{ account?: object|null }} [extra]
 */
export function deedsSections(extra = {}) {
  const rows = accountDeedRows(extra.account);
  return rows.length ? [{ title: 'Account', rows }] : [];
}
