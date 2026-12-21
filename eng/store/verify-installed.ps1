# Read-only identification of a locally installed test copy before WACK.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Report,
    [Parameter(Mandatory)][ValidatePattern('^[A-Fa-f0-9]{64}$')][string]$ReportSha256,
    [Parameter(Mandatory)][ValidateSet('candidate', 'local-test')][string]$Mode,
    [Parameter(Mandatory)][ValidatePattern('^[A-Za-z0-9.-]{3,50}$')][string]$Name
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

if ((Get-FileHash -Algorithm SHA256 -LiteralPath $Report).Hash -ne $ReportSha256) {
    throw 'Build report checksum mismatch'
}
$record = Get-Content -Raw -Encoding utf8 -LiteralPath $Report | ConvertFrom-Json
if ($record.mode -cne $Mode -or $record.target -cne 'x86_64-pc-windows-msvc' -or
    $record.signed -isnot [bool] -or $record.signed -or
    ($Mode -eq 'candidate' -and ($record.dirty -isnot [bool] -or $record.dirty))) {
    throw 'Unexpected build type'
}
$packages = @(Get-AppxPackage -Name $Name | Where-Object { $_.Name -ceq $Name })
if ($packages.Count -ne 1) { throw 'Expected one installed package for this user' }
$package = $packages[0]
if ($package.IsDevelopmentMode -or [string]$package.Architecture -ne 'X64' -or
    [string]$package.Version -cne $record.version -or !$package.InstallLocation) {
    throw 'Unexpected registration, architecture or version'
}
foreach ($file in 'AppxManifest.xml', 'flow_app.exe') {
    $path = Join-Path $package.InstallLocation $file
    $actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash
    if ($record.files.$file -ne $actual) { throw "Installed file differs: $file" }
}
[pscustomobject]@{
    PackageFullName = $package.PackageFullName
    Mode = $record.mode
    Head = $record.head
    Dirty = $record.dirty
    UnsignedMsixSha256 = $record.package
    ManifestSha256 = $record.files.'AppxManifest.xml'
    ExecutableSha256 = $record.files.'flow_app.exe'
}
