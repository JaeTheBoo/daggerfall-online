// @ts-check
// The Windows installer asks where to install and whether to make a desktop shortcut. electron-builder makes the
// shortcut and keeps the player's choice across silent updates, so app/installer/desktopShortcut.nsh only asks, and
// takes the new shortcut away on a fresh install the player said no on. An update never shows the page.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const readSource = (repoPath) => readFileSync(new URL(`../../${repoPath}`, import.meta.url), 'utf8');

test('the Windows installer asks where to install, and its page asks about the desktop shortcut', () => {
  const nsis = JSON.parse(readSource('app/package.json')).build.nsis;
  assert.equal(nsis.oneClick, false, 'the assisted installer, whose pages ask');
  assert.equal(nsis.allowToChangeInstallationDirectory, true, 'it asks where to install');
  assert.equal(nsis.include, 'installer/desktopShortcut.nsh');
  assert.ok(!('createDesktopShortcut' in nsis), 'electron-builder makes the shortcut and keeps it across updates');
  const script = readSource('app/installer/desktopShortcut.nsh');
  assert.match(script, /!macro customPageAfterChangeDir\s+Page custom desktopShortcutPageShow desktopShortcutPageLeave/);
  assert.match(script, /Function desktopShortcutPageShow\s+\$\{if\} \$\{isUpdated\}\s+Abort/, 'an update skips the page');
  assert.match(script, /\$\{NSD_CreateCheckbox\} [^\n]*"Create a desktop shortcut"/);
  assert.match(script, /\$\{if\} \$desktopShortcutWanted != "no"\s+\$\{NSD_Check\} \$desktopShortcutCheckbox/, 'ticked unless the player unticked it');
});

test('only a fresh install the player said no on loses the shortcut, and the uninstaller declares nothing it never uses', () => {
  const script = readSource('app/installer/desktopShortcut.nsh');
  assert.match(
    script,
    /!macro customInstall\s+\$\{ifNot\} \$\{isUpdated\}\s+\$\{andIf\} \$desktopShortcutWanted == "no"\s+WinShell::UninstShortcut "\$newDesktopLink"\s+Delete "\$newDesktopLink"/,
  );
  // NSIS warnings fail the build, and an unused variable is one: the uninstaller is built from the same include
  assert.match(script, /!ifndef BUILD_UNINSTALLER\s+!include nsDialogs\.nsh\s+Var desktopShortcutCheckbox\s+Var desktopShortcutWanted\s+!endif/);
  // the test realm's installer is left as it was
  assert.ok(!('include' in JSON.parse(readSource('app/ptr.builder.json')).nsis));
});
