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
    [switch]$SkipUserTip
)

$ErrorActionPreference = "Stop"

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

$meta = $VariantMeta[$Variant]
$repoRoot = Split-Path -Parent $PSScriptRoot
$builtDll = Join-Path $repoRoot "target\release\$($meta.Dll)"
$installedDll = Join-Path $InstallDir $meta.Dll
$tip = "0412:$($meta.Clsid)$($meta.ProfileGuid)"

if (-not $NoBuild) {
    Push-Location $repoRoot
    try {
        cargo build --release -p $Variant
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build failed with exit code $LASTEXITCODE"
        }
    } finally {
        Pop-Location
    }
}

if (-not (Test-Path -LiteralPath $builtDll)) {
    throw "Built DLL not found: $builtDll"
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
        Copy-Item -LiteralPath $builtDll -Destination $installedDll -Force -ErrorAction Stop
    } catch {
        if (Test-Path -LiteralPath $installedDll) {
            $backup = "$installedDll.old.$([DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds())"
            Move-Item -LiteralPath $installedDll -Destination $backup -Force
            Copy-Item -LiteralPath $builtDll -Destination $installedDll -Force -ErrorAction Stop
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
