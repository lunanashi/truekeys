$ErrorActionPreference = "Stop"

function Invoke-Step {
    param([string]$Command)
    Write-Host ">>> $Command" -ForegroundColor Cyan
    Invoke-Expression $Command
    if ($LASTEXITCODE -ne 0) {
        throw "Command failed with exit code ${LASTEXITCODE}: $Command"
    }
}

Push-Location $PSScriptRoot
try {
    Invoke-Step "cargo build --release -p truekeys-runtime --features standin --target-dir target/standin"
    Invoke-Step "python3 tools/build_icon_library.py"

    Push-Location "installer"
    try {
        Invoke-Step "cargo zigbuild --release --target x86_64-unknown-linux-gnu"
        Invoke-Step "cargo xwin build --release --target x86_64-pc-windows-msvc"
    }
    finally {
        Pop-Location
    }

    Invoke-Step "python3 tools/package_release.py"
}
finally {
    Pop-Location
}