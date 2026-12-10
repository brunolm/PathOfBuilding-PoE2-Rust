<#
.SYNOPSIS
  Builds the Windows installer (PathOfBuilding-PoE2-Setup-<version>.exe) from the release folder.
.DESCRIPTION
  Run after `cargo xtask dist`. Needs Inno Setup 6 (winget install JRSoftware.InnoSetup).
  Writes the installer beside the release folder and prints its path.
.EXAMPLE
  .\tools\installer\build.ps1
.EXAMPLE
  .\tools\installer\build.ps1 -SourceDir target\final\dist\PathOfBuilding-PoE2
#>
param(
    [string] $SourceDir,
    [string] $Version
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path (Split-Path $PSScriptRoot -Parent) -Parent

if (-not $SourceDir) {
    $target = if ($env:CARGO_TARGET_DIR) { Join-Path $repo $env:CARGO_TARGET_DIR } else { Join-Path $repo 'target' }
    $SourceDir = Join-Path $target 'dist\PathOfBuilding-PoE2'
}
$SourceDir = (Resolve-Path $SourceDir).Path
if (-not (Test-Path (Join-Path $SourceDir 'pob.exe'))) { throw "$SourceDir has no pob.exe; run cargo xtask dist first" }

if (-not $Version) {
    $Version = (cargo metadata --no-deps --format-version 1 --manifest-path (Join-Path $repo 'Cargo.toml') | ConvertFrom-Json).packages |
        Where-Object name -eq 'pob-app' | Select-Object -ExpandProperty version
}

$iscc = @(
    (Get-Command iscc -ErrorAction SilentlyContinue).Source
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 6 not found (winget install JRSoftware.InnoSetup)' }

$outputDir = Split-Path $SourceDir -Parent
& $iscc /Q "/DAppVersion=$Version" "/DNumericVersion=$($Version -replace '-.*')" "/DSourceDir=$SourceDir" "/DOutputDir=$outputDir" (Join-Path $PSScriptRoot 'pob.iss')
if ($LASTEXITCODE) { throw "ISCC failed ($LASTEXITCODE)" }

Join-Path $outputDir "PathOfBuilding-PoE2-Setup-$Version.exe"
