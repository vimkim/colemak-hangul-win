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
$builtX86Dll = Join-Path $repoRoot "target\i686-pc-windows-msvc\release\$($meta.Dll)"
$installedDll = Join-Path $InstallDir $meta.Dll
$x86InstallDir = Join-Path $InstallDir "x86"
$installedX86Dll = Join-Path $x86InstallDir $meta.Dll
$sysWow64Regsvr = Join-Path $env:SystemRoot "SysWOW64\regsvr32.exe"
$sys32Regsvr = Join-Path $env:SystemRoot "System32\regsvr32.exe"
$installX86 = (-not $SkipWow64) -and (Test-Path -LiteralPath $sysWow64Regsvr)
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

function Install-And-RegisterDll {
    param(
        [Parameter(Mandatory = $true)][string]$Source,
        [Parameter(Mandatory = $true)][string]$Destination,
        [Parameter(Mandatory = $true)][string]$RegsvrExe,
        [Parameter(Mandatory = $true)][string]$Label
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
    $proc = Start-Process -FilePath $RegsvrExe -ArgumentList @("/s", "`"$Destination`"") -Wait -PassThru
    if ($proc.ExitCode -ne 0) {
        throw "$RegsvrExe failed for '$Destination' with exit code $($proc.ExitCode) (0x$($proc.ExitCode.ToString('X8')))"
    }
    Write-Host "Registered $Label ($Destination)"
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
