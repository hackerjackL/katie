param(
    [string]$Configuration = "Release"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    cargo build --$($Configuration.ToLowerInvariant()) --locked

    $stage = Join-Path $root "dist\katie-portable"
    New-Item -ItemType Directory -Force -Path $stage | Out-Null
    Copy-Item "target\release\katie.exe" $stage -Force
    Copy-Item "README.md" $stage -Force
    Copy-Item "config.example.json" $stage -Force
    Copy-Item "target\release\katie.exe" "katie.exe" -Force

    $zip = Join-Path $root "dist\katie-portable.zip"
    Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip -Force
    Write-Host "Portable build ready: $zip"
}
finally {
    Pop-Location
}
