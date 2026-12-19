[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$OriginalManifest,

    [Parameter(Mandatory = $true)]
    [string]$RepositoryRoot
)

$ErrorActionPreference = "Stop"

if (-not (Test-Path -LiteralPath $OriginalManifest -PathType Leaf)) {
    throw "Original manifest not found: $OriginalManifest"
}
if (-not (Test-Path -LiteralPath $RepositoryRoot -PathType Container)) {
    throw "Repository root not found: $RepositoryRoot"
}

$manifest = Get-Content -LiteralPath $OriginalManifest -Raw | ConvertFrom-Json
$missing = @()
$mismatch = @()

foreach ($entry in $manifest) {
    $relative = [string]$entry.path
    $expected = [string]$entry.sha256
    $fullPath = Join-Path $RepositoryRoot $relative

    if (-not (Test-Path -LiteralPath $fullPath -PathType Leaf)) {
        $missing += $relative
        continue
    }

    $actual = (Get-FileHash -LiteralPath $fullPath -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $expected.ToLowerInvariant()) {
        $mismatch += $relative
    }
}

Write-Host "Original files checked: $($manifest.Count)"
Write-Host "Missing: $($missing.Count)"
Write-Host "Hash mismatches: $($mismatch.Count)"

if ($missing.Count -gt 0) {
    Write-Host "Missing files:" -ForegroundColor Red
    $missing | ForEach-Object { Write-Host " - $_" }
}
if ($mismatch.Count -gt 0) {
    Write-Host "Changed files:" -ForegroundColor Yellow
    $mismatch | ForEach-Object { Write-Host " - $_" }
}
if ($missing.Count -gt 0 -or $mismatch.Count -gt 0) {
    exit 1
}

Write-Host "Preservation verification passed." -ForegroundColor Green
