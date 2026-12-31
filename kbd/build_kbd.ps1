[CmdletBinding()]
param(
    [switch]$SkipWow64
)

$ErrorActionPreference = "Stop"
$kbdDir = $PSScriptRoot
$repoRoot = Split-Path -Parent $kbdDir
$srcDir = Join-Path $kbdDir "src"
$distDir = Join-Path $repoRoot "target\kbd"

function Find-VsDevCmd {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
    if (Test-Path -LiteralPath $vswhere) {
        $vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
        if ($vsPath) {
            $devCmd = Join-Path $vsPath "Common7\Tools\VsDevCmd.bat"
            if (Test-Path -LiteralPath $devCmd) {
                return $devCmd
            }
        }
    }
    return $null
}

function Invoke-MsvcBuild {
    param(
        [string]$Arch,
        [string]$OutSubdir,
        [string]$ExtraCFlags = ""
    )

    $outDir = Join-Path $distDir $OutSubdir
    $objDir = Join-Path $outDir "obj"
    New-Item -ItemType Directory -Force -Path $outDir | Out-Null
    New-Item -ItemType Directory -Force -Path $objDir | Out-Null

    $defFile = Join-Path $srcDir "kbd.def"
    $baseVariants = @(
        "colemak_kr_kbd",
        "colemakp_kr_kbd",
        "colemak_caps_kr_kbd",
        "colemakp_caps_kr_kbd"
    )
    $layoutSuffixes = @("", "_101a", "_101b")
    $variants = foreach ($base in $baseVariants) {
        foreach ($suffix in $layoutSuffixes) {
            "$base$suffix"
        }
    }

    $devCmd = Find-VsDevCmd
    $cmds = @()
    if ($devCmd) {
        $cmds += "call `"$devCmd`" -no_logo -arch=$Arch"
    }
    foreach ($name in $variants) {
        $cFile = Join-Path $srcDir "$name.c"
        $objFile = Join-Path $objDir "$name.obj"
        $dllFile = Join-Path $outDir "$name.dll"
        $cmds += "cl.exe /nologo /O2 /GS- /Zl /TC /W4 /WX $ExtraCFlags /I`"$srcDir`" /Fo`"$objFile`" /c `"$cFile`""
        $cmds += "link.exe /nologo /DLL /NOENTRY /SUBSYSTEM:NATIVE /RELEASE /DEBUG:NONE /MERGE:.edata=.data /MERGE:.rdata=.data /MERGE:.text=.data /SECTION:.data,ER /OPT:REF /OPT:ICF /DEF:`"$defFile`" /OUT:`"$dllFile`" `"$objFile`""
    }

    $batPath = Join-Path $objDir "build_$OutSubdir.cmd"
    $cmds -join "`r`n" | Set-Content -LiteralPath $batPath -Encoding ASCII
    cmd.exe /c "`"$batPath`""
    if ($LASTEXITCODE -ne 0) {
        throw "MSVC KBD build failed for $OutSubdir (exit $LASTEXITCODE)"
    }
    Remove-Item -LiteralPath $objDir -Recurse -Force -ErrorAction SilentlyContinue
}

Invoke-MsvcBuild -Arch "amd64" -OutSubdir "x64"
if (-not $SkipWow64) {
    Invoke-MsvcBuild -Arch "x86" -OutSubdir "wow64" -ExtraCFlags "/DBUILD_WOW6432"
}
Get-ChildItem -LiteralPath $distDir -Recurse -Filter "*.dll" | Select-Object FullName, Length | Format-Table -AutoSize
