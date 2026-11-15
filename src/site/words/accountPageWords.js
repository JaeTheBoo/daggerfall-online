// @ts-check
// The Account page's words: signing in, making an account, getting back in, and the account's own desk.
import { t } from '../../systems/textManager.js';

export const accountWords = () => ({
  title: t('site.account.title', 'Account - DFO Online'),
  desc: t('site.account.desc', 'Sign in to DFO Online, create an account, or manage yours: password, recovery codes, devices and cloud saves.'),
  head: t('site.account.head', 'Account'),
  noScript: t('site.account.noScript', 'Your account needs JavaScript. You can also sign in inside the game.'),
  busy: t('site.account.busy', 'One moment.'),

  handle: t('site.account.handle', 'Username'),
  password: t('site.account.password', 'Password'),
  confirm: t('site.account.confirm', 'Password again'),
  newPassword: t('site.account.newPassword', 'New password'),
  oldPassword: t('site.account.oldPassword', 'Current password'),
  code: t('site.account.code', 'Recovery code'),

  signInHead: t('site.account.signInHead', 'Sign in'),
  signIn: t('site.account.signIn', 'Sign in'),
  toCreate: t('site.account.toCreate', 'Create an account'),
  toRecover: t('site.account.toRecover', 'Forgot your password?'),
  toSignIn: t('site.account.toSignIn', 'I have an account'),

  createHead: t('site.account.createHead', 'Create an account'),
  createLede: t('site.account.createLede', 'Choose a username and a password. No email address is needed.'),
  agreeTerms: t('site.account.agreeTerms', 'I agree to the Terms of Service.'),
  agreePrivacy: t('site.account.agreePrivacy', 'I agree to the Privacy Policy.'),
  read: t('site.account.read', 'Read it'),
  create: t('site.account.create', 'Create account'),
  guestKept: t('site.account.guestKept', 'This device is playing as a guest. Creating an account here keeps that guest and its characters.'),

  recoverHead: t('site.account.recoverHead', 'Get back in'),
  recoverLede: t('site.account.recoverLede', 'Use one of your recovery codes to set a new password. The code is spent, and every device is signed out.'),
  recover: t('site.account.recover', 'Set a new password'),

  codesHead: t('site.account.codesHead', 'Your recovery codes'),
  codesLede: t('site.account.codesLede', 'Write these down now. They are shown once. A code is the way back in if you lose your password.'),
  codesCopy: t('site.account.codesCopy', 'Copy'),
  codesFile: t('site.account.codesFile', 'Save as a file'),
  codesDone: t('site.account.codesDone', 'I have written them down'),

  profileHead: t('site.account.profileHead', 'Profile'),
  charsHead: t('site.account.charsHead', 'Online characters'),
  securityHead: t('site.account.securityHead', 'Security'),
  changeHead: t('site.account.changeHead', 'Change your password'),
  change: t('site.account.change', 'Change password'),
  changed: t('site.account.changed', 'Your password is changed. Every other device was signed out.'),
  newCodesHead: t('site.account.newCodesHead', 'New recovery codes'),
  newCodesText: t('site.account.newCodesText', 'A new set replaces the old one. It needs your password and one current code.'),
  newCodes: t('site.account.newCodes', 'Make new codes'),
  devicesHead: t('site.account.devicesHead', 'Devices'),
  devicesText: t('site.account.devicesText', 'Every device that is signed in to this account.'),
  signOut: t('site.account.signOut', 'Sign out'),
  signOutAll: t('site.account.signOutAll', 'Sign out everywhere'),
  savesHead: t('site.account.savesHead', 'Cloud saves'),
  linksHead: t('site.account.linksHead', 'Linked services'),
  registerHead: t('site.account.registerHead', 'Register this account'),
  registerText: t('site.account.registerText', 'A guest can play and chat. Register to choose your name and keep saves in the cloud.'),
  register: t('site.account.register', 'Register'),
  play: t('site.account.play', 'Play now'),
});
