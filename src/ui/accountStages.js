// What each stage of the account flow is called and offers, read by the game's account card and the website's account
// page alike. The words are getters, read when a stage is drawn, so they are always in the player's language.
import { t } from '../systems/textManager.js';

/** The tag most stages wear. A stage draws its tag only where it is not this one, compared as the player reads it. */
const ACCOUNT_TAG = 'Account';
export const accountTag = () => t('account.card.tag', ACCOUNT_TAG);

/**
 * Each stage's tag, title and line. A line is kept only for what a player cannot guess and would be hurt by not
 * knowing: that recovery signs every device out, and that the codes are shown once.
 */
export const STAGE_COPY = Object.freeze({
  loading: {
    get tag() {
      return accountTag();
    },
    get title() {
      return t('account.card.title.loading', 'One moment');
    },
    blurb: '',
  },
  out: {
    get tag() {
      return accountTag();
    },
    get title() {
      return t('account.card.title.out', 'Your account');
    },
    blurb: '',
  },
  register: {
    get tag() {
      return accountTag();
    },
    get title() {
      return t('account.card.title.register', 'Create an account');
    },
    blurb: '',
  },
  login: {
    get tag() {
      return accountTag();
    },
    get title() {
      return t('account.card.title.login', 'Sign in');
    },
    blurb: '',
  },
  recover: {
    get tag() {
      return accountTag();
    },
    get title() {
      return t('account.card.title.recover', 'Use your recovery code');
    },
    get blurb() {
      return t('account.card.blurb.recover', 'This signs every device out, including this one.');
    },
  },
  code: {
    get tag() {
      return t('account.card.tag.code', 'Write these down');
    },
    get title() {
      return t('account.card.title.code', 'Your recovery codes');
    },
    // Email is optional, so these codes are the reset: closed unwritten, the account is a forgotten password from lost.
    get blurb() {
      return t(
        'account.card.blurb.code',
        'These codes are shown only now. Each works once if you forget your password. You can make new ones from your profile.',
      );
    },
  },
  in: {
    get tag() {
      return accountTag();
    },
    get title() {
      return t('account.card.title.in', 'Signed in');
    },
    blurb: '',
  },
  password: {
    get tag() {
      return accountTag();
    },
    get title() {
      return t('account.card.title.password', 'Change your password');
    },
    get blurb() {
      return t('account.card.blurb.password', 'Every other device will be signed out.');
    },
  },
  codes: {
    get tag() {
      return accountTag();
    },
    get title() {
      return t('account.card.title.codes', 'New recovery codes');
    },
    // a code the new set replaces is asked for too, and the stage says so before the box does
    get blurb() {
      return t(
        'account.card.blurb.codes',
        'Type your password and one of your current recovery codes. Those codes will stop working.',
      );
    },
  },
});

/** The button each form stage submits with, and the stage Back goes to. A table, so no stage has two primary buttons
 *  or none. Creating an account goes back to the profile: in the game, only a guest reaches it, from there. */
export const STAGE_ACTS = Object.freeze({
  register: {
    get submit() {
      return t('account.card.act.createAccount', 'Create account');
    },
    back: 'in',
  },
  login: {
    get submit() {
      return t('account.card.act.signIn', 'Sign in');
    },
    back: 'out',
  },
  recover: {
    get submit() {
      return t('account.card.act.setPassword', 'Set a new password');
    },
    back: 'login',
  },
  password: {
    get submit() {
      return t('account.card.act.changePassword', 'Change password');
    },
    back: 'in',
  },
  codes: {
    get submit() {
      return t('account.card.act.makeCodes', 'Make new codes');
    },
    back: 'in',
  },
});
