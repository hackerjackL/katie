$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $root "target\debug\katie.exe"
if (-not (Test-Path $exe)) {
    Push-Location $root
    try { cargo build } finally { Pop-Location }
}
if (Get-Process -Name katie -ErrorAction SilentlyContinue) {
    throw "KaTie is already running. Close it before taking a sandbox screenshot."
}

Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;

public static class KatieWindowNative {
    [DllImport("user32.dll")]
    public static extern bool SetProcessDpiAwarenessContext(IntPtr context);

    [DllImport("user32.dll")]
    public static extern bool SetForegroundWindow(IntPtr hWnd);

    [DllImport("user32.dll")]
    public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);

    [StructLayout(LayoutKind.Sequential)]
    public struct RECT {
        public int Left;
        public int Top;
        public int Right;
        public int Bottom;
    }
}
'@

[void][KatieWindowNative]::SetProcessDpiAwarenessContext([IntPtr](-4))

$outputDirectory = Join-Path $root "dist"
New-Item -ItemType Directory -Force -Path $outputDirectory | Out-Null
$output = Join-Path $outputDirectory "katie-sandbox.png"
$process = Start-Process -FilePath $exe -ArgumentList "--sandbox" -PassThru
try {
    Start-Sleep -Milliseconds 1600
    $process.Refresh()
    if ($process.HasExited) { throw "KaTie sandbox exited during startup." }
    $hwnd = $process.MainWindowHandle
    if ($hwnd -eq [IntPtr]::Zero) { throw "KaTie sandbox window was not created." }

    $rect = New-Object KatieWindowNative+RECT
    [void][KatieWindowNative]::GetWindowRect($hwnd, [ref]$rect)
    [void][KatieWindowNative]::SetForegroundWindow($hwnd)
    $shell = New-Object -ComObject WScript.Shell
    $shell.SendKeys("{F1}")
    Start-Sleep -Milliseconds 500
    $afterHotkey = New-Object KatieWindowNative+RECT
    [void][KatieWindowNative]::GetWindowRect($hwnd, [ref]$afterHotkey)
    if (($afterHotkey.Right - $afterHotkey.Left) -ne ($rect.Right - $rect.Left) -or
        ($afterHotkey.Bottom - $afterHotkey.Top) -ne ($rect.Bottom - $rect.Top)) {
        throw "Sandbox mode unexpectedly registered the F1 global hotkey."
    }
    $size = New-Object System.Drawing.Size(($rect.Right - $rect.Left), ($rect.Bottom - $rect.Top))
    $bitmap = New-Object System.Drawing.Bitmap($size.Width, $size.Height)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    try {
        $graphics.CopyFromScreen($rect.Left, $rect.Top, 0, 0, $size)
        $bitmap.Save($output, [System.Drawing.Imaging.ImageFormat]::Png)
    }
    finally {
        $graphics.Dispose()
        $bitmap.Dispose()
    }
    Write-Host "Sandbox screenshot: $output"
}
finally {
    if (-not $process.HasExited) {
        $process.CloseMainWindow() | Out-Null
        Start-Sleep -Milliseconds 400
        if (-not $process.HasExited) { $process.Kill() }
    }
}
