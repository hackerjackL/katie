param(
    [string]$ZigExe = ""
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
if (-not $ZigExe) {
    $command = Get-Command zig -ErrorAction SilentlyContinue
    if (-not $command) { throw "Zig 0.17.1 was not found. Pass -ZigExe C:\path\to\zig.exe" }
    $ZigExe = $command.Source
}

Push-Location $root
try {
    & $ZigExe build test -Dedition=portable_extreme
    & $ZigExe build -Dedition=portable_extreme -Doptimize=ReleaseFast

    $stage = Join-Path $root "dist\katie-portable"
    New-Item -ItemType Directory -Force -Path $stage | Out-Null
    Get-ChildItem $stage -File | Remove-Item -Force
    Copy-Item "zig-out\bin\katie.exe" $stage -Force
    Copy-Item "README.md" $stage -Force
    Copy-Item "config.example.ini" $stage -Force
    try {
        Copy-Item "zig-out\bin\katie.exe" "katie.exe" -Force -ErrorAction Stop
    }
    catch {
        Write-Warning "KaTie is running; portable package was built but root katie.exe was not replaced."
    }

    $zip = Join-Path $root "dist\katie-portable.zip"
    Compress-Archive -Path (Join-Path $stage "*") -DestinationPath $zip -Force
    Write-Host "KaTie portable build ready: $zip"
}
finally {
    Pop-Location
}
