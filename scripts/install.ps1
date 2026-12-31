[CmdletBinding()]
param(
    [ValidateSet(
        "colemakp-capslock-unmapped",
        "colemak-capslock-unmapped",
        "colemakp-capslock-to-backspace",
        "colemak-capslock-to-backspace"
    )]
    [string]$Variant = "colemakp-capslock-unmapped",
    [string]$InstallDir = "C:\Program Files\ColemakHangulWin",
    [switch]$NoBuild,
    [switch]$SkipWow64,
    [Alias("KoreanBaseLayout", "GlobalHotkeys")]
    [switch]$InstallBaseLayout,
    [ValidateSet("auto", "103", "101a", "101b")]
    [string]$BaseLayoutType = "auto",
    [switch]$SkipUserTip
)

$ErrorActionPreference = "Stop"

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

$KbdSuffixes = @("", "_101a", "_101b")
$AllKbdDlls = @(
    foreach ($baseDll in ($VariantMeta.Values | ForEach-Object { $_.KbdDll })) {
        $stem = [IO.Path]::GetFileNameWithoutExtension($baseDll)
        foreach ($suffix in $KbdSuffixes) {
            "$stem$suffix.dll"
        }
    }
)
$layoutsKey = "HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layouts"
$i8042Key = "HKLM:\SYSTEM\CurrentControlSet\Services\i8042prt\Parameters"
$backupKey = "HKLM:\SOFTWARE\ColemakHangulWin"
$backupValueName = "OriginalLayerDriverKOR"

function Resolve-BaseLayoutType {
    param(
        [string]$Requested,
        [string[]]$KnownKbdDlls,
        [string]$I8042KeyPath,
        [string]$BackupKeyPath,
        [string]$BackupValue
    )
    if ($Requested -ne "auto") {
        return $Requested
    }
    $driverCandidate = ""
    $backupProps = Get-ItemProperty -LiteralPath $BackupKeyPath -ErrorAction SilentlyContinue
    if ($backupProps -and $backupProps.$BackupValue -and -not [string]::IsNullOrWhiteSpace([string]$backupProps.$BackupValue)) {
        $driverCandidate = ([string]$backupProps.$BackupValue).Trim().ToLowerInvariant()
    }
    $i8042Props = Get-ItemProperty -LiteralPath $I8042KeyPath -ErrorAction SilentlyContinue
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
$resolvedBaseLayoutType = Resolve-BaseLayoutType -Requested $BaseLayoutType -KnownKbdDlls $AllKbdDlls -I8042KeyPath $i8042Key -BackupKeyPath $backupKey -BackupValue $backupValueName
$kbdSuffix = if ($resolvedBaseLayoutType -eq "103") { "" } else { "_$resolvedBaseLayoutType" }
$effectiveKbdDll = "$([IO.Path]::GetFileNameWithoutExtension($meta.KbdDll))$kbdSuffix.dll"
$repoRoot = Split-Path -Parent $PSScriptRoot
$builtDll = Join-Path $repoRoot "target\release\$($meta.Dll)"
$builtX86Dll = Join-Path $repoRoot "target\i686-pc-windows-msvc\release\$($meta.Dll)"
$builtKbdX64 = Join-Path $repoRoot "target\kbd\x64\$effectiveKbdDll"
$builtKbdWow64 = Join-Path $repoRoot "target\kbd\wow64\$effectiveKbdDll"
$installedDll = Join-Path $InstallDir $meta.Dll
$x86InstallDir = Join-Path $InstallDir "x86"
$installedX86Dll = Join-Path $x86InstallDir $meta.Dll
$sysWow64Regsvr = Join-Path $env:SystemRoot "SysWOW64\regsvr32.exe"
$sys32Regsvr = Join-Path $env:SystemRoot "System32\regsvr32.exe"
$installX86 = (-not $SkipWow64) -and (Test-Path -LiteralPath $sysWow64Regsvr)
$installKbd = [bool]$InstallBaseLayout
$tip = "0412:$($meta.Clsid)$($meta.ProfileGuid)"

if (-not $NoBuild) {
    Push-Location $repoRoot
    try {
        cargo build --release -p $Variant
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build (x86_64) failed with exit code $LASTEXITCODE"
        }
        if ($installX86) {
            cargo build --release --target i686-pc-windows-msvc -p $Variant
            if ($LASTEXITCODE -ne 0) {
                throw "cargo build (i686 WOW64) failed with exit code $LASTEXITCODE"
            }
        }
        if ($installKbd) {
            pwsh -NoLogo -NoProfile -File (Join-Path $repoRoot "kbd\build_kbd.ps1")
            if ($LASTEXITCODE -ne 0) {
                throw "kbd\build_kbd.ps1 failed with exit code $LASTEXITCODE"
            }
        }
    } finally {
        Pop-Location
    }
}

