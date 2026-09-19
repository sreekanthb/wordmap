# Task

Add a single Windows PowerShell script for installing WordMap's Rust and native build dependencies, and provide copy-paste instructions in the root README.

# What changed

- Created `bin/setup-wordmap-windows.ps1`.
- Added automatic Windows setup commands directly under the README's Windows installation section.
- Retained the manual Windows setup instructions as a fallback.
- The script installs Git, Microsoft C++ Build Tools with the desktop C++ workload, and the stable Rust MSVC toolchain appropriate for the machine architecture.
- The script updates the current session path, verifies the installed commands, and reports the commands needed to run WordMap.

# Decisions

- Require an elevated PowerShell session because Microsoft C++ Build Tools require administrative installation.
- Use Windows Package Manager for Git and Build Tools, and the official architecture-specific rustup installer for Rust.
- Limit execution-policy changes in the documented command to the current PowerShell process.
- Keep installation automated but preserve explicit errors for missing `winget`, unsupported architectures, and failed installers.

# Files changed

- `bin/setup-wordmap-windows.ps1`
- `README.md`
- `taskmemory/2026-09-19T1602+0530-windows-bootstrap-script.md`

# Validation performed

- `cargo test --quiet` (23 passed)
- `cargo fmt --check`
- `python3 -m unittest discover -s tests` (6 passed)
- `node --check web/app.js`
- Scanned the working tree for accidentally embedded API credentials; only environment-variable references were found.
- Reviewed the PowerShell script statically for control flow, quoting, architecture selection, installer arguments, and path updates.

# Known issues

- PowerShell is not installed in the macOS development environment, so the setup script could not be parsed or executed with PowerShell locally.
- Installing Git and Build Tools requires internet access, `winget`, administrative privileges, and potentially a Windows restart.

# Next useful task

- Execute `bin/setup-wordmap-windows.ps1` on clean x64 and ARM64 Windows machines and record any installer-specific adjustments.
