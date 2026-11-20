// The escort faces column on the game's renderer: a fixed NPC's painted face (FACES.CIF #5, the 48x48 special), a Breton
// man's head (FACE00I0.CIF #3) and a Redguard woman's (FACE11I0.CIF #2), at the 960x600 HUD scale.
import { canvasWindow } from './intro-canvas.js';
import { getBytes } from '/src/scenes/dataSource.js';
import { DFPalette } from '/src/formats/dfPalette.js';
import { initEscortFaces, restoreEscortFacesSaveData, drawEscortFaces, _escortFaces } from '/src/ui/hud/hudEscortFaces.js';

const face = (questUID, targetRace, gender, faceIndex, factionFaceIndex) => ({
  questUID, targetPerson: `p${questUID}`, targetFoe: null, targetRace, gender, isChild: false, faceIndex, factionFaceIndex,
});

export async function mount() {
  await canvasWindow(async (renderer) => {
    const palette = new DFPalette();
    palette.load(await getBytes('ART_PAL.COL'), 'ART_PAL.COL');
    initEscortFaces({ fetchBytes: getBytes, palette, renderer, getFactionData: () => null });
    restoreEscortFacesSaveData([face(1, 1, 0, 0, 5), face(2, 1, 0, 3, -1), face(3, 2, 1, 2, -1)]);
    // the art loads behind a promise: give it a moment before the frames are drawn
    for (let i = 0; i < 50 && _escortFaces().length !== 3; i++) await new Promise((r) => setTimeout(r, 20));
    await new Promise((r) => setTimeout(r, 300));
    return { draw: (r, canvas) => drawEscortFaces(r, canvas) };
  });
}
