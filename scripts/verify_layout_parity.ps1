# Layout-parity screenshot verifier.
#
# Subject: huiyu-gui-example -> assets/ui/ac/layout_parity.ui, where ONE
# `Component { name: "ParityPane" }` VLayout declaration is instantiated in four
# hosts: the Tab page template, the Dialog content area, the Drawer content area
# and a Splitter panel.
#
# Flow: build huiyu-gui-example -> launch it -> click the launcher's top-right
# "layout parity" button -> screenshot (Tab page + Splitter panel are live on
# that page) -> open the Drawer (screenshot) -> close it by clicking the mask ->
# open the Dialog (screenshot).
#
# Then compare the three shots; all four hosts must show the SAME relative
# geometry (that is the "unified layout semantics" claim of container.md):
#   1) the A row and the B row are 12 px apart  (space: 12px; the "hidden" row
#      between them must NOT be built, must NOT take room and must NOT add a gap)
#   2) the gap on the left is ~16 px and on the right ~4 px  (padding-left/right)
#   3) the green weight row takes the remaining height and stops 8 px above the
#      content box bottom (padding-bottom)
#   4) no red row anywhere (that is the hidden one)
#
# Usage (from the repo root):
#   .\scripts\verify_layout_parity.ps1                  # build + capture 3 shots
#   .\scripts\verify_layout_parity.ps1 -NoBuild         # reuse the existing exe
#   .\scripts\verify_layout_parity.ps1 -SkipEntryClick  # navigate by hand first
#   .\scripts\verify_layout_parity.ps1 -Keep            # leave the app running
#
# Click targets are LOGICAL client pixels of the 1080x720 window declared in
# assets/ui/ac/launcher.ui; they are scaled by GetDpiForWindow/96, so 100/125/
# 150% displays work unchanged. The two floating hosts are opened from fixed
# top-bar buttons (see the "top bar" comment in layout_parity.ui). If a click
# misses, pass -EntryX/-EntryY to move it, or use -SkipEntryClick and drive the
# app by hand.
#
# NOTE: keep this file ASCII-only. Windows PowerShell 5.1 reads BOM-less files as
# ANSI (GBK on zh-CN hosts) and non-ASCII bytes break parsing.
param(
    [switch]$NoBuild,
    [switch]$Keep,
    [switch]$SkipEntryClick,
    [string]$Exe = '',
    [string]$OutDir = '',
    [int]$EntryX = 956,
    [int]$EntryY = 44
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
if (-not $OutDir) { $OutDir = Join-Path $repo 'target\layout-parity-shots' }
if (-not $Exe) { $Exe = Join-Path $repo 'target\debug\huiyu-gui-example.exe' }

Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class HyNative
{
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }

    [StructLayout(LayoutKind.Sequential)]
    public struct POINT { public int X; public int Y; }

    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hWnd, ref POINT pt);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, int dx, int dy, uint data, IntPtr extra);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int cmd);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr insertAfter, int x, int y, int cx, int cy, uint flags);
}
'@

# Physical-pixel coordinates need a DPI-aware script process; PerMonitorV2 (-4) is
# what the app itself declares in app.manifest, so both sides agree on the scale.
try { [void][HyNative]::SetProcessDpiAwarenessContext([IntPtr](-4)) }
catch { [void][HyNative]::SetProcessDPIAware() }

$script:hwnd = [IntPtr]::Zero
$script:scale = 1.0

# Screen position of the window's client-area top-left corner.
function Get-ClientOrigin {
    $pt = New-Object HyNative+POINT
    [void][HyNative]::ClientToScreen($script:hwnd, [ref]$pt)
    return $pt
}

# Client-area size in physical pixels.
function Get-ClientSize {
    $rect = New-Object HyNative+RECT
    [void][HyNative]::GetClientRect($script:hwnd, [ref]$rect)
    return @{ W = ($rect.Right - $rect.Left); H = ($rect.Bottom - $rect.Top) }
}

