// The Tutorials pane (tutorialsPane.js) in a 900x560 window body, as the pause window's Tutorials tab holds it: the
// first page chosen, nothing read yet, popups on. The pane's own pages are systems/tutorialCatalogue.js's; the `panes`
// example draws the same first page and rail.
import { drawTutorialsPane, releaseTutorialsPane } from '/src/ui/tutorialsPane.js';
import { forgetTutorialsSeen, setTutorialPopups, TUTORIALS, TUTORIAL_GROUPS } from '/src/systems/tutorials.js';
import { injectEnhancedStyle, injectEnhancedFonts } from '/src/ui/enhanced/enhancedStyle.js';

export async function mount() {
  injectEnhancedStyle(document); // the Plus kit and its faces, as the game lays them at boot
  injectEnhancedFonts(document);
  document.body.style.background = '#000';
  forgetTutorialsSeen();
  setTutorialPopups(true);
  releaseTutorialsPane();
  const win = document.createElement('div');
  win.className = 'px-win';
  win.style.cssText = 'position:absolute;left:30px;top:20px;width:900px;height:560px;';
  const body = document.createElement('div');
  body.className = 'px-body';
  body.style.cssText = 'height:100%;';
  win.append(body);
  document.body.append(win);
  drawTutorialsPane(body);
  console.error(`tutorials ${TUTORIALS.length} groups ${TUTORIAL_GROUPS.map((g) => g.id).join(',')}`);
  await document.fonts?.ready;
}
