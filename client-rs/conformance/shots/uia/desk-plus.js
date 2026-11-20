// Shared by the desk-* DOM mounts (not a shot of its own): the Plus skin's sheet and fonts on a black page, and a
// fixed full-window host to mount a window into.
import { PLUS_CSS } from '/src/ui/enhanced/enhancedPlusStyle.js';
import { injectEnhancedFonts } from '/src/ui/enhanced/enhancedStyle.js';

export function plusHost() {
  document.body.style.background = '#000';
  const style = document.createElement('style');
  style.textContent = PLUS_CSS;
  document.head.append(style);
  injectEnhancedFonts(document);
  const host = document.createElement('div');
  host.style.cssText = 'position:fixed;inset:0';
  document.body.append(host);
  return host;
}
