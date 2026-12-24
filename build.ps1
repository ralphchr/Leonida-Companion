<#
.SYNOPSIS
  Builds "Leonida Companion.exe" with one command. No administrator rights needed.
.EXAMPLE
  .\build.ps1
.EXAMPLE
  .\build.ps1 -SkipTests
#>
param([switch]$SkipTests)

$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

function Invoke-Step([string]$Name, [scriptblock]$Do) {
    Write-Host "`n== $Name" -ForegroundColor Magenta
    & $Do
    if ($LASTEXITCODE) { Write-Host "`n$Name failed. The lines above say why." -ForegroundColor Red; exit 1 }
}

if (-not (Get-Command npm -ErrorAction SilentlyContinue)) {
    Write-Host 'Node.js is missing. Install the LTS version from https://nodejs.org and run this again.' -ForegroundColor Red
    exit 1
}

# Rust may be installed without being on PATH.
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    $homes = @($env:CARGO_HOME, (Join-Path $env:USERPROFILE '.cargo')) | Where-Object { $_ }
    $bin = $homes | ForEach-Object { Join-Path $_ 'bin' } | Where-Object { Test-Path (Join-Path $_ 'cargo.exe') } | Select-Object -First 1
    if (-not $bin) {
        Write-Host 'Rust is missing. Install it from https://rustup.rs (choose the default options) and run this again.' -ForegroundColor Red
        exit 1
    }
    $env:PATH = "$bin;$env:PATH"
}

Invoke-Step 'Getting packages' { npm ci --no-audit --no-fund }
Invoke-Step 'Checking and bundling the interface' { npm run build }
if (-not $SkipTests) { Invoke-Step 'Running tests' { cargo test --locked -p leonida-core } }
Invoke-Step 'Building the app (the first time takes several minutes)' { cargo build --locked --release -p leonida-companion --features custom-protocol }

$target = (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory
$out = New-Item -ItemType Directory -Force (Join-Path $PSScriptRoot 'release')
$exe = Join-Path $out 'Leonida Companion.exe'
Copy-Item (Join-Path $target 'release\leonida-companion.exe') $exe -Force
Write-Host "`nDone: $exe ($([math]::Round((Get-Item $exe).Length / 1MB, 1)) MB)" -ForegroundColor Green
Write-Host "SHA-256: $((Get-FileHash $exe).Hash)"
