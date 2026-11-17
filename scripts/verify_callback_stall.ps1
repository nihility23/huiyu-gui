# ASCII-only M71/H31 stall-self-check verifier (advice #34 observability leg).
# PowerShell 5.1 reads BOM-less files as ANSI on zh-CN hosts -> keep this file pure ASCII.
#
# What this proves and why nothing else can:
#   The stall snapshot (perf|callback.stall) is produced on the SUBMIT path only, and the submit
#   path only runs when the pump keeps pumping. Both facts are runtime properties of a real
#   current_thread Runtime + a real window, so they cannot be gated by the headless unit tests
#   (those have no TaskOps slot and therefore never enter the spawn path at all).
#   Roadmap M71 keeps exactly this item as [~] until this script has been run.
#
# Targeting note (why this script does NOT reuse the M25 harness recipe):
#   M25 calibrated click targets by parsing 'Label::render called: x=..' debug lines. That log
#   still exists but its field order changed ('called: view=3 window=... x=..'), so the old
#   pattern matches nothing. The geometry here is therefore derived statically from
#   assets/ui/ac/callback_stress.ui AND validated against the dispatch log: a click only counts
#   as landed when 'handler=cb_await,' / 'handler=cb_burn,' appears (the DSL arithmetic was
#   cross-checked against the app's own Button::render rect: x=572 y=80 w=256 h=34 -> center
#   700,97). Calibration walks a small y ladder until that happens, so a wrong guess fails
#   loudly instead of silently clicking blank space for 12 seconds.
#
# Legs (same view, so the 10s warn cooldown applies between them - hence the sleeps):
#   A: click "await" (callback body parks 300ms)     -> expect phase=in-callback, handler=cb_await
#      and queued>=1: the submit that is being pushed when the snapshot is taken is itself an
#      on_tick that had to line up behind the parked callback (decision D4).
#   B: click "burn"  (callback body busy-spins 200ms) -> body blocks the pump, so the FIRST
#      submit after it returns lands in the teardown sections -> expect a teardown phase
#      (in-replay / in-data-sync / in-redraw / draining) or, if the pump never got a window,
#      no line at all. Both outcomes are recorded, neither is smoothed over.
#   C: click "await" twice back to back               -> the 10s cooldown normally suppresses a
#      second stall line here, so leg C is judged on the dispatch log instead: both clicks must
#      produce exactly two 'handler=cb_await,' rounds (nothing dropped while inflight).
#   D: click "panic" (cb_panic yields 120ms, then panics) -> the real end of the M71 in-flight
#      fallback: the headless gates only reach the "no TaskOps slot -> undo claim" branch, only a
#      live runtime can show the guard actually spawning a drain task. Landing oracle is the
#      guard's own error line (an ASCII-safe 'handler=cb_panic'), because a panicked round never
#      reaches the perf|callback summary that the other legs use.
#   E: click "await" once more after the panic        -> advice #34's symptom was "from then on
#      the view only ever queues"; a live cb_await round after D is the direct refutation.
#
# Usage:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify_callback_stall.ps1 -StallMs 1
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\verify_callback_stall.ps1 -StallMs 3000
#     (the 3000 run is the false-positive control: legit 300ms/200ms callbacks must stay silent)
param(
    [string]$Exe = '',
    [string]$OutDir = '',
    [int]$StallMs = 1,
    [int]$EntryX = 228,
    [int]$EntryY = 44,
    [int]$CooldownSec = 12,
    [switch]$NoBuild,
    [switch]$Keep
)

$ErrorActionPreference = 'Stop'

