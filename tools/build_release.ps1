#Requires -Version 5.1
<#
.SYNOPSIS
    Build release arke.exe and Inno Setup installer into dist/.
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

$version = Get-WorkspaceVersion
$commit = (git rev-parse --short=8 HEAD 2>$null)
if ($LASTEXITCODE -ne 0 -or -not $commit) { $commit = 'unknown' }
$commit = $commit.Trim()

$profile = if ($Fast) { 'release-fast' } else { 'release' }
$distName = if ($Fast) { 'dist-fast' } else { 'dist' }
$targetDir = Join-Path $RepoRoot 'target\dist'
$distDir = Join-Path $RepoRoot $distName
New-Item -ItemType Directory -Force -Path $distDir | Out-Null

Write-Host "Building Arke $version (commit $commit, profile $profile)..."

$env:CARGO_TARGET_DIR = $targetDir
$env:ARKE_VERSION = $version
$env:ARKE_CHANNEL = 'stable'
$env:ARKE_COMMIT = $commit
$env:ARKE_RELEASES_REPO = ''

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
