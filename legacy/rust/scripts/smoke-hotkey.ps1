param(
    [int]$StartupMilliseconds = 1500
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$source = Join-Path $root "target\release\katie.exe"
if (-not (Test-Path $source)) {
    & (Join-Path $root "scripts\build-portable.ps1")
}

if (Get-Process -Name katie -ErrorAction SilentlyContinue) {
    throw "KaTie is already running. Close it before the real-hotkey smoke test."
}

$sandbox = Join-Path $root "dist\hotkey-smoke"
New-Item -ItemType Directory -Force -Path $sandbox | Out-Null
$exe = Join-Path $sandbox "katie.exe"
Copy-Item $source $exe -Force

Add-Type @'
using System;
using System.Runtime.InteropServices;

public static class KatieSmokeNative {
    [DllImport("user32.dll")]
    public static extern bool SetProcessDpiAwarenessContext(IntPtr context);

    [DllImport("user32.dll")]
    public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);

    [DllImport("user32.dll")]
    public static extern bool SetCursorPos(int x, int y);

    [DllImport("user32.dll")]
    public static extern int GetSystemMetrics(int index);

    [StructLayout(LayoutKind.Sequential)]
    public struct RECT {
        public int Left;
        public int Top;
        public int Right;
        public int Bottom;
    }
}
'@

[void][KatieSmokeNative]::SetProcessDpiAwarenessContext([IntPtr](-4))

$process = Start-Process -FilePath $exe -PassThru
try {
    Start-Sleep -Milliseconds $StartupMilliseconds
    $process.Refresh()
    if ($process.HasExited) {
        throw "KaTie exited during startup."
    }
    $hwnd = $process.MainWindowHandle
    if ($hwnd -eq [IntPtr]::Zero) {
        throw "KaTie window handle was not created."
    }

    $before = New-Object KatieSmokeNative+RECT
    [void][KatieSmokeNative]::GetWindowRect($hwnd, [ref]$before)
    [void][KatieSmokeNative]::SetCursorPos(
        [KatieSmokeNative]::GetSystemMetrics(0) / 2,
        [KatieSmokeNative]::GetSystemMetrics(1) / 2
    )

    $shell = New-Object -ComObject WScript.Shell
    $shell.SendKeys("{F1}")
    Start-Sleep -Milliseconds 900

    $capture = New-Object KatieSmokeNative+RECT
    [void][KatieSmokeNative]::GetWindowRect($hwnd, [ref]$capture)
    $captureWidth = $capture.Right - $capture.Left
    $captureHeight = $capture.Bottom - $capture.Top
    if ($captureWidth -ne [KatieSmokeNative]::GetSystemMetrics(0) -or
        $captureHeight -ne [KatieSmokeNative]::GetSystemMetrics(1)) {
        throw "F1 did not open the full-screen capture overlay ($captureWidth x $captureHeight)."
    }

    $shell.SendKeys("{ESC}")
    Start-Sleep -Milliseconds 600
    $restored = New-Object KatieSmokeNative+RECT
    [void][KatieSmokeNative]::GetWindowRect($hwnd, [ref]$restored)
    if ([Math]::Abs(($restored.Right - $restored.Left) - ($before.Right - $before.Left)) -gt 4 -or
        [Math]::Abs(($restored.Bottom - $restored.Top) - ($before.Bottom - $before.Top)) -gt 4) {
        throw "Esc did not restore the KaTie window size."
    }

    Write-Host "Real hotkey smoke: OK (F1 capture, Esc restore)"
}
finally {
    if (-not $process.HasExited) {
        $process.CloseMainWindow() | Out-Null
        Start-Sleep -Milliseconds 400
        if (-not $process.HasExited) {
            $process.Kill()
        }
    }
}
