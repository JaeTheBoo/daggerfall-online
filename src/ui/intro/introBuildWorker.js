// The title screen's continent, built off the page's thread (introTamriel.js) and posted with its arrays transferred.
// Pure modules only - a worker has no DOM.
//
// Message in: {t: 'build'}. Messages out: {t: 'field', field}, or {t: 'error', message}.
import { buildTamrielField } from './introTamriel.js';

globalThis.onmessage = (event) => {
  if (event.data?.t !== 'build') return;
  try {
    const field = buildTamrielField();
    globalThis.postMessage({ t: 'field', field }, [field.rgba.buffer, field.border.buffer, field.province.buffer]);
  } catch (error) {
    globalThis.postMessage({ t: 'error', message: String(error?.message ?? error) });
  }
};
