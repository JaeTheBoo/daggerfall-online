// @ts-check
// The shapes a setting's words take on the staff page's Settings tab: on or off, a few words each with what it does,
// free text with examples, and a secret. The settings the page changes at a restart (restartSettings.js) and the ones
// it only shows (shownSettings.js) are both made of these.

/** Values with what each does, as the page lists them. @param {Array<[string, string]>} pairs */
export const optionsOf = (pairs) => pairs.map(([value, words]) => ({ value, words }));

/** An on-or-off setting. @param {string} on what on does @param {string} off what off does */
export const onOff = (on, off) => ({ kind: /** @type {'choice'} */ ('choice'), choices: ['on', 'off'], values: 'on or off', options: optionsOf([['on', on], ['off', off]]) });

/** A setting of a few words, each with what it does. @param {Array<[string, string]>} pairs */
export const choiceOf = (pairs) => ({
  kind: /** @type {'choice'} */ ('choice'),
  choices: pairs.map(([value]) => value),
  values: pairs.map(([value]) => value).join(', '),
  options: optionsOf(pairs),
});

/**
 * A setting of free text: what it takes, and examples, each with what it does.
 * @param {string} values @param {Array<[string, string]>} [examples]
 */
export const textOf = (values, examples = []) => ({ kind: /** @type {'text'} */ ('text'), values, options: optionsOf(examples) });

/** A secret: the page shows only whether it is set. */
export const secretOf = () => ({ kind: /** @type {'text'} */ ('text'), secret: true, values: 'A secret. The page shows only whether it is set.', options: [] });

/**
 * A setting the page shows and never changes. Its value is read where the first of `servers` reads it. A secret's
 * value never leaves the box or the service. `supervisor` marks one the account service's supervisor reads, which
 * the service's own environment never holds, so only the box's settings door can read it.
 * @typedef {{ name: string, servers: Array<'accounts'|'relay'|'gs'>, kind: 'choice'|'text', choices?: string[],
 *   values: string, options: Array<{ value: string, words: string }>, words: string, unset: string,
 *   secret?: boolean, supervisor?: boolean }} ShownSetting
 */
