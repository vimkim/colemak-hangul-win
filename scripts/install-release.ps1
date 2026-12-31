[CmdletBinding()]
param(
    [string]$Variant,
    [string]$Tag,
    [string]$Repo,
    [string]$InstallDir,
    [switch]$SkipWow64,
    [Alias("KoreanBaseLayout", "GlobalHotkeys")]
    [switch]$InstallBaseLayout,
    [string]$BaseLayoutType,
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

$envBaseLayout = $false
if ($env:COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT) {
    $envBaseLayout = @("1", "true", "yes") -contains $env:COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT.Trim().ToLowerInvariant()
}
$wantsKbd = [bool]$InstallBaseLayout -or $envBaseLayout
if (-not $BaseLayoutType) {
    $BaseLayoutType = if ($env:COLEMAK_HANGUL_WIN_BASE_LAYOUT_TYPE) { $env:COLEMAK_HANGUL_WIN_BASE_LAYOUT_TYPE } else { "auto" }
}
$BaseLayoutType = $BaseLayoutType.Trim().ToLowerInvariant()
if (@("auto", "103", "101a", "101b") -notcontains $BaseLayoutType) {
    throw "Unknown BaseLayoutType '$BaseLayoutType'. Valid values: auto, 103, 101a, 101b"
}

$VariantMeta = @{
    "colemak-capslock-unmapped" = @{
        Dll         = "colemak_capslock_unmapped.dll"
        Clsid       = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6221}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6231}"
        DisplayName = "Colemak Hangul"
        KbdDll      = "colemak_kr_kbd.dll"
    }
    "colemakp-capslock-unmapped" = @{
        Dll         = "colemakp_capslock_unmapped.dll"
        Clsid       = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6222}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6232}"
        DisplayName = "Colemakp Hangul"
        KbdDll      = "colemakp_kr_kbd.dll"
    }
    "colemak-capslock-to-backspace" = @{
        Dll         = "colemak_capslock_to_backspace.dll"
        Clsid       = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6223}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6233}"
        DisplayName = "Colemak Hangul (Caps->Bksp)"
        KbdDll      = "colemak_caps_kr_kbd.dll"
    }
    "colemakp-capslock-to-backspace" = @{
        Dll         = "colemakp_capslock_to_backspace.dll"
        Clsid       = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6224}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6234}"
        DisplayName = "Colemakp Hangul (Caps->Bksp)"
        KbdDll      = "colemakp_caps_kr_kbd.dll"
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
  -InstallBaseLayout    Opt in to replacing LayerDriver KOR (env: COLEMAK_HANGUL_WIN_INSTALL_BASE_LAYOUT=1)
                        so Win+Shift+S / Win+* global hotkeys and password fields use Colemak positions.
                        Backs up the original driver and restores it on uninstall. Requires 1 reboot.
  -BaseLayoutType <t>   Korean base layout ABI for -InstallBaseLayout (env: COLEMAK_HANGUL_WIN_BASE_LAYOUT_TYPE).
                        Values: auto, 103, 101a, 101b (default: auto).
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

$KbdSuffixes = @("", "_101a", "_101b")
$AllKbdDlls = @(
    foreach ($baseDll in ($VariantMeta.Values | ForEach-Object { $_.KbdDll })) {
        $stem = [IO.Path]::GetFileNameWithoutExtension($baseDll)
        foreach ($suffix in $KbdSuffixes) {
            "$stem$suffix.dll"
        }
    }
)