# Capture the client area (no title bar) to a PNG.
function Save-ClientShot {
    param([string]$Path)
    $size = Get-ClientSize
    $origin = Get-ClientOrigin
    $bmp = New-Object System.Drawing.Bitmap($size.W, $size.H)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($origin.X, $origin.Y, 0, 0, (New-Object System.Drawing.Size($size.W, $size.H)))
    $g.Dispose()
    $bmp.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    Write-Host ("  saved {0}  ({1}x{2} px)" -f $Path, $size.W, $size.H)
}

# Read one pixel of the client area, addressed in logical client coordinates.
function Get-ClientPixel {
    param([int]$LogicalX, [int]$LogicalY)
    $origin = Get-ClientOrigin
    $x = $origin.X + [int]($LogicalX * $script:scale)
    $y = $origin.Y + [int]($LogicalY * $script:scale)
    $bmp = New-Object System.Drawing.Bitmap(1, 1)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($x, $y, 0, 0, (New-Object System.Drawing.Size(1, 1)))
    $g.Dispose()
    $c = $bmp.GetPixel(0, 0)
    $bmp.Dispose()
    return $c
}

# Click at a logical client coordinate (scaled to physical pixels).
function Invoke-ClientClick {
    param([int]$LogicalX, [int]$LogicalY, [string]$Label)
    $origin = Get-ClientOrigin
    $x = $origin.X + [int]($LogicalX * $script:scale)
    $y = $origin.Y + [int]($LogicalY * $script:scale)
    Write-Host ("  click [{0}] logical ({1}, {2}) -> screen ({3}, {4})" -f $Label, $LogicalX, $LogicalY, $x, $y)
    [void][HyNative]::SetCursorPos($x, $y)
    Start-Sleep -Milliseconds 150
    [HyNative]::mouse_event(0x0002, 0, 0, 0, [IntPtr]::Zero)   # LEFTDOWN
    Start-Sleep -Milliseconds 80
    [HyNative]::mouse_event(0x0004, 0, 0, 0, [IntPtr]::Zero)   # LEFTUP
    Start-Sleep -Milliseconds 600
}

# The launcher's entry button is a solid #409EFF block at logical (872..1040,
# 25..63); on the parity page that same spot is plain page background. Sampling
# the middle of the button tells the two pages apart without any accessibility
# tree. (Do NOT sample the logo area instead: its white "H" glyph sits right in
# the middle and makes the check pass while the page never changed.)
function Test-ParityPage {
    $c = Get-ClientPixel $EntryX $EntryY
    $onButton = ($c.R -lt 120 -and $c.B -gt 200)
    return -not $onButton
}

Write-Host '== layout parity verifier =='
Write-Host "repo : $repo"
Write-Host "shots: $OutDir"

if (-not $NoBuild) {
    Write-Host 'building huiyu-gui-example (build.rs stamps assets/ui, so .ui edits recompile) ...'
    Push-Location $repo
    try {
        # cmd /c keeps cargo's stderr out of PowerShell's error stream (it would
        # otherwise abort under $ErrorActionPreference = 'Stop').
        cmd /c 'cargo build -p huiyu-gui-example 2>&1'
        if ($LASTEXITCODE -ne 0) { throw "cargo build failed (exit $LASTEXITCODE)" }
    }
    finally { Pop-Location }
}
if (-not (Test-Path $Exe)) { throw "executable not found: $Exe (run without -NoBuild)" }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

