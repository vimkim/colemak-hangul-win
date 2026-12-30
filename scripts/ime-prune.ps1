[CmdletBinding()]
param(
    [ValidateSet(
        "colemakp-capslock-unmapped",
        "colemak-capslock-unmapped",
        "colemakp-capslock-to-backspace",
        "colemak-capslock-to-backspace"
    )]
    [string]$Variant,
    [string]$KeepTip,
    [switch]$Status,
    [switch]$DryRun,
    [switch]$Force,
    [switch]$NoPreserveUiLanguage,
    [switch]$InstallToPath,
    [switch]$Help
)

$ErrorActionPreference = "Stop"

$VariantMeta = [ordered]@{
    "colemakp-capslock-unmapped" = @{
        Clsid       = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6222}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6232}"
        DisplayName = "Colemakp Hangul"
    }
    "colemak-capslock-unmapped" = @{
        Clsid       = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6221}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6231}"
        DisplayName = "Colemak Hangul"
    }
    "colemakp-capslock-to-backspace" = @{
        Clsid       = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6224}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6234}"
        DisplayName = "Colemakp Hangul (Caps->Bksp)"
    }
    "colemak-capslock-to-backspace" = @{
        Clsid       = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6223}"
        ProfileGuid = "{9C4E7F2A-3B18-4D6C-A251-7E0B4F8D6233}"
        DisplayName = "Colemak Hangul (Caps->Bksp)"
    }
}

if ($Help) {
    @"
Usage: ime-prune [options]

Remove all other Windows input methods and keep only a single Colemak Hangul Win TIP.
Also detects and flushes "ghost" keyboard layouts that Windows sometimes adds.

Options:
  -Variant <name>         Target Colemak Hangul Win variant (auto-detected if omitted).
                          Values: $($VariantMeta.Keys -join ', ')
  -KeepTip <tip>          Explicit InputMethodTip to keep (overrides -Variant).
  -Status                 Show current IME, language, registry, and HKL state only.
  -DryRun                 Show planned changes without modifying Windows settings.
  -Force                  Force ghost-layout add-then-remove flush cycle even if clean.
  -NoPreserveUiLanguage   Do not set WinUILanguageOverride to current UICulture.
  -InstallToPath          Install ime-prune.ps1/.cmd to ~\.local\bin and User PATH.
  -Help                   Show this help message and exit.
"@ | Write-Host
    exit 0
}

