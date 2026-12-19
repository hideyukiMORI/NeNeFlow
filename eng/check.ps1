$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location "$PSScriptRoot/.."
if ((rustc -V).Split(" ")[1] -ne (Get-Content eng/rust-version)) { throw "rustc version mismatch" }
$env:PYTHONUTF8='1'
python -B eng/conformance.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --frozen -- -D warnings
cargo test --workspace --release --frozen
