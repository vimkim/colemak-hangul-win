[CmdletBinding()]
param(
    [ValidateSet(
        "colemakp-capslock-unmapped",
        "colemak-capslock-unmapped",
        "colemakp-capslock-to-backspace",
        "colemak-capslock-to-backspace"
    )]
    [string]$Variant = "colemakp-capslock-unmapped",
    [switch]$All,
    [string]$InstallDir = "C:\Program Files\ColemakHangulWin",
    [switch]$SkipUserTip
)

$ErrorActionPreference = "Stop"

$VariantMeta = [ordered]@{
    "colemak-capslock-unmapped" = @{
        Dll = "colemak_capslock_unmapped.dll"
        Clsid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6221}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6231}"
        DisplayName = "Colemak Hangul"
        KbdDll = "colemak_kr_kbd.dll"
    }
    "colemakp-capslock-unmapped" = @{
        Dll = "colemakp_capslock_unmapped.dll"
        Clsid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6222}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6232}"
        DisplayName = "Colemakp Hangul"
        KbdDll = "colemakp_kr_kbd.dll"
    }
    "colemak-capslock-to-backspace" = @{
        Dll = "colemak_capslock_to_backspace.dll"
        Clsid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6223}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6233}"
        DisplayName = "Colemak Hangul (Caps->Bksp)"
        KbdDll = "colemak_caps_kr_kbd.dll"
    }
    "colemakp-capslock-to-backspace" = @{
        Dll = "colemakp_capslock_to_backspace.dll"
        Clsid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6224}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6234}"
        DisplayName = "Colemakp Hangul (Caps->Bksp)"
        KbdDll = "colemakp_caps_kr_kbd.dll"
    }
}

$KbdSuffixes = @("", "_101a", "_101b")
function Get-VariantKbdDlls {
    param([string]$BaseKbdDll)
    $stem = [IO.Path]::GetFileNameWithoutExtension($BaseKbdDll)
    return @($KbdSuffixes | ForEach-Object { "$stem$_.dll" })
}

$targets = if ($All) { @($VariantMeta.Keys) } else { @($Variant) }
$targetKbdDlls = @(
    foreach ($name in $targets) {
        Get-VariantKbdDlls -BaseKbdDll $VariantMeta[$name].KbdDll
    }
)

$layoutsKey = "HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layouts"
$i8042Key = "HKLM:\SYSTEM\CurrentControlSet\Services\i8042prt\Parameters"
$backupKey = "HKLM:\SOFTWARE\ColemakHangulWin"
$backupValueName = "OriginalLayerDriverKOR"

$i8042Props = Get-ItemProperty -LiteralPath $i8042Key -ErrorAction SilentlyContinue
$currentDriver = if ($i8042Props -and $i8042Props.'LayerDriver KOR') { [string]$i8042Props.'LayerDriver KOR' } else { "" }
$needsRestoreDriver = $currentDriver -and ($targetKbdDlls -contains $currentDriver)

$kbdKlidsToRemove = @()
Get-ChildItem -LiteralPath $layoutsKey | ForEach-Object {
    $props = Get-ItemProperty -LiteralPath $_.PSPath -ErrorAction SilentlyContinue
    if ($props.'Layout File' -and ($targetKbdDlls -contains $props.'Layout File')) {
        $kbdKlidsToRemove += $_.PSChildName
    }
}

if (-not $SkipUserTip) {
    $langs = Get-WinUserLanguageList
    $ko = $langs | Where-Object { $_.LanguageTag -eq "ko" } | Select-Object -First 1
    $changed = $false
    if ($ko) {
        foreach ($name in $targets) {
            $meta = $VariantMeta[$name]
            $tip = "0412:$($meta.Clsid)$($meta.ProfileGuid)"
            if ($ko.InputMethodTips -contains $tip) {
                [void]$ko.InputMethodTips.Remove($tip)
                Write-Host "Removed InputMethodTip from ko: $tip"
                $changed = $true
            }
        }
        if ($changed) {
            Set-WinUserLanguageList -LanguageList $langs -Force
        }
    }
    if ($kbdKlidsToRemove.Count -gt 0) {
        $subProps = Get-ItemProperty -LiteralPath "HKCU:\Keyboard Layout\Substitutes" -ErrorAction SilentlyContinue
        if ($subProps -and $subProps.'00000412' -and ($kbdKlidsToRemove -contains $subProps.'00000412')) {
            Remove-ItemProperty -LiteralPath "HKCU:\Keyboard Layout\Substitutes" -Name "00000412" -ErrorAction SilentlyContinue
            Write-Host "Removed HKCU\Keyboard Layout\Substitutes\00000412 ($($subProps.'00000412'))"
        }
    }
}

$needsElevation = $needsRestoreDriver -or ($kbdKlidsToRemove.Count -gt 0)
if (-not $needsElevation) {
    foreach ($name in $targets) {
        $meta = $VariantMeta[$name]
        $installedDll = Join-Path $InstallDir $meta.Dll
        $installedX86Dll = Join-Path (Join-Path $InstallDir "x86") $meta.Dll
        $clsidReg64 = "HKLM:\SOFTWARE\Classes\CLSID\$($meta.Clsid)"
        $clsidReg32 = "HKLM:\SOFTWARE\WOW6432Node\Classes\CLSID\$($meta.Clsid)"
        $hasKbdDll = $false
        foreach ($kd in (Get-VariantKbdDlls -BaseKbdDll $meta.KbdDll)) {
            if (
                (Test-Path -LiteralPath (Join-Path $env:SystemRoot "System32\$kd")) -or
                (Test-Path -LiteralPath (Join-Path $env:SystemRoot "SysWOW64\$kd"))
            ) {
                $hasKbdDll = $true
                break
            }
        }
        if (
            (Test-Path -LiteralPath $installedDll) -or
            (Test-Path -LiteralPath $installedX86Dll) -or
            (Test-Path -LiteralPath $clsidReg64) -or
            (Test-Path -LiteralPath $clsidReg32) -or
            $hasKbdDll
        ) {
            $needsElevation = $true
            break
        }
    }
}

