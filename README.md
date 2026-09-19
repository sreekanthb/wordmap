# VocabNav


The application is one Rust process with an embedded SQLite database and a plain HTML/CSS/JavaScript frontend.
It does not require Node.js, a separate database server, or a frontend build step.

## Requirements

- Git
- Rust 1.85 or newer (the project uses Rust 2024 edition)
- A C/C++ build toolchain, used to compile the bundled SQLite library
- A modern web browser

Use [rustup](https://www.rust-lang.org/tools/install) to install and update Rust. The default stable toolchain is sufficient.

## Install on macOS

Install Apple's command-line developer tools:

```sh
xcode-select --install
```

Install Rust with rustup:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Accept the default installation, then open a new Terminal window or load Cargo into the current shell:

```sh
source "$HOME/.cargo/env"
```

Verify the tools:

```sh
git --version
rustc --version
cargo --version
```

## Install on Linux

Install Git, curl, and native build tools. For Debian or Ubuntu:

```sh
sudo apt update
sudo apt install -y build-essential curl git pkg-config
```

For Fedora:

```sh
sudo dnf group install "Development Tools"
sudo dnf install curl git
```

Then install Rust with rustup:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

Accept the default stable toolchain and verify the installation:

```sh
git --version
rustc --version
cargo --version
```

For another distribution, install its Git, curl, C compiler, and linker packages before running rustup.

## Install on Windows

### Automatic setup

The repository includes a PowerShell setup script that installs Git, the Microsoft C++ Build Tools with the **Desktop development with C++** workload, and the stable Rust MSVC toolchain.

Install [Git for Windows](https://git-scm.com/download/win) first if `git --version` is not already available. Then open **PowerShell as Administrator** and copy and paste this complete sequence to clone WordMap and start its installer:

```powershell
git clone https://github.com/sreekanthb/wordmap.git
Set-Location .\wordmap
Set-ExecutionPolicy -Scope Process Bypass -Force
.\bin\setup-wordmap-windows.ps1
```

The script requires an internet connection and Windows Package Manager (`winget`). It may take several minutes because the C++ Build Tools are a large download. Restart Windows if the installer requests it, then open a new PowerShell window before running WordMap.

### Manual setup

1. Install [Git for Windows](https://git-scm.com/download/win).
2. Install the [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
   and select the **Desktop development with C++** workload. If it is not already installed, rustup may also offer to install this prerequisite automatically.
3. Download and run [`rustup-init.exe`](https://www.rust-lang.org/tools/install). Accept the default stable MSVC toolchain.
4. Open a new PowerShell window and verify the tools:

```powershell
git --version
rustc --version
cargo --version
```

## Get the source

Clone this repository and enter its root directory:

```sh
git clone https://github.com/sreekanthb/wordmap.git
cd wordmap
```

The commands are the same in macOS/Linux shells and Windows PowerShell.

## Run the application

From the repository root, run:

```sh
cargo run -- serve
```

The first run downloads and compiles the Rust dependencies, creates `wordmap.sqlite3`, applies the migrations, and loads deterministic demo data. Open:

<http://127.0.0.1:3000>

Try `anger`, `chair`, `bank`, or `perhaps` to explore the demo semantic maps. Stop the server with `Ctrl+C`. Later starts reuse the same database.

The program must normally be started from the repository root because it serves frontend assets from the relative `web/` directory.

### Import the full lexical source (optional)

The demo does not require an import. To add the bundled Open English WordNet lexical data, stop the server and run:

```sh
cargo run -- import-wordnet data/english-wordnet-2025.xml.gz
cargo run -- coverage
cargo run -- serve
```

The import expands lexical search and sense coverage. Generated directional enrichment is a separate, reviewed pipeline; see [the mapping runbook](docs/MAPPING_RUNBOOK.md) before operating it.

### Build and run a release binary

On macOS or Linux:

```sh
cargo build --release
./target/release/wordmap serve
```

On Windows PowerShell:

```powershell
cargo build --release
.\target\release\wordmap.exe serve
```

## Configuration

WordMap reads these optional environment variables:

| Variable | Default | Purpose |
| --- | --- | --- |
| `WORDMAP_ADDR` | `127.0.0.1:3000` | HTTP listen address and port |
| `WORDMAP_DB_PATH` | `wordmap.sqlite3` | SQLite database file |
| `WORDMAP_WEB_DIR` | `web` | Directory containing the static frontend |
| `RUST_LOG` | `wordmap=info` | Runtime log filter |

Example for macOS or Linux:

```sh
WORDMAP_ADDR=0.0.0.0:8080 WORDMAP_DB_PATH=var/wordmap.sqlite3 cargo run -- serve
```

Equivalent PowerShell example:

```powershell
$env:WORDMAP_ADDR = "0.0.0.0:8080"
$env:WORDMAP_DB_PATH = "var\wordmap.sqlite3"
cargo run -- serve
```

Binding to `0.0.0.0` makes the server reachable through the machine's network interfaces. Only do this on a network you trust, and allow the port through the host firewall if necessary.

## Development checks

Run the test suite from the repository root:

```sh
cargo test
```

Check formatting without changing files:

```sh
cargo fmt --check
```

## Troubleshooting

- **`cargo` is not found:** open a new terminal after installing rustup. On macOS or Linux, you can also run `source "$HOME/.cargo/env"`.
- **A linker or C compiler is missing:** install the platform build tools listed above. On Windows, confirm that **Desktop development with C++** is installed and use the default MSVC Rust toolchain.
- **Port 3000 is already in use:** set `WORDMAP_ADDR` to another address such as `127.0.0.1:3001`.
- **The page returns 404 or frontend files are missing:** run the application from the repository root, or set `WORDMAP_WEB_DIR` to the absolute path of the `web` directory.
- **Start over with demo data:** stop the server, move or delete `wordmap.sqlite3`, and start it again. This permanently removes local imports and generated enrichment stored in that database, so back it up first if needed.

## Project documentation

- [Product and developer handoff](docs/README.md)
- [Product specification](docs/PRODUCT_SPEC.md)
- [Technical architecture](docs/ARCHITECTURE.md)
- [API specification](docs/API_SPEC.md)
- [UI specification](docs/UI_SPEC.md)
- [Mapping runbook](docs/MAPPING_RUNBOOK.md)
