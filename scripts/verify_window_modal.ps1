# Window-level modal end-to-end probe (M67 H27 / advice 31).
#
# Subject: huiyu-gui-example -> assets/ui/ac/modal_window.ui (parent page, VLayout root, so the
# parent window IS the launcher window) plus three Window-root children:
#   ui/ac/modal_child       modal: true                     (DSL form)
#   ui/ac/modal_child_wait  modal: true + owner: ghost      (warn + fallback form)
#   ui/ac/modal_plain       no modal declaration            (control window / API-over-DSL form)
#
# What is proven here (each item is a log-backed assertion, not a screenshot guess):
#   A  parent input is swallowed while a modal child is alive, the child itself and OTHER
#      independent windows keep working, "OK" delivers value='saved:42', parent input recovers;
#   B  the OS close button (WM_CLOSE) delivers value='' (empty result string);
#   D  open_modal_view makes a window modal even though its DSL has no modal declaration;
#   E  close_modal_view_with_result returns false in a NON-modal window and does not close it;
#   C  a ghost owner warns once and falls back to the originating window, and resizing the
#      parent while the modal is up does NOT lose the result (name-based direct dispatch).
#
# Why real input (mouse_event) and not the in-process injection API: trigger_widget_event*
# goes through dispatch_event and therefore BYPASSES Application::handle_inner_event, which is
# exactly where the modal interception lives. Injection can prove ownership and result delivery
# but can never prove interception. See documents/ui_automation.md section 1.
#
# Coordinates come from the pages themselves: each page has a one-shot Timer that dumps its
# button rects to the log ("[<Page>] rect id=<dsl id> x=.. y=.. w=.. h=.."). This script is
# ASCII-only on purpose (Windows PowerShell 5.1 reads BOM-less files as ANSI), so it cannot
# match the Chinese button labels in the render log - it matches the ASCII id= keys instead.
#
# Usage (from the repo root):
#   .\scripts\verify_window_modal.ps1            # build + run + judge
#   .\scripts\verify_window_modal.ps1 -NoBuild   # reuse the existing exe
#   .\scripts\verify_window_modal.ps1 -Keep      # leave the app running afterwards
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
if (-not $OutDir) { $OutDir = Join-Path $repo 'target\window-modal-probe' }
if (-not $Exe) { $Exe = Join-Path $repo 'target\debug\huiyu-gui-example.exe' }

Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class HyModalNative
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
    [DllImport("user32.dll")] public static extern bool IsWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, System.Text.StringBuilder text, int max);

    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lParam);

    // All visible top-level windows of the pid with a non-trivial client area. winit apps expose
    // transient zero-size owner windows, so filter them out; .MainWindowHandle is a heuristic and
    // is not used anywhere here.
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

try { [void][HyModalNative]::SetProcessDpiAwarenessContext([IntPtr](-4)) }
catch { [void][HyModalNative]::SetProcessDPIAware() }

# ---------------- results ----------------
$script:checks = New-Object System.Collections.ArrayList
function Record {
    param([string]$Name, [bool]$Ok, [string]$Detail)
    [void]$script:checks.Add(@{ Name = $Name; Ok = $Ok; Detail = $Detail })
    $tag = 'FAIL'; if ($Ok) { $tag = 'PASS' }
    Write-Host ("[{0}] {1} :: {2}" -f $tag, $Name, $Detail)
}

