param(
    [int]$StartupMilliseconds = 2500
)

$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$source = Join-Path $root "zig-out\bin\katie.exe"
if (-not (Test-Path $source)) { throw "Build KaTie first: zig build -Dedition=portable_extreme -Doptimize=ReleaseFast" }
if (Get-Process -Name katie -ErrorAction SilentlyContinue) { throw "KaTie is already running." }

$sandbox = Join-Path $root ("dist\hotkey-smoke\" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $sandbox | Out-Null
$exe = Join-Path $sandbox "katie.exe"
Copy-Item $source $exe -Force

Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class KaTieHotkeySmoke {
    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc callback, IntPtr data);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr SendMessageW(IntPtr hwnd, uint message, UIntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassName(IntPtr hwnd, System.Text.StringBuilder name, int max);
    public static IntPtr FindOverlay() {
        IntPtr found = IntPtr.Zero;
        EnumWindows((h, _) => {
            if (found == IntPtr.Zero && IsWindowVisible(h)) {
                var name = new System.Text.StringBuilder(256);
                GetClassName(h, name, name.Capacity);
                if (name.ToString() == "katie.overlay") found = h;
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }
    public static void EscapeOverlays() {
        EnumWindows((h, _) => {
            if (IsWindowVisible(h)) {
                var name = new System.Text.StringBuilder(256);
                GetClassName(h, name, name.Capacity);
                if (name.ToString() == "katie.overlay") {
                    SendMessageW(h, 0x0100, new UIntPtr(0x1B), IntPtr.Zero);
                    SendMessageW(h, 0x0101, new UIntPtr(0x1B), IntPtr.Zero);
                }
            }
            return true;
        }, IntPtr.Zero);
    }
}
'@

function Wait-ForOverlay([bool]$Visible) {
    $deadline = [DateTime]::UtcNow.AddSeconds(3)
    do {
        $overlay = [KaTieHotkeySmoke]::FindOverlay()
        if (($overlay -ne [IntPtr]::Zero) -eq $Visible) {
            return $overlay
        }
        Start-Sleep -Milliseconds 50
    } while ([DateTime]::UtcNow -lt $deadline)
    throw "Expected capture overlay visible=$Visible"
}

$process = Start-Process -FilePath $exe -PassThru
try {
    Start-Sleep -Milliseconds $StartupMilliseconds
    $shell = New-Object -ComObject WScript.Shell
    $shell.SendKeys("{F1}")
    $overlay = Wait-ForOverlay $true
    [KaTieHotkeySmoke]::EscapeOverlays()
    [void](Wait-ForOverlay $false)
    Write-Host "Real hotkey smoke: OK (F1 capture overlay, Esc close)"
}
finally {
    Start-Sleep -Milliseconds 300
    & $exe quit | Out-Null
    Start-Sleep -Milliseconds 300
    if (-not $process.HasExited) { $process.Kill() }
}
