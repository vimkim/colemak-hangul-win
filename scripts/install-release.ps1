[CmdletBinding()]
param(
    [string]$Variant,
    [string]$Tag,
    [string]$Repo,
    [string]$InstallDir,
    [switch]$SkipWow64,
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
  -SkipWow64            Skip installing/registering the 32-bit (x86/WOW64) DLL.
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
$dllStem = [IO.Path]::GetFileNameWithoutExtension($meta.Dll)
$x86DllAsset = "$dllStem-x86.dll"
$dllUrl = "$baseUrl/$($meta.Dll)"
$x86DllUrl = "$baseUrl/$x86DllAsset"
$sumsUrl = "$baseUrl/SHA256SUMS.txt"
$tip = "0412:$($meta.Clsid)$($meta.ProfileGuid)"
$installedDll = Join-Path $InstallDir $meta.Dll
$installedX86Dll = Join-Path (Join-Path $InstallDir "x86") $meta.Dll
$sys32Regsvr = Join-Path $env:SystemRoot "System32\regsvr32.exe"
$sysWow64Regsvr = Join-Path $env:SystemRoot "SysWOW64\regsvr32.exe"
$wantsX86 = (-not $SkipWow64) -and (Test-Path -LiteralPath $sysWow64Regsvr)

if ($DryRun) {
    Write-Host "=== Remote Release Install DryRun ==="
    Write-Host "Variant      : $Variant"
    Write-Host "Display name : $($meta.DisplayName)"
    Write-Host "Tag          : $Tag"
    Write-Host "DLL URL (x64): $dllUrl"
    Write-Host "DLL URL (x86): $(if ($wantsX86) { $x86DllUrl } else { '(skipped)' })"
    Write-Host "Checksum URL : $sumsUrl (verify: $(-not $NoVerifyChecksum))"
    Write-Host "Install (x64): $installedDll"
    Write-Host "Install (x86): $(if ($wantsX86) { $installedX86Dll } else { '(skipped)' })"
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

    $checksums = @{}
    if (-not $NoVerifyChecksum) {
        $sumsPath = Join-Path $stageDir "SHA256SUMS.txt"
        Write-Host "Downloading checksums from $sumsUrl..."
        Invoke-WebRequest -Uri $sumsUrl -OutFile $sumsPath -UseBasicParsing

        foreach ($line in (Get-Content -LiteralPath $sumsPath)) {
            if ($line -match '^\s*([0-9A-Fa-f]{64})\s+\*?(.+?)\s*$') {
                $checksums[$Matches[2].Trim()] = $Matches[1].ToLowerInvariant()
            }
        }
        if (-not $checksums.ContainsKey($meta.Dll)) {
            throw "Checksum entry for '$($meta.Dll)' not found in $sumsUrl"
        }
        $actualHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $downloadedDll).Hash.ToLowerInvariant()
        if ($actualHash -ne $checksums[$meta.Dll]) {
            throw "SHA256 mismatch for '$($meta.Dll)': expected $($checksums[$meta.Dll]), got $actualHash"
        }
        Write-Host "SHA256 verified (x64): $actualHash"
    }

    Unblock-File -LiteralPath $downloadedDll -ErrorAction SilentlyContinue

    $downloadedX86Dll = ""
    if ($wantsX86) {
        if ($NoVerifyChecksum -or $checksums.ContainsKey($x86DllAsset)) {
            $candidateX86 = Join-Path $stageDir $x86DllAsset
            Write-Host "Downloading $x86DllAsset from $x86DllUrl..."
            Invoke-WebRequest -Uri $x86DllUrl -OutFile $candidateX86 -UseBasicParsing
            if (-not $NoVerifyChecksum) {
                $actualX86Hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $candidateX86).Hash.ToLowerInvariant()
                if ($actualX86Hash -ne $checksums[$x86DllAsset]) {
                    throw "SHA256 mismatch for '$x86DllAsset': expected $($checksums[$x86DllAsset]), got $actualX86Hash"
                }
                Write-Host "SHA256 verified (x86/WOW64): $actualX86Hash"
            }
            Unblock-File -LiteralPath $candidateX86 -ErrorAction SilentlyContinue
            $downloadedX86Dll = $candidateX86
        } else {
            Write-Warning "Release '$Tag' does not include '$x86DllAsset'; installing x64 only (32-bit WOW64 apps require v0.3.0+)."
        }
    }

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
    [Parameter(Mandatory = $true)][string]$DisplayName,
    [string]$SourceX86Dll = ""
)
$ErrorActionPreference = "Stop"