function Resolve-BaseLayoutType {
    param(
        [string]$Requested,
        [string[]]$KnownKbdDlls
    )
    if ($Requested -ne "auto") {
        return $Requested
    }
    $backupKey = "HKLM:\SOFTWARE\ColemakHangulWin"
    $backupValue = "OriginalLayerDriverKOR"
    $i8042Key = "HKLM:\SYSTEM\CurrentControlSet\Services\i8042prt\Parameters"
    $driverCandidate = ""
    $backupProps = Get-ItemProperty -LiteralPath $backupKey -ErrorAction SilentlyContinue
    if ($backupProps -and $backupProps.$backupValue -and -not [string]::IsNullOrWhiteSpace([string]$backupProps.$backupValue)) {
        $driverCandidate = ([string]$backupProps.$backupValue).Trim().ToLowerInvariant()
    }
    $i8042Props = Get-ItemProperty -LiteralPath $i8042Key -ErrorAction SilentlyContinue
    if (-not $driverCandidate -and $i8042Props -and $i8042Props.'LayerDriver KOR') {
        $current = ([string]$i8042Props.'LayerDriver KOR').Trim().ToLowerInvariant()
        if ($KnownKbdDlls -notcontains $current) {
            $driverCandidate = $current
        }
    }
    switch ($driverCandidate) {
        "kbd101a.dll" { return "101a" }
        "kbd101b.dll" { return "101b" }
        "kbd103.dll"  { return "103" }
    }
    if ($i8042Props -and $null -ne $i8042Props.OverrideKeyboardSubtype) {
        switch ([int]$i8042Props.OverrideKeyboardSubtype) {
            0 { return "101a" }
            4 { return "101b" }
        }
    }
    return "103"
}

$meta = $VariantMeta[$Variant]
$resolvedBaseLayoutType = Resolve-BaseLayoutType -Requested $BaseLayoutType -KnownKbdDlls $AllKbdDlls
$kbdSuffix = if ($resolvedBaseLayoutType -eq "103") { "" } else { "_$resolvedBaseLayoutType" }
$effectiveKbdDll = "$([IO.Path]::GetFileNameWithoutExtension($meta.KbdDll))$kbdSuffix.dll"
$baseUrl = if ($Tag -eq "latest") {
    "https://github.com/$Repo/releases/latest/download"
} else {
    "https://github.com/$Repo/releases/download/$Tag"
}
$dllStem = [IO.Path]::GetFileNameWithoutExtension($meta.Dll)
$x86DllAsset = "$dllStem-x86.dll"
$kbdStem = [IO.Path]::GetFileNameWithoutExtension($effectiveKbdDll)
$kbdX64Asset = "$kbdStem-x64.dll"
$kbdWow64Asset = "$kbdStem-wow64.dll"
$dllUrl = "$baseUrl/$($meta.Dll)"
$x86DllUrl = "$baseUrl/$x86DllAsset"
$kbdX64Url = "$baseUrl/$kbdX64Asset"
$kbdWow64Url = "$baseUrl/$kbdWow64Asset"
$sumsUrl = "$baseUrl/SHA256SUMS.txt"
$tip = "0412:$($meta.Clsid)$($meta.ProfileGuid)"
$installedDll = Join-Path $InstallDir $meta.Dll
$installedX86Dll = Join-Path (Join-Path $InstallDir "x86") $meta.Dll
$sysWow64Regsvr = Join-Path $env:SystemRoot "SysWOW64\regsvr32.exe"
$wantsX86 = (-not $SkipWow64) -and (Test-Path -LiteralPath $sysWow64Regsvr)

if ($DryRun) {
    Write-Host "=== Remote Release Install DryRun ==="
    Write-Host "Variant      : $Variant"
    Write-Host "Display name : $($meta.DisplayName)"
    Write-Host "Tag          : $Tag"
    Write-Host "DLL URL (x64): $dllUrl"
    Write-Host "DLL URL (x86): $(if ($wantsX86) { $x86DllUrl } else { '(skipped)' })"
    Write-Host "KBD URL (x64): $(if ($wantsKbd) { $kbdX64Url } else { '(skipped)' })"
    Write-Host "KBD URL (w64): $(if ($wantsKbd) { $kbdWow64Url } else { '(skipped)' })"
    Write-Host "Checksum URL : $sumsUrl (verify: $(-not $NoVerifyChecksum))"
    Write-Host "Install (x64): $installedDll"
    Write-Host "Install (x86): $(if ($wantsX86) { $installedX86Dll } else { '(skipped)' })"
    Write-Host "Base layout  : $(if ($wantsKbd) { "LayerDriver KOR -> $effectiveKbdDll (type: $resolvedBaseLayoutType, opt-in)" } else { '(unchanged)' })"
    Write-Host "User TIP     : $tip (add: $(-not $SkipUserTip))"
    exit 0
}

if ($PSVersionTable.PSVersion.Major -lt 6) {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
}

