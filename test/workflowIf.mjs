// A workflow job's `if:` run the way GitHub runs it, so a pin on a deploy's gate tries the gate on each case rather than
// reading its text. It knows what the gates here use: `needs.<job>.result`, `needs.<job>.outputs.<name>`,
// `inputs.<name>`, `github.event_name`, `cancelled()`, `==`, `!=`, `>=`, `<=`, `>`, `<`, `&&`, `||`, `!`, brackets,
// quoted strings and numbers. Anything else throws, so a pin never passes on an expression it could not read.

const TOKEN =
  /\s*(needs\.[\w-]+\.result|needs\.[\w-]+\.outputs\.[\w-]+|inputs\.[\w-]+|github\.event_name|cancelled\(\)|'[^']*'|\d+|==|!=|>=|<=|&&|\|\||[!()<>])/y;
const STATUS_FUNCTION = /\b(?:success|failure|cancelled|always)\(\)/;

/** A job's text under `jobs:` (a key two spaces in), up to the next job. */
function jobBody(workflow, job) {
  const start = workflow.indexOf(`\n  ${job}:\n`);
  if (start < 0) throw new Error(`no job named ${job}`);
  const next = workflow.slice(start + 1).search(/\n {2}[\w-]+:\n/);
  return next < 0 ? workflow.slice(start) : workflow.slice(start, start + 1 + next);
}

/** The `if:` of a job, or '' for a job that has none. */
export function jobIf(workflow, job) {
  const line = /\n {4}if: (.+)\n/.exec(jobBody(workflow, job));
  return line ? line[1].trim() : '';
}

/** The job's needs as its `needs:` line lists them. */
export function jobNeeds(workflow, job) {
  const line = /\n {4}needs: (.+)\n/.exec(jobBody(workflow, job));
  if (!line) return [];
  return line[1].replace(/^\[|\]$/g, '').split(',').map((name) => name.trim()).filter(Boolean);
}

/**
 * Whether a job with this `if:` runs. `needs` maps each job it needs to `{ result, outputs }`; a skipped job's outputs
 * read as ''. `ancestors` maps the jobs further up its chain, which its needs need, to `{ result }`. An `if:` with no
 * status function runs only when every need and every ancestor passed and the run was not cancelled, as on GitHub:
 * a job skipped anywhere up the chain skips it, even past a need that ran. An empty `if:` is that alone.
 * @param {string} expression
 * @param {{needs?: Record<string, {result: string, outputs?: Record<string, string>}>,
 *   ancestors?: Record<string, {result: string}>, inputs?: Record<string, unknown>, event?: string,
 *   cancelled?: boolean}} context
 */
export function runsIf(expression, { needs = {}, ancestors = {}, inputs = {}, event = 'push', cancelled = false } = {}) {
  const bare = expression.replace(/^\$\{\{\s*/, '').replace(/\s*\}\}$/, '');
  const need = (name) => {
    if (!(name in needs)) throw new Error(`the case gives no result for needs.${name}`);
    return needs[name];
  };
  let source = '';
  TOKEN.lastIndex = 0;
  while (TOKEN.lastIndex < bare.length) {
    const at = TOKEN.lastIndex;
    const match = TOKEN.exec(bare);
    if (!match) {
      if (!bare.slice(at).trim()) break;
      throw new Error(`cannot read "${bare.slice(at)}" in ${expression}`);
    }
    const token = match[1];
    let part;
    if (token.startsWith('needs.')) {
      const [, name, field, output] = token.split('.');
      part = field === 'result' ? JSON.stringify(need(name).result) : JSON.stringify(need(name).outputs?.[output] ?? '');
    } else if (token.startsWith('inputs.')) part = JSON.stringify(inputs[token.slice('inputs.'.length)] ?? null);
    else if (token === 'github.event_name') part = JSON.stringify(event);
    else if (token === 'cancelled()') part = String(cancelled);
    else if (token.startsWith("'")) part = JSON.stringify(token.slice(1, -1));
    else part = token;
    source += `${part} `;
  }
  const passed = Boolean(source.trim() ? new Function(`return (${source});`)() : true);
  if (STATUS_FUNCTION.test(bare)) return passed;
  const chainPassed = [...Object.values(needs), ...Object.values(ancestors)].every((job) => job.result === 'success');
  return !cancelled && chainPassed && passed;
}
