[CmdletBinding()]
param(
    [ValidateSet(
        "colemakp-capslock-unmapped",
        "colemak-capslock-unmapped",
        "colemakp-capslock-to-backspace",
        "colemak-capslock-to-backspace"
    )]
    [string]$Variant,
    [string]$Tag,
    [string]$Repo,
    [string]$InstallDir,
    [switch]$SkipUserTip,
    [switch]$NoVerifyChecksum,
    [switch]$DryRun,
    [switch]$Help
)

$ErrorActionPreference = "Stop"

if (-not $Variant) {
    $Variant = if ($env:COLEMAK_HANGUL_WIN_VARIANT) { $env:COLEMAK_HANGUL_WIN_VARIANT } else { "colemakp-capslock-unmapped" }
}
if (-not $Tag) {
    $Tag = if ($env:COLEMAK_HANGUL_WIN_TAG) { $env:COLEMAK_HANGUL_WIN_TAG } else { "latest" }
}
if (-not $Repo) {
    $Repo = if ($env:COLEMAK_HANGUL_WIN_REPO) { $env:COLEMAK_HANGUL_WIN_REPO } else { "vimkim/colemak-hangul-win" }
}
if (-not $InstallDir) {
    $InstallDir = if ($env:COLEMAK_HANGUL_WIN_INSTALL_DIR) { $env:COLEMAK_HANGUL_WIN_INSTALL_DIR } else { "C:\Program Files\ColemakHangulWin" }
}

$VariantMeta = @{
    "colemak-capslock-unmapped" = @{
        Dll = "colemak_capslock_unmapped.dll"
        Clsid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6221}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6231}"
        DisplayName = "Colemak Hangul"
    }
    "colemakp-capslock-unmapped" = @{
        Dll = "colemakp_capslock_unmapped.dll"
        Clsid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6222}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6232}"
        DisplayName = "Colemakp Hangul"
    }
    "colemak-capslock-to-backspace" = @{
        Dll = "colemak_capslock_to_backspace.dll"
        Clsid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6223}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6233}"
        DisplayName = "Colemak Hangul (Caps->Bksp)"
    }
    "colemakp-capslock-to-backspace" = @{
        Dll = "colemakp_capslock_to_backspace.dll"
        Clsid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6224}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6234}"
        DisplayName = "Colemakp Hangul (Caps->Bksp)"
    }
}

if ($Help) {
    @"
Usage: install-release.ps1 [options]

Download and install a prebuilt Colemak Hangul Win DLL from GitHub Releases (no build required).
Works via piped execution (irm ... | iex) or directly via pwsh -File.

Options:
  -Variant <name>       Variant to install (env: COLEMAK_HANGUL_WIN_VARIANT).
                        Values: $($VariantMeta.Keys -join ', ')
  -Tag <tag>            Release tag or 'latest' (env: COLEMAK_HANGUL_WIN_TAG).
  -Repo <owner/name>    GitHub repository slug (env: COLEMAK_HANGUL_WIN_REPO).
  -InstallDir <path>    Install directory (env: COLEMAK_HANGUL_WIN_INSTALL_DIR).
  -SkipUserTip          Do not add the InputMethodTip to the current user's ko language list.
  -NoVerifyChecksum     Skip SHA256SUMS.txt verification.
  -DryRun               Print resolved download URLs and install target without downloading.
  -Help                 Show this help message and exit.
"@ | Write-Host
    exit 0
}

if (-not $VariantMeta.ContainsKey($Variant)) {
    throw "Unknown variant '$Variant'. Valid values: $($VariantMeta.Keys -join ', ')"
}

$meta = $VariantMeta[$Variant]
$baseUrl = if ($Tag -eq "latest") {
    "https://github.com/$Repo/releases/latest/download"
} else {
    "https://github.com/$Repo/releases/download/$Tag"
}
$dllUrl = "$baseUrl/$($meta.Dll)"
$sumsUrl = "$baseUrl/SHA256SUMS.txt"
$tip = "0412:$($meta.Clsid)$($meta.ProfileGuid)"
$installedDll = Join-Path $InstallDir $meta.Dll

if ($DryRun) {
    Write-Host "=== Remote Release Install DryRun ==="
    Write-Host "Variant      : $Variant"
    Write-Host "Display name : $($meta.DisplayName)"
    Write-Host "Tag          : $Tag"
    Write-Host "DLL URL      : $dllUrl"
    Write-Host "Checksum URL : $sumsUrl (verify: $(-not $NoVerifyChecksum))"
    Write-Host "Install path : $installedDll"
    Write-Host "User TIP     : $tip (add: $(-not $SkipUserTip))"
    exit 0
}

if ($PSVersionTable.PSVersion.Major -lt 6) {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
}

