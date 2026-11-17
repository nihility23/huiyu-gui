# Floating-layer placement probe (M66 H26 / advice 33).
#
# Subject: huiyu-gui-example -> assets/ui/ac/floating_position.ui, eight overlays that cover the
# four forms added/kept by M66:
#   single-axis words  fp_top (top), fp_left (left), fp_right_off (right + offset)
#   custom sentinel    fp_custom (custom + x/y), fp_custom_off (custom + x/y + offset)
#   illegal word       fp_bad ("middle-ish") -> warn ONCE + fall back to center
#   framework default  fp_fab (SpeedDial, no position), fp_fab_off (SpeedDial + offset)
#
# The single authority for placement is huiyu-gui-ui/src/tree/locate.rs (compute_floating_pos /
# floating_offset / is_custom_position / warn_floating_position_once). This probe does NOT
# re-implement that logic: it reads the widgets' OWN x/y/w/h (the page dumps them via
# with_widget_by_id) and compares against the documented contract, recomputed from the content
# size the page itself reports. offset must move the origin only, never the size.
#
# Phases:
#   P1 show all at 1080x720 -> eight placements match the contract; illegal word warns once
#   P2 read again           -> identical readings, warn count STILL 1 (per-literal dedup)
#   P3 resize to 980x640    -> single-axis words recompute against the NEW content size
#   P4 hide all + read      -> hidden overlays keep their computed placement
#
# Clicks are real input (mouse_event). After the overlays are up they cover parts of the toolbar,
# so every toolbar click goes through Find-FreePoint: a point inside the button that is outside
# all overlay rects. Coordinates come from the page's own one-shot Timer dump, because this file
# is ASCII-only (Windows PowerShell 5.1 reads BOM-less files as ANSI) and cannot match the Chinese
# button labels in the render log.
#
# Usage (from the repo root):
#   .\scripts\verify_floating_position.ps1            # build + run + judge
#   .\scripts\verify_floating_position.ps1 -NoBuild   # reuse the existing exe
#   .\scripts\verify_floating_position.ps1 -Keep      # leave the app running afterwards
#
# NOTE: keep this file ASCII-only.

param(
    [switch]$NoBuild,
    [switch]$Keep,
    [string]$Exe = '',
    [string]$OutDir = ''
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
if (-not $OutDir) { $OutDir = Join-Path $repo 'target\floating-position-probe' }
if (-not $Exe) { $Exe = Join-Path $repo 'target\debug\huiyu-gui-example.exe' }

Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class HyFloatNative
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
    [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, IntPtr extra);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int cmd);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr insertAfter, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, System.Text.StringBuilder text, int max);

    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lParam);

    public static IntPtr[] TopLevelWindows(uint targetPid)
    {
        var list = new System.Collections.Generic.List<IntPtr>();
        EnumWindows((h, l) => {
            uint pid; GetWindowThreadProcessId(h, out pid);
            if (pid != targetPid) return true;
            if (!IsWindowVisible(h)) return true;
            RECT r; if (!GetClientRect(h, out r)) return true;
            if ((r.Right - r.Left) < 50 || (r.Bottom - r.Top) < 50) return true;
            list.Add(h);
            return true;
        }, IntPtr.Zero);
        return list.ToArray();
    }
}
'@

try { [void][HyFloatNative]::SetProcessDpiAwarenessContext([IntPtr](-4)) }
catch { [void][HyFloatNative]::SetProcessDPIAware() }

# ---------------- results ----------------
$script:checks = New-Object System.Collections.ArrayList
function Record {
    param([string]$Name, [bool]$Ok, [string]$Detail)
    [void]$script:checks.Add(@{ Name = $Name; Ok = $Ok; Detail = $Detail })
    $tag = 'FAIL'; if ($Ok) { $tag = 'PASS' }
    Write-Host ("[{0}] {1} :: {2}" -f $tag, $Name, $Detail)
}

