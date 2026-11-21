// The spyglass at x4 holding a pirate sloop half made out, over the whole 960x600 window.
import { drawSpyglass } from '/src/ui/spyglassView.js';

export async function mount() {
  document.body.style.background = '#3a6f9a';
  const card = {
    title: 'The Gull', tone: 'pirate', sub: 'A sloop, flying no flag', study: 0.5,
    rows: [['Crew', 'about a dozen'], ['Cargo', 'low in the water']], hint: 'Hold the glass on her to learn more',
  };
  drawSpyglass({ card, zoom: 4 }, { keys: { glass: 'G' }, rect: { x: 0, y: 0, w: 960, h: 600 } });
  await document.fonts?.ready;
}
