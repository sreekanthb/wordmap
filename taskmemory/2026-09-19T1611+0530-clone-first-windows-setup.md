# Task

Make the preferred Windows installation flow clone the public repository before launching the bundled PowerShell setup script.

# What changed

- Updated the Windows automatic setup instructions with a complete copy-paste sequence that clones `https://github.com/sreekanthb/wordmap.git`, enters the repository, and runs the setup script.
- Replaced the placeholder URL in the general source instructions with the real GitHub repository URL.
- Updated the PowerShell setup script to detect and reuse an existing Git installation instead of always invoking the package installer.

# Decisions

- Keep Git as the one explicit prerequisite for the clone-first Windows flow because the installer itself lives in the repository.
- Retain Git installation in the script as a fallback for users who obtained the repository as an archive.
- Continue requiring an elevated PowerShell window for the Microsoft C++ Build Tools installation.

# Files changed

- `README.md`
- `bin/setup-wordmap-windows.ps1`
- `taskmemory/2026-09-19T1611+0530-clone-first-windows-setup.md`

# Validation performed

- `cargo test --quiet` (23 passed)
- `cargo fmt --check`
- `git diff --check`
- Confirmed that the local `origin` remote matches `https://github.com/sreekanthb/wordmap.git`.
- Statically reviewed the updated PowerShell branch because PowerShell is unavailable in this macOS environment.

# Known issues

- The PowerShell setup script still requires execution testing on a clean Windows machine.
- A user without Git must install Git for Windows or obtain the repository as an archive before the bundled script is available.

# Next useful task

- Run the documented clone-first sequence in a fresh Windows virtual machine and confirm the complete install and `cargo run -- serve` flow.
