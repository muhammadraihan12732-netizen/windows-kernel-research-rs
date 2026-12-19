$ErrorActionPreference = "Continue"
Write-Host "Environment check - Windows Kernel Researcher" -ForegroundColor Cyan

$checks = @(
    @{ Name = "PowerShell"; Cmd = { $PSVersionTable.PSVersion.ToString() } },
    @{ Name = "cargo";      Cmd = { (cargo --version 2>&1 | Select-Object -First 1) } },
    @{ Name = "rustc";      Cmd = { (rustc --version 2>&1 | Select-Object -First 1) } },
    @{ Name = "rustfmt";    Cmd = { (rustfmt --version 2>&1 | Select-Object -First 1) } }
)

foreach ($c in $checks) {
    try {
        $v = & $c.Cmd
        Write-Host "[OK]  $($c.Name): $v" -ForegroundColor Green
    } catch {
        Write-Host "[MISS] $($c.Name)" -ForegroundColor Yellow
    }
}

# MSVC linker check (needed for default msvc target)
$link = Get-Command link.exe -ErrorAction SilentlyContinue
if ($link) {
    Write-Host "[OK]  link.exe: $($link.Source)" -ForegroundColor Green
} else {
    Write-Host "[WARN] link.exe (MSVC linker) not found in PATH. cargo build/test may fail on msvc targets. Install Visual Studio Build Tools (C++)." -ForegroundColor Yellow
}

# Workspace sanity
if (Test-Path "Cargo.toml") { Write-Host "[OK]  Cargo.toml found" -ForegroundColor Green } else { Write-Host "[WARN] Cargo.toml not found in current directory" -ForegroundColor Yellow }
