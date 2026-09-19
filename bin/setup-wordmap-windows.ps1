#Requires -Version 5.1
#Requires -RunAsAdministrator

[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

function Write-Step {
    param([string]$Message)
    Write-Host "`n==> $Message" -ForegroundColor Cyan
}

function Invoke-CheckedCommand {
    param(
        [Parameter(Mandatory)]
        [string]$Command,

        [Parameter(Mandatory)]
        [string[]]$Arguments
    )

    & $Command @Arguments

    if ($LASTEXITCODE -ne 0) {
        throw "'$Command' failed with exit code $LASTEXITCODE."
    }
}

if ($env:OS -ne "Windows_NT") {
    throw "This script can only be run on Windows."
}

Write-Step "Checking Windows Package Manager"

if (-not (Get-Command winget.exe -ErrorAction SilentlyContinue)) {
    throw @"
Windows Package Manager (winget) was not found.

Install or update 'App Installer' from the Microsoft Store, then run this
script again:
https://apps.microsoft.com/detail/9NBLGGH4NNS1
"@
}

if (Get-Command git.exe -ErrorAction SilentlyContinue) {
    Write-Step "Git is already installed"
    git --version
}
else {
    Write-Step "Installing Git"

    Invoke-CheckedCommand "winget.exe" @(
        "install",
        "--exact",
        "--id", "Git.Git",
        "--source", "winget",
        "--accept-package-agreements",
        "--accept-source-agreements",
        "--silent",
        "--disable-interactivity"
    )
}

Write-Step "Installing Microsoft C++ Build Tools"

$buildToolsOverride = @(
    "--wait",
    "--passive",
    "--norestart",
    "--add", "Microsoft.VisualStudio.Workload.VCTools",
    "--includeRecommended"
) -join " "

Invoke-CheckedCommand "winget.exe" @(
    "install",
    "--exact",
    "--id", "Microsoft.VisualStudio.BuildTools",
    "--source", "winget",
    "--accept-package-agreements",
    "--accept-source-agreements",
    "--override", $buildToolsOverride,
    "--disable-interactivity"
)

Write-Step "Selecting the Rust MSVC target"

$processorArchitecture = if ($env:PROCESSOR_ARCHITEW6432) {
    $env:PROCESSOR_ARCHITEW6432
}
else {
    $env:PROCESSOR_ARCHITECTURE
}

$rustTarget = switch ($processorArchitecture.ToUpperInvariant()) {
    "AMD64" { "x86_64-pc-windows-msvc" }
    "ARM64" { "aarch64-pc-windows-msvc" }
    "X86" { "i686-pc-windows-msvc" }
    default {
        throw "Unsupported processor architecture: $processorArchitecture"
    }
}

Write-Host "Rust target: $rustTarget"

$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
$rustupPath = Join-Path $cargoBin "rustup.exe"
$stableToolchain = "stable-$rustTarget"

if (Test-Path $rustupPath) {
    Write-Step "Updating the existing Rust installation"

    Invoke-CheckedCommand $rustupPath @(
        "toolchain", "install", $stableToolchain,
        "--profile", "default"
    )

    Invoke-CheckedCommand $rustupPath @(
        "default", $stableToolchain
    )
}
else {
    Write-Step "Downloading rustup"

    $temporaryDirectory = Join-Path `
        ([System.IO.Path]::GetTempPath()) `
        ("wordmap-rust-setup-" + [Guid]::NewGuid().ToString("N"))

    New-Item -ItemType Directory -Path $temporaryDirectory | Out-Null

    try {
        $rustupInstaller = Join-Path $temporaryDirectory "rustup-init.exe"
        $rustupUrl = (
            "https://static.rust-lang.org/rustup/dist/" +
            $rustTarget +
            "/rustup-init.exe"
        )

        Invoke-WebRequest `
            -Uri $rustupUrl `
            -OutFile $rustupInstaller `
            -UseBasicParsing

        Write-Step "Installing stable Rust"

        Invoke-CheckedCommand $rustupInstaller @(
            "-y",
            "--default-host", $rustTarget,
            "--default-toolchain", "stable",
            "--profile", "default"
        )
    }
    finally {
        if (Test-Path $temporaryDirectory) {
            Remove-Item $temporaryDirectory -Recurse -Force
        }
    }
}

# Make newly installed programs available in this PowerShell session.
$gitBin = Join-Path $env:ProgramFiles "Git\cmd"

if ((Test-Path $gitBin) -and ($env:Path -notlike "*$gitBin*")) {
    $env:Path = "$gitBin;$env:Path"
}

if ((Test-Path $cargoBin) -and ($env:Path -notlike "*$cargoBin*")) {
    $env:Path = "$cargoBin;$env:Path"
}

Write-Step "Verifying the installation"

$requiredCommands = @("git.exe", "rustup.exe", "rustc.exe", "cargo.exe")

foreach ($requiredCommand in $requiredCommands) {
    if (-not (Get-Command $requiredCommand -ErrorAction SilentlyContinue)) {
        throw @"
$requiredCommand was installed but is not available in this PowerShell
session. Close PowerShell, open a new window, and run:

    git --version
    rustup --version
    rustc --version
    cargo --version
"@
    }
}

git --version
rustup --version
rustc --version
cargo --version

Write-Host "`nWordMap prerequisites installed successfully." -ForegroundColor Green
Write-Host "Restart Windows if the C++ Build Tools installer requests it."
Write-Host "Then open a new PowerShell window and run WordMap with:"
Write-Host ""
Write-Host "    cd C:\path\to\wordmap"
Write-Host "    cargo run -- serve"
Write-Host ""
