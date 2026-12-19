$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/.."
if ((rustc -V).Split(" ")[1] -ne (Get-Content eng/rust-version)) { throw "rustc version mismatch" }
git config --local core.hooksPath .githooks
if ($LASTEXITCODE) {exit $LASTEXITCODE}
