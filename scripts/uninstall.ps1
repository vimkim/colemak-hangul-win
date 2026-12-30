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

$targets = if ($All) { @($VariantMeta.Keys) } else { @($Variant) }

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
}

$needsElevation = $false
foreach ($name in $targets) {
    $meta = $VariantMeta[$name]
    $installedDll = Join-Path $InstallDir $meta.Dll
    $clsidReg = "Registry::HKEY_CLASSES_ROOT\CLSID\$($meta.Clsid)"
    if ((Test-Path -LiteralPath $installedDll) -or (Test-Path -LiteralPath $clsidReg)) {
        $needsElevation = $true
        break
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

foreach ($name in $targets) {
    $meta = $VariantMeta[$name]
    $installedDll = Join-Path $InstallDir $meta.Dll
    if (Test-Path -LiteralPath $installedDll) {
        $proc = Start-Process -FilePath "regsvr32.exe" -ArgumentList @("/u", "/s", "`"$installedDll`"") -Wait -PassThru
        if ($proc.ExitCode -ne 0) {
            throw "regsvr32 /u failed for '$installedDll' with exit code $($proc.ExitCode)"
        }
        try {
            Remove-Item -LiteralPath $installedDll -Force
            Write-Host "Unregistered and removed $installedDll"
        } catch {
            Write-Warning "Unregistered $installedDll, but the file is still in use by running apps; delete it after signing out."
        }
    } else {
        Write-Host "DLL not present at $installedDll"
    }
}
