// The front door's pages, pressed the way a player presses them. The two-question door keeps Settings, Overhauls,
// Replacements, Music, Screenshots and About in the Options plaque's list (src/ui/enhanced/footOptions.js), so the
// list is raised first; the classic door's rail shows its doors at once.

/**
 * Presses one of the front door's pages by its door class, raising the Options list first where the door has one.
 * @param {import('playwright').Page} page
 * @param {string} doorClass the page's door class, such as `door-settings`
 */
export async function pressFootPage(page, doorClass) {
  const options = page.locator('.px-foot .px-options');
  if ((await options.count()) > 0 && (await options.getAttribute('aria-expanded')) !== 'true') await options.click();
  await page.locator(`:is(.px-menu, .px-foot) .${doorClass}`).first().click();
}
