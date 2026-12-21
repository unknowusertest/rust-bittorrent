# Builds the portable Windows distribution folder without creating an archive.
# Usage: .\scripts\build-distribution.ps1 [-SkipBuild] [-CreateArchive]

[CmdletBinding()]
param(
    [switch]$SkipBuild,
    [switch]$CreateArchive
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$projectRoot = Split-Path -Parent $PSScriptRoot
$desktop = Join-Path $projectRoot 'apps\desktop'
$outRoot = Join-Path $projectRoot 'out'
$outDir = Join-Path $outRoot 'rusttorrentclient-windows-x64'
$zipPath = Join-Path $outRoot 'rusttorrentclient-windows-x64.zip'

if (-not $SkipBuild) {
    Push-Location $desktop
    try {
        if (-not (Test-Path -LiteralPath 'node_modules')) {
            & npm install --no-audit --no-fund
            if ($LASTEXITCODE -ne 0) { throw 'npm install failed' }
        }

        & npm run check
        if ($LASTEXITCODE -ne 0) { throw 'svelte-check failed' }

        & npm run build:exe
        if ($LASTEXITCODE -ne 0) { throw 'tauri build failed' }
    }
    finally {
        Pop-Location
    }
}

$metadata = & cargo metadata --format-version 1 --no-deps --manifest-path (Join-Path $projectRoot 'Cargo.toml') | ConvertFrom-Json
$targetDir = [string]$metadata.target_directory
$exeCandidates = @(
    (Join-Path $targetDir 'release\rusttorrentclient.exe'),
    (Join-Path $desktop 'src-tauri\target\release\rusttorrentclient.exe')
)
$exe = $exeCandidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
if (-not $exe) {
    throw "rusttorrentclient.exe not found. Checked: $($exeCandidates -join ', ')"
}

$dataDir = Join-Path $outDir 'rust-torrent-data'
$preserveDir = Join-Path $outRoot 'rusttorrentclient-data-preserve'
$dataPreserved = $false

if (Test-Path -LiteralPath $dataDir) {
    if (Test-Path -LiteralPath $preserveDir) {
        throw "Found an unfinished data backup at $preserveDir. Restore or remove it manually before rebuilding."
    }
    Move-Item -LiteralPath $dataDir -Destination $preserveDir
    $dataPreserved = $true
    Write-Host "Preserved runtime data: $preserveDir"
}

try {
    if (Test-Path -LiteralPath $outDir) {
        $resolvedOut = [System.IO.Path]::GetFullPath($outDir)
        if (-not $resolvedOut.StartsWith([System.IO.Path]::GetFullPath($projectRoot), [System.StringComparison]::OrdinalIgnoreCase)) {
            throw "Refusing to remove unexpected path: $resolvedOut"
        }
        Remove-Item -LiteralPath $outDir -Recurse -Force
    }
    New-Item -ItemType Directory -Force -Path $outDir | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $outDir 'licenses') | Out-Null

    Copy-Item -LiteralPath $exe -Destination (Join-Path $outDir 'rusttorrentclient.exe') -Force
    Copy-Item -LiteralPath (Join-Path $projectRoot 'scripts\distribution-README.txt') -Destination (Join-Path $outDir 'README.txt') -Force

    $notices = Get-Content -LiteralPath (Join-Path $projectRoot 'docs\third-party-notices.md') -Raw -Encoding UTF8
    $notices = $notices.Replace('../licenses/', 'licenses/')
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText((Join-Path $outDir 'THIRD_PARTY_NOTICES.md'), $notices, $utf8NoBom)

    Copy-Item -Path (Join-Path $projectRoot 'licenses\*') -Destination (Join-Path $outDir 'licenses') -Force

    if ($CreateArchive) {
        if (Test-Path -LiteralPath $zipPath) {
            Remove-Item -LiteralPath $zipPath -Force
        }
        Compress-Archive -Path $outDir -DestinationPath $zipPath -CompressionLevel Optimal
    }
}
finally {
    if ($dataPreserved -and (Test-Path -LiteralPath $preserveDir)) {
        if (-not (Test-Path -LiteralPath $outDir)) {
            New-Item -ItemType Directory -Force -Path $outDir | Out-Null
        }
        $restoreTarget = Join-Path $outDir 'rust-torrent-data'
        if (Test-Path -LiteralPath $restoreTarget) {
            Remove-Item -LiteralPath $restoreTarget -Recurse -Force
        }
        Move-Item -LiteralPath $preserveDir -Destination $restoreTarget
        Write-Host "Restored runtime data: $restoreTarget"
    }
}

Write-Host "Portable build: $exe"
Write-Host "Distribution:   $outDir"
if ($CreateArchive) {
    Write-Host "Archive:        $zipPath"
}
