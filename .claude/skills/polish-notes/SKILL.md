---
name: polish-notes
description: Polish a draft section of LEARNING.md by proposing a rewrite in the document's style and precise Rust language. Use when I ask to polish a section.
---

# Polish notes

Propose a polished version of one draft section of `LEARNING.md`. I apply what I want myself, so leave the file untouched and end with the proposal.

## 1. Find the draft

- The section I name (e.g. "#26"), otherwise the section(s) changed in `git diff HEAD -- LEARNING.md`, otherwise the last section.
- Read the whole `LEARNING.md`: it is the style reference.

## 2. Check every line of the draft against every rule

### Consistency

Match the conventions of the rest of the document. These are easy to miss:

- The heading `## N - Topic` names the topic, not the video title.
- Structure over prose: a short intro line, then a table, bullet list or code block.
- Code comments say what happens (`// works`, `// compile error: ...`, `// can panic at runtime`), with the working and failing case in one block.
- Tables for comparisons.
- Refer to an earlier section instead of repeating it.
- Names in the prose match the code.
- Typos and grammar.

### Rust-book precision

Name exactly *what* happens to *which* thing: a value, a variable, a type, ownership, the stack part, the heap data. Common slips so far:

- Ownership moves; the heap data stays in place (the stack part is copied, the old variable invalidated).
- Move vs. `.clone()` (deep copy) vs. `Copy`.
- Types implement traits; variables own values.
- Stack vs. heap vs. read-only memory; "known size" is not "lives entirely on the stack".
- Compile error vs. runtime panic vs. undefined behavior.
- Bytes vs. characters.
- Guarantees vs. implementation details.

## 3. Scope

The proposal covers what the draft covers. When an essential piece is missing (e.g. the *why* behind a rule), add it and flag it as added. Other related facts go in the optional list, outside the proposal.

## 4. Output

1. **Issues**, grouped by consistency / precision / typos, with the reason for each precision fix.
2. **Proposal**: the complete section in a `markdown` fence of four backticks (so the inner `rust` blocks survive).
3. **Changes**: what changed and why.
4. **Optional**: related facts to add later.
