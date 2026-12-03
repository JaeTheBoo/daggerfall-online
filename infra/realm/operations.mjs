// The steps of the hand-run operations that live's operation door runs (operation-door.sh). Each step names the
// tested tool that writes its statement and the inputs that tool takes. The statement goes to the account store's own
// D1 port, the one the service's worker processes reach the database by, so nothing opens the database file beside the
// service. The answer prints as `wrangler d1 execute --json` printed it, so a workflow reads it as it read D1's.
//   node infra/realm/operations.mjs --realm REALM OPERATION STEP    the step's inputs come from the environment, by name
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { isMain } from '../../tools/lib/isMain.mjs';

const APP = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
/** Where each realm's folder is on a box (realm-stack.sh REALM_DIR). */
const REALMS_FOLDER = '/srv/dfo';
/** How long the store may take over one step's statements. */
const ANSWER_TIMEOUT_MS = 60_000;

/**
 * Each operation's steps: the inputs a step reads, by their environment names, and the tool's command line that prints
 * its statement. The door's own table (operation-door.sh) names the same steps and inputs.
 */
export const OPERATIONS = Object.freeze({
  'account-recovery': {
    reissue: {
      names: ['HANDLE', 'HASH'],
      tool: (inputs) => ['tools/reissueRecoveryCode.mjs', '--sql', inputs.HANDLE, inputs.HASH],
    },
  },
  'guild-grant': {
    look: { names: ['GUILD'], tool: (inputs) => ['tools/grantGuildGold.mjs', '--look', inputs.GUILD] },
    grant: {
      names: ['GUILD', 'GOLD'],
      tool: (inputs) => ['tools/grantGuildGold.mjs', '--sql', inputs.GUILD, inputs.GOLD],
    },
  },
  'server-post': {
    look: {
      names: ['HANDLES', 'BATCH'],
      tool: (inputs) => ['tools/sendServerPost.mjs', '--look', inputs.HANDLES, inputs.BATCH],
    },
    send: {
      names: ['HANDLES', 'BATCH', 'ITEM', 'SUBJECT', 'MESSAGE'],
      tool: (inputs) => [
        'tools/sendServerPost.mjs',
        '--sql',
        inputs.HANDLES,
        inputs.BATCH,
        inputs.ITEM,
        inputs.SUBJECT,
        inputs.MESSAGE,
      ],
    },
  },
  'sd-clears': {
    list: { names: [], tool: () => ['tools/sdClears.mjs', '--list'] },
    names: { names: ['SLOT'], tool: (inputs) => ['tools/sdClears.mjs', '--names', inputs.SLOT] },
  },
});

/**
 * The step an operation and a step's name find, and its inputs read from `environment`: every name the step reads and
 * no other. A name it does not know throws.
 * @param {string} operation @param {string} step @param {Record<string, string | undefined>} environment
 */
export function stepOf(operation, step, environment) {
  const steps = Object.hasOwn(OPERATIONS, operation) ? OPERATIONS[operation] : null;
  const known = steps && Object.hasOwn(steps, step) ? steps[step] : null;
  if (!known) throw new Error(`no operation step is named ${operation} ${step}`);
  /** @type {Record<string, string>} */
  const inputs = {};
  for (const name of known.names) {
    const value = environment[name];
    if (typeof value !== 'string') throw new Error(`the ${operation} ${step} step needs ${name}`);
    inputs[name] = value;
  }
  return { command: known.tool(inputs), inputs };
}

/**
 * The statements in SQL text, split at each semicolon outside a quoted string, a quoted name or a comment. A doubled
 * quote inside a string reads as two strings side by side, which splits the same.
 * @param {string} sqlText
 */