$stageDir = Join-Path ([IO.Path]::GetTempPath()) ("colemak-hangul-win-release-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $stageDir | Out-Null

function Get-OptionalVerifiedAsset {
    param(
        [string]$AssetName,
        [string]$Url,
        [string]$Label,
        [string]$MinVersionNote
    )
    if ($NoVerifyChecksum -or $checksums.ContainsKey($AssetName)) {
        $dest = Join-Path $stageDir $AssetName
        Write-Host "Downloading $AssetName from $Url..."
        Invoke-WebRequest -Uri $Url -OutFile $dest -UseBasicParsing
        if (-not $NoVerifyChecksum) {
            $actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $dest).Hash.ToLowerInvariant()
            if ($actual -ne $checksums[$AssetName]) {
                throw "SHA256 mismatch for '$AssetName': expected $($checksums[$AssetName]), got $actual"
            }
            Write-Host "SHA256 verified ($Label): $actual"
        }
        Unblock-File -LiteralPath $dest -ErrorAction SilentlyContinue
        return $dest
    } else {
        Write-Warning "Release '$Tag' does not include '$AssetName'; $MinVersionNote."
        return ""
    }
}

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

    $downloadedX86Dll = if ($wantsX86) {
        Get-OptionalVerifiedAsset -AssetName $x86DllAsset -Url $x86DllUrl -Label "x86/WOW64" -MinVersionNote "installing x64 only (32-bit WOW64 apps require v0.3.0+)"
    } else { "" }

    $downloadedKbdX64 = ""
    $downloadedKbdWow64 = ""
    if ($wantsKbd) {
        if (-not $NoVerifyChecksum -and -not $checksums.ContainsKey($kbdX64Asset)) {
            throw "Release '$Tag' does not include '$kbdX64Asset' (base layout type '$resolvedBaseLayoutType'). Upgrade to a newer release or build locally with scripts/install.ps1 -InstallBaseLayout to avoid installing a mismatched LayerDriver KOR layout."
        }
        $downloadedKbdX64 = Get-OptionalVerifiedAsset -AssetName $kbdX64Asset -Url $kbdX64Url -Label "kbd-x64" -MinVersionNote "skipping kernel 0412 base layout (requires v0.4.0+)"
        if ($downloadedKbdX64) {
            $downloadedKbdWow64 = Get-OptionalVerifiedAsset -AssetName $kbdWow64Asset -Url $kbdWow64Url -Label "kbd-wow64" -MinVersionNote "installing x64 kernel 0412 base layout only"
        }
    }

    $principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
    $isAdmin = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

    $helperPath = Join-Path $stageDir "register-dll.ps1"
    $helperScript = @'
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)][string]$SourceDll,
    [Parameter(Mandatory = $true)][string]$InstallDir,
    [Parameter(Mandatory = $true)][string]$DllName,
    [Parameter(Mandatory = $true)][string]$DisplayName,
    [string]$SourceX86Dll = "",
    [string]$SourceKbdX64 = "",
    [string]$SourceKbdWow64 = "",
    [string]$KbdDllName = ""
)
$ErrorActionPreference = "Stop"

$AllKbdDlls = @(
    "colemak_kr_kbd.dll",
    "colemak_kr_kbd_101a.dll",
    "colemak_kr_kbd_101b.dll",
    "colemakp_kr_kbd.dll",
    "colemakp_kr_kbd_101a.dll",
    "colemakp_kr_kbd_101b.dll",
    "colemak_caps_kr_kbd.dll",
    "colemak_caps_kr_kbd_101a.dll",
    "colemak_caps_kr_kbd_101b.dll",
    "colemakp_caps_kr_kbd.dll",
    "colemakp_caps_kr_kbd_101a.dll",
    "colemakp_caps_kr_kbd_101b.dll"
)

function Copy-DllReplaceLocked {
    param([string]$Source, [string]$Destination)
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
}