$repo = Split-Path -Parent $PSScriptRoot
if (-not $Exe)    { $Exe = Join-Path $repo 'target\debug\huiyu-gui-example.exe' }
if (-not $OutDir) { $OutDir = Join-Path $repo 'target\m71' }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$log     = Join-Path $OutDir ("stall_{0}.log"        -f $StallMs)
$errLog  = Join-Path $OutDir ("stall_{0}.err.log"    -f $StallMs)
$reportF = Join-Path $OutDir ("stall_{0}_report.txt" -f $StallMs)
$esc     = [char]27

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
using System.IO;
public static class HyM71
{
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X; public int Y; }
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hWnd, out RECT rect);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hWnd, ref POINT pt);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, int dx, int dy, int data, IntPtr extra);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int cmd);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr insertAfter, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lParam);

    public static IntPtr FindLargestClient(uint targetPid)
    {
        IntPtr best = IntPtr.Zero; long bestArea = 0;
        EnumWindows((h, l) => {
            uint pid; GetWindowThreadProcessId(h, out pid);
            if (pid != targetPid) return true;
            if (!IsWindowVisible(h)) return true;
            if (IsIconic(h)) ShowWindow(h, 9);
            RECT r; if (!GetClientRect(h, out r)) return true;
            long area = (long)(r.Right - r.Left) * (r.Bottom - r.Top);
            if (area > bestArea) { bestArea = area; best = h; }
            return true;
        }, IntPtr.Zero);
        return best;
    }

    public static string Tail(string path, ref long cursor)
    {
        if (!File.Exists(path)) return "";
        try {
            using (var fs = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite))
            {
                if (fs.Length < cursor) cursor = 0;
                fs.Seek(cursor, SeekOrigin.Begin);
                long remain = fs.Length - cursor;
                int want = (int)Math.Min(remain, 64L * 1024 * 1024);
                if (want <= 0) return "";
                byte[] buf = new byte[want];
                int got = fs.Read(buf, 0, want);
                int last = -1;
                for (int i = got - 1; i >= 0; i--) { if (buf[i] == 10) { last = i; break; } }
                if (last < 0) return "";
                cursor += last + 1;
                return Encoding.UTF8.GetString(buf, 0, last + 1);
            }
        } catch (Exception) { return ""; }
    }
}
'@

try { [void][HyM71]::SetProcessDpiAwarenessContext([IntPtr](-4)) } catch { [void][HyM71]::SetProcessDPIAware() }

$script:hwnd   = [IntPtr]::Zero
$script:scale  = 1.0
$script:cursor = [long]0
# Every line ever read from the log: the legs scan a window of it, and the calibration loop
# needs everything emitted since page entry (an idle page stops producing lines, so a
# tail-only view of the idle window would show nothing).
$script:pool     = New-Object System.Collections.Generic.List[string]
$script:poolMark = 0
$report          = New-Object System.Collections.Generic.List[string]

function Say { param([string]$s) Write-Host $s; $report.Add($s) }
function Flush-Report { Set-Content -Path $reportF -Value $report -Encoding UTF8 }

function Get-ClientSize {
    $rect = New-Object HyM71+RECT
    [void][HyM71]::GetClientRect($script:hwnd, [ref]$rect)
    return @{ W = ($rect.Right - $rect.Left); H = ($rect.Bottom - $rect.Top) }
}
function Get-ClientOrigin {
    $pt = New-Object HyM71+POINT
    [void][HyM71]::ClientToScreen($script:hwnd, [ref]$pt)
    return $pt
}
function Raise-Window {
    [void][HyM71]::ShowWindow($script:hwnd, 9)
    [void][HyM71]::SetWindowPos($script:hwnd, [IntPtr](-1), 8, 8, 0, 0, 0x0041)
    [void][HyM71]::SetForegroundWindow($script:hwnd)
    Start-Sleep -Milliseconds 400
}
function To-Screen { param([int]$LogicalX, [int]$LogicalY)
    $origin = Get-ClientOrigin
    return @(($origin.X + [int]($LogicalX * $script:scale)), ($origin.Y + [int]($LogicalY * $script:scale)))
}
function Invoke-ClickAt { param([int]$LogicalX, [int]$LogicalY, [int]$SettleMs = 700)
    $p = To-Screen $LogicalX $LogicalY
    [void][HyM71]::SetCursorPos($p[0], $p[1])
    Start-Sleep -Milliseconds 120
    [HyM71]::mouse_event(0x0002, 0, 0, 0, [IntPtr]::Zero)
    Start-Sleep -Milliseconds 60
    [HyM71]::mouse_event(0x0004, 0, 0, 0, [IntPtr]::Zero)
    if ($SettleMs -gt 0) { Start-Sleep -Milliseconds $SettleMs }
}