if (-not $needsElevation) {
    Write-Host "Nothing registered to remove for: $($targets -join ', ')"
    exit 0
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
        "-InstallDir", "`"$InstallDir`"",
        "-SkipUserTip"
    )
    if ($All) {
        $argList += "-All"
    } else {
        $argList += @("-Variant", $Variant)
    }
    Write-Host "Requesting elevation to unregister: $($targets -join ', ')..."
    $elevated = Start-Process -FilePath $pwshExe -Verb RunAs -Wait -PassThru -ArgumentList $argList
    if ($elevated.ExitCode -ne 0) {
        throw "Elevated uninstall failed with exit code $($elevated.ExitCode)"
    }
    exit 0
}

if ($needsRestoreDriver) {
    $backupProps = Get-ItemProperty -LiteralPath $backupKey -ErrorAction SilentlyContinue
    $origDriver = if ($backupProps -and $backupProps.$backupValueName -and -not [string]::IsNullOrWhiteSpace([string]$backupProps.$backupValueName)) {
        [string]$backupProps.$backupValueName
    } else {
        "kbd103.dll"
    }
    Set-ItemProperty -LiteralPath $i8042Key -Name "LayerDriver KOR" -Value $origDriver -Type String
    if ($backupProps -and $null -ne $backupProps.$backupValueName) {
        Remove-ItemProperty -LiteralPath $backupKey -Name $backupValueName -ErrorAction SilentlyContinue
    }
    if ($backupProps -and $null -ne $backupProps.Original0412LayoutFile) {
        Remove-ItemProperty -LiteralPath $backupKey -Name "Original0412LayoutFile" -ErrorAction SilentlyContinue
    }
    if (Test-Path -LiteralPath $backupKey) {
        $remaining = (Get-Item -LiteralPath $backupKey).Property
        $subKeys = (Get-Item -LiteralPath $backupKey).SubKeyCount
        if (($null -eq $remaining -or $remaining.Count -eq 0) -and $subKeys -eq 0) {
            Remove-Item -LiteralPath $backupKey -Force -ErrorAction SilentlyContinue
        }
    }
    Write-Warning "Restored LayerDriver KOR to '$origDriver'. Reboot or sign out/in to reload the default Korean base layout."
}

$sys32Regsvr = Join-Path $env:SystemRoot "System32\regsvr32.exe"
$sysWow64Regsvr = Join-Path $env:SystemRoot "SysWOW64\regsvr32.exe"

foreach ($name in $targets) {
    $meta = $VariantMeta[$name]
    foreach ($entry in @(
        @{ Path = (Join-Path $InstallDir $meta.Dll); Regsvr = $sys32Regsvr; Label = "x64" },
        @{ Path = (Join-Path (Join-Path $InstallDir "x86") $meta.Dll); Regsvr = $sysWow64Regsvr; Label = "x86/WOW64" }
    )) {
        if ((Test-Path -LiteralPath $entry.Path) -and (Test-Path -LiteralPath $entry.Regsvr)) {
            $proc = Start-Process -FilePath $entry.Regsvr -ArgumentList @("/u", "/s", "`"$($entry.Path)`"") -Wait -PassThru
            if ($proc.ExitCode -ne 0) {
                throw "$($entry.Regsvr) /u failed for '$($entry.Path)' with exit code $($proc.ExitCode)"
            }
            try {
                Remove-Item -LiteralPath $entry.Path -Force
                Write-Host "Unregistered and removed [$($entry.Label)] $($entry.Path)"
            } catch {
                Write-Warning "Unregistered [$($entry.Label)] $($entry.Path), but the file is still in use by running apps; delete it after signing out."
            }
        } else {
            Write-Host "DLL not present [$($entry.Label)] at $($entry.Path)"
        }
    }
    $variantKbdDlls = Get-VariantKbdDlls -BaseKbdDll $meta.KbdDll
    Get-ChildItem -LiteralPath $layoutsKey | ForEach-Object {
        $props = Get-ItemProperty -LiteralPath $_.PSPath -ErrorAction SilentlyContinue
        if ($props.'Layout File' -and ($variantKbdDlls -contains $props.'Layout File')) {
            Remove-Item -LiteralPath $_.PSPath -Force
            Write-Host "Removed stale keyboard layout $($_.PSChildName) ($($props.'Layout File'))"
        }
    }
    foreach ($kd in $variantKbdDlls) {
        foreach ($sysDir in @("System32", "SysWOW64")) {
            $kbdPath = Join-Path $env:SystemRoot "$sysDir\$kd"
            if (Test-Path -LiteralPath $kbdPath) {
                try {
                    Remove-Item -LiteralPath $kbdPath -Force -ErrorAction Stop
                    Write-Host "Removed $kbdPath"
                } catch {
                    Write-Warning "Could not remove $kbdPath (still in use until reboot); delete it after signing out or rebooting."
                }
            }
        }
    }
}