function Install-And-RegisterDll {
    param([string]$Source, [string]$Destination, [string]$RegsvrExe, [string]$Label)
    Copy-DllReplaceLocked -Source $Source -Destination $Destination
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

if ($SourceKbdX64 -and $KbdDllName -and (Test-Path -LiteralPath $SourceKbdX64)) {
    $layoutsKey = "HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layouts"
    Get-ChildItem -LiteralPath $layoutsKey | ForEach-Object {
        $props = Get-ItemProperty -LiteralPath $_.PSPath -ErrorAction SilentlyContinue
        if ($props.'Layout File' -and ($AllKbdDlls -contains $props.'Layout File')) {
            Remove-Item -LiteralPath $_.PSPath -Force
            Write-Host "Removed stale keyboard layout KLID $($_.PSChildName) ($($props.'Layout File'))"
        }
    }

    Copy-DllReplaceLocked -Source $SourceKbdX64 -Destination (Join-Path $env:SystemRoot "System32\$KbdDllName")
    if ($SourceKbdWow64 -and (Test-Path -LiteralPath $SourceKbdWow64)) {
        Copy-DllReplaceLocked -Source $SourceKbdWow64 -Destination (Join-Path $env:SystemRoot "SysWOW64\$KbdDllName")
    }

    $i8042Key = "HKLM:\SYSTEM\CurrentControlSet\Services\i8042prt\Parameters"
    $backupKey = "HKLM:\SOFTWARE\ColemakHangulWin"
    $backupValueName = "OriginalLayerDriverKOR"
    $backupProps = Get-ItemProperty -LiteralPath $backupKey -ErrorAction SilentlyContinue
    $hasBackup = ($null -ne $backupProps) -and ($null -ne $backupProps.$backupValueName) -and (-not [string]::IsNullOrWhiteSpace([string]$backupProps.$backupValueName))
    $currentProps = Get-ItemProperty -LiteralPath $i8042Key -ErrorAction SilentlyContinue
    $currentDriver = if ($currentProps -and $currentProps.'LayerDriver KOR') { [string]$currentProps.'LayerDriver KOR' } else { "" }
    if (-not $hasBackup) {
        $origDriver = if ($currentDriver -and ($AllKbdDlls -notcontains $currentDriver)) { $currentDriver } else { "kbd103.dll" }
        if (-not (Test-Path -LiteralPath $backupKey)) {
            New-Item -Path $backupKey -Force | Out-Null
        }
        Set-ItemProperty -LiteralPath $backupKey -Name $backupValueName -Value $origDriver -Type String
        Write-Host "Backed up LayerDriver KOR '$origDriver' -> $backupKey\$backupValueName"
    }

    $korLayoutKey = "HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layouts\00000412"
    $korLayoutProps = Get-ItemProperty -LiteralPath $korLayoutKey -ErrorAction SilentlyContinue
    if ($korLayoutProps -and $korLayoutProps.'Layout File' -and ([string]$korLayoutProps.'Layout File' -ine "KBDKOR.DLL")) {
        $current0412File = [string]$korLayoutProps.'Layout File'
        $backup0412Name = "Original0412LayoutFile"
        $backupProps0412 = Get-ItemProperty -LiteralPath $backupKey -ErrorAction SilentlyContinue
        $hasBackup0412 = ($null -ne $backupProps0412) -and ($null -ne $backupProps0412.$backup0412Name) -and (-not [string]::IsNullOrWhiteSpace([string]$backupProps0412.$backup0412Name))
        if (-not $hasBackup0412) {
            if (-not (Test-Path -LiteralPath $backupKey)) {
                New-Item -Path $backupKey -Force | Out-Null
            }
            Set-ItemProperty -LiteralPath $backupKey -Name $backup0412Name -Value $current0412File -Type String
        }
        Set-ItemProperty -LiteralPath $korLayoutKey -Name "Layout File" -Value "KBDKOR.DLL" -Type String
        Write-Host "Restored 00000412\Layout File '$current0412File' -> 'KBDKOR.DLL' (custom Layout File bypasses LayerDriver KOR and may inject AltGr Ctrl)"
    }

    Set-ItemProperty -LiteralPath $i8042Key -Name "LayerDriver KOR" -Value $KbdDllName -Type String
    Write-Host "Set LayerDriver KOR = $KbdDllName (reboot or sign out/in required to reload 0x04120412 for Win+* hotkeys and password fields)"
}
'@
    Set-Content -LiteralPath $helperPath -Value $helperScript -Encoding UTF8

    if (-not $isAdmin) {
        $pwshExe = (Get-Process -Id $PID).Path
        $argList = @(
            "-NoLogo", "-NoProfile", "-ExecutionPolicy", "Bypass",
            "-File", "`"$helperPath`"",
            "-SourceDll", "`"$downloadedDll`"",
            "-InstallDir", "`"$InstallDir`"",
            "-DllName", "`"$($meta.Dll)`"",
            "-DisplayName", "`"$($meta.DisplayName)`""
        )
        if ($downloadedX86Dll) { $argList += @("-SourceX86Dll", "`"$downloadedX86Dll`"") }
        if ($downloadedKbdX64) {
            $argList += @("-SourceKbdX64", "`"$downloadedKbdX64`"", "-KbdDllName", "`"$effectiveKbdDll`"")
        }
        if ($downloadedKbdWow64) { $argList += @("-SourceKbdWow64", "`"$downloadedKbdWow64`"") }
        Write-Host "Requesting elevation to install and register $($meta.DisplayName)..."
        $elevated = Start-Process -FilePath $pwshExe -Verb RunAs -Wait -PassThru -ArgumentList $argList
        if ($elevated.ExitCode -ne 0) {
            throw "Elevated install failed with exit code $($elevated.ExitCode)"
        }
    } else {
        & $helperPath -SourceDll $downloadedDll -InstallDir $InstallDir -DllName $meta.Dll -DisplayName $meta.DisplayName `
            -SourceX86Dll $downloadedX86Dll -SourceKbdX64 $downloadedKbdX64 -SourceKbdWow64 $downloadedKbdWow64 `
            -KbdDllName $effectiveKbdDll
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

        if (-not ("ColemakHangulWinActivator" -as [type])) {
            Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;

public static class ColemakHangulWinActivator {
    [DllImport("ole32.dll")]
    public static extern int CoInitializeEx(IntPtr pvReserved, uint dwCoInit);

    [DllImport("ole32.dll")]
    public static extern int CoCreateInstance(ref Guid rclsid, IntPtr pUnkOuter, uint dwClsContext, ref Guid riid, out IntPtr ppv);

    [DllImport("ole32.dll")]
    public static extern void CoUninitialize();

    [UnmanagedFunctionPointer(CallingConvention.StdCall)]
    private delegate int ActivateProfileDelegate(
        IntPtr self,
        uint dwProfileType,
        ushort langid,
        ref Guid clsid,
        ref Guid guidProfile,
        IntPtr hkl,
        uint dwFlags
    );

    public static int ActivateTsfProfile(string clsidStr, string profileStr) {
        CoInitializeEx(IntPtr.Zero, 2);
        try {
            Guid clsidMgr = new Guid("33C53A50-F456-4884-B049-85FD643ECFED");
            Guid iidMgr = new Guid("71C6E74C-0F28-11D8-A82A-00065B84435C");
            IntPtr ppv;
            int hr = CoCreateInstance(ref clsidMgr, IntPtr.Zero, 1, ref iidMgr, out ppv);
            if (hr != 0 || ppv == IntPtr.Zero) {
                return hr;
            }
            try {
                IntPtr vtbl = Marshal.ReadIntPtr(ppv);
                IntPtr fnPtr = Marshal.ReadIntPtr(vtbl, 3 * IntPtr.Size);
                var activate = (ActivateProfileDelegate)Marshal.GetDelegateForFunctionPointer(fnPtr, typeof(ActivateProfileDelegate));
                Guid clsid = new Guid(clsidStr);
                Guid profile = new Guid(profileStr);
                return activate(ppv, 1, 0x0412, ref clsid, ref profile, IntPtr.Zero, 0x20000001u);
            } finally {
                Marshal.Release(ppv);
            }
        } finally {
            CoUninitialize();
        }
    }
}
"@
        }

        $hr = [ColemakHangulWinActivator]::ActivateTsfProfile($meta.Clsid, $meta.ProfileGuid)
        Write-Host ("Activated TSF profile $($meta.Clsid) (HRESULT: 0x" + $hr.ToString("X8") + ")")
    }
} finally {
    if (Test-Path -LiteralPath $stageDir) {
        Remove-Item -LiteralPath $stageDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}
