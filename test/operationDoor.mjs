// A stand-in for live's operation door (infra/realm/operation-door.sh), for the tests that run a hand-run workflow's
// steps: an `ssh` first on the PATH that records what infra/realm/operation-call.sh sent it, and answers each step with
// the rows the test gave it, as the box prints the store's answer.
import { chmodSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import { delimiter, join } from 'node:path';

const STAND_IN = `#!/usr/bin/env bash
request=$(cat)
printf '%s\\n' "$*" >> "$DOOR_DIR/logins"
printf '%s\\n--\\n' "$request" >> "$DOOR_DIR/requests"
first=$(printf '%s\\n' "$request" | head -n 1)
cat "$DOOR_DIR/\${first#* }.json"
`;

/**
 * The stand-in door in `dir`: `answer(step, rows)` sets a step's rows, `environment` is what a step's run needs to reach
 * it, and `requests()` lists what each call sent, its lines split.
 * @param {string} dir
 */
export function standInDoor(dir) {
  writeFileSync(join(dir, 'ssh'), STAND_IN);
  chmodSync(join(dir, 'ssh'), 0o755);
  writeFileSync(join(dir, 'requests'), '');
  writeFileSync(join(dir, 'logins'), '');
  return {
    answer(step, rows) {
      writeFileSync(join(dir, `${step}.json`), JSON.stringify([{ results: rows, success: true, meta: {} }]));
    },
    environment: {
      PATH: `${dir}${delimiter}${process.env.PATH}`,
      DOOR_DIR: dir,
      DOOR_KEY: 'a stand-in key',
      BOX_HOST: 'live.example',
      BOX_HOST_KEY: 'ssh-ed25519 AAAAstandin',
    },
    requests() {
      const text = existsSync(join(dir, 'requests')) ? readFileSync(join(dir, 'requests'), 'utf8') : '';
      return text
        .split('--\n')
        .filter(Boolean)
        .map((request) => request.split('\n').filter(Boolean));
    },
    logins() {
      return readFileSync(join(dir, 'logins'), 'utf8').split('\n').filter(Boolean);
    },
    clear() {
      writeFileSync(join(dir, 'requests'), '');
      writeFileSync(join(dir, 'logins'), '');
    },
  };
}