function Collect-New {
    $txt = [HyM71]::Tail($log, [ref]$script:cursor)
    if ([string]::IsNullOrEmpty($txt)) { return @() }
    $lines = @($txt -split "`r?`n" | Where-Object { $_ -ne '' } | ForEach-Object { $_ -replace ($esc + '\[[0-9;]*m'), '' })
    foreach ($l in $lines) { $script:pool.Add($l) }
    return $lines
}
# Handler names seen dispatched since the last mark (the click-landing oracle).
function Mark-Pool { $script:poolMark = $script:pool.Count }
function Take-Since {
    if ($script:pool.Count -le $script:poolMark) { return @() }
    return @($script:pool.ToArray()[$script:poolMark..($script:pool.Count - 1)])
}
function Get-Dispatch { param([string[]]$Lines)
    $out = @()
    foreach ($l in $Lines) {
        $m = [regex]::Match($l, 'perf\|callback\|\d+\|handler=([A-Za-z_0-9]+),')
        if ($m.Success) { $out += $m.Groups[1].Value }
    }
    return $out
}
# Poll until a log line matching $Pattern appears; returns the line ('' on timeout).
function Wait-Line { param([string]$Pattern, [int]$TimeoutMs = 2000)
    $deadline = (Get-Date).AddMilliseconds($TimeoutMs)
    while ($true) {
        $null = Collect-New
        foreach ($l in (Take-Since)) { if ($l -match $Pattern) { return $l } }
        if ((Get-Date) -ge $deadline) { return '' }
        Start-Sleep -Milliseconds 50
    }
}
# Click and PROVE it landed. Necessary, not decorative: on a multi-monitor box a click can
# silently go to whatever window the human just raised, and the legs would then report
# "no stall line" for the wrong reason. The oracle is a log pattern because a panicking round
# never emits a perf|callback summary.
function Invoke-ClickVerified { param([int]$LX, [int]$LY, [string]$Pattern, [int]$Attempts = 3, [int]$TimeoutMs = 2200)
    for ($a = 1; $a -le $Attempts; $a++) {
        Raise-Window
        Invoke-ClickAt $LX $LY 0
        $line = Wait-Line $Pattern $TimeoutMs
        if ($line -ne '') { return $line }
        Say ("    click at ({0},{1}) did not produce /{2}/ (attempt {3}/{4})" -f $LX, $LY, $Pattern, $a, $Attempts)
    }
    return ''
}

