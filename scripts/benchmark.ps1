param(
    [int]$Runs = 10,
    [int]$Warmup = 2,
    [ValidateSet("dxgi", "gdi")]
    [string]$Backend = "dxgi"
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$source = Join-Path $root "zig-out\bin\katie.exe"
if (-not (Test-Path $source)) { throw "Build KaTie first." }
if (Get-Process -Name katie -ErrorAction SilentlyContinue) { throw "Close KaTie before benchmarking." }

$sandbox = Join-Path $root ("dist\benchmark\" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $sandbox | Out-Null
$exe = Join-Path $sandbox "katie.exe"
$image = Join-Path $sandbox "capture.png"
Copy-Item $source $exe -Force
$startArguments = if ($Backend -eq "gdi") { @("start", "--gdi") } else { @("start", "--dxgi") }
$process = Start-Process -FilePath $exe -ArgumentList $startArguments -PassThru
try {
    Start-Sleep -Milliseconds 1800
    $arguments = @("capture", "--full", "--out", $image)

    for ($i = 0; $i -lt $Warmup; $i++) {
        $warmupImage = Join-Path $sandbox "warmup-$i.png"
        $warmupArguments = @("capture", "--full", "--out", $warmupImage)
        & $exe @warmupArguments | Out-Null
        if (-not (Test-Path $warmupImage)) { throw "Warmup capture failed." }
    }

    $samples = @()
    for ($i = 0; $i -lt $Runs; $i++) {
        $runImage = Join-Path $sandbox "capture-$i.png"
        $runArguments = @("capture", "--full", "--out", $runImage)
        $watch = [System.Diagnostics.Stopwatch]::StartNew()
        & $exe @runArguments | Out-Null
        $watch.Stop()
        if (-not (Test-Path $runImage)) { throw "Capture failed on run $i." }
        $samples += $watch.Elapsed.TotalMilliseconds
    }

    $sorted = @($samples | Sort-Object)
    $sum = ($samples | Measure-Object -Sum).Sum
    $result = [ordered]@{
        backend = $Backend
        runs = $Runs
        warmup = $Warmup
        min_ms = [Math]::Round($sorted[0], 2)
        avg_ms = [Math]::Round($sum / $samples.Count, 2)
        max_ms = [Math]::Round($sorted[-1], 2)
        samples_ms = @($samples | ForEach-Object { [Math]::Round($_, 2) })
    }
    $json = $result | ConvertTo-Json -Depth 4
    $output = Join-Path $root "dist\benchmark-results.json"
    $json | Set-Content -Path $output -Encoding UTF8
    Write-Host $json
    Write-Host "Benchmark saved: $output"
}
finally {
    & $exe quit | Out-Null
    Start-Sleep -Milliseconds 300
    if (-not $process.HasExited) { $process.Kill() }
    if (Test-Path $sandbox) { Remove-Item $sandbox -Recurse -Force }
}
