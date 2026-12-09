// The Settings tab's view models: how each setting is drawn and edited, what its row says it holds, what a typed value
// is before it is sent, and what a restart asks first. Pure: nothing here touches the document, the network or the
// clock. The service checks every value again by the setting's own law, so a value this lets through may be refused.

/** The input a setting's kind draws. */
export const INPUT_OF_KIND = Object.freeze({ switch: 'select', choice: 'select', text: 'text', json: 'json', limit: 'limit' });

/** What a group's state says in place of its rows' values, or '' when the group answered. */
export function groupStateWords(group) {
  if (group?.state === 'missing') return 'The relay did not answer, so its settings cannot be read or changed now.';
  if (group?.state === 'old') return 'The relay is a version behind and cannot read these settings yet.';
  if (group?.state === 'restarting') return 'The servers are restarting for the last save. These settings can change again once they are back.';
  if (group?.state === 'unread') return "The box's settings door did not answer, or this box has none, so these values cannot be read here.";
  if (group?.state === 'unset') return 'No loot rates are set, so online loot has no level gate. Set them below.';
  return '';
}

/** Whether a group's state is a fault to fix now, drawn in red. */
export const groupStateBad = (group) => group?.state === 'unset';

/** Where a setting's value comes from, in words. @param {any} setting */
export function heldWords(setting) {
  if (setting?.system === 'shown') return `${setting.where}, read at start`;
  if (setting?.system === 'restart') {
    const from = setting.held ? "set in the box's file" : "from the deploy's config";
    return `${from}, read at start`;
  }
  if (setting?.system === 'relay') {
    if (setting.held) return 'set on the relay';
    return setting.fromVar ? 'from its var' : 'unset';
  }
  if (setting?.held) return setting.by ? `set by ${setting.by}` : 'set';
  if (setting?.system === 'limits') return 'no limit';
  return setting?.system === 'loot' ? 'unset: nothing is gated' : 'the first setting';
}

/** What a shown setting's value says while this page cannot read it. */
export const NOT_READ_WORDS = 'not readable here';

/** A setting's value shown as a line. A secret says only whether it is set. @param {any} setting */
export function valueWords(setting) {
  const value = setting?.value;
  if (setting?.secret) return setting.isSet === true ? 'set (hidden)' : setting.isSet === false ? 'unset' : NOT_READ_WORDS;
  if (setting?.system === 'shown' && value === null) return NOT_READ_WORDS;
  if (setting?.kind === 'limit') return `amber ${value?.amber ?? '-'}, red ${value?.red ?? '-'}`;
  if (value == null || value === '') return 'unset';
  return typeof value === 'string' ? value : JSON.stringify(value);
}

/**
 * The text an input starts from: a select's or a field's value, a line of JSON spread over lines, or a limit's two
 * numbers. @param {any} setting
 */
export function draftOf(setting) {
  if (setting?.kind === 'limit') return { amber: setting.value?.amber == null ? '' : String(setting.value.amber), red: setting.value?.red == null ? '' : String(setting.value.red) };
  if (setting?.kind === 'json') {
    if (setting.value == null || setting.value === '') return '';
    if (typeof setting.value === 'string') {
      try {
        return JSON.stringify(JSON.parse(setting.value), null, 2);
      } catch {
        return setting.value;
      }
    }
    return JSON.stringify(setting.value, null, 2);
  }
  return setting?.value == null ? '' : String(setting.value);
}

/** A limit's line from its field: null when empty, a number 0 or more, else NaN. @param {string} text */
const limitLineOf = (text) => {
  const trimmed = String(text ?? '').trim();
  if (!trimmed) return null;
  const number = Number(trimmed);
  return Number.isFinite(number) && number >= 0 ? number : NaN;
};

/**
 * The value a draft sends, or why it cannot be sent: `{ ok: true, value }` or `{ ok: false, why }`. A relay setting
 * travels as words (a JSON line made compact), the realm's lines as JSON, a limit as its two numbers.
 * @param {any} setting @param {any} draft
 */
export function valueFromDraft(setting, draft) {
  if (!setting?.editable) return { ok: false, why: setting?.locked || 'This setting cannot change here.' };
  if (setting.kind === 'limit') {
    const amber = limitLineOf(draft?.amber);
    const red = limitLineOf(draft?.red);
    if (Number.isNaN(amber) || Number.isNaN(red)) return { ok: false, why: 'A limit is a number, 0 or more.' };
    if (amber != null && red != null && amber > red) return { ok: false, why: 'Amber must be no higher than red.' };
    return { ok: true, value: { amber, red } };
  }
  const text = String(draft ?? '').trim();
  if (setting.kind === 'json') {
    let parsed;
    try {
      parsed = JSON.parse(text);
    } catch {
      return { ok: false, why: 'This is not JSON.' };
    }
    if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) return { ok: false, why: 'This setting is a JSON object.' };
    return { ok: true, value: setting.system === 'relay' ? JSON.stringify(parsed) : parsed };
  }
  if (!text) return { ok: false, why: 'Type a value.' };
  if ((setting.kind === 'switch' || setting.kind === 'choice') && !(setting.choices ?? []).includes(text)) return { ok: false, why: `Pick one of ${(setting.choices ?? []).join(', ')}.` };
  return { ok: true, value: text };
}