# ---------------- window helpers ----------------
# PITFALL: PowerShell variable names are CASE-INSENSITIVE, so a loop variable named $h would
# silently overwrite a height parameter $H. Window handle locals are always named $hwnd here.
function Get-Scale { param([IntPtr]$Hwnd)
    $dpi = [double][HyFloatNative]::GetDpiForWindow($Hwnd)
    if ($dpi -le 0) { $dpi = 96.0 }
    return $dpi / 96.0
}
function Get-ClientSize { param([IntPtr]$Hwnd)
    $r = New-Object HyFloatNative+RECT
    [void][HyFloatNative]::GetClientRect($Hwnd, [ref]$r)
    return @{ W = ($r.Right - $r.Left); H = ($r.Bottom - $r.Top) }
}
function Get-LogicalSize { param([IntPtr]$Hwnd)
    $s = Get-ClientSize $Hwnd
    $k = Get-Scale $Hwnd
    return @{ W = [Math]::Round($s.W / $k); H = [Math]::Round($s.H / $k) }
}
function Get-ClientOrigin { param([IntPtr]$Hwnd)
    $pt = New-Object HyFloatNative+POINT
    [void][HyFloatNative]::ClientToScreen($Hwnd, [ref]$pt)
    return $pt
}
function Find-BySize {
    param([int]$W, [int]$H, [int]$Tol = 10)
    foreach ($hwnd in [HyFloatNative]::TopLevelWindows([uint32]$proc.Id)) {
        $ls = Get-LogicalSize $hwnd
        if ([Math]::Abs($ls.W - $W) -le $Tol -and [Math]::Abs($ls.H - $H) -le $Tol) { return $hwnd }
    }
    return [IntPtr]::Zero
}
function Wait-BySize {
    param([int]$W, [int]$H, [int]$TimeoutMs = 12000)
    $sw = [Diagnostics.Stopwatch]::StartNew()
    while ($sw.ElapsedMilliseconds -lt $TimeoutMs) {
        $hwnd = Find-BySize $W $H
        if ($hwnd -ne [IntPtr]::Zero) { return $hwnd }
        Start-Sleep -Milliseconds 200
    }
    return [IntPtr]::Zero
}
function Invoke-Click {
    param([IntPtr]$Hwnd, [double]$Lx, [double]$Ly, [string]$Label)
    if ($Hwnd -eq [IntPtr]::Zero) { throw "click target window is null ($Label)" }
    Mark-Log   # assertions judge only the log produced after THIS click
    if ([HyFloatNative]::GetForegroundWindow() -ne $Hwnd) {
        [HyFloatNative]::keybd_event(0x12, 0, 0, [IntPtr]::Zero)
        [HyFloatNative]::keybd_event(0x12, 0, 2, [IntPtr]::Zero)
        [void][HyFloatNative]::ShowWindow($Hwnd, 9)
        [void][HyFloatNative]::SetForegroundWindow($Hwnd)
        Start-Sleep -Milliseconds 250
    }
    $k = Get-Scale $Hwnd
    $o = Get-ClientOrigin $Hwnd
    $x = $o.X + [int]($Lx * $k)
    $y = $o.Y + [int]($Ly * $k)
    Write-Host ("  click [{0}] logical ({1},{2}) -> screen ({3},{4})" -f $Label, $Lx, $Ly, $x, $y)
    [void][HyFloatNative]::SetCursorPos($x, $y)
    Start-Sleep -Milliseconds 140
    [HyFloatNative]::mouse_event(0x0002, 0, 0, 0, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 70
    [HyFloatNative]::mouse_event(0x0004, 0, 0, 0, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 650
}
function Resize-Window {
    param([IntPtr]$Hwnd, [int]$Lw, [int]$Lh)
    Mark-Log
    $k = Get-Scale $Hwnd
    $cw = [int]($Lw * $k); $ch = [int]($Lh * $k)
    Write-Host ("  resize to logical {0}x{1} (physical {2}x{3})" -f $Lw, $Lh, $cw, $ch)
    # SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE. NOTE: SetWindowPos sizes the OUTER window, so
    # the resulting client area is smaller by the frame/caption - expectations are always derived
    # from the content size the page reports, never from the requested size.
    [void][HyFloatNative]::SetWindowPos($Hwnd, [IntPtr]::Zero, 0, 0, $cw, $ch, 0x0016)
    Start-Sleep -Milliseconds 1600
}
function Save-Shot {
    param([IntPtr]$Hwnd, [string]$Path)
    if ($Hwnd -eq [IntPtr]::Zero) { return }
    $s = Get-ClientSize $Hwnd
    if ($s.W -le 0 -or $s.H -le 0) { return }
    $o = Get-ClientOrigin $Hwnd
    $bmp = New-Object System.Drawing.Bitmap($s.W, $s.H)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($o.X, $o.Y, 0, 0, (New-Object System.Drawing.Size($s.W, $s.H)))
    $g.Dispose()
    $bmp.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
    Write-Host ("  saved {0}" -f $Path)
}

# ---------------- incremental log reading ----------------
# The app logs every widget render at DEBUG (~2000 lines/s); accumulating the raw stream into one
# PowerShell string is O(n^2) and the reader falls behind real time. So: a coarse ASCII prefilter,
# plus assertions scoped to the log produced AFTER the last action (Mark-Log) instead of "count
# must increase" (adjacent lines of one burst arrive in a single chunk, which makes a count
# baseline for the second line already satisfied -> bogus timeout).
$script:logPath = ''
$script:logPos = 0
$script:logBuf = ''
$script:pending = ''
$script:mark = 0
$script:keepRender = $true
$script:Prefilter = '\[FloatingPosition\]|M66'

function Read-NewLog {
    if (-not (Test-Path $script:logPath)) { return '' }
    $fs = [System.IO.File]::Open($script:logPath, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)
    try {
        [void]$fs.Seek($script:logPos, [System.IO.SeekOrigin]::Begin)
        $sr = New-Object System.IO.StreamReader($fs, [System.Text.Encoding]::UTF8)
        $txt = $sr.ReadToEnd()
        $script:logPos = $fs.Position
    } finally { $fs.Dispose() }
    if ($txt.Length -eq 0) { return '' }
    $all = $script:pending + $txt
    $cut = $all.LastIndexOf("`n")
    if ($cut -lt 0) { $script:pending = $all; return '' }
    $complete = $all.Substring(0, $cut)
    $script:pending = $all.Substring($cut + 1)
    $pf = $script:Prefilter
    if ($script:keepRender) { $pf = $pf + '|Button::render called:' }
    $kept = New-Object System.Collections.ArrayList
    foreach ($line in ($complete -split "`n")) {
        if ($line -match $pf) { [void]$kept.Add($line) }
    }
    if ($kept.Count -eq 0) { return '' }
    $add = ($kept -join "`n") + "`n"
    $script:logBuf += $add
    return $add
}
function Mark-Log {
    [void](Read-NewLog)
    $script:mark = $script:logBuf.Length
}
function Get-Tail {
    if ($script:mark -ge $script:logBuf.Length) { return '' }
    return $script:logBuf.Substring($script:mark)
}
function Wait-Log {
    param([string]$Pattern, [int]$TimeoutMs = 10000)
    $sw = [Diagnostics.Stopwatch]::StartNew()
    while ($sw.ElapsedMilliseconds -lt $TimeoutMs) {
        [void](Read-NewLog)
        $ms = [regex]::Matches((Get-Tail), $Pattern)
        if ($ms.Count -gt 0) { return $ms[$ms.Count - 1] }
        Start-Sleep -Milliseconds 150
    }
    return $null
}
function Assert-Log {
    param([string]$Name, [string]$Pattern, [int]$TimeoutMs = 10000)
    $m = Wait-Log $Pattern $TimeoutMs
    if ($null -eq $m) { Record $Name $false ("no log matching: " + $Pattern) }
    else { Record $Name $true $m.Value }
    return $m
}
function Count-All { param([string]$Pattern)
    return ([regex]::Matches($script:logBuf, $Pattern)).Count
}

# ---------------- page readings ----------------
$script:Ids = @('fp_top', 'fp_left', 'fp_right_off', 'fp_custom', 'fp_custom_off', 'fp_bad', 'fp_fab', 'fp_fab_off')
# Button dump:  [FloatingPosition] btn id=fp_show x=.. y=.. w=.. h=..
# Overlay dump: [FloatingPosition] rect fp_top: x=.. y=.. w=.. h=..
function Get-Btn {
    param([string]$Id)
    $p = '\[FloatingPosition\] btn id=' + $Id + ' x=([0-9.\-]+) y=([0-9.\-]+) w=([0-9.\-]+) h=([0-9.\-]+)'
    $ms = [regex]::Matches($script:logBuf, $p)
    if ($ms.Count -eq 0) { return $null }
    $m = $ms[$ms.Count - 1]
    return @{ X = [double]$m.Groups[1].Value; Y = [double]$m.Groups[2].Value; W = [double]$m.Groups[3].Value; H = [double]$m.Groups[4].Value }
}
# Read all eight overlay rects out of a given text (the post-action tail, so every reading of one
# phase comes from the SAME dump). Missing / MISS entries stay $null and are reported honestly.
function Read-Rects {
    param([string]$Text)
    $out = @{}
    foreach ($id in $script:Ids) {
        $p = '\[FloatingPosition\] rect ' + $id + ': x=([0-9.\-]+) y=([0-9.\-]+) w=([0-9.\-]+) h=([0-9.\-]+)'
        $ms = [regex]::Matches($Text, $p)
        if ($ms.Count -eq 0) { $out[$id] = $null; continue }
        $m = $ms[$ms.Count - 1]
        $out[$id] = @{ X = [double]$m.Groups[1].Value; Y = [double]$m.Groups[2].Value; W = [double]$m.Groups[3].Value; H = [double]$m.Groups[4].Value }
    }
    return $out
}
function Get-ContentSize {
    $p = '\[FloatingPosition\] hint [^\d]*(\d+)[^\d]+(\d+)'
    $ms = [regex]::Matches((Get-Tail), $p)
    if ($ms.Count -eq 0) { return $null }
    $m = $ms[$ms.Count - 1]
    return @{ W = [double]$m.Groups[1].Value; H = [double]$m.Groups[2].Value }
}
# Contract expectations, derived from the content size the page reports (W/H = pw/ph of locate.rs).
function Expect-Rects {
    param([double]$W, [double]$H)
    return @{
        fp_top        = @{ X = ($W - 240) / 2; Y = 0.0;              W = 240.0; H = 100.0 }
        fp_left       = @{ X = 0.0;            Y = ($H - 120) / 2;   W = 200.0; H = 120.0 }
        fp_right_off  = @{ X = $W - 200 - 30;  Y = ($H - 120) / 2 + 40; W = 200.0; H = 120.0 }
        fp_custom     = @{ X = 60.0;           Y = 90.0;             W = 260.0; H = 160.0 }
        fp_custom_off = @{ X = 85.0;           Y = 75.0;             W = 260.0; H = 160.0 }
        fp_bad        = @{ X = ($W - 220) / 2; Y = ($H - 140) / 2;   W = 220.0; H = 140.0 }
        fp_fab        = @{ X = $W - 56;        Y = $H - 56;          W = 56.0;  H = 56.0 }
        fp_fab_off    = @{ X = $W - 56 - 20;   Y = $H - 56 - 20;     W = 56.0;  H = 56.0 }
    }
}
function Judge-Rects {
    param([string]$Phase, $Got, [double]$W, [double]$H)
    $exp = Expect-Rects $W $H
    foreach ($id in $script:Ids) {
        $g = $Got[$id]
        if ($null -eq $g) { Record "$Phase $id" $false 'no placement reading in log (MISS)'; continue }
        $e = $exp[$id]
        $dx = [Math]::Abs($g.X - $e.X); $dy = [Math]::Abs($g.Y - $e.Y)
        $dw = [Math]::Abs($g.W - $e.W); $dh = [Math]::Abs($g.H - $e.H)
        $ok = ($dx -le 1.5 -and $dy -le 1.5 -and $dw -le 0.5 -and $dh -le 0.5)
        $detail = ("got ({0},{1},{2},{3}) expect ({4},{5},{6},{7})" -f $g.X, $g.Y, $g.W, $g.H, $e.X, $e.Y, $e.W, $e.H)
        Record "$Phase $id" $ok $detail
    }
}
# A point inside the button that is outside every overlay rect (overlays cover parts of the
# toolbar once shown). SpeedDial items expand upward, so their blocker box is extended up.
function Find-FreePoint {
    param($Btn, $Rects)
    $blockers = New-Object System.Collections.ArrayList
    foreach ($id in $script:Ids) {
        $r = $Rects[$id]
        if ($null -eq $r) { continue }
        $up = 0.0
        if ($id -like 'fp_fab*') { $up = 130.0 }
        [void]$blockers.Add(@{ X0 = $r.X - 2; Y0 = $r.Y - 2 - $up; X1 = $r.X + $r.W + 2; Y1 = $r.Y + $r.H + 2 })
    }
    # Fine grid including near-edge points: fp_custom_off (85,75) covers most of the toolbar
    # buttons, leaving only a ~4px band above it, so a coarse centre-only grid would find no free
    # point at all. Coordinates are exact (no human jitter), a 2.5px clearance is enough.
    for ($i = 0; $i -lt 9; $i++) {
        for ($j = 0; $j -lt 9; $j++) {
            $px = $Btn.X + $Btn.W * (0.06 + 0.11 * $i)
            $py = $Btn.Y + $Btn.H * (0.04 + 0.12 * $j)
            $free = $true
            foreach ($b in $blockers) {
                if ($px -ge $b.X0 -and $px -le $b.X1 -and $py -ge $b.Y0 -and $py -le $b.Y1) { $free = $false; break }
            }
            if ($free) { return @{ X = $px; Y = $py } }
        }
    }
    return $null
}
function Click-Button {
    param([IntPtr]$Hwnd, [string]$Id, $Rects)
    $btn = Get-Btn $Id
    if ($null -eq $btn) { Record ("click " + $Id) $false 'no button rect in log'; return $false }
    $pt = Find-FreePoint $btn $Rects
    if ($null -eq $pt) { Record ("click " + $Id) $false 'every candidate point is covered by an overlay'; return $false }
    Invoke-Click $Hwnd $pt.X $pt.Y $Id
    return $true
}
# Wait for a fresh dump (fp_fab_off is the LAST line of read_rects) and return all eight readings.
function Wait-Dump {
    param([int]$TimeoutMs = 12000)
    $m = Wait-Log '\[FloatingPosition\] rect fp_fab_off: x=' $TimeoutMs
    if ($null -eq $m) { return $null }
    return Read-Rects (Get-Tail)
}

# ---------------- run ----------------
Write-Host '== floating-layer placement probe (M66 H26) =='
Write-Host "repo : $repo"
Write-Host "out  : $OutDir"

if (-not $NoBuild) {
    Write-Host 'building huiyu-gui-example ...'
    Push-Location $repo
    # cargo writes progress to stderr; with $ErrorActionPreference='Stop' a redirected stderr line
    # becomes a terminating ErrorRecord. Lower the preference here and judge by the exit code.
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        cargo build -p huiyu-gui-example 2>&1 | ForEach-Object { "$_" } | Out-Host
        $buildExit = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $prevEap
        Pop-Location
    }
    if ($buildExit -ne 0) { throw "cargo build failed (exit $buildExit)" }
}
if (-not (Test-Path $Exe)) { throw "executable not found: $Exe" }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$script:logPath = Join-Path $OutDir 'app.log'
$errPath = Join-Path $OutDir 'app.err.log'
if (Test-Path $script:logPath) { Remove-Item $script:logPath -Force }

$proc = Start-Process -FilePath $Exe -WorkingDirectory $repo -PassThru `
    -RedirectStandardOutput $script:logPath -RedirectStandardError $errPath
try {
    if ($proc.HasExited) { throw "app exited during startup (exit $($proc.ExitCode))" }

    $win = Wait-BySize 1080 720 30000
    if ($win -eq [IntPtr]::Zero) { throw 'launcher window (1080x720) not found after 30s' }
    [void][HyFloatNative]::ShowWindow($win, 9)
    [void][HyFloatNative]::SetForegroundWindow($win)
    Start-Sleep -Milliseconds 1500
    [void](Read-NewLog)
    $ls = Get-LogicalSize $win
    Write-Host ("window hwnd={0} logical={1}x{2} scale={3:N2}" -f $win, $ls.W, $ls.H, (Get-Scale $win))

    # Row-0 entry cards are fixed 200px wide with 8px padding -> button 184x22; other grid rows are
    # weight-sized (182.4 inner), so 184x22 is unique to row 0. [0]=window modal, [1]=floating.
    $entryPattern = "Button::render called: .*x=([0-9.\-]+), y=([0-9.\-]+), w=([0-9.\-]+), h=([0-9.\-]+), label="
    $entries = $null
    for ($i = 0; $i -lt 40; $i++) {
        [void](Read-NewLog)
        $seen = @{}
        $list = New-Object System.Collections.ArrayList
        foreach ($m in [regex]::Matches($script:logBuf, $entryPattern)) {
            $bw = [double]$m.Groups[3].Value; $bh = [double]$m.Groups[4].Value
            if ($bw -lt 183.0 -or $bw -gt 185.0 -or $bh -lt 21.0 -or $bh -gt 23.0) { continue }
            $bx = [double]$m.Groups[1].Value; $by = [double]$m.Groups[2].Value
            $key = "$bx,$by"
            if ($seen.ContainsKey($key)) { continue }
            $seen[$key] = $true
            [void]$list.Add(@{ X = $bx; Y = $by; W = $bw; H = $bh })
        }
        if ($list.Count -ge 2) { $entries = @($list | Sort-Object { $_.X }); break }
        Start-Sleep -Milliseconds 250
    }
    if ($null -eq $entries) { throw 'row-0 entry buttons (184x22) not found in render log' }
    $script:keepRender = $false
    Write-Host ("row-0 entries: {0}" -f (($entries | ForEach-Object { "({0},{1})" -f $_.X, $_.Y }) -join ' '))

    $e = $entries[1]
    Invoke-Click $win ($e.X + $e.W / 2) ($e.Y + $e.H / 2) 'launcher -> floating_position'
    $m = Wait-Log '\[FloatingPosition\] view created' 10000
    if ($null -eq $m) { throw 'did not reach the floating_position page' }
    Record 'enter page' $true 'FloatingPosition view created'
    $m = Wait-Log '\[FloatingPosition\] btn id=fp_show x=' 12000
    if ($null -eq $m) { throw 'toolbar button dump missing (one-shot Timer did not fire)' }
    Record 'toolbar rect dump' $true 'one-shot Timer dumped button rects'

    # ================= P1: show all at the initial size =================
    Write-Host ''
    Write-Host '--- P1: show all overlays, judge placements ---'
    $null = Click-Button $win 'fp_show' @{}
    [void](Assert-Log 'P1 all eight show() calls hit' '\[FloatingPosition\] show speed_dial fp_fab_off -> true')
    $got1 = Wait-Dump
    if ($null -eq $got1) { throw 'no placement dump after show all' }
    $cs1 = Get-ContentSize
    if ($null -eq $cs1) { throw 'content size not reported by the page' }
    Record 'P1 content size' $true ("page reports {0}x{1}" -f $cs1.W, $cs1.H)
    Judge-Rects 'P1' $got1 $cs1.W $cs1.H
    $warnPattern = "H26: .*'middle-ish'"
    $wc = Count-All $warnPattern
    Record 'P1 illegal word warns exactly once' ($wc -eq 1) ("warn count = {0}" -f $wc)
    Save-Shot $win (Join-Path $OutDir 'P1-all-shown.png')

    # ================= P2: read again -> stable + still one warn =================
    Write-Host ''
    Write-Host '--- P2: read again (stability + per-literal dedup) ---'
    $null = Click-Button $win 'fp_read' $got1
    $got2 = Wait-Dump
    if ($null -eq $got2) { Record 'P2 second dump' $false 'no dump after read'; $got2 = $got1 }
    else { Record 'P2 second dump' $true 'read_rects produced a fresh dump' }
    $same = $true
    foreach ($id in $script:Ids) {
        $a = $got1[$id]; $b = $got2[$id]
        if ($null -eq $a -or $null -eq $b) { $same = $false; continue }
        if ($a.X -ne $b.X -or $a.Y -ne $b.Y -or $a.W -ne $b.W -or $a.H -ne $b.H) { $same = $false }
    }
    Record 'P2 readings identical' $same 'same eight placements on re-read'
    $wc2 = Count-All $warnPattern
    Record 'P2 warn not repeated' ($wc2 -eq 1) ("warn count still {0}" -f $wc2)

    # ================= P3: resize -> single-axis words recompute =================
    Write-Host ''
    Write-Host '--- P3: resize window, single-axis words must follow the new content size ---'
    Resize-Window $win 980 640
    $null = Click-Button $win 'fp_show' $got2
    $got3 = Wait-Dump
    if ($null -eq $got3) { throw 'no placement dump after resize' }
    $cs3 = Get-ContentSize
    if ($null -eq $cs3) { throw 'content size not reported after resize' }
    Record 'P3 content size changed' (($cs3.W -ne $cs1.W) -or ($cs3.H -ne $cs1.H)) ("now {0}x{1}" -f $cs3.W, $cs3.H)
    Judge-Rects 'P3' $got3 $cs3.W $cs3.H
    $wc3 = Count-All $warnPattern
    Record 'P3 warn still once after relayout' ($wc3 -eq 1) ("warn count = {0}" -f $wc3)
    Save-Shot $win (Join-Path $OutDir 'P3-resized.png')

    # ================= P4: hide all -> placement is kept =================
    Write-Host ''
    Write-Host '--- P4: hide all, placement must stay computed ---'
    $null = Click-Button $win 'fp_hide' $got3
    [void](Assert-Log 'P4 hide all ran' '\[FloatingPosition\] hide all')
    $null = Click-Button $win 'fp_read' $got3
    $got4 = Wait-Dump
    if ($null -eq $got4) { Record 'P4 dump after hide' $false 'no dump'; $got4 = $got3 }
    $same4 = $true
    foreach ($id in $script:Ids) {
        $a = $got3[$id]; $b = $got4[$id]
        if ($null -eq $a -or $null -eq $b) { $same4 = $false; continue }
        if ($a.X -ne $b.X -or $a.Y -ne $b.Y) { $same4 = $false }
    }
    Record 'P4 hidden overlays keep placement' $same4 'x/y unchanged while hidden'
    Save-Shot $win (Join-Path $OutDir 'P4-hidden.png')

    # ---------------- summary ----------------
    Write-Host ''
    $failed = @($script:checks | Where-Object { -not $_.Ok })
    $passed = @($script:checks | Where-Object { $_.Ok })
    Write-Host ("checks: {0} passed, {1} failed" -f $passed.Count, $failed.Count)
    $report = Join-Path $OutDir 'report.txt'
    $lines = New-Object System.Collections.ArrayList
    foreach ($c in $script:checks) {
        $t = 'FAIL'; if ($c.Ok) { $t = 'PASS' }
        [void]$lines.Add(("[{0}] {1} :: {2}" -f $t, $c.Name, $c.Detail))
    }
    [void]$lines.Add(("TOTAL {0} passed / {1} failed" -f $passed.Count, $failed.Count))
    $lines | Out-File -FilePath $report -Encoding ascii
    Write-Host "report: $report"
    Write-Host "log   : $script:logPath"
    if ($failed.Count -gt 0) { exit 1 }
    Write-Host '[PASS] floating-layer placement matches the documented M66 contract.'
}
finally {
    if (-not $Keep -and $proc -and -not $proc.HasExited) {
        [void]$proc.CloseMainWindow()
        if (-not $proc.WaitForExit(4000)) { $proc.Kill() }
    }
}