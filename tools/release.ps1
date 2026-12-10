<#
.SYNOPSIS
  Publishes a release of the Rust app: bumps the version, commits, tags and pushes.
.DESCRIPTION
  Sets the workspace version (tools/set-version.ps1), commits it as "Release <version>",
  tags it rust-v<version> and pushes the branch and the tag. The tag starts the "Rust release"
  workflow (.github/workflows/rust-release.yml), which builds the standalone folder and
  publishes the GitHub release installed copies update from. The "Release" workflow does the
  same from the Actions tab.

  A version with a pre-release suffix (0.2.0-beta.1) is published as a pre-release, which only
  users with "Opt-in to weekly beta test builds" are offered.
.EXAMPLE
  .\tools\release.ps1 0.2.0 -DryRun
.EXAMPLE
  .\tools\release.ps1 0.2.0
.EXAMPLE
  .\tools\release.ps1 0.3.0-beta.1
#>
param(
    [Parameter(Mandatory)] [string] $Version,
    [string] $Remote = 'origin',
    [switch] $DryRun
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path $PSScriptRoot -Parent
$tag = "rust-v$Version"

function Invoke-Git {
    git -C $repo @args
    if ($LASTEXITCODE) { throw "git $args failed" }
}

if ($Version -notmatch '^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$') {
    throw "Version '$Version' is not MAJOR.MINOR.PATCH or MAJOR.MINOR.PATCH-PRERELEASE"
}
if (git -C $repo status --porcelain --untracked-files=no) {
    $message = 'The working tree has uncommitted changes; commit or stash them first'
    if (-not $DryRun) { throw $message }
    Write-Warning $message
}
Invoke-Git fetch --quiet --tags $Remote
if (git -C $repo tag --list $tag) { throw "Tag $tag already exists" }

$branch = git -C $repo branch --show-current
$upstream = git -C $repo rev-parse --abbrev-ref '@{upstream}' 2>$null
if ($upstream -and (git -C $repo rev-list --count "HEAD..$upstream") -ne '0') {
    throw "$branch is behind $upstream; pull first"
}

$current = (cargo metadata --no-deps --format-version 1 --manifest-path (Join-Path $repo 'Cargo.toml') | ConvertFrom-Json).packages |
    Where-Object name -eq 'pob-app' | Select-Object -ExpandProperty version
if ($current -eq $Version) { throw "The workspace version is already $Version" }

Write-Host "Release $current -> $Version on $branch, tag $tag, push to $Remote"
if ($DryRun) {
    Write-Host 'Dry run: nothing changed.'
    exit 0
}

& (Join-Path $PSScriptRoot 'set-version.ps1') $Version | Out-Null

Invoke-Git add Cargo.toml Cargo.lock
Invoke-Git commit --quiet -m "Release $Version"
Invoke-Git tag -a $tag -m "Release $Version"
Invoke-Git push --quiet $Remote HEAD
Invoke-Git push --quiet $Remote $tag

$url = (git -C $repo remote get-url $Remote) -replace '^git@github\.com:', 'https://github.com/' -replace '\.git$', ''
Write-Host "Pushed $tag. The release builds at $url/actions/workflows/rust-release.yml"