if (-not (Test-Path -LiteralPath $builtDll)) {
    throw "Built DLL not found: $builtDll"
}
if ($installX86 -and -not (Test-Path -LiteralPath $builtX86Dll)) {
    throw "Built x86 WOW64 DLL not found: $builtX86Dll (pass -SkipWow64 to install x64 only)"
}
if ($installKbd -and -not (Test-Path -LiteralPath $builtKbdX64)) {
    throw "Built kernel 0412 KBD DLL not found: $builtKbdX64"
}

function Copy-DllReplaceLocked {
    param(
        [Parameter(Mandatory = $true)][string]$Source,
        [Parameter(Mandatory = $true)][string]$Destination
    )
    $destDir = Split-Path -Parent $Destination
    $dllName = Split-Path -Leaf $Destination
    New-Item -ItemType Directory -Force -Path $destDir | Out-Null
    Get-ChildItem -LiteralPath $destDir -Filter "$dllName.old.*" -ErrorAction SilentlyContinue | ForEach-Object {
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
    param(
        [Parameter(Mandatory = $true)][string]$Source,
        [Parameter(Mandatory = $true)][string]$Destination,
        [Parameter(Mandatory = $true)][string]$RegsvrExe,
        [Parameter(Mandatory = $true)][string]$Label
    )
    Copy-DllReplaceLocked -Source $Source -Destination $Destination
    $proc = Start-Process -FilePath $RegsvrExe -ArgumentList @("/s", "`"$Destination`"") -Wait -PassThru
    if ($proc.ExitCode -ne 0) {
        throw "$RegsvrExe failed for '$Destination' with exit code $($proc.ExitCode) (0x$($proc.ExitCode.ToString('X8')))"
    }
    Write-Host "Registered $Label ($Destination)"
}

function Activate-TsfProfile {
    param(
        [string]$Clsid,
        [string]$ProfileGuid
    )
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
                // TF_PROFILETYPE_INPUTPROCESSOR (1), TF_IPPMF_FORSESSION (0x20000000) | TF_IPPMF_ENABLEPROFILE (0x1)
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

    $hr = [ColemakHangulWinActivator]::ActivateTsfProfile($Clsid, $ProfileGuid)
    Write-Host ("Activated TSF profile $Clsid (HRESULT: 0x" + $hr.ToString("X8") + ")")
}

$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
$isAdmin = $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

if (-not $isAdmin) {
    $pwshExe = (Get-Process -Id $PID).Path
    $argList = @(
        "-NoLogo",
        "-NoProfile",
        "-ExecutionPolicy", "Bypass",
        "-File", "`"$PSCommandPath`"",
        "-Variant", $Variant,
        "-InstallDir", "`"$InstallDir`"",
        "-NoBuild",
        "-SkipUserTip"
    )
    if ($SkipWow64) { $argList += "-SkipWow64" }
    if ($InstallBaseLayout) { $argList += @("-InstallBaseLayout", "-BaseLayoutType", $resolvedBaseLayoutType) }
    Write-Host "Requesting elevation to install and register $($meta.DisplayName)..."
    $elevated = Start-Process -FilePath $pwshExe -Verb RunAs -Wait -PassThru -ArgumentList $argList
    if ($elevated.ExitCode -ne 0) {
        throw "Elevated install failed with exit code $($elevated.ExitCode)"
    }
} else {
    Install-And-RegisterDll -Source $builtDll -Destination $installedDll -RegsvrExe $sys32Regsvr -Label "$($meta.DisplayName) [x64]"
    if ($installX86) {
        Install-And-RegisterDll -Source $builtX86Dll -Destination $installedX86Dll -RegsvrExe $sysWow64Regsvr -Label "$($meta.DisplayName) [x86/WOW64]"
    }
    if ($installKbd) {
        # Remove any stale KLID entries left by earlier substitute-layout experiments.
        Get-ChildItem -LiteralPath $layoutsKey | ForEach-Object {
            $props = Get-ItemProperty -LiteralPath $_.PSPath -ErrorAction SilentlyContinue
            if ($props.'Layout File' -and ($AllKbdDlls -contains $props.'Layout File')) {
                Remove-Item -LiteralPath $_.PSPath -Force
                Write-Host "Removed stale keyboard layout KLID $($_.PSChildName) ($($props.'Layout File'))"
            }
        }

        Copy-DllReplaceLocked -Source $builtKbdX64 -Destination (Join-Path $env:SystemRoot "System32\$effectiveKbdDll")
        if (Test-Path -LiteralPath $builtKbdWow64) {
            Copy-DllReplaceLocked -Source $builtKbdWow64 -Destination (Join-Path $env:SystemRoot "SysWOW64\$effectiveKbdDll")
        }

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

        Set-ItemProperty -LiteralPath $i8042Key -Name "LayerDriver KOR" -Value $effectiveKbdDll -Type String
        Write-Host "Set LayerDriver KOR = $effectiveKbdDll (base layout type: $resolvedBaseLayoutType; reboot or sign out/in required to reload 0x04120412 for Win+* hotkeys and password fields)"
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

    Activate-TsfProfile -Clsid $meta.Clsid -ProfileGuid $meta.ProfileGuid
}