# Pull the stall snapshot apart so the verdict is about fields, not about grep luck.
function Parse-StallLines { param([string[]]$Lines)
    $out = New-Object System.Collections.Generic.List[object]
    foreach ($l in $Lines) {
        if ($l -match '^.*perf\|callback\.stall\|(\d+)\|(.*)$') {
            $extra = $Matches[2]
            $g = { param([string]$k) $m = [regex]::Match($extra, "$k=([^;]*)"); if ($m.Success) { $m.Groups[1].Value } else { '' } }
            $out.Add([pscustomobject]@{
                Threshold = [int]$Matches[1]
                View      = (& $g 'view')
                Phase     = (& $g 'phase')
                Held      = (& $g 'held')
                Handler   = (& $g 'handler')
                Queued    = (& $g 'queued')
                Rounds    = (& $g 'rounds')
                Also      = (& $g 'also-stuck')
                Raw       = $extra })
        }
    }
    return $out
}
function Show-Leg { param([string]$Name, [string[]]$Lines)
    $stall = @(Parse-StallLines $Lines)
    $lockw = @($Lines | Where-Object { $_ -match 'perf\|callback\.lockwait\|' })
    Say ("--- leg {0}: stall={1} lockwait={2}" -f $Name, $stall.Count, $lockw.Count)
    foreach ($s in $stall) {
        Say ("    view={0} phase={1} held={2} handler={3} queued={4} rounds={5} also='{6}'" -f `
            $s.View, $s.Phase, $s.Held, $s.Handler, $s.Queued, $s.Rounds, $s.Also)
    }
    foreach ($l in $lockw) { Say ("    lockwait: {0}" -f $l) }
    return $stall
}

Write-Host '== M71 H31 callback stall self-check verifier =='
if (-not $NoBuild) {
    Write-Host 'building huiyu-gui-example ...'
    Push-Location $repo
    try { cmd /c 'cargo build -p huiyu-gui-example 2>&1' | Out-Null; if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' } }
    finally { Pop-Location }
}
if (-not (Test-Path $Exe)) { throw "executable not found: $Exe" }
foreach ($f in @($log, $errLog, $reportF)) { if (Test-Path $f) { Remove-Item $f -Force } }

$env:HYGUI_PERF = '1'
$env:HYGUI_PERF_STALL_CB = "$StallMs"
Say ("threshold HYGUI_PERF_STALL_CB={0}ms  exe={1}" -f $StallMs, $Exe)

$proc = Start-Process -FilePath $Exe -WorkingDirectory $repo -PassThru -RedirectStandardOutput $log -RedirectStandardError $errLog

try {
    $size = Get-ClientSize
    for ($i = 0; $i -lt 100; $i++) {
        $script:hwnd = [HyM71]::FindLargestClient([uint32]$proc.Id)
        if ($script:hwnd -ne [IntPtr]::Zero) {
            [void][HyM71]::ShowWindow($script:hwnd, 9)
            [void][HyM71]::SetWindowPos($script:hwnd, [IntPtr](-1), 8, 8, 0, 0, 0x0041)
            $size = Get-ClientSize
            if ($size.W -gt 100 -and $size.H -gt 100) { break }
        }
        Start-Sleep -Milliseconds 250
    }
    if ($script:hwnd -eq [IntPtr]::Zero) { throw 'main window not found after 25s' }
    Raise-Window
    $dpi = [double][HyM71]::GetDpiForWindow($script:hwnd)
    if ($dpi -le 0) { $dpi = 96.0 }
    $script:scale = $dpi / 96.0
    $size = Get-ClientSize
    Say ("client {0}x{1}px dpi {2:N0} scale {3:N2}" -f $size.W, $size.H, $dpi, $script:scale)

    # ---- enter the fixture page through the fixed brand-bar entry ----
    $onPage = $false
    for ($attempt = 1; $attempt -le 3 -and -not $onPage; $attempt++) {
        [void][HyM71]::SetCursorPos(540, 400)
        $tail = Collect-New
        Invoke-ClickAt $EntryX $EntryY
        $tail = Collect-New
        if (($tail -join "`n") -match 'handler=goto_callback_stress,') { $onPage = $true }
    }
    if (-not $onPage) { throw ("entry click at ({0},{1}) never produced handler=goto_callback_stress" -f $EntryX, $EntryY) }
    Say 'entered ac/callback_stress'

    # ---- button targets: static DSL arithmetic, then validated against the dispatch log ----
    # assets/ui/ac/callback_stress.ui, first button row:
    #   top bar HLayout{height:56px} + Divider{height:1px}
    #   + ScrollView -> VLayout{padding:20px; space:14px}
    #   + HLayout{height:40px; space:12px; v-align:center}
    #       (1) Button 148x34 cb_await  center x = 20 + 148/2         = 94
    #       (2) Button 132x34 cb_burn   center x = 20 + 148 + 12 + 66 = 246    (row y shared)
    #       (4) Button 256x34 cb_panic  center x = 20+(148+12)+(132+12)+(236+12)+256/2 = 700
    #   row center y = 56 + 1 + 20 + (40 - 34)/2 + 34/2               = 97
    # (the 12 button sits at the END of that fixed-height row on purpose: a new row would be
    #  pushed around by the wrap_content labels above it, which no longer report their geometry)
    # A wrong constant only costs a click in blank space, and Wait-Dispatch turns that into a
    # visible retry instead of a silent leg that reports zero readings.
    $xAwait = 94
    $xBurn  = 246
    $xPanic = 700
    $rowCY  = -1
    Mark-Pool
    foreach ($y in @(97, 111, 84, 125, 70, 139)) {
        if ((Invoke-ClickVerified $xAwait $y 'handler=cb_await,' 2) -ne '') { $rowCY = $y; break }
        Say ("    calibration miss at y={0} (dispatched since page entry: {1})" -f $y, ((Get-Dispatch (Take-Since)) -join ','))
    }
    if ($rowCY -lt 0) {
        throw ('could not land a click on cb_await at x={0} (tried y = 97/111/84/125/70/139)' -f $xAwait)
    }
    Say ("targets: await=({0},{1}) burn=({2},{1}) - landing proven by handler=cb_await" -f $xAwait, $rowCY, $xBurn)
    Flush-Report

    $allStall  = New-Object System.Collections.Generic.List[object]
    $cRounds   = 0

    # leg A - the calibration hit IS leg A: that click parked a callback for 300ms, and the
    # round summary only arrives once it returns, so the stall window is already in the pool.
    $legA = @(Show-Leg 'A await(300ms)' (Take-Since))
    foreach ($s in $legA) { $allStall.Add($s) }

    # leg B - busy wait never yields, so nothing can be submitted while it runs; after it
    # returns the teardown sections are the first thing the pump can observe.
    Start-Sleep -Seconds $CooldownSec
    Mark-Pool
    if ((Invoke-ClickVerified $xBurn $rowCY 'handler=cb_burn,' 3) -eq '') { Say '    leg B WARNING: no cb_burn dispatch, readings below are not attributable' }
    Start-Sleep -Milliseconds 800
    $legB = @(Show-Leg 'B burn(200ms)' (Take-Since))
    foreach ($s in $legB) { $allStall.Add($s) }

    # leg C - two clicks back to back inside one 300ms window: the stall line itself is usually
    # suppressed by the 10s cooldown, so this leg is judged on the dispatch count instead.
    # Both clicks are deliberately UNVERIFIED (waiting for the first round's summary would burn
    # the 300ms window and turn this into two sequential legs) - the retry loop below is what
    # proves they landed, by counting the rounds that came back.
    Start-Sleep -Seconds $CooldownSec
    Mark-Pool
    for ($a = 1; $a -le 2; $a++) {
        Raise-Window
        Invoke-ClickAt $xAwait $rowCY 0
        Start-Sleep -Milliseconds 60
        Invoke-ClickAt $xAwait $rowCY 0
        [void](Wait-Line 'handler=cb_await,' 3000)
        Start-Sleep -Milliseconds 900
        $cRounds = @(Get-Dispatch (Take-Since) | Where-Object { $_ -eq 'cb_await' }).Count
        if ($cRounds -ge 2) { break }
        Say ("    leg C attempt {0}/2 landed {1} cb_await round(s), retrying" -f $a, $cRounds)
    }
    $legC = @(Show-Leg 'C await x2' (Take-Since))
    foreach ($s in $legC) { $allStall.Add($s) }

    # leg D - panic inside a callback body, with the frame heartbeat queued behind it.
    Start-Sleep -Seconds $CooldownSec
    Mark-Pool
    # The oracle is the guard's ERROR line rather than any 'handler=cb_panic' hit: the stall WARN
    # arrives ~16ms after the click and the ERROR only when the panic unwinds through the guard
    # (~120ms), and it is the ERROR that carries the "pending=N -> drain task" statement.
    $guardRaw = Invoke-ClickVerified $xPanic $rowCY 'ERROR.*handler=cb_panic' 3 4000
    $guardFound = ($guardRaw -ne '')
    # the guard line is the earliest of the two readings; give the drain task a few more frames
    Start-Sleep -Milliseconds 1500
    $ticksAfter = @(Get-Dispatch (Take-Since) | Where-Object { $_ -eq 'on_tick' }).Count
    $legD = @(Show-Leg 'D panic' (Take-Since))
    foreach ($s in $legD) { $allStall.Add($s) }
    # the guard line carries Chinese; keep the report console-safe
    $ascii = ($guardRaw -replace '[^\x20-\x7E]', '?')
    if ($ascii.Length -gt 150) { $ascii = $ascii.Substring(0, 150) }
    Say ("    guard line : {0}" -f $ascii)
    Say ("    on_tick rounds after the panic: {0} (the drain task must have picked the queue up)" -f $ticksAfter)

    # leg E - the same view must still be callable after the panic (that is the actual #34 symptom)
    Mark-Pool
    $alive = ((Invoke-ClickVerified $xAwait $rowCY 'handler=cb_await,' 3) -ne '')
    $legE = @(Show-Leg 'E await after panic' (Take-Since))
    foreach ($s in $legE) { $allStall.Add($s) }

    # ---- verdict ----
    $phases = @($allStall | ForEach-Object { $_.Phase } | Sort-Object -Unique)
    $handlers = @($allStall | ForEach-Object { $_.Handler } | Where-Object { $_ -ne '' } | Sort-Object -Unique)
    $queuedSeen = @($allStall | ForEach-Object { $_.Queued } | Where-Object { $_ -ne '' })
    Say ''
    Say ('== verdict (threshold {0}ms) ==' -f $StallMs)
    Say ("stall lines total : {0}" -f $allStall.Count)
    Say ("phases observed   : {0}" -f ($phases -join ','))
    Say ("handlers observed : {0}" -f ($handlers -join ','))
    Say ("leg C cb_await rounds : {0} (expect 2: nothing dropped while the first was inflight)" -f $cRounds)
    Say ("leg D guard error line : {0}" -f $(if ($guardFound) { 'present' } else { 'MISSING' }))
    Say ("leg D on_tick after D  : {0} round(s) drained post-panic" -f $ticksAfter)
    Say ("leg E view still alive : {0}" -f $(if ($alive) { 'yes, cb_await ran after the panic' } else { 'NO - in-flight marker leaked' }))
    if (-not $guardFound) { Say 'RESULT: MISSING - InflightGuard never reported the panicking round' }
    if ($ticksAfter -lt 1) { Say 'RESULT: MISSING - no callback round ran after the panic (queue not drained)' }
    if (-not $alive) { Say 'RESULT: MISSING - the view stopped accepting callbacks after the panic' }
    if ($StallMs -ge 3000) {
        # false-positive control: no legit callback on this page stays in one phase for 3s
        if ($allStall.Count -eq 0) { Say 'RESULT: silent at the shipped default threshold (no false positive)' }
        else { Say 'RESULT: UNEXPECTED - default threshold reported a stall, inspect held= values' }
    } else {
        if ($phases -contains 'in-callback') { Say 'RESULT: phase=in-callback observed -> parked-in-await is distinguishable' }
        else { Say 'RESULT: MISSING - phase=in-callback never reported, leg A evidence is inconclusive' }
        $teardown = @($phases | Where-Object { $_ -in @('in-replay','in-data-sync','in-redraw','draining') })
        if ($teardown.Count -gt 0) { Say ("RESULT: teardown phase(s) observed: {0}" -f ($teardown -join ',')) }
        else { Say 'RESULT: no teardown phase observed (leg B may have finished before the pump got a slot)' }
        if ($queuedSeen.Count -gt 0) { Say ("queued= column populated in {0} line(s) -> queue depth is visible" -f $queuedSeen.Count) }
        else { Say 'queued= never populated' }
        if ($cRounds -lt 2) { Say ("RESULT: leg C dispatched {0} cb_await round(s), expected 2" -f $cRounds) }
    }
    Flush-Report
}
finally {
    Flush-Report
    Write-Host ("report: {0}" -f $reportF)
    Write-Host ("log   : {0}" -f $log)
    if (-not $Keep -and $proc -and -not $proc.HasExited) {
        [void]$proc.CloseMainWindow()
        if (-not $proc.WaitForExit(3000)) { $proc.Kill() }
    }
}
