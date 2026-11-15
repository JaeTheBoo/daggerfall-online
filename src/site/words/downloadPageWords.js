// @ts-check
// The Download page's words: the desktop app for each system, and the way onto a phone.
import { t } from '../../systems/textManager.js';

export const downloadWords = () => ({
  title: t('site.download.title', 'Download - DFO Online'),
  desc: t('site.download.desc', 'Get the DFO Online desktop app for Windows, macOS or Linux, or add the game to the home screen of your phone.'),
  head: t('site.download.head', 'Download'),
  lede: t('site.download.lede', 'The desktop app is optional. It is the same game as the one in your browser.'),

  whyHead: t('site.download.whyHead', 'What the app adds'),
  whyFiles: t('site.download.whyFiles', 'Saves are real files you can copy and back up.'),
  whyFinds: t('site.download.whyFinds', 'It finds your Daggerfall install from Steam or GOG and reads it from disk.'),
  whyOffline: t('site.download.whyOffline', 'It works offline.'),
  whyUpdates: t('site.download.whyUpdates', 'It updates the game before you play and downloads only the files that changed.'),

  getHead: t('site.download.getHead', 'Get the app'),
  yours: t('site.download.yours', 'For this computer'),
  windows: t('site.download.windows', 'Windows'),
  windowsText: t('site.download.windowsText', 'The installer puts the app where you choose and keeps it up to date.'),
  windowsGet: t('site.download.windowsGet', 'Download for Windows'),
  windowsPortable: t('site.download.windowsPortable', 'Portable version'),
  mac: t('site.download.mac', 'macOS'),
  macText: t('site.download.macText', 'For Macs with Apple silicon.'),
  macGet: t('site.download.macGet', 'Download for macOS'),
  linux: t('site.download.linux', 'Linux'),
  linuxText: t('site.download.linuxText', 'An AppImage. Make the file executable, then run it.'),
  linuxGet: t('site.download.linuxGet', 'Download for Linux'),
  all: t('site.download.all', 'Every file and older versions'),

  warnHead: t('site.download.warnHead', 'The first launch warns you'),
  warnText: t('site.download.warnText', 'The app is not code-signed yet, so your system asks before it opens.'),
  warnWindows: t('site.download.warnWindows', 'On Windows, choose More info, then Run anyway.'),
  warnMac: t('site.download.warnMac', 'On a Mac, open it once. Then choose Open Anyway under System Settings, Privacy and Security.'),

  phoneHead: t('site.download.phoneHead', 'On a phone or tablet'),
  phoneText: t('site.download.phoneText', 'There is no app to download. Open the game in your browser and add it to your home screen from the browser menu.'),
  phonePlay: t('site.download.phonePlay', 'Play in your browser'),
});
