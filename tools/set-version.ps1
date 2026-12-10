<#
.SYNOPSIS
  Sets the workspace version in Cargo.toml and the workspace entries of Cargo.lock.
.DESCRIPTION
  Every crate takes `version.workspace = true`, so this one line is the app's version (the
  About screen, the update check and the release manifest). Prints the previous version.
.EXAMPLE
  .\tools\set-version.ps1 0.2.0
#>
param(
    [Parameter(Mandatory)] [string] $Version
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
$cargoToml = Join-Path $repo 'Cargo.toml'

if ($Version -notmatch '^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$') {
    throw "Version '$Version' is not MAJOR.MINOR.PATCH or MAJOR.MINOR.PATCH-PRERELEASE"
}

$text = [IO.File]::ReadAllText($cargoToml)
$pattern = '(?ms)(^\[workspace\.package\].*?^version\s*=\s*")([^"]+)(")'
$match = [regex]::Match($text, $pattern)
if (-not $match.Success) { throw 'No version in [workspace.package] of Cargo.toml' }
[IO.File]::WriteAllText($cargoToml, [regex]::Replace($text, $pattern, "`${1}$Version`${3}", 1))

# Only the workspace members' entries change; the offline attempt avoids an index fetch.
cargo update --workspace --quiet --offline --manifest-path $cargoToml 2>$null
if ($LASTEXITCODE) { cargo update --workspace --quiet --manifest-path $cargoToml }
if ($LASTEXITCODE) { throw 'cargo update failed' }

$match.Groups[2].Value
