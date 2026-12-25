---
name: phase-executor
description: Execute one development phase of qouffa-aid cleanly with minimal tokens and zero scope creep.
---
# Phase Executor Workflow

1. Read `AGENTS.md` and only the docs/skills listed in the phase prompt.
2. Check existing files in the repo before creating/editing anything.
3. Implement strictly the tasks in the current phase — **do not** jump ahead to later phases.
4. Keep existing working code intact; prefer targeted edits over full rewrites.
5. Verify with `npm run build` (and `cargo check` if `src-tauri/` changed).
6. Output a short summary (≤ 8 lines): what was done, verification result, and any item needing user input.
