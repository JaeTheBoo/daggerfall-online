// Whether this page is the dev server's. Written as Vite reads it, `import.meta.env`, so the dev server injects it and
// a build bakes it to false; it stays out of the type check, which has no type for Vite's env.
export const VISTA_DEV = import.meta.env?.DEV === true;