$proc = Start-Process -FilePath $Exe -WorkingDirectory $repo -PassThru
try {
    # --- wait for the main window AND for it to have a non-zero client area ---
    # On a high-DPI Windows session the framework first publishes a placeholder
    # top-level window whose GetClientRect is still 0x0; the real, DPI-sized
    # window (e.g. 2160x1440 at 200%) appears a few hundred ms later. Latching the
    # handle the instant it is non-zero captures that 0x0 placeholder, so the
    # BitBlt/CopyFromScreen path builds a Bitmap(0,0) and aborts. Keep polling
    # until the main window also reports a non-zero client rect.
    for ($i = 0; $i -lt 120; $i++) {
        Start-Sleep -Milliseconds 250
        $proc.Refresh()
        if ($proc.HasExited) { throw "app exited during startup (exit $($proc.ExitCode))" }
        $cand = $proc.MainWindowHandle
        if ($cand -ne [IntPtr]::Zero) {
            $rc = New-Object HyNative+RECT
            [void][HyNative]::GetClientRect($cand, [ref]$rc)
            if (($rc.Right - $rc.Left) -gt 0 -and ($rc.Bottom - $rc.Top) -gt 0) { $script:hwnd = $cand; break }
        }
    }
    if ($script:hwnd -eq [IntPtr]::Zero) { throw 'main window with non-zero client not found after 30s' }

    # --- put the window above everything and at a known spot ---
    # TOPMOST must STAY on for the whole run: other background apps may own
    # always-on-top toolbars in the same corner, and they would swallow both the
    # injected clicks and CopyFromScreen pixels. Moving the window to (8, 8)
    # keeps the click targets deterministic; the client origin is re-read on
    # every click/capture, so this is safe at any DPI or multi-monitor layout.
    [void][HyNative]::ShowWindow($script:hwnd, 9)                                            # SW_RESTORE
    [void][HyNative]::SetWindowPos($script:hwnd, [IntPtr](-1), 8, 8, 0, 0, 0x0041)           # TOPMOST | NOSIZE | SHOWWINDOW
    [void][HyNative]::SetForegroundWindow($script:hwnd)
    Start-Sleep -Milliseconds 1500

    $dpi = [double][HyNative]::GetDpiForWindow($script:hwnd)
    if ($dpi -le 0) { $dpi = 96.0 }
    $script:scale = $dpi / 96.0
    $size = Get-ClientSize
    Write-Host ("client: {0}x{1} px, dpi {2} (scale {3:N2})" -f $size.W, $size.H, $dpi, $script:scale)

    # --- 1. enter the parity page (launcher brand-bar button) ---
    if (-not $SkipEntryClick) {
        $onPage = $false
        # Two attempts: on some systems the first click on a freshly launched
        # window is consumed by activation before the app sees it.
        for ($attempt = 1; $attempt -le 2 -and -not $onPage; $attempt++) {
            Invoke-ClientClick $EntryX $EntryY 'launcher entry'
            for ($i = 0; $i -lt 12; $i++) {
                if (Test-ParityPage) { $onPage = $true; break }
                Start-Sleep -Milliseconds 250
            }
        }
        if (-not $onPage) {
            Write-Warning ('not on the parity page yet: adjust -EntryX/-EntryY (currently {0},{1}), ' -f $EntryX, $EntryY)
            Write-Warning 'or rerun with -SkipEntryClick and open the page by hand before the first shot.'
        }
        else {
            Write-Host '  on the parity page'
        }
    }
    Start-Sleep -Milliseconds 700
    Save-ClientShot (Join-Path $OutDir '01-tab-and-splitter.png')

    # --- 2. Drawer (host 3) ---
    Invoke-ClientClick 636 28 'open drawer'
    Start-Sleep -Milliseconds 900
    Save-ClientShot (Join-Path $OutDir '02-drawer.png')

    # --- close it: the drawer is right-aligned (420 px), so a click on the far
    #     left hits the modal mask (close-on-click-modal: true) ---
    Invoke-ClientClick 120 420 'drawer mask'
    Start-Sleep -Milliseconds 900

    # --- 3. Dialog (host 2) ---
    Invoke-ClientClick 504 28 'open dialog'
    Start-Sleep -Milliseconds 900
    Save-ClientShot (Join-Path $OutDir '03-dialog.png')

    Write-Host ''
    Write-Host 'Compare the shots - all four hosts are the same ParityPane declaration:'
    Write-Host '  1) A row and B row are 12 px apart, and NO red row appears between them (hidden: true)'
    Write-Host '  2) left gap ~16 px vs right gap ~4 px (padding-left/right)'
    Write-Host '  3) green weight row fills the rest and stops 8 px above the content box bottom'
    Write-Host '  Tab page template inset 8 px on every side is the host''s own margin (tab.rs), not drift.'
    Write-Host ''
    Write-Host "shots: $OutDir"
}
finally {
    if (-not $Keep -and $proc -and -not $proc.HasExited) {
        [void]$proc.CloseMainWindow()
        if (-not $proc.WaitForExit(3000)) { $proc.Kill() }
    }
}
