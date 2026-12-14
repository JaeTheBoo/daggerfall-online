// @ts-check
// Reading the gathering host's Overworld marks (src/scenes/gatherHost.js overworldGroups): a node marked on its own
// wears `gather:one:<node key>`, a profession's group on a pixel `gather:<px>,<py>:<profession>` and its count.

/** The key a node marked on its own begins with. */
const SINGLE_KEY = 'gather:one:';

/**
 * The marks split into the nodes marked on their own and the profession groups.
 * @param {Array<{ key: string }>} marks
 */
export function splitOverworldMarks(marks) {
  return {
    singles: marks.filter((mark) => mark.key.startsWith(SINGLE_KEY)),
    groups: marks.filter((mark) => !mark.key.startsWith(SINGLE_KEY)),
  };
}

/**
 * Whether `mark` is `node`'s own mark.
 * @param {{ key: string }} mark @param {{ key: string }} node
 */
export const marksNode = (mark, node) => mark.key === `${SINGLE_KEY}${node.key}`;

/**
 * A group mark's count ("Mining ×6" answers 6).
 * @param {{ label: string }} mark
 */
export const groupCount = (mark) => Number(/×(\d+)$/.exec(mark.label)?.[1] ?? NaN);

/**
 * How many of a pixel's `nodes` of `profession` the marks show: those marked on their own, and its group's count.
 * @param {Array<{ key: string, label: string }>} marks @param {Array<{ key: string }>} nodes
 * @param {number} px @param {number} py @param {string} profession
 */
export function nodesShown(marks, nodes, px, py, profession) {
  const { singles, groups } = splitOverworldMarks(marks);
  const group = groups.find((mark) => mark.key === `gather:${px},${py}:${profession}`);
  const alone = nodes.filter((node) => singles.some((mark) => marksNode(mark, node))).length;
  return (group ? groupCount(group) : 0) + alone;
}