function Install-And-RegisterDll {
    param(
        [string]$Source,
        [string]$Destination,
        [string]$RegsvrExe,
        [string]$Label
    )
    $destDir = Split-Path -Parent $Destination
    $leaf = Split-Path -Leaf $Destination
    New-Item -ItemType Directory -Force -Path $destDir | Out-Null
    Get-ChildItem -LiteralPath $destDir -Filter "$leaf.old.*" -ErrorAction SilentlyContinue | ForEach-Object {
        Remove-Item -LiteralPath $_.FullName -Force -ErrorAction SilentlyContinue
    }
    try {
        Copy-Item -LiteralPath $Source -Destination $Destination -Force -ErrorAction Stop
    } catch {
        if (Test-Path -LiteralPath $Destination) {
            $backup = "$Destination.old.$([DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds())"
            Move-Item -LiteralPath $Destination -Destination $backup -Force
            Copy-Item -LiteralPath $Source -Destination $Destination -Force -ErrorAction Stop
        } else {
            throw
        }
    }
    $proc = Start-Process -FilePath $RegsvrExe -ArgumentList @("/s", "`"$Destination`"") -Wait -PassThru
    if ($proc.ExitCode -ne 0) {
        throw "$RegsvrExe failed for '$Destination' with exit code $($proc.ExitCode) (0x$($proc.ExitCode.ToString('X8')))"
    }
    Write-Host "Registered $Label ($Destination)"
}

$sys32Regsvr = Join-Path $env:SystemRoot "System32\regsvr32.exe"
$sysWow64Regsvr = Join-Path $env:SystemRoot "SysWOW64\regsvr32.exe"
Install-And-RegisterDll -Source $SourceDll -Destination (Join-Path $InstallDir $DllName) -RegsvrExe $sys32Regsvr -Label "$DisplayName [x64]"
if ($SourceX86Dll -and (Test-Path -LiteralPath $SourceX86Dll) -and (Test-Path -LiteralPath $sysWow64Regsvr)) {
    $x86Dest = Join-Path (Join-Path $InstallDir "x86") $DllName
    Install-And-RegisterDll -Source $SourceX86Dll -Destination $x86Dest -RegsvrExe $sysWow64Regsvr -Label "$DisplayName [x86/WOW64]"
}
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
        if ($downloadedX86Dll) {
            $argList += @("-SourceX86Dll", "`"$downloadedX86Dll`"")
        }
        Write-Host "Requesting elevation to install and register $($meta.DisplayName)..."
        $elevated = Start-Process -FilePath $pwshExe -Verb RunAs -Wait -PassThru -ArgumentList $argList
        if ($elevated.ExitCode -ne 0) {
            throw "Elevated install failed with exit code $($elevated.ExitCode)"
        }
    } else {
        function Install-And-RegisterDll {
            param(
                [string]$Source,
                [string]$Destination,
                [string]$RegsvrExe,
                [string]$Label
            )
            $destDir = Split-Path -Parent $Destination
            $leaf = Split-Path -Leaf $Destination
            New-Item -ItemType Directory -Force -Path $destDir | Out-Null
            Get-ChildItem -LiteralPath $destDir -Filter "$leaf.old.*" -ErrorAction SilentlyContinue | ForEach-Object {
                Remove-Item -LiteralPath $_.FullName -Force -ErrorAction SilentlyContinue
            }
            try {
                Copy-Item -LiteralPath $Source -Destination $Destination -Force -ErrorAction Stop
            } catch {
                if (Test-Path -LiteralPath $Destination) {
                    $backup = "$Destination.old.$([DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds())"
                    Move-Item -LiteralPath $Destination -Destination $backup -Force
                    Copy-Item -LiteralPath $Source -Destination $Destination -Force -ErrorAction Stop
                } else {
                    throw
                }
            }
            $proc = Start-Process -FilePath $RegsvrExe -ArgumentList @("/s", "`"$Destination`"") -Wait -PassThru
            if ($proc.ExitCode -ne 0) {
                throw "$RegsvrExe failed for '$Destination' with exit code $($proc.ExitCode) (0x$($proc.ExitCode.ToString('X8')))"
            }
            Write-Host "Registered $Label ($Destination)"
        }

        Install-And-RegisterDll -Source $downloadedDll -Destination $installedDll -RegsvrExe $sys32Regsvr -Label "$($meta.DisplayName) [x64]"
        if ($downloadedX86Dll) {
            Install-And-RegisterDll -Source $downloadedX86Dll -Destination $installedX86Dll -RegsvrExe $sysWow64Regsvr -Label "$($meta.DisplayName) [x86/WOW64]"
        }
    }

    if (-not $SkipUserTip) {
        $langs = Get-WinUserLanguageList
        $ko = $langs | Where-Object { $_.LanguageTag -eq "ko" } | Select-Object -First 1
        if (-not $ko) {
            $newKo = New-WinUserLanguageList -Language "ko"
            $ko = $newKo[0]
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