if (-not ("ColemakHangulWinImeNative" -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;

public static class ColemakHangulWinImeNative {
    public static readonly IntPtr HWND_BROADCAST = new IntPtr(0xFFFF);
    public const uint WM_SETTINGCHANGE = 0x001A;
    public const uint SMTO_ABORTIFHUNG = 0x0002;

    [DllImport("user32.dll")]
    public static extern int GetKeyboardLayoutList(int nBuff, [Out] IntPtr[] lpList);

    [DllImport("user32.dll")]
    public static extern IntPtr GetKeyboardLayout(uint idThread);

    [DllImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    public static extern bool UnloadKeyboardLayout(IntPtr hkl);

    [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    public static extern IntPtr SendMessageTimeoutW(
        IntPtr hWnd,
        uint Msg,
        UIntPtr wParam,
        string lParam,
        uint fuFlags,
        uint uTimeout,
        out UIntPtr lpdwResult
    );
}
"@
}

function Get-UnsignedHkl {
    param([IntPtr]$Hkl)
    return ([int64]$Hkl.ToInt64() -band 0xFFFFFFFFL)
}

function Format-Hkl {
    param([int64]$Value)
    return ("0x{0:X8}" -f ($Value -band 0xFFFFFFFFL))
}

function Get-TipRegistryPath {
    param([string]$Tip)
    if ($Tip -match '^([0-9A-Fa-f]{4}):(\{[0-9A-Fa-f-]+\})(\{[0-9A-Fa-f-]+\})$') {
        $langHex = $Matches[1].ToLowerInvariant()
        $clsid = $Matches[2].ToUpperInvariant()
        $profile = $Matches[3].ToUpperInvariant()
        return "HKLM:\SOFTWARE\Microsoft\CTF\TIP\$clsid\LanguageProfile\0x0000$langHex\$profile"
    }
    return $null
}

function Resolve-TipLabel {
    param([string]$Tip)
    $tsfPath = Get-TipRegistryPath -Tip $Tip
    if ($tsfPath -and (Test-Path -LiteralPath $tsfPath)) {
        $props = Get-ItemProperty -LiteralPath $tsfPath -ErrorAction SilentlyContinue
        if ($props -and $props.Description) {
            return [string]$props.Description
        }
    }
    if ($Tip -match '^[0-9A-Fa-f]{4}:([0-9A-Fa-f]{8})$') {
        $klid = $Matches[1].ToUpperInvariant()
        $layoutPath = "HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layouts\$klid"
        if (Test-Path -LiteralPath $layoutPath) {
            $props = Get-ItemProperty -LiteralPath $layoutPath -ErrorAction SilentlyContinue
            if ($props -and $props.'Layout Text') {
                return [string]$props.'Layout Text'
            }
        }
    }
    return "(unknown)"
}

function Resolve-KlidLabel {
    param([string]$Klid)
    $layoutPath = "HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layouts\$Klid"
    if (Test-Path -LiteralPath $layoutPath) {
        $props = Get-ItemProperty -LiteralPath $layoutPath -ErrorAction SilentlyContinue
        if ($props -and $props.'Layout Text') {
            return [string]$props.'Layout Text'
        }
    }
    return "(unknown)"
}

function Get-RegistryValuesOrdered {
    param([string]$SubKeyPath)
    $result = [ordered]@{}
    $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($SubKeyPath, $false)
    if ($null -eq $key) {
        return $result
    }
    try {
        foreach ($name in ($key.GetValueNames() | Sort-Object)) {
            $result[$name] = [string]$key.GetValue($name)
        }
    } finally {
        $key.Close()
    }
    return $result
}

function Get-LoadedHkls {
    $count = [ColemakHangulWinImeNative]::GetKeyboardLayoutList(0, $null)
    if ($count -le 0) {
        return @()
    }
    $buf = New-Object IntPtr[] $count
    [void][ColemakHangulWinImeNative]::GetKeyboardLayoutList($count, $buf)
    $items = @()
    foreach ($ptr in $buf) {
        $u32 = Get-UnsignedHkl -Hkl $ptr
        $items += [PSCustomObject]@{
            Pointer = $ptr
            Value   = $u32
            Hex     = Format-Hkl -Value $u32
            LangId  = [int]($u32 -band 0xFFFFL)
            Layout  = [int](($u32 -shr 16) -band 0xFFFFL)
        }
    }
    return $items
}

function Get-ImeState {
    $langsRaw = Get-WinUserLanguageList
    $langs = [System.Collections.Generic.List[object]]::new()
    foreach ($item in $langsRaw) {
        $langs.Add($item)
    }
    $defaultOverride = Get-WinDefaultInputMethodOverride
    $uiOverride = Get-WinUILanguageOverride
    $uiCulture = (Get-UICulture).Name
    $preload = Get-RegistryValuesOrdered -SubKeyPath "Keyboard Layout\Preload"
    $substitutes = Get-RegistryValuesOrdered -SubKeyPath "Keyboard Layout\Substitutes"
    $ctfSort = Get-RegistryValuesOrdered -SubKeyPath "Software\Microsoft\CTF\SortOrder\Language"
    $loadedHkls = @(Get-LoadedHkls)
    $currentHkl = Get-UnsignedHkl -Hkl ([ColemakHangulWinImeNative]::GetKeyboardLayout(0))

    return [PSCustomObject]@{
        Languages       = $langs.ToArray()
        DefaultOverride = $defaultOverride
        UiOverride      = $uiOverride
        UiCulture       = $uiCulture
        Preload         = $preload
        Substitutes     = $substitutes
        CtfSortLanguage = $ctfSort
        LoadedHkls      = $loadedHkls
        CurrentHkl      = Format-Hkl -Value $currentHkl
    }
}

function Show-ImeState {
    param(
        [string]$Title,
        $State
    )
    Write-Host "=== $Title ==="
    Write-Host "UI Culture          : $($State.UiCulture)"
    Write-Host "UI Language Override: $(if ($State.UiOverride) { $State.UiOverride.Name } else { '(unset)' })"
    $defTip = if ($State.DefaultOverride -and $State.DefaultOverride.InputMethodTip) {
        "$($State.DefaultOverride.InputMethodTip) [$(Resolve-TipLabel -Tip $State.DefaultOverride.InputMethodTip)]"
    } else {
        "(unset)"
    }
    Write-Host "Default IME Override: $defTip"
    Write-Host "User Languages:"
    foreach ($l in $State.Languages) {
        Write-Host "  - $($l.LanguageTag) ($($l.Autonym))"
        foreach ($tip in $l.InputMethodTips) {
            Write-Host "      $tip [$(Resolve-TipLabel -Tip $tip)]"
        }
    }
    Write-Host "HKCU\Keyboard Layout\Preload:"
    if ($State.Preload.Count -eq 0) {
        Write-Host "  (empty)"
    } else {
        foreach ($k in $State.Preload.Keys) {
            $v = $State.Preload[$k]
            Write-Host "  $k = $v [$(Resolve-KlidLabel -Klid $v)]"
        }
    }
    Write-Host "HKCU\Keyboard Layout\Substitutes:"
    if ($State.Substitutes.Count -eq 0) {
        Write-Host "  (empty)"
    } else {
        foreach ($k in $State.Substitutes.Keys) {
            $v = $State.Substitutes[$k]
            Write-Host "  $k = $v [$(Resolve-KlidLabel -Klid $v)]"
        }
    }
    Write-Host "HKCU\Software\Microsoft\CTF\SortOrder\Language:"
    if ($State.CtfSortLanguage.Count -eq 0) {
        Write-Host "  (empty)"
    } else {
        foreach ($k in $State.CtfSortLanguage.Keys) {
            Write-Host "  $k = $($State.CtfSortLanguage[$k])"
        }
    }
    Write-Host "Loaded Session HKLs (current thread: $($State.CurrentHkl)):"
    foreach ($h in $State.LoadedHkls) {
        Write-Host ("  {0} (lang=0x{1:X4}, layout=0x{2:X4})" -f $h.Hex, $h.LangId, $h.Layout)
    }
}

function Resolve-TargetTip {
    if ($KeepTip) {
        $label = Resolve-TipLabel -Tip $KeepTip
        return [PSCustomObject]@{
            Tip     = $KeepTip
            Label   = $label
            Variant = "(custom)"
        }
    }

    if ($Variant) {
        $m = $VariantMeta[$Variant]
        $tip = "0412:$($m.Clsid)$($m.ProfileGuid)"
        return [PSCustomObject]@{
            Tip     = $tip
            Label   = $m.DisplayName
            Variant = $Variant
        }
    }

    foreach ($name in $VariantMeta.Keys) {
        $m = $VariantMeta[$name]
        $tip = "0412:$($m.Clsid)$($m.ProfileGuid)"
        $regPath = Get-TipRegistryPath -Tip $tip
        if ($regPath -and (Test-Path -LiteralPath $regPath)) {
            return [PSCustomObject]@{
                Tip     = $tip
                Label   = $m.DisplayName
                Variant = $name
            }
        }
    }

    throw "No installed Colemak Hangul Win variant found in HKLM. Install one first (e.g. 'just install') or specify -KeepTip."
}

function Assert-TargetTipRegistered {
    param([string]$Tip)
    $tsfPath = Get-TipRegistryPath -Tip $Tip
    if ($tsfPath) {
        if (-not (Test-Path -LiteralPath $tsfPath)) {
            throw "Target TIP is not registered in HKLM: $Tip ($tsfPath)"
        }
        return
    }
    if ($Tip -match '^[0-9A-Fa-f]{4}:([0-9A-Fa-f]{8})$') {
        $klid = $Matches[1].ToUpperInvariant()
        $layoutPath = "HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layouts\$klid"
        if (-not (Test-Path -LiteralPath $layoutPath)) {
            throw "Target keyboard layout is not registered in HKLM: $Tip ($layoutPath)"
        }
        return
    }
    throw "Unrecognized InputMethodTip format: $Tip"
}

function Get-LangIdFromKlid {
    param([string]$Klid)
    if ($Klid -match '([0-9A-Fa-f]{4})$') {
        return [Convert]::ToInt32($Matches[1], 16)
    }
    return $null
}

function Get-GhostLangTags {
    param($State)
    $listedLangIds = [System.Collections.Generic.HashSet[int]]::new()
    foreach ($l in $State.Languages) {
        try {
            $ci = [System.Globalization.CultureInfo]::GetCultureInfo($l.LanguageTag)
            [void]$listedLangIds.Add($ci.LCID -band 0xFFFF)
        } catch {
            # Ignore unparseable tags
        }
    }

    $ghostIds = [System.Collections.Generic.HashSet[int]]::new()
    foreach ($v in $State.Preload.Values) {
        $id = Get-LangIdFromKlid -Klid $v
        if ($null -ne $id -and $id -ne 0x0412 -and -not $listedLangIds.Contains($id)) {
            [void]$ghostIds.Add($id)
        }
    }
    foreach ($k in $State.Substitutes.Keys) {
        $id = Get-LangIdFromKlid -Klid $k
        if ($null -ne $id -and $id -ne 0x0412 -and -not $listedLangIds.Contains($id)) {
            [void]$ghostIds.Add($id)
        }
    }
    foreach ($v in $State.CtfSortLanguage.Values) {
        $id = Get-LangIdFromKlid -Klid $v
        if ($null -ne $id -and $id -ne 0x0412 -and -not $listedLangIds.Contains($id)) {
            [void]$ghostIds.Add($id)
        }
    }
    foreach ($h in $State.LoadedHkls) {
        if ($h.LangId -ne 0x0412 -and -not $listedLangIds.Contains($h.LangId)) {
            [void]$ghostIds.Add($h.LangId)
        }
    }

    $tags = [System.Collections.Generic.List[string]]::new()
    foreach ($id in ($ghostIds | Sort-Object)) {
        try {
            $name = [System.Globalization.CultureInfo]::GetCultureInfo($id).Name
            if ($name -and -not $tags.Contains($name)) {
                $tags.Add($name)
            }
        } catch {
            # Ignore unknown LCIDs
        }
    }
    return @($tags)
}

function Remove-StaleKeyboardLayoutRegistry {
    param([switch]$DryRunOnly)
    $removed = @()

    $subKey = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Keyboard Layout\Substitutes", (-not $DryRunOnly))
    if ($null -ne $subKey) {
        try {
            foreach ($name in @($subKey.GetValueNames())) {
                if ($name -notmatch '^(?i)00000412$') {
                    $val = [string]$subKey.GetValue($name)
                    $removed += "Substitutes\$name=$val"
                    if (-not $DryRunOnly) {
                        $subKey.DeleteValue($name, $false)
                    }
                }
            }
        } finally {
            $subKey.Close()
        }
    }

    $preloadKey = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Keyboard Layout\Preload", (-not $DryRunOnly))
    if ($null -ne $preloadKey) {
        try {
            $names = @($preloadKey.GetValueNames())
            $has0412 = $false
            foreach ($name in $names) {
                $val = [string]$preloadKey.GetValue($name)
                if ($val -match '(?i)0412$') {
                    $has0412 = $true
                } else {
                    $removed += "Preload\$name=$val"
                    if (-not $DryRunOnly) {
                        $preloadKey.DeleteValue($name, $false)
                    }
                }
            }
            if (-not $DryRunOnly -and $names.Count -gt 0 -and -not $has0412) {
                $preloadKey.SetValue("1", "00000412", [Microsoft.Win32.RegistryValueKind]::String)
            }
        } finally {
            $preloadKey.Close()
        }
    }

    return $removed
}

function Install-SelfToPath {
    param([switch]$DryRunOnly)
    $binDir = Join-Path $env:USERPROFILE ".local\bin"
    $destPs1 = Join-Path $binDir "ime-prune.ps1"
    $destCmd = Join-Path $binDir "ime-prune.cmd"
    $cmdContent = @'
@echo off
where.exe pwsh >nul 2>&1
if not errorlevel 1 (
    pwsh -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0ime-prune.ps1" %*
) else (
    powershell -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0ime-prune.ps1" %*
)
'@

    Write-Host "Installing ime-prune helper to: $binDir"
    if ($DryRunOnly) {
        Write-Host "  [DryRun] Would ensure directory: $binDir"
        Write-Host "  [DryRun] Would copy '$PSCommandPath' -> '$destPs1'"
        Write-Host "  [DryRun] Would write wrapper: $destCmd"
    } else {
        New-Item -ItemType Directory -Force -Path $binDir | Out-Null
        $srcResolved = (Resolve-Path -LiteralPath $PSCommandPath).Path
        $sameFile = (Test-Path -LiteralPath $destPs1) -and ((Resolve-Path -LiteralPath $destPs1).Path -ieq $srcResolved)
        if (-not $sameFile) {
            Copy-Item -LiteralPath $PSCommandPath -Destination $destPs1 -Force
            Write-Host "  Copied script : $destPs1"
        } else {
            Write-Host "  Script already in place: $destPs1"
        }
        Set-Content -LiteralPath $destCmd -Value $cmdContent -Encoding ASCII -NoNewline
        Add-Content -LiteralPath $destCmd -Value "" -Encoding ASCII
        Write-Host "  Wrote wrapper : $destCmd"
    }

    $envKey = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey("Environment", (-not $DryRunOnly))
    if ($null -eq $envKey) {
        throw "Could not open HKCU:\Environment"
    }
    try {
        $rawPath = [string]$envKey.GetValue("Path", "", [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        $valueKind = if ($envKey.GetValueNames() -contains "Path") {
            $envKey.GetValueKind("Path")
        } else {
            [Microsoft.Win32.RegistryValueKind]::ExpandString
        }
        $normalizedTarget = $binDir.TrimEnd('\')
        $entries = @($rawPath -split ';' | Where-Object { $_ -ne '' })
        $exists = $false
        foreach ($entry in $entries) {
            $expanded = [Environment]::ExpandEnvironmentVariables($entry).TrimEnd('\')
            if ($expanded -ieq $normalizedTarget) {
                $exists = $true
                break
            }
        }
        if ($exists) {
            Write-Host "  User PATH already contains: $binDir"
        } else {
            $newPath = if ($rawPath -and -not $rawPath.EndsWith(';')) {
                "$rawPath;$binDir"
            } elseif ($rawPath) {
                "$rawPath$binDir"
            } else {
                $binDir
            }
            if ($DryRunOnly) {
                Write-Host "  [DryRun] Would append '$binDir' to HKCU:\Environment\Path ($valueKind)"
            } else {
                $envKey.SetValue("Path", $newPath, $valueKind)
                $result = [UIntPtr]::Zero
                [void][ColemakHangulWinImeNative]::SendMessageTimeoutW(
                    [ColemakHangulWinImeNative]::HWND_BROADCAST,
                    [ColemakHangulWinImeNative]::WM_SETTINGCHANGE,
                    [UIntPtr]::Zero,
                    "Environment",
                    [ColemakHangulWinImeNative]::SMTO_ABORTIFHUNG,
                    5000,
                    [ref]$result
                )
                Write-Host "  Added to User PATH ($valueKind) and broadcast WM_SETTINGCHANGE: $binDir"
            }
        }
    } finally {
        $envKey.Close()
    }
}

if ($InstallToPath) {
    Install-SelfToPath -DryRunOnly:$DryRun
    exit 0
}

$before = Get-ImeState
if ($Status) {
    Show-ImeState -Title "Current Windows IME State" -State $before
    exit 0
}

$target = Resolve-TargetTip
Assert-TargetTipRegistered -Tip $target.Tip

Write-Host "Target IME to keep: $($target.Label) ($($target.Tip))"
Show-ImeState -Title "Before" -State $before

$removedTips = @()
foreach ($l in $before.Languages) {
    foreach ($tip in $l.InputMethodTips) {
        if ($tip -ine $target.Tip) {
            $removedTips += "$($l.LanguageTag): $tip [$(Resolve-TipLabel -Tip $tip)]"
        }
    }
}

$ghostTags = @(Get-GhostLangTags -State $before)
$flushTags = @($ghostTags)
if ($Force -and $flushTags.Count -eq 0) {
    $flushTags = @("en-US")
}

$needsUiOverride = (-not $NoPreserveUiLanguage) -and (-not $before.UiOverride) -and ($before.UiCulture -notlike "ko*")

if ($DryRun) {
    Write-Host ""
    Write-Host "=== DryRun Plan ==="
    if ($needsUiOverride) {
        Write-Host "  - Would set WinUILanguageOverride to '$($before.UiCulture)'"
    } else {
        Write-Host "  - WinUILanguageOverride: unchanged ($(if ($before.UiOverride) { $before.UiOverride.Name } else { 'skipped' }))"
    }
    if ($removedTips.Count -gt 0) {
        Write-Host "  - Would remove InputMethodTips:"
        foreach ($rt in $removedTips) { Write-Host "      $rt" }
    } else {
        Write-Host "  - InputMethodTips: already only target"
    }
    if ($flushTags.Count -gt 0) {
        Write-Host "  - Would run ghost-layout flush cycle (add then remove): $($flushTags -join ', ')"
    }
    $stalePreview = @(Remove-StaleKeyboardLayoutRegistry -DryRunOnly)
    if ($stalePreview.Count -gt 0) {
        Write-Host "  - Would remove stale registry values:"
        foreach ($s in $stalePreview) { Write-Host "      $s" }
    }
    $hklsToUnload = @($before.LoadedHkls | Where-Object { $_.LangId -ne 0x0412 })
    if ($hklsToUnload.Count -gt 0) {
        Write-Host "  - Would unload session HKLs: $(($hklsToUnload | ForEach-Object { $_.Hex }) -join ', ')"
    }
    Write-Host "  - Would set WinUserLanguageList to ko with only $($target.Tip)"
    Write-Host "  - Would set WinDefaultInputMethodOverride to $($target.Tip)"
    exit 0
}

Write-Host ""
Write-Host "=== Applying Changes ==="

if ($needsUiOverride) {
    Set-WinUILanguageOverride -Language $before.UiCulture
    Write-Host "Set WinUILanguageOverride to '$($before.UiCulture)' to preserve display language."
}

if ($flushTags.Count -gt 0) {
    Write-Host "Running ghost-layout flush cycle (add then remove): $($flushTags -join ', ')"
    $tmpList = New-WinUserLanguageList -Language "ko"
    $tmpList[0].InputMethodTips.Clear()
    $tmpList[0].InputMethodTips.Add($target.Tip)
    foreach ($tag in $flushTags) {
        $extra = New-WinUserLanguageList -Language $tag
        if ($extra.Count -gt 0) {
            $tmpList.Add($extra[0])
        }
    }
    Set-WinUserLanguageList -LanguageList $tmpList -Force
    Start-Sleep -Milliseconds 300
}

$removedRegPre = @(Remove-StaleKeyboardLayoutRegistry)
if ($removedRegPre.Count -gt 0) {
    Write-Host "Removed stale registry entries (pre): $($removedRegPre -join ', ')"
}

$cleanList = New-WinUserLanguageList -Language "ko"
$cleanList[0].InputMethodTips.Clear()
$cleanList[0].InputMethodTips.Add($target.Tip)
Set-WinUserLanguageList -LanguageList $cleanList -Force
Write-Host "Set WinUserLanguageList to ko with only: $($target.Tip)"

Set-WinDefaultInputMethodOverride -InputTip $target.Tip
Write-Host "Set WinDefaultInputMethodOverride to: $($target.Tip)"

$removedRegPost = @(Remove-StaleKeyboardLayoutRegistry)
if ($removedRegPost.Count -gt 0) {
    Write-Host "Removed stale registry entries (post): $($removedRegPost -join ', ')"
}

$unloaded = @()
$failedUnload = @()
foreach ($h in (Get-LoadedHkls)) {
    if ($h.LangId -ne 0x0412) {
        $ok = [ColemakHangulWinImeNative]::UnloadKeyboardLayout($h.Pointer)
        if ($ok) {
            $unloaded += $h.Hex
        } else {
            $failedUnload += $h.Hex
        }
    }
}
if ($unloaded.Count -gt 0) {
    Write-Host "Unloaded session HKLs: $($unloaded -join ', ')"
}
if ($failedUnload.Count -gt 0) {
    Write-Warning "Could not immediately unload HKLs (may clear after sign-out/restart): $($failedUnload -join ', ')"
}

Write-Host ""
$after = Get-ImeState
Show-ImeState -Title "After" -State $after

Write-Host ""
Write-Host "=== Summary ==="
if ($removedTips.Count -gt 0) {
    Write-Host "Removed InputMethodTips:"
    foreach ($rt in $removedTips) { Write-Host "  - $rt" }
} else {
    Write-Host "Removed InputMethodTips: (none; list was already clean)"
}
Write-Host "Kept: ko / $($target.Label) ($($target.Tip))"
Write-Host "UI Language Override: $(if ($after.UiOverride) { $after.UiOverride.Name } else { '(unset)' })"
if ($failedUnload.Count -gt 0) {
    Write-Host "Note: Running apps may keep old HKLs until you sign out or restart."
}