# ---------------- window helpers ----------------
function Get-Scale { param([IntPtr]$Hwnd)
    $dpi = [double][HyModalNative]::GetDpiForWindow($Hwnd)
    if ($dpi -le 0) { $dpi = 96.0 }
    return $dpi / 96.0
}
function Get-ClientSize { param([IntPtr]$Hwnd)
    $r = New-Object HyModalNative+RECT
    [void][HyModalNative]::GetClientRect($Hwnd, [ref]$r)
    return @{ W = ($r.Right - $r.Left); H = ($r.Bottom - $r.Top) }
}
function Get-LogicalSize { param([IntPtr]$Hwnd)
    $s = Get-ClientSize $Hwnd
    $k = Get-Scale $Hwnd
    return @{ W = [Math]::Round($s.W / $k); H = [Math]::Round($s.H / $k) }
}
function Get-ClientOrigin { param([IntPtr]$Hwnd)
    $pt = New-Object HyModalNative+POINT
    [void][HyModalNative]::ClientToScreen($Hwnd, [ref]$pt)
    return $pt
}
function Get-WindowTitle { param([IntPtr]$Hwnd)
    $sb = New-Object System.Text.StringBuilder 512
    [void][HyModalNative]::GetWindowText($Hwnd, $sb, 512)
    return $sb.ToString()
}
# Classify windows by LOGICAL client size (the DSL-declared size). Titles are Chinese and this
# script is ASCII-only, so size is the stable key. Sizes: parent 1080x720, child 460x330,
# wait 460x300, plain 440x300.
# PITFALL: PowerShell variable names are CASE-INSENSITIVE, so a loop variable named $h silently
# overwrites the height parameter $H (the handle value then gets compared as a height). Every
# window handle local here is therefore named $hwnd, never $h.
function Find-BySize {
    param([int]$W, [int]$H, [int]$Tol = 10)
    foreach ($hwnd in [HyModalNative]::TopLevelWindows([uint32]$proc.Id)) {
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
# Diagnostic dump of every top-level window of the app: raw client size, the DPI this process
# reports for it, and the derived logical size. Needed because a DPI-unaware / system-aware host
# session can virtualize GetClientRect and GetDpiForWindow differently than a per-monitor-aware
# child process, which silently breaks size-based window classification.
function Dump-Windows {
    foreach ($hwnd in [HyModalNative]::TopLevelWindows([uint32]$proc.Id)) {
        $s = Get-ClientSize $hwnd
        $k = Get-Scale $hwnd
        $ls = Get-LogicalSize $hwnd
        Write-Host ("  window hwnd={0} client={1}x{2} dpiScale={3:N2} logical={4}x{5} titleLen={6}" -f `
            $hwnd, $s.W, $s.H, $k, $ls.W, $ls.H, (Get-WindowTitle $hwnd).Length)
    }
}
function Invoke-Click {
    param([IntPtr]$Hwnd, [double]$Lx, [double]$Ly, [string]$Label)
    if ($Hwnd -eq [IntPtr]::Zero) { throw "click target window is null ($Label)" }
    Mark-Log   # assertions below judge only the log produced after THIS click
    # Bring the target to the foreground. ALT tap defeats the foreground lock so a click into a
    # background window is delivered to that window (the OS still activates the parent - that is
    # part of the contract: interception is in the framework input chain, not EnableWindow).
    if ([HyModalNative]::GetForegroundWindow() -ne $Hwnd) {
        [HyModalNative]::keybd_event(0x12, 0, 0, [IntPtr]::Zero)
        [HyModalNative]::keybd_event(0x12, 0, 2, [IntPtr]::Zero)
        [void][HyModalNative]::ShowWindow($Hwnd, 9)
        [void][HyModalNative]::SetForegroundWindow($Hwnd)
        Start-Sleep -Milliseconds 250
    }
    $k = Get-Scale $Hwnd
    $o = Get-ClientOrigin $Hwnd
    $x = $o.X + [int]($Lx * $k)
    $y = $o.Y + [int]($Ly * $k)
    Write-Host ("  click [{0}] logical ({1},{2}) -> screen ({3},{4})" -f $Label, $Lx, $Ly, $x, $y)
    [void][HyModalNative]::SetCursorPos($x, $y)
    Start-Sleep -Milliseconds 140
    [HyModalNative]::mouse_event(0x0002, 0, 0, 0, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 70
    [HyModalNative]::mouse_event(0x0004, 0, 0, 0, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 550
}
function Send-Close { param([IntPtr]$Hwnd)
    Mark-Log
    Write-Host '  send WM_CLOSE (the OS title-bar close path)'
    [void][HyModalNative]::PostMessage($Hwnd, 0x0010, [IntPtr]::Zero, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 900
}
function Resize-Window {
    param([IntPtr]$Hwnd, [int]$Lw, [int]$Lh)
    Mark-Log
    $k = Get-Scale $Hwnd
    $cw = [int]($Lw * $k); $ch = [int]($Lh * $k)
    Write-Host ("  resize parent to logical {0}x{1} (physical {2}x{3})" -f $Lw, $Lh, $cw, $ch)
    # SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE
    [void][HyModalNative]::SetWindowPos($Hwnd, [IntPtr]::Zero, 0, 0, $cw, $ch, 0x0016)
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
# The app logs every widget render at DEBUG (~2000 lines/s), so accumulating the raw stream into
# one PowerShell string is O(n^2) and the reader falls behind real time. Two measures:
#  1) a coarse ASCII prefilter keeps only lines this probe can possibly assert on;
#  2) assertions are scoped to the log produced AFTER the last synthetic action (Mark-Log) rather
#     than "the count must increase": adjacent lines of one burst are read in a single chunk, so a
#     count baseline taken for the SECOND line of that burst is already satisfied and the wait
#     would time out even though the line is present (this produced 6 bogus FAILs).
$script:logPath = ''
$script:logPos = 0
$script:logBuf = ''
$script:pending = ''
$script:mark = 0
$script:keepRender = $true
$script:Prefilter = '\[(ModalWindow|ModalChild|ModalChildWait|ModalPlain|FloatingPosition)\]|M67|M66'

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
    # Only complete lines: a chunk can end mid-line, and half a line must not be filtered away.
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
# Flush everything logged so far, then remember the position: every later assertion judges only
# the log produced after this point (i.e. after the action that is being tested).
function Mark-Log {
    [void](Read-NewLog)
    $script:mark = $script:logBuf.Length
}
function Get-Tail {
    if ($script:mark -ge $script:logBuf.Length) { return '' }
    return $script:logBuf.Substring($script:mark)
}
function Count-Log { param([string]$Pattern)
    return ([regex]::Matches((Get-Tail), $Pattern)).Count
}
# Wait until the pattern shows up in the post-action log. Returns the last match, or $null.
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
# Negative assertion: the pattern must NOT appear in the post-action log within the quiet window.
# Used for the interception checks - the two interception points return silently (no log), so the
# absence of the callback log plus an unchanged counter IS the evidence.
function Assert-NoLog {
    param([string]$Name, [string]$Pattern, [int]$QuietMs = 1600)
    $before = Count-Log $Pattern
    Start-Sleep -Milliseconds $QuietMs
    [void](Read-NewLog)
    $after = Count-Log $Pattern
    if ($after -gt $before) { Record $Name $false ("unexpected log appeared: " + $Pattern) }
    else { Record $Name $true ("no new log in {0}ms (count stays {1})" -f $QuietMs, $after) }
}
# Rect lookups intentionally scan the WHOLE kept buffer, not just the post-action tail: a page
# dumps its rects once (one-shot Timer) and later clicks reuse those coordinates.
function Get-Rect {
    param([string]$Tag, [string]$Id)
    $p = '\[' + $Tag + '\] rect id=' + $Id + ' x=([0-9.\-]+) y=([0-9.\-]+) w=([0-9.\-]+) h=([0-9.\-]+)'
    $ms = [regex]::Matches($script:logBuf, $p)
    if ($ms.Count -eq 0) { return $null }
    $m = $ms[$ms.Count - 1]
    return @{ X = [double]$m.Groups[1].Value; Y = [double]$m.Groups[2].Value; W = [double]$m.Groups[3].Value; H = [double]$m.Groups[4].Value }
}
function Wait-Rect {
    param([string]$Tag, [string]$Id, [int]$TimeoutMs = 12000)
    $p = '\[' + $Tag + '\] rect id=' + $Id + ' x='
    $m = Wait-Log $p $TimeoutMs
    if ($null -eq $m) { return $null }
    return Get-Rect $Tag $Id
}
function Click-ById {
    param([IntPtr]$Hwnd, [string]$Tag, [string]$Id)
    $r = Get-Rect $Tag $Id
    if ($null -eq $r) { Record ("click " + $Id) $false 'no rect in log'; return $false }
    Invoke-Click $Hwnd ($r.X + $r.W / 2) ($r.Y + $r.H / 2) $Id
    return $true
}

# ---------------- run ----------------
Write-Host '== window-level modal end-to-end probe (M67 H27) =='
Write-Host "repo : $repo"
Write-Host "out  : $OutDir"

if (-not $NoBuild) {
    Write-Host 'building huiyu-gui-example ...'
    Push-Location $repo
    # cargo writes progress/warnings to stderr; with $ErrorActionPreference='Stop' a redirected
    # stderr line becomes a terminating ErrorRecord and kills the probe before it even runs.
    # Lower the preference for this call only and judge by the exit code instead.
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

    # --- locate the launcher window (1080x720 logical) ---
    $parent = Wait-BySize 1080 720 30000
    if ($parent -eq [IntPtr]::Zero) {
        Write-Host 'launcher window not matched by logical size; actual windows:'
        Dump-Windows
        throw 'launcher window (1080x720) not found after 30s'
    }
    [void][HyModalNative]::ShowWindow($parent, 9)
    [void][HyModalNative]::SetForegroundWindow($parent)
    Start-Sleep -Milliseconds 1500
    [void](Read-NewLog)
    $k = Get-Scale $parent
    $ls = Get-LogicalSize $parent
    Write-Host ("parent hwnd={0} logical={1}x{2} scale={3:N2} title={4}" -f $parent, $ls.W, $ls.H, $k, (Get-WindowTitle $parent))

    # --- find the two row-0 entry cards from the render log, by geometry (w=184 h=22) ---
    # Row-0 cards are fixed 200px wide with 8px padding -> button 184x22. Grid cards in other
    # rows are weight-sized (198.4 outer -> 182.4 inner), so 184 is unique to row 0.
    $entryPattern = "Button::render called: .*x=([0-9.\-]+), y=([0-9.\-]+), w=([0-9.\-]+), h=([0-9.\-]+), label="
    $entries = $null
    for ($i = 0; $i -lt 40; $i++) {
        [void](Read-NewLog)
        $seen = @{}
        $list = New-Object System.Collections.ArrayList
        foreach ($m in [regex]::Matches($script:logBuf, $entryPattern)) {
            $w = [double]$m.Groups[3].Value; $h = [double]$m.Groups[4].Value
            if ($w -lt 183.0 -or $w -gt 185.0 -or $h -lt 21.0 -or $h -gt 23.0) { continue }
            $x = [double]$m.Groups[1].Value; $y = [double]$m.Groups[2].Value
            $key = "$x,$y"
            if ($seen.ContainsKey($key)) { continue }
            $seen[$key] = $true
            [void]$list.Add(@{ X = $x; Y = $y; W = $w; H = $h })
        }
        if ($list.Count -ge 2) { $entries = @($list | Sort-Object { $_.X }); break }
        Start-Sleep -Milliseconds 250
    }
    if ($null -eq $entries) { throw 'row-0 entry buttons (184x22) not found in render log' }
    # The entry geometry is the only thing the render log is needed for; stop keeping those lines
    # so the buffer stays small for the rest of the run.
    $script:keepRender = $false
    Write-Host ("row-0 entries: {0}" -f (($entries | ForEach-Object { "({0},{1})" -f $_.X, $_.Y }) -join ' '))

    # --- enter the parent demo page (leftmost row-0 card) ---
    $e = $entries[0]
    Invoke-Click $parent ($e.X + $e.W / 2) ($e.Y + $e.H / 2) 'launcher -> modal_window'
    $m = Wait-Log '\[ModalWindow\] view created' 10000
    if ($null -eq $m) { throw 'did not reach the modal_window page (no "[ModalWindow] view created")' }
    Record 'enter parent page' $true 'ModalWindow view created'
    $r = Wait-Rect 'ModalWindow' 'mw_open_dsl' 12000
    if ($null -eq $r) { throw 'parent button rect dump missing (one-shot Timer did not fire)' }
    Record 'parent rect dump' $true 'one-shot Timer dumped button rects'

    $linkPattern = 'child=\d+\(ui/ac/modal_child\) owner_window=(\d+) owner_view=(\d+)'

    # ================= Phase A: DSL modal =================
    Write-Host ''
    Write-Host '--- Phase A: DSL modal: true ---'
    [void](Click-ById $parent 'ModalWindow' 'mw_open_plain')
    $plain = Wait-BySize 440 300
    if ($plain -eq [IntPtr]::Zero) { throw 'plain control window (440x300) not found' }
    [void](Wait-Rect 'ModalPlain' 'mp_incr')
    [void](Click-ById $plain 'ModalPlain' 'mp_incr')
    [void](Assert-Log 'A1 control window interactive before modal' '\[ModalPlain\] plain incr -> 1')

    [void](Click-ById $parent 'ModalWindow' 'mw_open_dsl')
    $link = Wait-Log $linkPattern
    if ($null -eq $link) { Record 'A2 modal link established' $false 'no ownership log'; throw 'modal link not established' }
    $ownerWindowId = $link.Groups[1].Value
    Record 'A2 modal link established' $true $link.Value
    [void](Assert-Log 'A2 modal_active_count=1' '\[ModalWindow\] modal_active_count=1')
    $child = Wait-BySize 460 330
    if ($child -eq [IntPtr]::Zero) { throw 'modal child window (460x330) not found' }
    [void](Wait-Rect 'ModalChild' 'mc_ok')

    # A3: the interception itself. Click the parent counter with REAL input; the callback must
    # not run (the two interception points return silently, so absence of the log is the proof).
    [void](Click-ById $parent 'ModalWindow' 'mw_parent_incr')
    Assert-NoLog 'A3 parent input blocked while modal' '\[ModalWindow\] parent incr ->' 1800
    Save-Shot $parent (Join-Path $OutDir 'A3-parent-blocked.png')

    [void](Click-ById $plain 'ModalPlain' 'mp_incr')
    [void](Assert-Log 'A4 other independent window NOT blocked' '\[ModalPlain\] plain incr -> 2')
    [void](Click-ById $child 'ModalChild' 'mc_incr')
    [void](Assert-Log 'A5 modal child itself NOT blocked' '\[ModalChild\] child incr -> 1')

    [void](Click-ById $child 'ModalChild' 'mc_ok')
    [void](Assert-Log 'A6 child self-reports result' "\[ModalChild\] close_modal_view_with_result\('saved:42'\) -> true")
    [void](Assert-Log 'A6 parent receives saved:42' "\[ModalWindow\] modal result #1 value='saved:42' child=Some\(`"ui/ac/modal_child`"\)")
    [void](Assert-Log 'A6 link removed after close' '\[ModalWindow\] modal_active_count=0')
    [void](Click-ById $parent 'ModalWindow' 'mw_parent_incr')
    [void](Assert-Log 'A7 parent input restored after close' '\[ModalWindow\] parent incr -> 1')
    Save-Shot $parent (Join-Path $OutDir 'A7-parent-restored.png')

    # A8: closing a NON-modal window must not deliver any result.
    Send-Close $plain
    Assert-NoLog 'A8 non-modal close delivers nothing' '\[ModalWindow\] modal result #2' 1500

    # ================= Phase B: OS close button =================
    Write-Host ''
    Write-Host '--- Phase B: API open + OS close (empty result) ---'
    [void](Click-ById $parent 'ModalWindow' 'mw_open_api')
    $linkB = Wait-Log $linkPattern
    if ($null -eq $linkB) { Record 'B1 API opens modal' $false 'no ownership log' }
    else { Record 'B1 API opens modal' $true $linkB.Value }
    $childB = Wait-BySize 460 330
    if ($childB -eq [IntPtr]::Zero) { throw 'modal child window not found in phase B' }
    [void](Wait-Rect 'ModalChild' 'mc_cancel')
    Send-Close $childB
    [void](Assert-Log 'B2 OS close delivers empty result' "\[ModalWindow\] modal result #2 value='' child=Some\(`"ui/ac/modal_child`"\)")
    [void](Assert-Log 'B2 link removed' '\[ModalWindow\] modal_active_count=0')
    [void](Click-ById $parent 'ModalWindow' 'mw_parent_incr')
    [void](Assert-Log 'B3 parent input restored' '\[ModalWindow\] parent incr -> 2')

    # ================= Phase D: API intent beats DSL =================
    Write-Host ''
    Write-Host '--- Phase D: open_modal_view on a window whose DSL has no modal ---'
    [void](Click-ById $parent 'ModalWindow' 'mw_plain_modal')
    $linkD = Wait-Log 'child=\d+\(ui/ac/modal_plain\) owner_window=(\d+) owner_view=(\d+)'
    if ($null -eq $linkD) { Record 'D1 API intent makes it modal' $false 'no ownership log' }
    else { Record 'D1 API intent makes it modal' $true $linkD.Value }
    $plainD = Wait-BySize 440 300
    if ($plainD -eq [IntPtr]::Zero) { throw 'plain window not found in phase D' }
    [void](Wait-Rect 'ModalPlain' 'mp_fake')
    [void](Click-ById $parent 'ModalWindow' 'mw_parent_incr')
    Assert-NoLog 'D2 parent blocked by API-intent modal' '\[ModalWindow\] parent incr -> 3' 1800
    [void](Click-ById $plainD 'ModalPlain' 'mp_fake')
    [void](Assert-Log 'D3 self-report returns true' "\[ModalPlain\] close_modal_view_with_result\('plain:1'\) -> true")
    [void](Assert-Log 'D3 parent receives plain:1' "\[ModalWindow\] modal result #3 value='plain:1' child=Some\(`"ui/ac/modal_plain`"\)")

    # ================= Phase E: non-modal self-report must return false =================
    Write-Host ''
    Write-Host '--- Phase E: close_modal_view_with_result in a NON-modal window ---'
    [void](Click-ById $parent 'ModalWindow' 'mw_open_plain')
    $plainE = Wait-BySize 440 300
    if ($plainE -eq [IntPtr]::Zero) { throw 'plain window not found in phase E' }
    Assert-NoLog 'E1 plain open creates no link' 'child=\d+\(ui/ac/modal_plain\) owner_window=' 1800
    [void](Wait-Rect 'ModalPlain' 'mp_fake')
    [void](Click-ById $plainE 'ModalPlain' 'mp_fake')
    [void](Assert-Log 'E2 self-report returns false' "\[ModalPlain\] close_modal_view_with_result\('plain:1'\) -> false")
    $still = Find-BySize 440 300
    Record 'E2 non-modal window NOT closed' ($still -ne [IntPtr]::Zero) 'window still present after false return'
    Assert-NoLog 'E2 no result delivered' '\[ModalWindow\] modal result #4' 1500
    Send-Close $plainE

    # ================= Phase C: ghost owner + parent resize =================
    Write-Host ''
    Write-Host '--- Phase C: ghost owner warn/fallback + resize must not lose the result ---'
    [void](Click-ById $parent 'ModalWindow' 'mw_open_ghost')
    [void](Assert-Log 'C1 ghost owner warns' 'owner `ui/ac/ghost_not_exist`')
    $linkC = Wait-Log 'child=\d+\(ui/ac/modal_child_wait\) owner_window=(\d+) owner_view=(\d+)'
    if ($null -eq $linkC) { Record 'C1 fallback link established' $false 'no ownership log' }
    else {
        $same = ($linkC.Groups[1].Value -eq $ownerWindowId)
        Record 'C1 fallback to originating window' $same ("owner_window={0} (phase A owner_window={1})" -f $linkC.Groups[1].Value, $ownerWindowId)
    }
    $wait = Wait-BySize 460 300
    if ($wait -eq [IntPtr]::Zero) { throw 'wait child window (460x300) not found' }
    [void](Wait-Rect 'ModalChildWait' 'mw_wait_ok')

    Resize-Window $parent 980 640
    $ls2 = Get-LogicalSize $parent
    Record 'C2 parent resized while modal up' (($ls2.W -ne 1080) -or ($ls2.H -ne 720)) ("now {0}x{1}" -f $ls2.W, $ls2.H)
    Save-Shot $parent (Join-Path $OutDir 'C2-parent-resized.png')

    [void](Click-ById $wait 'ModalChildWait' 'mw_wait_ok')
    [void](Assert-Log 'C3 result survives parent resize' "\[ModalWindow\] modal result #4 value='wait:7' child=Some\(`"ui/ac/modal_child_wait`"\)")
    [void](Assert-Log 'C3 link removed' '\[ModalWindow\] modal_active_count=0')
    # on_modal_result re-dumps the parent rects, so the post-resize coordinates are fresh.
    [void](Click-ById $parent 'ModalWindow' 'mw_parent_incr')
    [void](Assert-Log 'C4 parent input restored after resize' '\[ModalWindow\] parent incr -> 3')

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
    Write-Host '[PASS] window-level modal end-to-end behaviour matches the documented contract.'
}
finally {
    if (-not $Keep -and $proc -and -not $proc.HasExited) {
        [void]$proc.CloseMainWindow()
        if (-not $proc.WaitForExit(4000)) { $proc.Kill() }
    }
}