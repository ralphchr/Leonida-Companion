# Puts back everything saved in this backup folder. Works without Leonida Companion.
# Close the game and its launcher first, then right-click this file > Run with PowerShell.
param([string]$BackupDir = $PSScriptRoot, [string]$EnvKey = 'Environment', [switch]$Yes)
$ErrorActionPreference = 'Stop'
$m = Get-Content -LiteralPath (Join-Path $BackupDir 'manifest.json') -Raw -Encoding UTF8 | ConvertFrom-Json
Write-Host "Backup: $($m.label) ($($m.createdUtc))"
if (-not $Yes -and (Read-Host 'Put these files back? (y/n)') -ne 'y') { return }
# Folders go back first, so restored settings never point at a missing folder.
foreach ($e in @($m.entries | Where-Object { $_.kind -eq 'moved' })) {
    if (-not (Test-Path -LiteralPath $e.to)) { continue }
    robocopy $e.to $e.path /E /MT:16 /R:1 /W:1 /XJ /NFL /NDL /NP /NJH | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "Could not copy $($e.to) back to $($e.path)." }
    Write-Host "Copied back $($e.path). The copy in $($e.to) was left in place."
}
foreach ($e in $m.entries) {
    switch ($e.kind) {
        'file' {
            if ($e.existed) { Copy-Item -LiteralPath (Join-Path $BackupDir $e.stored) -Destination $e.path -Force }
            elseif (Test-Path -LiteralPath $e.path) { Remove-Item -LiteralPath $e.path }
            Write-Host "Restored $($e.path)"
        }
        'dir' {
            robocopy (Join-Path $BackupDir $e.stored) $e.path /E /R:1 /W:1 /NFL /NDL /NP /NJH | Out-Null
            if ($LASTEXITCODE -ge 8) { throw "Could not restore $($e.path)." }
            Write-Host "Restored $($e.path)"
        }
        'env' {
            $key = "HKCU:\$EnvKey"
            if ($null -eq $e.value) { Remove-ItemProperty -Path $key -Name $e.name -ErrorAction SilentlyContinue }
            else { Set-ItemProperty -Path $key -Name $e.name -Value $e.value }
            Write-Host "Restored variable $($e.name)"
        }
        'note' { Write-Host "Note: $($e.text)" }
    }
}
$global:LASTEXITCODE = 0
Write-Host 'Done. Sign out and back in if a variable was restored.'