$stageDir = Join-Path ([IO.Path]::GetTempPath()) ("colemak-hangul-win-release-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $stageDir | Out-Null

try {
    $downloadedDll = Join-Path $stageDir $meta.Dll
    Write-Host "Downloading $($meta.Dll) from $dllUrl..."
    Invoke-WebRequest -Uri $dllUrl -OutFile $downloadedDll -UseBasicParsing

    if (-not $NoVerifyChecksum) {
        $sumsPath = Join-Path $stageDir "SHA256SUMS.txt"
        Write-Host "Downloading checksums from $sumsUrl..."
        Invoke-WebRequest -Uri $sumsUrl -OutFile $sumsPath -UseBasicParsing

        $expectedHash = $null
        foreach ($line in (Get-Content -LiteralPath $sumsPath)) {
            if ($line -match '^\s*([0-9A-Fa-f]{64})\s+\*?(.+?)\s*$') {
                $hashCandidate = $Matches[1].ToLowerInvariant()
                $fileCandidate = $Matches[2].Trim()
                if ($fileCandidate -eq $meta.Dll) {
                    $expectedHash = $hashCandidate
                    break
                }
            }
        }
        if (-not $expectedHash) {
            throw "Checksum entry for '$($meta.Dll)' not found in $sumsUrl"
        }
        $actualHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $downloadedDll).Hash.ToLowerInvariant()
        if ($actualHash -ne $expectedHash) {
            throw "SHA256 mismatch for '$($meta.Dll)': expected $expectedHash, got $actualHash"
        }
        Write-Host "SHA256 verified: $actualHash"
    }

    Unblock-File -LiteralPath $downloadedDll -ErrorAction SilentlyContinue

    $principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
    $isAdmin = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

    if (-not $isAdmin) {
        # Write a self-contained helper in $stageDir so elevation works even when $PSCommandPath is empty (irm | iex).
        $helperPath = Join-Path $stageDir "register-dll.ps1"
        $helperScript = @'
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$SourceDll,
    [Parameter(Mandatory = $true)][string]$InstallDir,
    [Parameter(Mandatory = $true)][string]$DllName,
    [Parameter(Mandatory = $true)][string]$DisplayName
)
$ErrorActionPreference = "Stop"
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
$installedDll = Join-Path $InstallDir $DllName
Get-ChildItem -LiteralPath $InstallDir -Filter "$DllName.old.*" -ErrorAction SilentlyContinue | ForEach-Object {
    Remove-Item -LiteralPath $_.FullName -Force -ErrorAction SilentlyContinue
}
try {
    Copy-Item -LiteralPath $SourceDll -Destination $installedDll -Force -ErrorAction Stop
} catch {
    if (Test-Path -LiteralPath $installedDll) {
        $backup = "$installedDll.old.$([DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds())"
        Move-Item -LiteralPath $installedDll -Destination $backup -Force
        Copy-Item -LiteralPath $SourceDll -Destination $installedDll -Force -ErrorAction Stop
    } else {
        throw
    }
}
$proc = Start-Process -FilePath "regsvr32.exe" -ArgumentList @("/s", "`"$installedDll`"") -Wait -PassThru
if ($proc.ExitCode -ne 0) {
    throw "regsvr32 failed for '$installedDll' with exit code $($proc.ExitCode) (0x$($proc.ExitCode.ToString('X8')))"
}
Write-Host "Registered $DisplayName ($installedDll)"
'@
        Set-Content -LiteralPath $helperPath -Value $helperScript -Encoding UTF8

        $pwshExe = (Get-Process -Id $PID).Path
        $argList = @(
            "-NoLogo",
            "-NoProfile",
            "-ExecutionPolicy", "Bypass",
            "-File", "`"$helperPath`"",
            "-SourceDll", "`"$downloadedDll`"",
            "-InstallDir", "`"$InstallDir`"",
            "-DllName", "`"$($meta.Dll)`"",
            "-DisplayName", "`"$($meta.DisplayName)`""
        )
        Write-Host "Requesting elevation to install and register $($meta.DisplayName)..."
        $elevated = Start-Process -FilePath $pwshExe -Verb RunAs -Wait -PassThru -ArgumentList $argList
        if ($elevated.ExitCode -ne 0) {
            throw "Elevated install failed with exit code $($elevated.ExitCode)"
        }
    } else {
        New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
        Get-ChildItem -LiteralPath $InstallDir -Filter "$($meta.Dll).old.*" -ErrorAction SilentlyContinue | ForEach-Object {
            Remove-Item -LiteralPath $_.FullName -Force -ErrorAction SilentlyContinue
        }
        try {
            Copy-Item -LiteralPath $downloadedDll -Destination $installedDll -Force -ErrorAction Stop
        } catch {
            if (Test-Path -LiteralPath $installedDll) {
                $backup = "$installedDll.old.$([DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds())"
                Move-Item -LiteralPath $installedDll -Destination $backup -Force
                Copy-Item -LiteralPath $downloadedDll -Destination $installedDll -Force -ErrorAction Stop
            } else {
                throw
            }
        }
        $proc = Start-Process -FilePath "regsvr32.exe" -ArgumentList @("/s", "`"$installedDll`"") -Wait -PassThru
        if ($proc.ExitCode -ne 0) {
            throw "regsvr32 failed for '$installedDll' with exit code $($proc.ExitCode) (0x$($proc.ExitCode.ToString('X8')))"
        }
        Write-Host "Registered $($meta.DisplayName) ($installedDll)"
    }

    if (-not $SkipUserTip) {
        $langs = Get-WinUserLanguageList
        $ko = $langs | Where-Object { $_.LanguageTag -eq "ko" } | Select-Object -First 1
        if (-not $ko) {
            $ko = New-WinUserLanguageList -Language "ko" | Select-Object -First 1
            $langs.Add($ko)
        }
        if ($ko.InputMethodTips -notcontains $tip) {
            $ko.InputMethodTips.Add($tip)
            Set-WinUserLanguageList -LanguageList $langs -Force
            Write-Host "Added InputMethodTip to ko: $tip"
        } else {
            Write-Host "InputMethodTip already present under ko: $tip"
        }
    }
} finally {
    if (Test-Path -LiteralPath $stageDir) {
        Remove-Item -LiteralPath $stageDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
