param(
    [ValidateSet("check", "test", "demo", "validate-sample", "fmt", "env", "all")]
    [string]$Mode = "all"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

function Run-Step([string]$Name, [scriptblock]$Action) {
    Write-Host ""
    Write-Host "==> $Name" -ForegroundColor Cyan
    & $Action
    if ($LASTEXITCODE -ne 0) {
        throw "Step failed: $Name (exit code $LASTEXITCODE)"
    }
}

Write-Host "Windows Kernel Researcher automation" -ForegroundColor Green
Write-Host "Root: $root"

if ($Mode -in @("env", "all")) {
    $envScript = Join-Path $PSScriptRoot "check-env.ps1"
    if (Test-Path $envScript) {
        Run-Step "Environment check" { & $envScript }
    } else {
        Write-Host "Skipping env check (scripts/check-env.ps1 not found)" -ForegroundColor Yellow
    }
}

if ($Mode -in @("fmt", "all")) {
    Run-Step "Cargo fmt (check)" { cargo fmt --all -- --check }
}

if ($Mode -in @("check", "all")) {
    Run-Step "Cargo check (workspace)" { cargo check --workspace }
}

if ($Mode -in @("test", "all")) {
    Run-Step "Cargo test (workspace)" { cargo test --workspace }
}

if ($Mode -in @("demo", "all")) {
    Run-Step "Driver analyzer demo" {
        cargo run -p driver-analyzer -- demo `
            --baseline data/demo-baseline.json `
            --current data/demo-current.json `
            --output reports/demo-report.json
    }
}

if ($Mode -in @("validate-sample", "all")) {
    Run-Step "Module 05 validate sample evidence" {
        cargo run -p module-05-memory-forensics -- validate `
            --evidence crates/module-05-memory-forensics/data/sample_evidence.json
    }
    Run-Step "Module 05 analyze sample evidence" {
        cargo run -p module-05-memory-forensics -- analyze `
            --evidence crates/module-05-memory-forensics/data/sample_evidence.json `
            --inventory crates/module-05-memory-forensics/data/trusted_drivers.json `
            --output crates/module-05-memory-forensics/reports/forensic-report.json
    }
}

Write-Host ""
Write-Host "Automation completed: $Mode" -ForegroundColor Green
