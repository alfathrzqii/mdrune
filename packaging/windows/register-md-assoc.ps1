<#
.SYNOPSIS
  Registers or unregisters MDRune as a per-user Windows file handler for .md, .markdown, and .mdx files.
  Runs in HKCU (no Administrator/UAC elevation required).
.EXAMPLE
  .\register-md-assoc.ps1
  .\register-md-assoc.ps1 -Uninstall
#>
param(
    [string]$ExePath = "",
    [switch]$Uninstall
)

$ErrorActionPreference = "Stop"
$ProgId = "MDRune.Markdown"
$Exts = @(".md", ".markdown", ".mdx", ".mkd")
$ClassesRoot = "HKCU:\Software\Classes"

if ($Uninstall) {
    foreach ($ext in $Exts) {
        $extKey = Join-Path $ClassesRoot $ext
        if (Test-Path $extKey) {
            $cur = (Get-ItemProperty -Path $extKey -Name "(default)" -ErrorAction SilentlyContinue)."(default)"
            if ($cur -eq $ProgId) {
                Remove-ItemProperty -Path $extKey -Name "(default)" -ErrorAction SilentlyContinue
            }
            $openWith = Join-Path $extKey "OpenWithProgids"
            if (Test-Path $openWith) {
                Remove-ItemProperty -Path $openWith -Name $ProgId -ErrorAction SilentlyContinue
            }
        }
    }
    $progKey = Join-Path $ClassesRoot $ProgId
    if (Test-Path $progKey) {
        Remove-Item -Path $progKey -Recurse -Force
    }
    Write-Host "Removed MDRune Markdown file associations."
    exit 0
}

if (-not $ExePath) {
    $candidates = @(
        (Join-Path $PSScriptRoot "mdrune.exe"),
        (Join-Path $PSScriptRoot "mdrune-windows-x86_64.exe"),
        (Join-Path $PSScriptRoot "mdrune-windows-arm64.exe")
    )
    $ExePath = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
}

if (-not $ExePath -or -not (Test-Path $ExePath)) {
    throw "Could not locate mdrune.exe. Pass -ExePath <path-to-mdrune.exe>."
}

$FullExe = (Resolve-Path $ExePath).Path
$progKey = Join-Path $ClassesRoot $ProgId
$cmdKey = Join-Path $progKey "shell\open\command"
New-Item -Path $cmdKey -Force | Out-Null
Set-ItemProperty -Path $progKey -Name "(default)" -Value "Markdown Document (MDRune)"
Set-ItemProperty -Path $cmdKey -Name "(default)" -Value "`"$FullExe`" `"%1`""

foreach ($ext in $Exts) {
    $extKey = Join-Path $ClassesRoot $ext
    $openWith = Join-Path $extKey "OpenWithProgids"
    New-Item -Path $openWith -Force | Out-Null
    Set-ItemProperty -Path $extKey -Name "(default)" -Value $ProgId
    New-ItemProperty -Path $openWith -Name $ProgId -PropertyType String -Value "" -Force | Out-Null
}

Write-Host "Registered MDRune ($FullExe) for $($Exts -join ', ') under HKCU."
