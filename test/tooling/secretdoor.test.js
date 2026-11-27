// The beta's Discord client secret goes from the repository's secrets to the account service's box through one door:
// a key that runs one root command. Neither the door nor the workflow can run here, so these read them as text.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
const door = read('infra/beta/secret-door.sh');
const workflow = read('.github/workflows/beta-discord-secret.yml');
const commandPath = /^PUT=(\S+)$/m.exec(door)?.[1];
const commandScript = door.slice(door.indexOf("<<'PUT'\n") + "<<'PUT'\n".length, door.indexOf('\nPUT\n'));

test('the door: its key runs one command with nothing else open, sudo lets the account run that command alone, and root owns the key line', () => {
  assert.ok(commandPath?.startsWith('/usr/local/sbin/'), 'the command lives outside the checkout the dfo user owns');
  assert.match(door, /printf 'restrict,command="sudo -n %s" %s\\n' "\$PUT" "\$DOOR_KEY"/);
  assert.match(door, /printf '%s ALL=\(root\) NOPASSWD: %s\\n' "\$DOOR_USER" "\$PUT"/);
  assert.match(door, /chown root:root "\$home\/\.ssh\/authorized_keys"/);
  assert.match(door, /visudo -cf \/etc\/sudoers\.d\/dfo-door\.new/, 'the sudoers line is checked before it moves in');
});

test('the command: the secret is written to the file and printed nowhere, and a value Discord would not give changes nothing', () => {
  const prints = commandScript.split('\n').filter((line) => /\b(?:echo|printf)\b[^;\n]*\$\{?secret\b/.test(line));
  assert.deepEqual(prints, [`printf 'DISCORD_CLIENT_SECRET=%s\\n' "$secret" >> "$tmp"`]);
  assert.ok(commandScript.indexOf('nothing changed"; exit 1') < commandScript.indexOf('mktemp'), 'every check comes before a write');
  assert.match(commandScript, /chmod 600 "\$tmp"\nmv "\$tmp" "\$ENV_FILE"/, 'the file is whole and private before it takes the old one\'s place');
});

test('the workflow: run by hand, it logs in as the door\'s account with the box\'s host key checked, runs no action, and echoes nothing', () => {
  assert.match(workflow, /^ {2}workflow_dispatch:$/m);
  assert.equal(/^DOOR_USER=(\S+)$/m.exec(door)?.[1], 'dfodoor');
  assert.match(workflow, /"dfodoor@\$BOX_HOST"/);
  assert.match(workflow, /-o StrictHostKeyChecking=yes -o UserKnownHostsFile="\$dir\/known_hosts"/);
  assert.match(workflow, /trap 'rm -rf "\$dir"' EXIT/, 'the key file goes when the step ends');
  assert.doesNotMatch(workflow, /set -x|echo[^\n]*\$\{?(?:DISCORD_CLIENT_SECRET|DOOR_KEY)|^\s*- uses:|^\s+uses:/m);
});
