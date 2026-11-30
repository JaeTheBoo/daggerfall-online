// The Settings tab's view models: how each setting is drawn and edited, what its row says it holds, and what a typed
// value is before it is sent. Pure: nothing here touches the document, the network or the clock. The service checks
// every value again by the setting's own law, so a value this lets through may still be refused in its words.

/** The input a setting's kind draws. */
export const INPUT_OF_KIND = Object.freeze({ switch: 'select', choice: 'select', text: 'text', json: 'json', limit: 'limit', fixed: 'none' });

/** What a group's state says in place of its rows' values, or '' when the group answered. */
export function groupStateWords(group) {
  if (group?.state === 'missing') return 'The relay did not answer, so its settings cannot be read or changed now.';
  if (group?.state === 'old') return 'The relay is a version behind and cannot read these settings yet.';
  return '';
}

/** Where a setting's value comes from, in words. @param {any} setting */
export function heldWords(setting) {
  if (setting?.system === 'fixed') return setting.value == null ? `in the ${setting.where}'s own config` : 'read at start';
  if (setting?.system === 'relay') {
    if (setting.held) return 'set on the relay';
    return setting.fromVar ? 'from its var' : 'unset';
  }
  if (setting?.held) return setting.by ? `set by ${setting.by}` : 'set';
  return setting?.system === 'limits' ? 'no limit' : 'the first setting';
}

/** A setting's value shown as a line. @param {any} setting */
export function valueWords(setting) {
  const value = setting?.value;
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
  if (!setting?.editable) return { ok: false, why: 'This setting is read at start and cannot change here.' };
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
  return { words: `${setting.key} is saved.`, warn: false };
}

/** The hover card's lines: what the setting controls, then its valid values. @param {any} setting */
export const tipLines = (setting) => [setting?.words ?? '', setting?.values ? `Valid: ${setting.values}` : ''].filter(Boolean);
