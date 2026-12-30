# Builds CosmicFiles release binaries and compiles the official Inno Setup 6 installer.
param(
    [switch]$NoBuild,
    [string]$OutputDir = "dist",
    [string]$Configuration = "release"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot

# Read workspace version from Cargo.toml
$cargoToml = Get-Content (Join-Path $root "Cargo.toml") -Raw
if ($cargoToml -match '(?ms)^\[workspace\.package\].*?^version\s*=\s*"([^"]+)"') {
    $version = $Matches[1]
} else {
    throw "Could not parse workspace version from Cargo.toml"
}
Write-Host "CosmicFiles version: $version"

if (-not $NoBuild) {
    Write-Host "Building release binaries..."
    Push-Location $root
    try {
        $buildArgs = @("build", "-p", "rf-app", "-p", "rf-dialog", "-p", "rf-elevate", "-p", "rf-launcher")
        if ($Configuration -eq "release") {
            $buildArgs += "--release"
        } else {
            $buildArgs += @("--profile", $Configuration)
        }
        & cargo @buildArgs
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build failed with exit code $LASTEXITCODE"
        }
    }
    finally {
        Pop-Location
    }
}

$sourceDir = Join-Path $root "target\$Configuration"
$required = @(
    "CosmicFiles.exe",
    "directlook.exe",
    "cosmicfiles_dialog.dll",
    "cosmicfiles-elevated.exe",
    "cosmicfiles-launcher.exe"
)
foreach ($f in $required) {
    $p = Join-Path $sourceDir $f
    if (-not (Test-Path $p)) {
        throw "Required binary not found: $p"
    }
}

# Locate Inno Setup 6 compiler (ISCC.exe)
$iscc = $null
$cmd = Get-Command iscc -ErrorAction SilentlyContinue
if ($cmd) {
    $iscc = $cmd.Source
} else {
    $candidates = @(
        (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"),
        (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe"),
        (Join-Path $env:ProgramFiles "Inno Setup 6\ISCC.exe")
    )
    foreach ($c in $candidates) {
        if ($c -and (Test-Path $c)) {
            $iscc = $c
            break
        }
    }
}
if (-not $iscc) {
    throw "Inno Setup 6 (ISCC.exe) not found. Install Inno Setup 6 and try again."
}
Write-Host "Using Inno Setup compiler: $iscc"

$outDir = if ([System.IO.Path]::IsPathRooted($OutputDir)) { $OutputDir } else { Join-Path $root $OutputDir }
New-Item -ItemType Directory -Force -Path $outDir | Out-Null

$issPath = Join-Path $root "installer\CosmicFiles.iss"
Write-Host "Compiling installer..."
& $iscc "/DMyAppVersion=$version" "/DSourceDir=$sourceDir" "/DOutputDir=$outDir" $issPath
if ($LASTEXITCODE -ne 0) {
    throw "ISCC failed with exit code $LASTEXITCODE"
}

$setupExe = Join-Path $outDir "CosmicFiles-Setup-$version-x64.exe"
if (-not (Test-Path $setupExe)) {
    throw "Expected installer not found: $setupExe"
}
$sizeMb = [Math]::Round((Get-Item $setupExe).Length / 1MB, 2)
Write-Host "Built installer: $setupExe ($sizeMb MB)"
