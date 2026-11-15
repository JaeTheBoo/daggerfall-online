// @ts-check
// The panel's one way to make an element: a tag, its attributes and its children, every child set as a node or as
// text, never as markup.

/**
 * @param {string} tag @param {Record<string, string>} [attrs] @param {Array<Node | string>} [children]
 * @returns {HTMLElement}
 */
export function element(tag, attrs = {}, children = []) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(attrs)) node.setAttribute(name, value);
  for (const child of children) node.append(child);
  return node;
}
