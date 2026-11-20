// The Plus how-many field alone, its row at (40, 40), "3" typed of 12. The Rust example draws the same on a sheet.
import { injectEnhancedStyle } from '/src/ui/enhanced/enhancedStyle.js';
import { howManyField } from '/src/ui/howManyField.js';

export async function mount() {
  injectEnhancedStyle(document);
  const el = howManyField({ max: 12, text: '3', onInput: () => {} });
  el.style.cssText = 'position:fixed;left:40px;top:40px';
  document.body.appendChild(el);
  await document.fonts?.ready;
}
