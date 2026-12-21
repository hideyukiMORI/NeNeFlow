# Verify the Release executable before placing it in a package.
param(
    [Parameter(Mandatory)][string]$Binary,
    [Parameter(Mandatory)][string]$Version
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$info = (Get-Item -LiteralPath $Binary).VersionInfo
if ($info.FileVersion -cne $Version -or $info.ProductVersion -cne $Version -or
    $info.ProductName -cne 'NeNe Flow' -or $info.OriginalFilename -cne 'flow_app.exe') {
    throw 'VERSIONINFO mismatch'
}
$reader = [IO.BinaryReader]::new([IO.File]::OpenRead($Binary))
try {
    if ($reader.ReadUInt16() -ne 0x5a4d) { throw 'Missing MZ header' }
    $reader.BaseStream.Position = 0x3c
    $reader.BaseStream.Position = $reader.ReadUInt32()
    if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) {
        throw 'Expected a Windows x64 executable'
    }
} finally {
    $reader.Dispose()
}
$locator = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
$dumpbin = & $locator -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -find 'VC\Tools\MSVC\**\bin\Hostx64\x64\dumpbin.exe' | Select-Object -First 1
if (!$dumpbin) { throw 'Install the Visual C++ x64 build tools to inspect imports' }
$allowed = @(
    'oleaut32.dll','user32.dll','kernel32.dll','uiautomationcore.dll','ole32.dll',
    'ntdll.dll','combase.dll','gdi32.dll','bcryptprimitives.dll',
    'api-ms-win-core-synch-l1-2-0.dll','shell32.dll','d3d11.dll','dxgi.dll',
    'd2d1.dll','dwrite.dll','dwmapi.dll','advapi32.dll','comctl32.dll'
)
$imports = @(& $dumpbin /nologo /dependents $Binary | ForEach-Object {
    if ($_ -match '^\s+(\S+\.dll)\s*$') { $Matches[1].ToLowerInvariant() }
})
if ($imports -notcontains 'kernel32.dll') { throw 'Could not identify PE dependencies' }
foreach ($library in $imports) {
    if ($library -notin $allowed) { throw "Undeclared runtime dependency $library" }
}
$imports | Sort-Object -Unique
