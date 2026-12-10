---
name: js-code-standards
description: The standard every line of JavaScript in Daggerfall Online follows - clean, precise, documented, readable code with descriptive names, and shared logic in one common module. Use before writing, editing or reviewing any .js or .mjs file (game code, server code, tools or tests), and hand it to any subagent that writes code.
---

# JavaScript standard

The owner's rule for all JS here, now and in future: follow JavaScript's best practices, and write clean, precise
code that is well documented and easy for a person to read.

## Names

- Full, descriptive names for every variable, parameter, callback argument, function and module: `event`, not `ev`;
  `fight`, not `f`; `unrewardedAccount`, not `nr`. A reader should know what a name holds without reading its code.
- The only short names allowed are the ones in `bible/01-Overview/Glossary.md` "Short names code may use" (loop
  counters, coordinates, `id`, `e` for an event or error, and the rest of that list), used only for what it says.
- A function is named for what it does or answers (`stopRecords`, `carriageFare`); a boolean reads as a question
  (`isOpen`, `hasCarriageGate`).
- When you rewrite a line that holds a cryptic name, give it a clear one. Leave untouched code alone.
- Wire and stored field names are a protocol: keep them, name the code around them clearly, and name the field in a
  comment.

## Clean and precise

- One job per function; return early; `const` over `let`; no `var`; strict equality; ES modules.
- No magic numbers: a named constant with a one-line reason.
- Do not edit inputs you were handed: answer a new object.
- No dead code, no commented-out code, no unused imports or exports.
- `// @ts-check` on new files; JSDoc types on exported functions.

## Documented

- JSDoc on every exported function and constant: what it does or holds, its parameters, what it answers.
- Comments say why, not what. At most 8 lines a block (the PLAIN-TEXT gate counts `// @ts-check` too). No history,
  ticket tags, dates, quotes or bible pointers (HISTORY-OUT).
- Player text goes through `t('dotted.key', 'English')`: at most 40 words a string and 25 a sentence.

## Shared, never repeated

- Functionality two systems need lives in one common module that both import. Never copy it into each.
- Before writing a helper, search `src/` for one that already does it (coordinates, geometry, records, text) and reuse
  or extend that one.
- When new code repeats logic another system has, move the logic into a shared module beside its closest home
  (`src/world/`, `src/systems/`, `src/formats/`), point both systems at it, and test it there.
- Tests share helpers too: repeated fakes or geometry go in a `test/*.mjs` helper module.
- One DFU member, one export (Port-Doctrine).
- Hosts do not grow (HOST-SPLIT): new behaviour goes in a module the host wires.

## Before you call it done

- Read your own diff for unclear names, missing JSDoc and logic that already exists elsewhere.
- `tools/shortNames.mjs` catches some short names, not all: passing it is not proof.
- Run `npm run lint`, `npm run types`, `npm run gates` and the tests of every file you changed.
