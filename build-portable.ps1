# Build portable Windows release binary — Created by justadnan
$ErrorActionPreference = "Stop"
cargo build --release
Copy-Item "target\release\remot2.exe" "run.exe" -Force
Write-Host "[OK] Built portable run.exe"
