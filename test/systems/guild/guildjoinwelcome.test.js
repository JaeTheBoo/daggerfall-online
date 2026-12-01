// The welcome after joining a guild is one plain message box, as DFU's ConfirmJoinGuild shows it
// (DaggerfallGuildServicePopupWindow.cs:535-538). No guild panel stands behind it, so no Talk row and no empty
// service row are drawn under the welcome.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { ServiceFlowWindow } from '../../../src/ui/guildServiceWindows.js';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const worldModesSource = readFileSync(join(ROOT, 'src/scenes/worldModes.js'), 'utf8');

/** The source between two markers, so a pin reads one function and not the whole host. */
function sourceBetween(startMarker, endMarker) {
  const start = worldModesSource.indexOf(startMarker);
  const end = worldModesSource.indexOf(endMarker, start + 1);
  assert.ok(start > 0 && end > start, `could not find the span from "${startMarker}" to "${endMarker}"`);
  return worldModesSource.slice(start, end);
}

test('joining a guild mounts the welcome window, and nothing else, once the join is made', () => {
  const joinArm = sourceBetween('onJoin: () => {', '/** B7: the popup');
  const yesHandler = joinArm.slice(joinArm.indexOf('onYes: () => {'));
  assert.match(yesHandler, /joinGuild\(memberships, guild, ownDate\(\), store\);[^\n]*\n\s*mountServiceWindow\(_welcomeWindow\(guild, rows\)\);/,
    'the Yes handler does not join and then mount the welcome window');
  assert.doesNotMatch(joinArm, /new GuildServiceWindow\(/, 'the join builds a second guild popup');
  assert.doesNotMatch(joinArm, /enhancedWindow\(/, 'the join wraps a window in the enhanced guild panel');
});

test('the welcome window is a plain message box, not a guild popup', () => {
  const welcomeBuilder = sourceBetween('const _welcomeWindow = (guild, rows)', '// ---- R1/D7: THE REPAIR SERVICE');
  assert.match(welcomeBuilder, /new ServiceFlowWindow\(\[\{ rows: rows\(guild\.text\.welcome\) \}\]/,
    'the welcome is not one box of the guild\'s welcome record');
  assert.doesNotMatch(welcomeBuilder, /GuildServiceWindow|enhancedWindow|member:|service:/,
    'the welcome still carries a guild panel');
  assert.match(welcomeBuilder, /onClose: \(\) => closeSpellWindow\(welcomeWindow\)/,
    'the welcome does not close itself through the mode-general close');
});

test('one click closes the welcome box, and the window closes with it', () => {
  const welcomeRows = [{ text: 'Then henceforth, you will be known as Tester, Apprentice of the Mages Guild.', center: true }];
  let closeCount = 0;
  const welcomeWindow = new ServiceFlowWindow([{ rows: welcomeRows }], { onClose: () => { closeCount += 1; } });
  assert.equal(welcomeWindow.top.rows, welcomeRows, 'the box does not show the welcome rows');
  assert.equal(welcomeWindow.top.buttons, undefined, 'the welcome box has buttons');
  assert.equal(welcomeWindow.done, false);
  welcomeWindow.click(0, 0);
  assert.equal(welcomeWindow.done, true, 'a click anywhere did not close the welcome');
  assert.equal(closeCount, 1, 'the window did not close exactly once');
});
