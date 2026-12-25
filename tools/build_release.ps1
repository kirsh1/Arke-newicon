#Requires -Version 5.1
<#
.SYNOPSIS
    Build release arke.exe and Inno Setup installer into dist/, write fixed-name copies,
    release notes, SHA-256 checksums, and minisign (.minisig) signatures when key is present.
#>
param(
    [switch]$Fast
)

$ErrorActionPreference = 'Stop'
$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
Set-Location $RepoRoot

function Get-WorkspaceVersion {
    $cargoToml = Join-Path $RepoRoot 'Cargo.toml'
    $line = Get-Content $cargoToml | Where-Object { $_.TrimStart() -like 'version = "*' } | Select-Object -First 1
    if (-not $line) {
        throw "Failed to find [workspace.package] version in $cargoToml"
    }
    return ($line.Split('"')[1]).Trim()
}

function Get-ReleaseRepo {
    $releaseToml = Join-Path $RepoRoot 'release.toml'
    if (-not (Test-Path $releaseToml)) { return '' }
    $line = Get-Content $releaseToml | Where-Object { $_.TrimStart() -like 'repo = "*' } | Select-Object -First 1
    if (-not $line) { return '' }
    return ($line.Split('"')[1]).Trim()
}

function Find-Iscc {
    $candidates = @()
    if ($env:ISCC) { $candidates += $env:ISCC }
    $candidates += @(
        "$env:LOCALAPPDATA\Programs\Inno\ISCC.exe",
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
    )
    foreach ($c in $candidates) {
        if ($c -and (Test-Path $c)) {
            return $c
        }
    }
    return $null
}

function Write-Sha256File([string]$FilePath) {
    $hash = (Get-FileHash -Path $FilePath -Algorithm SHA256).Hash.ToLowerInvariant()
    $name = [System.IO.Path]::GetFileName($FilePath)
    $shaPath = Join-Path ([System.IO.Path]::GetDirectoryName($FilePath)) "$name.sha256"
    [System.IO.File]::WriteAllText($shaPath, "$hash  $name`n", [System.Text.UTF8Encoding]::new($false))
    return $hash
}

function Get-LatestChangelogNotes([string]$Version) {
    $changelog = Join-Path $RepoRoot 'CHANGELOG.md'
    if (-not (Test-Path $changelog)) {
        return "### Highlights`n`n- Windows Explorer yellow folder executable/installer icon and MintSheet v2 file & folder icons."
    }
    $text = [System.IO.File]::ReadAllText($changelog, [System.Text.UTF8Encoding]::new($false))
    $marker = "## $Version "
    $idx = $text.IndexOf($marker)
    if ($idx -lt 0) {
        $idx = $text.IndexOf("`n## ")
        if ($idx -ge 0) { $idx += 1 } else { $idx = 0 }
    }
    $nextIdx = $text.IndexOf("`n## ", $idx + 4)
    $section = if ($nextIdx -gt $idx) { $text.Substring($idx, $nextIdx - $idx) } else { $text.Substring($idx) }
    $lines = $section -split "`r?`n"
    if ($lines.Length -gt 1 -and $lines[0].StartsWith("## ")) {
        $body = ($lines[1..($lines.Length - 1)] -join "`n").Trim()
    } else {
        $body = $section.Trim()
    }
    $customHeader = "### Custom Icon Edition`n`n- Replaced executable/brand/installer icon with Windows Explorer yellow folder icon.`n- Replaced all file & folder icons with MintSheet v2 light/dark static icons.`n- Configured auto-updates and website links for kirsh1/Arke-newicon.`n`n"
    return ($customHeader + $body).Trim() + "`n"
}

$version = Get-WorkspaceVersion
$repo = Get-ReleaseRepo
$commit = (git rev-parse --short=8 HEAD 2>$null)
if ($LASTEXITCODE -ne 0 -or -not $commit) { $commit = 'unknown' }
$commit = $commit.Trim()

$profile = if ($Fast) { 'release-fast' } else { 'release' }
$distName = if ($Fast) { 'dist-fast' } else { 'dist' }
$targetDir = Join-Path $RepoRoot 'target\dist'
$distDir = Join-Path $RepoRoot $distName
New-Item -ItemType Directory -Force -Path $distDir | Out-Null

Write-Host "Building Arke $version (commit $commit, repo '$repo', profile $profile)..."