/** Whether a draft says something other than what the setting holds now. @param {any} setting @param {any} draft */
export function draftChanged(setting, draft) {
  const now = draftOf(setting);
  if (setting?.kind === 'limit') return String(draft?.amber ?? '').trim() !== now.amber || String(draft?.red ?? '').trim() !== now.red;
  if (setting?.kind === 'json') {
    try {
      return JSON.stringify(JSON.parse(String(draft))) !== JSON.stringify(JSON.parse(now || 'null'));
    } catch {
      return true;
    }
  }
  return String(draft ?? '').trim() !== now;
}

/** Whether Save may be pressed: the draft changed and reads as a value. @param {any} setting @param {any} draft */
export const saveable = (setting, draft) => !!setting?.editable && draftChanged(setting, draft) && valueFromDraft(setting, draft).ok;

/** The words the status line says after a Save, from the service's answer. @param {any} setting @param {any} answer */
export function savedWords(setting, answer) {
  if (answer?.data?.ok === false && typeof answer.data.refused === 'string') return { words: answer.data.refused, warn: true };
  if (!answer?.ok) return null;
  if (setting?.kind === 'limit') return { words: `${setting.key}: the new limits stand.`, warn: false };
  if (setting?.system === 'relay' && answer.data?.value === '') return { words: `${setting.key} is back to its var.`, warn: false };
  if (setting?.restart) {
    const done = answer.data?.value === null ? `${setting.key} is back to the deploy's word.` : `${setting.key} is saved.`;
    return { words: `${done} Restarting ${serversWords(setting)} now.`, warn: false };
  }
  return { words: `${setting.key} is saved.`, warn: false };
}

/** The kinds whose value is one word of a list, so the row can mark which word stands now. */
const ONE_WORD_KINDS = Object.freeze(['switch', 'choice']);

/**
 * The lines under a setting: each value with what it does, then what it does while unset. `current` marks the line
 * that stands now, for a setting whose value is one word of its list.
 * @param {any} setting @returns {Array<{ value: string, words: string, current: boolean }>}
 */
export function valueLines(setting) {
  const options = Array.isArray(setting?.options) ? setting.options : [];
  const now = currentWord(setting);
  const lines = options.map((option) => ({ value: String(option.value), words: String(option.words), current: now !== null && now === String(option.value) }));
  if (setting?.unset) lines.push({ value: 'unset', words: String(setting.unset), current: now === '' });
  return lines;
}

/**
 * The word that stands now, for marking its line: a one-word setting's value, a restart or shown setting's value, ''
 * for unset, or null where no line can be marked (free text, a secret that is set, a value this page cannot read).
 * @param {any} setting
 */
function currentWord(setting) {
  if (setting?.system === 'shown') {
    if (setting.secret) return setting.isSet === false ? '' : null;
    return typeof setting.value === 'string' ? setting.value : null;
  }
  return ONE_WORD_KINDS.includes(setting?.kind) || setting?.restart ? String(setting?.value ?? '') : null;
}

/**
 * The line under a setting that says what values it takes, or '': a secret says why its value is hidden, and a
 * setting of a few words shows them in its own lines instead.
 * @param {any} setting
 */
export function valuesLine(setting) {
  if (!setting?.values) return '';
  if (setting.secret) return setting.values;
  return setting.kind === 'switch' || setting.kind === 'choice' ? '' : `Valid: ${setting.values}`;
}

/** How long the tab asks for the settings again after a restart: a try every five seconds for three minutes. */
export const RESTART_WAIT = Object.freeze({ tries: 36, everyMs: 5_000 });

/** The servers a restart setting's save restarts, as words: "the relay and the game server". @param {any} setting */
export function serversWords(setting) {
  const names = (setting?.restart?.servers ?? []).map((/** @type {string} */ server) => `the ${server}`);
  return names.length < 2 ? names.join('') : `${names.slice(0, -1).join(', ')} and ${names.at(-1)}`;
}

/** The warning a restart setting shows before it is saved. @param {any} setting */
export const restartWarning = (setting) => [`This will restart the server: ${serversWords(setting)}.`, setting?.restart?.words ?? '', 'Save and restart?'].filter(Boolean).join(' ');

/** The status line once the service answers again after a restart. @param {any} setting */
export const restartedWords = (setting) => `${setting?.key} is saved, and ${serversWords(setting)} restarted.`;

/** Whether the box's door is still restarting servers for the last save, by the groups the service answered. @param {any[]} groups */
export const restartsRunning = (groups) => (groups ?? []).some((group) => group?.state === 'restarting');

/** What "Back to its var" asks before a relay setting is handed back. @param {any} setting */
export const backToVarWarning = (setting) =>
  `Hand ${setting?.key} back to its var? The relay runs ${setting?.fromVar ? `the var's value, ${setting.fromVar},` : 'it unset'} at once.`;
