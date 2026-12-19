param(
    [string]$TaskName = "WindowsKernelResearcher-Automation",
    [ValidateSet("Daily", "Weekly")]
    [string]$Schedule = "Daily",
    [string]$At = "09:00"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$scriptPath = Join-Path $root "scripts\automation.ps1"

if (-not (Test-Path $scriptPath)) {
    throw "Automation script not found: $scriptPath"
}

$action = New-ScheduledTaskAction -Execute "powershell.exe" -Argument "-NoProfile -ExecutionPolicy Bypass -File `"$scriptPath`" -Mode all"
if ($Schedule -eq "Daily") {
    $trigger = New-ScheduledTaskTrigger -Daily -At $At
} else {
    $trigger = New-ScheduledTaskTrigger -Weekly -DaysOfWeek Monday -At $At
}

Register-ScheduledTask -TaskName $TaskName -Action $action -Trigger $trigger -Description "Runs Windows Kernel Researcher workspace checks/demo validation." -Force | Out-Null
Write-Host "Scheduled task registered: $TaskName ($Schedule at $At)"
Write-Host "Script: $scriptPath"
