# Task

Create a root README with installation and running instructions for macOS, Linux, and Windows.

# What changed

- Added a root `README.md` explaining WordMap and its runtime architecture.
- Documented prerequisite installation for macOS, Debian/Ubuntu, Fedora, and Windows.
- Added clone, development-server, optional WordNet import, and release-build instructions.
- Documented runtime environment variables, development checks, troubleshooting, and links to the detailed project documentation.

# Decisions

- Kept the default setup focused on the fixture-backed demo because it runs without a corpus import.
- Documented the bundled WordNet import as an optional next step and pointed semantic mapping operators to the existing runbook.
- Used rustup as the cross-platform Rust installation path and documented the native build tools required by bundled SQLite.
- Used a placeholder repository URL because this working copy has no configured Git remote.

# Files changed

- `README.md`
- `taskmemory/2026-09-19T1554+0530-cross-platform-readme.md`

# Validation performed

- `cargo test --quiet` (23 passed)
- `cargo fmt --check`
- Initialized a fresh temporary database with `cargo run --quiet -- coverage` (24 fixture words and 25 senses reported).
- Reviewed the rendered Markdown source and checked the documented commands against the application CLI and configuration code.

# Known issues

- A live HTTP smoke test could not bind a local socket in the restricted execution sandbox; the existing API test suite passed.
- Windows and Linux installation steps were not executed on those operating systems in this macOS workspace.

# Next useful task

- Follow the README on a fresh Windows or Linux machine and adjust any platform-specific prerequisite wording discovered during the clean install.