$env:CARGO_TARGET_DIR = $targetDir
$env:ARKE_VERSION = $version
$env:ARKE_CHANNEL = 'stable'
$env:ARKE_COMMIT = $commit
$env:ARKE_RELEASES_REPO = $repo

cargo build --profile $profile -p arke-app --bin arke --target x86_64-pc-windows-msvc
if ($LASTEXITCODE -ne 0) {
    throw "cargo build failed with exit code $LASTEXITCODE"
}

$builtExe = Join-Path $targetDir "x86_64-pc-windows-msvc\$profile\arke.exe"
$builtPdb = Join-Path $targetDir "x86_64-pc-windows-msvc\$profile\arke.pdb"
$outExe = Join-Path $distDir "arke-$version.exe"
$outPdb = Join-Path $distDir "arke-$version.pdb"

Copy-Item -Path $builtExe -Destination $outExe -Force
if (Test-Path $builtPdb) {
    Copy-Item -Path $builtPdb -Destination $outPdb -Force
}
$exeHash = Write-Sha256File $outExe
Write-Host "Built EXE: $outExe (SHA-256: $exeHash)"

$iscc = Find-Iscc
if (-not $iscc) {
    throw "ISCC.exe (Inno Setup >= 6.7.4) not found."
}

$issPath = Join-Path $RepoRoot 'installer\arke.iss'
& $iscc /Q "/DAppVersion=$version" '/DArch=x64' "/DSourceExe=$outExe" "/O$distDir" $issPath
if ($LASTEXITCODE -ne 0) {
    throw "ISCC.exe failed with exit code $LASTEXITCODE"
}

$outSetup = Join-Path $distDir "arke-$version-setup.exe"
if (-not (Test-Path $outSetup)) {
    throw "Expected installer not found at $outSetup"
}
$setupHash = Write-Sha256File $outSetup
Write-Host "Built Installer: $outSetup (SHA-256: $setupHash)"

# Fixed-name latest copies
$fixedExe = Join-Path $distDir 'arke.exe'
$fixedSetup = Join-Path $distDir 'arke-setup.exe'
Copy-Item -Path $outExe -Destination $fixedExe -Force
Copy-Item -Path $outSetup -Destination $fixedSetup -Force
$null = Write-Sha256File $fixedExe
$null = Write-Sha256File $fixedSetup

# Release notes & localized changelogs (used by in-app What's New & update notice)
$notesFileName = "arke-$version-notes.md"
$notesPath = Join-Path $distDir $notesFileName
[System.IO.File]::WriteAllText($notesPath, (Get-LatestChangelogNotes $version), [System.Text.UTF8Encoding]::new($false))

$localizedChangelogs = @()
foreach ($lang in @('zh-CN', 'zh-TW')) {
    $srcChangelog = Join-Path $RepoRoot "CHANGELOG.$lang.md"
    if (Test-Path $srcChangelog) {
        $assetName = "arke-$version-changelog.$lang.md"
        $dstPath = Join-Path $distDir $assetName
        Copy-Item -Path $srcChangelog -Destination $dstPath -Force
        $localizedChangelogs += @{ Path = $dstPath; Asset = $assetName }
    }
}

# Sign assets when secret key is available
$defaultKeyFile = Join-Path $env:USERPROFILE '.arke-newicon-minisign.key'
if (-not $env:MINISIGN_SECRET_KEY -and (Test-Path $defaultKeyFile)) {
    $env:MINISIGN_SECRET_KEY_FILE = $defaultKeyFile
}
if ($env:MINISIGN_SECRET_KEY -or $env:MINISIGN_SECRET_KEY_FILE) {
    $toSign = @(
        @{ Path = $outSetup;   Asset = "arke-$version-setup.exe" },
        @{ Path = $outExe;     Asset = "arke-$version.exe" },
        @{ Path = $fixedSetup; Asset = 'arke-setup.exe' },
        @{ Path = $fixedExe;   Asset = 'arke.exe' },
        @{ Path = $notesPath;  Asset = $notesFileName }
    ) + $localizedChangelogs
    foreach ($item in $toSign) {
        cargo run -p xtask -- sign-file $item.Path $item.Asset $version
        if ($LASTEXITCODE -ne 0) {
            throw "Failed to sign $($item.Asset)"
        }
    }
} else {
    Write-Host "Note: MINISIGN_SECRET_KEY not set and $defaultKeyFile not found; skipped .minisig signing."
}
