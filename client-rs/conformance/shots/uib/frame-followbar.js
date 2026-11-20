// The staff follow bar while following Mira, over a black page.
import { createStaffFollowBar } from '/src/ui/staffFollowBar.js';

export async function mount() {
  document.body.style.cssText = 'margin:0;background:#000';
  createStaffFollowBar({ onUnlock() {} }).show({ following: true, name: 'Mira', seeing: true });
  await document.fonts.ready;
}
