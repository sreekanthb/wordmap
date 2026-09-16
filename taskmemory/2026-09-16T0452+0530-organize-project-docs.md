# Task

Move the root-level WordMap Markdown specifications into a dedicated documentation directory while keeping `AGENTS.md` at the repository root.

# What changed

- Created `docs/`.
- Moved all eleven root-level Markdown documents except `AGENTS.md` into `docs/`.
- Updated repository instruction paths to point to `docs/README.md` and `docs/PRODUCT_SPEC.md`.
- Updated documentation references to the root `AGENTS.md` file.
- Left timestamped task-memory records in `taskmemory/`.

# Decisions

- `AGENTS.md` remains at the root so repository agents discover it automatically.
- Historical task-memory references were not rewritten because they describe the paths that existed when those tasks were completed.

# Files changed

- `AGENTS.md`
- `docs/*.md`
- `taskmemory/2026-09-16T0452+0530-organize-project-docs.md`

# Validation performed

- Confirmed `AGENTS.md` is the only root-level Markdown file.
- Confirmed all eleven specification/handoff documents are present in `docs/`.
- Checked current instruction and documentation references after the move.

# Known issues

- None.

# Next useful task

Resume visual inspection of the Semantic Compass and the indexed Open English WordNet import.
