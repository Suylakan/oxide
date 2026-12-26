<#
.SYNOPSIS
  Installs Oxide shortcuts (Start Menu + Desktop) and registers it as a browser candidate.
.PARAMETER ExePath
  Path to oxide.exe (default: target\release\oxide.exe next to this script's repo, else .\oxide.exe).
.PARAMETER NoDesktop
  Skip the Desktop shortcut.
.PARAMETER Uninstall
  Remove shortcuts and registry registration.
.EXAMPLE
  powershell -ExecutionPolicy Bypass -File scripts\install.ps1
#>
param(
    [string]$ExePath = "",
    [switch]$NoDesktop,
    [switch]$Uninstall
)

$ErrorActionPreference = "Stop"

if (-not $ExePath) {
    $candidates = @(
        (Join-Path $PSScriptRoot "..\target\release\oxide.exe"),
        (Join-Path $PSScriptRoot "oxide.exe"),
        (Join-Path $PSScriptRoot "..\oxide.exe")
    )
    $ExePath = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
}

$startMenu = Join-Path ([Environment]::GetFolderPath("Programs")) "Oxide.lnk"
$desktop = Join-Path ([Environment]::GetFolderPath("Desktop")) "Oxide.lnk"

if ($Uninstall) {
    if ($ExePath -and (Test-Path $ExePath)) { & $ExePath --unregister-default }
    Remove-Item $startMenu, $desktop -ErrorAction SilentlyContinue
    Write-Host "Oxide shortcuts and registration removed."
    return
}

if (-not $ExePath -or -not (Test-Path $ExePath)) {
    throw "oxide.exe not found. Build first (cargo build --release) or pass -ExePath."
}
$ExePath = (Resolve-Path $ExePath).Path

function New-Shortcut($path, $target) {
    $shell = New-Object -ComObject WScript.Shell
    $lnk = $shell.CreateShortcut($path)
    $lnk.TargetPath = $target
    $lnk.WorkingDirectory = Split-Path $target
    $lnk.IconLocation = "$target,0"
    $lnk.Description = "Oxide Browser"
    $lnk.Save()
}

New-Shortcut $startMenu $ExePath
Write-Host "Start Menu shortcut: $startMenu"
if (-not $NoDesktop) {
    New-Shortcut $desktop $ExePath
    Write-Host "Desktop shortcut:    $desktop"
}

# Registers ProgID / Capabilities under HKCU (no admin needed); the exe does the work.
& $ExePath --register-default
Write-Host "Registered Oxide as a browser. Opening Default apps so you can choose it..."
Start-Process "ms-settings:defaultapps"