export function splitStatements(sqlText) {
  const statements = [];
  let start = 0;
  let index = 0;
  while (index < sqlText.length) {
    const character = sqlText[index];
    if (character === "'" || character === '"' || character === '`') {
      const close = sqlText.indexOf(character, index + 1);
      if (close < 0) throw new Error('the SQL ends inside a quoted string');
      index = close + 1;
    } else if (sqlText.startsWith('--', index)) {
      const end = sqlText.indexOf('\n', index);
      index = end < 0 ? sqlText.length : end + 1;
    } else if (sqlText.startsWith('/*', index)) {
      const end = sqlText.indexOf('*/', index + 2);
      if (end < 0) throw new Error('the SQL ends inside a comment');
      index = end + 2;
    } else {
      if (character === ';') {
        statements.push(sqlText.slice(start, index + 1));
        start = index + 1;
      }
      index += 1;
    }
  }
  statements.push(sqlText.slice(start));
  const spoken = (statement) => statement.replace(/--.*$/gm, '').replace(/[\s;]/g, '').length > 0;
  return statements.map((statement) => statement.trim()).filter(spoken);
}

/**
 * The account store's D1 port for a realm, from the account service's run folder (infra/accounts/run.mjs writes
 * procs.json there). A service that runs without a store process has no such port.
 * @param {string} realm @param {(path: string) => string} read
 */
export function storePort(realm, read = (path) => readFileSync(path, 'utf8')) {
  const path = join(REALMS_FOLDER, realm, 'run', 'accounts', 'procs.json').replace(/\\/g, '/');
  let processes;
  try {
    processes = JSON.parse(read(path));
  } catch {
    throw new Error(`the account service has not run here: there is no ${path}`);
  }
  const port = processes?.store?.d1?.DB;
  if (!Number.isInteger(port)) throw new Error('the account service runs with no store process here, so its database has no port');
  return port;
}

/**
 * The store's answer to the statements, one result for each in order, as wrangler's `d1 execute --json` printed it.
 * The store runs them in one transaction, so a refusal writes none of them.
 * @param {number} port @param {string[]} statements @param {typeof fetch} fetcher
 */
export async function askStore(port, statements, fetcher = fetch) {
  const response = await fetcher(`http://127.0.0.1:${port}/query?resultsFormat=ARRAY_OF_OBJECTS`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(statements.map((sql) => ({ sql, params: [] }))),
    signal: AbortSignal.timeout(ANSWER_TIMEOUT_MS),
  });
  const text = await response.text();
  let answer;
  try {
    answer = JSON.parse(text);
  } catch {
    throw new Error(`the store answered ${response.status} with no JSON`);
  }
  if (!response.ok || !Array.isArray(answer)) {
    throw new Error(`the database refused the statement: ${answer?.error ?? `status ${response.status}`}`);
  }
  return answer;
}

/**
 * Runs one step: the tool prints the statement for the inputs, and the store answers it. A tool refuses an input that
 * is not its shape with its own words, and then nothing reaches the store.
 * @param {{ realm: string, operation: string, step: string, environment: Record<string, string | undefined>,
 *   runTool?: (command: string[]) => string, read?: (path: string) => string, fetcher?: typeof fetch }} request
 */
export async function runStep({ realm, operation, step, environment, runTool = runToolHere, read, fetcher }) {
  if (!/^[a-z]+$/.test(realm)) throw new Error(`${realm} is not a realm's name`);
  const { command } = stepOf(operation, step, environment);
  const statements = splitStatements(runTool(command));
  if (statements.length === 0) throw new Error('the tool wrote no statement');
  return askStore(storePort(realm, read), statements, fetcher);
}

/** The tool's statement, from this checkout. @param {string[]} command */
function runToolHere(command) {
  try {
    return execFileSync(process.execPath, command, {
      cwd: APP,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'inherit'],
    });
  } catch {
    throw new Error('the tool refused the inputs');
  }
}

if (isMain(import.meta.url)) {
  const [flag, realm, operation, step] = process.argv.slice(2);
  if (flag !== '--realm' || !realm || !operation || !step) {
    console.error('usage: node infra/realm/operations.mjs --realm REALM OPERATION STEP');
    process.exit(2);
  }
  runStep({ realm, operation, step, environment: process.env })
    .then((answer) => process.stdout.write(`${JSON.stringify(answer)}\n`))
    .catch((error) => {
      console.error(error instanceof Error ? error.message : String(error));
      process.exitCode = 1;
    });
}
