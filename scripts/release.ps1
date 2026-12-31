[CmdletBinding()]
param(
    [string]$Version,
    [switch]$Local,
    [switch]$DryRun,
    [switch]$AllowDirty,
    [switch]$SkipChecks,
    [switch]$Draft,
    [switch]$Help
)

$ErrorActionPreference = "Stop"

if ($Help) {
    @"
Usage: release.ps1 [options]

Publish a Colemak Hangul Win GitHub Release (hybrid CI-first + local fallback).

Options:
  -Version <semver>   Release version (e.g. 0.2.0 or v0.2.0). Defaults to Cargo.toml.
  -Local              Build locally and upload release assets directly via gh CLI.
  -DryRun             Preview version, tag, mode, and assets without mutating Git or GitHub.
  -AllowDirty         Allow running with uncommitted working tree changes.
  -SkipChecks         Skip cargo test and cargo clippy before tagging/releasing.
  -Draft              Create the GitHub Release as a draft (-Local mode only).
  -Help               Show this help message and exit.
"@ | Write-Host
    exit 0
}

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot
try {
    $cargoPath = Join-Path $repoRoot "Cargo.toml"
    $cargoText = Get-Content -LiteralPath $cargoPath -Raw
    if ($cargoText -notmatch '(?ms)^\[workspace\.package\].*?^version\s*=\s*"([^"]+)"') {
        throw "Could not read [workspace.package].version from $cargoPath"
    }
    $cargoVersion = $Matches[1]
    $ver = if ($Version) { $Version -replace '^v', '' } else { $cargoVersion }
    if ($ver -notmatch '^\d+\.\d+\.\d+([+-][0-9A-Za-z.-]+)?$') {
        throw "Invalid semver version: '$ver'"
    }
    $tag = "v$ver"
    $zipName = "colemak-hangul-win-$tag-x86_64-pc-windows-msvc.zip"
    $dlls = @(
        "colemakp_capslock_unmapped.dll",
        "colemak_capslock_unmapped.dll",
        "colemakp_capslock_to_backspace.dll",
        "colemak_capslock_to_backspace.dll"
    )
    $kbdDlls = @(
        "colemakp_kr_kbd.dll",
        "colemakp_kr_kbd_101a.dll",
        "colemakp_kr_kbd_101b.dll",
        "colemak_kr_kbd.dll",
        "colemak_kr_kbd_101a.dll",
        "colemak_kr_kbd_101b.dll",
        "colemakp_caps_kr_kbd.dll",
        "colemakp_caps_kr_kbd_101a.dll",
        "colemakp_caps_kr_kbd_101b.dll",
        "colemak_caps_kr_kbd.dll",
        "colemak_caps_kr_kbd_101a.dll",
        "colemak_caps_kr_kbd_101b.dll"
    )
    $x86Assets = $dlls | ForEach-Object { "$([IO.Path]::GetFileNameWithoutExtension($_))-x86.dll" }
    $kbdX64Assets = $kbdDlls | ForEach-Object { "$([IO.Path]::GetFileNameWithoutExtension($_))-x64.dll" }
    $kbdWow64Assets = $kbdDlls | ForEach-Object { "$([IO.Path]::GetFileNameWithoutExtension($_))-wow64.dll" }
    $binaries = $dlls + $x86Assets + $kbdX64Assets + $kbdWow64Assets + @("colemak-hangul-win-cli.exe")
    $stageDir = Join-Path $repoRoot "target\release-stage\$tag"
    $mode = if ($Local) { "local-gh" } else { "ci-tag" }

    if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
        throw "git is required but was not found on PATH."
    }
    $hasGh = [bool](Get-Command gh -ErrorAction SilentlyContinue)
    if ($Local -and -not $DryRun -and -not $hasGh) {
        throw "gh CLI is required for -Local mode but was not found on PATH."
    }

    $dirtyLines = @(& git status --porcelain)
    if ($LASTEXITCODE -ne 0) {
        throw "git status failed with exit code $LASTEXITCODE"
    }
    $isDirty = $dirtyLines.Count -gt 0
    if ($isDirty -and -not $AllowDirty -and -not $DryRun) {
        throw "Working tree has uncommitted changes. Commit/stash first or pass -AllowDirty."
    }

    $headSha = (& git rev-parse --short HEAD).Trim()
    $remoteUrl = (& git remote get-url origin).Trim()
    $repoSlug = if ($remoteUrl -match 'github\.com[:/](.+?)(?:\.git)?$') { $Matches[1] } else { "vimkim/colemak-hangul-win" }

    $localTagExists = (& git tag --list $tag) -ne $null -and (@(& git tag --list $tag) | Where-Object { $_ -eq $tag }).Count -gt 0
    $remoteTagOutput = & git ls-remote --tags origin "refs/tags/$tag" 2>$null
    $remoteTagExists = ($LASTEXITCODE -eq 0) -and (-not [string]::IsNullOrWhiteSpace(($remoteTagOutput -join "")))

    if (-not $Local -and -not $DryRun) {
        if ($localTagExists) { throw "Tag '$tag' already exists locally." }
        if ($remoteTagExists) { throw "Tag '$tag' already exists on origin." }
    }

    if ($DryRun) {
        Write-Host "=== Release DryRun ==="
        Write-Host "Mode        : $mode"
        Write-Host "Repository  : $repoSlug"
        Write-Host "Version     : $ver (Cargo.toml: $cargoVersion)"
        Write-Host "Tag         : $tag (local exists: $localTagExists, remote exists: $remoteTagExists)"
        Write-Host "HEAD        : $headSha (dirty: $isDirty)"
        Write-Host "gh on PATH  : $hasGh"
        if ($Local) {
            Write-Host "Stage dir   : $stageDir"
            Write-Host "Assets (35) :"
            foreach ($b in $binaries) { Write-Host "  - $b" }
            Write-Host "  - $zipName"
            Write-Host "  - SHA256SUMS.txt"
            Write-Host "Commands    :"
            if (-not $SkipChecks) {
                Write-Host "  cargo test --workspace"
                Write-Host "  cargo clippy --workspace --all-targets -- -D warnings"
            }
            Write-Host "  cargo build --workspace --release"
            Write-Host "  cargo build --release --target i686-pc-windows-msvc -p <4 variants>"
            Write-Host "  gh release create/upload $tag <35 assets> --title `"Colemak Hangul Win $tag`" --generate-notes$(if ($Draft) { ' --draft' })"
        } else {
            Write-Host "Commands    :"
            if (-not $SkipChecks) {
                Write-Host "  cargo test --workspace"
                Write-Host "  cargo clippy --workspace --all-targets -- -D warnings"
            }
            Write-Host "  git tag -a $tag -m `"Release $tag`""
            Write-Host "  git push origin $tag"
            Write-Host "Actions URL : https://github.com/$repoSlug/actions/workflows/release.yml"
        }
        exit 0
    }

    if (-not $SkipChecks) {
        & cargo test --workspace
        if ($LASTEXITCODE -ne 0) { throw "cargo test failed with exit code $LASTEXITCODE" }
        & cargo clippy --workspace --all-targets -- -D warnings
        if ($LASTEXITCODE -ne 0) { throw "cargo clippy failed with exit code $LASTEXITCODE" }
    }

    if (-not $Local) {
        & git tag -a $tag -m "Release $tag"
        if ($LASTEXITCODE -ne 0) { throw "git tag failed with exit code $LASTEXITCODE" }
        & git push origin $tag
        if ($LASTEXITCODE -ne 0) { throw "git push origin $tag failed with exit code $LASTEXITCODE" }
        Write-Host "Pushed tag $tag to origin."
        Write-Host "Track release build: https://github.com/$repoSlug/actions/workflows/release.yml"
        exit 0
    }

    & cargo build --workspace --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build --workspace --release failed with exit code $LASTEXITCODE" }
    & cargo build --release --target i686-pc-windows-msvc -p colemakp-capslock-unmapped -p colemak-capslock-unmapped -p colemakp-capslock-to-backspace -p colemak-capslock-to-backspace
    if ($LASTEXITCODE -ne 0) { throw "cargo build (i686 WOW64) failed with exit code $LASTEXITCODE" }
    & pwsh -NoLogo -NoProfile -File (Join-Path $repoRoot "kbd\build_kbd.ps1")
    if ($LASTEXITCODE -ne 0) { throw "kbd\build_kbd.ps1 failed with exit code $LASTEXITCODE" }

    if (Test-Path -LiteralPath $stageDir) {
        Remove-Item -LiteralPath $stageDir -Recurse -Force
    }
    New-Item -ItemType Directory -Force -Path $stageDir | Out-Null
    $bundleDir = Join-Path $stageDir "bundle"
    New-Item -ItemType Directory -Force -Path (Join-Path $bundleDir "scripts") | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $bundleDir "x86") | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $bundleDir "kbd\x64") | Out-Null
    New-Item -ItemType Directory -Force -Path (Join-Path $bundleDir "kbd\wow64") | Out-Null

    foreach ($bin in ($dlls + @("colemak-hangul-win-cli.exe"))) {
        $src = Join-Path $repoRoot "target\release\$bin"
        if (-not (Test-Path -LiteralPath $src)) {
            throw "Built artifact not found: $src"
        }
        Copy-Item -LiteralPath $src -Destination (Join-Path $stageDir $bin) -Force
        Copy-Item -LiteralPath $src -Destination (Join-Path $bundleDir $bin) -Force
    }
    foreach ($dll in $dlls) {
        $x86Src = Join-Path $repoRoot "target\i686-pc-windows-msvc\release\$dll"
        if (-not (Test-Path -LiteralPath $x86Src)) {
            throw "Built x86 artifact not found: $x86Src"
        }
        $x86Asset = "$([IO.Path]::GetFileNameWithoutExtension($dll))-x86.dll"
        Copy-Item -LiteralPath $x86Src -Destination (Join-Path $stageDir $x86Asset) -Force
        Copy-Item -LiteralPath $x86Src -Destination (Join-Path $bundleDir "x86\$dll") -Force
    }
    foreach ($kd in $kbdDlls) {
        $stem = [IO.Path]::GetFileNameWithoutExtension($kd)
        $kx64 = Join-Path $repoRoot "target\kbd\x64\$kd"
        $kw64 = Join-Path $repoRoot "target\kbd\wow64\$kd"
        if (-not (Test-Path -LiteralPath $kx64)) { throw "Missing $kx64" }
        if (-not (Test-Path -LiteralPath $kw64)) { throw "Missing $kw64" }
        Copy-Item -LiteralPath $kx64 -Destination (Join-Path $stageDir "$stem-x64.dll") -Force
        Copy-Item -LiteralPath $kw64 -Destination (Join-Path $stageDir "$stem-wow64.dll") -Force
        Copy-Item -LiteralPath $kx64 -Destination (Join-Path $bundleDir "kbd\x64\$kd") -Force
        Copy-Item -LiteralPath $kw64 -Destination (Join-Path $bundleDir "kbd\wow64\$kd") -Force
    }
    foreach ($s in @("install.ps1", "install-release.ps1", "uninstall.ps1", "ime-prune.ps1")) {
        Copy-Item -LiteralPath (Join-Path $repoRoot "scripts\$s") -Destination (Join-Path $bundleDir "scripts\$s") -Force
    }
    foreach ($doc in @("README.md", "README.en.md")) {
        Copy-Item -LiteralPath (Join-Path $repoRoot $doc) -Destination (Join-Path $bundleDir $doc) -Force
    }

    $zipPath = Join-Path $stageDir $zipName
    Compress-Archive -Path (Join-Path $bundleDir "*") -DestinationPath $zipPath -Force
    Remove-Item -LiteralPath $bundleDir -Recurse -Force

    $hashFiles = $binaries + @($zipName)
    $lines = foreach ($name in $hashFiles) {
        $h = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $stageDir $name)).Hash.ToLowerInvariant()
        "$h  $name"
    }
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    $sumsPath = Join-Path $stageDir "SHA256SUMS.txt"
    [System.IO.File]::WriteAllText($sumsPath, (($lines -join "`n") + "`n"), $utf8NoBom)

    if (-not $localTagExists) {
        & git tag -a $tag -m "Release $tag"
        if ($LASTEXITCODE -ne 0) { throw "git tag failed with exit code $LASTEXITCODE" }
    }

    $assetPaths = Get-ChildItem -LiteralPath $stageDir -File | ForEach-Object { $_.FullName }
    & gh release view $tag *> $null
    if ($LASTEXITCODE -eq 0) {
        & gh release upload $tag @assetPaths --clobber
        if ($LASTEXITCODE -ne 0) { throw "gh release upload failed with exit code $LASTEXITCODE" }
        Write-Host "Updated release $tag with $($assetPaths.Count) assets."
    } else {
        $fullSha = (& git rev-parse HEAD).Trim()
        $ghArgs = @("release", "create", $tag) + $assetPaths + @("--target", $fullSha, "--title", "Colemak Hangul Win $tag", "--generate-notes")
        if ($Draft) { $ghArgs += "--draft" }
        & gh @ghArgs
        if ($LASTEXITCODE -ne 0) { throw "gh release create failed with exit code $LASTEXITCODE" }
        Write-Host "Created release $tag with $($assetPaths.Count) assets."
    }
} finally {
    Pop-Location
}
